// Freestanding runtime for the XEX build: the few libc/libstdc++ entry points the game and Box2D reference.
// Linking a hosted libc is not an option: it keeps thread state in r2, which the console kernel does not preserve.
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <new>

#include "kernel.h"
#include "rt.h"

namespace {

struct Block {  // free list, sorted by address; 16-byte header keeps payloads 16-byte aligned
    uint32_t size;
    Block* next;
    uint32_t pad[2];
};
Block* free_list;

float round_with(float x, bool up) {
    if (!(x > -8388608.0f && x < 8388608.0f)) return x;  // already integral, or NaN
    float t = float(int32_t(x));
    if (up ? t < x : t > x) t += up ? 1.0f : -1.0f;
    return t == 0 ? __builtin_copysignf(0.0f, x) : t;
}

}  // namespace

void* rt::reserve(uint32_t size) {
    void* base = nullptr;
    size = (size + 0xFFFF) & ~0xFFFFu;
    int32_t st = NtAllocateVirtualMemory(&base, &size, kMemCommitReserve | kMemLargePages, kPageReadWrite, 0);
    return st < 0 ? nullptr : base;
}

bool rt::heap_init(uint32_t size) {
    free_list = static_cast<Block*>(reserve(size));
    if (!free_list) return false;
    free_list->size = size;
    free_list->next = nullptr;
    return true;
}

void rt::fatal(const char* what) {
    DbgPrint("stickmin: %s\n", what);
    XamLoaderTerminateTitle();
}

extern "C" {

void* __dso_handle;
int __cxa_atexit(void (*)(void*), void*, void*) { return 0; }  // the title never exits through main
void __cxa_pure_virtual() { rt::fatal("pure virtual call"); }

void* malloc(size_t n) {
    uint32_t need = uint32_t((n + sizeof(Block) + 15) & ~size_t(15));
    if (need < n) return nullptr;
    for (Block** p = &free_list; *p; p = &(*p)->next) {
        Block* b = *p;
        if (b->size < need) continue;
        if (b->size - need >= 2 * sizeof(Block)) {
            Block* rest = reinterpret_cast<Block*>(reinterpret_cast<char*>(b) + need);
            rest->size = b->size - need;
            rest->next = b->next;
            b->size = need;
            *p = rest;
        } else {
            *p = b->next;
        }
        return b + 1;
    }
    return nullptr;
}

void free(void* ptr) {
    if (!ptr) return;
    Block* b = static_cast<Block*>(ptr) - 1;
    Block *prev = nullptr, *next = free_list;
    while (next && next < b) { prev = next; next = next->next; }
    auto end = [](Block* x) { return reinterpret_cast<Block*>(reinterpret_cast<char*>(x) + x->size); };
    b->next = next;
    if (next && end(b) == next) { b->size += next->size; b->next = next->next; }
    if (!prev) { free_list = b; return; }
    if (end(prev) == b) { prev->size += b->size; prev->next = b->next; }
    else prev->next = b;
}

void* memcpy(void* __restrict d, const void* __restrict s, size_t n) {
    char* a = static_cast<char*>(d);
    const char* b = static_cast<const char*>(s);
    if (!((uintptr_t(a) | uintptr_t(b)) & 3))
        for (; n >= 4; n -= 4, a += 4, b += 4)
            *reinterpret_cast<uint32_t*>(a) = *reinterpret_cast<const uint32_t*>(b);
    while (n--) *a++ = *b++;
    return d;
}
void* memmove(void* d, const void* s, size_t n) {
    char* a = static_cast<char*>(d);
    const char* b = static_cast<const char*>(s);
    if (a <= b || a >= b + n) while (n--) *a++ = *b++;
    else while (n--) a[n] = b[n];
    return d;
}
void* memset(void* d, int c, size_t n) {
    char* a = static_cast<char*>(d);
    uint32_t w = uint8_t(c) * 0x01010101u;
    if (!(uintptr_t(a) & 3))
        for (; n >= 4; n -= 4, a += 4) *reinterpret_cast<uint32_t*>(a) = w;
    while (n--) *a++ = char(c);
    return d;
}
int strcmp(const char* a, const char* b) {
    while (*a && *a == *b) { ++a; ++b; }
    return uint8_t(*a) - uint8_t(*b);
}
char* strcpy(char* __restrict d, const char* __restrict s) {
    char* r = d;
    while ((*d++ = *s++)) {}
    return r;
}

float sqrtf(float x) {
    asm(".machine push; .machine power4; fsqrts %0,%0; .machine pop" : "+f"(x));
    return x;
}
double sqrt(double x) {
    asm(".machine push; .machine power4; fsqrt %0,%0; .machine pop" : "+d"(x));
    return x;
}
float floorf(float x) { return round_with(x, false); }
float ceilf(float x) { return round_with(x, true); }

// Referenced by Box2D's world dump and logging, which the game never calls.
FILE* stdout;
FILE* fopen64(const char*, const char*) { return nullptr; }
int fclose(FILE*) { return 0; }
int vfprintf(FILE*, const char*, __builtin_va_list) { return 0; }
int __gettimeofday64(void* tv, void*) { return tv ? int(__builtin_memset(tv, 0, 16) == nullptr) : 0; }
}

void* operator new(size_t n) {
    void* p = malloc(n);
    if (!p) rt::fatal("out of heap");
    return p;
}
void operator delete(void* p) noexcept { free(p); }
void operator delete(void* p, size_t) noexcept { free(p); }

namespace std {
void __throw_length_error(const char* s) { rt::fatal(s); }
}  // namespace std
