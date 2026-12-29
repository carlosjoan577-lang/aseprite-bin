/* O pouco de biblioteca C que a runtime e o gcc pedem. */
#include <stddef.h>
#include <stdint.h>
void *memcpy(void *restrict d, const void *restrict s, size_t n) {
    uint8_t *a = d; const uint8_t *b = s;
    if (!(((uintptr_t)a | (uintptr_t)b) & 3)) for (; n >= 4; n -= 4, a += 4, b += 4) *(uint32_t *)a = *(const uint32_t *)b;
    while (n--) *a++ = *b++;
    return d;
}
void *memmove(void *d, const void *s, size_t n) {
    uint8_t *a = d; const uint8_t *b = s;
    if (a <= b || a >= b + n) return memcpy(d, s, n);
    while (n--) a[n] = b[n];
    return d;
}
void *memset(void *d, int c, size_t n) {
    uint8_t *a = d; uint32_t v = (uint8_t)c * 0x01010101u;
    for (; n && (uintptr_t)a & 3; n--) *a++ = (uint8_t)c;
    for (; n >= 4; n -= 4, a += 4) *(uint32_t *)a = v;
    while (n--) *a++ = (uint8_t)c;
    return d;
}
int memcmp(const void *a, const void *b, size_t n) { const uint8_t *p = a, *q = b; for (; n; n--, p++, q++) if (*p != *q) return *p - *q; return 0; }
int bcmp(const void *a, const void *b, size_t n) { return memcmp(a, b, n); }
size_t strlen(const char *s) { size_t n = 0; while (s[n]) n++; return n; }
int strcmp(const char *a, const char *b) { while (*a && *a == *b) a++, b++; return (uint8_t)*a - (uint8_t)*b; }

typedef union { double d; uint64_t u; } Bits;
double floor(double x) {
    Bits b = {x}; int e = (int)(b.u >> 52 & 2047) - 1023;
    if (e >= 52) return x; /* já inteiro, infinito ou NaN */
    if (e < 0) return b.u << 1 == 0 ? x : b.u >> 63 ? -1. : 0.;
    uint64_t m = (1ull << (52 - e)) - 1;
    if (!(b.u & m)) return x;
    if (b.u >> 63) b.u += m;
    b.u &= ~m;
    return b.d;
}
#ifdef __powerpc__
double sqrt(double x) { __asm__(".machine push\n.machine \"power4\"\nfsqrt %0,%1\n.machine pop" : "=f"(x) : "f"(x)); return x; }
#endif
/* resto exato, bit a bit */
double fmod(double x, double y) {
    Bits a = {x}, b = {y}; uint64_t s = a.u & 1ull << 63, m = (1ull << 52) - 1; a.u ^= s; b.u &= ~(1ull << 63);
    if (!b.u || a.u >= 0x7FFull << 52 || b.u > 0x7FFull << 52) return (x * y) / (x * y);
    if (a.u < b.u) return x;
    int ea = (int)(a.u >> 52), eb = (int)(b.u >> 52);
    uint64_t p = a.u & m, q = b.u & m;
    /* normaliza os dois, inclusive os subnormais: aí uma subtração por passo basta */
    if (ea) p |= m + 1; else for (ea = 1; !(p >> 52); ea--) p <<= 1;
    if (eb) q |= m + 1; else for (eb = 1; !(q >> 52); eb--) q <<= 1;
    for (;; ea--) { if (p >= q) p -= q; if (ea == eb) break; p <<= 1; }
    if (!p) { a.u = s; return a.d; }
    while (!(p >> 52)) p <<= 1, ea--;
    a.u = s | (ea > 0 ? (uint64_t)ea << 52 | (p & m) : p >> (1 - ea));
    return a.d;
}
float fmodf(float x, float y) { return (float)fmod(x, y); }
#ifdef __powerpc__
/* A alloc pronta do Rust cita estas duas, mas um pânico aqui sempre encerra: nunca há desenrolar de pilha. */
void _Unwind_Resume(void *e) { (void)e; __builtin_trap(); }
void rust_eh_personality(void) { __builtin_trap(); }
#endif
