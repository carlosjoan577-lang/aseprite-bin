#include "vector.h"

#include "streaming.h"

#include <algorithm>
#include <cmath>
#include <cstring>

#include "byteorder.h"
#include "platform.h"

namespace hs {
namespace {

struct Rd {
  const uint8_t* p; size_t n, o = 0; bool bad = false;
  Rd(const uint8_t* P, size_t N, size_t O = 0) : p(P), n(N), o(O) {}
  bool Need(size_t k) { if (o + k > n) { bad = true; return false; } return true; }
  uint8_t u8() { if (!Need(1)) return 0; return p[o++]; }
  uint16_t u16() { if (!Need(2)) return 0; uint16_t v = ReadBE16(p + o); o += 2; return v; }
  uint32_t u32() { if (!Need(4)) return 0; uint32_t v = ReadBE32(p + o); o += 4; return v; }
  int16_t s16() { return int16_t(u16()); }
  float f32() { uint32_t v = u32(); float f; std::memcpy(&f, &v, 4); return f; }
};

}  // namespace

// ---------------------------------------------------------------- ShapePack
// Parses header, shape index and paints from `d` (which must contain [0, firstShapeOffset)). Fills index_/paints_.
bool ShapePack::ParseHeader(const uint8_t* d, size_t n, uint32_t* morphOff, std::string* err) {
  Rd r(d, n);
  if (n < 20 || std::memcmp(d, "HVG1", 4) != 0) { if (err) *err = "bad HVG1 magic"; return false; }
  r.o = 4; uint32_t ver = r.u32(), ns = r.u32(), np = r.u32(); *morphOff = r.u32();
  if (ver != 2 || ns > 200000 || np > 100000) { if (err) *err = "bad HVG1 header"; return false; }
  std::vector<uint32_t> po(np);
  for (auto& x : po) x = r.u32();
  std::vector<std::pair<uint32_t, uint16_t>> order;
  for (uint32_t i = 0; i < ns; ++i) {
    uint16_t id = r.u16(); r.u16(); Ent e{};
    for (auto& f : e.bounds) f = r.f32();
    e.off = r.u32(); index_[id] = e; order.emplace_back(e.off, id);
  }
  std::sort(order.begin(), order.end());
  for (size_t i = 0; i < order.size(); ++i) index_[order[i].second].size = (i + 1 < order.size() ? order[i + 1].first : *morphOff) - order[i].first;
  for (uint32_t off : po) {
    Rd q(d, n, off); Paint p;
    p.type = q.u8(); p.spread = q.u8(); p.interp = q.u8(); uint8_t nst = q.u8();
    for (auto& f : p.m) f = q.f32();
    p.focal = q.f32(); p.bitmapId = q.u16(); p.repeat = q.u8() != 0; p.smooth = q.u8() != 0;
    for (uint8_t k = 0; k < nst; ++k) { Paint::Stop st; st.ratio = q.u8(); st.r = q.u8(); st.g = q.u8(); st.b = q.u8(); st.a = q.u8(); p.stops.push_back(st); }
    paints_.push_back(std::move(p));
    if (q.bad) { if (err) *err = "truncated paint"; return false; }
  }
  return !r.bad;
}

static bool ParseMorphTable(const uint8_t* d, size_t n, std::unordered_map<uint16_t, std::vector<std::pair<uint16_t, uint16_t>>>* out, std::string* err) {
  Rd m(d, n); uint32_t nm = m.u32();
  if (nm > 200000) { if (err) *err = "bad morph table"; return false; }
  for (uint32_t i = 0; i < nm; ++i) { uint16_t c = m.u16(), ra = m.u16(), sid = m.u16(); m.u16(); (*out)[c].push_back({ra, sid}); }
  return !m.bad;
}

bool ShapePack::Open(std::vector<uint8_t> bytes, std::string* err) {
  b_ = std::move(bytes); fs_ = nullptr;
  uint32_t mo = 0;
  if (!ParseHeader(b_.data(), b_.size(), &mo, err)) return false;
  if (mo > b_.size()) { if (err) *err = "bad morph offset"; return false; }
  return ParseMorphTable(b_.data() + mo, b_.size() - mo, &morphs_, err);
}

bool ShapePack::OpenFile(IFileSystem& fs, const std::string& path, std::string* err) {
  fs_ = &fs; path_ = path;
  std::vector<uint8_t> head;
  if (!fs.ReadRange(path, 0, 20, &head) || head.size() < 20 || std::memcmp(head.data(), "HVG1", 4) != 0) { if (err) *err = "bad HVG1 magic"; return false; }
  uint32_t ns = ReadBE32(&head[8]), np = ReadBE32(&head[12]), mo = ReadBE32(&head[16]);
  if (ns > 200000 || np > 100000) { if (err) *err = "bad HVG1 header"; return false; }
  std::vector<uint8_t> tab;  // index + paint offsets tell us where the shape blobs start
  if (!fs.ReadRange(path, 20, size_t(np) * 4 + size_t(ns) * 24, &tab)) { if (err) *err = "truncated index"; return false; }
  uint32_t first = mo;
  for (uint32_t i = 0; i < ns; ++i) first = std::min(first, ReadBE32(&tab[size_t(np) * 4 + size_t(i) * 24 + 20]));
  if (!fs.ReadRange(path, 0, first, &b_)) { if (err) *err = "truncated front"; return false; }
  uint32_t mo2 = 0;
  if (!ParseHeader(b_.data(), b_.size(), &mo2, err)) return false;
  std::vector<uint8_t> m4, mt;
  if (!fs.ReadRange(path, mo, 4, &m4)) { if (err) *err = "morph table"; return false; }
  uint32_t nm = ReadBE32(m4.data());
  if (nm > 200000 || !fs.ReadRange(path, mo, 4 + size_t(nm) * 8, &mt)) { if (err) *err = "morph table"; return false; }
  return ParseMorphTable(mt.data(), mt.size(), &morphs_, err);
}

uint16_t ShapePack::MorphShape(uint16_t ch, uint16_t ratio) const {
  auto it = morphs_.find(ch);
  if (it == morphs_.end() || it->second.empty()) return 0;
  const auto* best = &it->second[0];
  for (const auto& e : it->second) if (std::abs(int(e.first) - int(ratio)) < std::abs(int(best->first) - int(ratio))) best = &e;
  return best->second;
}

const Shape* ShapePack::Get(uint16_t id) {
  auto c = cache_.find(id);
  if (c == cache_.end() && loader_) { loader_->Finish(this, id); c = cache_.find(id); }
  if (c != cache_.end()) { c->second.used = clock_; return c->second.shape.get(); }
  auto it = index_.find(id);
  if (it == index_.end()) return nullptr;
  if (!fs_) return Keep(id, Decode(b_.data() + it->second.off, b_.size() - it->second.off, it->second));
  std::vector<uint8_t> blob;
  if (!fs_->ReadRange(path_, it->second.off, it->second.size, &blob)) return nullptr;
  return Keep(id, Decode(blob.data(), blob.size(), it->second));
}

const Shape* ShapePack::Keep(uint16_t id, std::unique_ptr<Shape> s) {
  if (!s) return nullptr;
  Entry& e = cache_[id]; if (e.shape) return e.shape.get();
  for (const auto& p : s->parts) e.bytes += p.v.size() * 4 + p.idx.size() * 4;
  cacheBytes_ += e.bytes; e.used = clock_; e.shape = std::move(s); return e.shape.get();
}
void ShapePack::Adopt(Loaded s) { Keep(s.id, std::move(s.shape)); }
void ShapePack::Prefetch(uint16_t id) { if (loader_ && fs_ && !Cached(id) && !resident_.count(id) && index_.count(id)) loader_->Want(this, id); }

std::vector<uint16_t> ShapePack::NextBatch(uint16_t first, std::vector<uint16_t> ids) const {
  constexpr uint32_t kGap = 48u << 10, kMost = 512u << 10;  // reading over a small gap costs less than another seek
  auto off = [&](uint16_t i) { auto it = index_.find(i); return it == index_.end() ? 0u : it->second.off; };
  auto end = [&](uint16_t i) { auto it = index_.find(i); return it == index_.end() ? 0u : it->second.off + it->second.size; };
  std::sort(ids.begin(), ids.end(), [&](uint16_t a, uint16_t b) { return off(a) != off(b) ? off(a) < off(b) : a < b; });
  size_t lo = size_t(std::find(ids.begin(), ids.end(), first) - ids.begin()); if (lo == ids.size()) return {first};
  size_t hi = lo; uint32_t from = off(first), to = end(first);
  while (hi + 1 < ids.size() && off(ids[hi + 1]) <= to + kGap && std::max(to, end(ids[hi + 1])) - from <= kMost) { ++hi; to = std::max(to, end(ids[hi])); }
  while (lo > 0 && end(ids[lo - 1]) + kGap >= from && to - off(ids[lo - 1]) <= kMost) { --lo; from = off(ids[lo]); }
  return std::vector<uint16_t>(ids.begin() + std::ptrdiff_t(lo), ids.begin() + std::ptrdiff_t(hi) + 1);
}
void ShapePack::ReadBatch(const std::vector<uint16_t>& ids, std::vector<Loaded>* out) const {
  uint32_t from = 0xFFFFFFFFu, to = 0;
  for (uint16_t i : ids) { auto it = index_.find(i); if (it == index_.end()) return; from = std::min(from, it->second.off); to = std::max(to, it->second.off + it->second.size); }
  std::vector<uint8_t> b; if (ids.empty() || !fs_ || !fs_->ReadRange(path_, from, to - from, &b)) return;
  for (uint16_t i : ids) { const Ent& e = index_.find(i)->second; Loaded l; l.id = i; l.shape = Decode(b.data() + (e.off - from), e.size, e); if (l.shape) out->push_back(std::move(l)); }
}
void ShapePack::Preload(const std::vector<uint16_t>& ids) {
  std::vector<uint16_t> miss; std::unordered_set<uint16_t> seen;
  for (uint16_t i : ids) if (fs_ && !Cached(i) && !resident_.count(i) && index_.count(i) && seen.insert(i).second) { if (loader_) loader_->Finish(this, i); if (!Cached(i)) miss.push_back(i); }
  miss.erase(std::remove_if(miss.begin(), miss.end(), [&](uint16_t i) { return Cached(i); }), miss.end());
  while (!miss.empty()) {
    const std::vector<uint16_t> b = NextBatch(miss[0], miss); std::vector<Loaded> got; ReadBatch(b, &got); for (auto& s : got) Adopt(std::move(s));
    const std::unordered_set<uint16_t> done(b.begin(), b.end()); miss.erase(std::remove_if(miss.begin(), miss.end(), [&](uint16_t i) { return done.count(i) != 0; }), miss.end());
  }
}

std::unique_ptr<Shape> ShapePack::Decode(const uint8_t* d, size_t n, const Ent& e) {
  auto s = std::make_unique<Shape>();
  std::memcpy(s->bounds, e.bounds, sizeof s->bounds);
  Rd r(d, n);
  uint32_t np = r.u32();
  for (uint32_t i = 0; i < np && !r.bad; ++i) {
    ShapePart p;
    p.kind = r.u8(); p.fillType = r.u8(); p.paint = r.u16();
    for (auto& c4 : p.rgba) c4 = r.u8();
    uint32_t vc = r.u32(), ic = r.u32(), fl = r.u32();
    float ox = r.f32(), oy = r.f32(), sc = r.f32();
    if (vc > (1u << 24) || ic > (1u << 26)) { r.bad = true; break; }
    p.v.resize(size_t(vc) * 2);
    for (uint32_t k = 0; k < vc * 2; k += 2) { p.v[k] = ox + (r.s16() + 32768) * sc; p.v[k + 1] = oy + (r.s16() + 32768) * sc; }
    p.idx.resize(ic);
    for (auto& x : p.idx) x = (fl & 1) ? r.u32() : r.u16();
    for (uint32_t x : p.idx) if (x >= vc) { r.bad = true; break; }
    s->parts.push_back(std::move(p));
  }
  if (r.bad) return nullptr;
  return s;
}

void ShapePack::Trim(size_t maxBytes) {
  ++clock_; if (cacheBytes_ <= maxBytes) return;
  std::vector<std::pair<uint32_t, uint16_t>> v; v.reserve(cache_.size()); for (auto& c : cache_) if (!pinned_.count(c.first)) v.push_back({clock_ - c.second.used, c.first});
  std::sort(v.begin(), v.end(), [](auto& a, auto& b) { return a.first > b.first; });
  for (auto& e : v) { if (cacheBytes_ <= maxBytes / 4 * 3) break; auto it = cache_.find(e.second); cacheBytes_ -= it->second.bytes; cache_.erase(it); }
}

// ---------------------------------------------------------------- TimelinePack
namespace {
// Reads one sprite record. With `d` null the record is only skipped (used to index the pack without decoding it).
bool ReadSprite(Rd& r, SpriteDef* d, uint16_t* id, const TimelinePack& tp) {
  *id = r.u16(); const uint16_t frames = r.u16(), nl = r.u16(); r.u16(); const uint32_t ncmd = r.u32();
  if (r.bad || ncmd > (1u << 26)) return false;
  if (d) { d->id = *id; d->frames = frames; d->cmds.reserve(ncmd); }
  for (uint16_t k = 0; k < nl; ++k) { uint32_t n = r.u32(); uint16_t f = r.u16(); r.u16(); if (d) d->labels.emplace_back(tp.Str(int32_t(n)), f); }
  for (uint32_t k = 0; k < ncmd && !r.bad; ++k) {
    Cmd c; c.frame = r.u16(); c.op = r.u8(); r.u8();
    if (c.op == 1) {
      Place& p = c.p; p.depth = c.depth = r.u16(); p.flags = r.u16();
      if (p.flags & 1) p.ch = r.u16();
      if (p.flags & 4) for (auto& f : p.m) f = r.f32();
      if (p.flags & 8) for (auto& f : p.cx) f = r.f32();
      if (p.flags & 16) p.ratio = r.u16();
      if (p.flags & 32) p.name = int32_t(r.u32());
      if (p.flags & 64) p.clip = r.u16();
      if (p.flags & 128) p.blend = r.u8();
      if (p.flags & 512) p.visible = r.u8();
      if (p.flags & 256) for (uint8_t nf = r.u8(); nf && !r.bad; --nf) { Filter f; f.type = r.u8(); uint8_t nv = r.u8(); r.u16(); for (uint8_t z = 0; z < nv; ++z) { float x = r.f32(); if (d) f.v.push_back(x); } if (d) p.filters.push_back(std::move(f)); }
    } else if (c.op == 2) { c.depth = r.u16(); r.u16(); }
    else if (c.op == 3) { c.a = r.u16(); c.b = r.u16(); }
    else if (c.op == 4) { c.bytes = r.u32(); }
    else return false;
    if (d) d->cmds.push_back(std::move(c));
  }
  if (!d) return !r.bad;
  d->frameStart.assign(size_t(frames) + 3, uint32_t(d->cmds.size()));  // frameStart[q] = index of the first cmd with frame >= q
  size_t q = 0;
  for (uint32_t k = 0; k < d->cmds.size(); ++k) while (q <= d->cmds[k].frame && q < d->frameStart.size()) d->frameStart[q++] = k;
  return !r.bad;
}
}  // namespace

bool TimelinePack::Open(std::vector<uint8_t> bytes, std::string* err) {
  b_ = std::move(bytes); Rd r(b_.data(), b_.size());
  if (b_.size() < 32 || std::memcmp(b_.data(), "HTL1", 4) != 0) { if (err) *err = "bad HTL1 magic"; return false; }
  r.o = 4; if (r.u32() != 1) { if (err) *err = "bad HTL1 version"; return false; }
  fps_ = r.f32(); stage[0] = r.f32(); stage[1] = r.f32();
  uint32_t ns = r.u32(), blob = r.u32(), nc = r.u32(), nsp = r.u32();
  if (r.bad || size_t(ns) * 4 > b_.size()) { if (err) *err = "truncated strings"; return false; }
  std::vector<uint32_t> so(ns);
  for (auto& x : so) x = r.u32();
  size_t bo = r.o; r.o += blob;
  if (r.bad || r.o > b_.size()) { if (err) *err = "truncated strings"; return false; }
  for (uint32_t off : so) { if (off >= blob) { if (err) *err = "bad string offset"; return false; } strs_.emplace_back(reinterpret_cast<const char*>(b_.data() + bo + off)); }
  for (uint32_t i = 0; i < nc; ++i) { uint16_t id = r.u16(); uint8_t t = r.u8(); r.u8(); types_[id] = CharType(t); }
  for (uint32_t s = 0; s <= nsp; ++s) {
    const uint32_t at = uint32_t(r.o); uint16_t id = 0;
    if (!ReadSprite(r, nullptr, &id, *this)) { if (err) *err = "truncated timeline pack"; return false; }
    at_[id] = at;
  }
  return true;
}

const SpriteDef* TimelinePack::Sprite(uint16_t id) const {
  auto c = sprites_.find(id); if (c != sprites_.end()) return c->second.get();
  auto it = at_.find(id); if (it == at_.end()) return nullptr;
  Rd r(b_.data(), b_.size(), it->second); auto d = std::make_unique<SpriteDef>(); uint16_t i = 0;
  if (!ReadSprite(r, d.get(), &i, *this)) return nullptr;
  return (sprites_[id] = std::move(d)).get();
}
void TimelinePack::Trim(const std::function<bool(const SpriteDef*)>& inUse) {
  for (auto it = sprites_.begin(); it != sprites_.end();) if (inUse(it->second.get())) ++it; else it = sprites_.erase(it);
}

std::vector<uint8_t> CanvasToRgba8(const Canvas& cv) {
  std::vector<uint8_t> o(size_t(cv.w) * cv.h * 4);
  for (size_t k = 0; k < size_t(cv.w) * cv.h; ++k) {
    const float* s = &cv.px[k * 4]; float a = s[3];
    float inv = a > 1e-6f ? 1.f / a : 0.f;
    o[k * 4 + 0] = uint8_t(std::clamp(s[0] * inv, 0.f, 1.f) * 255.f + 0.5f);
    o[k * 4 + 1] = uint8_t(std::clamp(s[1] * inv, 0.f, 1.f) * 255.f + 0.5f);
    o[k * 4 + 2] = uint8_t(std::clamp(s[2] * inv, 0.f, 1.f) * 255.f + 0.5f);
    o[k * 4 + 3] = uint8_t(std::clamp(a, 0.f, 1.f) * 255.f + 0.5f);
  }
  return o;
}

}  // namespace hs
