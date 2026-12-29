/* Runtime de prova: alocação por arena fixa, sem coletor de lixo e sem threads. */
#include "mrt.h"
#include <stdio.h>
#include <stdlib.h>
extern const MStr mrt_strs[];
#define ARENA (24u << 20)
static uint8_t *arena;
static uint32_t used;
uint32_t mrt_used(void) { return used; }
void mrt_reset(uint32_t to) { memset(arena + to, 0, used - to); used = to; }

Obj *mrt_exc;
Cls mrt_K_obj = {.name = "java/lang/Object", .size = sizeof(Obj), .st = 1};
#define A(t) Cls mrt_K_arr##t = {.name = "[" #t, .super = &mrt_K_obj, .st = 1};
A(A) A(Z) A(B) A(C) A(S) A(I) A(J) A(F) A(D)
#define E(n, j) Cls n = {.name = j, .super = &mrt_K_obj, .size = sizeof(Obj), .st = 1};
E(mrt_K_npe, "java/lang/NullPointerException") E(mrt_K_cce, "java/lang/ClassCastException") E(mrt_K_ari, "java/lang/ArithmeticException")
E(mrt_K_idx, "java/lang/ArrayIndexOutOfBoundsException") E(mrt_K_box, "caixa") E(mrt_K_string, "java/lang/String")

static void *grab(uint32_t n) {
    n = (n + 7) & ~7u;
    if (!arena) arena = calloc(1, ARENA);
    if (n > ARENA - used) { fputs("arena esgotada\n", stderr); exit(3); }
    used += n;
    return arena + used - n;
}
Obj *mrt_new(Cls *k) { Obj *o = grab(k->size); o->cls = k; return o; }
Obj *mrt_newarr(Cls *k, int32_t n, int e) {
    if (n < 0) { mrt_exc = mrt_new(&mrt_K_idx); return 0; }
    Arr *a = grab(offsetof(Arr, data) + (uint32_t)n * (e ? (uint32_t)e : sizeof(Obj *)));
    a->h.cls = k; a->len = n;
    return &a->h;
}
Obj *mrt_multi(int d, const int32_t *n, char t) {
    static Cls *const K[] = {['A'] = &mrt_K_arrA, ['Z'] = &mrt_K_arrZ, ['B'] = &mrt_K_arrB, ['C'] = &mrt_K_arrC, ['S'] = &mrt_K_arrS, ['I'] = &mrt_K_arrI, ['J'] = &mrt_K_arrJ, ['F'] = &mrt_K_arrF, ['D'] = &mrt_K_arrD};
    static const uint8_t sz[128] = {['Z'] = 1, ['B'] = 1, ['C'] = 2, ['S'] = 2, ['I'] = 4, ['F'] = 4, ['J'] = 8, ['D'] = 8};
    if (d == 1) return mrt_newarr(K[(int)t], *n, sz[(int)t]);
    Obj *a = mrt_newarr(&mrt_K_arrA, *n, 0);
    for (int i = 0; a && i < *n; i++) MARR(a, Obj *)[i] = mrt_multi(d - 1, n + 1, t);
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
/* exceções do próprio runtime também são RuntimeException, Exception e Throwable */
int mrt_is(const Obj *o, const Cls *k) {
    if (!o) return 0;
    if (sub(o->cls, k)) return 1;
    int rt = o->cls == &mrt_K_npe || o->cls == &mrt_K_cce || o->cls == &mrt_K_ari || o->cls == &mrt_K_idx;
    return rt && (!strcmp(k->name, "java/lang/RuntimeException") || !strcmp(k->name, "java/lang/Exception") || !strcmp(k->name, "java/lang/Throwable"));
}
static void *look(const Cls *k, uint32_t s) {
    for (; k; k = k->super) {
        for (int i = 0; i < k->nit; i++) if (k->it[i].sel == s) return k->it[i].fn;
        for (int i = 0; i < k->nif; i++) { void *f = look(k->ifaces[i], s); if (f) return f; }
    }
    return 0;
}
void *mrt_itf(const Cls *k, uint32_t s) {
    static struct { const Cls *k; uint32_t s; void *f; } cache[256];
    unsigned h = (unsigned)((uintptr_t)k >> 4 ^ s * 31) & 255;
    if (cache[h].k == k && cache[h].s == s) return cache[h].f;
    void *f = look(k, s);
    if (!f) { fprintf(stderr, "AbstractMethodError %s %u\n", k->name, s); exit(4); }
    cache[h].k = k; cache[h].s = s; cache[h].f = f;
    return f;
}
void mrt_npe(void) { mrt_exc = mrt_new(&mrt_K_npe); }
void mrt_cce(void) { mrt_exc = mrt_new(&mrt_K_cce); }
void mrt_div0(void) { mrt_exc = mrt_new(&mrt_K_ari); }
void mrt_aioobe(int32_t i) { (void)i; mrt_exc = mrt_new(&mrt_K_idx); }
void mrt_unsup(const char *n) { fprintf(stderr, "metodo sem suporte: %s\n", n); exit(5); }
void mrt_mon(Obj *o, int e) { (void)o; (void)e; }

/* String de prova: bytes UTF-8 */
typedef struct { Obj h; int32_t n; char s[1]; } Str;
Obj *mrt_mkstr(const char *s, int32_t n) { Str *o = grab(sizeof *o + (uint32_t)n); o->h.cls = &mrt_K_string; o->n = n; memcpy(o->s, s, (uint32_t)n); return &o->h; }
const char *mrt_cstr(Obj *o) { return ((Str *)o)->s; }
Obj *mrt_str(int i) { return mrt_mkstr(mrt_strs[i].s, mrt_strs[i].n); }
Obj *mrt_class(Cls *k) { return mrt_mkstr(k->name, (int32_t)strlen(k->name)); }
Obj *mrt_concat(const char *r, int n, const char *t, const MVal *v) {
    char b[512]; int k = 0;
    for (int i = 0; i < n && k < 480; i++) {
        if (r[i] != 1) { b[k++] = r[i]; continue; }
        char y = *t++;
        if (y == 'L' && v->A) k += snprintf(b + k, sizeof b - (size_t)k, "%s", mrt_cstr(v->A));
        else if (y == 'J') k += snprintf(b + k, sizeof b - (size_t)k, "%lld", (long long)v->J);
        else if (y == 'C') b[k++] = (char)v->I;
        else if (y == 'Z') k += snprintf(b + k, sizeof b - (size_t)k, v->I ? "true" : "false");
        else if (y == 'I' || y == 'S' || y == 'B') k += snprintf(b + k, sizeof b - (size_t)k, "%d", (int)v->I);
        else mrt_unsup("concat de ponto flutuante"); /* o formato de Java exige algoritmo próprio */
        v++;
    }
    return mrt_mkstr(b, k);
}
typedef struct { Obj h; MVal v; } Box;
#define BOX(t, c, f) Obj *mrt_box##t(c x) { Box *o = grab(sizeof *o); o->h.cls = &mrt_K_box; o->v.f = x; return &o->h; } \
    c mrt_unbox##t(Obj *o) { if (!o) { mrt_npe(); return 0; } return ((Box *)o)->v.f; }
BOX(I, int32_t, I) BOX(Z, int32_t, I) BOX(B, int32_t, I) BOX(C, int32_t, I) BOX(S, int32_t, I) BOX(J, int64_t, J) BOX(F, float, F) BOX(D, double, D)
