#include "pack.h"

#include <cmath>
#include <cstring>

namespace pack {
namespace {

struct Reader {
    uint8_t* base;
    size_t size, at;
    bool ok;

    Reader(uint8_t* b, size_t s, size_t a) : base(b), size(s), at(a), ok(a <= s) {}

    uint32_t u32() {
        if (!ok || size - at < 4) { ok = false; return 0; }
        const uint8_t* p = base + at;
        at += 4;
        return uint32_t(p[0]) << 24 | uint32_t(p[1]) << 16 | uint32_t(p[2]) << 8 | p[3];
    }
    int i32() { return int(u32()); }
    float f32() {
        uint32_t u = u32();
        float f;
        std::memcpy(&f, &u, 4);
        if (!std::isfinite(f)) { ok = false; return 0; }
        return f;
    }
    void str(char* dst, size_t n) {
        if (!ok || size - at < n) { ok = false; dst[0] = 0; return; }
        std::memcpy(dst, base + at, n);
        dst[n] = 0;
        at += n;
    }
};

bool image(uint8_t* data, size_t size, uint32_t w, uint32_t h, uint32_t off, Image& img) {
    if (!w || !h || w > 4096 || h > 4096 || off % 4 || off > size || size - off < size_t(w) * h * 4) return false;
    img.w = int(w);
    img.h = int(h);
    img.px = reinterpret_cast<uint32_t*>(data + off);
#if __BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__
    for (size_t i = 0; i < size_t(w) * h; ++i) img.px[i] = __builtin_bswap32(img.px[i]);
#endif
    return true;
}

bool colliders(uint8_t* data, size_t size, uint32_t n, uint32_t off, std::vector<Collider>& out) {
    if (n > 256) return false;
    Reader r(data, size, off);
    out.resize(n);
    for (Collider& c : out) {
        c.flags = r.u32();
        c.n = r.i32();
        for (auto& v : c.v) { v[0] = r.f32(); v[1] = r.f32(); }
        c.friction = r.f32();
        c.bounce = r.f32();
        if (c.n < 3 || c.n > kMaxVerts) return false;
    }
    return r.ok;
}

}  // namespace

const char* parse(uint8_t* data, size_t size, Pack& out) {
    Reader r(data, size, 0);
    if (r.u32() != 0x58504B31) return "not an XPK1 file";
    if (r.u32() != 1) return "unsupported XPK version";
    if (r.u32() != size) return "truncated file";
    uint32_t np = r.u32(), op = r.u32(), na = r.u32(), oa = r.u32(), nw = r.u32(), ow = r.u32();
    uint32_t ns = r.u32(), os = r.u32();
    out.music = r.i32();
    if (!r.ok || !np || np > 32 || !na || na > 64 || !nw || nw > 128 || ns > 256) return "bad header counts";
    if (out.music >= int(ns)) return "bad music index";

    r = Reader(data, size, op);
    out.parts.resize(np);
    for (uint32_t i = 0; i < np; ++i) {
        Part& p = out.parts[i];
        r.str(p.name, 16);
        p.x = r.f32(); p.y = r.f32(); p.hw = r.f32(); p.hh = r.f32(); p.mass = r.f32(); p.gravity = r.f32();
        p.parent = r.i32();
        p.joint = r.i32();
        p.ax = r.f32(); p.ay = r.f32();
        p.limits = r.u32() != 0;
        p.lo = r.f32(); p.hi = r.f32();
        if (!r.ok || p.hw <= 0 || p.hh < 0 || p.mass <= 0) return "bad ragdoll part";
        if (p.parent >= int(np) || p.parent == int(i) || (p.joint && p.parent < 0)) return "bad ragdoll joint";
    }

    r = Reader(data, size, oa);
    out.arenas.resize(na);
    for (Arena& a : out.arenas) {
        r.str(a.name, 24);
        a.cx = r.f32(); a.cy = r.f32(); a.half_h = r.f32();
        uint32_t w = r.u32(), h = r.u32(), px = r.u32(), n = r.u32(), off = r.u32();
        if (!r.ok || a.half_h <= 0 || !image(data, size, w, h, px, a.img)) return "bad arena";
        if (!colliders(data, size, n, off, a.cols)) return "bad arena colliders";
    }

    r = Reader(data, size, ow);
    out.weapons.resize(nw);
    for (Weapon& w : out.weapons) {
        r.str(w.name, 24);
        w.hit_sound = r.i32();
        w.damage = r.f32(); w.choc_weapon = r.f32(); w.choc_head = r.f32(); w.choc_member = r.f32();
        w.choc_small = r.f32(); w.recollide = r.f32(); w.mass = r.f32(); w.ppu = r.f32();
        uint32_t iw = r.u32(), ih = r.u32(), px = r.u32(), n = r.u32(), off = r.u32();
        if (!r.ok || w.mass <= 0 || w.ppu <= 0 || w.hit_sound >= int(ns)) return "bad weapon";
        if (!image(data, size, iw, ih, px, w.img)) return "bad weapon image";
        if (!colliders(data, size, n, off, w.cols)) return "bad weapon colliders";
    }

    r = Reader(data, size, os);
    out.sounds.resize(ns);
    for (Sound& s : out.sounds) {
        r.str(s.name, 24);
        uint32_t off = r.u32();
        s.frames = r.u32();
        if (!r.ok || off > size || !s.frames || s.frames > (size - off) / 4) return "bad sound";
        s.pcm = data + off;
    }
    return nullptr;
}

}  // namespace pack
