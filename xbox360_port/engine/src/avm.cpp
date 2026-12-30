#include "avm.h"

#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>

namespace hs::av {

// ---------------------------------------------------------------- values
Value Value::Num(double x) {
  Value v;
  if (x >= -2147483648.0 && x <= 2147483647.0 && x == double(int32_t(x)) && !(x == 0 && std::signbit(x))) { v.t = T::Int; v.i = int32_t(x); }
  else { v.t = T::Num; v.d = x; }
  return v;
}

Value* Props::Find(uint64_t k) {
  if (!ix.empty()) { auto it = ix.find(k); return it == ix.end() ? nullptr : &e[it->second].v; }
  for (auto& x : e) if (x.live && x.k == k) return &x.v;
  return nullptr;
}
void Props::Set(uint64_t k, Value v) {
  if (Value* p = Find(k)) { *p = v; return; }
  e.push_back({k, v, true});
  if (!ix.empty()) ix[k] = uint32_t(e.size() - 1);
  else if (e.size() > kLinear) for (uint32_t i = 0; i < e.size(); ++i) if (e[i].live) ix[e[i].k] = i;
}
bool Props::Erase(uint64_t k) {
  for (auto& x : e) if (x.live && x.k == k) { x.live = false; x.v = Value(); if (!ix.empty()) ix.erase(k); return true; }
  return false;
}

std::string NumToStr(double d) {
  if (std::isnan(d)) return "NaN";
  if (std::isinf(d)) return d > 0 ? "Infinity" : "-Infinity";
  if (d == 0) return "0";
  char b[40];
  if (d == std::floor(d) && std::fabs(d) < 1e21) { std::snprintf(b, sizeof b, "%.0f", d); return b; }
  for (int p = 15; p <= 17; ++p) { std::snprintf(b, sizeof b, "%.*g", p, d); if (std::strtod(b, nullptr) == d) break; }
  return b;
}

void Obj::Trace(VM& vm) {
  vm.Mark(cls);
  for (auto& v : slots) vm.Mark(v);
  for (auto& x : dyn.e) if (x.live) { if (Props::IsObjKey(x.k)) vm.Mark(Props::ObjOf(x.k)); vm.Mark(x.v); }
}
void Array::Trace(VM& vm) { Obj::Trace(vm); for (auto& v : a) vm.Mark(v); }
void ScopeNode::Trace(VM& vm) { vm.Mark(v); vm.Mark(up); }
void Func::Trace(VM& vm) { Obj::Trace(vm); vm.Mark(scope); vm.Mark(self); vm.Mark(home); }
void Class::Trace(VM& vm) { Obj::Trace(vm); vm.Mark(super); vm.Mark(scope); for (auto* t : {&inst, &stat}) for (auto& e : t->v) vm.Mark(e.second.init); }

// ---------------------------------------------------------------- ABC
namespace {
struct Rd {
  const uint8_t* d; size_t n; size_t p; bool bad = false;
  uint8_t u8() { if (p >= n) { bad = true; return 0; } return d[p++]; }
  uint32_t u30() { uint32_t r = 0; for (int i = 0; i < 5; ++i) { uint8_t c = u8(); r |= uint32_t(c & 127) << (7 * i); if (!(c & 128)) break; } return r; }
  void SkipTraits() {
    uint32_t c = u30();
    for (uint32_t i = 0; i < c && !bad; ++i) {
      u30(); uint8_t k = u8(); u30(); u30();
      if ((k & 15) == 0 || (k & 15) == 6) if (u30()) u8();
      if (k & 0x40) for (uint32_t m = u30(); m && !bad; --m) u30();
    }
  }
};
inline uint32_t U30(const uint8_t*& p) { uint32_t r = 0; for (int i = 0; i < 5; ++i) { uint8_t c = *p++; r |= uint32_t(c & 127) << (7 * i); if (!(c & 128)) break; } return r; }
inline int32_t S24(const uint8_t* p) { int32_t v = p[0] | (p[1] << 8) | (p[2] << 16); return (v & 0x800000) ? v - 0x1000000 : v; }
}  // namespace

bool Abc::Parse(VM& vm, std::string* err) {
  Rd r{d, n, 4};
  auto count = [&](uint32_t c) { if (c > n) r.bad = true; return r.bad ? 0u : c; };
  ints.push_back(0); for (uint32_t c = count(r.u30()), i = 1; i < c; ++i) ints.push_back(int32_t(r.u30()));
  uints.push_back(0); for (uint32_t c = count(r.u30()), i = 1; i < c; ++i) uints.push_back(r.u30());
  dbl.push_back(std::nan(""));
  for (uint32_t c = count(r.u30()), i = 1; i < c; ++i) {
    uint64_t u = 0; for (int k = 0; k < 8; ++k) u |= uint64_t(r.u8()) << (8 * k);  // little-endian on disk whatever the host
    double x; std::memcpy(&x, &u, 8); dbl.push_back(x);
  }
  str.emplace_back(); for (uint32_t c = count(r.u30()), i = 1; i < c; ++i) { uint32_t l = r.u30(); if (l > n - r.p) { r.bad = true; break; } str.emplace_back(reinterpret_cast<const char*>(d + r.p), l); r.p += l; }
  auto S = [&](uint32_t i) { return i < str.size() ? str[i] : std::string_view(); };
  ns.push_back(vm.Intern("")); for (uint32_t c = count(r.u30()), i = 1; i < c; ++i) { r.u8(); ns.push_back(vm.Intern(S(r.u30()))); }
  nss.emplace_back(); for (uint32_t c = count(r.u30()), i = 1; i < c; ++i) { std::vector<uint32_t> v(count(r.u30())); for (auto& x : v) x = r.u30(); nss.push_back(std::move(v)); }
  mn.push_back({7, vm.Intern("*"), 0, false});
  for (uint32_t c = count(r.u30()), i = 1; i < c; ++i) {
    Multiname m; m.kind = r.u8();
    switch (m.kind) {
      case 7: case 13: m.ns = r.u30(); m.name = vm.Intern(S(r.u30())); break;
      case 9: case 14: m.name = vm.Intern(S(r.u30())); m.ns = r.u30(); break;
      case 27: case 28: m.ns = r.u30(); m.rt = true; break;
      case 29: { uint32_t b = r.u30(); for (uint32_t k = count(r.u30()); k; --k) r.u30(); m = b < mn.size() ? mn[b] : Multiname{}; break; }
      default: if (err) *err = "multiname kind"; return false;
    }
    mn.push_back(m);
  }
  meth.resize(count(r.u30()));
  for (uint32_t i = 0; i < meth.size(); ++i) {
    Method& m = meth[i]; m.abc = this; m.index = i;
    uint32_t pc = count(r.u30()); r.u30(); m.params.resize(pc); for (auto& x : m.params) x = r.u30();
    r.u30(); m.flags = r.u8();
    if (m.flags & 8) for (uint32_t c = count(r.u30()); c; --c) { uint32_t v = r.u30(); m.opt.emplace_back(v, r.u8()); }
    if (m.flags & 128) for (uint32_t k = 0; k < pc; ++k) r.u30();
  }
  for (uint32_t c = count(r.u30()); c; --c) { r.u30(); for (uint32_t k = count(r.u30()); k; --k) { r.u30(); r.u30(); } }
  cls.resize(count(r.u30()));
  for (auto& c : cls) { c.name = r.u30(); c.super = r.u30(); c.flags = r.u8(); if (c.flags & 8) r.u30(); for (uint32_t k = count(r.u30()); k; --k) r.u30(); c.iinit = r.u30(); c.instOff = uint32_t(r.p); r.SkipTraits(); }
  for (auto& c : cls) { c.cinit = r.u30(); c.statOff = uint32_t(r.p); r.SkipTraits(); }
  scr.resize(count(r.u30())); for (auto& s : scr) { s.init = r.u30(); s.traitsOff = uint32_t(r.p); r.SkipTraits(); }
  for (uint32_t c = count(r.u30()); c && !r.bad; --c) {
    uint32_t mi = r.u30(); if (mi >= meth.size()) { r.bad = true; break; }
    Method& m = meth[mi]; m.hasBody = true; m.maxStack = r.u30(); m.locals = r.u30(); uint32_t is = r.u30(), ms = r.u30(); m.maxScope = ms >= is ? ms - is : ms;
    m.len = r.u30(); if (m.len > n - r.p) { r.bad = true; break; } m.code = d + r.p; r.p += m.len;
    m.ex.resize(count(r.u30())); for (auto& e : m.ex) { e.from = r.u30(); e.to = r.u30(); e.target = r.u30(); e.type = r.u30(); e.name = r.u30(); }
    m.actOff = uint32_t(r.p); r.SkipTraits();
  }
  if (r.bad) { if (err) *err = "truncated ABC"; return false; }
  return true;
}

// ---------------------------------------------------------------- VM: heap and strings
VM::VM() { stack_.resize(1 << 15); scopes_.resize(1 << 13); }
VM::~VM() {
  for (Cell* c = heap_; c;) { Cell* x = c->next; delete c; c = x; }
  for (auto* s : atomStr_) delete s;
  for (auto& a : abcs_) delete a.abc;
}
Atom VM::Intern(std::string_view s) {
  auto it = atoms_.find(std::string(s));
  if (it != atoms_.end()) return it->second;
  Atom a = Atom(atomStr_.size());
  atomStr_.push_back(new std::string(s)); atomVal_.push_back(nullptr); atoms_.emplace(std::string(s), a);
  return a;
}
Value VM::Str(std::string s) { av::Str* c = New<av::Str>(); c->s = std::move(s); return Value::S(c); }
Value VM::AtomValue(Atom a) { if (!atomVal_[a]) { atomVal_[a] = New<av::Str>(); atomVal_[a]->s = *atomStr_[a]; } return Value::S(atomVal_[a]); }
void VM::Mark(Cell* c) { if (c && !c->mark) { c->mark = true; gray_.push_back(c); } }
void VM::Collect() {
  if (sp_ || ssp_ || depth_) return;
  for (auto* s : atomVal_) Mark(s);
  for (auto& a : abcs_) { Mark(a.global); if (a.abc) for (auto& m : a.abc->meth) Mark(m.act); }
  for (auto* c : {cObject, cClass, cFunction, cArray, cString, cNumber, cInt, cUint, cBoolean, cDictionary, cError}) Mark(c);
  Mark(global); Mark(exc);
  for (auto& f : roots) f(*this);
  while (!gray_.empty()) { Cell* c = gray_.back(); gray_.pop_back(); c->Trace(*this); }
  Cell** p = &heap_;
  while (*p) { if ((*p)->mark) { (*p)->mark = false; p = &(*p)->next; } else { Cell* dead = *p; *p = dead->next; delete dead; --live_; } }
}

// ---------------------------------------------------------------- errors
void VM::Throw(const char* type, const std::string& msg) {
  if (thrown) return;
  Obj* e = New<Obj>(); e->cls = cError; e->dyn.Set(Props::Key(Intern("message")), Str(std::string(type) + ": " + msg));
  exc = Value::O(e); thrown = true;
}
void VM::Report(const char* where) {
  if (!thrown) return;
  thrown = false; std::string m;
  if (exc.IsObj()) { if (Value* v = exc.o->dyn.Find(Props::Key(Intern("message")))) m = ToStr(*v); } else m = ToStr(exc);
  exc = Value(); std::string line = std::string(where) + ": " + m;
  if (errors.size() < 1000) errors.push_back(line);
  if (log) log("uncaught " + line);
}

// ---------------------------------------------------------------- conversions
bool VM::ToBool(const Value& v) const {
  switch (v.t) { case T::Undef: case T::Null: return false; case T::Bool: return v.b; case T::Int: return v.i != 0; case T::Num: return !(std::isnan(v.d) || v.d == 0); case T::Str: return !v.s->s.empty(); case T::Obj: return true; }
  return false;
}
double VM::ToNum(const Value& v) {
  switch (v.t) {
    case T::Undef: return std::nan(""); case T::Null: return 0; case T::Bool: return v.b; case T::Int: return v.i; case T::Num: return v.d;
    case T::Str: {
      const char* p = v.s->s.c_str(); while (*p == ' ' || *p == '\t' || *p == '\n' || *p == '\r') ++p;
      if (!*p) return 0;
      if (p[0] == '0' && (p[1] == 'x' || p[1] == 'X')) return double(std::strtoul(p, nullptr, 16));
      char* e; double d = std::strtod(p, &e); while (*e == ' ' || *e == '\t' || *e == '\n' || *e == '\r') ++e;
      return *e ? std::nan("") : d;
    }
    case T::Obj: return std::nan("");
  }
  return 0;
}
int32_t VM::ToInt(const Value& v) {
  if (v.t == T::Int) return v.i;
  double d = ToNum(v); if (std::isnan(d) || std::isinf(d)) return 0;
  d = std::fmod(std::trunc(d), 4294967296.0); if (d < 0) d += 4294967296.0;
  return int32_t(uint32_t(d));
}
std::string VM::ToStr(const Value& v) {
  switch (v.t) {
    case T::Undef: return "undefined"; case T::Null: return "null"; case T::Bool: return v.b ? "true" : "false";
    case T::Int: return std::to_string(v.i); case T::Num: return NumToStr(v.d); case T::Str: return v.s->s;
    case T::Obj: {
      if (v.o->kind == K::Array) { std::string s; auto& a = static_cast<Array*>(v.o)->a; for (size_t i = 0; i < a.size(); ++i) { if (i) s += ","; if (!a[i].IsNil()) s += ToStr(a[i]); } return s; }
      if (v.o->kind == K::Class) return "[class " + static_cast<Class*>(v.o)->name + "]";
      if (v.o->kind == K::Func) return "function Function() {}";
      if (v.o->cls && v.o->cls->Is(cError)) { Value* m = v.o->dyn.Find(Props::Key(Intern("message"))); return m ? ToStr(*m) : "Error"; }
      return "[object " + (v.o->cls ? v.o->cls->name : std::string("Object")) + "]";
    }
  }
  return "";
}
bool VM::StrictEquals(const Value& a, const Value& b) const {
  auto num = [](const Value& v) { return v.t == T::Int || v.t == T::Num; };
  if (num(a) && num(b)) return (a.t == T::Int ? a.i : a.d) == (b.t == T::Int ? b.i : b.d);
  if (a.t != b.t) return false;
  switch (a.t) {
    case T::Undef: case T::Null: return true; case T::Bool: return a.b == b.b; case T::Str: return a.s == b.s || a.s->s == b.s->s;
    case T::Obj: {
      if (a.o == b.o) return true;
      if (a.o->kind != K::Func || b.o->kind != K::Func) return false;
      const Func *x = static_cast<Func*>(a.o), *y = static_cast<Func*>(b.o);  // method closures of one object are the same function
      return x->bound && y->bound && x->m == y->m && x->n == y->n && x->self.t == T::Obj && y->self.t == T::Obj && x->self.o == y->self.o;
    }
    default: return false;
  }
}
bool VM::Equals(const Value& a, const Value& b) {
  if (a.IsNil() || b.IsNil()) return a.IsNil() && b.IsNil();
  if (a.t == b.t || (a.t != T::Obj && b.t != T::Obj && a.t != T::Str && b.t != T::Str)) { if (a.t == T::Bool || b.t == T::Bool) return ToNum(a) == ToNum(b); return StrictEquals(a, b); }
  if (a.t == T::Obj || b.t == T::Obj) { if (a.IsStr() || b.IsStr()) return ToStr(a) == ToStr(b); return ToNum(a) == ToNum(b); }
  return ToNum(a) == ToNum(b);
}
Value VM::Coerce(ST t, const Value& v) {
  switch (t) {
    case ST::Any: return v; case ST::Int: return Value::Int(ToInt(v)); case ST::Uint: return Value::Num(double(uint32_t(ToInt(v)))); case ST::Num: return Value::Num(ToNum(v));
    case ST::Bool: return Value::Bool(ToBool(v)); case ST::Str: return v.IsNil() ? Value::Null() : v.IsStr() ? v : Str(ToStr(v)); case ST::Obj: return v.t == T::Undef ? Value::Null() : v;
  }
  return v;
}
Class* VM::ClassOf(const Value& v) const {
  switch (v.t) { case T::Bool: return cBoolean; case T::Int: case T::Num: return cNumber; case T::Str: return cString; case T::Obj: return v.o->kind == K::Class ? cClass : v.o->cls; default: return nullptr; }
}
bool VM::Is(const Value& v, const Class* c) const {
  if (v.IsNil()) return false;
  if (c == cObject) return true;
  if (v.t == T::Int) return c == cNumber || c == cInt || (c == cUint && v.i >= 0);
  if (v.t == T::Num) return c == cNumber;
  Class* k = ClassOf(v); return k && k->Is(c);
}
static ST TypeOf(VM& vm, Abc& abc, uint32_t m) {
  if (m == 0 || m >= abc.mn.size()) return ST::Any;
  const std::string& s = vm.AtomStr(abc.mn[m].name);
  if (s == "int") return ST::Int; if (s == "uint") return ST::Uint; if (s == "Number") return ST::Num; if (s == "Boolean") return ST::Bool; if (s == "String") return ST::Str; if (s == "*") return ST::Any;
  return ST::Obj;
}
Value VM::DefaultOf(const Trait& t) const {
  switch (t.type) { case ST::Any: return Value(); case ST::Int: case ST::Uint: return Value::Int(0); case ST::Num: { Value v; v.t = T::Num; v.d = std::nan(""); return v; } case ST::Bool: return Value::Bool(false); default: return Value::Null(); }
}
Value VM::PoolValue(Abc& a, uint32_t i, uint8_t k) {
  switch (k) {
    case 0x01: return i < a.str.size() ? AtomValue(Intern(a.str[i])) : Value::Null();
    case 0x03: return Value::Int(i < a.ints.size() ? a.ints[i] : 0); case 0x04: return Value::Num(i < a.uints.size() ? a.uints[i] : 0);
    case 0x06: return Value::Num(i < a.dbl.size() ? a.dbl[i] : 0); case 0x0A: return Value::Bool(false); case 0x0B: return Value::Bool(true); case 0x0C: return Value::Null();
    default: return Value();
  }
}

// ---------------------------------------------------------------- native definitions
Class* VM::DefineNative(const char* pkg, const char* name, Class* super, Obj* (*alloc)(VM&, Class*), Native ctor, bool dynamic) {
  Class* c = New<Class>(); c->kind = K::Class; c->cls = cClass; c->name = name; c->qname = std::string(pkg) + "::" + name; c->super = super; c->instSlots = super ? super->instSlots : 0;
  c->alloc = alloc ? alloc : super ? super->alloc : nullptr; c->nctor = ctor; c->isDynamic = dynamic;
  global->dyn.Set(Props::Key(Intern(name)), Value::O(c));
  return c;
}
void VM::Method_(Class* c, const char* n, Native f) { Trait& t = c->inst.Add(Intern(n)); t.kind = Trait::Meth; t.nm = f; }
void VM::Getter(Class* c, const char* n, Native g, Native s) { Trait& t = c->inst.Add(Intern(n)); t.kind = Trait::Acc; t.ng = g; t.ns = s; }
void VM::Static(Class* c, const char* n, Value v) { c->dyn.Set(Props::Key(Intern(n)), v); }
void VM::StaticMethod(Class* c, const char* n, Native f) { Static(c, n, Value::O(MakeFunc(f))); }
void VM::Global(const char* n, Value v) { global->dyn.Set(Props::Key(Intern(n)), v); }
void VM::GlobalFn(const char* n, Native f) { Global(n, Value::O(MakeFunc(f))); }
Func* VM::MakeFunc(Native f) { Func* x = New<Func>(); x->kind = K::Func; x->cls = cFunction; x->n = f; return x; }
Func* VM::MakeFunc(std::function<Value(VM&, Value, const Value*, int)> f) { Func* x = New<Func>(); x->kind = K::Func; x->cls = cFunction; x->fn = std::move(f); return x; }

// ---------------------------------------------------------------- property access
const Trait* VM::FindTrait(const Value& o, Atom name, Class** home) const {
  if (o.IsObj() && o.o->kind == K::Class) { Class* c = static_cast<Class*>(o.o); if (const Trait* t = c->stat.Find(name)) { *home = c; return t; } }
  for (Class* c = ClassOf(o); c; c = c->super) if (const Trait* t = c->inst.Find(name)) { *home = c; return t; }
  return nullptr;
}
static ScopeNode* MethodScope(VM& vm, Class* home) {
  if (!home->scope || home->scope->v.o != home) { ScopeNode* s = vm.New<ScopeNode>(); s->v = Value::O(home); s->up = home->scope; home->scope = s; }
  return home->scope;
}
Value VM::Invoke(const Trait& t, Class* home, const Value& self, const Value* a, int n) {
  if (t.nm) return t.nm(*this, self, a, n);
  return t.m ? Exec(*t.m, home ? MethodScope(*this, home) : nullptr, self, a, n, home) : Value();
}
Value VM::GetTrait(const Trait& t, Class* home, const Value& o, Atom name) {
  switch (t.kind) {
    case Trait::Slot: case Trait::Const: return t.slot < o.o->slots.size() ? o.o->slots[t.slot] : Value();
    case Trait::Meth: { Func* f = New<Func>(); f->kind = K::Func; f->cls = cFunction; f->m = t.m; f->n = t.nm; f->bound = true; f->self = o; f->home = home; if (t.m) f->scope = MethodScope(*this, home); return Value::O(f); }
    case Trait::Acc:
      if (t.ng) return t.ng(*this, o, nullptr, 0);
      if (t.g) return Exec(*t.g, MethodScope(*this, home), o, nullptr, 0, home);
      Throw("ReferenceError", "write-only " + AtomStr(name)); return Value();
  }
  return Value();
}
static bool ArrayIndex(const std::string& s, uint32_t* i) {
  if (s.empty() || s.size() > 9) return false;
  uint32_t v = 0; for (char c : s) { if (c < '0' || c > '9') return false; v = v * 10 + uint32_t(c - '0'); }
  *i = v; return true;
}
Value VM::Get(const Value& o, Atom name) {
  if (o.IsNil()) { Throw("TypeError", "#1009 null." + AtomStr(name)); return Value(); }
  Class* home = nullptr;
  if (const Trait* t = FindTrait(o, name, &home)) return GetTrait(*t, home, o, name);
  if (!o.IsObj()) return Value();
  if (o.o->kind == K::Array) { uint32_t i; if (ArrayIndex(AtomStr(name), &i)) { auto& a = static_cast<Array*>(o.o)->a; return i < a.size() ? a[i] : Value(); } }
  if (Value* p = o.o->dyn.Find(Props::Key(name))) return *p;
  if (o.o->kind != K::Class && o.o->cls && !o.o->cls->isDynamic) Throw("ReferenceError", "#1069 " + AtomStr(name) + " on " + o.o->cls->name);
  else if (o.o->kind == K::Class) Throw("ReferenceError", "#1069 static " + AtomStr(name) + " on " + static_cast<Class*>(o.o)->name);
  return Value();
}
void VM::Set(const Value& o, Atom name, const Value& v, bool init) {
  if (!o.IsObj()) { Throw("TypeError", "#1009 set null." + AtomStr(name)); return; }
  Class* home = nullptr;
  if (const Trait* t = FindTrait(o, name, &home)) {
    switch (t->kind) {
      case Trait::Const: if (!init) { Throw("ReferenceError", "#1074 const " + AtomStr(name)); return; } [[fallthrough]];
      case Trait::Slot: if (t->slot < o.o->slots.size()) o.o->slots[t->slot] = Coerce(t->type, v); return;
      case Trait::Meth: Throw("ReferenceError", "#1037 " + AtomStr(name)); return;
      case Trait::Acc:
        if (t->ns) t->ns(*this, o, &v, 1); else if (t->s) Exec(*t->s, MethodScope(*this, home), o, &v, 1, home); else Throw("ReferenceError", "#1074 read-only " + AtomStr(name));
        return;
    }
  }
  if (o.o->kind == K::Array) { uint32_t i; if (ArrayIndex(AtomStr(name), &i) && i < (1u << 20)) { auto& a = static_cast<Array*>(o.o)->a; if (i >= a.size()) a.resize(i + 1); a[i] = v; return; } }
  if (o.o->kind != K::Class && o.o->kind != K::Global && o.o->cls && !o.o->cls->isDynamic) { Throw("ReferenceError", "#1056 " + AtomStr(name) + " on " + o.o->cls->name); return; }
  o.o->dyn.Set(Props::Key(name), v);
}
bool VM::Has(const Value& o, Atom name) {
  Class* h; if (o.IsNil()) return false;
  if (FindTrait(o, name, &h)) return true;
  if (!o.IsObj()) return false;
  if (o.o->kind == K::Array) { uint32_t i; if (ArrayIndex(AtomStr(name), &i)) return i < static_cast<Array*>(o.o)->a.size(); }
  return o.o->dyn.Find(Props::Key(name)) != nullptr;
}
bool VM::Delete(const Value& o, Atom name) { return o.IsObj() && o.o->dyn.Erase(Props::Key(name)); }
Value VM::GetKey(const Value& o, const Value& k) {
  if (o.IsObj() && o.o->kind == K::Array && k.t == T::Int) { auto& a = static_cast<Array*>(o.o)->a; return k.i >= 0 && size_t(k.i) < a.size() ? a[size_t(k.i)] : Value(); }
  if (o.IsObj() && o.o->kind == K::Dict && k.IsObj()) { Value* p = o.o->dyn.Find(Props::Key(k.o)); return p ? *p : Value(); }
  return Get(o, ToAtom(k));
}
void VM::SetKey(const Value& o, const Value& k, const Value& v) {
  if (o.IsObj() && o.o->kind == K::Dict && k.IsObj()) { o.o->dyn.Set(Props::Key(k.o), v); return; }
  Set(o, ToAtom(k), v);
}

// ---------------------------------------------------------------- calls
Value VM::Call(const Value& f, const Value& self, const Value* a, int n) {
  if (f.IsObj() && f.o->kind == K::Func) {
    Func* x = static_cast<Func*>(f.o); const Value& s = x->bound ? x->self : self;
    if (x->n) return x->n(*this, s, a, n);
    if (x->fn) return x->fn(*this, s, a, n);
    return Exec(*x->m, x->scope, s.IsNil() ? Value::O(global) : s, a, n, x->home);
  }
  if (f.IsObj() && f.o->kind == K::Class) {  // T(x): conversion or cast
    Class* c = static_cast<Class*>(f.o); Value v = n ? a[0] : Value();
    if (c == cInt) return Coerce(ST::Int, v); if (c == cUint) return Coerce(ST::Uint, v); if (c == cNumber) return n ? Coerce(ST::Num, v) : Value::Int(0);
    if (c == cBoolean) return Coerce(ST::Bool, v); if (c == cString) return n ? Str(ToStr(v)) : Str("");
    if (c == cObject) return v.IsNil() ? Value::O(NewObject()) : v; if (c == cArray) return Construct(f, a, n);
    if (v.IsNil()) return Value::Null();
    if (!Is(v, c)) { Throw("TypeError", "#1034 cannot convert " + ToStr(v) + " to " + c->name); return Value(); }
    return v;
  }
  Throw("TypeError", "#1006 not a function"); return Value();
}
Value VM::CallMethod(const Value& o, Atom name, const Value* a, int n) {
  if (o.IsNil()) { Throw("TypeError", "#1009 null." + AtomStr(name) + "()"); return Value(); }
  Class* home = nullptr; const Trait* t = FindTrait(o, name, &home);
  if (t && t->kind == Trait::Meth) return Invoke(*t, home, o, a, n);
  Value f = Get(o, name); if (thrown) return Value();
  if (!f.IsObj()) { Throw("TypeError", "#1006 " + AtomStr(name) + " is not a function on " + ToStr(o)); return Value(); }
  return Call(f, o, a, n);
}
Obj* VM::Alloc(Class* c) {
  Obj* o = c->alloc ? c->alloc(*this, c) : New<Obj>();
  o->cls = c; o->dynamic = c->isDynamic; o->slots.resize(c->instSlots);
  for (Class* k = c; k; k = k->super) for (auto& e : k->inst.v) if (e.second.kind <= Trait::Const && e.second.slot < o->slots.size()) o->slots[e.second.slot] = e.second.init;
  return o;
}
void VM::RunCtor(Class* c, Obj* o, const Value* a, int n) {
  if (!c) return;
  if (c->iinit) Exec(*c->iinit, MethodScope(*this, c), Value::O(o), a, n, c);
  else if (c->nctor) c->nctor(*this, Value::O(o), a, n);
  else RunCtor(c->super, o, a, n);
}
Value VM::Construct(const Value& f, const Value* a, int n) {
  if (!f.IsObj() || f.o->kind != K::Class) { Throw("TypeError", "#1007 not a constructor: " + ToStr(f)); return Value(); }
  Class* c = static_cast<Class*>(f.o);
  if (c == cInt || c == cNumber || c == cBoolean || c == cString || c == cUint) return Call(f, Value(), a, n);
  Obj* o = Alloc(c); RunCtor(c, o, a, n);
  return thrown ? Value() : Value::O(o);
}

// ---------------------------------------------------------------- definitions
uint32_t VM::AddAbc(const uint8_t* d, size_t n, void* lib) { abcs_.push_back({nullptr, d, n, lib, 0, nullptr}); return uint32_t(abcs_.size() - 1); }
void VM::AddDef(const std::string& ns, const std::string& name, uint32_t abc) { defs_.emplace((uint64_t(Intern(ns)) << 32) | Intern(name), abc); }

void VM::ReadTraits(Abc& abc, uint32_t off, Traits* out, uint32_t* slots, bool byId) {
  Rd r{abc.d, abc.n, off}; uint32_t c = r.u30(); uint32_t top = *slots;
  for (uint32_t i = 0; i < c && !r.bad; ++i) {
    uint32_t nm = r.u30(); uint8_t k = r.u8(); uint32_t a = r.u30(), b = r.u30(); Trait t; Atom name = nm < abc.mn.size() ? abc.mn[nm].name : 0;
    const uint8_t kind = k & 15;
    if (kind == 0 || kind == 6) {
      uint32_t vi = r.u30(); uint8_t vk = vi ? r.u8() : 0; t.kind = kind ? Trait::Const : Trait::Slot; t.type = TypeOf(*this, abc, b);
      t.slot = byId && a ? a - 1 : top; top = std::max(top, t.slot + 1); t.init = vi ? Coerce(t.type, PoolValue(abc, vi, vk)) : DefaultOf(t);
    } else if (kind == 4) { t.kind = Trait::Slot; t.slot = byId && a ? a - 1 : top; top = std::max(top, t.slot + 1); t.init = Value::Null(); }
    else if (kind == 1 || kind == 5) { t.kind = Trait::Meth; t.m = b < abc.meth.size() ? &abc.meth[b] : nullptr; }
    else {
      Trait& x = out->Add(name); if (x.kind != Trait::Acc) x = Trait{}; x.kind = Trait::Acc; (kind == 2 ? x.g : x.s) = b < abc.meth.size() ? &abc.meth[b] : nullptr;
      if (k & 0x40) for (uint32_t m = r.u30(); m; --m) r.u30();
      continue;
    }
    if (k & 0x40) for (uint32_t m = r.u30(); m; --m) r.u30();
    out->Add(name) = t;
  }
  *slots = top;
}

Class* VM::NewClass(Abc& abc, uint32_t idx, const Value& base, ScopeNode* scope) {
  if (idx >= abc.cls.size()) { Throw("VerifyError", "class index"); return nullptr; }
  const auto& ci = abc.cls[idx]; Class* c = New<Class>(); c->kind = K::Class; c->cls = cClass; c->super = base.IsObj() && base.o->kind == K::Class ? static_cast<Class*>(base.o) : cObject;
  c->name = AtomStr(abc.mn[ci.name].name); c->qname = AtomStr(abc.ns[abc.mn[ci.name].ns]) + "::" + c->name; c->scope = scope; c->isDynamic = !(ci.flags & 1); c->alloc = c->super->alloc;
  c->instSlots = c->super->instSlots; c->iinit = &abc.meth[ci.iinit]; c->lib = abc.lib;
  ReadTraits(abc, ci.instOff, &c->inst, &c->instSlots, false);
  ReadTraits(abc, ci.statOff, &c->stat, &c->statSlots, true);
  c->slots.resize(c->statSlots); for (auto& e : c->stat.v) if (e.second.kind <= Trait::Const) c->slots[e.second.slot] = e.second.init;
  if (onClass) onClass(c);
  Exec(abc.meth[ci.cinit], MethodScope(*this, c), Value::O(c), nullptr, 0, c);
  return c;
}

Value VM::FindDef(const std::string& ns, const std::string& name, bool* found) {
  const Atom an = Intern(name); auto it = defs_.find((uint64_t(Intern(ns)) << 32) | an); *found = false;
  if (it == defs_.end()) return Value();
  AbcEnt& e = abcs_[it->second]; *found = true;
  if (e.state == 0) {
    e.state = 1; e.abc = new Abc(); e.abc->d = e.d; e.abc->n = e.n; e.abc->lib = e.lib; std::string err;
    Abc* abc = e.abc; Obj* g = New<Obj>(); g->kind = K::Global; Class* gc = New<Class>(); gc->kind = K::Class; gc->cls = cClass; gc->name = "global"; gc->super = cObject; g->cls = gc; e.global = g;
    if (!abc->Parse(*this, &err)) { Throw("VerifyError", err); return Value(); }
    uint32_t slots = 0; for (auto& s : abc->scr) ReadTraits(*abc, s.traitsOff, &gc->inst, &slots, true);
    g->slots.resize(slots); for (auto& t : gc->inst.v) if (t.second.kind <= Trait::Const) g->slots[t.second.slot] = t.second.init;
    for (auto& s : abc->scr) { Exec(abc->meth[s.init], nullptr, Value::O(g), nullptr, 0, nullptr); if (thrown) return Value(); }
  }
  return Get(Value::O(abcs_[it->second].global), an);
}
Value VM::FindDefByName(std::string_view d, bool* found) {
  size_t p = d.rfind('.'); std::string ns(p == std::string_view::npos ? "" : d.substr(0, p)), nm(p == std::string_view::npos ? d : d.substr(p + 1));
  return FindDef(ns, nm, found);
}
bool VM::FindDefM(Abc& abc, const Multiname& m, Value* holder, Value* val) {
  auto tryNs = [&](uint32_t n) {
    if (n >= abc.ns.size()) return false;
    auto it = defs_.find((uint64_t(abc.ns[n]) << 32) | m.name); if (it == defs_.end()) return false;
    bool f; *val = FindDef(AtomStr(abc.ns[n]), AtomStr(m.name), &f); *holder = Value::O(abcs_[it->second].global); return true;
  };
  if (m.kind == 9 || m.kind == 14) { if (m.ns < abc.nss.size()) for (uint32_t n : abc.nss[m.ns]) if (tryNs(n)) return true; }
  else if (tryNs(m.ns)) return true;
  if (Value* p = global->dyn.Find(Props::Key(m.name))) { *val = *p; *holder = Value::O(global); return true; }
  return false;
}
bool VM::ScopeHas(const ScopeEnt& s, Atom name) {
  if (s.with) return Has(s.v, name);
  Class* h; if (FindTrait(s.v, name, &h)) return true;
  return s.v.IsObj() && s.v.o->kind == K::Class && s.v.o->dyn.Find(Props::Key(name));
}

// ---------------------------------------------------------------- interpreter
Value VM::Exec(const Method& m, ScopeNode* outer, Value self, const Value* args, int argc, Class* home) {
  if (!m.hasBody) { Throw("VerifyError", "native method body"); return Value(); }
  const size_t need = size_t(m.locals) + m.maxStack + 2, base = sp_, sbase = ssp_;
  if (depth_ > 200 || base + need > stack_.size() || sbase + m.maxScope + 2 > scopes_.size()) { Throw("StackOverflowError", "#1023"); return Value(); }
  ++depth_; sp_ += need; ssp_ += m.maxScope + 2;
  Value* loc = &stack_[base]; Value* st = loc + m.locals; Value* const st0 = st; ScopeEnt* sc = &scopes_[sbase]; int nsc = 0; Abc& abc = *m.abc;
  for (size_t i = 0; i < need; ++i) loc[i] = Value();
  struct Leave { VM& v; size_t b, s; ~Leave() { v.sp_ = b; v.ssp_ = s; --v.depth_; } } leave{*this, base, sbase};
  loc[0] = self;
  const int np = int(m.params.size());
  for (int i = 0; i < np; ++i) {
    Value v; if (i < argc) v = args[i]; else { int oi = i - (np - int(m.opt.size())); if (oi >= 0 && oi < int(m.opt.size())) v = PoolValue(abc, m.opt[size_t(oi)].first, m.opt[size_t(oi)].second); }
    if (uint32_t(i + 1) < m.locals) loc[i + 1] = Coerce(TypeOf(*this, abc, m.params[size_t(i)]), v);
  }
  if ((m.flags & 5) && uint32_t(np + 1) < m.locals) { Array* r = NewArray(); for (int i = (m.flags & 4) ? np : 0; i < argc; ++i) r->a.push_back(args[i]); loc[np + 1] = Value::O(r); }

  auto capture = [&]() { ScopeNode* s = outer; for (int i = 0; i < nsc; ++i) { ScopeNode* x = New<ScopeNode>(); x->v = sc[i].v; x->with = sc[i].with; x->up = s; s = x; } return s; };
  const uint8_t* const code = m.code; const uint8_t* const end = code + m.len; const uint8_t* p = code; const uint8_t* at = code;
  Multiname tmp;
  // Resolves a multiname operand; a runtime name is popped into `key`.
  Value key; auto name = [&]() -> const Multiname& { const Multiname& x = abc.mn[U30(p)]; if (!x.rt) return x; key = *--st; tmp = x; return tmp; };
  auto getp = [&](const Value& o, const Multiname& n) { return n.rt ? GetKey(o, key) : Get(o, n.name); };
  auto find = [&](const Multiname& n, bool strict, Value* val, bool* have) -> Value {
    *have = false; const Atom a = n.rt ? ToAtom(key) : n.name;
    for (int i = nsc - 1; i >= 0; --i) if (ScopeHas(sc[i], a)) return sc[i].v;
    for (ScopeNode* s = outer; s; s = s->up) if (ScopeHas({s->v, s->with}, a)) return s->v;
    Value h; Multiname q = n; q.name = a; if (q.rt) { q.kind = 9; }
    if (FindDefM(abc, q, &h, val)) { *have = true; return h; }
    if (thrown) return Value();
    if (strict) { Throw("ReferenceError", "#1065 " + AtomStr(a)); return Value(); }
    return Value::O(global);
  };
  while (p < end) {
    at = p; ++steps; const uint8_t op = *p++;
    auto num2 = [&](double* a, double* b) { *b = ToNum(st[-1]); *a = ToNum(st[-2]); --st; };
    auto br = [&](bool c) { int32_t o = S24(p); p += 3; if (c) p += o; };
    auto less = [&](bool* undef) { Value b = *--st, a = *--st; *undef = false; if (a.IsStr() && b.IsStr()) return a.s->s < b.s->s; double x = ToNum(a), y = ToNum(b); if (std::isnan(x) || std::isnan(y)) { *undef = true; return false; } return x < y; };
    bool u;
    switch (op) {
      case 0x02: case 0x09: break;
      case 0x03: { exc = *--st; thrown = true; break; }
      case 0x08: loc[U30(p)] = Value(); break;
      case 0x0c: br(!less(&u)); break;                                              // ifnlt
      case 0x0d: { std::swap(st[-1], st[-2]); bool l = less(&u); br(l || u); break; }  // ifnle: !(a<=b)
      case 0x0e: { std::swap(st[-1], st[-2]); br(!less(&u)); break; }                // ifngt
      case 0x0f: { bool l = less(&u); br(l || u); break; }                           // ifnge
      case 0x10: br(true); break;
      case 0x11: br(ToBool(*--st)); break;
      case 0x12: br(!ToBool(*--st)); break;
      case 0x13: { bool c = Equals(st[-2], st[-1]); st -= 2; br(c); break; }
      case 0x14: { bool c = !Equals(st[-2], st[-1]); st -= 2; br(c); break; }
      case 0x15: br(less(&u)); break;
      case 0x16: { std::swap(st[-1], st[-2]); bool l = less(&u); br(!l && !u); break; }
      case 0x17: { std::swap(st[-1], st[-2]); br(less(&u)); break; }
      case 0x18: { bool l = less(&u); br(!l && !u); break; }
      case 0x19: { bool c = StrictEquals(st[-2], st[-1]); st -= 2; br(c); break; }
      case 0x1a: { bool c = !StrictEquals(st[-2], st[-1]); st -= 2; br(c); break; }
      case 0x1b: { int32_t i = ToInt(*--st); int32_t def = S24(p); p += 3; uint32_t cnt = U30(p); p = at + (i >= 0 && uint32_t(i) <= cnt ? S24(p + 3 * i) : def); break; }
      case 0x1c: sc[nsc++] = {*--st, true}; break;
      case 0x30: { Value v = *--st; if (v.IsNil()) Throw("TypeError", "#1009 pushscope"); else sc[nsc++] = {v, false}; break; }
      case 0x1d: if (nsc) --nsc; break;
      case 0x1e: case 0x23: {  // nextname / nextvalue
        int32_t i = ToInt(*--st); Value o = *--st, r;
        if (o.IsObj() && o.o->kind == K::Array) { auto& a = static_cast<Array*>(o.o)->a; if (i >= 1 && size_t(i) <= a.size()) r = op == 0x1e ? Value::Int(i - 1) : a[size_t(i) - 1]; }
        else if (o.IsObj() && i >= 1 && size_t(i) <= o.o->dyn.e.size()) { auto& e = o.o->dyn.e[size_t(i) - 1]; r = op == 0x23 ? e.v : Props::IsObjKey(e.k) ? Value::O(Props::ObjOf(e.k)) : AtomValue(Atom(e.k)); }
        *st++ = r; break;
      }
      case 0x32: {  // hasnext2
        uint32_t ro = U30(p), ri = U30(p); Value o = loc[ro]; int32_t i = ToInt(loc[ri]); int32_t nx = 0;
        if (o.IsObj()) { if (o.o->kind == K::Array) nx = size_t(i) < static_cast<Array*>(o.o)->a.size() ? i + 1 : 0; else { auto& e = o.o->dyn.e; for (size_t k = size_t(i); k < e.size(); ++k) if (e[k].live) { nx = int32_t(k) + 1; break; } } }
        loc[ri] = Value::Int(nx); if (!nx) loc[ro] = Value::Null(); *st++ = Value::Bool(nx != 0); break;
      }
      case 0x20: *st++ = Value::Null(); break;
      case 0x21: *st++ = Value(); break;
      case 0x24: *st++ = Value::Int(int8_t(*p++)); break;
      case 0x25: *st++ = Value::Int(int16_t(U30(p))); break;
      case 0x26: *st++ = Value::Bool(true); break;
      case 0x27: *st++ = Value::Bool(false); break;
      case 0x28: { Value v; v.t = T::Num; v.d = std::nan(""); *st++ = v; break; }
      case 0x29: --st; break;
      case 0x2a: *st = st[-1]; ++st; break;
      case 0x2b: std::swap(st[-1], st[-2]); break;
      case 0x2c: *st++ = PoolValue(abc, U30(p), 1); break;
      case 0x2d: *st++ = PoolValue(abc, U30(p), 3); break;
      case 0x2e: *st++ = PoolValue(abc, U30(p), 4); break;
      case 0x2f: *st++ = PoolValue(abc, U30(p), 6); break;
      case 0x40: { uint32_t i = U30(p); Func* f = New<Func>(); f->kind = K::Func; f->cls = cFunction; f->m = &abc.meth[i]; f->scope = capture(); f->home = home; *st++ = Value::O(f); break; }
      case 0x41: { int n = int(U30(p)); st -= n; Value r = Call(st[-2], st[-1], st, n); st -= 2; *st++ = r; break; }
      case 0x42: { int n = int(U30(p)); st -= n; Value r = Construct(st[-1], st, n); st[-1] = r; break; }
      case 0x46: case 0x4c: case 0x4f: {  // callproperty / lex / void
        const uint32_t mi = U30(p); const int n = int(U30(p)); const Value* a = st - n; const Multiname* q = &abc.mn[mi]; st -= n; Value r;
        if (q->rt) { Value k = *--st; Value o = *--st; if (!k.IsObj()) r = CallMethod(o, ToAtom(k), a, n); else r = Call(GetKey(o, k), o, a, n); }
        else { Value o = *--st; r = CallMethod(o, q->name, a, n); }
        if (op != 0x4f) *st++ = r;
        break;
      }
      case 0x45: case 0x4e: {  // callsuper
        const Multiname& q = abc.mn[U30(p)]; int n = int(U30(p)); st -= n; Value o = *--st, r; Class* h = nullptr; const Trait* t = nullptr;
        for (Class* c = home ? home->super : nullptr; c && !t; c = c->super) if ((t = c->inst.Find(q.name))) h = c;
        if (t && t->kind == Trait::Meth) r = Invoke(*t, h, o, st + 1, n); else Throw("ReferenceError", "#1070 super." + AtomStr(q.name));
        if (op == 0x45) *st++ = r;
        break;
      }
      case 0x47: return Value();
      case 0x48: return *--st;
      case 0x49: { int n = int(U30(p)); st -= n; Value o = *--st; if (home) RunCtor(home->super, o.o, st + 1, n); break; }
      case 0x4a: { const Multiname& q = abc.mn[U30(p)]; int n = int(U30(p)); st -= n; const Value* a = st; Value f; if (q.rt) { Value k = *--st; Value o = *--st; f = GetKey(o, k); } else { Value o = *--st; f = Get(o, q.name); } if (!thrown) { Value r = Construct(f, a, n); *st++ = r; } break; }
      case 0x55: { int n = int(U30(p)); Obj* o = NewObject(); Value* b = st - 2 * n; for (int i = 0; i < n; ++i) o->dyn.Set(Props::Key(ToAtom(b[2 * i])), b[2 * i + 1]); st = b; *st++ = Value::O(o); break; }
      case 0x56: { int n = int(U30(p)); Array* a = NewArray(); a->a.assign(st - n, st); st -= n; *st++ = Value::O(a); break; }
      case 0x57: {
        Method& mm = const_cast<Method&>(m); if (!mm.act) { mm.act = New<Class>(); mm.act->kind = K::Class; mm.act->name = "activation"; ReadTraits(abc, m.actOff, &mm.act->inst, &mm.act->instSlots, true); }
        Obj* o = Alloc(mm.act); o->kind = K::Activation; *st++ = Value::O(o); break;
      }
      case 0x58: { uint32_t i = U30(p); Value b = *--st; Class* c = NewClass(abc, i, b, capture()); *st++ = Value::O(c); break; }
      case 0x5a: { uint32_t i = U30(p); Class* c = New<Class>(); c->kind = K::Class; c->name = "catch"; c->instSlots = 1; Trait t; t.type = ST::Any; if (i < m.ex.size() && m.ex[i].name) c->inst.Add(abc.mn[m.ex[i].name].name) = t; Obj* o = New<Obj>(); o->cls = c; o->kind = K::Activation; o->slots.resize(1); *st++ = Value::O(o); break; }
      case 0x5d: case 0x5e: { const Multiname& q = name(); Value v; bool h; Value r = find(q, op == 0x5d, &v, &h); *st++ = r; break; }
      case 0x60: { const Multiname& q = name(); Value v; bool h; Value o = find(q, true, &v, &h); if (!thrown) { Value r = h ? v : getp(o, q); *st++ = r; } break; }
      case 0x61: case 0x68: { Value v = *--st; const Multiname& q = name(); Value o = *--st; if (q.rt) SetKey(o, key, v); else Set(o, q.name, v, op == 0x68); break; }
      case 0x62: *st++ = loc[U30(p)]; break;
      case 0x63: loc[U30(p)] = *--st; break;
      case 0x64: { Value g = Value::O(global); if (outer) { ScopeNode* s = outer; while (s->up) s = s->up; g = s->v; } else if (nsc) g = sc[0].v; *st++ = g; break; }
      case 0x65: *st++ = sc[*p++].v; break;
      case 0x66: { const Multiname& q = name(); Value r = getp(st[-1], q); st[-1] = r; break; }
      case 0x6a: { const Multiname& q = name(); Value o = *--st; bool r = q.rt && key.IsObj() ? o.IsObj() && o.o->dyn.Erase(Props::Key(key.o)) : Delete(o, q.rt ? ToAtom(key) : q.name); *st++ = Value::Bool(r); break; }
      case 0x6c: { uint32_t i = U30(p); Value o = st[-1]; if (o.IsObj() && i && i <= o.o->slots.size()) st[-1] = o.o->slots[i - 1]; else Throw("VerifyError", "getslot"); break; }
      case 0x6d: { uint32_t i = U30(p); Value v = *--st, o = *--st; if (o.IsObj() && i && i <= o.o->slots.size()) { ST ty = ST::Any; if (o.o->cls) for (auto& e : o.o->cls->inst.v) if (e.second.kind <= Trait::Const && e.second.slot == i - 1) ty = e.second.type; o.o->slots[i - 1] = Coerce(ty, v); } else Throw("VerifyError", "setslot"); break; }
      case 0x70: if (!st[-1].IsStr()) st[-1] = Str(ToStr(st[-1])); break;
      case 0x85: st[-1] = Coerce(ST::Str, st[-1]); break;
      case 0x73: case 0x83: st[-1] = Value::Int(ToInt(st[-1])); break;
      case 0x74: st[-1] = Coerce(ST::Uint, st[-1]); break;
      case 0x75: case 0x84: st[-1] = Value::Num(ToNum(st[-1])); break;
      case 0x76: case 0x81: st[-1] = Value::Bool(ToBool(st[-1])); break;
      case 0x77: if (st[-1].IsNil()) Throw("TypeError", "#1009 convert_o"); break;
      case 0x78: case 0x82: break;
      case 0x80: st[-1] = Coerce(TypeOf(*this, abc, U30(p)), st[-1]); break;
      case 0x89: if (st[-1].t == T::Undef) st[-1] = Value::Null(); break;
      case 0x86: { const Multiname& q = abc.mn[U30(p)]; Value h, v; bool f = FindDefM(abc, q, &h, &v); if (!f || !v.IsObj() || v.o->kind != K::Class || !Is(st[-1], static_cast<Class*>(v.o))) st[-1] = Value::Null(); break; }
      case 0x87: { Value c = *--st; if (!c.IsObj() || c.o->kind != K::Class || !Is(st[-1], static_cast<Class*>(c.o))) st[-1] = Value::Null(); break; }
      case 0xb1: case 0xb3: { Value c = *--st; if (!c.IsObj() || c.o->kind != K::Class) Throw("TypeError", "#1041 is"); else st[-1] = Value::Bool(Is(st[-1], static_cast<Class*>(c.o))); break; }
      case 0xb2: { const Multiname& q = abc.mn[U30(p)]; Value h, v; FindDefM(abc, q, &h, &v); st[-1] = Value::Bool(v.IsObj() && v.o->kind == K::Class && Is(st[-1], static_cast<Class*>(v.o))); break; }
      case 0xb4: { Value o = *--st, k = *--st; bool r = o.IsObj() && o.o->kind == K::Dict && k.IsObj() ? o.o->dyn.Find(Props::Key(k.o)) != nullptr : Has(o, ToAtom(k)); *st++ = Value::Bool(r); break; }
      case 0x90: st[-1] = Value::Num(-ToNum(st[-1])); break;
      case 0x91: st[-1] = Value::Num(ToNum(st[-1]) + 1); break;
      case 0x93: st[-1] = Value::Num(ToNum(st[-1]) - 1); break;
      case 0x92: { Value& v = loc[U30(p)]; v = Value::Num(ToNum(v) + 1); break; }
      case 0x94: { Value& v = loc[U30(p)]; v = Value::Num(ToNum(v) - 1); break; }
      case 0x95: { const char* s = "object"; switch (st[-1].t) { case T::Undef: s = "undefined"; break; case T::Bool: s = "boolean"; break; case T::Int: case T::Num: s = "number"; break; case T::Str: s = "string"; break; case T::Obj: if (st[-1].o->kind == K::Func) s = "function"; break; default: break; } st[-1] = AtomValue(Intern(s)); break; }
      case 0x96: st[-1] = Value::Bool(!ToBool(st[-1])); break;
      case 0x97: st[-1] = Value::Int(~ToInt(st[-1])); break;
      case 0xa0: {
        Value b = *--st, a = st[-1]; auto isn = [](const Value& v) { return v.t != T::Str && v.t != T::Obj; };
        st[-1] = isn(a) && isn(b) ? Value::Num(ToNum(a) + ToNum(b)) : Str(ToStr(a) + ToStr(b)); break;
      }
      case 0xa1: { double a, b; num2(&a, &b); st[-1] = Value::Num(a - b); break; }
      case 0xa2: { double a, b; num2(&a, &b); st[-1] = Value::Num(a * b); break; }
      case 0xa3: { double a, b; num2(&a, &b); st[-1] = Value::Num(a / b); break; }
      case 0xa4: { double a, b; num2(&a, &b); st[-1] = Value::Num(std::fmod(a, b)); break; }
      case 0xa5: { int32_t b = ToInt(*--st); st[-1] = Value::Int(int32_t(uint32_t(ToInt(st[-1])) << (b & 31))); break; }
      case 0xa6: { int32_t b = ToInt(*--st); st[-1] = Value::Int(ToInt(st[-1]) >> (b & 31)); break; }
      case 0xa7: { int32_t b = ToInt(*--st); st[-1] = Value::Num(double(uint32_t(ToInt(st[-1])) >> (b & 31))); break; }
      case 0xa8: { int32_t b = ToInt(*--st); st[-1] = Value::Int(ToInt(st[-1]) & b); break; }
      case 0xa9: { int32_t b = ToInt(*--st); st[-1] = Value::Int(ToInt(st[-1]) | b); break; }
      case 0xaa: { int32_t b = ToInt(*--st); st[-1] = Value::Int(ToInt(st[-1]) ^ b); break; }
      case 0xab: { Value b = *--st; st[-1] = Value::Bool(Equals(st[-1], b)); break; }
      case 0xac: { Value b = *--st; st[-1] = Value::Bool(StrictEquals(st[-1], b)); break; }
      case 0xad: { bool r = less(&u); *st++ = Value::Bool(r); break; }
      case 0xae: { std::swap(st[-1], st[-2]); bool r = less(&u); *st++ = Value::Bool(!r && !u); break; }
      case 0xaf: { std::swap(st[-1], st[-2]); bool r = less(&u); *st++ = Value::Bool(r); break; }
      case 0xb0: { bool r = less(&u); *st++ = Value::Bool(!r && !u); break; }
      case 0xc0: st[-1] = Value::Int(int32_t(uint32_t(ToInt(st[-1])) + 1u)); break;
      case 0xc1: st[-1] = Value::Int(int32_t(uint32_t(ToInt(st[-1])) - 1u)); break;
      case 0xc2: { Value& v = loc[U30(p)]; v = Value::Int(int32_t(uint32_t(ToInt(v)) + 1u)); break; }
      case 0xc3: { Value& v = loc[U30(p)]; v = Value::Int(int32_t(uint32_t(ToInt(v)) - 1u)); break; }
      case 0xc4: st[-1] = Value::Int(int32_t(0u - uint32_t(ToInt(st[-1])))); break;
      case 0xc5: { int32_t b = ToInt(*--st); st[-1] = Value::Int(int32_t(uint32_t(ToInt(st[-1])) + uint32_t(b))); break; }
      case 0xc6: { int32_t b = ToInt(*--st); st[-1] = Value::Int(int32_t(uint32_t(ToInt(st[-1])) - uint32_t(b))); break; }
      case 0xc7: { int32_t b = ToInt(*--st); st[-1] = Value::Int(int32_t(uint32_t(ToInt(st[-1])) * uint32_t(b))); break; }
      case 0xd0: case 0xd1: case 0xd2: case 0xd3: *st++ = loc[op - 0xd0]; break;
      case 0xd4: case 0xd5: case 0xd6: case 0xd7: loc[op - 0xd4] = *--st; break;
      case 0xef: ++p; U30(p); ++p; U30(p); break;
      case 0xf0: case 0xf1: case 0xf2: U30(p); break;
      default: { char b[32]; std::snprintf(b, sizeof b, "opcode 0x%02x", op); Throw("VerifyError", b); break; }
    }
    if (thrown) {
      const uint32_t pc = uint32_t(at - code); const Method::Ex* h = nullptr;
      for (auto& e : m.ex) if (pc >= e.from && pc < e.to) { h = &e; break; }
      if (!h) return Value();
      thrown = false; st = st0; nsc = 0; *st++ = exc; exc = Value(); p = code + h->target;
    }
  }
  return Value();
}

}  // namespace hs::av
