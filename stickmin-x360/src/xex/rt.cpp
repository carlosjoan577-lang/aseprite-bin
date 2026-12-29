// Freestanding runtime for the XEX build: the few libc/libstdc++ entry points the game and Box2D reference.
// Linking a hosted libc is not an option: it keeps thread state in r2, which the console kernel does not preserve.
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <initializer_list>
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

// The heap is shared with the painting threads.
volatile int heap_busy;
struct HeapLock {
    HeapLock() { while (__atomic_exchange_n(&heap_busy, 1, __ATOMIC_ACQUIRE)) {} }
    ~HeapLock() { __atomic_store_n(&heap_busy, 0, __ATOMIC_RELEASE); }
};

constexpr int kWorkers = 2;
Semaphore work_ready[kWorkers], work_done;
void (*work_body)(void*);
void* work_arg;
bool workers;

void worker(void* arg) {
    for (;;) {
        KeWaitForSingleObject(arg, 3, 1, 0, nullptr);
        work_body(work_arg);
        KeReleaseSemaphore(&work_done, 0, 1, 0);
    }
}

}  // namespace

bool rt::start_workers() {
    KeInitializeSemaphore(&work_done, 0, kWorkers);
    for (int i = 0; i < kWorkers; ++i) {
        KeInitializeSemaphore(&work_ready[i], 0, 1);
        uint32_t handle, id;
        // one per core besides the main thread's: hardware threads 2 and 4
        if (ExCreateThread(&handle, 0x20000, &id, nullptr, worker, &work_ready[i], 0x04000000u << (2 * i)) < 0) return false;
    }
    return workers = true;
}

void rt::parallel(void (*body)(void*), void* arg) {
    work_body = body;
    work_arg = arg;
    asm volatile("sync" ::: "memory");
    for (int i = 0; workers && i < kWorkers; ++i) KeReleaseSemaphore(&work_ready[i], 0, 1, 0);
    body(arg);
    for (int i = 0; workers && i < kWorkers; ++i) KeWaitForSingleObject(&work_done, 3, 1, 0, nullptr);
}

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

void rt::log(const char* what, const char* detail) {
    static uint32_t file;
    static uint64_t at;
    static bool opened;
    DbgPrint("stickmin: %s %s\n", what, detail);
    if (!opened) {
        opened = true;
        static const char path[] = "game:\\stickmin.log";
        AnsiString name{sizeof path - 1, sizeof path, path};
        ObjectAttributes oa{kDosDevices, &name, 0x40};
        IoStatus io{};
        // GENERIC_WRITE | SYNCHRONIZE, normal file, share read, FILE_OVERWRITE_IF, synchronous non-directory file
        if (NtCreateFile(&file, 0x40100000, &oa, &io, nullptr, 0x80, 1, 5, 0x60) < 0) file = 0;
    }
    if (!file) return;
    char line[256];
    uint32_t n = 0;
    for (const char* s : {what, " ", detail}) while (*s && n < sizeof line - 2) line[n++] = *s++;
    line[n++] = '\r';
    line[n++] = '\n';
    IoStatus io{};
    if (NtWriteFile(file, 0, nullptr, nullptr, &io, line, n, &at) >= 0) at += n;
}

void (*rt::show_error)(const char*, const char*);

void rt::fatal(const char* what, const char* detail) {
    static volatile bool again;
    log(what, detail);
    if (show_error && !again) { again = true; show_error(what, detail); }
    XamLoaderTerminateTitle();
}

extern "C" {

void* __dso_handle;
int __cxa_atexit(void (*)(void*), void*, void*) { return 0; }  // the title never exits through main
void __cxa_pure_virtual() { rt::fatal("pure virtual call"); }

void* malloc(size_t n) {
    uint32_t need = uint32_t((n + sizeof(Block) + 15) & ~size_t(15));
    if (need < n) return nullptr;
    HeapLock lock;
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
    HeapLock lock;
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
int memcmp(const void* a, const void* b, size_t n) {
    const uint8_t *p = static_cast<const uint8_t*>(a), *q = static_cast<const uint8_t*>(b);
    for (; n; --n, ++p, ++q) if (*p != *q) return *p - *q;
    return 0;
}
int strncmp(const char* a, const char* b, size_t n) {
    for (; n && *a && *a == *b; --n) { ++a; ++b; }
    return n ? uint8_t(*a) - uint8_t(*b) : 0;
}
size_t strlen(const char* s) {
    const char* e = s;
    while (*e) ++e;
    return size_t(e - s);
}
void* memchr(const void* s, int c, size_t n) {
    for (const uint8_t* p = static_cast<const uint8_t*>(s); n--; ++p) if (*p == uint8_t(c)) return const_cast<uint8_t*>(p);
    return nullptr;
}
char* strchr(const char* s, int c) {
    for (;; ++s) {
        if (*s == char(c)) return const_cast<char*>(s);
        if (!*s) return nullptr;
    }
}
long strtol(const char* s, char** end, int) {  // decimal only
    while (*s == ' ') ++s;
    bool neg = *s == '-';
    if (*s == '-' || *s == '+') ++s;
    unsigned long v = 0;
    for (; *s >= '0' && *s <= '9'; ++s) v = v * 10 + unsigned(*s - '0');
    if (end) *end = const_cast<char*>(s);
    return long(neg ? 0 - v : v);
}
long __isoc23_strtol(const char* s, char** end, int base) { return strtol(s, end, base); }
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
float truncf(float x) { return round_with(x, x < 0); }
double floor(double x) {
    if (!(x > -2147483648.0 && x < 2147483647.0)) return x;  // the menu stays far below this
    double t = int32_t(x);
    return t > x ? t - 1 : t;
}
double ceil(double x) { return -floor(-x); }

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
void* operator new[](size_t n) { return operator new(n); }
void* operator new(size_t n, const std::nothrow_t&) noexcept { return malloc(n); }
void operator delete[](void* p) noexcept { free(p); }
void operator delete[](void* p, size_t) noexcept { free(p); }
void operator delete(void* p, const std::nothrow_t&) noexcept { free(p); }
void operator delete(void* p) noexcept { free(p); }
void operator delete(void* p, size_t) noexcept { free(p); }

namespace std {
const nothrow_t nothrow{};
void __throw_length_error(const char* s) { rt::fatal(s); }
void __throw_logic_error(const char* s) { rt::fatal(s); }
void __throw_out_of_range_fmt(const char* s, ...) { rt::fatal(s); }
void __throw_bad_alloc() { rt::fatal("out of heap"); }
void __throw_bad_array_new_length() { rt::fatal("impossible array size"); }
}  // namespace std
