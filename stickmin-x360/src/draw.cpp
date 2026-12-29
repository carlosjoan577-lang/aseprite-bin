#include "draw.h"

#include <algorithm>
#include <cmath>
#include <cstring>

namespace draw {
namespace {

constexpr uint32_t rgb(uint32_t r, uint32_t g, uint32_t b) { return b << 24 | g << 16 | r << 8; }
// Fighter colours are the port's choice; the original picks them from skins.
constexpr uint32_t kTeam[2] = {rgb(40, 130, 255), rgb(240, 50, 50)};
constexpr float kOutline = 0.09f;

struct View {
    float cx, cy, s, ox, oy;
    b2Vec2 at(b2Vec2 p) const { return b2Vec2(ox + (p.x - cx) * s, oy - (p.y - cy) * s); }
};

// Filled segment with round ends; a == b draws a disc.
void capsule(Target& t, b2Vec2 a, b2Vec2 b, float r, uint32_t c) {
    int x0 = std::max(0, int(std::floor(std::min(a.x, b.x) - r)));
    int x1 = std::min(t.w - 1, int(std::ceil(std::max(a.x, b.x) + r)));
    int y0 = std::max(0, int(std::floor(std::min(a.y, b.y) - r)));
    int y1 = std::min(t.h - 1, int(std::ceil(std::max(a.y, b.y) + r)));
    b2Vec2 d = b - a;
    float len2 = b2Dot(d, d), inv = len2 > 0 ? 1 / len2 : 0;
    for (int y = y0; y <= y1; ++y) {
        uint32_t* row = &t.px[size_t(y) * t.w];
        for (int x = x0; x <= x1; ++x) {
            b2Vec2 p(x + 0.5f - a.x, y + 0.5f - a.y);
            float k = b2Clamp(b2Dot(p, d) * inv, 0.0f, 1.0f);
            b2Vec2 q = p - k * d;
            if (b2Dot(q, q) <= r * r) row[x] = c;
        }
    }
}

void sprite(Target& t, const View& v, const pack::Image& img, float ppu, const b2Transform& xf) {
    b2Vec2 c = v.at(xf.p);
    float half = 0.5f * std::sqrt(float(img.w * img.w + img.h * img.h)) / ppu * v.s;
    int x0 = std::max(0, int(c.x - half)), x1 = std::min(t.w - 1, int(c.x + half));
    int y0 = std::max(0, int(c.y - half)), y1 = std::min(t.h - 1, int(c.y + half));
    float k = ppu / v.s, dux = xf.q.c * k, dvx = xf.q.s * k;
    for (int y = y0; y <= y1; ++y) {
        uint32_t* row = &t.px[size_t(y) * t.w];
        float dx = x0 + 0.5f - c.x, dy = c.y - (y + 0.5f);
        float u = (dx * xf.q.c + dy * xf.q.s) * k + img.w * 0.5f;
        float w = img.h * 0.5f - (dy * xf.q.c - dx * xf.q.s) * k;
        for (int x = x0; x <= x1; ++x, u += dux, w += dvx) {
            if (u < 0 || w < 0 || u >= img.w || w >= img.h) continue;
            uint32_t s = img.px[size_t(int(w)) * img.w + int(u)], a = s & 255;
            if (!a) continue;
            if (a == 255) { row[x] = s & ~255u; continue; }
            // premultiplied source over
            uint32_t d = row[x], ia = 255 - a, out = 0;
            for (int sh = 8; sh < 32; sh += 8)
                out |= std::min(255u, (s >> sh & 255) + ((d >> sh & 255) * ia + 127) / 255) << sh;
            row[x] = out;
        }
    }
}

void rect(Target& t, int x, int y, int w, int h, uint32_t c) {
    for (int j = std::max(0, y); j < std::min(t.h, y + h); ++j)
        for (int i = std::max(0, x); i < std::min(t.w, x + w); ++i) t.px[size_t(j) * t.w + i] = c;
}

}  // namespace

void frame(Target& t, const sim::Game& g, const pack::Pack& p) {
    const pack::Arena& a = g.arena();
    t.w = a.img.w;
    t.h = a.img.h;
    t.px.resize(size_t(t.w) * t.h);
    std::memcpy(t.px.data(), a.img.px, t.px.size() * 4);
    View v{a.cx, a.cy, t.h / (2 * a.half_h), t.w * 0.5f, t.h * 0.5f};

    for (int i = 0; i < sim::kPlayers; ++i) {
        const sim::Fighter& f = g.fighter(i);
        const pack::Weapon& w = p.weapons[f.weapon_id];
        for (int pass = 0; pass < 2; ++pass) {
            for (size_t k = 0; k < p.parts.size(); ++k) {
                const pack::Part& q = p.parts[k];
                const b2Body* b = f.parts[k];
                float r = (q.hw + (pass ? 0 : kOutline)) * v.s;
                capsule(t, v.at(b->GetWorldPoint(b2Vec2(0, q.hh))), v.at(b->GetWorldPoint(b2Vec2(0, -q.hh))), r,
                        pass ? kTeam[i] : rgb(0, 0, 0));
            }
        }
        sprite(t, v, w.img, w.ppu, f.weapon->GetTransform());

        int bw = t.w * 35 / 100, x = i ? t.w - t.w / 20 - bw : t.w / 20, y = t.h / 18;
        rect(t, x - 3, y - 3, bw + 6, 26, rgb(0, 0, 0));
        int fill = int(bw * f.hp);
        rect(t, i ? x : x + bw - fill, y, fill, 20, kTeam[i]);
        for (int n = 0; n < std::min(f.wins, 10); ++n)
            rect(t, i ? x + n * 18 : x + bw - 12 - n * 18, y + 30, 12, 12, rgb(255, 210, 40));
    }
}

}  // namespace draw
