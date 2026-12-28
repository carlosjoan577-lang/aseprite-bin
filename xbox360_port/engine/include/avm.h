// avm.h - a small AVM2 (ActionScript 3 bytecode) interpreter. It runs the games' own ABC blocks, so scene logic, menus, maps,
// saves and achievements are the original code, not a re-implementation. Subset: every opcode the four SWFs contain.
// No C++ exceptions/RTTI: an AS3 throw sets VM::thrown and every caller unwinds on it. Garbage is collected by mark & sweep
// between frames only (never while bytecode runs), so native code may hold raw pointers during a call.
#pragma once
#include <cstdint>
#include <functional>
#include <string>
#include <string_view>
#include <unordered_map>
#include <vector>

namespace hs::av {

using Atom = uint32_t;
struct VM;
struct Obj;
struct Class;
struct Func;

struct Cell {
  Cell* next = nullptr;
  bool mark = false, isObj = false;
  virtual ~Cell() = default;
  virtual void Trace(VM&) {}
};
struct Str final : Cell { std::string s; int len = -1, cp = 0; size_t at = 0; };  // never changes once made; length in code points when known, and the last looked-up index with its byte

enum class T : uint8_t { Undef, Null, Bool, Int, Num, Str, Obj };
struct Value {
  T t = T::Undef;
  union { bool b; int32_t i; double d; av::Str* s; av::Obj* o; };
  Value() : d(0) {}
  static Value Null() { Value v; v.t = T::Null; return v; }
  static Value Bool(bool x) { Value v; v.t = T::Bool; v.b = x; return v; }
  static Value Int(int32_t x) { Value v; v.t = T::Int; v.i = x; return v; }
  static Value Num(double x);  // stores small integers as Int
  static Value S(av::Str* x) { Value v; v.t = T::Str; v.s = x; return v; }
  static Value O(av::Obj* x) { if (!x) return Null(); Value v; v.t = T::Obj; v.o = x; return v; }
  bool IsNil() const { return t == T::Undef || t == T::Null; }
  bool IsObj() const { return t == T::Obj; }
  bool IsStr() const { return t == T::Str; }
};

using Native = Value (*)(VM&, Value self, const Value* a, int n);

// Insertion-ordered property map (dynamic objects, Dictionary). Keys: atoms or object identities.
struct Props {
  struct E { uint64_t k; Value v; bool live; };
  std::vector<E> e;
  std::unordered_map<uint64_t, uint32_t> ix;  // built once the map grows past kLinear
  static constexpr size_t kLinear = 10;
  static uint64_t Key(Atom a) { return a; }
  static uint64_t Key(const Obj* o) { return (1ull << 63) | uint64_t(uintptr_t(o)); }
  static bool IsObjKey(uint64_t k) { return (k >> 63) != 0; }
  static Obj* ObjOf(uint64_t k) { return reinterpret_cast<Obj*>(uintptr_t(k & ~(1ull << 63))); }
  Value* Find(uint64_t k);
  void Set(uint64_t k, Value v);
  bool Erase(uint64_t k);
};

enum class K : uint8_t { Plain, Array, Dict, Func, Class, Activation, Global, Node, Event, Bytes, File, Stream, Sound, Channel, Timer, Loader };

struct Obj : Cell {
  Class* cls = nullptr;
  K kind = K::Plain;
  bool dynamic = true;
  Obj() { isObj = true; }
  std::vector<Value> slots;
  Props dyn;
  void Trace(VM&) override;
};
struct Array final : Obj { std::vector<Value> a; void Trace(VM&) override; };

struct Abc;
struct Method {
  Abc* abc = nullptr;
  uint32_t index = 0;
  uint8_t flags = 0;
  std::vector<uint32_t> params;                         // type multinames
  std::vector<std::pair<uint32_t, uint8_t>> opt;        // (pool index, kind)
  // body
  bool hasBody = false;
  uint32_t maxStack = 0, locals = 0, maxScope = 0;
  const uint8_t* code = nullptr;
  uint32_t len = 0;
  struct Ex { uint32_t from, to, target, type, name; };
  std::vector<Ex> ex;
  Class* act = nullptr;     // activation "class" (slot traits)
  uint32_t actOff = 0;      // offset of the body traits in the ABC
};

struct ScopeNode final : Cell { Value v; bool with = false; ScopeNode* up = nullptr; void Trace(VM&) override; };

struct Func final : Obj {
  const Method* m = nullptr;
  Native n = nullptr;
  std::function<Value(VM&, Value, const Value*, int)> fn;
  ScopeNode* scope = nullptr;
  bool bound = false;
  Value self;
  Class* home = nullptr;    // class that declares the method (constructsuper)
  void Trace(VM&) override;
};

enum class ST : uint8_t { Any, Int, Uint, Num, Bool, Str, Obj };
struct Trait {
  enum Kind : uint8_t { Slot, Const, Meth, Acc } kind = Slot;
  ST type = ST::Any;
  uint32_t slot = 0;
  const Method *m = nullptr, *g = nullptr, *s = nullptr;
  Native nm = nullptr, ng = nullptr, ns = nullptr;
  Value init;
};
struct Traits {
  std::vector<std::pair<Atom, Trait>> v;  // few entries per class: linear scan
  const Trait* Find(Atom a) const { for (auto& e : v) if (e.first == a) return &e.second; return nullptr; }
  Trait& Add(Atom a) { for (auto& e : v) if (e.first == a) return e.second; v.emplace_back(a, Trait{}); return v.back().second; }
};

struct Class final : Obj {
  std::string name;       // unqualified
  std::string qname;      // "pkg::name"
  Class* super = nullptr;
  Traits inst, stat;
  uint32_t instSlots = 0, statSlots = 0;  // totals including inherited (inst)
  const Method* iinit = nullptr;
  ScopeNode* scope = nullptr;             // captured scope (instance methods see it with the class object on top)
  Native nctor = nullptr;                 // native constructor body
  Obj* (*alloc)(VM&, Class*) = nullptr;   // native instance factory (inherited)
  bool isDynamic = true;
  void* lib = nullptr;                    // SWF the bound symbol lives in
  uint16_t symbol = 0;                    // bound character id, 0 = none
  bool Is(const Class* c) const { for (const Class* k = this; k; k = k->super) if (k == c) return true; return false; }
  void Trace(VM&) override;
};

struct Multiname { uint8_t kind = 0; Atom name = 0; uint32_t ns = 0; bool rt = false; };  // ns: namespace index (QName) or ns-set index

struct Abc {
  const uint8_t* d = nullptr;
  size_t n = 0;
  void* lib = nullptr;
  std::vector<int32_t> ints;
  std::vector<uint32_t> uints;
  std::vector<double> dbl;
  std::vector<std::string_view> str;
  std::vector<Atom> ns;                       // atom of the namespace string
  std::vector<std::vector<uint32_t>> nss;
  std::vector<Multiname> mn;
  std::vector<Method> meth;
  struct ClassInfo { uint32_t name, super; uint8_t flags; uint32_t iinit, instOff, cinit, statOff; };
  std::vector<ClassInfo> cls;
  struct Script { uint32_t init, traitsOff; };
  std::vector<Script> scr;
  bool Parse(VM& vm, std::string* err);
};

struct VM {
  VM();
  ~VM();
  VM(const VM&) = delete;
  VM& operator=(const VM&) = delete;

  // ---- strings, atoms, heap
  Atom Intern(std::string_view s);
  const std::string& AtomStr(Atom a) const { return *atomStr_[a]; }
  Value Str(std::string s);
  Value AtomValue(Atom a);                    // cached string for an atom
  template <class C> C* New() { C* c = new C(); c->next = heap_; heap_ = c; ++live_; return c; }
  void Mark(Cell* c);
  void Mark(const Value& v) { if (v.t == T::Str) Mark(v.s); else if (v.t == T::Obj) Mark(v.o); }
  void Collect();                             // only between frames
  template <class F> void EachCell(F f) { for (Cell* c = heap_; c; c = c->next) f(c); }
  std::vector<std::function<void(VM&)>> roots;
  size_t liveCells() const { return live_; }

  // ---- conversions
  bool ToBool(const Value& v) const;
  double ToNum(const Value& v);
  int32_t ToInt(const Value& v);
  std::string ToStr(const Value& v);
  Atom ToAtom(const Value& v) { return v.t == T::Str ? Intern(v.s->s) : Intern(ToStr(v)); }
  bool Equals(const Value& a, const Value& b);
  bool StrictEquals(const Value& a, const Value& b) const;
  Value Coerce(ST t, const Value& v);
  bool Is(const Value& v, const Class* c) const;

  // ---- objects
  Class* DefineNative(const char* pkg, const char* name, Class* super, Obj* (*alloc)(VM&, Class*), Native ctor, bool dynamic = false);
  void Method_(Class* c, const char* name, Native f);
  void Getter(Class* c, const char* name, Native g, Native s = nullptr);
  void Static(Class* c, const char* name, Value v);
  void StaticMethod(Class* c, const char* name, Native f);
  void Global(const char* name, Value v);
  void GlobalFn(const char* name, Native f);
  Func* MakeFunc(Native f);
  Func* MakeFunc(std::function<Value(VM&, Value, const Value*, int)> f);
  Class* ClassOf(const Value& v) const;
  Obj* Alloc(Class* c);                       // instance with default slots, constructor not run
  void RunCtor(Class* c, Obj* o, const Value* a, int n);
  Value Construct(const Value& ctor, const Value* a, int n);
  Value Get(const Value& o, Atom name);
  void Set(const Value& o, Atom name, const Value& v, bool init = false);
  bool Has(const Value& o, Atom name);
  bool Delete(const Value& o, Atom name);
  Value GetKey(const Value& o, const Value& key);
  void SetKey(const Value& o, const Value& key, const Value& v);
  Value Call(const Value& f, const Value& self, const Value* a, int n);
  Value CallMethod(const Value& o, Atom name, const Value* a, int n);
  Value Get(const Value& o, const char* n) { return Get(o, Intern(n)); }
  Array* NewArray() { Array* a = New<Array>(); a->cls = cArray; a->kind = K::Array; return a; }
  Obj* NewObject() { Obj* o = New<Obj>(); o->cls = cObject; return o; }

  // ---- code
  void AddDef(const std::string& ns, const std::string& name, uint32_t abcIndex);  // first definition of a name wins (shared ApplicationDomain)
  uint32_t AddAbc(const uint8_t* d, size_t n, void* lib);
  Value FindDef(const std::string& ns, const std::string& name, bool* found);  // runs the owning script on first use
  Value FindDefByName(std::string_view dotted, bool* found);                   // "pkg.sub.Name"
  std::function<void(Class*)> onClass;                                         // a bytecode class was created (bind its symbol)

  // ---- errors
  bool thrown = false;
  Value exc;
  void Throw(const char* type, const std::string& msg);
  void Report(const char* where);             // logs and clears a pending exception
  std::function<void(const std::string&)> log;
  std::function<void(const std::string&)> trace;
  std::vector<std::string> errors;            // uncaught errors, for tests

  Class *cObject = nullptr, *cClass = nullptr, *cFunction = nullptr, *cArray = nullptr, *cString = nullptr, *cNumber = nullptr, *cInt = nullptr, *cUint = nullptr,
        *cBoolean = nullptr, *cDictionary = nullptr, *cError = nullptr;
  Obj* global = nullptr;                      // native definitions
  void* user = nullptr;                       // owner (the Player), for native functions
  uint64_t steps = 0;                         // executed instructions (profiling)

 private:
  friend struct Abc;
  struct Frame;
  Value Exec(const Method& m, ScopeNode* scope, Value self, const Value* args, int n, Class* home);
  Value Invoke(const Trait& t, Class* home, const Value& self, const Value* a, int n);
  const Trait* FindTrait(const Value& o, Atom name, Class** home) const;
  Value GetTrait(const Trait& t, Class* home, const Value& o, Atom name);
  void ReadTraits(Abc& abc, uint32_t off, Traits* out, uint32_t* slots, bool activation);
  Class* NewClass(Abc& abc, uint32_t idx, const Value& base, ScopeNode* scope);
  bool FindDefM(Abc& abc, const Multiname& m, Value* holder, Value* val);
  struct ScopeEnt { Value v; bool with; };
  bool ScopeHas(const ScopeEnt& s, Atom name);
  Value DefaultOf(const Trait& t) const;
  Value PoolValue(Abc& abc, uint32_t idx, uint8_t kind);

  std::unordered_map<std::string, Atom> atoms_;
  std::vector<const std::string*> atomStr_;
  std::vector<av::Str*> atomVal_;
  Cell* heap_ = nullptr;
  size_t live_ = 0;
  std::vector<Cell*> gray_;
  struct AbcEnt { Abc* abc; const uint8_t* d; size_t n; void* lib; uint8_t state; Obj* global; };
  std::vector<AbcEnt> abcs_;
  std::unordered_map<uint64_t, uint32_t> defs_;  // (ns<<32|name) -> abc
  std::vector<Value> stack_;
  std::vector<ScopeEnt> scopes_;
  size_t sp_ = 0, ssp_ = 0;
  int depth_ = 0;
};

std::string NumToStr(double d);
void InstallCore(VM& vm);  // Object, Array, String, Math, Dictionary, Error, parseInt...

}  // namespace hs::av
