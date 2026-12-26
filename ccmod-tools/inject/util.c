#include "cc.h"
u32 cc_strlen(const char *s) { u32 n = 0; while (s[n]) n++; return n; }
int cc_strcmp(const char *a, const char *b) { while (*a && *a == *b) a++, b++; return *(const u8 *)a - *(const u8 *)b; }
void cc_strcpy(char *d, const char *s, u32 cap) { while (cap > 1 && *s) *d++ = *s++, cap--; *d = 0; }
void cc_strcat(char *d, const char *s, u32 cap) { u32 n = cc_strlen(d); cc_strcpy(d + n, s, cap - n); }
void str_set(Str *d, const char *s) {
    u32 n = cc_strlen(s); char *p = d->buf;
    if (n > 15) { p = op_new(n + 1); AT(char *, d, 0) = p; }
    memcpy(p, s, n + 1); d->size = n; d->cap = n > 15 ? n : 15;
}
int utf16(wch *d, const char *s, int cap) {
    int n = 0;
    while (*s && n < cap - 1) {
        u32 c = (u8)*s++;
        if (c >= 0xe0 && s[0] && s[1]) { c = (c & 15) << 12 | (s[0] & 63) << 6 | (s[1] & 63); s += 2; } else if (c >= 0xc0 && s[0]) c = (c & 31) << 6 | (*s++ & 63);
        d[n++] = c;
    }
    d[n] = 0; return n;
}
void wstr_set(WStr *d, const char *s) {
    wch t[128]; u32 n = utf16(t, s, 128); wch *p = d->buf;
    if (n > 7) { p = op_new(2 * n + 2); AT(wch *, d, 0) = p; }
    memcpy(p, t, 2 * n + 2); d->size = n; d->cap = n > 7 ? n : 7;
}
void vec_alloc(Vec *v, u32 n, u32 size) { u8 *p = n ? op_new(n * size) : NULL; if (p) memset(p, 0, n * size); v->first = p; v->last = v->end = p + n * size; }
int read_at(i32 h, u32 off, void *d, u32 n) { u32 got = 0; SetFilePointer(h, off, NULL, 0); return ReadFile(h, d, n, &got, NULL) && got == n; }
i32 open_read(const char *path) { return CreateFileA(path, 0x80000000, 1, NULL, 3, 0x80, NULL); }
void *read_all(const char *path, u32 *n) {
    i32 h = open_read(path); if (h == -1) return NULL;
    u32 z = GetFileSize(h, NULL); u8 *p = z < 0x1000000 ? op_new(z + 1) : NULL;
    if (p && z && !read_at(h, 0, p, z)) { op_delete(p); p = NULL; }
    CloseHandle(h); if (p) { p[z] = 0; if (n) *n = z; } return p;
}
float cc_sqrt(float x) { float r; if (x <= 0) return 0; __asm__("fsqrts %0,%1" : "=f"(r) : "f"(x)); return r; }
float cc_sin(float x) { /* erro < 2e-6 */
    float k = x * 0.31830989f; i32 n = (i32)(k + (k < 0 ? -0.5f : 0.5f)); float r = (x - n * 3.140625f) - n * 9.67653589e-4f, q = r * r;
    r += r * q * (-0.16666654f + q * (8.3321608e-3f + q * -1.9515296e-4f)); return n & 1 ? -r : r;
}
float cc_cos(float x) { return cc_sin(x + 1.57079633f); }
