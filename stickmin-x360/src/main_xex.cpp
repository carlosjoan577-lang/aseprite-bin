// Xbox 360 title front end: built on xSDK and Vulkan4Xenon, loads game:\menu.xpk,
// game:\code.xpk and game:\stick.xpk. The menu is the game's own code (src/vm); GO starts the port's fight (src/sim).
#include <algorithm>
#include <cmath>
#include <cstdlib>
#include <cstring>

#include <unistd.h>

#include "draw.h"
#include "mixer.h"
#include "vm/unity.h"
#include "xbox/platform.h"
#include "xbox/video.h"
#include "xsdk/audio.h"
#include "xsdk/kernel.h"
#include "xsdk/log.h"
#include "xsdk/thread.h"

namespace {

using platform::sleep_ms;

// --- audio ---------------------------------------------------------------------------------------------------------

Mixer* volatile playing;  // the menu and the fight have one each
// Sounds on their way to the audio thread: one writer, one reader.
struct { volatile int id, gain; } sounds[16];
volatile uint32_t sounds_in, sounds_out;

void play(int id, int gain = 256) {
    if (id < 0 || sounds_in - sounds_out >= 16) return;
    sounds[sounds_in % 16].id = id;
    sounds[sounds_in % 16].gain = gain;
    __atomic_thread_fence(__ATOMIC_RELEASE);
    sounds_in = sounds_in + 1;
}

uint32_t audio_main(void*) {
    static uint8_t pcm[XSDK_AUDIO_FRAME_SAMPLES * 4];
    float* out;
    while (NT_SUCCESS(xsdk_audio_next_frame(1000, &out))) {
        Mixer& mixer = *playing;
        for (; sounds_out != sounds_in; sounds_out = sounds_out + 1) mixer.play(sounds[sounds_out % 16].id, sounds[sounds_out % 16].gain);
        mixer.mix(pcm, XSDK_AUDIO_FRAME_SAMPLES);
        std::fill(out, out + XSDK_AUDIO_FRAME_FLOATS, 0.0f);
        for (int i = 0; i < XSDK_AUDIO_FRAME_SAMPLES; ++i)
            for (int ch = 0; ch < 2; ++ch) {
                const uint8_t* b = pcm + i * 4 + ch * 2;
                out[ch * XSDK_AUDIO_FRAME_SAMPLES + i] = float(int16_t(uint16_t(b[0] | b[1] << 8))) * (1.0f / 32768.0f);
            }
        xsdk_audio_queue_frame();
    }
    return 0;
}

void audio_start() {
    HANDLE thread;
    if (!NT_SUCCESS(xsdk_audio_open(0)) || !NT_SUCCESS(xsdk_thread_create_on(&thread, 0, audio_main, nullptr, 5)))
        xsdk_log_write("no audio");
}

float axis(int16_t v) {
    float f = float(v) / 32767.0f;
    return f > -0.25f && f < 0.25f ? 0.0f : f;
}

// --- pads ----------------------------------------------------------------------------------------------------------

struct Pads {
    INPUT_GAMEPAD now[2] = {}, old[2] = {};
    void read() {
        for (int i = 0; i < 2; ++i) {
            INPUT_STATE st{};
            old[i] = now[i];
            now[i] = XamInputGetState(uint32_t(i), 0, &st) == ERROR_SUCCESS ? st.gamepad : INPUT_GAMEPAD{};
        }
        if ((now[0].buttons & INPUT_GAMEPAD_START) && (now[0].buttons & INPUT_GAMEPAD_BACK)) {
            (void)xsdk_audio_close();
            _exit(0);  // the other threads still use what static destructors would take away
        }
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
    if (w.jobs) platform::parallel(paint, &w);
}

// The original is played with a finger. Here the left stick moves an arrow, the d-pad jumps between the things that
// can be pressed, A is the finger, and the right stick drags whatever is under the arrow.
class Cursor {
public:
    void update(const Pads& p, float dt) {
        const INPUT_GAMEPAD& g = p.now[0];
        float dx = axis(g.thumb_lx), dy = axis(g.thumb_ly);
        x_ = std::min(1279.0f, std::max(0.0f, x_ + dx * std::fabs(dx) * 1100 * dt));
        y_ = std::min(719.0f, std::max(0.0f, y_ - dy * std::fabs(dy) * 1100 * dt));
        if (p.down(0, INPUT_GAMEPAD_DPAD_UP)) jump(0, -1);
        if (p.down(0, INPUT_GAMEPAD_DPAD_DOWN)) jump(0, 1);
        if (p.down(0, INPUT_GAMEPAD_DPAD_LEFT)) jump(-1, 0);
        if (p.down(0, INPUT_GAMEPAD_DPAD_RIGHT)) jump(1, 0);
        float rx = axis(g.thumb_rx), ry = axis(g.thumb_ry);
        bool drag = !(g.buttons & INPUT_GAMEPAD_A) && (rx != 0 || ry != 0);
        if (drag) { drag_x_ -= rx * 900 * dt; drag_y_ += ry * 900 * dt; }
        else drag_x_ = drag_y_ = 0;
        unity::pointer(x_ + drag_x_, y_ + drag_y_, drag || (g.buttons & INPUT_GAMEPAD_A));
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
// Same runs as tools/check.sh does with the host build, so the lines can be compared. One part of every so many.
void selftest(const pack::Pack& p, int part, int parts) {
    for (int a = part; a < int(p.arenas.size()); a += parts) {
        sim::Game g(p, 1);
        g.load(a, a * 4, a * 4 + 2);
        int hits = 0;
        for (int n = 0; n < 1000; ++n) {
            sim::Input in[2] = {g.ai(0), g.ai(1)};
            g.step(in);
            hits += g.take_sound() >= 0;
        }
        xsdk_log_write("arena=%s ticks=%d hits=%d wins=%d:%d hash=%08x", g.arena().name, 1000, hits, g.fighter(0).wins,
                 g.fighter(1).wins, unsigned(g.hash()));
    }
}

// Same walk as tools/check_xex.sh asks of the host build.
void selftest(ui::Menu& menu) {
    unity::fixed_random = true;
    draw::Target t{};
    static const char* const walk[] = {nullptr, "Canvas/CloseBtn", "1Player", "weapon_G/weapon_G"};
    for (const char* press : walk) {
        if (press && !unity::press(press)) platform::fatal(press);
        for (int i = 0; i < 30; ++i) unity::step(1.0f / 30);
        paint(menu, t);
        uint32_t h = 2166136261u;
        for (uint32_t v : t.px) h = (h ^ v) * 16777619u;
        xsdk_log_write("menu=%s hash=%08x", press ? press : "start", unsigned(h));
    }
}
#endif

pack::Pack data, menu_sounds;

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
    {'/', {1, 2, 2, 4, 8, 8, 16}}, {'.', {0, 0, 0, 0, 0, 12, 12}},      {':', {0, 12, 12, 0, 12, 12, 0}},    {'\\', {16, 16, 8, 4, 2, 1, 1}},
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
    video::present(t);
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
    static sim::Game g(data, uint32_t(platform::now_ns()));
    static Mixer mixer(data);
    uint32_t dice = uint32_t(platform::now_ns());
    int arena = int(dice / 7 % data.arenas.size()), weapon[2] = {index_of(f.weapon[0], dice / 11), index_of(f.weapon[1], dice / 13)};
    for (size_t i = 0; f.arena && i < data.arenas.size(); ++i)
        if (!std::strcmp(data.arenas[i].name, f.arena)) arena = int(i);
    g.load(arena, weapon[0], weapon[1]);
    playing = &mixer;

    bool human[2] = {f.human[0], f.human[1]};
    const uint64_t tick = 1000000000 / 50;
    uint64_t next = platform::now_ns();
    for (;;) {
        pads.read();
        if (pads.down(0, INPUT_GAMEPAD_START) || pads.down(0, INPUT_GAMEPAD_BACK)) return;
        if (pads.now[1].buttons & INPUT_GAMEPAD_START) human[1] = true;  // player 2 joins; until then the AI plays

        bool reload = false;
        if (pads.down(0, INPUT_GAMEPAD_RIGHT_SHOULDER)) { ++arena; reload = true; }
        if (pads.down(0, INPUT_GAMEPAD_LEFT_SHOULDER)) { --arena; reload = true; }
        for (int i = 0; i < 2; ++i)
            if (pads.down(i, INPUT_GAMEPAD_Y)) {
                weapon[0] = g.fighter(0).weapon_id;
                weapon[1] = g.fighter(1).weapon_id;
                ++weapon[i];
                reload = true;
            }
        if (reload) g.load(arena, weapon[0], weapon[1]);

        uint64_t now = platform::now_ns();
        while (now < next) { sleep_ms(1); now = platform::now_ns(); }
        if (now > next + 4 * tick) next = now - 4 * tick;  // a slow frame must not snowball
        while (next <= now) {
            sim::Input in[2];
            for (int i = 0; i < 2; ++i) {
                if (!human[i]) { in[i] = g.ai(i); continue; }
                const INPUT_GAMEPAD& p = pads.now[i];
                in[i].move = axis(p.thumb_lx);
                in[i].aim_x = axis(p.thumb_rx);
                in[i].aim_y = axis(p.thumb_ry);
                in[i].jump = (p.buttons & INPUT_GAMEPAD_A) != 0;
            }
            g.step(in);
            play(g.take_sound());
            next += tick;
        }
        draw::frame(screen, g, data);
        video::present(screen);
    }
}

// Until the game asks for its fight scene.
void menu_loop(ui::Menu& menu, Pads& pads) {
    static Mixer mixer(menu_sounds);
    static Cursor cursor;
    const uint64_t frame = 1000000000 / 30;
    uint64_t next = platform::now_ns(), last = next - frame;
    screen.px.clear();  // the fight painted over it
    playing = &mixer;
    while (!unity::scene()) {
        pads.read();
        uint64_t now = platform::now_ns();
        while (now < next) { sleep_ms(1); now = platform::now_ns(); }
        next = std::max(next + frame, now);
        float dt = std::min(0.1f, float(now - last) * 1e-9f);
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
        video::present(screen);
        cursor.undo(screen);
    }
}

}  // namespace

int main([[maybe_unused]] int argc, [[maybe_unused]] char** argv) {
    xsdk_log_write("started");
    if (!platform::start_workers()) xsdk_log_write("painting on one core");
#ifndef STICK_SELFTEST
    if (const char* err = video::init()) platform::fatal("no display:", err);
    platform::show_error = show_error;
    message("loading", "", "");
#endif

    size_t size = 0;
    uint8_t* file = platform::load_file("game:/stick.xpk", size);
    if (const char* err = pack::parse(file, size, data)) platform::fatal(err);
    static ui::Menu menu;
    file = platform::load_file("game:/menu.xpk", size);
    if (const char* err = menu.parse(file, size)) platform::fatal(err);
    file = platform::load_file("game:/code.xpk", size);
    if (const char* err = vm::load(file, size)) platform::fatal(err);
    if (const char* err = unity::start(menu)) platform::fatal(err);
#ifdef STICK_SELFTEST
    vm::report = [](const char* line) { if (!std::strncmp(line, "bad access", 10) || !std::strncmp(line, "exception", 9)) xsdk_log_write("%s", line); };
    const int part = argc > 2 ? std::atoi(argv[1]) : 0, parts = argc > 2 ? std::atoi(argv[2]) : 1;
    if (!part) selftest(menu);
    selftest(data, part, std::max(parts, 1));
    return 0;
#endif
    const vm::Table& clips = vm::tables[vm::kAudio];
    for (uint32_t i = 0; i < clips.rows; ++i) menu_sounds.sounds.push_back({{}, vm::pcm + clips[i][0], clips[i][1]});

    xsdk_log_write("menu ready");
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
