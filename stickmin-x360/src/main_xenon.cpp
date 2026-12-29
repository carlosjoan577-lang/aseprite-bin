// Xbox 360 front end on libxenon: USB pack loading, pads, DAC, tiled framebuffer.
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <malloc.h>
#include <sys/stat.h>

extern "C" {
#include <console/console.h>
#include <input/input.h>
#include <libfat/fat.h>
#include <ppc/cache.h>
#include <ppc/timebase.h>
#include <time/time.h>
#include <usb/usbmain.h>
#include <xenon_soc/xenon_power.h>
#include <xenon_sound/sound.h>
#include <xenos/xenos.h>
int bdev_enum(int handle, const char** name);
}

#include "draw.h"
#include "mixer.h"

namespace {

// Same register block libxenon's console driver reads.
struct AtiInfo {
    uint32_t unknown1[4];
    uint32_t base;
    uint32_t unknown2[8];
    uint32_t width;
    uint32_t height;
} __attribute__((packed));

[[noreturn]] void halt(const char* what) {
    std::printf("\n%s\nPower off the console.\n", what);
    for (;;) mdelay(1000);
}

uint8_t* load_pack(size_t& size) {
    char path[64];
    for (int tries = 0; tries < 200; ++tries) {
        usb_do_poll();
        const char* dev;
        for (int h = bdev_enum(-1, &dev); h >= 0; h = bdev_enum(h, &dev)) {
            std::snprintf(path, sizeof path, "%s:/stick.xpk", dev);
            std::FILE* f = std::fopen(path, "rb");
            if (!f) continue;
            struct stat st;
            if (fstat(fileno(f), &st) || st.st_size <= 0) { std::fclose(f); continue; }
            size = size_t(st.st_size);
            std::printf("Loading %s (%u KB)\n", path, unsigned(size >> 10));
            uint8_t* d = static_cast<uint8_t*>(memalign(128, size));
            if (!d) halt("Not enough memory for the pack.");
            size_t at = 0;
            while (at < size) {
                size_t n = std::fread(d + at, 1, std::min(size - at, size_t(1) << 20), f);
                if (!n) halt("Read error on stick.xpk.");
                at += n;
            }
            std::fclose(f);
            return d;
        }
        if (tries % 20 == 0) fatInitDefault();
        mdelay(20);
    }
    halt("stick.xpk not found in the root of a FAT32 USB drive.");
}

// Framebuffer is made of 32x32 tiles; address swizzle as in libxenon's console_pset32.
void present(const draw::Target& t) {
    volatile AtiInfo* ai = reinterpret_cast<volatile AtiInfo*>(0xec806100u);
    uint32_t* fb = reinterpret_cast<uint32_t*>(uintptr_t(ai->base | 0x80000000u));
    int w = int(ai->width), h = int(ai->height), pitch = (w + 31) & ~31;
    static int xs[2048], xt[2048], ready_w = 0;
    if (w > 2048) w = 2048;
    if (ready_w != w) {
        for (int x = 0; x < w; ++x) {
            xs[x] = x * t.w / w;
            xt[x] = ((x >> 5) << 10) + (x & 3) + (((x & 31) >> 2) << 3);
        }
        ready_w = w;
    }
    for (int y = 0; y < h; ++y) {
        const uint32_t* src = &t.px[size_t(y * t.h / h) * t.w];
        int yt = (y >> 5) * 32 * pitch + ((y & 1) << 2) + (((y & 31) >> 1) << 6), flip = (y & 8) << 2;
        for (int x = 0; x < w; ++x) fb[(yt + xt[x]) ^ flip] = src[xs[x]];
    }
    memdcbst(fb, pitch * ((h + 31) & ~31) * 4);
}

float axis(int v) {
    float f = float(v) / 32767.0f;
    return f > -0.25f && f < 0.25f ? 0.0f : f;
}

}  // namespace

int main() {
    xenos_init(VIDEO_MODE_AUTO);
    console_init();
    xenon_make_it_faster(XENON_SPEED_FULL);
    usb_init();
    usb_do_poll();
    xenon_sound_init();

    size_t size = 0;
    uint8_t* data = load_pack(size);
    static pack::Pack p;
    if (const char* err = pack::parse(data, size, p)) halt(err);
    console_close();

    sim::Game g(p, uint32_t(mftb()));
    int arena = 0, weapon[2] = {0, 1};
    g.load(arena, weapon[0], weapon[1]);
    Mixer mixer(p);
    static uint8_t pcm[4096] __attribute__((aligned(128)));
    draw::Target t{};
    controller_data_s pad[2] = {}, old[2] = {};
    bool human[2] = {true, false};

    const uint64_t tick = uint64_t(PPC_TIMEBASE_FREQ) / 50;
    uint64_t next = mftb();
    for (;;) {
        usb_do_poll();
        for (int i = 0; i < 2; ++i) {
            old[i] = pad[i];
            get_controller_data(&pad[i], i);
        }
        if (pad[1].start) human[1] = true;  // player 2 joins; until then the AI plays
        if (pad[0].logo) xenon_smc_power_shutdown();

        bool reload = false;
        if (pad[0].rb && !old[0].rb) { ++arena; reload = true; }
        if (pad[0].lb && !old[0].lb) { --arena; reload = true; }
        for (int i = 0; i < 2; ++i)
            if (pad[i].y && !old[i].y) {
                weapon[0] = g.fighter(0).weapon_id;
                weapon[1] = g.fighter(1).weapon_id;
                ++weapon[i];
                reload = true;
            }
        if (reload) g.load(arena, weapon[0], weapon[1]);

        // Catch up at most 4 ticks so a slow frame cannot snowball.
        uint64_t now = mftb();
        if (now > next + 4 * tick) next = now - 4 * tick;
        while (next <= now) {
            sim::Input in[2];
            for (int i = 0; i < 2; ++i) {
                if (!human[i]) { in[i] = g.ai(i); continue; }
                in[i].move = axis(pad[i].s1_x);
                in[i].aim_x = axis(pad[i].s2_x);
                in[i].aim_y = axis(pad[i].s2_y);
                in[i].jump = pad[i].a != 0;
            }
            g.step(in);
            mixer.play(g.take_sound());
            next += tick;
        }

        while (xenon_sound_get_unplayed() < 48000 * 4 / 10 && xenon_sound_get_free() > int(sizeof pcm)) {
            mixer.mix(pcm, sizeof pcm / 4);
            xenon_sound_submit(pcm, sizeof pcm);
        }
        draw::frame(t, g, p);
        present(t);
    }
}
