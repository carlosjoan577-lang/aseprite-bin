// avm_core.cpp - the language-level library (Object, Array, String, Math, Dictionary, Error, conversions).
#include <algorithm>
#include <cmath>
#include <cstdlib>

#include "avm.h"

namespace hs::av {
namespace {
double N(VM& vm, const Value* a, int n, int i, double d) { return i < n ? vm.ToNum(a[i]) : d; }
int I(VM& vm, const Value* a, int n, int i, int d) { return i < n ? vm.ToInt(a[i]) : d; }
std::string S(VM& vm, const Value* a, int n, int i) { return i < n ? vm.ToStr(a[i]) : std::string(); }
std::vector<Value>& A(const Value& v) { return static_cast<Array*>(v.o)->a; }
int Clamp(double v, int len) { if (std::isnan(v)) return 0; if (v < 0) v += len; return int(std::clamp(v, 0.0, double(len))); }
Obj* AllocArray(VM& vm, Class*) { Array* a = vm.New<Array>(); a->kind = K::Array; return a; }
Obj* AllocDict(VM& vm, Class*) { Obj* o = vm.New<Obj>(); o->kind = K::Dict; return o; }

// Strings are UTF-8 internally; indices are code points (the games only use the BMP).
std::vector<size_t> Cuts(const std::string& s) { std::vector<size_t> c; for (size_t i = 0; i < s.size(); ++i) if ((uint8_t(s[i]) & 0xC0) != 0x80) c.push_back(i); c.push_back(s.size()); return c; }
bool Lead(char c) { return (uint8_t(c) & 0xC0) != 0x80; }
int Len(Str* s) { if (s->len < 0) { s->len = 0; for (char c : s->s) s->len += Lead(c); } return s->len; }
// Index <-> byte, walking from the last place asked for: the subtitle loaders cut a 90 KB text from start to end, line by line.
size_t ByteAt(Str* s, int i) {
  if (i <= 0) return 0;
  if (i >= Len(s)) return s->s.size();
  if (i < s->cp / 2) { s->cp = 0; s->at = 0; }
  while (s->cp < i) { do ++s->at; while (!Lead(s->s[s->at])); ++s->cp; }
  while (s->cp > i) { do --s->at; while (!Lead(s->s[s->at])); --s->cp; }
  return s->at;
}
int IndexAt(Str* s, size_t byte) { if (byte < s->at / 2) { s->cp = 0; s->at = 0; } while (s->at < byte) { ++s->at; if (s->at == s->s.size() || Lead(s->s[s->at])) ++s->cp; } while (s->at > byte) { --s->at; if (Lead(s->s[s->at])) --s->cp; } return s->cp; }
std::string Sub(Str* s, int a, int b) { const size_t p = ByteAt(s, a), q = ByteAt(s, b); return q > p ? s->s.substr(p, q - p) : std::string(); }
int Code(Str* t, int i) {
  if (i < 0 || i >= Len(t)) return -1;
  const std::string& s = t->s; const size_t p = ByteAt(t, i), l = ByteAt(t, i + 1) - p; const uint8_t b = uint8_t(s[p]);
  int v = l == 1 ? b : l == 2 ? b & 31 : l == 3 ? b & 15 : b & 7; for (size_t k = 1; k < l; ++k) v = (v << 6) | (uint8_t(s[p + k]) & 63);
  return v;
}
uint32_t g_seed = 0x2545F491;
}  // namespace

void InstallCore(VM& vm) {
  vm.global = vm.New<Obj>(); vm.global->kind = K::Global;
  Class* o = vm.DefineNative("", "Object", nullptr, nullptr, nullptr, true); vm.cObject = o; vm.global->cls = o;
  vm.cClass = vm.DefineNative("", "Class", o, nullptr, nullptr, true); o->cls = vm.cClass; vm.cClass->cls = vm.cClass;
  vm.cFunction = vm.DefineNative("", "Function", o, nullptr, nullptr, true);
  o->nctor = [](VM&, Value, const Value*, int) { return Value(); };
  vm.Method_(o, "toString", [](VM& v, Value s, const Value*, int) { return v.Str(v.ToStr(s)); });
  vm.Method_(o, "hasOwnProperty", [](VM& v, Value s, const Value* a, int n) { return Value::Bool(n && v.Has(s, v.ToAtom(a[0]))); });
  vm.Method_(vm.cFunction, "call", [](VM& v, Value s, const Value* a, int n) { return v.Call(s, n ? a[0] : Value(), a + (n ? 1 : 0), n ? n - 1 : 0); });
  vm.Method_(vm.cFunction, "apply", [](VM& v, Value s, const Value* a, int n) { std::vector<Value> x; if (n > 1 && a[1].IsObj() && a[1].o->kind == K::Array) x = A(a[1]); return v.Call(s, n ? a[0] : Value(), x.data(), int(x.size())); });

  Class* num = vm.cNumber = vm.DefineNative("", "Number", o, nullptr, nullptr);
  vm.cInt = vm.DefineNative("", "int", o, nullptr, nullptr); vm.cUint = vm.DefineNative("", "uint", o, nullptr, nullptr); vm.cBoolean = vm.DefineNative("", "Boolean", o, nullptr, nullptr);
  vm.Static(num, "MAX_VALUE", Value::Num(1.7976931348623157e308)); vm.Static(vm.cInt, "MAX_VALUE", Value::Int(2147483647)); vm.Static(vm.cInt, "MIN_VALUE", Value::Int(-2147483647 - 1));
  vm.Method_(num, "toFixed", [](VM& v, Value s, const Value* a, int n) { char b[64]; std::snprintf(b, sizeof b, "%.*f", std::clamp(I(v, a, n, 0, 0), 0, 20), v.ToNum(s)); return v.Str(b); });

  Class* er = vm.cError = vm.DefineNative("", "Error", o, nullptr, [](VM& v, Value s, const Value* a, int n) { s.o->dyn.Set(Props::Key(v.Intern("message")), v.Str(S(v, a, n, 0))); return Value(); }, true);
  for (const char* e : {"TypeError", "ReferenceError", "ArgumentError", "RangeError"}) vm.DefineNative("", e, er, nullptr, nullptr, true);

  Class* ar = vm.cArray = vm.DefineNative("", "Array", o, AllocArray, [](VM& v, Value s, const Value* a, int n) {
    auto& x = A(s); if (n == 1 && (a[0].t == T::Int || a[0].t == T::Num)) x.resize(size_t(std::clamp(v.ToInt(a[0]), 0, 1 << 20))); else x.assign(a, a + n); return Value(); }, true);
  vm.Getter(ar, "length", [](VM&, Value s, const Value*, int) { return Value::Int(int(A(s).size())); }, [](VM& v, Value s, const Value* a, int) { A(s).resize(size_t(std::clamp(v.ToInt(a[0]), 0, 1 << 20))); return Value(); });
  vm.Method_(ar, "push", [](VM&, Value s, const Value* a, int n) { std::vector<Value> t(a, a + n); auto& x = A(s); x.insert(x.end(), t.begin(), t.end()); return Value::Int(int(x.size())); });
  vm.Method_(ar, "pop", [](VM&, Value s, const Value*, int) { auto& x = A(s); if (x.empty()) return Value(); Value r = x.back(); x.pop_back(); return r; });
  vm.Method_(ar, "shift", [](VM&, Value s, const Value*, int) { auto& x = A(s); if (x.empty()) return Value(); Value r = x.front(); x.erase(x.begin()); return r; });
  vm.Method_(ar, "indexOf", [](VM& v, Value s, const Value* a, int n) { auto& x = A(s); for (size_t i = 0; n && i < x.size(); ++i) if (v.StrictEquals(x[i], a[0])) return Value::Int(int(i)); return Value::Int(-1); });
  vm.Method_(ar, "concat", [](VM& v, Value s, const Value* a, int n) { Array* r = v.NewArray(); r->a = A(s); for (int i = 0; i < n; ++i) if (a[i].IsObj() && a[i].o->kind == K::Array) r->a.insert(r->a.end(), A(a[i]).begin(), A(a[i]).end()); else r->a.push_back(a[i]); return Value::O(r); });
  vm.Method_(ar, "slice", [](VM& v, Value s, const Value* a, int n) { auto& x = A(s); int l = int(x.size()), b = Clamp(N(v, a, n, 0, 0), l), e = Clamp(N(v, a, n, 1, l), l); Array* r = v.NewArray(); if (e > b) r->a.assign(x.begin() + b, x.begin() + e); return Value::O(r); });
  vm.Method_(ar, "splice", [](VM& v, Value s, const Value* a, int n) { auto& x = A(s); int l = int(x.size()), b = Clamp(N(v, a, n, 0, 0), l), c = std::clamp(I(v, a, n, 1, l), 0, l - b); Array* r = v.NewArray(); r->a.assign(x.begin() + b, x.begin() + b + c); x.erase(x.begin() + b, x.begin() + b + c); std::vector<Value> t(a + std::min(n, 2), a + n); x.insert(x.begin() + b, t.begin(), t.end()); return Value::O(r); });
  vm.Method_(ar, "join", [](VM& v, Value s, const Value* a, int n) { std::string sep = n ? v.ToStr(a[0]) : ",", r; auto& x = A(s); for (size_t i = 0; i < x.size(); ++i) { if (i) r += sep; if (!x[i].IsNil()) r += v.ToStr(x[i]); } return v.Str(r); });

  Class* st = vm.cString = vm.DefineNative("", "String", o, nullptr, nullptr);
  vm.Getter(st, "length", [](VM&, Value s, const Value*, int) { return Value::Int(Len(s.s)); });
  vm.Method_(st, "charCodeAt", [](VM& v, Value s, const Value* a, int n) { int c = Code(s.s, I(v, a, n, 0, 0)); return c < 0 ? Value::Num(std::nan("")) : Value::Int(c); });
  vm.Method_(st, "charAt", [](VM& v, Value s, const Value* a, int n) { int i = I(v, a, n, 0, 0); return v.Str(Sub(s.s, i, i + 1)); });
  vm.Method_(st, "indexOf", [](VM& v, Value s, const Value* a, int n) { const size_t p = s.s->s.find(S(v, a, n, 0), ByteAt(s.s, int(std::clamp(N(v, a, n, 1, 0), 0.0, double(Len(s.s)))))); return Value::Int(p == std::string::npos ? -1 : IndexAt(s.s, p)); });
  vm.Method_(st, "substr", [](VM& v, Value s, const Value* a, int n) { int l = Len(s.s), b = Clamp(N(v, a, n, 0, 0), l); double c = N(v, a, n, 1, l); return v.Str(Sub(s.s, b, int(std::min(double(l), b + c)))); });
  vm.Method_(st, "substring", [](VM& v, Value s, const Value* a, int n) { int l = Len(s.s), b = int(std::clamp(N(v, a, n, 0, 0), 0.0, double(l))), e = int(std::clamp(N(v, a, n, 1, l), 0.0, double(l))); if (b > e) std::swap(b, e); return v.Str(Sub(s.s, b, e)); });
  vm.Method_(st, "slice", [](VM& v, Value s, const Value* a, int n) { int l = Len(s.s); return v.Str(Sub(s.s, Clamp(N(v, a, n, 0, 0), l), Clamp(N(v, a, n, 1, l), l))); });
  vm.Method_(st, "split", [](VM& v, Value s, const Value* a, int n) {
    Array* r = v.NewArray(); std::string d = S(v, a, n, 0); const std::string& x = s.s->s;
    if (d.empty()) { auto c = Cuts(x); for (size_t i = 0; i + 1 < c.size(); ++i) r->a.push_back(v.Str(x.substr(c[i], c[i + 1] - c[i]))); return Value::O(r); }
    size_t p = 0; for (;;) { size_t q = x.find(d, p); r->a.push_back(v.Str(x.substr(p, q == std::string::npos ? q : q - p))); if (q == std::string::npos) break; p = q + d.size(); }
    return Value::O(r); });
  vm.Method_(st, "replace", [](VM& v, Value s, const Value* a, int n) { std::string x = s.s->s, f = S(v, a, n, 0); size_t p = x.find(f); if (p != std::string::npos && !f.empty()) x.replace(p, f.size(), S(v, a, n, 1)); return v.Str(x); });
  vm.Method_(st, "toUpperCase", [](VM& v, Value s, const Value*, int) { std::string x = s.s->s; for (char& c : x) if (c >= 'a' && c <= 'z') c = char(c - 32); return v.Str(x); });
  vm.Method_(st, "toLowerCase", [](VM& v, Value s, const Value*, int) { std::string x = s.s->s; for (char& c : x) if (c >= 'A' && c <= 'Z') c = char(c + 32); return v.Str(x); });

  vm.cDictionary = vm.DefineNative("flash.utils", "Dictionary", o, AllocDict, nullptr, true);

  Class* m = vm.DefineNative("", "Math", o, nullptr, nullptr);
  vm.Static(m, "PI", Value::Num(3.14159265358979323846));
#define HS_M1(NAME, EXPR) vm.StaticMethod(m, NAME, [](VM& v, Value, const Value* a, int n) { double x = N(v, a, n, 0, std::nan("")); return Value::Num(EXPR); })
  HS_M1("abs", std::fabs(x)); HS_M1("floor", std::floor(x)); HS_M1("ceil", std::ceil(x)); HS_M1("round", std::floor(x + 0.5)); HS_M1("sin", std::sin(x)); HS_M1("cos", std::cos(x)); HS_M1("tan", std::tan(x)); HS_M1("sqrt", std::sqrt(x));
#undef HS_M1
  vm.StaticMethod(m, "atan2", [](VM& v, Value, const Value* a, int n) { return Value::Num(std::atan2(N(v, a, n, 0, 0), N(v, a, n, 1, 0))); });
  vm.StaticMethod(m, "pow", [](VM& v, Value, const Value* a, int n) { return Value::Num(std::pow(N(v, a, n, 0, 0), N(v, a, n, 1, 0))); });
  vm.StaticMethod(m, "max", [](VM& v, Value, const Value* a, int n) { double r = -HUGE_VAL; for (int i = 0; i < n; ++i) { double x = v.ToNum(a[i]); if (std::isnan(x)) return Value::Num(x); r = std::max(r, x); } return Value::Num(r); });
  vm.StaticMethod(m, "min", [](VM& v, Value, const Value* a, int n) { double r = HUGE_VAL; for (int i = 0; i < n; ++i) { double x = v.ToNum(a[i]); if (std::isnan(x)) return Value::Num(x); r = std::min(r, x); } return Value::Num(r); });
  vm.StaticMethod(m, "random", [](VM&, Value, const Value*, int) { g_seed ^= g_seed << 13; g_seed ^= g_seed >> 17; g_seed ^= g_seed << 5; return Value::Num(g_seed / 4294967296.0); });

  vm.GlobalFn("parseInt", [](VM& v, Value, const Value* a, int n) { std::string s = S(v, a, n, 0); char* e; double d = double(std::strtoll(s.c_str(), &e, I(v, a, n, 1, 10) ? I(v, a, n, 1, 10) : 10)); return Value::Num(e == s.c_str() ? std::nan("") : d); });
  vm.GlobalFn("parseFloat", [](VM& v, Value, const Value* a, int n) { std::string s = S(v, a, n, 0); char* e; double d = std::strtod(s.c_str(), &e); return Value::Num(e == s.c_str() ? std::nan("") : d); });
  vm.GlobalFn("isNaN", [](VM& v, Value, const Value* a, int n) { return Value::Bool(std::isnan(N(v, a, n, 0, std::nan("")))); });
  vm.GlobalFn("trace", [](VM& v, Value, const Value* a, int n) { if (v.trace) { std::string s; for (int i = 0; i < n; ++i) { if (i) s += " "; s += v.ToStr(a[i]); } v.trace(s); } return Value(); });
  { Value nan; nan.t = T::Num; nan.d = std::nan(""); vm.Global("NaN", nan); }
  vm.Global("undefined", Value()); vm.Global("Infinity", Value::Num(HUGE_VAL));
}
}  // namespace hs::av
