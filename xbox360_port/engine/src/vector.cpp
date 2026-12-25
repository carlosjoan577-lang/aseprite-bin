#include "vector.h"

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
  if (c != cache_.end()) return c->second.get();
  auto it = index_.find(id);
  if (it == index_.end()) return nullptr;
  if (fs_) {
    std::vector<uint8_t> blob;
    if (!fs_->ReadRange(path_, it->second.off, it->second.size, &blob)) return nullptr;
    return Decode(blob.data(), blob.size(), id, it->second);
  }
  return Decode(b_.data() + it->second.off, b_.size() - it->second.off, id, it->second);
}

const Shape* ShapePack::Decode(const uint8_t* d, size_t n, uint16_t id, const Ent& e) {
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
  for (const auto& p : s->parts) cacheBytes_ += p.v.size() * 4 + p.idx.size() * 4;
  return (cache_[id] = std::move(s)).get();
}

void ShapePack::Trim(size_t maxBytes) { if (cacheBytes_ > maxBytes) { cache_.clear(); cacheBytes_ = 0; } }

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

// ---------------------------------------------------------------- player
Inst* Inst::Child(const std::string& n) const { for (auto& k : kids) if (k.second->name == n) return k.second.get(); return nullptr; }
Inst::~Inst() { if (owner) owner->Unreg(uid); }

static void ApplyProps(Inst& i, const Place& p, const TimelinePack& tl) {
  if (p.flags & 4) std::memcpy(i.m, p.m, sizeof i.m);
  if (p.flags & 8) std::memcpy(i.cx, p.cx, sizeof i.cx);
  if (p.flags & 16) i.ratio = p.ratio;
  if (p.flags & 32) i.name = tl.Str(p.name);
  if (p.flags & 64) i.clip = p.clip;
  if (p.flags & 128) i.blend = p.blend;
  if (p.flags & 256) i.filters = p.filters;
  if (p.flags & 512) i.visible = p.visible != 0;
}

std::unique_ptr<Inst> VectorPlayer::Make(uint16_t ch, const Place* p, Inst* parent) {
  auto i = std::make_unique<Inst>();
  i->ch = ch; i->type = tl_.TypeOf(ch); i->born = tick_; i->uid = nextUid_++; i->parent = parent; i->owner = this;
  live_[i->uid] = i.get();
  if (p) { i->depth = p->depth; ApplyProps(*i, *p, tl_); }
  if (i->type == kCharSprite) {
    i->def = tl_.Sprite(ch);
    if (i->def) { Build(*i, 1); Enter(*i, 1); }
  }
  return i;
}

Inst* VectorPlayer::Start(uint16_t sprite) {
  overlays_.clear(); root_.reset(); live_.clear(); queue_.clear();
  tick_ = 0;
  root_ = Make(sprite, nullptr, nullptr);
  return root_.get();
}

Inst* VectorPlayer::PushOverlay(uint16_t sprite) {
  overlays_.push_back(Make(sprite, nullptr, nullptr));
  return overlays_.back().get();
}

void VectorPlayer::Apply(Inst& i, const Cmd& c) {
  if (c.op == 2) { i.kids.erase(c.depth); return; }
  if (c.op != 1) return;
  const Place& p = c.p; auto it = i.kids.find(p.depth);
  if (p.flags & 2) {  // move
    if (it == i.kids.end()) { if (p.flags & 1) i.kids[p.depth] = Make(p.ch, &p, &i); return; }
    if ((p.flags & 1) && it->second->ch != p.ch) {
      auto n = Make(p.ch, &p, &i);
      if (!(p.flags & 4)) std::memcpy(n->m, it->second->m, sizeof n->m);
      if (!(p.flags & 8)) std::memcpy(n->cx, it->second->cx, sizeof n->cx);
      it->second = std::move(n);
    } else ApplyProps(*it->second, p, tl_);
    return;
  }
  if (p.flags & 1) i.kids[p.depth] = Make(p.ch, &p, &i);
}

// Rebuild i's display list as of `frame` (replay frames 1..frame), keeping instances whose depth and character still match.
void VectorPlayer::Build(Inst& i, uint16_t frame) {
  if (!i.def) return;
  struct St { Place p; bool has = false; };
  std::map<uint16_t, St> st;
  for (const Cmd& c : i.def->cmds) {
    if (c.frame > frame) break;
    if (c.op == 2) { st.erase(c.depth); continue; }
    if (c.op != 1) continue;
    St& s = st[c.depth];
    const Place& p = c.p;
    if ((p.flags & 2) && s.has) {
      Place q = s.p; q.depth = p.depth;
      if (p.flags & 1) { q.ch = p.ch; q.flags |= 1; }
      if (p.flags & 4) { std::memcpy(q.m, p.m, sizeof q.m); q.flags |= 4; }
      if (p.flags & 8) { std::memcpy(q.cx, p.cx, sizeof q.cx); q.flags |= 8; }
      if (p.flags & 16) { q.ratio = p.ratio; q.flags |= 16; }
      if (p.flags & 32) { q.name = p.name; q.flags |= 32; }
      if (p.flags & 64) { q.clip = p.clip; q.flags |= 64; }
      if (p.flags & 128) { q.blend = p.blend; q.flags |= 128; }
      if (p.flags & 256) { q.filters = p.filters; q.flags |= 256; }
      if (p.flags & 512) { q.visible = p.visible; q.flags |= 512; }
      s.p = std::move(q);
    } else if (p.flags & 1) { s.p = p; s.has = true; }
  }
  for (auto it = i.kids.begin(); it != i.kids.end();) {
    auto s = st.find(it->first);
    if (s == st.end() || !s->second.has || s->second.p.ch != it->second->ch) it = i.kids.erase(it); else ++it;
  }
  for (auto& [d, s] : st) {
    if (!s.has) continue;
    auto it = i.kids.find(d);
    if (it == i.kids.end()) i.kids[d] = Make(s.p.ch, &s.p, &i);
    else { Place q = s.p; q.flags |= 4 | 8; ApplyProps(*it->second, q, tl_); }
  }
  i.frame = frame;
}

void VectorPlayer::GotoFrame(Inst& i, uint16_t frame) {
  if (!i.def) return;
  frame = std::max<uint16_t>(1, std::min(frame, i.def->frames));
  Build(i, frame);
}

bool VectorPlayer::LabelFrame(const Inst& i, const std::string& label, uint16_t* frame) const {
  if (!i.def) return false;
  for (const auto& l : i.def->labels) if (l.first == label) { *frame = l.second; return true; }
  return false;
}

Inst* VectorPlayer::Resolve(Inst& from, const std::string& path) const {
  Inst* cur = &from; size_t pos = 0;
  while (cur && pos <= path.size()) {
    size_t dot = path.find('.', pos); std::string seg = path.substr(pos, dot == std::string::npos ? std::string::npos : dot - pos);
    pos = dot == std::string::npos ? path.size() + 1 : dot + 1;
    if (seg.empty() || seg == "this") continue;
    if (seg == "parent") cur = cur->parent; else if (seg == "root") { while (cur->parent) cur = cur->parent; }
    else cur = cur->Child(seg);
  }
  return cur;
}

void VectorPlayer::Step(Inst& i) {
  if (i.born == tick_ || !i.def) return;
  std::vector<uint64_t> before;
  for (auto& k : i.kids) before.push_back(k.second->uid);
  if (i.playing && i.def->frames > 1) {
    uint16_t f = uint16_t(i.frame + 1);
    if (f > i.def->frames) { Build(i, 1); Enter(i, 1); }
    else {
      uint32_t a = i.def->frameStart[f], b = i.def->frameStart[f + 1];
      for (uint32_t k = a; k < b; ++k) Apply(i, i.def->cmds[k]);
      i.frame = f; Enter(i, f);
    }
  }
  for (uint64_t u : before) if (Inst* k = Find(u)) Step(*k);
}

void VectorPlayer::RunQueued() {
  for (int guard = 0; !queue_.empty() && guard < 100000; ++guard) {
    auto [uid, f] = queue_.front(); queue_.pop_front();
    Inst* i = Find(uid);
    if (i && hook_) hook_(*i, f);
  }
  queue_.clear();
}

void VectorPlayer::Tick() {
  ++tick_;
  if (root_) Step(*root_);
  std::vector<uint64_t> ov; for (auto& o : overlays_) ov.push_back(o->uid);
  for (uint64_t u : ov) if (Inst* o = Find(u)) Step(*o);
  RunQueued();
}

bool InstBounds(const Inst& i, ShapePack& shapes, float zoom, float out[4]) {
  float mn[2] = {1e30f, 1e30f}, mx[2] = {-1e30f, -1e30f}; bool any = false;
  struct Walk { ShapePack& sp; float* mn; float* mx; bool* any; float zoom;
    void Go(const Inst& n, const float pm[6]) {
      float m[6] = {pm[0] * n.m[0] + pm[2] * n.m[1], pm[1] * n.m[0] + pm[3] * n.m[1], pm[0] * n.m[2] + pm[2] * n.m[3], pm[1] * n.m[2] + pm[3] * n.m[3],
                    pm[0] * n.m[4] + pm[2] * n.m[5] + pm[4], pm[1] * n.m[4] + pm[3] * n.m[5] + pm[5]};
      if (n.type == kCharShape || n.type == kCharText || n.type == kCharMorph) {
        const Shape* s = sp.Get(n.type == kCharMorph ? sp.MorphShape(n.ch, n.ratio) : n.ch);
        if (!s) return;
        const float* b = s->bounds;
        if (b[2] <= b[0] || b[3] <= b[1]) return;
        for (int c = 0; c < 4; ++c) {
          float x = (c & 1) ? b[2] : b[0], y = (c & 2) ? b[3] : b[1];
          float X = (m[0] * x + m[2] * y + m[4]) * zoom / 20.f, Y = (m[1] * x + m[3] * y + m[5]) * zoom / 20.f;
          mn[0] = std::min(mn[0], X); mn[1] = std::min(mn[1], Y); mx[0] = std::max(mx[0], X); mx[1] = std::max(mx[1], Y); *any = true;
        }
        return;
      }
      for (const auto& k : n.kids) if (k.second->visible) Go(*k.second, m);
    } } w{shapes, mn, mx, &any, zoom};
  const float id[6] = {1, 0, 0, 1, 0, 0};
  w.Go(i, id);
  if (!any) return false;
  out[0] = mn[0]; out[1] = mn[1]; out[2] = mx[0]; out[3] = mx[1];
  return true;
}

}  // namespace hs

// ---------------------------------------------------------------- software rasteriser
namespace hs {
namespace {

struct M { float a, b, c, d, tx, ty; };  // x' = a x + c y + tx ; y' = b x + d y + ty  (SWF: [sx, r0, r1, sy, tx, ty])
M FromSwf(const float* m) { return {m[0], m[1], m[2], m[3], m[4], m[5]}; }
M Mul(const M& p, const M& l) {  // p * l : apply l first, then p
  return {p.a * l.a + p.c * l.b, p.b * l.a + p.d * l.b, p.a * l.c + p.c * l.d, p.b * l.c + p.d * l.d,
          p.a * l.tx + p.c * l.ty + p.tx, p.b * l.tx + p.d * l.ty + p.ty};
}
bool Invert(const M& m, M* o) {
  float det = m.a * m.d - m.b * m.c;
  if (std::fabs(det) < 1e-12f) return false;
  float id = 1.f / det;
  o->a = m.d * id; o->b = -m.b * id; o->c = -m.c * id; o->d = m.a * id;
  o->tx = -(o->a * m.tx + o->c * m.ty); o->ty = -(o->b * m.tx + o->d * m.ty);
  return true;
}

struct Fill {  // resolved colour source for a part
  const Paint* paint = nullptr; M inv{}; float rgba[4] = {0, 0, 0, 1};
};

void Gradient(const Paint& p, float t, float out[4]) {
  t = std::clamp(t, 0.f, 1.f); float pos = t * 255.f;
  const auto& s = p.stops;
  if (s.empty()) { out[0] = out[1] = out[2] = 0; out[3] = 1; return; }
  size_t i = 0;
  while (i + 1 < s.size() && pos > s[i + 1].ratio) ++i;
  const auto& a = s[i]; const auto& b = s[std::min(i + 1, s.size() - 1)];
  float f = (b.ratio == a.ratio) ? 0.f : std::clamp((pos - a.ratio) / float(b.ratio - a.ratio), 0.f, 1.f);
  if (pos <= s[0].ratio) { f = 0; }
  out[0] = (a.r + (b.r - a.r) * f) / 255.f; out[1] = (a.g + (b.g - a.g) * f) / 255.f;
  out[2] = (a.b + (b.b - a.b) * f) / 255.f; out[3] = (a.a + (b.a - a.a) * f) / 255.f;
}

struct Ctx {
  Canvas& c;  // current target (a scratch layer while drawing masked groups)
  ShapePack& shapes; const TimelinePack& tl; float zoom;
};

void Tri(Canvas& cv, const float* p, const Fill& f, const M& toGradient, const float cx[8], const Image* bmp) {
  float minx = std::min({p[0], p[2], p[4]}), maxx = std::max({p[0], p[2], p[4]});
  float miny = std::min({p[1], p[3], p[5]}), maxy = std::max({p[1], p[3], p[5]});
  int x0 = std::max(0, int(std::floor(minx - 0.5f))), x1 = std::min(cv.w - 1, int(std::ceil(maxx - 0.5f)));
  int y0 = std::max(0, int(std::floor(miny - 0.5f))), y1 = std::min(cv.h - 1, int(std::ceil(maxy - 0.5f)));
  float den = (p[3] - p[5]) * (p[0] - p[4]) + (p[4] - p[2]) * (p[1] - p[5]);
  if (std::fabs(den) < 1e-12f) return;
  float id = 1.f / den;
  for (int y = y0; y <= y1; ++y) {
    for (int x = x0; x <= x1; ++x) {
      float px = x + 0.5f, py = y + 0.5f;
      float l0 = ((p[3] - p[5]) * (px - p[4]) + (p[4] - p[2]) * (py - p[5])) * id;
      float l1 = ((p[5] - p[1]) * (px - p[4]) + (p[0] - p[4]) * (py - p[5])) * id;
      float l2 = 1.f - l0 - l1;
      if (l0 < 0 || l1 < 0 || l2 < 0) continue;
      float col[4] = {f.rgba[0], f.rgba[1], f.rgba[2], f.rgba[3]};
      if (f.paint && (f.paint->type == 1 || f.paint->type == 2 || f.paint->type == 3)) {
        float gx = toGradient.a * px + toGradient.c * py + toGradient.tx, gy = toGradient.b * px + toGradient.d * py + toGradient.ty;
        float t = f.paint->type == 1 ? (gx + 16384.f) / 32768.f : std::sqrt(gx * gx + gy * gy) / 16384.f;
        Gradient(*f.paint, t, col);
      } else if (f.paint && f.paint->type == 4 && bmp && bmp->w > 0) {
        float u = toGradient.a * px + toGradient.c * py + toGradient.tx, v = toGradient.b * px + toGradient.d * py + toGradient.ty;
        int iu = int(std::floor(u)), iv = int(std::floor(v));
        if (f.paint->repeat) { iu = ((iu % bmp->w) + bmp->w) % bmp->w; iv = ((iv % bmp->h) + bmp->h) % bmp->h; }
        else { iu = std::clamp(iu, 0, bmp->w - 1); iv = std::clamp(iv, 0, bmp->h - 1); }
        const uint8_t* q = &bmp->rgba[(size_t(iv) * bmp->w + iu) * 4]; float qa = q[3] / 255.f;
        col[0] = q[0] / 255.f; col[1] = q[1] / 255.f; col[2] = q[2] / 255.f; col[3] = qa;
      }
      float a = col[3];
      float r = col[0] * cx[0] + cx[4] / 255.f, g = col[1] * cx[1] + cx[5] / 255.f, b = col[2] * cx[2] + cx[6] / 255.f;
      a = a * cx[3] + cx[7] / 255.f;
      a = std::clamp(a, 0.f, 1.f); r = std::clamp(r, 0.f, 1.f); g = std::clamp(g, 0.f, 1.f); b = std::clamp(b, 0.f, 1.f);
      float* d = &cv.px[(size_t(y) * cv.w + x) * 4];
      float ia = 1.f - a;
      d[0] = r * a + d[0] * ia; d[1] = g * a + d[1] * ia; d[2] = b * a + d[2] * ia; d[3] = a + d[3] * ia;
    }
  }
}

void Draw(Ctx& c, const Inst& i, const M& parent, const float pcx[8]);
void DrawBody(Ctx& c, const Inst& i, const M& parent, const float pcx[8]);

// Children in depth order. A child with clipDepth=N is a mask for the siblings at depths (its depth, N]: they are drawn into a
// scratch layer that is multiplied by the mask's coverage before compositing (on the GPU this is the stencil path).
void DrawKids(Ctx& c, const Inst& i, const M& m, const float cx[8]) {
  for (auto it = i.kids.begin(); it != i.kids.end(); ++it) {
    const Inst& k = *it->second;
    if (k.clip == 0) { Draw(c, k, m, cx); continue; }
    Canvas mask(c.c.w, c.c.h), layer(c.c.w, c.c.h);
    Canvas* saved = &c.c;
    Ctx mc{mask, c.shapes, c.tl, c.zoom}; Draw(mc, k, m, cx);
    Ctx lc{layer, c.shapes, c.tl, c.zoom};
    auto j = std::next(it);
    for (; j != i.kids.end() && j->first <= k.clip; ++j) Draw(lc, *j->second, m, cx);
    for (size_t q = 0; q < size_t(saved->w) * saved->h; ++q) {
      float ma = mask.px[q * 4 + 3]; const float* l = &layer.px[q * 4]; float* d = &saved->px[q * 4];
      float la = l[3] * ma, ia = 1.f - la;
      d[0] = l[0] * ma + d[0] * ia; d[1] = l[1] * ma + d[1] * ia; d[2] = l[2] * ma + d[2] * ia; d[3] = la + d[3] * ia;
    }
    it = std::prev(j);
  }
}

// ---- filters (software path; the GPU path does the same on an offscreen target)
void Blur1D(std::vector<float>& a, int w, int h, int r, bool horiz) {
  if (r <= 0) return;
  int n = horiz ? w : h, lines = horiz ? h : w; std::vector<float> tmp(static_cast<size_t>(n));
  int win = 2 * r + 1;
  for (int l = 0; l < lines; ++l) {
    for (int ch = 0; ch < 1; ++ch) {
      float acc = 0;
      auto at = [&](int k) { if (k < 0 || k >= n) return 0.f; return horiz ? a[size_t(l) * w + k] : a[size_t(k) * w + l]; };
      for (int k = -r; k <= r; ++k) acc += at(k);
      for (int k = 0; k < n; ++k) { tmp[size_t(k)] = acc / win; acc += at(k + r + 1) - at(k - r); }
      for (int k = 0; k < n; ++k) (horiz ? a[size_t(l) * w + k] : a[size_t(k) * w + l]) = tmp[size_t(k)];
    }
  }
}
void BlurAlpha(std::vector<float>& a, int w, int h, float bx, float by, int passes) {
  for (int p = 0; p < std::max(1, passes); ++p) { Blur1D(a, w, h, int(std::lround((bx - 1) / 2.0f)), true); Blur1D(a, w, h, int(std::lround((by - 1) / 2.0f)), false); }
}

void ApplyFilters(Canvas& dst, Canvas& layer, const std::vector<Filter>& fl, float zoom) {
  const int w = layer.w, h = layer.h; const size_t N = size_t(w) * h;
  for (const Filter& f : fl) {
    const auto& v = f.v;
    if (f.type == 6 && v.size() >= 20) {  // colour matrix on straight colour
      for (size_t q = 0; q < N; ++q) {
        float* p = &layer.px[q * 4]; float a = p[3]; if (a <= 0) continue;
        float c[4] = {p[0] / a, p[1] / a, p[2] / a, a}, o[4];
        for (int r = 0; r < 4; ++r) o[r] = std::clamp(v[r * 5] * c[0] + v[r * 5 + 1] * c[1] + v[r * 5 + 2] * c[2] + v[r * 5 + 3] * c[3] + v[r * 5 + 4] / 255.f, 0.f, 1.f);
        p[0] = o[0] * o[3]; p[1] = o[1] * o[3]; p[2] = o[2] * o[3]; p[3] = o[3];
      }
    } else if (f.type == 1 && v.size() >= 3) {  // blur
      for (int ch = 0; ch < 4; ++ch) {
        std::vector<float> a(N); for (size_t q = 0; q < N; ++q) a[q] = layer.px[q * 4 + ch];
        BlurAlpha(a, w, h, v[0] * zoom, v[1] * zoom, int(v[2]));
        for (size_t q = 0; q < N; ++q) layer.px[q * 4 + ch] = a[q];
      }
    } else if ((f.type == 0 && v.size() >= 14) || (f.type == 2 && v.size() >= 11)) {  // drop shadow / glow
      bool sh = f.type == 0; int o = 4;
      float bx = v[o], by = v[o + 1], ang = sh ? v[o + 2] : 0, dist = sh ? v[o + 3] : 0; int k = sh ? o + 4 : o + 2;
      float strength = v[k]; bool inner = v[k + 1] != 0, knock = v[k + 2] != 0; int passes = int(v[k + 4] > 0 ? v[k + 4] : 1);
      float dx = std::cos(ang * 3.14159265f / 180.f) * dist * zoom, dy = std::sin(ang * 3.14159265f / 180.f) * dist * zoom;
      std::vector<float> a(N, 0.f);
      for (int y = 0; y < h; ++y) for (int x = 0; x < w; ++x) {
        int sx = int(std::lround(x - dx)), sy = int(std::lround(y - dy));
        if (sx < 0 || sy < 0 || sx >= w || sy >= h) continue;
        float al = layer.px[(size_t(sy) * w + sx) * 4 + 3]; a[size_t(y) * w + x] = inner ? 1.f - al : al;
      }
      BlurAlpha(a, w, h, bx * zoom, by * zoom, passes);
      float col[4] = {v[0] / 255.f, v[1] / 255.f, v[2] / 255.f, v[3] / 255.f};
      for (size_t q = 0; q < N; ++q) {
        float* p = &layer.px[q * 4]; float own = p[3];
        float g = std::clamp(a[q] * strength, 0.f, 1.f) * col[3];
        if (inner) g *= own;
        float gr[4] = {col[0] * g, col[1] * g, col[2] * g, g};
        if (knock) { float m = inner ? 0.f : 1.f - own; for (int c = 0; c < 4; ++c) p[c] = gr[c] * (inner ? 1.f : m); if (inner) { /* knockout inner: glow only */ } }
        else if (inner) { float ia = 1.f - g; for (int c = 0; c < 4; ++c) p[c] = gr[c] + p[c] * ia; p[3] = std::max(p[3], own); }
        else { float ia = 1.f - own; for (int c = 0; c < 4; ++c) p[c] = p[c] + gr[c] * ia; }
      }
    }
  }
  for (size_t q = 0; q < N; ++q) {
    const float* l = &layer.px[q * 4]; float* d = &dst.px[q * 4]; float ia = 1.f - l[3];
    for (int c = 0; c < 4; ++c) d[c] = l[c] + d[c] * ia;
  }
}

void Draw(Ctx& c, const Inst& i, const M& parent, const float pcx[8]) {
  if (!i.visible) return;
  if (!i.filters.empty()) {
    Canvas layer(c.c.w, c.c.h); Ctx lc{layer, c.shapes, c.tl, c.zoom};
    DrawBody(lc, i, parent, pcx);
    ApplyFilters(c.c, layer, i.filters, c.zoom);
    return;
  }
  DrawBody(c, i, parent, pcx);
}

void DrawBody(Ctx& c, const Inst& i, const M& parent, const float pcx[8]) {
  if (!i.visible) return;
  M m = Mul(parent, FromSwf(i.m));
  float cx[8];  // compose colour transforms: outer applied after inner
  for (int k = 0; k < 4; ++k) { cx[k] = pcx[k] * i.cx[k]; cx[4 + k] = pcx[k] * i.cx[4 + k] + pcx[4 + k]; }
  if (i.type == kCharShape || i.type == kCharMorph || i.type == kCharText) {
    const Shape* s = c.shapes.Get(i.type == kCharMorph ? c.shapes.MorphShape(i.ch, i.ratio) : i.ch);
    if (!s) return;
    const M& tw = m;  // root matrix already carries zoom/20 (twips -> px), so shape twips map straight to pixels
    for (const ShapePart& pt : s->parts) {
      Fill f;
      f.rgba[0] = pt.rgba[0] / 255.f; f.rgba[1] = pt.rgba[1] / 255.f; f.rgba[2] = pt.rgba[2] / 255.f; f.rgba[3] = pt.rgba[3] / 255.f;
      M g{};
      if (pt.fillType == 1 && pt.paint != 0xFFFF) {
        f.paint = &c.shapes.GetPaint(pt.paint);
        // gradient space -> shape twips -> screen. Screen-to-gradient = inverse(shapeToScreen * paintMatrix)
        M pm = FromSwf(f.paint->m); pm.a /= 1; M full = Mul(tw, pm);
        if (!Invert(full, &g)) continue;
      }
      for (size_t k = 0; k + 2 < pt.idx.size(); k += 3) {
        float p[6];
        for (int q = 0; q < 3; ++q) {
          float x = pt.v[pt.idx[k + q] * 2], y = pt.v[pt.idx[k + q] * 2 + 1];
          p[q * 2] = tw.a * x + tw.c * y + tw.tx; p[q * 2 + 1] = tw.b * x + tw.d * y + tw.ty;
        }
        Tri(c.c, p, f, g, cx, f.paint && f.paint->type == 4 ? c.shapes.GetImage(f.paint->bitmapId) : nullptr);
      }
    }
    return;
  }
  // Pixel-space children carry the 1/20 twip->px scale only at the shape leaf: translation of placements is in twips.
  DrawKids(c, i, m, cx);
}

}  // namespace

void RenderInst(const Inst& root, ShapePack& shapes, const TimelinePack& tl, Canvas& cv, float zoom) {
  Ctx c{cv, shapes, tl, zoom};
  // Placement translations are twips; shapes are twips; one uniform twip->px scale at the root keeps the maths in one unit.
  M base = {zoom / 20.f, 0, 0, zoom / 20.f, 0, 0};
  float id8[8] = {1, 1, 1, 1, 0, 0, 0, 0};
  Draw(c, root, base, id8);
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
