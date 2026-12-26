// raster.cpp - software back-end for the player's draw list. Reference output for the GPU back-end: same commands, same maths.
#include <algorithm>
#include <cmath>

#include "flashplayer.h"

namespace hs {
namespace {
struct Buf { int x0 = 0, y0 = 0, w = 0, h = 0; std::vector<float> px; std::vector<uint8_t> cov;
  void Init(int X0, int Y0, int X1, int Y1) { x0 = X0; y0 = Y0; w = std::max(0, X1 - X0); h = std::max(0, Y1 - Y0); px.assign(size_t(w) * size_t(h) * 4, 0.f); } };

struct Src { const Paint* p = nullptr; const Image* img = nullptr; Xf inv; float c[4]; const float* cx; };
void Color(const Src& s, float x, float y, float o[4]) {
  float c[4] = {s.c[0], s.c[1], s.c[2], s.c[3]};
  if (s.p) {
    const float u = s.inv.a * x + s.inv.c * y + s.inv.tx, v = s.inv.b * x + s.inv.d * y + s.inv.ty;
    if (s.p->type == 4) {
      if (!s.img) { o[0] = o[1] = o[2] = o[3] = 0; return; }
      auto wrap = [&](int i, int n) { return s.p->repeat ? ((i % n) + n) % n : std::clamp(i, 0, n - 1); };
      auto tx = [&](int i, int j, int k) { return s.img->rgba[(size_t(wrap(j, s.img->h)) * size_t(s.img->w) + size_t(wrap(i, s.img->w))) * 4 + size_t(k)] / 255.f; };
      const float fu = u - .5f, fv = v - .5f; const int i = int(std::floor(fu)), j = int(std::floor(fv)); const float a = fu - float(i), b = fv - float(j);
      for (int k = 0; k < 4; ++k) c[k] = (tx(i, j, k) * (1 - a) + tx(i + 1, j, k) * a) * (1 - b) + (tx(i, j + 1, k) * (1 - a) + tx(i + 1, j + 1, k) * a) * b;
    } else {
      float t = s.p->type == 1 ? (u + 16384.f) / 32768.f : std::sqrt(u * u + v * v) / 16384.f;
      if (s.p->type == 3) { const float f = s.p->focal, X = u / 16384.f - f, Y = v / 16384.f, A = X * X + Y * Y, B = f * X, C = f * f - 1; t = A < 1e-9f ? 0 : A / (-B + std::sqrt(std::max(0.f, B * B - A * C))); }
      if (s.p->spread == 1) { t = std::fabs(std::fmod(t, 2.f)); if (t > 1) t = 2 - t; } else if (s.p->spread == 2) t -= std::floor(t);
      const float q = std::clamp(t, 0.f, 1.f) * 255; const auto& st = s.p->stops; size_t i = 0; while (i + 1 < st.size() && q > st[i + 1].ratio) ++i;
      if (!st.empty()) { const auto &A = st[i], &B = st[std::min(i + 1, st.size() - 1)]; const float f = B.ratio == A.ratio ? 0 : std::clamp((q - A.ratio) / float(B.ratio - A.ratio), 0.f, 1.f); c[0] = (A.r + (B.r - A.r) * f) / 255; c[1] = (A.g + (B.g - A.g) * f) / 255; c[2] = (A.b + (B.b - A.b) * f) / 255; c[3] = (A.a + (B.a - A.a) * f) / 255; }
    }
  }
  const float a = std::clamp(c[3] * s.cx[3] + s.cx[7] / 255, 0.f, 1.f);
  for (int k = 0; k < 3; ++k) o[k] = std::clamp(c[k] * s.cx[k] + s.cx[4 + k] / 255, 0.f, 1.f) * a;
  o[3] = a;
}
template <class F> void Spans(const float p[6], const Buf& b, F f) {  // pixel centres inside, shared edges drawn once
  const float mny = std::min({p[1], p[3], p[5]}), mxy = std::max({p[1], p[3], p[5]}); const int y0 = std::max(b.y0, int(std::ceil(mny - .5f))), y1 = std::min(b.y0 + b.h, int(std::ceil(mxy - .5f)));
  for (int y = y0; y < y1; ++y) {
    const float yc = float(y) + .5f; float lo = 1e30f, hi = -1e30f;
    for (int e = 0; e < 3; ++e) { const float *A = p + 2 * e, *B = p + 2 * ((e + 1) % 3); const float *T = A[1] < B[1] ? A : B, *D = A[1] < B[1] ? B : A; if (T[1] <= yc && yc < D[1]) { const float x = T[0] + (D[0] - T[0]) * ((yc - T[1]) / (D[1] - T[1])); lo = std::min(lo, x); hi = std::max(hi, x); } }
    if (hi < lo) continue;
    const int x0 = std::max(b.x0, int(std::ceil(std::max(lo, -1e6f) - .5f))), x1 = std::min(b.x0 + b.w, int(std::ceil(std::min(hi, 1e6f) - .5f))); if (x1 > x0) f(y, x0, x1);
  }
}
void Box(std::vector<float>& a, int w, int h, int ch, float bx, float by, int passes) {
  std::vector<float> t(size_t(std::max(w, h)));
  auto run = [&](int n, int lines, size_t step, size_t line, float width) {
    const float r = (width - 1) / 2; if (r <= 0) return; const int ir = int(r); const float fr = r - float(ir), div = 1 / width;
    for (int l = 0; l < lines; ++l) for (int c = 0; c < ch; ++c) {
      float* q = &a[size_t(l) * line * size_t(ch) + size_t(c)]; const size_t s = step * size_t(ch); auto at = [&](int k) { return k < 0 || k >= n ? 0.f : q[size_t(k) * s]; };
      float acc = 0; for (int k = -ir; k <= ir; ++k) acc += at(k);
      for (int k = 0; k < n; ++k) { t[size_t(k)] = (acc + fr * (at(k - ir - 1) + at(k + ir + 1))) * div; acc += at(k + ir + 1) - at(k - ir); }
      for (int k = 0; k < n; ++k) q[size_t(k) * s] = t[size_t(k)];
    }
  };
  for (int p = 0; p < std::max(1, passes); ++p) { run(w, h, 1, size_t(w), bx); run(h, w, size_t(w), 1, by); }
}
void Filt(Buf& L, const std::vector<Filter>& fl, float z) {
  const size_t N = size_t(L.w) * size_t(L.h);
  for (const Filter& f : fl) {
    const auto& v = f.v;
    if (f.type == 6 && v.size() >= 20) {
      for (size_t q = 0; q < N; ++q) { float* p = &L.px[q * 4]; const float a = p[3]; if (a <= 0) continue; const float c[4] = {p[0] / a, p[1] / a, p[2] / a, a}; float o[4]; for (size_t r = 0; r < 4; ++r) o[r] = std::clamp(v[r * 5] * c[0] + v[r * 5 + 1] * c[1] + v[r * 5 + 2] * c[2] + v[r * 5 + 3] * c[3] + v[r * 5 + 4] / 255.f, 0.f, 1.f); for (int r = 0; r < 3; ++r) p[r] = o[r] * o[3]; p[3] = o[3]; }
    } else if (f.type == 1 && v.size() >= 3) Box(L.px, L.w, L.h, 4, v[0] * z, v[1] * z, int(v[2]));
    else if ((f.type == 0 && v.size() >= 13) || (f.type == 2 && v.size() >= 11)) {
      const bool sh = f.type == 0; const size_t k = sh ? 8 : 6; const float ang = sh ? v[6] / 57.29578f : 0, dist = sh ? v[7] * z : 0; const bool inner = v[k + 1] != 0, knock = v[k + 2] != 0; const int dx = int(std::lround(std::cos(ang) * dist)), dy = int(std::lround(std::sin(ang) * dist));
      std::vector<float> a(N); for (int y = 0; y < L.h; ++y) for (int x = 0; x < L.w; ++x) { const int sx = x - dx, sy = y - dy; const float al = sx < 0 || sy < 0 || sx >= L.w || sy >= L.h ? 0 : L.px[(size_t(sy) * size_t(L.w) + size_t(sx)) * 4 + 3]; a[size_t(y) * size_t(L.w) + size_t(x)] = inner ? 1 - al : al; }
      Box(a, L.w, L.h, 1, v[4] * z, v[5] * z, int(v[k + 4]));
      for (size_t q = 0; q < N; ++q) { float* p = &L.px[q * 4]; const float own = p[3]; float g = std::clamp(a[q] * v[k], 0.f, 1.f) * v[3] / 255; if (inner) g *= own; const float gr[4] = {v[0] / 255 * g, v[1] / 255 * g, v[2] / 255 * g, g};
        for (int c = 0; c < 4; ++c) p[c] = knock ? gr[c] * (inner ? 1 : 1 - own) : inner ? gr[c] + p[c] * (1 - (own > 0 ? g / own : 0)) : p[c] + gr[c] * (1 - own); if (inner && !knock) p[3] = own; }
    }
  }
}
}  // namespace

void Rasterize(const std::vector<DrawCmd>& cmds, Canvas* out, float filterScale) {
  std::vector<Buf> st(1); st[0].x0 = st[0].y0 = 0; st[0].w = out->w; st[0].h = out->h; st[0].px.swap(out->px);
  struct Mask { std::vector<uint8_t> cov; int phase; }; std::vector<Mask> masks; std::vector<std::vector<Mask>> saved;  // masks nest per layer
  for (const DrawCmd& c : cmds) {
    Buf& b = st.back();
    switch (c.op) {
      case DrawCmd::MaskBegin: masks.push_back({std::vector<uint8_t>(size_t(b.w) * size_t(b.h), 0), 0}); break;
      case DrawCmd::MaskContent: { Mask& m = masks.back(); m.phase = 1; if (masks.size() > 1) { const auto& o = masks[masks.size() - 2].cov; if (masks[masks.size() - 2].phase == 1) for (size_t i = 0; i < m.cov.size(); ++i) m.cov[i] = m.cov[i] & o[i]; } break; }
      case DrawCmd::MaskEnd: masks.pop_back(); break;
      case DrawCmd::LayerBegin: { Buf l; l.Init(std::max(b.x0 - 64, int(std::floor(c.box[0]))), std::max(b.y0 - 64, int(std::floor(c.box[1]))), std::min(b.x0 + b.w + 64, int(std::ceil(c.box[2]))), std::min(b.y0 + b.h + 64, int(std::ceil(c.box[3])))); st.push_back(std::move(l)); saved.push_back(std::move(masks)); masks.clear(); break; }
      case DrawCmd::LayerEnd: {
        Buf l = std::move(st.back()); st.pop_back(); masks = std::move(saved.back()); saved.pop_back(); Buf& d = st.back(); if (l.w && l.h) Filt(l, *c.filters, filterScale);
        const bool write = !masks.empty() && masks.back().phase == 0;
        for (int y = std::max(l.y0, d.y0); y < std::min(l.y0 + l.h, d.y0 + d.h); ++y) for (int x = std::max(l.x0, d.x0); x < std::min(l.x0 + l.w, d.x0 + d.w); ++x) {
          const float* s = &l.px[(size_t(y - l.y0) * size_t(l.w) + size_t(x - l.x0)) * 4]; const size_t i = size_t(y - d.y0) * size_t(d.w) + size_t(x - d.x0); if (write) { if (s[3] > 0) masks.back().cov[i] = 1; continue; } if (!masks.empty() && !masks.back().cov[i]) continue;
          float* q = &d.px[i * 4]; for (int k = 0; k < 4; ++k) q[k] = s[k] + q[k] * (1 - s[3]); }
        break;
      }
      case DrawCmd::Shape: {
        const Shape* s = c.pack->Get(c.id); if (!s) break;
        const bool write = !masks.empty() && masks.back().phase == 0; const std::vector<uint8_t>* clip = masks.empty() || write ? nullptr : &masks.back().cov;
        for (const ShapePart& p : s->parts) {
          Src src; src.cx = c.cx; for (int k = 0; k < 4; ++k) src.c[k] = p.rgba[k] / 255.f;
          if (p.fillType == 1 && p.paint != 0xFFFF) { src.p = &c.pack->GetPaint(p.paint); const float* g = src.p->m; if (!(c.m * Xf{g[0], g[1], g[2], g[3], g[4], g[5]}).Invert(&src.inv)) continue; if (src.p->type == 4) src.img = c.pack->GetImage(src.p->bitmapId); }
          float solid[4]; if (!src.p) { Color(src, 0, 0, solid); if (solid[3] <= 0 && !write) continue; }
          for (size_t k = 0; k + 2 < p.idx.size(); k += 3) {
            float t[6]; for (size_t q = 0; q < 3; ++q) { const float x = p.v[p.idx[k + q] * 2], y = p.v[p.idx[k + q] * 2 + 1]; t[q * 2] = c.m.a * x + c.m.c * y + c.m.tx; t[q * 2 + 1] = c.m.b * x + c.m.d * y + c.m.ty; }
            Spans(t, b, [&](int y, int x0, int x1) {
              size_t i = size_t(y - b.y0) * size_t(b.w) + size_t(x0 - b.x0);
              if (write) { std::fill_n(masks.back().cov.begin() + std::ptrdiff_t(i), x1 - x0, uint8_t(1)); return; }
              for (int x = x0; x < x1; ++x, ++i) { if (clip && !(*clip)[i]) continue; float o[4]; const float* q = solid; if (src.p) { Color(src, float(x) + .5f, float(y) + .5f, o); q = o; } float* d = &b.px[i * 4]; const float ia = 1 - q[3]; for (int j = 0; j < 4; ++j) d[j] = q[j] + d[j] * ia; } });
          }
        }
        break;
      }
    }
  }
  out->px.swap(st[0].px);
}
}  // namespace hs
