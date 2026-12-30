// Host driver of the recompiled menu: menu_host menu.xpk code.xpk [+seconds | path | shot:file.ppm | hash:name | verify:seconds | dump | fight | targets]...
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <iterator>

#ifdef STICK_VULKAN
#include "gpu/gpu.h"
#include "gpu/shot.h"
#endif
#include "vm/unity.h"

static std::FILE* art;
static bool fetch(uint32_t at, uint8_t* out, size_t size) { return art && !std::fseek(art, long(at), SEEK_SET) && std::fread(out, 1, size, art) == size; }

static std::vector<uint8_t> file(const char* p) {
    std::ifstream f(p, std::ios::binary);
    return {std::istreambuf_iterator<char>(f), {}};
}

static const char* saved;  // STICK_SAVE=file keeps the progress between runs, like the console does
static bool keep(const uint8_t* d, size_t n) {
    std::FILE* f = std::fopen(saved, "wb");
    const bool ok = f && std::fwrite(d, 1, n, f) == n;
    if (f) std::fclose(f);
    return ok;
}

int main(int argc, char** argv) {
    if (argc < 3) { std::fprintf(stderr, "usage: %s menu.xpk code.xpk [+seconds | object path | shot:out.ppm | dump | fight | targets]...\n", argv[0]); return 2; }
    auto a = file(argv[1]), b = file(argv[2]);
    ui::Menu menu;
    vm::report = [](const char* s) { std::puts(s); };
    const char* e = menu.parse(a.data(), a.size());
    if (!e) e = vm::load(b.data(), b.size());
    if (!e) {
        unity::fixed_random = true;
        if ((saved = std::getenv("STICK_SAVE"))) {
            auto d = file(saved);
            if (!d.empty() && !unity::restore(d.data(), d.size())) std::fputs("unreadable save\n", stderr);
            unity::save = keep;
        }
        e = unity::start(menu);
    }
    if (e) { std::fprintf(stderr, "%s\n", e); return 1; }
    { std::string p = argv[1]; size_t cut = p.rfind('/'); art = std::fopen(((cut == std::string::npos ? "" : p.substr(0, cut + 1)) + "art.xpk").c_str(), "rb"); }
    menu.fetch = fetch;
    draw::Target t;
    int bad = 0;
    for (int i = 3; i < argc; ++i) {
        const char* s = argv[i];
        if (*s == '+') { for (int n = int(std::atof(s + 1) * 30 + 0.5); n > 0; --n) unity::step(1.0f / 30); }
        else if (!std::strcmp(s, "back")) unity::resume();
        else if (!std::strncmp(s, "stick:", 6)) { int pad = 0; float x = 0, y = 0; std::sscanf(s + 6, "%d,%f,%f", &pad, &x, &y); unity::stick(pad, x, y); }
        else if (!std::strncmp(s, "random", 6)) unity::fixed_random = false;
        else if (!std::strcmp(s, "ad")) { if (!unity::ad()) { std::puts("NOT FOUND ad"); bad = 1; } unity::ad_done(); }
        else if (!std::strcmp(s, "buttons")) unity::buttons();
        else if (!std::strncmp(s, "poke:", 5)) {  // poke:GameManager,184,5
            char name[80]; unsigned at = 0; int v = 0;
            if (std::sscanf(s + 5, "%79[^,],%u,%i", name, &at, &v) != 3 || !unity::poke(name, at, uint32_t(v))) { std::printf("NOT FOUND %s\n", s); bad = 1; }
        }
        else if (!std::strncmp(s, "peek:", 5)) {
            char name[80]; unsigned at = 0; uint32_t v = 0;
            if (std::sscanf(s + 5, "%79[^,],%u", name, &at) != 2 || !unity::peek(name, at, v)) { std::printf("NOT FOUND %s\n", s); bad = 1; continue; }
            float f; std::memcpy(&f, &v, 4);
            std::printf("peek %s %d %g\n", s + 5, int(v), double(f));
        }
        else if (!std::strncmp(s, "play:", 5)) {  // play:seconds,seed : restless players on all pads
            float secs = 0; unsigned seed = 1;
            std::sscanf(s + 5, "%f,%u", &secs, &seed);
            auto roll = [&](unsigned n) { seed = seed * 1103515245u + 12345u; return (seed >> 16) % n; };
            int left[4] = {};
            for (int n = int(secs * 30); n > 0; --n) {
                for (int p = 0; p < 4; ++p) if (--left[p] <= 0) {
                    float a = float(roll(16)) * 0.3926991f;
                    bool rest = !roll(5);
                    left[p] = 3 + int(roll(25));
                    unity::stick(p, rest ? 0 : std::cos(a), rest ? 0 : std::sin(a));
                }
                unity::step(1.0f / 30);
            }
            for (int p = 0; p < 4; ++p) unity::stick(p, 0, 0);
        }
        else if (!std::strcmp(s, "fight")) {  // what GO asked for; then back to the menu
            if (!unity::scene()) { std::puts("no fight requested"); bad = 1; continue; }
            unity::Fight f = unity::fight();
            std::printf("fight arena=%s left=%s:%d right=%s:%d\n", f.arena ? f.arena : "?", f.weapon[0] ? f.weapon[0] : "?", f.human[0], f.weapon[1] ? f.weapon[1] : "?", f.human[1]);
            unity::resume();
        }
        else if (!std::strcmp(s, "dump")) unity::dump();
        else if (!std::strcmp(s, "targets")) { std::vector<std::pair<float, float>> v; unity::targets(v); for (auto& p : v) std::printf("target %.0f %.0f\n", double(p.first), double(p.second)); }
        else if (!std::strncmp(s, "hash:", 5)) {  // of the current frame, as the self test of the XEX prints it
            menu.render(t);
            uint32_t h = 2166136261u;
            for (uint32_t v : t.px) h = (h ^ v) * 16777619u;
            std::printf("menu=%s hash=%08x\n", s + 5, unsigned(h));
        }
        else if (!std::strncmp(s, "verify:", 7)) {  // partial redraws against full ones; prints how much was repainted
            long area = 0, frames = 0, wrong = 0;
            menu.render(t);
            for (int n = int(std::atof(s + 7) * 30 + 0.5); n > 0; --n, ++frames) {
                unity::step(1.0f / 30);
                ui::Surface work;
                for (int i = 0, jobs = menu.begin(t); i < jobs; ++i) { menu.run(t, i, work); area += menu.pixels(i); }
                draw::Target whole{};
                menu.render(whole);
                if (whole.px != t.px) ++wrong;
            }
            std::printf("verify %ld frames, %ld wrong, %.1f%% repainted\n", frames, wrong, double(area) / double(frames) / 9216);
            bad |= wrong != 0;
        }
        else if (!std::strncmp(s, "bench:", 6)) {  // milliseconds per frame of the game and of the painting
            using clock = std::chrono::steady_clock;
            double game = 0, paint = 0, worst = 0;
            const int frames = int(std::atof(s + 6) * 30);
            for (int n = 0; n < frames; ++n) {
                auto t0 = clock::now();
                unity::step(1.0f / 30);
                auto t1 = clock::now();
                menu.render(t);
                auto t2 = clock::now();
                const double g = std::chrono::duration<double, std::milli>(t1 - t0).count();
                game += g; worst = std::max(worst, g);
                paint += std::chrono::duration<double, std::milli>(t2 - t1).count();
            }
            std::printf("bench game %.2f ms (worst %.2f), painting %.2f ms\n", game / frames, worst, paint / frames);
        }
#ifdef STICK_VULKAN
        else if (!std::strncmp(s, "vk:", 3)) {  // the same frame by both renderers: writes the GPU's, reports how they differ
            draw::Target v;
            const char* why = gpu::shot(menu, v);
            if (why) { std::printf("vulkan: %s\n", why); return 1; }
            menu.dirty = true;
            menu.render(t);
            uint64_t sum = 0;
            int far = 0, most = 0;
            for (size_t k = 0; k < t.px.size(); ++k) {
                int d = 0;
                for (int b = 8; b < 32; b += 8) { const int e = std::abs(int(t.px[k] >> b & 255) - int(v.px[k] >> b & 255)); sum += uint32_t(e); d = std::max(d, e); }
                most = std::max(most, d);
                far += d > 24;
            }
            const gpu::Stats g = gpu::stats();
            std::printf("vulkan %s: mean difference %.3f, most %d, %.2f%% of the pixels past 24; %u triangles, %u draws, %u textures, %.1f MB, %u loaded\n", s + 3,
                        double(sum) / double(t.px.size() * 3), most, 100.0 * far / double(t.px.size()), g.corners / 3, g.draws, g.textures, double(g.bytes) / 1048576, g.loads);
            for (int which = 0; which < 2; ++which) {
                std::FILE* f = std::fopen((std::string(s + 3) + (which ? ".cpu.ppm" : "")).c_str(), "wb");
                if (!f) return 1;
                std::fprintf(f, "P6\n%d %d\n255\n", t.w, t.h);
                for (uint32_t p : (which ? t : v).px) { std::fputc(p >> 8 & 255, f); std::fputc(p >> 16 & 255, f); std::fputc(p >> 24, f); }
                std::fclose(f);
            }
        }
#endif
        else if (!std::strncmp(s, "shot:", 5)) {
            auto t0 = std::chrono::steady_clock::now();
            menu.render(t);
            std::fprintf(stderr, "render %.1f ms\n", std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - t0).count());
            std::FILE* f = std::fopen(s + 5, "wb");
            if (!f) return 1;
            std::fprintf(f, "P6\n%d %d\n255\n", t.w, t.h);
            for (uint32_t p : t.px) { std::fputc(p >> 8 & 255, f); std::fputc(p >> 16 & 255, f); std::fputc(p >> 24, f); }
            std::fclose(f);
        } else if (!unity::press(s)) { std::printf("NOT FOUND %s\n", s); bad = 1; }
    }
    return bad;
}
