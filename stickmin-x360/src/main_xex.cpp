// Xbox 360 title front end: runs on the console's own kernel (xboxkrnl/xam imports), loads game:\menu.xpk,
// game:\code.xpk and game:\stick.xpk. The menu is the game's own code (src/vm); GO starts the port's fight (src/sim).
#include <algorithm>
#include <cmath>
#include <cstdlib>
#include <cstring>

#include "draw.h"
#include "mixer.h"
#include "vm/unity.h"
#include "xex/kernel.h"
#include "xex/rt.h"

extern "C" {
extern void (*__init_begin[])();
extern void (*__init_end[])();
Semaphore audio_ready;
}

namespace {

constexpr uint32_t kHeap = 96u << 20;

uint64_t ticks() {
    uint32_t hi, lo, again;
    do asm volatile("mftbu %0\n\tmftb %1\n\tmftbu %2" : "=r"(hi), "=r"(lo), "=r"(again));
    while (hi != again);
    return uint64_t(hi) << 32 | lo;
}

void sleep_ms(int ms) {
    int64_t t = int64_t(ms) * -10000;
    KeDelayExecutionThread(1, 0, &t);
}

// Reads a file that sits next to the XEX. Any failure ends the title: nothing works without its data.
uint8_t* load_file(const char* path, size_t& size) {
    auto check = [&](bool ok, const char* what) {
        if (!ok) rt::fatal(what, path);
    };
    uint16_t length = uint16_t(std::strlen(path));
    AnsiString name{length, uint16_t(length + 1), path};
    ObjectAttributes oa{kDosDevices, &name, 0x40};  // case insensitive
    IoStatus io{};
    uint32_t h;
    // GENERIC_READ | SYNCHRONIZE, share read, FILE_OPEN, synchronous non-directory file
    check(NtCreateFile(&h, 0x80100000, &oa, &io, nullptr, 0, 1, 1, 0x60) >= 0, "file not found");
    FileNetworkOpenInfo info{};
    check(NtQueryInformationFile(h, &io, &info, sizeof info, kFileNetworkOpenInfo) >= 0, "cannot stat the file");
    check(info.size && info.size <= (400u << 20), "impossible file size");
    size = size_t(info.size);
    rt::log("loading", path);
    uint8_t* data = static_cast<uint8_t*>(rt::reserve(size));
    check(data, "not enough memory for the file");
    for (uint64_t at = 0; at < size; at += io.information) {
        io.information = 0;
        uint32_t want = uint32_t(std::min<uint64_t>(size - at, 1 << 20));
        check(NtReadFile(h, 0, nullptr, nullptr, &io, data + at, want, &at) >= 0 && io.information, "read error");
    }
    NtClose(h);
    return data;
}

// --- video ---------------------------------------------------------------------------------------------------------

volatile uint32_t& reg(uint32_t offset) { return *reinterpret_cast<volatile uint32_t*>(0x7FC80000u + offset); }

// Display controller registers, named as in libxenon's xenos.h.
enum : uint32_t {
    CP_RB_WPTR = 0x0714,
    D1GRPH_CONTROL = 0x6104,
    D1GRPH_PRIMARY_SURFACE_ADDRESS = 0x6110,
    D1GRPH_PITCH = 0x6120,
    D1GRPH_X_END = 0x6134,
    D1GRPH_Y_END = 0x6138,
    D1GRPH_UPDATE = 0x6144,
    D1MODE_V_COUNTER = 0x6530,
};

class Video {
public:
    const char* init() {
        // An emulator has no scanout to redirect: its line counter never moves, and frames go through VdSwap.
        // On the console the GPU microcode is not loaded, so the finished frame is handed to the display controller.
        uint32_t line = reg(D1MODE_V_COUNTER);
        scanout_ = false;
        for (int i = 0; i < 8 && !scanout_; ++i) {
            sleep_ms(3);
            scanout_ = reg(D1MODE_V_COUNTER) != line;
        }
        if (scanout_) {
            uint32_t w = reg(D1GRPH_X_END), h = reg(D1GRPH_Y_END), pitch = reg(D1GRPH_PITCH);
            if (w >= 320 && w <= 1920 && h >= 240 && h <= 1088 && pitch >= w && pitch <= 2048 && pitch % 32 == 0) {
                w_ = w; h_ = h; pitch_ = pitch;
            } else {
                return "unexpected display mode";
            }
        }
        uint32_t bytes = pitch_ * ((h_ + 31) & ~31u) * 4;
        for (uint32_t*& f : fb_) {
            f = static_cast<uint32_t*>(
                MmAllocatePhysicalMemoryEx(0, bytes, kPageReadWrite | kPageWriteCombine, 0, 0xFFFFFFFF, 0x1000));
            if (!f) return "no memory for the framebuffer";
            std::memset(f, 0, bytes);
        }
        if (!scanout_) {
            ring_ = static_cast<uint32_t*>(MmAllocatePhysicalMemoryEx(0, kRingWords * 4, kPageReadWrite | kPageWriteCombine,
                                                                      0, 0xFFFFFFFF, 0x1000));
            if (!ring_) return "no memory for the ring buffer";
            VdInitializeRingBuffer(MmGetPhysicalAddress(ring_), 9);  // log2 of the size in 8-byte units
        }
        for (uint32_t x = 0; x < w_; ++x) xt_[x] = ((x >> 5) << 10) + (x & 3) + (((x & 31) >> 2) << 3);
        return nullptr;
    }

    const char* mode() const { return scanout_ ? "video: display controller" : "video: VdSwap"; }

    // Surfaces are made of 32x32 tiles; the address swizzle is the one in libxenon's console_pset32.
    void present(const draw::Target& t) {
        uint32_t* fb = fb_[back_];
        for (uint32_t x = 0; x < w_; ++x) xs_[x] = uint16_t(x * t.w / w_);
        for (uint32_t y = 0; y < h_; ++y) {
            const uint32_t* src = &t.px[size_t(y * t.h / h_) * t.w];
            uint32_t yt = (y >> 5) * 32 * pitch_ + ((y & 1) << 2) + (((y & 31) >> 1) << 6), flip = (y & 8) << 2;
            for (uint32_t x = 0; x < w_; ++x) fb[(yt + xt_[x]) ^ flip] = src[xs_[x]];
        }
        asm volatile("sync" ::: "memory");
        if (scanout_) flip_scanout(fb);
        else swap(fb);
        back_ ^= 1;
    }

private:
    static constexpr uint32_t kRingWords = 1024, kSwapWords = 64;

    void flip_scanout(const uint32_t* fb) {
        reg(D1GRPH_UPDATE) = 1;
        reg(D1GRPH_CONTROL) = 2;  // 32 bpp, 8:8:8:8
        reg(D1GRPH_PRIMARY_SURFACE_ADDRESS) = MmGetPhysicalAddress(fb);
        reg(D1GRPH_UPDATE) = 0;
        asm volatile("eieio; sync" ::: "memory");
    }

    void swap(const uint32_t* fb) {
        uint32_t address = uint32_t(uintptr_t(fb)), format = 6 /* 8_8_8_8 */, rgb = 0;
        uint32_t fetch[6] = {
            2u | (pitch_ >> 5) << 22 | 1u << 31,          // texture, pitch, tiled
            format | 2u << 6 | (address & 0xFFFFF000u),   // endian 8in32
            (w_ - 1) | (h_ - 1) << 13,
            (1u | 2u << 3 | 3u << 6 | 5u << 9) << 1,      // r,g,b,a = y,z,w,1: words are B<<24 | G<<16 | R<<8
            0,
            1u << 9,                                      // 2D
        };
        VdSwap(ring_ + wptr_, fetch, nullptr, nullptr, nullptr, &address, &format, &rgb, &w_, &h_);
        wptr_ = (wptr_ + kSwapWords) % kRingWords;
        asm volatile("sync" ::: "memory");
        reg(CP_RB_WPTR) = wptr_;
    }

    uint32_t w_ = 1280, h_ = 720, pitch_ = 1280, wptr_ = 0;
    uint32_t *fb_[2] = {}, *ring_ = nullptr;
    uint32_t xt_[2048];
    uint16_t xs_[2048];
    int back_ = 0;
    bool scanout_ = false;
};

// --- audio ---------------------------------------------------------------------------------------------------------

uint32_t audio_driver;
Mixer* volatile playing;  // the menu and the fight have one each
// Sounds on their way to the audio thread: one writer, one reader.
struct { volatile int id, gain; } sounds[16];
volatile uint32_t sounds_in, sounds_out;

void play(int id, int gain = 256) {
    if (id < 0 || sounds_in - sounds_out >= 16) return;
    sounds[sounds_in % 16].id = id;
    sounds[sounds_in % 16].gain = gain;
    asm volatile("lwsync" ::: "memory");
    sounds_in = sounds_in + 1;
}

// The driver asks for 256 frames at a time: six planar float channels at 48 kHz, front left and right first.
void audio_main(void*) {
    static uint8_t pcm[256 * 4];
    static float out[6 * 256] __attribute__((aligned(128)));
    for (;;) {
        KeWaitForSingleObject(&audio_ready, 3, 1, 0, nullptr);
        Mixer& mixer = *playing;
        for (; sounds_out != sounds_in; sounds_out = sounds_out + 1) mixer.play(sounds[sounds_out % 16].id, sounds[sounds_out % 16].gain);
        mixer.mix(pcm, 256);
        for (int i = 0; i < 256; ++i)
            for (int ch = 0; ch < 2; ++ch) {
                const uint8_t* b = pcm + i * 4 + ch * 2;
                out[ch * 256 + i] = float(int16_t(uint16_t(b[0] | b[1] << 8))) * (1.0f / 32768.0f);
            }
        XAudioSubmitRenderDriverFrame(audio_driver, out);
    }
}

void audio_start() {
    KeInitializeSemaphore(&audio_ready, 0, 0x7FFFFFFF);
    uint32_t handle, id;
    if (ExCreateThread(&handle, 0x10000, &id, nullptr, audio_main, nullptr, 0x20000000 /* hardware thread 5 */) < 0) return;
    void* client[2] = {reinterpret_cast<void*>(audio_callback), nullptr};
    if (XAudioRegisterRenderDriverClient(client, &audio_driver) < 0) rt::log("no audio");
}

float axis(int16_t v) {
    float f = float(v) / 32767.0f;
    return f > -0.25f && f < 0.25f ? 0.0f : f;
}

// --- pads ----------------------------------------------------------------------------------------------------------

struct Pads {
    Gamepad now[2] = {}, old[2] = {};
    void read() {
        for (int i = 0; i < 2; ++i) {
            InputState st{};
            old[i] = now[i];
            now[i] = XamInputGetState(uint32_t(i), 0, &st) == 0 ? st.pad : Gamepad{};
        }
        if ((now[0].buttons & kStart) && (now[0].buttons & kBack)) XamLoaderTerminateTitle();
    }
    bool down(int i, uint16_t b) const { return (now[i].buttons & b) && !(old[i].buttons & b); }
};

// --- painting ------------------------------------------------------------------------------------------------------

struct Painting { ui::Menu* menu; draw::Target* t; int jobs; volatile int next, seats; };
ui::Surface surfaces[3];

void paint(void* p) {
    Painting& w = *static_cast<Painting*>(p);
    ui::Surface& s = surfaces[__atomic_fetch_add(&w.seats, 1, __ATOMIC_RELAXED)];
    for (int i; (i = __atomic_fetch_add(&w.next, 1, __ATOMIC_RELAXED)) < w.jobs;) w.menu->run(*w.t, i, s);
}

void paint(ui::Menu& menu, draw::Target& t) {
    Painting w{&menu, &t, menu.begin(t), 0, 0};
    if (w.jobs) rt::parallel(paint, &w);
}

// The original is played with a finger. Here the left stick moves an arrow, the d-pad jumps between the things that
// can be pressed, A is the finger, and the right stick drags whatever is under the arrow.
class Cursor {
public:
    void update(const Pads& p, float dt) {
        const Gamepad& g = p.now[0];
        float dx = axis(g.lx), dy = axis(g.ly);
        x_ = std::min(1279.0f, std::max(0.0f, x_ + dx * std::fabs(dx) * 1100 * dt));
        y_ = std::min(719.0f, std::max(0.0f, y_ - dy * std::fabs(dy) * 1100 * dt));
        if (p.down(0, kUp)) jump(0, -1);
        if (p.down(0, kDown)) jump(0, 1);
        if (p.down(0, kLeft)) jump(-1, 0);
        if (p.down(0, kRight)) jump(1, 0);
        float rx = axis(g.rx), ry = axis(g.ry);
        bool drag = !(g.buttons & kA) && (rx != 0 || ry != 0);
        if (drag) { drag_x_ -= rx * 900 * dt; drag_y_ += ry * 900 * dt; }
        else drag_x_ = drag_y_ = 0;
        unity::pointer(x_ + drag_x_, y_ + drag_y_, drag || (g.buttons & kA));
    }

    // Drawn over the finished frame, which gets its pixels back after it has been shown.
    void draw(draw::Target& t) { each(t, true); }
    void undo(draw::Target& t) { each(t, false); }

private:
    static constexpr int kSide = 26;

    void jump(int dx, int dy) {
        unity::targets(all_);
        float best = 1e9f, bx = x_, by = y_;
        for (const auto& q : all_) {
            if (q.first < 0 || q.second < 0 || q.first >= 1280 || q.second >= 720) continue;
            float cx, cy;
            if (!unity::hot(q.first, q.second, cx, cy) || std::fabs(cx - q.first) + std::fabs(cy - q.second) > 2) continue;  // covered
            float u = (q.first - x_) * float(dx) + (q.second - y_) * float(dy);
            float v = std::fabs((q.first - x_) * float(dy)) + std::fabs((q.second - y_) * float(dx));
            if (u > 4 && u + 1.5f * v < best) { best = u + 1.5f * v; bx = q.first; by = q.second; }
        }
        x_ = bx; y_ = by;
    }

    static int shade(int x, int y) {  // 0 outside, 1 edge, 2 inside of an arrow with its tip at the origin
        auto in = [](int a, int b) { return a >= 0 && a * 5 <= b * 4 && a * 3 + b * 8 <= 192; };
        if (!in(x, y)) return 0;
        return in(x - 2, y) && in(x + 2, y) && in(x, y + 2) && in(x, y - 2) ? 2 : 1;
    }

    void each(draw::Target& t, bool on) {
        int x0 = int(x_), y0 = int(y_);
        for (int y = 0; y < kSide && y0 + y < t.h; ++y)
            for (int x = 0; x < kSide && x0 + x < t.w; ++x) {
                int s = shade(x, y);
                if (!s) continue;
                uint32_t& px = t.px[size_t(y0 + y) * t.w + x0 + x];
                uint32_t& old = under_[y * kSide + x];
                if (on) { old = px; px = s == 1 ? 0 : 0xFFFFFF00u; }
                else px = old;
            }
    }

    float x_ = 640, y_ = 360, drag_x_ = 0, drag_y_ = 0;
    uint32_t under_[kSide * kSide];
    std::vector<std::pair<float, float>> all_;
};

#ifdef STICK_SELFTEST
// Same runs as tools/check.sh does with the host build, so the lines can be compared.
void selftest(const pack::Pack& p) {
    for (int a = 0; a < int(p.arenas.size()); ++a) {
        sim::Game g(p, 1);
        g.load(a, a * 4, a * 4 + 2);
        int hits = 0;
        for (int n = 0; n < 1000; ++n) {
            sim::Input in[2] = {g.ai(0), g.ai(1)};
            g.step(in);
            hits += g.take_sound() >= 0;
        }
        DbgPrint("arena=%s ticks=%d hits=%d wins=%d:%d hash=%08x\n", g.arena().name, 1000, hits, g.fighter(0).wins,
                 g.fighter(1).wins, unsigned(g.hash()));
    }
}

// Same walk as tools/check_xex.sh asks of the host build.
void selftest(ui::Menu& menu) {
    unity::fixed_random = true;
    draw::Target t{};
    static const char* const walk[] = {nullptr, "Canvas/CloseBtn", "1Player", "weapon_G/weapon_G"};
    for (const char* press : walk) {
        if (press && !unity::press(press)) rt::fatal(press);
        for (int i = 0; i < 30; ++i) unity::step(1.0f / 30);
        paint(menu, t);
        uint32_t h = 2166136261u;
        for (uint32_t v : t.px) h = (h ^ v) * 16777619u;
        DbgPrint("menu=%s hash=%08x\n", press ? press : "start", unsigned(h));
    }
}
#endif

pack::Pack data, menu_sounds;
Video video;

// --- messages ------------------------------------------------------------------------------------------------------

// 5x7 capitals, digits and the punctuation of file names, one byte per row.
struct Glyph { char c; uint8_t row[7]; };
constexpr Glyph kFont[] = {
    {'A', {14, 17, 17, 31, 17, 17, 17}}, {'B', {30, 17, 17, 30, 17, 17, 30}}, {'C', {14, 17, 16, 16, 16, 17, 14}},
    {'D', {30, 17, 17, 17, 17, 17, 30}}, {'E', {31, 16, 16, 30, 16, 16, 31}}, {'F', {31, 16, 16, 30, 16, 16, 16}},
    {'G', {14, 17, 16, 23, 17, 17, 15}}, {'H', {17, 17, 17, 31, 17, 17, 17}}, {'I', {14, 4, 4, 4, 4, 4, 14}},
    {'J', {7, 2, 2, 2, 2, 18, 12}},      {'K', {17, 18, 20, 24, 20, 18, 17}}, {'L', {16, 16, 16, 16, 16, 16, 31}},
    {'M', {17, 27, 21, 21, 17, 17, 17}}, {'N', {17, 25, 21, 19, 17, 17, 17}}, {'O', {14, 17, 17, 17, 17, 17, 14}},
    {'P', {30, 17, 17, 30, 16, 16, 16}}, {'Q', {14, 17, 17, 17, 21, 18, 13}}, {'R', {30, 17, 17, 30, 20, 18, 17}},
    {'S', {15, 16, 16, 14, 1, 1, 30}},   {'T', {31, 4, 4, 4, 4, 4, 4}},       {'U', {17, 17, 17, 17, 17, 17, 14}},
    {'V', {17, 17, 17, 17, 17, 10, 4}},  {'W', {17, 17, 17, 21, 21, 27, 17}}, {'X', {17, 17, 10, 4, 10, 17, 17}},
    {'Y', {17, 17, 10, 4, 4, 4, 4}},     {'Z', {31, 1, 2, 4, 8, 16, 31}},     {'0', {14, 17, 19, 21, 25, 17, 14}},
    {'1', {4, 12, 4, 4, 4, 4, 14}},      {'2', {14, 17, 1, 2, 4, 8, 31}},     {'3', {30, 1, 1, 14, 1, 1, 30}},
    {'4', {2, 6, 10, 18, 31, 2, 2}},     {'5', {31, 16, 30, 1, 1, 17, 14}},   {'6', {14, 16, 16, 30, 17, 17, 14}},
    {'7', {31, 1, 2, 4, 8, 8, 8}},       {'8', {14, 17, 17, 14, 17, 17, 14}}, {'9', {14, 17, 17, 15, 1, 1, 14}},
    {'.', {0, 0, 0, 0, 0, 12, 12}},      {':', {0, 12, 12, 0, 12, 12, 0}},    {'\\', {16, 16, 8, 4, 2, 1, 1}},
    {'-', {0, 0, 0, 31, 0, 0, 0}},
};

void write(draw::Target& t, int x, int y, const char* s) {
    constexpr int kSize = 4;
    for (; *s; ++s, x += 6 * kSize) {
        char c = *s >= 'a' && *s <= 'z' ? char(*s - 32) : *s;
        for (const Glyph& g : kFont) {
            if (g.c != c) continue;
            for (int py = 0; py < 7 * kSize; ++py)
                for (int px = 0; px < 5 * kSize; ++px)
                    if (g.row[py / kSize] >> (4 - px / kSize) & 1 && x + px < t.w) t.px[size_t(y + py) * t.w + x + px] = 0xFFFFFF00u;
        }
    }
}

void message(const char* title, const char* what, const char* detail) {
    static draw::Target t{1280, 720, std::vector<uint32_t>(1280 * 720)};
    std::fill(t.px.begin(), t.px.end(), 0x60200000u);
    write(t, 80, 260, title);
    write(t, 80, 330, what);
    write(t, 80, 380, detail);
    video.present(t);
}

void show_error(const char* what, const char* detail) {
    for (int i = 0; i < 200; ++i) { message("stickmin cannot start", what, detail); sleep_ms(50); }
}

draw::Target screen{};

int index_of(const char* name, uint32_t dice) {
    for (size_t i = 0; name && i < data.weapons.size(); ++i)
        if (!std::strcmp(data.weapons[i].name, name)) return int(i);
    return int(dice % data.weapons.size());
}

// Until Start or Back on the first pad.
void fight(Pads& pads, const unity::Fight& f) {
    static sim::Game g(data, uint32_t(ticks()));
    static Mixer mixer(data);
    uint32_t dice = uint32_t(ticks());
    int arena = int(dice / 7 % data.arenas.size()), weapon[2] = {index_of(f.weapon[0], dice / 11), index_of(f.weapon[1], dice / 13)};
    for (size_t i = 0; f.arena && i < data.arenas.size(); ++i)
        if (!std::strcmp(data.arenas[i].name, f.arena)) arena = int(i);
    g.load(arena, weapon[0], weapon[1]);
    playing = &mixer;

    bool human[2] = {f.human[0], f.human[1]};
    const uint64_t tick = KeQueryPerformanceFrequency() / 50;
    uint64_t next = ticks();
    for (;;) {
        pads.read();
        if (pads.down(0, kStart) || pads.down(0, kBack)) return;
        if (pads.now[1].buttons & kStart) human[1] = true;  // player 2 joins; until then the AI plays

        bool reload = false;
        if (pads.down(0, kRB)) { ++arena; reload = true; }
        if (pads.down(0, kLB)) { --arena; reload = true; }
        for (int i = 0; i < 2; ++i)
            if (pads.down(i, kY)) {
                weapon[0] = g.fighter(0).weapon_id;
                weapon[1] = g.fighter(1).weapon_id;
                ++weapon[i];
                reload = true;
            }
        if (reload) g.load(arena, weapon[0], weapon[1]);

        uint64_t now = ticks();
        while (now < next) { sleep_ms(1); now = ticks(); }
        if (now > next + 4 * tick) next = now - 4 * tick;  // a slow frame must not snowball
        while (next <= now) {
            sim::Input in[2];
            for (int i = 0; i < 2; ++i) {
                if (!human[i]) { in[i] = g.ai(i); continue; }
                const Gamepad& p = pads.now[i];
                in[i].move = axis(p.lx);
                in[i].aim_x = axis(p.rx);
                in[i].aim_y = axis(p.ry);
                in[i].jump = (p.buttons & kA) != 0;
            }
            g.step(in);
            play(g.take_sound());
            next += tick;
        }
        draw::frame(screen, g, data);
        video.present(screen);
    }
}

// Until the game asks for its fight scene.
void menu_loop(ui::Menu& menu, Pads& pads) {
    static Mixer mixer(menu_sounds);
    static Cursor cursor;
    const uint32_t second = KeQueryPerformanceFrequency();
    const uint64_t frame = second / 30;
    uint64_t next = ticks(), last = next - frame;
    screen.px.clear();  // the fight painted over it
    playing = &mixer;
    while (!unity::scene()) {
        pads.read();
        uint64_t now = ticks();
        while (now < next) { sleep_ms(1); now = ticks(); }
        next = std::max(next + frame, now);
        float dt = std::min(0.1f, float(uint32_t(now - last)) / float(second));
        last = now;
        cursor.update(pads, dt);
        unity::step(dt);
        for (const unity::Voice& v : unity::sounds()) play(v.clip, int(v.volume * 256));
        unity::sounds().clear();
        float volume;
        int track = unity::music(volume);
        mixer.music(track, int(volume * 256));
        paint(menu, screen);
        cursor.draw(screen);
        video.present(screen);
        cursor.undo(screen);
    }
}

}  // namespace

extern "C" [[noreturn]] void xex_main() {
    if (!rt::heap_init(kHeap)) rt::fatal("no memory for the heap");
    for (auto f = __init_begin; f != __init_end; ++f) (*f)();
    rt::log("started");
    if (!rt::start_workers()) rt::log("painting on one core");
#ifndef STICK_SELFTEST
    if (const char* err = video.init()) rt::fatal(err);
    rt::log(video.mode());
    rt::show_error = show_error;
    message("loading", "", "");
#endif

    size_t size = 0;
    uint8_t* file = load_file("game:\\stick.xpk", size);
    if (const char* err = pack::parse(file, size, data)) rt::fatal(err);
    static ui::Menu menu;
    file = load_file("game:\\menu.xpk", size);
    if (const char* err = menu.parse(file, size)) rt::fatal(err);
    file = load_file("game:\\code.xpk", size);
    if (const char* err = vm::load(file, size)) rt::fatal(err);
    if (const char* err = unity::start(menu)) rt::fatal(err);
#ifdef STICK_SELFTEST
    vm::report = [](const char* line) { if (!std::strncmp(line, "bad access", 10) || !std::strncmp(line, "exception", 9)) DbgPrint("%s\n", line); };
    selftest(menu);
    selftest(data);
    XamLoaderTerminateTitle();
#endif
    const vm::Table& clips = vm::tables[vm::kAudio];
    for (uint32_t i = 0; i < clips.rows; ++i) menu_sounds.sounds.push_back({{}, vm::pcm + clips[i][0], clips[i][1]});

    rt::log("menu ready");
    static Pads pads;
    bool audio = false;
    for (;;) {
        static Mixer silence(menu_sounds);
        if (!audio) { playing = &silence; audio_start(); audio = true; }
        menu_loop(menu, pads);
        fight(pads, unity::fight());
        unity::resume();
    }
}
