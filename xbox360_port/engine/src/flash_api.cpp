// flash_api.cpp - the flash.* / AIR classes the games touch, bound to the Player.
#include <algorithm>
#include <cmath>
#include <cstring>

#include "flashplayer.h"

namespace hs {
using namespace av;

struct Bytes final : Obj { std::vector<uint8_t> b; size_t pos = 0; };
struct FileObj final : Obj { std::string path; };
struct StreamObj final : Obj { std::string path; std::vector<uint8_t> b; size_t pos = 0; bool write = false, open = false; };
struct SoundObj final : Obj { Lib* lib = nullptr; uint16_t id = 0; };
struct ChanObj final : Disp { int voice = -1; double stoppedAt = 0; };

// ---------------------------------------------------------------- deflate (save files are raw-deflate, as written by AIR)
namespace {
struct Bits { const std::vector<uint8_t>& d; size_t p = 0; uint32_t acc = 0; int n = 0; bool bad = false;
  uint32_t Get(int k) { while (n < k) { if (p >= d.size()) { bad = true; return 0; } acc |= uint32_t(d[p++]) << n; n += 8; } uint32_t v = acc & ((1u << k) - 1); acc >>= k; n -= k; return v; } };
struct Huff { uint16_t count[16] = {}, sym[320] = {};
  void Build(const uint8_t* len, int n) { std::fill(std::begin(count), std::end(count), uint16_t(0)); for (int i = 0; i < n; ++i) ++count[len[i]]; count[0] = 0; uint16_t off[16] = {}; for (int i = 1; i < 15; ++i) off[i + 1] = uint16_t(off[i] + count[i]); for (int i = 0; i < n; ++i) if (len[i]) sym[off[len[i]]++] = uint16_t(i); }
  int Decode(Bits& b) const { int code = 0, first = 0, index = 0; for (int l = 1; l < 16; ++l) { code |= int(b.Get(1)); int c = count[l]; if (code - c < first) return sym[index + code - first]; index += c; first = (first + c) << 1; code <<= 1; if (b.bad) return -1; } return -1; } };
bool Inflate(const std::vector<uint8_t>& in, std::vector<uint8_t>* out) {
  static const uint16_t LB[] = {3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258}, LE[] = {0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0};
  static const uint16_t DB[] = {1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577}, DE[] = {0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13};
  Bits b{in}; out->clear();
  for (bool last = false; !last;) {
    last = b.Get(1) != 0; uint32_t type = b.Get(2); if (b.bad || type == 3) return false;
    if (type == 0) { b.acc = 0; b.n = 0; if (b.p + 4 > in.size()) return false; size_t l = in[b.p] | (in[b.p + 1] << 8); b.p += 4; if (b.p + l > in.size()) return false; out->insert(out->end(), in.begin() + std::ptrdiff_t(b.p), in.begin() + std::ptrdiff_t(b.p + l)); b.p += l; continue; }
    Huff L, D; uint8_t len[320] = {};
    if (type == 1) { for (int i = 0; i < 288; ++i) len[i] = i < 144 ? 8 : i < 256 ? 9 : i < 280 ? 7 : 8; L.Build(len, 288); std::fill(len, len + 30, uint8_t(5)); D.Build(len, 30); }
    else {
      static const uint8_t ord[] = {16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15}; int nl = int(b.Get(5)) + 257, nd = int(b.Get(5)) + 1, nc = int(b.Get(4)) + 4; if (nl > 286 || nd > 30) return false;
      for (int i = 0; i < nc; ++i) len[ord[i]] = uint8_t(b.Get(3));
      Huff C; C.Build(len, 19); std::fill(std::begin(len), std::end(len), uint8_t(0));
      for (int i = 0; i < nl + nd;) { int s = C.Decode(b); if (s < 0) return false; if (s < 16) { len[i++] = uint8_t(s); continue; } int r; uint8_t v = 0; if (s == 16) { if (!i) return false; v = len[i - 1]; r = 3 + int(b.Get(2)); } else r = s == 17 ? 3 + int(b.Get(3)) : 11 + int(b.Get(7)); if (i + r > nl + nd) return false; while (r--) len[i++] = v; }
      L.Build(len, nl); D.Build(len + nl, nd);
    }
    for (;;) { int s = L.Decode(b); if (s < 0 || b.bad) return false; if (s < 256) { out->push_back(uint8_t(s)); continue; } if (s == 256) break; s -= 257; if (s >= 29) return false; int l = LB[s] + int(b.Get(LE[s])); int d = D.Decode(b); if (d < 0 || d >= 30) return false; size_t dist = DB[d] + b.Get(DE[d]); if (dist > out->size() || out->size() > (16u << 20)) return false; for (; l; --l) out->push_back((*out)[out->size() - dist]); }
  }
  return true;
}
std::vector<uint8_t> DeflateStored(const std::vector<uint8_t>& in) {
  std::vector<uint8_t> o; size_t p = 0; do { size_t l = std::min<size_t>(65535, in.size() - p); o.push_back(p + l == in.size()); o.push_back(uint8_t(l)); o.push_back(uint8_t(l >> 8)); o.push_back(uint8_t(~l)); o.push_back(uint8_t(~l >> 8)); o.insert(o.end(), in.begin() + std::ptrdiff_t(p), in.begin() + std::ptrdiff_t(p + l)); p += l; } while (p < in.size()); return o;
}

double Nm(VM& vm, const Value* a, int n, int i, double d) { return i < n ? vm.ToNum(a[i]) : d; }
int In(VM& vm, const Value* a, int n, int i, int d) { return i < n ? vm.ToInt(a[i]) : d; }
std::string St(VM& vm, const Value* a, int n, int i) { return i < n ? vm.ToStr(a[i]) : std::string(); }
void Put(VM& vm, const Value& o, const char* k, Value v) { o.o->dyn.Set(Props::Key(vm.Intern(k)), v); }
Value Dyn(VM& vm, const Value& o, const char* k) { Value* p = o.IsObj() ? o.o->dyn.Find(Props::Key(vm.Intern(k))) : nullptr; return p ? *p : Value(); }
double DynN(VM& vm, const Value& o, const char* k, double d) { Value v = Dyn(vm, o, k); return v.IsNil() ? d : vm.ToNum(v); }
Node* ND(const Value& v) { return v.IsObj() && v.o->kind == K::Node ? static_cast<Node*>(v.o) : nullptr; }
template <class T> T* As(const Value& v, K k) { return v.IsObj() && v.o->kind == k ? static_cast<T*>(v.o) : nullptr; }
constexpr double kDeg = 57.29577951308232;

void Decompose(Node* n) {
  if (n->decomposed) return;
  n->decomposed = true; const double a = n->m[0], b = n->m[1], c = n->m[2], d = n->m[3], rx = std::atan2(b, a), ry = std::atan2(-c, d); n->rot = rx * kDeg; n->skew = ry - rx; n->sx = std::hypot(a, b); n->sy = std::hypot(c, d);
  if (std::fabs(std::fabs(n->skew) - 3.14159265358979) < 1e-4) { if (std::fabs(rx) > 1.5708) { n->rot = ry * kDeg; n->sx = -n->sx; } else n->sy = -n->sy; n->skew = 0; }  // mirrored axes read as negative scale
}
void Recompose(Node* n) { const double r = n->rot / kDeg, k = r + n->skew; n->m[0] = float(std::cos(r) * n->sx); n->m[1] = float(std::sin(r) * n->sx); n->m[2] = float(-std::sin(k) * n->sy); n->m[3] = float(std::cos(k) * n->sy); n->scripted = true; }
}  // namespace

struct Api {
  static Player& P(VM& vm) { return *static_cast<Player*>(vm.user); }
  static Obj* AllocNode(VM& vm, Class* c) {
    Player& p = P(vm); Node* n = vm.New<Node>(); n->kind = K::Node; n->cls = c; n->born = p.tick_; const Class* s = c; while (s && !s->symbol) s = s->super;
    if (c->Is(p.cText_)) { n->type = kCharEdit; n->tx = std::make_unique<TextState>(); n->tx->device = true; n->tx->fmt.box[2] = n->tx->fmt.box[3] = 2000; n->playing = false; }
    else if (c->Is(p.cShape_)) { n->type = kCharShape; n->mouseEnabled = false; }
    if (s && !c->Is(p.cShape_)) { p.Bind(n, static_cast<Lib*>(s->lib), s->symbol); if (n->tx) n->tx->device = false; }
    return n;
  }
  static Value NodeCtor(VM& vm, Value s, const Value*, int) { if (Node* n = ND(s)) P(vm).OnConstruct(n); return Value(); }
  static Value Kid(VM& vm, Node* p, Node* c, int at) { if (!c) { vm.Throw("TypeError", "#2007 child"); return Value(); } for (Node* q = p; q; q = q->parent) if (q == c) { vm.Throw("ArgumentError", "#2150 cycle"); return Value(); } P(vm).Attach(p, c, at); return Value::O(c); }
  static bool Size(VM& vm, Node* n, float b[4]) { return P(vm).Bounds(n, Xf{}, b); }
  static bool FrameArg(VM& vm, Node* n, const Value* a, int c, uint16_t* f) {
    if (!c) return false;
    if (a[0].IsStr()) { if (n->def) for (auto& l : n->def->labels) if (l.first == a[0].s->s) { *f = l.second; return true; } double d = vm.ToNum(a[0]); if (std::isnan(d) || a[0].s->s.empty()) { vm.Throw("ArgumentError", "#2109 frame label " + a[0].s->s + " not found in " + n->cls->name); return false; } *f = uint16_t(std::clamp(d, 1.0, 65535.0)); return true; }
    *f = uint16_t(std::clamp(vm.ToNum(a[0]), 1.0, 65535.0)); return true;
  }
  static std::string UrlOf(VM& vm, const Value& v) { return v.IsStr() ? v.s->s : vm.ToStr(Dyn(vm, v, "url")); }
  static Value MakeFile(VM& vm, const std::string& path) { FileObj* f = vm.New<FileObj>(); f->kind = K::File; f->path = path; f->cls = static_cast<Class*>(vm.global->dyn.Find(Props::Key(vm.Intern("File")))->o); return Value::O(f); }
  static void Install(Player& pl);
};

void Player::Install() { Api::Install(*this); }

void Api::Install(Player& pl) {
  VM& vm = pl.vm_; Class* O = vm.cObject;
#define FN [](VM & vm, Value self, const Value* a, int n) -> Value
#define UNUSED (void)vm, (void)self, (void)a, (void)n
  // ---- events
  Class* ev = pl.cEvent_ = vm.DefineNative("flash.events", "Event", O, nullptr, FN { UNUSED; Put(vm, self, "type", vm.Str(St(vm, a, n, 0))); return Value(); }, true);
  auto K_ = [&](Class* c, std::initializer_list<std::pair<const char*, const char*>> l) { for (auto& e : l) vm.Static(c, e.first, vm.AtomValue(vm.Intern(e.second))); };
  for (const char* m : {"stopPropagation", "stopImmediatePropagation", "preventDefault", "updateAfterEvent"}) vm.Method_(ev, m, FN { UNUSED; return Value(); });
  K_(ev, {{"COMPLETE", "complete"}, {"FRAME_CONSTRUCTED", "frameConstructed"}, {"SOUND_COMPLETE", "soundComplete"}, {"ENTER_FRAME", "enterFrame"}, {"ADDED_TO_STAGE", "addedToStage"}});
  Class* me = pl.cMouse_ = vm.DefineNative("flash.events", "MouseEvent", ev, nullptr, nullptr, true);
  K_(me, {{"CLICK", "click"}, {"MOUSE_DOWN", "mouseDown"}, {"MOUSE_UP", "mouseUp"}, {"MOUSE_MOVE", "mouseMove"}, {"MOUSE_OVER", "mouseOver"}, {"MOUSE_OUT", "mouseOut"}, {"ROLL_OVER", "rollOver"}, {"ROLL_OUT", "rollOut"}, {"RIGHT_CLICK", "rightClick"}, {"RIGHT_MOUSE_DOWN", "rightMouseDown"}});
  Class* ke = pl.cKey_ = vm.DefineNative("flash.events", "KeyboardEvent", ev, nullptr, nullptr, true); K_(ke, {{"KEY_DOWN", "keyDown"}, {"KEY_UP", "keyUp"}});
  Class* te = pl.cTimerEv_ = vm.DefineNative("flash.events", "TimerEvent", ev, nullptr, nullptr, true); K_(te, {{"TIMER", "timer"}, {"TIMER_COMPLETE", "timerComplete"}});
  Class* ie = vm.DefineNative("flash.events", "IOErrorEvent", ev, nullptr, nullptr, true); K_(ie, {{"IO_ERROR", "ioError"}});

  Class* di = pl.cDisp_ = vm.DefineNative("flash.events", "EventDispatcher", O, [](VM& v, Class*) -> Obj* { return v.New<Disp>(); }, nullptr);
  vm.Method_(di, "addEventListener", FN { if (n < 2 || a[1].IsNil()) { vm.Throw("TypeError", "#2007 listener"); return Value(); } Disp* d = static_cast<Disp*>(self.o); Atom t = vm.ToAtom(a[0]); for (auto& l : d->on) if (l.type == t && vm.StrictEquals(l.fn, a[1])) return Value(); d->on.push_back({t, a[1]}); return Value(); });
  vm.Method_(di, "removeEventListener", FN { if (n < 2) return Value(); Disp* d = static_cast<Disp*>(self.o); Atom t = vm.ToAtom(a[0]); for (size_t i = 0; i < d->on.size(); ++i) if (d->on[i].type == t && vm.StrictEquals(d->on[i].fn, a[1])) { d->on.erase(d->on.begin() + std::ptrdiff_t(i)); break; } return Value(); });
  vm.Method_(di, "hasEventListener", FN { return Value::Bool(n && static_cast<Disp*>(self.o)->Has(vm.ToAtom(a[0]))); });

  // ---- display objects
  Class* dobj = pl.cNode_ = vm.DefineNative("flash.display", "DisplayObject", di, AllocNode, NodeCtor);
#define PROP(C, NAME, G, S) vm.Getter(C, NAME, FN { UNUSED; [[maybe_unused]] Node* t = static_cast<Node*>(self.o); return G; }, FN { UNUSED; [[maybe_unused]] Node* t = static_cast<Node*>(self.o); double v = vm.ToNum(a[0]); (void)v; S; return Value(); })
#define RO(C, NAME, G) vm.Getter(C, NAME, FN { UNUSED; [[maybe_unused]] Node* t = static_cast<Node*>(self.o); return G; })
  PROP(dobj, "x", Value::Num(t->m[4] / 20.0), { t->m[4] = float(v * 20); t->scripted = true; });
  PROP(dobj, "y", Value::Num(t->m[5] / 20.0), { t->m[5] = float(v * 20); t->scripted = true; });
  PROP(dobj, "scaleX", (Decompose(t), Value::Num(t->sx)), { Decompose(t); t->sx = v; Recompose(t); });
  PROP(dobj, "scaleY", (Decompose(t), Value::Num(t->sy)), { Decompose(t); t->sy = v; Recompose(t); });
  PROP(dobj, "rotation", (Decompose(t), Value::Num(t->rot)), { Decompose(t); v = std::fmod(v, 360.0); t->rot = v > 180 ? v - 360 : v < -180 ? v + 360 : v; Recompose(t); });
  PROP(dobj, "alpha", Value::Num(t->cx[3]), { t->cx[3] = float(v); t->scripted = true; });
  PROP(dobj, "visible", Value::Bool(t->visible), t->visible = vm.ToBool(a[0]));
  PROP(dobj, "cacheAsBitmap", Value::Bool(false), {});
  PROP(dobj, "name", vm.Str(t->name), t->name = vm.ToStr(a[0]));
  RO(dobj, "parent", Value::O(t->parent));
  RO(dobj, "stage", P(vm).OnStage(t) ? Value::O(P(vm).stage_) : Value::Null());
  RO(dobj, "root", ([&] { Node* r = t; while (r->parent && !r->parent->isStage) r = r->parent; return Value::O(r); })());
  auto wh = [](int ax) { return ax; }; (void)wh;
#define DIM(NAME, I, SC) \
  vm.Getter(dobj, NAME, FN { UNUSED; Node* t = static_cast<Node*>(self.o); float b[4]; return Value::Num(Size(vm, t, b) ? std::round((b[I + 2] - b[I]) * 1.0) / 20.0 : 0.0); }, \
            FN { UNUSED; Node* t = static_cast<Node*>(self.o); double v = vm.ToNum(a[0]); if (t->tx) { t->tx->fmt.box[I + 2] = t->tx->fmt.box[I] + float(v * 20); return Value(); } float b[4]; if (Size(vm, t, b) && b[I + 2] > b[I]) { Decompose(t); t->SC *= v * 20 / (b[I + 2] - b[I]); Recompose(t); } return Value(); })
  DIM("width", 0, sx); DIM("height", 1, sy);
  RO(dobj, "mouseX", ([&] { Player& p = P(vm); Xf i; if (!p.StageXf(t).Invert(&i)) return Value::Num(0); return Value::Num((i.a * p.mx_ * 20 + i.c * p.my_ * 20 + i.tx) / 20); })());
  RO(dobj, "mouseY", ([&] { Player& p = P(vm); Xf i; if (!p.StageXf(t).Invert(&i)) return Value::Num(0); return Value::Num((i.b * p.mx_ * 20 + i.d * p.my_ * 20 + i.ty) / 20); })());
  vm.Getter(dobj, "filters", FN { UNUSED; Node* t = static_cast<Node*>(self.o); return t->filterArr.IsNil() ? Value::O(vm.NewArray()) : t->filterArr; }, FN { UNUSED;
    Node* t = static_cast<Node*>(self.o); t->filterArr = a[0].IsNil() ? Value::O(vm.NewArray()) : a[0]; t->filters.clear();
    if (Array* l = As<Array>(t->filterArr, K::Array)) for (Value& f : l->a) {
      Filter o; Value m = Dyn(vm, f, "matrix");
      if (Array* q = As<Array>(m, K::Array)) { o.type = 6; for (int i = 0; i < 20; ++i) o.v.push_back(size_t(i) < q->a.size() ? float(vm.ToNum(q->a[size_t(i)])) : 0.f); }
      else { uint32_t c = uint32_t(DynN(vm, f, "color", 0)); o.type = 0; o.v = {float((c >> 16) & 255), float((c >> 8) & 255), float(c & 255), float(DynN(vm, f, "alpha", 1) * 255), float(DynN(vm, f, "blurX", 4)), float(DynN(vm, f, "blurY", 4)), float(DynN(vm, f, "angle", 45)), float(DynN(vm, f, "distance", 4)), float(DynN(vm, f, "strength", 1)), 0, 0, 1, float(DynN(vm, f, "quality", 1)), 0}; o.v[9] = vm.ToBool(Dyn(vm, f, "inner")); o.v[10] = vm.ToBool(Dyn(vm, f, "knockout")); }
      t->filters.push_back(std::move(o)); }
    return Value(); });
  pl.cShape_ = vm.DefineNative("flash.display", "Shape", dobj, nullptr, nullptr);
  Class* io = vm.DefineNative("flash.display", "InteractiveObject", dobj, nullptr, nullptr);
  PROP(io, "mouseEnabled", Value::Bool(t->mouseEnabled), t->mouseEnabled = vm.ToBool(a[0]));
  PROP(io, "tabIndex", Value::Int(-1), {}); PROP(io, "tabEnabled", Value::Bool(false), {}); PROP(io, "doubleClickEnabled", Value::Bool(false), {});
  Class* co = vm.DefineNative("flash.display", "DisplayObjectContainer", io, nullptr, nullptr);
  PROP(co, "mouseChildren", Value::Bool(t->mouseChildren), t->mouseChildren = vm.ToBool(a[0])); PROP(co, "tabChildren", Value::Bool(true), {});
  RO(co, "numChildren", Value::Int(int(t->kids.size())));
  vm.Method_(co, "addChild", FN { return Kid(vm, ND(self), n ? ND(a[0]) : nullptr, -1); });
  vm.Method_(co, "addChildAt", FN { return Kid(vm, ND(self), n ? ND(a[0]) : nullptr, In(vm, a, n, 1, 0)); });
  vm.Method_(co, "removeChild", FN { Node* c = n ? ND(a[0]) : nullptr; if (!c || c->parent != ND(self)) { vm.Throw("ArgumentError", "#2025 not a child"); return Value(); } P(vm).Detach(c, false); return a[0]; });
  vm.Method_(co, "removeChildAt", FN { Node* t = ND(self); int i = In(vm, a, n, 0, -1); if (i < 0 || size_t(i) >= t->kids.size()) { vm.Throw("RangeError", "#2006"); return Value(); } Node* c = t->kids[size_t(i)]; P(vm).Detach(c, false); return Value::O(c); });
  vm.Method_(co, "removeChildren", FN { UNUSED; std::vector<Node*> k = ND(self)->kids; for (Node* c : k) P(vm).Detach(c, false); return Value(); });
  vm.Method_(co, "getChildAt", FN { Node* t = ND(self); int i = In(vm, a, n, 0, -1); if (i < 0 || size_t(i) >= t->kids.size()) { vm.Throw("RangeError", "#2006"); return Value(); } return Value::O(t->kids[size_t(i)]); });
  vm.Method_(co, "getChildByName", FN { std::string s = St(vm, a, n, 0); for (Node* k : ND(self)->kids) if (k->name == s) return Value::O(k); return Value::Null(); });
  vm.Method_(co, "getChildIndex", FN { auto& k = ND(self)->kids; for (size_t i = 0; i < k.size(); ++i) if (n && k[i] == ND(a[0])) return Value::Int(int(i)); vm.Throw("ArgumentError", "#2025"); return Value(); });
  vm.Method_(co, "setChildIndex", FN { Node* t = ND(self); Node* c = n ? ND(a[0]) : nullptr; auto it = std::find(t->kids.begin(), t->kids.end(), c); if (it == t->kids.end()) { vm.Throw("ArgumentError", "#2025"); return Value(); } t->kids.erase(it); int i = std::clamp(In(vm, a, n, 1, 0), 0, int(t->kids.size())); t->kids.insert(t->kids.begin() + i, c); return Value(); });
  vm.Method_(co, "contains", FN { for (Node* c = n ? ND(a[0]) : nullptr; c; c = c->parent) if (c == ND(self)) return Value::Bool(true); (void)vm; return Value::Bool(false); });
  Class* sp = pl.cSprite_ = vm.DefineNative("flash.display", "Sprite", co, nullptr, nullptr);
  PROP(sp, "buttonMode", Value::Bool(false), {}); PROP(sp, "useHandCursor", Value::Bool(true), {});
  Class* mc = pl.cClip_ = vm.DefineNative("flash.display", "MovieClip", sp, nullptr, nullptr, true);
  RO(mc, "currentFrame", Value::Int(t->frame)); RO(mc, "totalFrames", Value::Int(t->def ? t->def->frames : 1)); RO(mc, "framesLoaded", Value::Int(t->def ? t->def->frames : 1));
  PROP(mc, "enabled", Value::Bool(t->enabled), t->enabled = vm.ToBool(a[0]));
  vm.Getter(mc, "currentLabels", FN { UNUSED; Node* t = static_cast<Node*>(self.o); if (t->labels.IsNil()) { Array* r = vm.NewArray(); if (t->def) for (auto& l : t->def->labels) { Obj* o = vm.NewObject(); Put(vm, Value::O(o), "name", vm.Str(l.first)); Put(vm, Value::O(o), "frame", Value::Int(l.second)); r->a.push_back(Value::O(o)); } t->labels = Value::O(r); } return t->labels; });
  vm.Getter(mc, "currentLabel", FN { UNUSED; Node* t = static_cast<Node*>(self.o); const std::string* s = nullptr; if (t->def) for (auto& l : t->def->labels) if (l.second <= t->frame) s = &l.first; return s ? vm.Str(*s) : Value::Null(); });
  vm.Method_(mc, "play", FN { UNUSED; Node* t = ND(self); t->playing = t->def && t->def->frames > 1; return Value(); });
  // CtMMain.StartScene stops every child, the crewmate bar too: a scene change while the bar slid in or out left it on screen for
  // good (in the original as well). Only the bar's own frames may stop it, so it always finishes and leaves.
  vm.Method_(mc, "stop", FN { UNUSED; Node* t = ND(self); if (t->inScript || !t->cls || t->cls->name != "CrewmatesMainbar") t->playing = false; return Value(); });
  vm.Method_(mc, "gotoAndPlay", FN { uint16_t f = 1; if (FrameArg(vm, ND(self), a, n, &f)) P(vm).Goto(ND(self), f, true); return Value(); });
  vm.Method_(mc, "gotoAndStop", FN { uint16_t f = 1; if (FrameArg(vm, ND(self), a, n, &f)) P(vm).Goto(ND(self), f, false); return Value(); });
  vm.Method_(mc, "nextFrame", FN { UNUSED; P(vm).Goto(ND(self), uint16_t(ND(self)->frame + 1), false); return Value(); });
  vm.Method_(mc, "prevFrame", FN { UNUSED; P(vm).Goto(ND(self), uint16_t(std::max(1, ND(self)->frame - 1)), false); return Value(); });
  vm.Method_(mc, "addFrameScript", FN { Node* t = ND(self); for (int i = 0; i + 1 < n; i += 2) { uint16_t f = uint16_t(vm.ToInt(a[i]) + 1); if (a[i + 1].IsNil()) t->scripts.erase(f); else t->scripts[f] = a[i + 1]; } return Value(); });
  Class* sb = pl.cButton_ = vm.DefineNative("flash.display", "SimpleButton", io, nullptr, nullptr); PROP(sb, "enabled", Value::Bool(t->enabled), t->enabled = vm.ToBool(a[0])); PROP(sb, "useHandCursor", Value::Bool(true), {});
  Class* fl = vm.DefineNative("flash.display", "FrameLabel", O, nullptr, nullptr, true); (void)fl;
  Class* sg = pl.cStage_ = vm.DefineNative("flash.display", "Stage", co, nullptr, nullptr);
  RO(sg, "stageWidth", ((void)t, Value::Num(P(vm).stageW_))); RO(sg, "stageHeight", ((void)t, Value::Num(P(vm).stageH_)));
  PROP(sg, "frameRate", ((void)t, Value::Num(P(vm).fps_)), ((void)t, P(vm).fps_ = float(std::clamp(v, 1.0, 120.0))));
  for (const char* k : {"scaleMode", "displayState", "align", "quality", "focus"}) vm.Getter(sg, k, FN { UNUSED; return vm.Str("fullScreen"); }, FN { UNUSED; return Value(); });
  Class* sc = vm.DefineNative("flash.display", "StageScaleMode", O, nullptr, nullptr); K_(sc, {{"EXACT_FIT", "exactFit"}, {"SHOW_ALL", "showAll"}, {"NO_SCALE", "noScale"}});
  Class* sd = vm.DefineNative("flash.display", "StageDisplayState", O, nullptr, nullptr); K_(sd, {{"FULL_SCREEN", "fullScreen"}, {"FULL_SCREEN_INTERACTIVE", "fullScreenInteractive"}, {"NORMAL", "normal"}});

  // ---- loader
  Class* li = vm.DefineNative("flash.display", "LoaderInfo", di, nullptr, nullptr, true); (void)li;
  Class* lo = pl.cLoader_ = vm.DefineNative("flash.display", "Loader", co, nullptr, nullptr);
  vm.Getter(lo, "contentLoaderInfo", FN { UNUSED; Node* t = ND(self); if (t->loaderInfo.IsNil()) t->loaderInfo = Value::O(vm.Alloc(static_cast<Class*>(vm.global->dyn.Find(Props::Key(vm.Intern("LoaderInfo")))->o))); return t->loaderInfo; });
  vm.Getter(lo, "content", FN { UNUSED; Value c = ND(self)->content; return c.IsObj() ? c : Value::Null(); });
  vm.Method_(lo, "load", FN { Node* t = ND(self); vm.Get(self, "contentLoaderInfo"); t->content = vm.Str(n ? UrlOf(vm, a[0]) : ""); P(vm).loads_.push_back(t); return Value(); });
  vm.DefineNative("flash.net", "URLRequest", O, nullptr, FN { Put(vm, self, "url", n ? vm.Str(vm.ToStr(a[0])) : Value::Null()); return Value(); }, true);
  vm.DefineNative("flash.system", "LoaderContext", O, nullptr, FN { UNUSED; return Value(); }, true);
  Class* ad = vm.DefineNative("flash.system", "ApplicationDomain", O, nullptr, nullptr, true); vm.Static(ad, "currentDomain", Value::O(vm.Alloc(ad)));
  vm.GlobalFn("navigateToURL", FN { UNUSED; return Value(); });
  vm.GlobalFn("getTimer", FN { UNUSED; return Value::Num(std::floor(P(vm).time_ * 1000)); });
  Class* na = vm.DefineNative("flash.desktop", "NativeApplication", di, nullptr, nullptr); vm.Method_(na, "exit", FN { UNUSED; P(vm).exit_ = true; return Value(); }); vm.Static(na, "nativeApplication", Value::O(vm.Alloc(na)));

  // ---- timers and mouse cursor
  Class* ti = vm.DefineNative("flash.utils", "Timer", di, [](VM& v, Class*) -> Obj* { Disp* d = v.New<Disp>(); d->kind = K::Timer; return d; }, FN { Put(vm, self, "delay", n ? a[0] : Value::Int(1000)); Put(vm, self, "$due", Value::Int(0)); return Value(); }, true);
  vm.Method_(ti, "start", FN { UNUSED; Player& p = P(vm); if (std::find(p.timers_.begin(), p.timers_.end(), self.o) == p.timers_.end()) { Put(vm, self, "$due", Value::Num(p.time_ + DynN(vm, self, "delay", 1000) / 1000)); p.timers_.push_back(self.o); } return Value(); });
  vm.Method_(ti, "stop", FN { UNUSED; auto& t = P(vm).timers_; t.erase(std::remove(t.begin(), t.end(), self.o), t.end()); return Value(); });
  Class* mo = vm.DefineNative("flash.ui", "Mouse", O, nullptr, nullptr); vm.StaticMethod(mo, "hide", FN { UNUSED; P(vm).cursorHidden_ = true; return Value(); }); vm.StaticMethod(mo, "show", FN { UNUSED; P(vm).cursorHidden_ = false; return Value(); }); vm.Static(mo, "cursor", vm.Str("auto"));
  Class* mk = vm.DefineNative("flash.ui", "MouseCursor", O, nullptr, nullptr); K_(mk, {{"ARROW", "arrow"}, {"AUTO", "auto"}, {"BUTTON", "button"}, {"HAND", "hand"}, {"IBEAM", "ibeam"}});

  // ---- text and filters
  Class* tf = pl.cText_ = vm.DefineNative("flash.text", "TextField", io, nullptr, nullptr);
  vm.Getter(tf, "text", FN { UNUSED; return vm.Str(ND(self)->tx->text); }, FN { UNUSED; ND(self)->tx->text = vm.ToStr(a[0]); return Value(); });
  vm.Getter(tf, "wordWrap", FN { UNUSED; return Value::Bool(ND(self)->tx->fmt.flags & 1); }, FN { UNUSED; uint8_t& f = ND(self)->tx->fmt.flags; f = uint8_t((f & ~1) | (vm.ToBool(a[0]) ? 1 : 0)); return Value(); });
  for (const char* k : {"multiline", "selectable", "embedFonts", "autoSize", "antiAliasType", "type", "background", "border"}) vm.Getter(tf, k, FN { UNUSED; return Value::Bool(false); }, FN { UNUSED; return Value(); });
  Native fmt = FN { if (!n || !a[0].IsObj()) return Value(); TextState& t = *ND(self)->tx; const Value& f = a[0]; EditDef& e = t.fmt; Value v = Dyn(vm, f, "size"); if (!v.IsNil()) e.height = float(vm.ToNum(v) * 20); v = Dyn(vm, f, "color"); if (!v.IsNil()) { uint32_t c = uint32_t(vm.ToNum(v)); e.rgba[0] = uint8_t(c >> 16); e.rgba[1] = uint8_t(c >> 8); e.rgba[2] = uint8_t(c); e.rgba[3] = 255; } v = Dyn(vm, f, "bold"); if (!v.IsNil()) t.bold = vm.ToBool(v); v = Dyn(vm, f, "align"); if (v.IsStr()) e.align = v.s->s == "right" ? 1 : v.s->s == "center" ? 2 : 0; return Value(); };
  vm.Method_(tf, "setTextFormat", fmt); vm.Getter(tf, "defaultTextFormat", FN { UNUSED; return Value::Null(); }, fmt);
  vm.DefineNative("flash.text", "TextFormat", O, nullptr, FN { static const char* k[] = {"font", "size", "color", "bold", "italic", "underline", "url", "target", "align"}; for (int i = 0; i < n && i < 9; ++i) Put(vm, self, k[i], a[i]); return Value(); }, true);
  Class* ta = vm.DefineNative("flash.text", "TextFormatAlign", O, nullptr, nullptr); K_(ta, {{"LEFT", "left"}, {"RIGHT", "right"}, {"CENTER", "center"}, {"JUSTIFY", "justify"}});
  vm.DefineNative("flash.filters", "DropShadowFilter", O, nullptr, FN { static const char* k[] = {"distance", "angle", "color", "alpha", "blurX", "blurY", "strength", "quality", "inner", "knockout", "hideObject"}; for (int i = 0; i < n && i < 11; ++i) Put(vm, self, k[i], a[i]); return Value(); }, true);
  vm.DefineNative("flash.filters", "ColorMatrixFilter", O, nullptr, FN { Put(vm, self, "matrix", n ? a[0] : Value::Null()); return Value(); }, true);

  // ---- sound
  Class* so = vm.DefineNative("flash.media", "Sound", di, [](VM& v, Class* c) -> Obj* { SoundObj* s = v.New<SoundObj>(); s->kind = K::Sound; const Class* k = c; while (k && !k->symbol) k = k->super; if (k) { s->lib = static_cast<Lib*>(k->lib); s->id = k->symbol; } return s; }, FN { UNUSED; return Value(); });
  vm.Getter(so, "length", FN { UNUSED; SoundObj* s = As<SoundObj>(self, K::Sound); if (!s || !s->lib) return Value::Int(0); auto i = s->lib->sounds.find(s->id); return Value::Num(i == s->lib->sounds.end() ? 0 : i->second * 1000.0); });
  vm.Method_(so, "play", FN {
    SoundObj* s = As<SoundObj>(self, K::Sound); if (!s || !s->lib) return Value::Null();
    Player& p = P(vm); auto i = s->lib->sounds.find(s->id); double len = i == s->lib->sounds.end() ? 0 : i->second; ChanObj* c = static_cast<ChanObj*>(vm.Alloc(static_cast<Class*>(vm.global->dyn.Find(Props::Key(vm.Intern("SoundChannel")))->o)));
    double off = Nm(vm, a, n, 0, 0) / 1000; if (!(off >= 0)) off = 0; if (len > 0 && off >= len) off = std::fmod(off, len); float vol = n > 2 && a[2].IsObj() ? float(DynN(vm, a[2], "volume", 1)) : 1.f;
    c->voice = p.StartVoice(p.fs_.Join(s->lib->dir, "audio/snd/" + std::to_string(s->id) + ".wav"), off, len, In(vm, a, n, 1, 0), vol, c, nullptr); return Value::O(c); });
  Class* ch = vm.DefineNative("flash.media", "SoundChannel", di, [](VM& v, Class*) -> Obj* { ChanObj* c = v.New<ChanObj>(); c->kind = K::Channel; return c; }, nullptr);
  static auto voice = [](Player& p, const Value& s) -> Player::Voice* { ChanObj* c = As<ChanObj>(s, K::Channel); if (!c || c->voice < 0 || size_t(c->voice) >= p.voices_.size()) return nullptr; auto& v = p.voices_[size_t(c->voice)]; return v.active && v.chan == c ? &v : nullptr; };
  static auto position = [](Player& p, const Player::Voice& v) { double one = std::max(1e-3, v.length - v.offset); return (v.offset + std::fmod(p.time_ - v.start, one)) * 1000; };
  vm.Method_(ch, "stop", FN { UNUSED; Player& p = P(vm); if (auto* v = voice(p, self)) { static_cast<ChanObj*>(self.o)->stoppedAt = position(p, *v); p.StopVoice(static_cast<ChanObj*>(self.o)->voice); } return Value(); });
  vm.Getter(ch, "position", FN { UNUSED; Player& p = P(vm); auto* v = voice(p, self); return Value::Num(v ? position(p, *v) : static_cast<ChanObj*>(self.o)->stoppedAt); });
  vm.Getter(ch, "soundTransform", FN { UNUSED; auto* v = voice(P(vm), self); Value o = Value::O(vm.Alloc(static_cast<Class*>(vm.global->dyn.Find(Props::Key(vm.Intern("SoundTransform")))->o))); Put(vm, o, "volume", Value::Num(v ? v->volume : 1)); return o; },
            FN { UNUSED; Player& p = P(vm); if (auto* v = voice(p, self)) { v->volume = float(DynN(vm, a[0], "volume", 1)); if (p.audio_ && v->handle >= 0) p.audio_->SetVolume(v->handle, v->volume); } return Value(); });
  vm.DefineNative("flash.media", "SoundTransform", O, nullptr, FN { Put(vm, self, "volume", n ? a[0] : Value::Int(1)); Put(vm, self, "pan", n > 1 ? a[1] : Value::Int(0)); return Value(); }, true);
  Class* sm = vm.DefineNative("flash.media", "SoundMixer", O, nullptr, nullptr); vm.StaticMethod(sm, "stopAll", FN { UNUSED; Player& p = P(vm); for (size_t i = 0; i < p.voices_.size(); ++i) p.StopVoice(int(i)); return Value(); });

  // ---- bytes and files
  Class* ba = vm.DefineNative("flash.utils", "ByteArray", O, [](VM& v, Class*) -> Obj* { Bytes* b = v.New<Bytes>(); b->kind = K::Bytes; return b; }, nullptr);
#define BA Bytes* b = static_cast<Bytes*>(self.o)
  vm.Getter(ba, "length", FN { UNUSED; BA; return Value::Num(double(b->b.size())); }, FN { UNUSED; BA; b->b.resize(size_t(std::clamp(vm.ToInt(a[0]), 0, 1 << 24))); return Value(); });
  vm.Getter(ba, "position", FN { UNUSED; BA; return Value::Num(double(b->pos)); }, FN { UNUSED; BA; b->pos = size_t(std::max(0, vm.ToInt(a[0]))); return Value(); });
  vm.Getter(ba, "bytesAvailable", FN { UNUSED; BA; return Value::Num(b->pos < b->b.size() ? double(b->b.size() - b->pos) : 0); });
  static auto wr = [](Bytes* b, const std::string& s) { if (b->pos + s.size() > b->b.size()) b->b.resize(b->pos + s.size()); if (!s.empty()) std::memcpy(&b->b[b->pos], s.data(), s.size()); b->pos += s.size(); };
  static auto rd = [](VM& vm, Bytes* b, size_t l) { if (b->pos + l > b->b.size()) { vm.Throw("EOFError", "#2030"); return Value(); } std::string s(b->b.begin() + std::ptrdiff_t(b->pos), b->b.begin() + std::ptrdiff_t(b->pos + l)); b->pos += l; return vm.Str(s); };
  vm.Method_(ba, "writeUTF", FN { BA; std::string s = St(vm, a, n, 0); wr(b, std::string{char(s.size() >> 8), char(s.size() & 255)} + s); return Value(); });
  vm.Method_(ba, "writeUTFBytes", FN { BA; wr(b, St(vm, a, n, 0)); return Value(); });
  vm.Method_(ba, "readUTF", FN { UNUSED; BA; if (b->pos + 2 > b->b.size()) { vm.Throw("EOFError", "#2030"); return Value(); } size_t l = size_t(b->b[b->pos] << 8 | b->b[b->pos + 1]); b->pos += 2; return rd(vm, b, l); });
  vm.Method_(ba, "readUTFBytes", FN { BA; return rd(vm, b, size_t(std::max(0, In(vm, a, n, 0, 0)))); });
  vm.Method_(ba, "inflate", FN { UNUSED; BA; std::vector<uint8_t> o; if (!Inflate(b->b, &o)) { vm.Throw("IOError", "#2058"); return Value(); } b->b.swap(o); b->pos = 0; return Value(); });
  vm.Method_(ba, "deflate", FN { UNUSED; BA; b->b = DeflateStored(b->b); b->pos = b->b.size(); return Value(); });
  Class* fi = vm.DefineNative("flash.filesystem", "File", di, [](VM& v, Class*) -> Obj* { FileObj* f = v.New<FileObj>(); f->kind = K::File; return f; }, FN { static_cast<FileObj*>(self.o)->path = St(vm, a, n, 0); return Value(); });
  vm.Static(fi, "applicationDirectory", MakeFile(vm, pl.cfg_.root)); vm.Static(fi, "applicationStorageDirectory", MakeFile(vm, pl.cfg_.saveDir));
#define FO const std::string& path = static_cast<FileObj*>(self.o)->path
  vm.Method_(fi, "resolvePath", FN { FO; return MakeFile(vm, P(vm).fs_.Join(path, St(vm, a, n, 0))); });
  vm.Getter(fi, "exists", FN { UNUSED; FO; return Value::Bool(P(vm).fs_.Exists(P(vm).MapFile(path))); });
  vm.Getter(fi, "url", FN { UNUSED; FO; return vm.Str(path); }); vm.Getter(fi, "nativePath", FN { UNUSED; FO; return vm.Str(path); });
  vm.Method_(fi, "deleteFile", FN { UNUSED; FO; if (!P(vm).fs_.Remove(path)) vm.Throw("IOError", "#3003 " + path); return Value(); });
  vm.Method_(fi, "moveTo", FN { FO; FileObj* d = n ? As<FileObj>(a[0], K::File) : nullptr; std::vector<uint8_t> b; Player& p = P(vm); if (!d || !p.fs_.ReadAll(path, &b) || !p.fs_.WriteAtomic(d->path, b)) { vm.Throw("IOError", "#3003 " + path); return Value(); } p.fs_.Remove(path); return Value(); });
  Class* fm = vm.DefineNative("flash.filesystem", "FileMode", O, nullptr, nullptr); K_(fm, {{"READ", "read"}, {"WRITE", "write"}, {"APPEND", "append"}, {"UPDATE", "update"}});
  Class* fs = vm.DefineNative("flash.filesystem", "FileStream", di, [](VM& v, Class*) -> Obj* { StreamObj* s = v.New<StreamObj>(); s->kind = K::Stream; return s; }, nullptr);
#define FS StreamObj* s = static_cast<StreamObj*>(self.o)
  vm.Method_(fs, "open", FN { FS; FileObj* f = n ? As<FileObj>(a[0], K::File) : nullptr; if (!f) { vm.Throw("ArgumentError", "#2007 file"); return Value(); } s->path = f->path; s->write = St(vm, a, n, 1) != "read"; s->b.clear(); s->pos = 0; s->open = true; if (!s->write && !P(vm).fs_.ReadAll(P(vm).MapFile(s->path), &s->b)) vm.Throw("IOError", "#3003 " + s->path); return Value(); });
  vm.Getter(fs, "bytesAvailable", FN { UNUSED; FS; return Value::Num(double(s->b.size() - s->pos)); });
  vm.Method_(fs, "readBytes", FN { FS; Bytes* b = n ? As<Bytes>(a[0], K::Bytes) : nullptr; if (!b) return Value(); size_t off = size_t(std::max(0, In(vm, a, n, 1, 0))), l = size_t(std::max(0, In(vm, a, n, 2, 0))); if (!l) l = s->b.size() - s->pos; if (s->pos + l > s->b.size()) { vm.Throw("EOFError", "#2030"); return Value(); } if (b->b.size() < off + l) b->b.resize(off + l); if (l) std::memcpy(&b->b[off], &s->b[s->pos], l); s->pos += l; return Value(); });
  vm.Method_(fs, "readUTFBytes", FN { FS; size_t l = size_t(std::max(0, In(vm, a, n, 0, 0))); if (s->pos + l > s->b.size()) { vm.Throw("EOFError", "#2030"); return Value(); } std::string r(s->b.begin() + std::ptrdiff_t(s->pos), s->b.begin() + std::ptrdiff_t(s->pos + l)); s->pos += l; return vm.Str(r); });
  vm.Method_(fs, "writeBytes", FN { FS; Bytes* b = n ? As<Bytes>(a[0], K::Bytes) : nullptr; if (!b) return Value(); size_t off = size_t(std::max(0, In(vm, a, n, 1, 0))), l = size_t(std::max(0, In(vm, a, n, 2, 0))); off = std::min(off, b->b.size()); if (!l || off + l > b->b.size()) l = b->b.size() - off; s->b.insert(s->b.end(), b->b.begin() + std::ptrdiff_t(off), b->b.begin() + std::ptrdiff_t(off + l)); return Value(); });
  vm.Method_(fs, "writeUTFBytes", FN { FS; std::string t = St(vm, a, n, 0); s->b.insert(s->b.end(), t.begin(), t.end()); return Value(); });
  vm.Method_(fs, "close", FN { UNUSED; FS; if (s->open && s->write && !P(vm).fs_.WriteAtomic(s->path, s->b)) vm.Throw("IOError", "#3001 " + s->path); s->open = false; return Value(); });
}
}  // namespace hs
