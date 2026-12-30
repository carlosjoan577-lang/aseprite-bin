/* Núcleo da UMR: módulos, classes, exceções, textos e caixas. Sem stdio e sem biblioteca do sistema. */
#include "interno.h"
UmrPlataforma umr_p;
const UmrModulo *umr_mod[MAXMOD];
uint32_t umr_nmod;
Cls *umr_espelhos;
Obj *mrt_exc;
Cls mrt_K_obj = {.name = "java/lang/Object", .size = sizeof(Obj), .st = 1};
#define A(t) Cls mrt_K_arr##t = {.name = "[" #t, .super = &mrt_K_obj, .st = 1};
A(A) A(Z) A(B) A(C) A(S) A(I) A(J) A(F) A(D)
/* exceções da própria runtime, com a hierarquia de Java */
#define E(n, j, s) static Cls n = {.name = "java/lang/" j, .super = &s, .size = sizeof(Obj), .st = 1};
E(K_throwable, "Throwable", mrt_K_obj) E(K_exception, "Exception", K_throwable) E(K_runtime, "RuntimeException", K_exception)
E(K_npe, "NullPointerException", K_runtime) E(K_cce, "ClassCastException", K_runtime) E(K_ari, "ArithmeticException", K_runtime)
E(K_iob, "IndexOutOfBoundsException", K_runtime) E(K_idx, "ArrayIndexOutOfBoundsException", K_iob) E(K_neg, "NegativeArraySizeException", K_runtime)
E(K_error, "Error", K_throwable) E(K_vme, "VirtualMachineError", K_error) E(K_oom, "OutOfMemoryError", K_vme)
E(K_box, "Number", mrt_K_obj) E(K_string, "String", mrt_K_obj)
Obj umr_oom = {&K_oom}; /* fora do heap: precisa existir quando ele acaba */

static void fatal(const char *a, const char *b) {
    char m[256]; size_t n = strlen(a), k = strlen(b);
    if (n > 120) n = 120;
    if (k > 120) k = 120;
    memcpy(m, a, n); memcpy(m + n, b, k); m[n + k] = 0;
    umr_p.fatal(umr_p.ctx, m);
    for (;;) {}
}
int umr_inicia(const UmrPlataforma *p, const UmrConfig *c) { umr_p = *p; umr_nmod = 0; mrt_exc = 0; return umr_heap_inicia(c->heap_bytes); }
int umr_registra_modulo(const UmrModulo *m) {
    if (m->abi != UMR_ABI) return 1;
    if (umr_nmod == MAXMOD) return 2;
    umr_mod[umr_nmod++] = m;
    return 0;
}
const char *umr_excecao(void) { return mrt_exc ? mrt_exc->cls->name : 0; }
void umr_limpa_excecao(void) { mrt_exc = 0; }

Obj *mrt_new(Cls *k) { return umr_aloca(k, k->size); }
Obj *mrt_newarr(Cls *k, int32_t n, int e) {
    uint32_t z = e ? (uint32_t)e : (uint32_t)sizeof(Obj *);
    if (n < 0) { mrt_exc = mrt_new(&K_neg); return 0; }
    if ((uint32_t)n > 0x40000000u / z) { mrt_exc = &umr_oom; return 0; }
    Arr *a = (Arr *)umr_aloca(k, (uint32_t)offsetof(Arr, data) + (uint32_t)n * z);
    if (a) a->len = n;
    return (Obj *)a;
}
Obj *mrt_multi(int d, const int32_t *n, char t) {
    static Cls *const K[] = {['A'] = &mrt_K_arrA, ['Z'] = &mrt_K_arrZ, ['B'] = &mrt_K_arrB, ['C'] = &mrt_K_arrC, ['S'] = &mrt_K_arrS, ['I'] = &mrt_K_arrI, ['J'] = &mrt_K_arrJ, ['F'] = &mrt_K_arrF, ['D'] = &mrt_K_arrD};
    static const uint8_t sz[128] = {['Z'] = 1, ['B'] = 1, ['C'] = 2, ['S'] = 2, ['I'] = 4, ['F'] = 4, ['J'] = 8, ['D'] = 8};
    if (d == 1) return mrt_newarr(K[(int)t], *n, sz[(int)t]);
    Obj *a = mrt_newarr(&mrt_K_arrA, *n, 0);
    for (int i = 0; a && i < *n; i++) {
        Obj *x = mrt_multi(d - 1, n + 1, t);
        if (!x) return 0;
        MRT_SETREF(MARR(a, Obj *)[i], x);
    }
    return a;
}
void mrt_init(Cls *k) {
    if (k->st) return;
    k->st = 1;
    if (k->super) mrt_init(k->super);
    if (k->clinit && !mrt_exc) k->clinit();
}
static int sub(const Cls *a, const Cls *b) {
    for (; a; a = a->super) {
        if (a == b || !strcmp(a->name, b->name)) return 1;
        for (int i = 0; i < a->nif; i++) if (sub(a->ifaces[i], b)) return 1;
        if (!a->super && !strcmp(b->name, "java/lang/Object")) return 1;
    }
    return 0;
}
int mrt_is(const Obj *o, const Cls *k) { return o && sub(o->cls, k); }
static void *look(const Cls *k, uint32_t s) {
    for (; k; k = k->super) {
        for (int i = 0; i < k->nit; i++) if (k->it[i].sel == s) return k->it[i].fn;
        for (int i = 0; i < k->nif; i++) { void *f = look(k->ifaces[i], s); if (f) return f; }
    }
    return 0;
}
void *mrt_itf(const Cls *k, uint32_t s) {
    static struct { const Cls *k; uint32_t s; void *f; } cache[256]; /* por thread quando houver threads */
    unsigned h = (unsigned)((uintptr_t)k >> 4 ^ s) & 255;
    if (cache[h].k == k && cache[h].s == s) return cache[h].f;
    void *f = look(k, s);
    if (!f) fatal("AbstractMethodError em ", k->name);
    cache[h].k = k; cache[h].s = s; cache[h].f = f;
    return f;
}
static void lanca(Cls *k) { Obj *o = mrt_new(k); if (o) mrt_exc = o; }
void mrt_npe(void) { lanca(&K_npe); }
void mrt_cce(void) { lanca(&K_cce); }
void mrt_div0(void) { lanca(&K_ari); }
void mrt_aioobe(int32_t i) { (void)i; lanca(&K_idx); }
void mrt_unsup(const char *n) { fatal("metodo sem suporte: ", n); }
void mrt_mon(Obj *o, int e) { (void)o; (void)e; } /* uma só thread Java nesta versão */

/* String provisória: bytes UTF-8 */
typedef struct { Obj h; int32_t n; char s[1]; } Str;
static Str *str(int32_t n) { Str *o = (Str *)umr_aloca(&K_string, (uint32_t)sizeof(Str) + (uint32_t)n); if (o) o->n = n; return o; }
Obj *mrt_mkstr(const char *s, int32_t n) { Str *o = str(n); if (o) memcpy(o->s, s, (uint32_t)n); return (Obj *)o; }
const char *mrt_cstr(Obj *o) { return ((Str *)o)->s; }
Obj *mrt_str(const UmrModulo *m, uint32_t i) {
    if (!m->textos_obj[i]) MRT_SETREF(m->textos_obj[i], mrt_mkstr(m->textos[i].s, m->textos[i].n));
    return m->textos_obj[i];
}
Obj *mrt_class(Cls *k) {
    if (!k->espelho && (k->espelho = mrt_mkstr(k->name, (int32_t)strlen(k->name)))) { k->prox = umr_espelhos; umr_espelhos = k; }
    return k->espelho;
}
static int dec(char *b, int64_t v) {
    char t[20]; int n = 0, k = 0; uint64_t u = v < 0 ? 0 - (uint64_t)v : (uint64_t)v;
    do t[n++] = (char)('0' + u % 10); while (u /= 10);
    if (v < 0) b[k++] = '-';
    while (n) b[k++] = t[--n];
    return k;
}
static int valor(char y, const MVal *v, char *b, const char **s) {
    *s = b;
    switch (y) {
    case 'L': if (v->A) { *s = mrt_cstr(v->A); return ((Str *)v->A)->n; } *s = "null"; return 4;
    case 'J': return dec(b, v->J);
    case 'I': case 'S': case 'B': return dec(b, v->I);
    case 'Z': *s = v->I ? "true" : "false"; return v->I ? 4 : 5;
    case 'C': {
        uint32_t c = (uint16_t)v->I; /* par substituto não é recomposto */
        if (c < 0x80) { b[0] = (char)c; return 1; }
        if (c < 0x800) { b[0] = (char)(0xC0 | c >> 6); b[1] = (char)(0x80 | (c & 63)); return 2; }
        b[0] = (char)(0xE0 | c >> 12); b[1] = (char)(0x80 | (c >> 6 & 63)); b[2] = (char)(0x80 | (c & 63)); return 3;
    }
    }
    mrt_unsup("concatenar float ou double"); /* o texto de Java exige algoritmo próprio */
    return 0;
}
Obj *mrt_concat(const char *r, int n, const char *t, const MVal *v) {
    char b[24]; const char *s; int64_t z = 0; int k = 0;
    for (int i = 0; i < n; i++) if (r[i] != 1) z++; else { z += valor(t[k], v + k, b, &s); k++; }
    if (z > 0x3FFFFFFF) { mrt_exc = &umr_oom; return 0; }
    Str *o = str((int32_t)z);
    if (!o) return 0;
    char *p = o->s; k = 0;
    for (int i = 0; i < n; i++) if (r[i] != 1) *p++ = r[i]; else { int m = valor(t[k], v + k, b, &s); memcpy(p, s, (size_t)m); p += m; k++; }
    return &o->h;
}
typedef struct { Obj h; MVal v; } Box;
#define BOX(t, c, f) Obj *mrt_box##t(c x) { Box *o = (Box *)umr_aloca(&K_box, sizeof *o); if (o) o->v.f = x; return (Obj *)o; } \
    c mrt_unbox##t(Obj *o) { if (!o) { mrt_npe(); return 0; } return ((Box *)o)->v.f; }
BOX(I, int32_t, I) BOX(Z, int32_t, I) BOX(B, int32_t, I) BOX(C, int32_t, I) BOX(S, int32_t, I) BOX(J, int64_t, J) BOX(F, float, F) BOX(D, double, D)
