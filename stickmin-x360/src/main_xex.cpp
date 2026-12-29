// Xbox 360 title front end: runs on the console's own kernel (xboxkrnl/xam imports), loads game:\stick.xpk.
#include <algorithm>
#include <cstring>

#include "draw.h"
#include "mixer.h"
#include "xex/kernel.h"
#include "xex/rt.h"

extern "C" {
extern void (*__init_begin[])();
extern void (*__init_end[])();
Semaphore audio_ready;
}

namespace {

constexpr uint32_t kHeap = 48u << 20;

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

const char* load_pack(uint8_t*& data, size_t& size) {
    static const char path[] = "game:\\stick.xpk";
    AnsiString name{sizeof path - 1, sizeof path, path};
    ObjectAttributes oa{kDosDevices, &name, 0x40};  // case insensitive
    IoStatus io{};
    uint32_t h;
    // GENERIC_READ | SYNCHRONIZE, share read, FILE_OPEN, synchronous non-directory file
    if (NtCreateFile(&h, 0x80100000, &oa, &io, nullptr, 0, 1, 1, 0x60) < 0) return "game:\\stick.xpk not found";
    FileNetworkOpenInfo info{};
    if (NtQueryInformationFile(h, &io, &info, sizeof info, kFileNetworkOpenInfo) < 0) return "cannot stat stick.xpk";
    if (!info.size || info.size > (400u << 20)) return "stick.xpk has an impossible size";
    size = size_t(info.size);
    data = static_cast<uint8_t*>(rt::reserve(size));
    if (!data) return "not enough memory for stick.xpk";
    for (uint64_t at = 0; at < size; at += io.information) {
        io.information = 0;
        uint32_t want = uint32_t(std::min<uint64_t>(size - at, 1 << 20));
        if (NtReadFile(h, 0, nullptr, nullptr, &io, data + at, want, &at) < 0 || !io.information)
            return "read error on stick.xpk";
    }
    NtClose(h);
    return nullptr;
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
volatile int pending_sound = -1;

// The driver asks for 256 frames at a time: six planar float channels at 48 kHz, front left and right first.
void audio_main(void* arg) {
    Mixer& mixer = *static_cast<Mixer*>(arg);
    static uint8_t pcm[256 * 4];
    static float out[6 * 256] __attribute__((aligned(128)));
    for (;;) {
        KeWaitForSingleObject(&audio_ready, 3, 1, 0, nullptr);
        int s = pending_sound;
        if (s >= 0) { pending_sound = -1; mixer.play(s); }
        mixer.mix(pcm, 256);
        for (int i = 0; i < 256; ++i)
            for (int ch = 0; ch < 2; ++ch) {
                const uint8_t* b = pcm + i * 4 + ch * 2;
                out[ch * 256 + i] = float(int16_t(uint16_t(b[0] | b[1] << 8))) * (1.0f / 32768.0f);
            }
        XAudioSubmitRenderDriverFrame(audio_driver, out);
    }
}

void audio_start(Mixer& mixer) {
    KeInitializeSemaphore(&audio_ready, 0, 0x7FFFFFFF);
    uint32_t handle, id;
    if (ExCreateThread(&handle, 0x10000, &id, nullptr, audio_main, &mixer, 0x10000000 /* hardware thread 4 */) < 0) return;
    void* client[2] = {reinterpret_cast<void*>(audio_callback), nullptr};
    if (XAudioRegisterRenderDriverClient(client, &audio_driver) < 0) DbgPrint("stickmin: no audio\n");
}

float axis(int16_t v) {
    float f = float(v) / 32767.0f;
    return f > -0.25f && f < 0.25f ? 0.0f : f;
}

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
#endif

}  // namespace

extern "C" [[noreturn]] void xex_main() {
    if (!rt::heap_init(kHeap)) rt::fatal("no memory for the heap");
    for (auto f = __init_begin; f != __init_end; ++f) (*f)();

    uint8_t* data = nullptr;
    size_t size = 0;
    static pack::Pack p;
    if (const char* err = load_pack(data, size)) rt::fatal(err);
    if (const char* err = pack::parse(data, size, p)) rt::fatal(err);
#ifdef STICK_SELFTEST
    selftest(p);
    XamLoaderTerminateTitle();
#endif

    static Video video;
    if (const char* err = video.init()) rt::fatal(err);
    static sim::Game g(p, uint32_t(ticks()));
    int arena = 0, weapon[2] = {0, 1};
    g.load(arena, weapon[0], weapon[1]);
    static Mixer mixer(p);
    audio_start(mixer);

    static draw::Target t{};
    Gamepad pad[2] = {}, old[2] = {};
    bool human[2] = {true, false};
    const uint64_t tick = KeQueryPerformanceFrequency() / 50;
    uint64_t next = ticks();
    for (;;) {
        for (int i = 0; i < 2; ++i) {
            InputState st{};
            old[i] = pad[i];
            pad[i] = XamInputGetState(uint32_t(i), 0, &st) == 0 ? st.pad : Gamepad{};
        }
        auto down = [&](int i, uint16_t b) { return (pad[i].buttons & b) && !(old[i].buttons & b); };
        if (pad[1].buttons & kStart) human[1] = true;  // player 2 joins; until then the AI plays
        if ((pad[0].buttons & kStart) && (pad[0].buttons & kBack)) XamLoaderTerminateTitle();

        bool reload = false;
        if (down(0, kRB)) { ++arena; reload = true; }
        if (down(0, kLB)) { --arena; reload = true; }
        for (int i = 0; i < 2; ++i)
            if (down(i, kY)) {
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
                in[i].move = axis(pad[i].lx);
                in[i].aim_x = axis(pad[i].rx);
                in[i].aim_y = axis(pad[i].ry);
                in[i].jump = (pad[i].buttons & kA) != 0;
            }
            g.step(in);
            int s = g.take_sound();
            if (s >= 0) pending_sound = s;
            next += tick;
        }
        draw::frame(t, g, p);
        video.present(t);
    }
}
