// Headless harness: runs AI vs AI, writes PPM frames and a state hash. Built natively and for big-endian PowerPC.
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>

#include "draw.h"
#include "mixer.h"

static int usage(int rc) {
    std::fprintf(rc ? stderr : stdout,
                 "usage: stick-host PACK [--arena N] [--w0 N] [--w1 N] [--ticks N] [--every N --out PREFIX]\n"
                 "                  [--wav FILE] [--seed N] [--list]\n"
                 "exit: 0 ok, 1 bad pack or unstable simulation, 2 usage\n");
    return rc;
}

int main(int argc, char** argv) {
    const char *path = nullptr, *out = nullptr, *wav = nullptr;
    int arena = 0, w0 = 0, w1 = 1, ticks = 1000, every = 0, seed = 1;
    bool list = false;
    for (int i = 1; i < argc; ++i) {
        std::string a = argv[i];
        auto num = [&](int& v) {
            char* end;
            if (++i >= argc) return false;
            v = int(std::strtol(argv[i], &end, 10));
            return *argv[i] && !*end;
        };
        bool ok = true;
        if (a == "--help") return usage(0);
        else if (a == "--list") list = true;
        else if (a == "--arena") ok = num(arena);
        else if (a == "--w0") ok = num(w0);
        else if (a == "--w1") ok = num(w1);
        else if (a == "--ticks") ok = num(ticks);
        else if (a == "--every") ok = num(every);
        else if (a == "--seed") ok = num(seed);
        else if (a == "--out") ok = ++i < argc && (out = argv[i]);
        else if (a == "--wav") ok = ++i < argc && (wav = argv[i]);
        else if (a[0] != '-' && !path) path = argv[i];
        else ok = false;
        if (!ok) return usage(2);
    }
    if (!path || every < 0 || (every && !out)) return usage(2);

    std::FILE* f = std::fopen(path, "rb");
    if (!f) { std::perror(path); return 1; }
    std::fseek(f, 0, SEEK_END);
    long size = std::ftell(f);
    std::rewind(f);
    std::vector<uint32_t> buf(size_t(size) / 4 + 1);
    bool got = std::fread(buf.data(), 1, size_t(size), f) == size_t(size);
    std::fclose(f);
    pack::Pack p;
    const char* err = got ? pack::parse(reinterpret_cast<uint8_t*>(buf.data()), size_t(size), p) : "short read";
    if (err) { std::fprintf(stderr, "%s: %s\n", path, err); return 1; }
    if (list) {
        for (size_t i = 0; i < p.arenas.size(); ++i) std::printf("arena %zu %s\n", i, p.arenas[i].name);
        for (size_t i = 0; i < p.weapons.size(); ++i)
            std::printf("weapon %zu %s damage=%.4f mass=%.2f\n", i, p.weapons[i].name, p.weapons[i].damage, p.weapons[i].mass);
        return 0;
    }

    sim::Game g(p, uint32_t(seed));
    g.load(arena, w0, w1);
    Mixer mixer(p);
    std::vector<uint8_t> pcm(960 * 4);
    std::FILE* wf = wav ? std::fopen(wav, "wb") : nullptr;
    draw::Target t{};
    int hits = 0;
    for (int n = 0; n < ticks; ++n) {
        sim::Input in[2] = {g.ai(0), g.ai(1)};
        g.step(in);
        int s = g.take_sound();
        if (s >= 0) { ++hits; mixer.play(s); }
        if (wf) { mixer.mix(pcm.data(), 960); std::fwrite(pcm.data(), 1, pcm.size(), wf); }
        for (int i = 0; i < 2; ++i)
            for (const b2Body* b : g.fighter(i).parts)
                if (!b->GetPosition().IsValid()) { std::fprintf(stderr, "tick %d: non-finite body\n", n); return 1; }
        if (every && n % every == 0) {
            draw::frame(t, g, p);
            std::string name = std::string(out) + std::to_string(n / every) + ".ppm";
            std::FILE* o = std::fopen(name.c_str(), "wb");
            if (!o) { std::perror(name.c_str()); return 1; }
            std::fprintf(o, "P6 %d %d 255\n", t.w, t.h);
            std::vector<uint8_t> rgb;
            for (uint32_t c : t.px) { rgb.push_back(c >> 8); rgb.push_back(c >> 16); rgb.push_back(c >> 24); }
            std::fwrite(rgb.data(), 1, rgb.size(), o);
            std::fclose(o);
        }
    }
    if (wf) std::fclose(wf);
    std::printf("arena=%s ticks=%d hits=%d wins=%d:%d hash=%08x\n", g.arena().name, ticks, hits, g.fighter(0).wins,
                g.fighter(1).wins, g.hash());
    return 0;
}
