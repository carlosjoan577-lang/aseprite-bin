#include "ui.h"

#include <algorithm>
#include <cmath>
#include <cstdlib>
#include <cstring>

namespace ui {
namespace {

constexpr int kW = 1280, kH = 720, kBand = 48;
constexpr float kWorldScale = kH / 10.0f;  // orthographic camera, half height 5
constexpr float kCanvasDepth = 829.25f;  // camera at -10, canvases 839.25 in front of it

uint32_t be32(const uint8_t* p) { return uint32_t(p[0]) << 24 | uint32_t(p[1]) << 16 | uint32_t(p[2]) << 8 | p[3]; }

struct Reader {
    const uint8_t *p, *end;
    bool ok = true;
    uint32_t u32() {
        if (end - p < 4) { ok = false; return 0; }
        p += 4;
        return be32(p - 4);
    }
    int i32() { return int(u32()); }
    float f32() {
        uint32_t u = u32();
        float f;
        std::memcpy(&f, &u, 4);
        if (!std::isfinite(f)) { ok = false; return 0; }
        return f;
    }
};

inline uint32_t mul255(uint32_t a, uint32_t b) { uint32_t t = a * b + 128; return (t + (t >> 8)) >> 8; }

// Framebuffer words are B<<24 | G<<16 | R<<8; sources carry premultiplied alpha in the low byte.
inline void over(uint32_t& dst, uint32_t s) {
    uint32_t ia = 255 - (s & 255);
    if (!ia) { dst = s & ~255u; return; }
    uint32_t rb = (dst >> 8 & 0x00FF00FF) * ia + 0x00800080;
    rb = ((rb + (rb >> 8 & 0x00FF00FF)) >> 8 & 0x00FF00FF) + (s >> 8 & 0x00FF00FF);
    uint32_t g = mul255(dst >> 16 & 255, ia) + (s >> 16 & 255);
    dst = std::min(255u, rb >> 16) << 24 | std::min(255u, g) << 16 | std::min(255u, rb & 0xFFFF) << 8;
}

inline uint32_t modulate(uint32_t c, uint32_t r, uint32_t g, uint32_t b, uint32_t a) {
    return mul255(c >> 24, b) << 24 | mul255(c >> 16 & 255, g) << 16 | mul255(c >> 8 & 255, r) << 8 | mul255(c & 255, a);
}

inline uint32_t mix(uint32_t a, uint32_t b, uint32_t f) {  // f in 0..256
    uint32_t e = (((a & 0x00FF00FF) * (256 - f) + (b & 0x00FF00FF) * f) >> 8) & 0x00FF00FF;
    uint32_t o = ((a >> 8 & 0x00FF00FF) * (256 - f) + (b >> 8 & 0x00FF00FF) * f) & 0xFF00FF00;
    return e | o;
}


Tint tint_of(uint32_t rgba, uint32_t node) {
    auto ch = [&](int s) { return mul255(rgba >> s & 255, node >> s & 255); };
    uint32_t a = ch(0);
    return {mul255(ch(24), a), mul255(ch(16), a), mul255(ch(8), a), a};
}

struct Quad { float x, y, w, h, u0, v0, u1, v1; };  // local rect (y up) and texel rect (v down, v0 = top)

bool bounds(const Affine& m, float x, float y, float w, float h, const Clip& c, Clip& out) {
    float xs[4] = {m.px(x, y), m.px(x + w, y), m.px(x, y + h), m.px(x + w, y + h)};
    float ys[4] = {m.py(x, y), m.py(x + w, y), m.py(x, y + h), m.py(x + w, y + h)};
    float lx = *std::min_element(xs, xs + 4), hx = *std::max_element(xs, xs + 4);
    float ly = *std::min_element(ys, ys + 4), hy = *std::max_element(ys, ys + 4);
    if (!(hx > c.x0 && lx < c.x1 && hy > c.y0 && ly < c.y1)) return false;
    // pixel centres covered, as the rasterizer of the original counts them
    out.x0 = std::max(c.x0, int(std::ceil(std::max(lx, -1.0f) - 0.5f)));
    out.y0 = std::max(c.y0, int(std::ceil(std::max(ly, -1.0f) - 0.5f)));
    out.x1 = std::min(c.x1, int(std::ceil(std::min(hx, 4096.0f) - 0.5f)));
    out.y1 = std::min(c.y1, int(std::ceil(std::min(hy, 4096.0f) - 0.5f)));
    return out.x0 < out.x1 && out.y0 < out.y1;
}

// Union of everything an item touches; painting with px == null only measures.
inline bool measured(Surface& t, const Clip& b) {
    if (t.px) return false;
    Clip& o = t.box;
    o = o.x0 >= o.x1 ? b : Clip{std::min(o.x0, b.x0), std::min(o.y0, b.y0), std::max(o.x1, b.x1), std::max(o.y1, b.y1)};
    return true;
}

// --- recording for a GPU

void put(Corner*& o, float x, float y, float u, float v, uint32_t rgba) {
    o->x = x * (2.0f / kW) - 1; o->y = y * (2.0f / kH) - 1; o->u = u; o->v = v;
    for (int i = 0; i < 4; ++i) o->color[i] = uint8_t(rgba >> (24 - 8 * i));
    ++o;
}

Corner* room(Stream& s, int image, int font, int style, const Clip& clip, uint32_t corners) {
    Batch* b = s.batches.empty() ? nullptr : &s.batches.back();
    const uint32_t at = uint32_t(s.corners.size());
    if (!b || b->image != image || b->font != font || b->style != style || b->clip.x0 != clip.x0 || b->clip.y0 != clip.y0 || b->clip.x1 != clip.x1 || b->clip.y1 != clip.y1) {
        s.batches.push_back({image, font, style, clip, at, 0});
        b = &s.batches.back();
    }
    b->count += corners;
    s.corners.resize(at + corners);
    return &s.corners[at];
}

void quad(Corner* o, const Affine& m, const Quad& q, float iu, float iv, uint32_t rgba) {
    static const uint8_t order[6] = {0, 1, 2, 1, 3, 2};
    for (int k : order) {
        const float x = k & 1 ? q.x + q.w : q.x, y = k & 2 ? q.y + q.h : q.y;
        put(o, m.px(x, y), m.py(x, y), (k & 1 ? q.u1 : q.u0) * iu, (k & 2 ? q.v0 : q.v1) * iv, rgba);
    }
}

// What an image is painted from: its number for the GPU, or one of its levels.
struct Paint { int index; float w, h; const Bitmap* level; };

void blit(Surface& t, const Affine& m, const Quad& q, const Paint* from, const Tint& c, const Clip& clip) {
    if (!c.a || q.w == 0 || q.h == 0) return;
    Clip b;
    if (!bounds(m, q.x, q.y, q.w, q.h, clip, b)) return;
    if (t.out) {
        quad(room(*t.out, from ? from->index : -1, -1, -1, clip, 6), m, q, from ? 1 / from->w : 0, from ? 1 / from->h : 0, c.r << 24 | c.g << 16 | c.b << 8 | c.a);
        return;
    }
    if (measured(t, b)) return;
    const Bitmap* img = from ? from->level : nullptr;
    const float texel = img ? float(img->w) / from->w : 1;
    float det = m.a * m.d - m.b * m.c;
    if (std::fabs(det) < 1e-12f) return;
    float ia = m.d / det, ib = -m.b / det, ic = -m.c / det, id = m.a / det;
    // s,t run 0..1 over the quad
    float dsx = ia / q.w, dtx = ib / q.h, dsy = ic / q.w;
    auto at = [&](float x, float y, float& s, float& tt) {
        x -= m.x; y -= m.y;
        s = (ia * x + ic * y - q.x) / q.w;
        tt = (ib * x + id * y - q.y) / q.h;
    };
    bool plain = c.r == 255 && c.g == 255 && c.b == 255 && c.a == 255;
    uint32_t solid = c.b << 24 | c.g << 16 | c.r << 8 | c.a;
    bool aligned = dtx == 0 && dsy == 0;
    float su = (q.u1 - q.u0) * texel, sv = (q.v0 - q.v1) * texel, ou = q.u0 * texel, ov = q.v1 * texel;
    // Rows are stepped from the quad's own left edge, not the clip's, so a partial redraw gives the same pixels.
    float left = std::min({m.px(q.x, q.y), m.px(q.x + q.w, q.y), m.px(q.x, q.y + q.h), m.px(q.x + q.w, q.y + q.h)});
    int bx = int(std::ceil(std::max(left, -4096.0f) - 0.5f));
    for (int y = b.y0; y < b.y1; ++y) {
        uint32_t* row = t.px + size_t(y) * t.w;
        float s0, v0f;
        at(bx + 0.5f, y + 0.5f, s0, v0f);
        if (aligned && (v0f < 0 || v0f >= 1)) continue;
        auto inside = [&](int x) {
            float s = s0 + float(x - bx) * dsx, v = v0f + float(x - bx) * dtx;
            return s >= 0 && s < 1 && v >= 0 && v < 1;
        };
        if (!img) {
            for (int x = b.x0; x < b.x1; ++x)
                if (aligned || inside(x)) over(row[x], solid);
            continue;
        }
        // 16.16 texel coordinates; bilinear with clamping
        int du = int(dsx * su * 65536), dv = int(dtx * sv * 65536);
        int fu = int((ou + s0 * su - 0.5f) * 65536) + du * (b.x0 - bx), fv = int((ov + v0f * sv - 0.5f) * 65536) + dv * (b.x0 - bx);
        int mx = img->w - 1, my = img->h - 1;
        for (int x = b.x0; x < b.x1; ++x, fu += du, fv += dv) {
            if (!aligned && !inside(x)) continue;
            int u = fu >> 16, w = fv >> 16;
            int u0 = std::min(mx, std::max(0, u)), u1 = std::min(mx, std::max(0, u + 1));
            int v0 = std::min(my, std::max(0, w)), v1 = std::min(my, std::max(0, w + 1));
            const uint32_t *r0 = img->px + size_t(v0) * img->w, *r1 = img->px + size_t(v1) * img->w;
            uint32_t p00 = r0[u0], p01 = r0[u1], p10 = r1[u0], p11 = r1[u1], px;
            if (p00 == p01 && p00 == p10 && p00 == p11) px = p00;
            else {
                uint32_t f = uint32_t(fu >> 8 & 255), g = uint32_t(fv >> 8 & 255);
                px = mix(mix(p00, p01, f), mix(p10, p11, f), g);
            }
            if (!(px & 255)) continue;
            over(row[x], plain ? px : modulate(px, c.r, c.g, c.b, c.a));
        }
    }
}

float sat(float v) { return v < 0 ? 0 : v > 1 ? 1 : v; }

// TextMeshPro/Distance Field, pixel stage, with everything constant over a glyph run folded in.
struct SdfStyle {
    float face[4], line[4], under[4];  // rgb premultiplied by a
    float scale, bias, outline, soft, outline_alpha, uscale, ubias, ux, uy, alpha;
    bool underlay;
};

SdfStyle sdf_style(const Material& mt, const Font& f, uint32_t color, float px_per_texel, bool bold) {
    SdfStyle s{};
    s.scale = px_per_texel * f.grad * (mt.sharpness + 1);
    float weight = ((bold ? mt.weight_bold : mt.weight_normal) / 4 + mt.dilate) * mt.ratio_a * 0.5f;
    s.bias = 0.5f - weight + 0.5f / s.scale;
    s.outline = mt.outline_width * mt.ratio_a * s.scale;
    s.soft = mt.outline_soft * mt.ratio_a * s.scale;
    s.outline_alpha = std::sqrt(std::min(1.0f, s.outline));
    s.uscale = s.scale / (1 + mt.under_soft * mt.ratio_c * s.scale);
    s.ubias = (0.5f - weight) * s.uscale - 0.5f - mt.under_dilate * mt.ratio_c * 0.5f * s.uscale;
    s.ux = -mt.under_x * mt.ratio_c * f.grad;
    s.uy = mt.under_y * mt.ratio_c * f.grad;  // texel rows run downwards here
    s.underlay = mt.has_underlay;
    s.alpha = float(color & 255) / 255;
    for (int i = 0; i < 3; ++i) {
        int sh = 24 - 8 * i;
        float fa = float(mt.face & 255) / 255, la = float(mt.outline & 255) / 255, ua = float(mt.underlay & 255) / 255;
        s.face[i] = float(mt.face >> sh & 255) / 255 * float(color >> sh & 255) / 255 * fa;
        s.line[i] = float(mt.outline >> sh & 255) / 255 * la;
        s.under[i] = float(mt.underlay >> sh & 255) / 255 * ua;
        s.face[3] = fa; s.line[3] = la; s.under[3] = ua;
    }
    return s;
}

void use(Surface& t, const Font& f, const SdfStyle& s) {
    if (!t.out) return;
    TextStyle o{};
    for (int i = 0; i < 4; ++i) { o.face[i] = s.face[i]; o.line[i] = s.line[i]; o.under[i] = s.underlay ? s.under[i] : 0; }
    o.scale = s.scale; o.bias = s.bias; o.outline = s.outline; o.soft = s.soft; o.outline_alpha = s.outline_alpha;
    o.uscale = s.uscale; o.ubias = s.ubias; o.has_under = s.underlay; o.ux = s.ux / float(f.w); o.uy = s.uy / float(f.h); o.alpha = s.alpha;
    std::vector<TextStyle>& all = t.out->styles;
    if (all.empty() || std::memcmp(&all.back(), &o, sizeof o)) all.push_back(o);
}

float sample8(const Font& f, float u, float v) {
    u -= 0.5f; v -= 0.5f;
    int x = int(std::floor(u)), y = int(std::floor(v));
    float fx = u - x, fy = v - y;
    auto px = [&](int i, int j) {
        i = std::min(f.w - 1, std::max(0, i)); j = std::min(f.h - 1, std::max(0, j));
        return float(f.px[size_t(j) * f.w + i]);
    };
    float a = px(x, y) * (1 - fx) + px(x + 1, y) * fx, b = px(x, y + 1) * (1 - fx) + px(x + 1, y + 1) * fx;
    return (a * (1 - fy) + b * fy) * (1.0f / 255);
}

// (x, y): pen position on the baseline, k: local units per atlas texel, shear: italics.
void glyph(Surface& t, const Affine& m, const Font& f, int font, const Glyph& g, float x, float y, float k, float shear,
           const SdfStyle& s, const Clip& clip) {
    if (g.w <= 0 || g.h <= 0) return;
    float pad = f.grad - 1;
    Affine n = m * Affine{k, 0, shear * k, k, x, y};
    float lx = g.bx - pad, ly = g.by - g.h - pad, lw = g.w + 2 * pad, lh = g.h + 2 * pad;
    Clip b;
    if (!bounds(n, lx, ly, lw, lh, clip, b)) return;
    if (t.out) {
        quad(room(*t.out, -1, font, int(t.out->styles.size()) - 1, clip, 6), n, {lx, ly, lw, lh, g.u - pad, g.v - pad, g.u - pad + lw, g.v - pad + lh}, 1.0f / f.w, 1.0f / f.h, ~0u);
        return;
    }
    if (measured(t, b)) return;
    float det = n.a * n.d - n.b * n.c;
    if (std::fabs(det) < 1e-12f) return;
    float ia = n.d / det, ib = -n.b / det, ic = -n.c / det, id = n.a / det;
    float low = std::min(0.5f - s.outline / s.scale / 2, s.underlay ? s.ubias / s.uscale : 1.0f) - 1 / s.scale;
    for (int py = b.y0; py < b.y1; ++py) {
        uint32_t* row = t.px + size_t(py) * t.w;
        for (int px = b.x0; px < b.x1; ++px) {
            float dx = px + 0.5f - n.x, dy = py + 0.5f - n.y;
            float u = ia * dx + ic * dy - lx, v = ib * dx + id * dy - ly;
            if (u < 0 || v < 0 || u >= lw || v >= lh) continue;
            float tu = g.u - pad + u, tv = g.v - pad + lh - v;
            float c = sample8(f, tu, tv);
            float uc = 0;
            if (s.underlay) uc = sample8(f, tu + s.ux, tv + s.uy);
            if (c < low && uc < low) continue;
            float d = (s.bias - c) * s.scale;
            float fa = 1 - sat((d - s.outline * 0.5f + s.soft * 0.5f) / (1 + s.soft));
            float la = sat(d + s.outline * 0.5f) * s.outline_alpha;
            float o[4];
            for (int i = 0; i < 4; ++i) o[i] = (s.face[i] + (s.line[i] - s.face[i]) * la) * fa;
            if (s.underlay) {
                float w = sat(uc * s.uscale - s.ubias) * (1 - o[3]);
                for (int i = 0; i < 4; ++i) o[i] += s.under[i] * w;
            }
            uint32_t a = uint32_t(o[3] * s.alpha * 255 + 0.5f);
            if (!a) continue;
            auto q = [&](float v8) { return std::min(a, uint32_t(v8 * s.alpha * 255 + 0.5f)); };
            over(row[px], q(o[2]) << 24 | q(o[1]) << 16 | q(o[0]) << 8 | a);
        }
    }
}

uint32_t utf8(const char*& p) {
    uint8_t c = uint8_t(*p++);
    if (c < 0x80) return c;
    int n = c >= 0xF0 ? 3 : c >= 0xE0 ? 2 : 1;
    uint32_t v = c & (0x3F >> n);
    while (n-- && (uint8_t(*p) & 0xC0) == 0x80) v = v << 6 | (uint8_t(*p++) & 0x3F);
    return v;
}

int hex(char c) { return c >= '0' && c <= '9' ? c - '0' : (c | 32) >= 'a' && (c | 32) <= 'f' ? (c | 32) - 'a' + 10 : -1; }

void decode(const std::string& text, uint32_t color, bool bold, bool rich, std::vector<Char>& out) {
    out.clear();
    uint32_t cur = color;
    float size = 1;
    for (const char* p = text.c_str(); *p;) {
        if (rich && *p == '<') {
            const char* e = std::strchr(p, '>');
            if (e && e - p < 40) {
                std::string tag(p + 1, e);
                const char* h = tag.compare(0, 6, "color=") == 0 ? tag.c_str() + 6 : tag[0] == '#' ? tag.c_str() : nullptr;
                bool known = true;
                if (h && *h == '#') {
                    uint32_t v = 0;
                    int n = 0;
                    for (++h; hex(*h) >= 0; ++h, ++n) v = v << 4 | uint32_t(hex(*h));
                    cur = n == 8 ? v : v << 8 | (color & 255);
                } else if (tag == "/color") cur = color;
                else if (tag == "b") bold = true;
                else if (tag == "/b") bold = false;
                else if (tag == "br") out.push_back({'\n', cur, size, bold});
                else if (tag.compare(0, 5, "size=") == 0 && tag.back() == '%') size = float(std::atoi(tag.c_str() + 5)) / 100;
                else if (tag == "/size") size = 1;
                else known = false;
                if (known) { p = e + 1; continue; }
            }
        }
        if (p[0] == '\\' && p[1] == 'n') { p += 2; out.push_back({'\n', cur, size, bold}); continue; }
        uint32_t c = utf8(p);
        if (c != '\r') out.push_back({c, cur, size, bold});
    }
}

// Greedy wrapping at blanks; advance() gives the pen step of one character. Returns false when one word is too wide.
template <class F>
bool break_lines(const std::vector<Char>& s, float width, bool wrap, F advance, std::vector<Line>& out) {
    out.clear();
    bool ok = true;
    size_t from = 0, blank = size_t(-1);
    float x = 0, at_blank = 0;
    for (size_t i = 0; i < s.size(); ++i) {
        if (s[i].code == '\n') {
            out.push_back({from, i, x});
            from = i + 1; x = 0; blank = size_t(-1);
            continue;
        }
        float a = advance(s[i]);
        if (s[i].code == ' ') { blank = i; at_blank = x; }
        else if (wrap && x + a > width + 1e-3f) {
            if (blank != size_t(-1)) {
                out.push_back({from, blank, at_blank});
                i = blank;
                from = blank + 1; x = 0; blank = size_t(-1);
                continue;
            }
            ok = false;
            if (i > from) { out.push_back({from, i, x}); from = i; x = 0; }
        }
        x += a;
    }
    out.push_back({from, s.size(), x});
    return ok;
}

}  // namespace

float Draw::f(int i) const {
    float v;
    std::memcpy(&v, &w[i], 4);
    return v;
}

const Glyph* Font::find(uint32_t code) const {
    auto it = std::lower_bound(glyphs.begin(), glyphs.end(), code, [](const Glyph& g, uint32_t c) { return g.code < c; });
    return it != glyphs.end() && it->code == code ? &*it : nullptr;
}

const char* Menu::parse(uint8_t* data, size_t size) {
    Reader r{data, data + size};
    if (r.u32() != 0x58504D31) return "not an XPM1 file";
    if (r.u32() != 1) return "unsupported XPM version";
    if (r.u32() != size) return "truncated menu file";
    uint32_t n[5], at[5];
    for (int i = 0; i < 5; ++i) { n[i] = r.u32(); at[i] = r.u32(); }
    uint32_t blob = r.u32();
    if (!r.ok || blob >= size) return "bad menu header";
    static const uint32_t kWords[5] = {10, 10, 16, 20, 28};
    for (int i = 0; i < 5; ++i)
        if (n[i] > 20000 || at[i] > blob || uint64_t(n[i]) * kWords[i] * 4 > blob - at[i]) return "bad menu table";
    size_t room = size - blob;
    uint8_t* base = data + blob;
    auto text = [&](uint32_t off) -> const char* {
        if (off >= room || !std::memchr(base + off, 0, room - off)) return nullptr;
        return reinterpret_cast<const char*>(base + off);
    };

    r = Reader{data + at[0], data + blob};
    images.resize(n[0]);
    for (Image& i : images) {
        i.w = r.i32(); i.h = r.i32();
        uint32_t off = r.u32();
        for (float& b : i.border) b = r.f32();
        i.ppu = r.f32(); i.pivot_x = r.f32(); i.pivot_y = r.f32();
        if (off & 0x80000000u) {
            if (!r.ok || i.w < 1 || i.h < 1 || i.w > 4096 || i.h > 4096 || i.ppu <= 0) return "bad far image";
            i.far = off;
            continue;
        }
        if (!r.ok || i.w < 1 || i.h < 1 || i.w > 4096 || i.h > 4096 || off % 4 || off > room ||
            uint64_t(i.w) * i.h * 4 > room - off || i.ppu <= 0) return "bad menu image";
        uint32_t* px = reinterpret_cast<uint32_t*>(base + off);
#if __BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__
        for (size_t k = 0; k < size_t(i.w) * i.h; ++k) px[k] = __builtin_bswap32(px[k]);
#endif
        i.mip[0] = {i.w, i.h, px};
    }
    r = Reader{data + at[1], data + blob};
    fonts.resize(n[1]);
    for (Font& f : fonts) {
        f.w = r.i32(); f.h = r.i32();
        uint32_t off = r.u32();
        f.point = r.f32(); f.line = r.f32(); f.ascent = r.f32(); f.descent = r.f32(); f.grad = r.f32();
        uint32_t count = r.u32(), rec = r.u32();
        if (!r.ok || f.w < 1 || f.h < 1 || f.w > 4096 || f.h > 4096 || off > room || uint64_t(f.w) * f.h > room - off ||
            count > 5000 || rec > room || uint64_t(count) * 32 > room - rec || f.point <= 0 || f.grad < 1) return "bad menu font";
        f.px = base + off;
        Reader g{base + rec, base + room};
        f.glyphs.resize(count);
        for (Glyph& q : f.glyphs) {
            q.code = g.u32();
            q.u = g.f32(); q.v = g.f32(); q.w = g.f32(); q.h = g.f32(); q.bx = g.f32(); q.by = g.f32(); q.advance = g.f32();
        }
        if (!g.ok) return "bad menu glyphs";
    }
    r = Reader{data + at[2], data + blob};
    materials.resize(n[2]);
    for (Material& m : materials) {
        m.face = r.u32(); m.outline = r.u32(); m.underlay = r.u32(); m.has_underlay = r.u32() != 0;
        for (float* f = &m.outline_width; f <= &m.sharpness; ++f) *f = r.f32();
    }
    if (!r.ok) return "bad menu material";
    r = Reader{data + at[3], data + blob};
    nodes.resize(n[3]);
    std::vector<int> last(n[3], -1);
    for (uint32_t i = 0; i < n[3]; ++i) {
        Node& d = nodes[i];
        d.name = text(r.u32());
        d.parent = r.i32(); d.flags = r.u32(); d.draw = r.i32(); d.order = r.i32(); d.id = r.u32();
        d.x = r.f32(); d.y = r.f32();
        for (float& v : d.m) v = r.f32();
        d.sx = r.f32(); d.sy = r.f32();
        d.rect = {r.f32(), r.f32(), r.f32(), r.f32()};
        d.z = r.f32(); d.sz = r.f32();
        if (!r.ok || !d.name || d.parent >= int(i) || d.parent < -1 || d.draw >= int(n[4])) return "bad menu node";
        if (d.parent >= 0) {
            int& l = last[d.parent];
            (l < 0 ? nodes[d.parent].first : nodes[l].next) = int(i);
            l = int(i);
        }
    }
    r = Reader{data + at[4], data + blob};
    draws.resize(n[4]);
    for (Draw& d : draws) {
        d.kind = r.u32(); d.res = r.i32(); d.color = r.u32(); d.flags = r.u32(); d.order = r.i32();
        const char* s = text(r.u32());
        for (uint32_t& w : d.w) w = r.u32();
        d.effect = r.u32(); d.effect_color = r.u32(); d.effect_x = r.f32(); d.effect_y = r.f32();
        bool font = d.kind == kTmp || d.kind == kText || d.kind == kMesh;
        if (!r.ok || !s || d.res >= int(font ? n[1] : n[0]) || (font && d.res < 0)) return "bad menu drawable";
        if (d.kind == kTmp && d.w[0] >= n[2]) return "bad menu material index";
        d.text = s;
    }
    return nullptr;
}

int Menu::find(uint32_t id) const {
    for (size_t i = 0; i < nodes.size(); ++i)
        if (nodes[i].id == id) return int(i);
    return -1;
}

int Menu::find(const char* path) const {
    int parent = -1, found = -1;
    while (*path) {
        const char* e = std::strchr(path, '/');
        size_t len = e ? size_t(e - path) : std::strlen(path);
        found = -1;
        for (size_t i = 0; i < nodes.size() && found < 0; ++i)
            if (nodes[i].parent == parent && std::strlen(nodes[i].name) == len && !std::memcmp(nodes[i].name, path, len)) found = int(i);
        if (found < 0) return -1;
        parent = found;
        path += len + (e != nullptr);
    }
    return found;
}

bool Menu::visible(int n) const {
    for (; n >= 0; n = nodes[n].parent)
        if (!nodes[n].active()) return false;
    return true;
}

void Menu::show(int n, bool on) {
    if (n < 0 || nodes[n].active() == on) return;
    nodes[n].flags ^= kActive;
    dirty = true;
}

Affine Menu::local(const Node& n, bool root, bool world_space) const {
    Affine l{n.m[0] * n.sx, n.m[2] * n.sx, n.m[1] * n.sy, n.m[3] * n.sy, n.x, n.y};
    if (n.flags & kOverlay || (root && n.flags & kCanvas)) {
        // canvas units to pixels, y down, origin at the centre of the screen
        return Affine{n.sx, 0, 0, -n.sy, kW * 0.5f, kH * 0.5f};
    }
    if (root && world_space) return Affine{kWorldScale, 0, 0, -kWorldScale, kW * 0.5f, kH * 0.5f} * l;
    return l;
}

Affine Menu::eye() const {
    float k = 5 / camera.size, cx = kW * 0.5f + camera.x * kWorldScale, cy = kH * 0.5f - camera.y * kWorldScale;
    return {k, 0, 0, k, kW * 0.5f - cx * k, kH * 0.5f - cy * k};
}

Affine Menu::world(int n) const {
    const Node& d = nodes[n];
    Affine l = local(d, d.parent < 0, true);
    return d.parent < 0 || d.flags & kOverlay ? l : world(d.parent) * l;
}

void Menu::collect(int i, const Affine& parent, bool overlay, int order, Clip clip, float z, float sz) {
    const Node& n = nodes[i];
    if (!n.active()) return;
    bool root = n.parent < 0;
    Affine l = local(n, root, true);
    Affine m = root || n.flags & kOverlay ? l : parent * l;
    if (root && live && !(n.flags & (kCanvas | kOverlay))) m = eye_ * m;
    z += n.z * sz;
    sz *= n.sz;
    if (n.flags & kCanvas) { order = n.order; overlay |= (n.flags & kOverlay) != 0; }
    if (n.draw >= 0 && draws[n.draw].flags & 1) {
        const Draw& d = draws[n.draw];
        bool free = d.kind == kSprite || d.kind == kMesh || (d.kind == kTmp && d.order);  // not part of a canvas
        int64_t layer = d.kind == kSprite ? int64_t(int32_t(d.w[16])) << 32 : 0;
        items_.push_back({(int64_t(overlay) << 40) + layer + (free ? d.order : order), i, m, clip, free ? z : kCanvasDepth});
    }
    if (n.flags & kClip) {
        Clip c;
        if (!bounds(m, n.rect.x, n.rect.y, n.rect.w, n.rect.h, clip, c)) return;
        clip = c;
    }
    for (int c = n.first; c >= 0; c = nodes[c].next) collect(c, m, overlay, order, clip, z, sz);
}

void Menu::gather() {
    items_.clear();
    eye_ = live ? eye() : Affine{};
    for (size_t i = 0; i < meshes.size(); ++i)
        if (!meshes[i].v.empty()) items_.push_back({(int64_t(meshes[i].layer) << 32) + meshes[i].order, ~int(i), eye_, Clip{0, 0, kW, kH}, meshes[i].z});
    for (size_t i = 0; i < nodes.size(); ++i)
        if (nodes[i].parent < 0) collect(int(i), Affine{}, false, 0, Clip{0, 0, kW, kH}, 0, 1);
    std::stable_sort(items_.begin(), items_.end(), [](const Item& a, const Item& b) { return a.key != b.key ? a.key < b.key : a.z > b.z; });
}

int Menu::hit(float x, float y, bool (*ok)(int, void*), void* arg) {
    gather();
    for (size_t i = items_.size(); i--;) {
        const Item& it = items_[i];
        if (it.node < 0) continue;
        if (x < it.clip.x0 || y < it.clip.y0 || x >= it.clip.x1 || y >= it.clip.y1) continue;
        float det = it.m.a * it.m.d - it.m.b * it.m.c, dx = x - it.m.x, dy = y - it.m.y;
        if (std::fabs(det) < 1e-12f) continue;
        float u = (it.m.d * dx - it.m.c * dy) / det, v = (it.m.a * dy - it.m.b * dx) / det;
        const Rect& r = nodes[it.node].rect;
        if (u >= r.x && v >= r.y && u < r.x + r.w && v < r.y + r.h && ok(it.node, arg)) return it.node;
    }
    return -1;
}

namespace {
bool meets(const Clip& a, const Clip& b) { return a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1; }
Clip join(const Clip& a, const Clip& b) { return {std::min(a.x0, b.x0), std::min(a.y0, b.y0), std::max(a.x1, b.x1), std::max(a.y1, b.y1)}; }
int area(const Clip& c) { return (c.x1 - c.x0) * (c.y1 - c.y0); }

struct Hash {
    uint32_t h = 2166136261u;
    void add(const void* p, size_t n) {
        for (const uint8_t* b = static_cast<const uint8_t*>(p); n--;) h = (h ^ *b++) * 16777619u;
    }
    template <class T> void word(const T& v) { uint32_t w; static_assert(sizeof v == 4, ""); std::memcpy(&w, &v, 4); h = (h ^ w) * 16777619u; h ^= h >> 15; }
};
}  // namespace

uint32_t Menu::state_of(const Item& it) const {
    const Node& n = nodes[it.node];
    const Draw& d = draws[n.draw];
    Hash h;
    for (float f : {it.m.a, it.m.b, it.m.c, it.m.d, it.m.x, it.m.y, n.rect.x, n.rect.y, n.rect.w, n.rect.h, d.effect_x, d.effect_y}) h.word(f);
    for (int v : {it.clip.x0, it.clip.y0, it.clip.x1, it.clip.y1, d.res}) h.word(v);
    for (uint32_t v : {n.tint, d.kind, d.color, d.flags, d.effect, d.effect_color}) h.word(v);
    for (uint32_t v : d.w) h.word(v);
    h.add(d.text.data(), d.text.size());
    return h.h;
}

// Auto sized text is measured again only when it changes.
void Menu::measure(const Item& it) {
    if (it.node < 0) return;
    const Node& n = nodes[it.node];
    const Draw& d = draws[n.draw];
    if ((d.kind != kTmp && d.kind != kText) || !(d.flags & 2)) return;
    Hash h;
    h.word(n.rect.w); h.word(n.rect.h); h.word(d.res);
    for (uint32_t v : d.w) h.word(v);
    h.add(d.text.data(), d.text.size());
    if (d.fit > 0 && d.fit_of == h.h) return;
    d.fit_of = h.h;
    Surface probe;
    paint(probe, it);
}

bool Menu::record(Stream& s) {
    if (!dirty && !live) return false;
    dirty = live;
    s.corners.clear(); s.batches.clear(); s.styles.clear();
    gather();
    pen_.out = &s;
    for (const Item& it : items_) { measure(it); paint(pen_, it); }
    return true;
}

bool Menu::pixels(int image, std::vector<Bitmap>& levels) {
    Image& i = images[image];
    levels.clear();
    if (i.far || !i.mip[0].px) return false;
    int want = 0;
    float scale = 1;
    while (want < 5 && (i.w >> (want + 1)) >= 8 && (i.h >> (want + 1)) >= 8) { ++want; scale *= 0.5f; }
    if (want) level(i, scale * 0.6f);
    for (int l = 0; l <= want; ++l) levels.push_back(i.mip[l]);
    return true;
}

void Menu::background(float o[4]) const {  // of the camera
    const uint32_t c = live ? camera.back : 0x00314D79u;
    for (int i = 0; i < 3; ++i) o[i] = float(c >> (live ? 24 - 8 * i : 16 - 8 * i) & 255) / 255;
    o[3] = 1;
}

void Menu::forget(int image) {
    Image& i = images[image];
    std::vector<uint32_t>().swap(i.store);
    for (int l = 1; l < 6; ++l) i.mip[l] = {};
}

// Finds what differs from the last frame and leaves the rectangles to repaint in jobs_.
int Menu::begin(draw::Target& t) {
    bool all = t.w != kW || t.h != kH || size_t(kW) * kH != t.px.size();
    if (all) { t.w = kW; t.h = kH; t.px.assign(size_t(kW) * kH, 0); }
    if (seen_.size() < nodes.size()) seen_.resize(nodes.size());
    jobs_.clear();
    if (!dirty && !all) return 0;
    dirty = false;
    gather();
    if (live) {
        for (int y = 0; y < kH; y += kBand) jobs_.push_back({0, y, kW, std::min(kH, y + kBand)});
        last_.clear();
        for (Seen& s : seen_) s = {};
        ++frame_;
        dirty = true;
        for (const Item& it : items_) {  // read what is missing before several threads need it
            int res = it.node < 0 ? meshes[~it.node].res : draws[nodes[it.node].draw].kind == kSprite || draws[nodes[it.node].draw].kind == kImage ? draws[nodes[it.node].draw].res : -1;
            if (res >= 0) load(images[res]);
            measure(it);
        }
        return int(jobs_.size());
    }
    std::vector<Clip>& bad = jobs_;
    auto damage = [&](Clip c) {
        if (c.x0 >= c.x1) return;
        for (size_t i = 0; i < bad.size();) {
            Clip u = join(c, bad[i]);
            if (meets(c, bad[i]) || area(u) <= area(c) + area(bad[i]) + 4096) { c = u; bad[i] = bad.back(); bad.pop_back(); i = 0; }
            else ++i;
        }
        bad.push_back(c);
    };
    ++frame_;
    uint32_t rank = 0;
    Surface probe;
    for (Item& it : items_) {
        Seen& s = seen_[it.node];
        uint32_t state = state_of(it);
        bool was = s.frame == frame_ - 1;
        if (was && s.rank < rank) all = true;  // drawn in another order than before
        if (was) rank = s.rank;
        if (!was || s.state != state) {
            if (was) damage(s.box);
            if (s.state != state) {
                probe.box = {};
                paint(probe, it);
                s.box = probe.box;
                s.state = state;
            }
            damage(s.box);
        }
        s.frame = frame_;
        it.clip = Clip{std::max(it.clip.x0, s.box.x0), std::max(it.clip.y0, s.box.y0), std::min(it.clip.x1, s.box.x1), std::min(it.clip.y1, s.box.y1)};
    }
    for (int n : last_)
        if (seen_[n].frame != frame_) damage(seen_[n].box);
    last_.clear();
    for (size_t i = 0; i < items_.size(); ++i) {
        seen_[items_[i].node].rank = uint32_t(i);
        last_.push_back(items_[i].node);
    }
    if (all) { bad.clear(); bad.push_back({0, 0, kW, kH}); }
    // cut into bands so that several threads can share the work
    std::vector<Clip> cut;
    for (const Clip& c : bad)
        for (int y = c.y0; y < c.y1; y += kBand) cut.push_back({c.x0, y, c.x1, std::min(c.y1, y + kBand)});
    jobs_.swap(cut);
    return int(jobs_.size());
}

void Menu::run(draw::Target& t, int job, Surface& s) {
    const Clip& c = jobs_[job];
    s.px = t.px.data();
    s.w = t.w;
    for (int y = c.y0; y < c.y1; ++y) std::fill(s.px + size_t(y) * t.w + c.x0, s.px + size_t(y) * t.w + c.x1, live ? (camera.back << 16 & 0xFF000000u) | (camera.back & 0xFF0000u) | (camera.back >> 16 & 0xFF00u) : 0x794D3100u);  // camera background
    for (const Item& it : items_) {
        if (!meets(it.clip, c)) continue;
        Item part = it;
        part.clip = Clip{std::max(it.clip.x0, c.x0), std::max(it.clip.y0, c.y0), std::min(it.clip.x1, c.x1), std::min(it.clip.y1, c.y1)};
        paint(s, part);
    }
}

void Menu::render(draw::Target& t) {
    Surface s;
    for (int i = 0, n = begin(t); i < n; ++i) run(t, i, s);
}

namespace {
void block_colors(const uint8_t* b, bool four, uint32_t* c) {
    uint32_t a = b[0] | uint32_t(b[1]) << 8, z = b[2] | uint32_t(b[3]) << 8;
    auto wide = [](uint32_t v, uint32_t* o) { o[0] = (v >> 11) * 255 / 31; o[1] = (v >> 5 & 63) * 255 / 63; o[2] = (v & 31) * 255 / 31; };
    uint32_t p[2][3];
    wide(a, p[0]); wide(z, p[1]);
    auto word = [](uint32_t r, uint32_t g, uint32_t bl) { return bl << 24 | g << 16 | r << 8 | 255; };
    c[0] = word(p[0][0], p[0][1], p[0][2]); c[1] = word(p[1][0], p[1][1], p[1][2]);
    auto part = [&](uint32_t m, uint32_t n, uint32_t d) { return word((p[0][0] * m + p[1][0] * n) / d, (p[0][1] * m + p[1][1] * n) / d, (p[0][2] * m + p[1][2] * n) / d); };
    if (four || a > z) { c[2] = part(2, 1, 3); c[3] = part(1, 2, 3); } else { c[2] = part(1, 1, 2); c[3] = 0; }
}
}  // namespace

// Far images hold BC1 or BC3 blocks; the software renderer wants words.
bool Menu::load(Image& img) {
    img.used = frame_;
    if (img.mip[0].px) return true;
    if (!img.far || !fetch) return false;
    const bool solid = img.far & 0x40000000u;
    const int bw = (img.w + 3) / 4, bh = (img.h + 3) / 4, size = solid ? 8 : 16;
    std::vector<uint8_t> in(size_t(bw) * bh * size);
    if (!fetch((img.far & 0x3FFFFFFFu) * 32, in.data(), in.size())) return false;
    img.base.assign(size_t(img.w) * img.h, 0);
    for (int by = 0; by < bh; ++by)
        for (int bx = 0; bx < bw; ++bx) {
            const uint8_t* b = &in[(size_t(by) * bw + bx) * size];
            uint32_t c[4], alpha[8];
            uint64_t ai = 0;
            if (!solid) {
                alpha[0] = b[0]; alpha[1] = b[1];
                for (uint32_t i = 1; i < 7; ++i) alpha[i + 1] = b[0] > b[1] ? ((7 - i) * b[0] + i * b[1]) / 7 : i < 5 ? ((5 - i) * b[0] + i * b[1]) / 5 : i == 5 ? 0 : 255;
                for (int i = 5; i >= 0; --i) ai = ai << 8 | b[2 + i];
                b += 8;
            }
            block_colors(b, !solid, c);
            uint32_t ci = b[4] | uint32_t(b[5]) << 8 | uint32_t(b[6]) << 16 | uint32_t(b[7]) << 24;
            for (int i = 0; i < 16; ++i) {
                int x = bx * 4 + i % 4, y = by * 4 + i / 4;
                if (x >= img.w || y >= img.h) continue;
                uint32_t v = c[ci >> (2 * i) & 3];
                if (!solid) v = (v & ~255u) | alpha[ai >> (3 * i) & 7];
                img.base[size_t(y) * img.w + x] = v;
            }
        }
    img.mip[0] = {img.w, img.h, img.base.data()};
    return true;
}

const Bitmap& Menu::level(Image& img, float scale) {
    if (!load(img)) {
        static const uint32_t none = 0;
        static const Bitmap empty{1, 1, &none};
        return empty;
    }
    int want = 0;
    while (want < 5 && scale < 0.6f && (img.w >> (want + 1)) && (img.h >> (want + 1))) { ++want; scale *= 2; }
    if (!img.mip[want].px) {
        size_t total = 0;
        for (int l = 1; l <= 5; ++l) total += size_t(std::max(1, img.w >> l)) * std::max(1, img.h >> l);
        img.store.resize(total);
        uint32_t* out = img.store.data();
        for (int l = 1; l <= 5; ++l) {
            const Bitmap& s = img.mip[l - 1];
            Bitmap& d = img.mip[l];
            d = {std::max(1, img.w >> l), std::max(1, img.h >> l), out};
            for (int y = 0; y < d.h; ++y)
                for (int x = 0; x < d.w; ++x) {
                    int x0 = std::min(s.w - 1, 2 * x), x1 = std::min(s.w - 1, 2 * x + 1);
                    int y0 = std::min(s.h - 1, 2 * y), y1 = std::min(s.h - 1, 2 * y + 1);
                    uint32_t p[4] = {s.px[y0 * s.w + x0], s.px[y0 * s.w + x1], s.px[y1 * s.w + x0], s.px[y1 * s.w + x1]};
                    uint32_t e = 0x00020002, o = 0x00020002;
                    for (uint32_t v : p) { e += v & 0x00FF00FF; o += v >> 8 & 0x00FF00FF; }
                    *out++ = (e >> 2 & 0x00FF00FF) | ((o >> 2 & 0x00FF00FF) << 8);
                }
        }
    }
    return img.mip[want];
}

namespace {
// One textured triangle; u and v are affine over it, colours are interpolated too.
void tri(Surface& t, const Affine& m, const Vertex* v, const Bitmap* img, bool add, const Clip& c) {
    float x[3], y[3];
    for (int i = 0; i < 3; ++i) { x[i] = m.px(v[i].x, v[i].y); y[i] = m.py(v[i].x, v[i].y); }
    float det = (x[1] - x[0]) * (y[2] - y[0]) - (x[2] - x[0]) * (y[1] - y[0]);
    if (!(std::fabs(det) > 1e-6f)) return;
    int x0 = std::max(c.x0, int(std::ceil(std::max(-1.0f, std::min({x[0], x[1], x[2]})) - 0.5f))), x1 = std::min(c.x1, int(std::ceil(std::min(4096.0f, std::max({x[0], x[1], x[2]})) - 0.5f)));
    int y0 = std::max(c.y0, int(std::ceil(std::max(-1.0f, std::min({y[0], y[1], y[2]})) - 0.5f))), y1 = std::min(c.y1, int(std::ceil(std::min(4096.0f, std::max({y[0], y[1], y[2]})) - 0.5f)));
    for (int py = y0; py < y1; ++py)
        for (int px = x0; px < x1; ++px) {
            float dx = px + 0.5f - x[0], dy = py + 0.5f - y[0];
            float b = (dx * (y[2] - y[0]) - dy * (x[2] - x[0])) / det, d = (dy * (x[1] - x[0]) - dx * (y[1] - y[0])) / det, a = 1 - b - d;
            if (a < 0 || b < 0 || d < 0) continue;
            auto ch = [&](int s) { return uint32_t(a * float(v[0].color >> s & 255) + b * float(v[1].color >> s & 255) + d * float(v[2].color >> s & 255) + 0.5f); };
            uint32_t al = ch(0), p = mul255(ch(8), al) << 24 | mul255(ch(16), al) << 16 | mul255(ch(24), al) << 8 | al;
            if (img) {
                float u = (a * v[0].u + b * v[1].u + d * v[2].u) * float(img->w), w = (a * v[0].v + b * v[1].v + d * v[2].v) * float(img->h);
                int tu = std::min(img->w - 1, std::max(0, int(u))), tv = std::min(img->h - 1, std::max(0, int(w)));
                uint32_t q = img->px[size_t(tv) * img->w + tu];
                p = modulate(q, p >> 8 & 255, p >> 16 & 255, p >> 24, p & 255);
            }
            if (add) p &= ~255u;
            uint32_t& o = t.px[size_t(py) * t.w + px];
            if (!add) { over(o, p); continue; }
            uint32_t r = 0;
            for (int s = 8; s < 32; s += 8) r |= std::min(255u, (o >> s & 255) + (p >> s & 255)) << s;
            o = r;
        }
}
}  // namespace

void Menu::paint(Surface& t, const Item& it) {
    if (it.node < 0) {
        const Mesh& q = meshes[~it.node];
        if (t.out) {
            const size_t n = q.v.size() / 3 * 3;
            if (!n) return;
            Corner* o = room(*t.out, q.res, -1, -1, it.clip, uint32_t(n));
            for (size_t i = 0; i < n; ++i) {
                const Vertex& v = q.v[i];
                const uint32_t a = v.color & 255;
                put(o, it.m.px(v.x, v.y), it.m.py(v.x, v.y), v.u, v.v, mul255(v.color >> 24, a) << 24 | mul255(v.color >> 16 & 255, a) << 16 | mul255(v.color >> 8 & 255, a) << 8 | (q.add ? 0 : a));
            }
            return;
        }
        const Bitmap* b = q.res >= 0 ? &level(images[q.res], 1) : nullptr;
        if (t.px) for (size_t i = 0; i + 2 < q.v.size(); i += 3) tri(t, it.m, &q.v[i], b, q.add, it.clip);
        return;
    }
    const Node& n = nodes[it.node];
    const Draw& d = draws[n.draw];
    switch (d.kind) {
        case kImage:
        case kSprite: image(t, it, n, d); break;
        case kTmp: tmp(t, it, n, d); break;
        case kText:
        case kMesh: legacy(t, it, n, d); break;
    }
}

// Nine-slice: corners keep their size of `ppu` pixels per unit unless the rectangle is too small for them.
void Menu::slice(Surface& t, const Item& it, Image& img, const Affine& m, const Rect& r, float ppu, bool centre, Tint c) {
    const float* bd = img.border;
    float l = bd[0] / ppu, b = bd[1] / ppu, rr = bd[2] / ppu, tp = bd[3] / ppu;
    if (l + rr > r.w && l + rr > 0) { float s = r.w / (l + rr); l *= s; rr *= s; }
    if (b + tp > r.h && b + tp > 0) { float s = r.h / (b + tp); b *= s; tp *= s; }
    const Paint from{int(&img - images.data()), float(img.w), float(img.h), level(t, img, std::sqrt(std::fabs(m.a * m.d - m.b * m.c)) / ppu)};
    float x[4] = {r.x, r.x + l, r.x + r.w - rr, r.x + r.w}, y[4] = {r.y, r.y + b, r.y + r.h - tp, r.y + r.h};
    float u[4] = {0, bd[0], img.w - bd[2], float(img.w)}, v[4] = {float(img.h), img.h - bd[1], bd[3], 0};
    for (int j = 0; j < 3; ++j)
        for (int i = 0; i < 3; ++i) {
            if ((i == 1 && j == 1 && !centre) || x[i + 1] <= x[i] || y[j + 1] <= y[j]) continue;
            blit(t, m, {x[i], y[j], x[i + 1] - x[i], y[j + 1] - y[j], u[i], v[j + 1], u[i + 1], v[j]}, &from, c, it.clip);
        }
}

void Menu::image(Surface& t, const Item& it, const Node& n, const Draw& d) {
    Tint c = tint_of(d.color, n.tint);
    Image* img = d.res >= 0 ? &images[d.res] : nullptr;
    float k = std::sqrt(std::fabs(it.m.a * it.m.d - it.m.b * it.m.c));
    if (d.kind == kSprite) {
        if (!img) return;
        float w = img->w / img->ppu, h = img->h / img->ppu;
        if (d.w[0]) { w = d.f(1); h = d.f(2); }
        const float* e = img->border;
        if (d.w[0] == 1 && e[0] + e[1] + e[2] + e[3] > 0) {
            float fx = d.flags & 2 ? -1.0f : 1.0f, fy = d.flags & 4 ? -1.0f : 1.0f;
            slice(t, it, *img, it.m * Affine{fx, 0, 0, fy, 0, 0}, {-img->pivot_x * w, -img->pivot_y * h, w, h}, img->ppu, true, c);
            return;
        }
        const Paint from{d.res, float(img->w), float(img->h), level(t, *img, k / img->ppu)};
        Quad q{-img->pivot_x * w, -img->pivot_y * h, w, h, 0, 0, float(img->w), float(img->h)};
        if (d.flags & 2) std::swap(q.u0, q.u1);
        if (d.flags & 4) std::swap(q.v0, q.v1);
        float tw = img->w / img->ppu, th = img->h / img->ppu;
        if (d.w[0] == 2 && w > 0 && h > 0 && w * h < tw * th * 4096) {  // tiled at its own size
            // the borders keep their size at the edges and only what is between them repeats
            auto cut = [](float all, float whole, float lo, float hi, std::vector<Surface::Span>& out) {
                out.clear();
                if (lo + hi >= whole) lo = hi = 0;
                if (lo + hi > all) { const float k = all / (lo + hi); lo *= k; hi *= k; }
                if (lo > 0) out.push_back({0, lo, 0});
                for (float x = lo, tile = whole - lo - hi; x < all - hi - 1e-4f; x += tile) out.push_back({x, std::min(tile, all - hi - x), lo});
                if (hi > 0) out.push_back({all - hi, hi, whole - hi});
            };
            cut(w, tw, e[0] / img->ppu, e[2] / img->ppu, t.across);
            cut(h, th, e[1] / img->ppu, e[3] / img->ppu, t.up);
            const float ppu = img->ppu;
            for (const auto& y : t.up)
                for (const auto& x : t.across)
                    blit(t, it.m, {q.x + x.at, q.y + y.at, x.size, y.size, x.from * ppu, img->h - (y.from + y.size) * ppu, (x.from + x.size) * ppu, img->h - y.from * ppu}, &from, c, it.clip);
            return;
        }
        blit(t, it.m, q, &from, c, it.clip);
        return;
    }
    Rect r = n.rect;
    if (!img) { blit(t, it.m, {r.x, r.y, r.w, r.h, 0, 0, 0, 0}, nullptr, c, it.clip); return; }
    uint32_t type = d.w[0];
    const float* bd = img->border;
    if (type == 1 && (bd[0] + bd[1] + bd[2] + bd[3] > 0)) {
        slice(t, it, *img, it.m, r, img->ppu / 100 * (d.f(4) > 0.01f ? d.f(4) : 0.01f), d.flags & 4, c);
        return;
    }
    if (d.flags & 2 && r.w != 0 && r.h != 0) {
        float ratio = float(img->w) / img->h, px = -r.x / r.w, py = -r.y / r.h;
        if (ratio > r.w / r.h) { float h = r.w / ratio; r.y += (r.h - h) * py; r.h = h; }
        else { float w = r.h * ratio; r.x += (r.w - w) * px; r.w = w; }
    }
    Quad q{r.x, r.y, r.w, r.h, 0, 0, float(img->w), float(img->h)};
    if (type == 3) {
        float a = std::min(1.0f, std::max(0.0f, d.f(3)));
        bool far = d.w[2] == 1;
        if (d.w[1] == 0) {
            if (far) { q.x += q.w * (1 - a); q.u0 = img->w * (1 - a); } else q.u1 = img->w * a;
            q.w *= a;
        } else if (d.w[1] == 1) {
            if (far) { q.y += q.h * (1 - a); q.v1 = img->h * a; } else q.v0 = img->h * (1 - a);
            q.h *= a;
        }
    }
    const Paint from{d.res, float(img->w), float(img->h), level(t, *img, k * std::max(std::fabs(r.w) / img->w, std::fabs(r.h) / img->h))};
    if (d.effect) {
        Tint e = tint_of((d.effect_color & ~255u) | mul255(d.effect_color & 255, d.color & 255), n.tint);
        for (int i = 0; i < (d.effect == 2 ? 4 : 1); ++i) {
            Quad o = q;
            o.x += i & 2 ? -d.effect_x : d.effect_x;
            o.y += i & 1 ? -d.effect_y : d.effect_y;
            blit(t, it.m, o, &from, e, it.clip);
        }
    }
    blit(t, it.m, q, &from, c, it.clip);
}

void Menu::tmp(Surface& t, const Item& it, const Node& n, const Draw& d) {
    if (d.text.empty()) return;
    const Font& f = fonts[d.res];
    const Material& mt = materials[d.w[0]];
    uint32_t style = d.w[1], ha = d.w[2], va = d.w[3];
    float unit = d.f(14), cs = d.f(7), ws = d.f(8), ls = d.f(9);
    float ml = d.f(10), mtp = d.f(11), mr = d.f(12), mb = d.f(13);
    float aw = n.rect.w - ml - mr, ah = n.rect.h - mtp - mb;
    bool wrap = d.flags & 4;
    std::vector<Char>& s = t.chars;
    std::vector<Line>& lines = t.lines;
    decode(d.text, d.color, style & 1, true, s);
    if (style & (8 | 16 | 32))  // lower case, upper case, small caps
        for (Char& c : s) {
            if (style & 8 && c.code >= 'A' && c.code <= 'Z') c.code += 32;
            if (style & 48 && c.code >= 'a' && c.code <= 'z') { c.code -= 32; if (style & 32) c.size *= 0.8f; }
        }
    auto advance = [&](const Char& c, float size) {
        const Glyph* g = f.find(c.code);
        float em = size * 0.01f * unit * c.size;
        return (g ? g->advance : f.point * 0.25f) * size / f.point * unit * c.size + (cs + (c.bold ? 7.0f : 0) + (c.code == ' ' ? ws : 0)) * em;
    };
    auto layout = [&](float size) {
        bool ok = break_lines(s, aw, wrap, [&](const Char& c) { return advance(c, size); }, lines);
        float h = (f.ascent - f.descent + f.line * (lines.size() - 1)) * size / f.point * unit + ls * size * 0.01f * unit * (lines.size() - 1);
        for (const Line& l : lines) ok &= l.width <= aw + 1e-3f;
        return ok && h <= ah + 1e-3f;
    };
    float size = d.f(4);
    if (d.flags & 2 && (t.px || t.out)) size = d.fit;
    else if (d.flags & 2) {
        float lo = d.f(5), hi = d.f(6);
        if (layout(hi)) lo = hi;
        while (hi - lo > 0.05f) { float mid = (lo + hi) / 2; (layout(mid) ? lo : hi) = mid; }
        d.fit = size = lo;
    }
    layout(size);
    float k = size / f.point * unit;
    float step = f.line * k + ls * size * 0.01f * unit;
    float block = (f.ascent - f.descent) * k + step * (lines.size() - 1);
    float top = n.rect.y + n.rect.h - mtp;
    if (va == 512) top = n.rect.y + mb + (ah + block) / 2;
    else if (va == 1024) top = n.rect.y + mb + block;
    else if (va == 2048) top = n.rect.y + mb + ah / 2 + f.ascent * k;
    float px = std::sqrt(std::fabs(it.m.a * it.m.d - it.m.b * it.m.c)) * k;
    if (px < 1e-4f) return;
    float shear = style & 2 ? 0.35f : 0;
    float y = top - f.ascent * k;
    uint32_t last = 0;
    bool have = false, bold = false;
    float last_size = 0;
    SdfStyle st{};
    for (const Line& l : lines) {
        float x = n.rect.x + ml;
        if (ha == 2) x += (aw - l.width) / 2;
        else if (ha == 4) x += aw - l.width;
        float x0 = x;
        for (size_t i = l.from; i < l.to; ++i) {
            const Char& c = s[i];
            if (const Glyph* g = f.find(c.code)) {
                uint32_t col = 0;
                for (int sh = 0; sh < 32; sh += 8) col |= mul255(c.color >> sh & 255, n.tint >> sh & 255) << sh;
                if (!have || col != last || c.bold != bold || c.size != last_size) {
                    st = sdf_style(mt, f, col, px * c.size, c.bold);
                    have = true; last = col; bold = c.bold; last_size = c.size;
                    use(t, f, st);
                }
                glyph(t, it.m, f, d.res, *g, x, y, k * c.size, shear, st, it.clip);
            }
            x += advance(c, size);
        }
        if (style & 4) {  // underline
            uint32_t col = d.color;
            blit(t, it.m, {x0, y - 8.75f * k, x - x0, 3.5f * k, 0, 0, 0, 0}, nullptr, tint_of(col, n.tint), it.clip);
        }
        y -= step;
    }
}

void Menu::legacy(Surface& t, const Item& it, const Node& n, const Draw& d) {
    if (d.text.empty()) return;
    const Font& f = fonts[d.res];
    std::vector<Char>& s = t.chars;
    std::vector<Line>& lines = t.lines;
    decode(d.text, d.color, d.w[0] & 1, true, s);
    bool mesh = d.kind == kMesh;
    float unit = mesh ? d.f(4) * 0.1f : 1, spacing = mesh ? d.f(5) : d.f(5);
    float size = mesh ? d.f(3) : d.f(2);
    if (mesh && size == 0) size = 13;
    auto advance = [&](const Char& c, float sz) {
        const Glyph* g = f.find(c.code);
        return g ? g->advance * sz / f.point * unit * c.size : 0;
    };
    if (mesh && spacing == 0) spacing = 1;
    auto height = [&](float sz) { return f.line * sz / f.point * unit * (1 + spacing * (lines.size() - 1)); };
    auto fits = [&](float sz) {
        bool ok = break_lines(s, n.rect.w, !mesh && d.flags & 4, [&](const Char& c) { return advance(c, sz); }, lines);
        for (const Line& l : lines) ok &= l.width <= n.rect.w + 1e-3f;
        return ok && height(sz) <= n.rect.h + 1e-3f;
    };
    if (!mesh && d.flags & 2 && (t.px || t.out)) size = d.fit;
    else if (!mesh && d.flags & 2) {
        int lo = int(d.f(3)), hi = int(d.f(4));
        while (lo < hi) { int mid = (lo + hi + 1) / 2; if (fits(float(mid))) lo = mid; else hi = mid - 1; }
        d.fit = size = float(lo);
    }
    fits(size);
    if (!mesh && !(d.flags & 8))  // truncate: lines that do not fit are not shown
        while (!lines.empty() && height(size) > n.rect.h + 0.5f) lines.pop_back();
    if (lines.empty()) return;
    float k = size / f.point * unit, block = height(size), step = f.line * k * spacing;
    int anchor = int(d.w[1]);
    float ax = float(anchor % 3) * 0.5f, ay = float(anchor / 3) * 0.5f;
    float top = mesh ? block * ay : n.rect.y + n.rect.h - (n.rect.h - block) * ay;
    float widest = 0;
    for (const Line& l : lines) widest = std::max(widest, l.width);
    float px = std::sqrt(std::fabs(it.m.a * it.m.d - it.m.b * it.m.c)) * k;
    if (px < 1e-4f) return;
    Material plain{};
    plain.face = 0xFFFFFFFF;
    plain.ratio_a = plain.ratio_c = 1;
    plain.weight_bold = 0.6f;
    auto pass = [&](float ox, float oy, const uint32_t* force) {
        float y = top - f.ascent * k + oy;
        for (const Line& l : lines) {
            float x = mesh ? -widest * ax + (widest - l.width) * float(d.w[2]) * 0.5f : n.rect.x + (n.rect.w - l.width) * ax;
            x += ox;
            for (size_t i = l.from; i < l.to; ++i) {
                if (const Glyph* g = f.find(s[i].code)) {
                    uint32_t src = force ? *force : s[i].color, col = 0;
                    for (int sh = 0; sh < 32; sh += 8) col |= mul255(src >> sh & 255, n.tint >> sh & 255) << sh;
                    SdfStyle st = sdf_style(plain, f, col, px * s[i].size, s[i].bold);
                    use(t, f, st);
                    glyph(t, it.m, f, d.res, *g, x, y, k * s[i].size, d.w[0] & 2 ? 0.2f : 0, st, it.clip);
                }
                x += advance(s[i], size);
            }
            y -= step;
        }
    };
    if (d.effect) {
        uint32_t c = (d.effect_color & ~255u) | mul255(d.effect_color & 255, d.color & 255);
        for (int i = 0; i < (d.effect == 2 ? 4 : 1); ++i)
            pass(i & 2 ? -d.effect_x : d.effect_x, i & 1 ? -d.effect_y : d.effect_y, &c);
    }
    pass(0, 0, nullptr);
}

}  // namespace ui
