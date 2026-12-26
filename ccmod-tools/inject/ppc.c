/* Interpretador do subconjunto PowerPC do Xenon usado pelo jogo: inteiros de 64 bits, enderecos de 32,
   ponto flutuante escalar. Sem VMX (a execucao para e avisa). */
#include <stdint.h>
#include <string.h>
#include <math.h>
#include <stdlib.h>
typedef uint64_t u64; typedef int64_t i64; typedef uint32_t u32; typedef int32_t i32;
typedef struct { u64 r[32]; double f[32]; u32 pc, lr, ctr; u32 cr; u32 ca, so, ov; u64 steps; u32 fault, resv; u32 hist[64]; u32 hp; } Cpu;
#define PG 16
static unsigned char *page[65536]; static unsigned char stop[65536/1][1]; static unsigned char *mark[65536];
void ppc_map(u32 a, u32 n) { for (u64 p = a >> PG; p <= ((u64)a + n - 1) >> PG; p++) if (!page[p]) page[p] = calloc(1, 65536 + 16); }
void ppc_reset(void) { for (int i = 0; i < 65536; i++) { free(page[i]); page[i] = 0; free(mark[i]); mark[i] = 0; } }
int ppc_write(u32 a, const void *d, u32 n) { const unsigned char *s = d; while (n) { u32 o = a & 65535, k = 65536 - o < n ? 65536 - o : n; if (!page[a >> PG]) return 1; memcpy(page[a >> PG] + o, s, k); a += k; s += k; n -= k; } return 0; }
int ppc_read(u32 a, void *d, u32 n) { unsigned char *s = d; while (n) { u32 o = a & 65535, k = 65536 - o < n ? 65536 - o : n; if (!page[a >> PG]) return 1; memcpy(s, page[a >> PG] + o, k); a += k; s += k; n -= k; } return 0; }
void ppc_mark(u32 a, int v) { if (!mark[a >> PG]) mark[a >> PG] = calloc(1, 16384); mark[a >> PG][(a & 65535) >> 2] = v; }
static u32 badaddr; static int bad;
static u64 ld(u32 a, int n) { u32 o = a & 65535; unsigned char *p = page[a >> PG]; u64 v = 0; if (!p || a < 0x10000) { bad = 1; badaddr = a; return 0; } if (o + n > 65536) { for (int i = 0; i < n; i++) v = v << 8 | ld(a + i, 1); return v; } p += o; for (int i = 0; i < n; i++) v = v << 8 | p[i]; return v; }
static void st(u32 a, u64 v, int n) { u32 o = a & 65535; unsigned char *p = page[a >> PG]; if (!p || a < 0x10000) { bad = 1; badaddr = a; return; } if (o + n > 65536) { for (int i = 0; i < n; i++) st(a + i, v >> 8 * (n - 1 - i), 1); return; } p += o; for (int i = n - 1; i >= 0; i--) { p[i] = v; v >>= 8; } }
static double tod(u64 v) { double d; memcpy(&d, &v, 8); return d; } static u64 fromd(double d) { u64 v; memcpy(&v, &d, 8); return v; }
static float tof(u32 v) { float d; memcpy(&d, &v, 4); return d; } static u32 fromf(float d) { u32 v; memcpy(&v, &d, 4); return v; }
static void crf(Cpu *c, int f, u32 v) { int s = 28 - 4 * f; c->cr = (c->cr & ~(15u << s)) | v << s; }
static void cmps(Cpu *c, int f, i64 a, i64 b) { crf(c, f, (a < b ? 8 : a > b ? 4 : 2) | c->so); }
static void cmpu(Cpu *c, int f, u64 a, u64 b) { crf(c, f, (a < b ? 8 : a > b ? 4 : 2) | c->so); }
static u64 mask(int b, int e) { u64 m = b <= e ? (~0ull >> b) & (~0ull << (63 - e)) : ~((~0ull >> (e + 1)) & (e + 1 > b - 1 ? 0 : ~0ull << (63 - (b - 1)))); if (b == e + 1) return ~0ull; return m; }
static u32 rotl(u32 v, int n) { return n ? v << n | v >> (32 - n) : v; } static u64 rotl64(u64 v, int n) { return n ? v << n | v >> (64 - n) : v; }
static u64 rlw(u32 v, int sh, int mb, int me) { u64 r = rotl(v, sh); r |= r << 32; return r & mask(mb + 32, me + 32); }
u32 ppc_badaddr(void) { return badaddr; }
/* devolve: 0 limite de passos, 1 chegou em endereco marcado, 2 acesso invalido, 3 instrucao desconhecida, 4 trap */
int ppc_run(Cpu *c, u64 max, int skip) {
    u64 *r = c->r; double *f = c->f; bad = 0;
    for (;; ) {
        u32 pc = c->pc; if (!max--) return 0; if (!skip && mark[pc >> PG] && mark[pc >> PG][(pc & 65535) >> 2]) return 1; skip = 0;
        u32 w = ld(pc, 4); if (bad) return 2; c->steps++; u32 op = w >> 26, D = w >> 21 & 31, A = w >> 16 & 31, B = w >> 11 & 31, C = w >> 6 & 31, rc = w & 1; i64 si = (int16_t)w; u64 ui = w & 0xffff; u32 np = pc + 4; u32 ea; u64 v;
#define RA0 (A ? r[A] : 0)
#define CR0(x) if (rc) cmps(c, 0, (i64)(x), 0)
        switch (op) {
        case 2: case 3: { i64 x = op == 3 ? (i32)r[A] : (i64)r[A]; u64 ux = op == 3 ? (u32)r[A] : r[A], uy = op == 3 ? (u32)si : (u64)si; if ((D & 16 && x < si) || (D & 8 && x > si) || (D & 4 && x == si) || (D & 2 && ux < uy) || (D & 1 && ux > uy)) return 4; break; }
        case 7: r[D] = r[A] * si; break;
        case 8: v = ~r[A] + (u64)si + 1; c->ca = (u64)si >= r[A]; r[D] = v; break;
        case 10: if (D & 1) cmpu(c, D >> 2, r[A], ui); else cmpu(c, D >> 2, (u32)r[A], ui); break;
        case 11: if (D & 1) cmps(c, D >> 2, r[A], si); else cmps(c, D >> 2, (i32)r[A], si); break;
        case 12: case 13: v = r[A] + si; c->ca = v < r[A]; r[D] = v; if (op == 13) cmps(c, 0, v, 0); break;
        case 14: r[D] = RA0 + si; break; case 15: r[D] = RA0 + (u64)(si << 16); break;
        case 16: case 19: {
            u32 xo = w >> 1 & 1023; if (op == 19 && xo != 16 && xo != 528) {
                if (xo == 150) break; if (xo == 0) { crf(c, D >> 2, c->cr >> (28 - 4 * (A >> 2)) & 15); break; }
                u32 a = c->cr >> (31 - A) & 1, b = c->cr >> (31 - B) & 1, z; switch (xo) { case 33: z = !(a | b); break; case 129: z = a & !b; break; case 193: z = a ^ b; break; case 225: z = !(a & b); break; case 257: z = a & b; break; case 289: z = a == b; break; case 417: z = a | !b; break; case 449: z = a | b; break; default: return 3; }
                c->cr = (c->cr & ~(1u << (31 - D))) | (z & 1) << (31 - D); break; }
            u32 tgt = op == 16 ? (w & 2 ? 0 : pc) + (i32)(int16_t)(w & 0xfffc) : xo == 16 ? c->lr & ~3u : c->ctr & ~3u; int ok = 1;
            if (!(D & 4)) { c->ctr--; ok = (c->ctr != 0) ^ (D >> 1 & 1); } if (!(D & 16)) ok &= (c->cr >> (31 - A) & 1) == (D >> 3 & 1);
            if (w & 1) c->lr = pc + 4; if (ok) { np = tgt; if (op == 19) c->hist[c->hp++ & 63] = pc; } break; }
        case 18: { i32 li = (i32)(w << 6) >> 6 & ~3; if (w & 1) { c->lr = pc + 4; c->hist[c->hp++ & 63] = pc; } np = (w & 2 ? 0 : pc) + li; break; }
        case 20: v = mask((w >> 6 & 31) + 32, (w >> 1 & 31) + 32); { u64 t = rotl(r[D], B); t |= t << 32; r[A] = (t & v) | (r[A] & ~v); } CR0(r[A]); break;
        case 21: r[A] = rlw(r[D], B, C, w >> 1 & 31); CR0(r[A]); break; case 23: r[A] = rlw(r[D], r[B] & 31, C, w >> 1 & 31); CR0(r[A]); break;
        case 24: r[A] = r[D] | ui; break; case 25: r[A] = r[D] | ui << 16; break; case 26: r[A] = r[D] ^ ui; break; case 27: r[A] = r[D] ^ ui << 16; break;
        case 28: r[A] = r[D] & ui; cmps(c, 0, r[A], 0); break; case 29: r[A] = r[D] & ui << 16; cmps(c, 0, r[A], 0); break;
        case 30: { int sh = B | (w >> 1 & 1) << 5, mb = C | (w & 32); u32 xo = w >> 2 & 7; u64 t; if (xo < 4) { t = rotl64(r[D], sh); if (xo == 0) r[A] = t & mask(mb, 63); else if (xo == 1) r[A] = t & mask(0, mb); else if (xo == 2) r[A] = t & mask(mb, 63 - sh); else { u64 m = mask(mb, 63 - sh); r[A] = (t & m) | (r[A] & ~m); } } else { t = rotl64(r[D], r[B] & 63); r[A] = t & (w >> 1 & 1 ? mask(0, mb) : mask(mb, 63)); } CR0(r[A]); break; }
        case 32: case 33: ea = RA0 + si; r[D] = ld(ea, 4); if (op & 1) r[A] = ea; break; case 34: case 35: ea = RA0 + si; r[D] = ld(ea, 1); if (op & 1) r[A] = ea; break;
        case 36: case 37: ea = RA0 + si; st(ea, r[D], 4); if (op & 1) r[A] = ea; break; case 38: case 39: ea = RA0 + si; st(ea, r[D], 1); if (op & 1) r[A] = ea; break;
        case 40: case 41: ea = RA0 + si; r[D] = ld(ea, 2); if (op & 1) r[A] = ea; break; case 42: case 43: ea = RA0 + si; r[D] = (i64)(int16_t)ld(ea, 2); if (op & 1) r[A] = ea; break;
        case 44: case 45: ea = RA0 + si; st(ea, r[D], 2); if (op & 1) r[A] = ea; break;
        case 46: ea = RA0 + si; for (u32 i = D; i < 32; i++, ea += 4) r[i] = ld(ea, 4); break; case 47: ea = RA0 + si; for (u32 i = D; i < 32; i++, ea += 4) st(ea, r[i], 4); break;
        case 48: case 49: ea = RA0 + si; f[D] = tof(ld(ea, 4)); if (op & 1) r[A] = ea; break; case 50: case 51: ea = RA0 + si; f[D] = tod(ld(ea, 8)); if (op & 1) r[A] = ea; break;
        case 52: case 53: ea = RA0 + si; st(ea, fromf((float)f[D]), 4); if (op & 1) r[A] = ea; break; case 54: case 55: ea = RA0 + si; st(ea, fromd(f[D]), 8); if (op & 1) r[A] = ea; break;
        case 58: ea = RA0 + (si & ~3); if ((w & 3) == 2) r[D] = (i64)(i32)ld(ea, 4); else r[D] = ld(ea, 8); if ((w & 3) == 1) r[A] = ea; break;
        case 62: ea = RA0 + (si & ~3); st(ea, r[D], 8); if (w & 1) r[A] = ea; break;
        case 31: { u32 xo = w >> 1 & 1023; u64 a = r[A], b = r[B], s = r[D]; ea = (u32)(RA0 + b);
            switch (xo) {
            case 0: if (D & 1) cmps(c, D >> 2, a, b); else cmps(c, D >> 2, (i32)a, (i32)b); break; case 32: if (D & 1) cmpu(c, D >> 2, a, b); else cmpu(c, D >> 2, (u32)a, (u32)b); break;
            case 4: case 68: { i64 x = xo == 4 ? (i32)a : (i64)a, y = xo == 4 ? (i32)b : (i64)b; u64 ux = xo == 4 ? (u32)a : a, uy = xo == 4 ? (u32)b : b; if ((D & 16 && x < y) || (D & 8 && x > y) || (D & 4 && x == y) || (D & 2 && ux < uy) || (D & 1 && ux > uy)) return 4; break; }
            case 266: case 778: r[D] = a + b; CR0(r[D]); break; case 10: r[D] = a + b; c->ca = r[D] < a; CR0(r[D]); break; case 138: v = a + b; { u32 k = v < a; v += c->ca; c->ca = k | (v < c->ca); } r[D] = v; CR0(v); break;
            case 202: v = a + c->ca; c->ca = v < a; r[D] = v; CR0(v); break; case 234: v = a + c->ca - 1; c->ca = !(a == 0 && !c->ca); r[D] = v; CR0(v); break;
            case 40: r[D] = b - a; CR0(r[D]); break; case 8: r[D] = b - a; c->ca = b >= a; CR0(r[D]); break; case 136: v = ~a + b + c->ca; c->ca = c->ca ? b >= a : b > a; r[D] = v; CR0(v); break; case 200: v = ~a + c->ca; c->ca = v < c->ca || (c->ca && a == 0); r[D] = v; CR0(v); break; case 232: v = ~a + c->ca - 1; c->ca = !(~a == 0 && !c->ca); r[D] = v; CR0(v); break;
            case 104: r[D] = -a; CR0(r[D]); break; case 235: r[D] = (i64)(i32)a * (i32)b; CR0(r[D]); break; case 233: r[D] = a * b; CR0(r[D]); break;
            case 75: r[D] = (u64)((i64)(i32)a * (i32)b >> 32); CR0(r[D]); break; case 11: r[D] = (u64)(u32)a * (u32)b >> 32; CR0(r[D]); break; case 73: r[D] = (u64)((__int128)(i64)a * (i64)b >> 64); CR0(r[D]); break; case 9: r[D] = (u64)((unsigned __int128)a * b >> 64); CR0(r[D]); break;
            case 491: r[D] = (i32)b == 0 || ((i32)a == INT32_MIN && (i32)b == -1) ? 0 : (u64)(u32)((i32)a / (i32)b); if (rc) cmps(c, 0, (i32)r[D], 0); break; case 459: r[D] = (u32)b ? (u32)a / (u32)b : 0; CR0(r[D]); break; case 489: r[D] = !b || (a == 1ull << 63 && b == ~0ull) ? 0 : (u64)((i64)a / (i64)b); CR0(r[D]); break; case 457: r[D] = b ? a / b : 0; CR0(r[D]); break;
            case 28: r[A] = s & b; CR0(r[A]); break; case 60: r[A] = s & ~b; CR0(r[A]); break; case 444: r[A] = s | b; CR0(r[A]); break; case 412: r[A] = s | ~b; CR0(r[A]); break; case 316: r[A] = s ^ b; CR0(r[A]); break; case 124: r[A] = ~(s | b); CR0(r[A]); break; case 476: r[A] = ~(s & b); CR0(r[A]); break; case 284: r[A] = ~(s ^ b); CR0(r[A]); break;
            case 954: r[A] = (i64)(int8_t)s; CR0(r[A]); break; case 922: r[A] = (i64)(int16_t)s; CR0(r[A]); break; case 986: r[A] = (i64)(i32)s; CR0(r[A]); break; case 26: r[A] = (u32)s ? __builtin_clz((u32)s) : 32; CR0(r[A]); break; case 58: r[A] = s ? __builtin_clzll(s) : 64; CR0(r[A]); break;
            case 24: r[A] = b & 32 ? 0 : (u32)s << (b & 31); CR0(r[A]); break; case 536: r[A] = b & 32 ? 0 : (u32)s >> (b & 31); CR0(r[A]); break; case 27: r[A] = b & 64 ? 0 : s << (b & 63); CR0(r[A]); break; case 539: r[A] = b & 64 ? 0 : s >> (b & 63); CR0(r[A]); break;
            case 792: case 824: { int n = xo == 824 ? (int)B : (int)(b & 63); i32 x = s; if (n > 31) { r[A] = (i64)(x >> 31); c->ca = x < 0; } else { r[A] = (i64)(x >> n); c->ca = x < 0 && (x & ((1u << n) - 1)); } CR0(r[A]); break; }
            case 794: { int n = b & 127; i64 x = s; if (n > 63) { r[A] = x >> 63; c->ca = x < 0; } else { r[A] = x >> n; c->ca = x < 0 && (x & ((1ull << n) - 1)); } CR0(r[A]); break; } case 826: case 827: { int n = B | (w >> 1 & 1) << 5; i64 x = s; r[A] = x >> n; c->ca = x < 0 && n && (x & ((1ull << n) - 1)); CR0(r[A]); break; }
            case 23: case 55: r[D] = ld(ea, 4); if (xo == 55) r[A] = ea; break; case 87: case 119: r[D] = ld(ea, 1); if (xo == 119) r[A] = ea; break; case 279: case 311: r[D] = ld(ea, 2); if (xo == 311) r[A] = ea; break; case 343: case 375: r[D] = (i64)(int16_t)ld(ea, 2); if (xo == 375) r[A] = ea; break; case 341: case 373: r[D] = (i64)(i32)ld(ea, 4); if (xo == 373) r[A] = ea; break; case 21: case 53: r[D] = ld(ea, 8); if (xo == 53) r[A] = ea; break;
            case 151: case 183: st(ea, s, 4); if (xo == 183) r[A] = ea; break; case 215: case 247: st(ea, s, 1); if (xo == 247) r[A] = ea; break; case 407: case 439: st(ea, s, 2); if (xo == 439) r[A] = ea; break; case 149: case 181: st(ea, s, 8); if (xo == 181) r[A] = ea; break;
            case 535: case 567: f[D] = tof(ld(ea, 4)); if (xo == 567) r[A] = ea; break; case 599: case 631: f[D] = tod(ld(ea, 8)); if (xo == 631) r[A] = ea; break; case 663: case 695: st(ea, fromf((float)f[D]), 4); if (xo == 695) r[A] = ea; break; case 727: case 759: st(ea, fromd(f[D]), 8); if (xo == 759) r[A] = ea; break; case 983: st(ea, (u32)fromd(f[D]), 4); break;
            case 534: r[D] = __builtin_bswap32(ld(ea, 4)); break; case 662: st(ea, __builtin_bswap32(s), 4); break; case 790: r[D] = __builtin_bswap16(ld(ea, 2)); break; case 918: st(ea, __builtin_bswap16(s), 2); break;
            case 20: r[D] = ld(ea, 4); c->resv = 1; break; case 84: r[D] = ld(ea, 8); c->resv = 1; break; case 150: st(ea, s, 4); crf(c, 0, 2); break; case 214: st(ea, s, 8); crf(c, 0, 2); break;
            case 339: { u32 n = A | B << 5; r[D] = n == 8 ? c->lr : n == 9 ? c->ctr : n == 1 ? c->ca << 29 : n == 268 ? c->steps : 0; break; } case 467: { u32 n = A | B << 5; if (n == 8) c->lr = s; else if (n == 9) c->ctr = s; else if (n == 1) c->ca = s >> 29 & 1; break; } case 371: r[D] = c->steps; break;
            case 19: r[D] = c->cr; break; case 144: { u32 m = w >> 12 & 255, k = 0; for (int i = 0; i < 8; i++) if (m >> i & 1) k |= 15u << 4 * i; c->cr = (c->cr & ~k) | (s & k); break; }
            case 86: case 54: case 246: case 278: case 598: case 854: case 982: case 470: case 83: case 178: case 146: if (xo == 83) r[D] = 0x8000; break;
            case 1014: ea &= w >> 21 & 1 ? ~127u : ~31u; for (int i = 0; i < (w >> 21 & 1 ? 128 : 32); i += 8) st(ea + i, 0, 8); break;
            default: return 3; } break; }
        case 59: case 63: { u32 xo = w >> 1 & 31; double a = f[A], b = f[B], d = f[C], z;
            if (op == 63 && (xo & 31) != 18 && !(xo >= 20)) { u32 x = w >> 1 & 1023; switch (x) {
                case 0: case 32: crf(c, D >> 2, a != a || b != b ? 1 : a < b ? 8 : a > b ? 4 : 2); break; case 72: f[D] = b; break; case 40: f[D] = -b; break; case 264: f[D] = fabs(b); break; case 136: f[D] = -fabs(b); break; case 12: f[D] = (float)b; break;
                case 14: case 15: { double y = x == 15 ? trunc(b) : nearbyint(b); i32 k = y != y ? INT32_MIN : y > 2147483647. ? INT32_MAX : y < -2147483648. ? INT32_MIN : (i32)y; f[D] = tod(0xfff8000000000000ull | (u32)k); break; }
                case 814: case 815: { double y = x == 815 ? trunc(b) : nearbyint(b); i64 k = y != y ? INT64_MIN : y >= 9223372036854775807. ? INT64_MAX : y <= -9223372036854775808. ? INT64_MIN : (i64)y; f[D] = tod((u64)k); break; } case 846: f[D] = (double)(i64)fromd(b); break;
                case 583: f[D] = tod(0); break; case 711: case 70: case 38: case 134: break; default: return 3; } break; }
            switch (xo) { case 18: z = a / b; break; case 20: z = a - b; break; case 21: z = a + b; break; case 22: z = sqrt(b); break; case 23: f[D] = a >= 0 ? d : b; goto nx; case 24: z = 1 / b; break; case 25: z = a * d; break; case 26: z = 1 / sqrt(b); break; case 28: z = fma(a, d, -b); break; case 29: z = fma(a, d, b); break; case 30: z = -fma(a, d, -b); break; case 31: z = -fma(a, d, b); break; default: return 3; }
            f[D] = op == 59 ? (float)z : z; nx: break; }
        default: return 3; }
        if (bad) return 2; c->pc = np;
    }
}
