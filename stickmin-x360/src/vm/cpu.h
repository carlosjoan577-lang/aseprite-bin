#pragma once
#include <cmath>
#include <cstdint>
#include <cstring>

// Execution environment of the recompiled game code (tools/recomp.py). Guest memory keeps the
// little-endian layout of the original, so every access goes through the helpers below.
namespace vm {

struct Vec { uint64_t d[2]; };

struct Cpu {
    uint64_t x[31];
    uint64_t sp;
    Vec v[32];
};

constexpr uint32_t kPageBits = 16;
constexpr uint32_t kPages = 0x3000;  // guest addresses below 0x30000000
extern uint8_t* pages[kPages];

[[noreturn]] void fault(uint64_t addr);
[[noreturn]] void unreachable(uint64_t pc);

using Fn = void (*)(Cpu&);

void import(Cpu& c, uint32_t id);        // call out of the recompiled code
void icall(Cpu& c, uint64_t target);     // indirect call

inline uint8_t* at(uint64_t a) {
    uint64_t p = a >> kPageBits;
    if (__builtin_expect(p >= kPages || !pages[p], 0)) fault(a);
    return pages[p] + (a & 0xFFFF);
}

// Pages written since the last checkpoint(); the first write to one goes through first_write().
extern uint8_t written[kPages];
void first_write(uint32_t page);
inline uint8_t* to(uint64_t a) {
    uint8_t* p = at(a);
    if (__builtin_expect(!written[a >> kPageBits], 0)) first_write(uint32_t(a >> kPageBits));
    return p;
}

#if __BYTE_ORDER__ == __ORDER_BIG_ENDIAN__
inline uint16_t le(uint16_t v) { return __builtin_bswap16(v); }
inline uint32_t le(uint32_t v) { return __builtin_bswap32(v); }
inline uint64_t le(uint64_t v) { return __builtin_bswap64(v); }
#else
inline uint16_t le(uint16_t v) { return v; }
inline uint32_t le(uint32_t v) { return v; }
inline uint64_t le(uint64_t v) { return v; }
#endif

inline uint8_t r8(uint64_t a) { return *at(a); }
inline uint16_t r16(uint64_t a) { uint16_t v; std::memcpy(&v, at(a), 2); return le(v); }
inline uint32_t r32(uint64_t a) { uint32_t v; std::memcpy(&v, at(a), 4); return le(v); }
inline uint64_t r64(uint64_t a) { uint64_t v; std::memcpy(&v, at(a), 8); return le(v); }
inline void w8(uint64_t a, uint8_t v) { *to(a) = v; }
inline void w16(uint64_t a, uint16_t v) { v = le(v); std::memcpy(to(a), &v, 2); }
inline void w32(uint64_t a, uint32_t v) { v = le(v); std::memcpy(to(a), &v, 4); }
inline void w64(uint64_t a, uint64_t v) { v = le(v); std::memcpy(to(a), &v, 8); }

inline float asf(uint32_t b) { float f; std::memcpy(&f, &b, 4); return f; }
inline uint32_t asu(float f) { uint32_t b; std::memcpy(&b, &f, 4); return b; }
inline double asd(uint64_t b) { double f; std::memcpy(&f, &b, 8); return f; }
inline uint64_t asq(double f) { uint64_t b; std::memcpy(&b, &f, 8); return b; }

inline float gs(const Cpu& c, int i) { return asf(uint32_t(c.v[i].d[0])); }
inline double gd(const Cpu& c, int i) { return asd(c.v[i].d[0]); }
inline void ss(Cpu& c, int i, float f) { c.v[i].d[0] = asu(f); c.v[i].d[1] = 0; }
inline void sd(Cpu& c, int i, double f) { c.v[i].d[0] = asq(f); c.v[i].d[1] = 0; }

struct Lanes { uint32_t w[4]; uint64_t l[2]; };
inline Lanes lanes(const Cpu& c, int i) {
    const uint64_t* d = c.v[i].d;
    return {{uint32_t(d[0]), uint32_t(d[0] >> 32), uint32_t(d[1]), uint32_t(d[1] >> 32)}, {d[0], d[1]}};
}
inline void setw(Cpu& c, int i, const Lanes& r) { c.v[i] = {{uint64_t(r.w[1]) << 32 | r.w[0], uint64_t(r.w[3]) << 32 | r.w[2]}}; }
inline void setl(Cpu& c, int i, const Lanes& r) { c.v[i] = {{r.l[0], r.l[1]}}; }
inline float vmin(float a, float b) { return a != a || b != b ? a + b : a < b ? a : b; }
inline float vmax(float a, float b) { return a != a || b != b ? a + b : a > b ? a : b; }

struct Flags { uint8_t n, z, c, v; };

inline uint32_t subs32(Flags& f, uint32_t a, uint32_t b) {
    uint32_t r = a - b;
    f = {uint8_t(r >> 31), uint8_t(r == 0), uint8_t(a >= b), uint8_t(((a ^ b) & (a ^ r)) >> 31)};
    return r;
}
inline uint64_t subs64(Flags& f, uint64_t a, uint64_t b) {
    uint64_t r = a - b;
    f = {uint8_t(r >> 63), uint8_t(r == 0), uint8_t(a >= b), uint8_t(((a ^ b) & (a ^ r)) >> 63)};
    return r;
}
inline uint32_t adds32(Flags& f, uint32_t a, uint32_t b) {
    uint32_t r = a + b;
    f = {uint8_t(r >> 31), uint8_t(r == 0), uint8_t(r < a), uint8_t((~(a ^ b) & (a ^ r)) >> 31)};
    return r;
}
inline uint64_t adds64(Flags& f, uint64_t a, uint64_t b) {
    uint64_t r = a + b;
    f = {uint8_t(r >> 63), uint8_t(r == 0), uint8_t(r < a), uint8_t((~(a ^ b) & (a ^ r)) >> 63)};
    return r;
}
inline void tst32(Flags& f, uint32_t r) { f = {uint8_t(r >> 31), uint8_t(r == 0), 0, 0}; }
inline void tst64(Flags& f, uint64_t r) { f = {uint8_t(r >> 63), uint8_t(r == 0), 0, 0}; }
inline void fcmp(Flags& f, double a, double b) {
    if (a != a || b != b) f = {0, 0, 1, 1};
    else if (a == b) f = {0, 1, 1, 0};
    else if (a < b) f = {1, 0, 0, 0};
    else f = {0, 0, 1, 0};
}

// Conversions written with 32-bit integer steps: the 64-bit ones need instructions that not every
// PowerPC implements, and the original saturates instead of trapping.
inline int32_t f2i(double f) {
    if (f != f) return 0;
    if (f >= 2147483647.0) return 2147483647;
    if (f <= -2147483648.0) return -2147483647 - 1;
    return int32_t(f);
}
inline uint64_t f2u64(double f) {
    if (!(f > 0)) return 0;
    if (f >= 18446744073709551615.0) return ~0ull;
    uint32_t hi = 0;
    double h = f / 4294967296.0;
    for (int i = 31; i >= 0; i--) if (h >= double(1u << i)) { h -= double(1u << i); hi |= 1u << i; }
    double lo = f - (double(int32_t(hi >> 16)) * 65536.0 + double(int32_t(hi & 0xFFFF))) * 4294967296.0;
    uint32_t l = 0;
    for (int i = 31; i >= 0; i--) if (lo >= double(1u << i)) { lo -= double(1u << i); l |= 1u << i; }
    return uint64_t(hi) << 32 | l;
}
inline int64_t f2i64(double f) { return f < 0 ? -int64_t(f2u64(-f)) : int64_t(f2u64(f)); }
inline double u2d32(uint32_t v) { return double(int32_t(v >> 16)) * 65536.0 + double(int32_t(v & 0xFFFF)); }
inline double u2d64(uint64_t v) { return u2d32(uint32_t(v >> 32)) * 4294967296.0 + u2d32(uint32_t(v)); }
inline double i2d64(int64_t v) { return v < 0 ? -u2d64(0 - uint64_t(v)) : u2d64(uint64_t(v)); }

inline uint64_t umulh(uint64_t a, uint64_t b) {
    uint64_t al = uint32_t(a), ah = a >> 32, bl = uint32_t(b), bh = b >> 32;
    uint64_t m = ah * bl + (al * bl >> 32), k = al * bh + uint32_t(m);
    return ah * bh + (m >> 32) + (k >> 32);
}

}  // namespace vm
