// Test bench for the XEX: a big-endian PowerPC Linux program (run it under qemu-ppc) that maps the image at its real
// address, resolves the imports to the host functions below and jumps to the entry point. It checks what the title
// asks of the kernel; it does not model console timing, protection keys or the GPU.
//   xexrun default.xex DIR [--frames N] [--dump PREFIX [--every N]] [--pad FRAME:BUTTONS,...] [--scanout] [--wav FILE]
// exit: 0 title returned to the dashboard or N frames shown, 1 failure, 2 usage
#include <pthread.h>
#include <semaphore.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <fcntl.h>
#include <time.h>
#include <unistd.h>

#include <algorithm>
#include <cstdarg>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <map>
#include <string>
#include <vector>

#include "xex/kernel.h"

namespace {
const char *pack_path, *dump, *wav_path, *pad;
int every = 25;
int frames_wanted = 60, frames;
bool scanout;
std::vector<uint8_t> xex;
uint32_t* const kRegs = reinterpret_cast<uint32_t*>(0x7FC80000);
uint32_t ring_phys;
std::FILE* wav;

[[noreturn]] void die(const char* what, unsigned v = 0) {
    std::fprintf(stderr, "xexrun: %s (%#x)\n", what, v);
    _exit(1);
}
uint32_t be(size_t o) { uint32_t v; std::memcpy(&v, &xex.at(o + 3) - 3, 4); return v; }

// Independent of the title's own code: byte address of a texel in a Xenos 2D tiled surface, 32 bpp, built from the
// bank/pipe description in Xenia's texture_address.h.
uint32_t tiled(uint32_t x, uint32_t y, uint32_t pitch) {
    uint32_t o = (((x >> 5) + (y >> 5) * (pitch >> 5)) << 6 | (y >> 1 & 7) << 3 | (x & 7)) << 2;
    uint32_t pipe = ((x >> 4 ^ y >> 3) & 1) << 1 | (x >> 3 & 1), bank = y >> 4 & 1;
    return (y & 1) << 4 | pipe << 6 | bank << 11 | (o & 15) | (o >> 4 & 1) << 5 | (o >> 5 & 7) << 8 | o >> 8 << 12;
}

void show(const uint8_t* fb, uint32_t w, uint32_t h, uint32_t pitch) {
    if (dump && frames % every == 0) {
        std::string n = std::string(dump) + std::to_string(frames / every) + ".ppm";
        std::FILE* f = std::fopen(n.c_str(), "wb");
        if (!f) die("cannot write frame");
        std::fprintf(f, "P6 %u %u 255\n", w, h);
        for (uint32_t y = 0; y < h; ++y)
            for (uint32_t x = 0; x < w; ++x) {
                const uint8_t* p = fb + tiled(x, y, pitch);  // memory order B G R X
                std::fputc(p[2], f); std::fputc(p[1], f); std::fputc(p[0], f);
            }
        std::fclose(f);
    }
    if (++frames >= frames_wanted) {
        std::printf("xexrun: %d frames shown at %ux%u\n", frames, w, h);
        std::fflush(stdout);
        if (wav) std::fclose(wav);
        _exit(0);
    }
}

void* phys(uint32_t p) { return reinterpret_cast<void*>(p | 0xA0000000u); }

// --- kernel -------------------------------------------------------------------------------------------------------
uint32_t input(uint32_t user, uint32_t, InputState* s) {
    if (user) return 0x48F;  // not connected
    std::memset(s, 0, sizeof *s);
    s->packet = frames;
    if (pad) {  // "FRAME:BUTTONS,..." in decimal and hex; each is held for four frames
        for (const char* p = pad; p;) {
            int at = 0;
            unsigned b = 0;
            if (std::sscanf(p, "%d:%x", &at, &b) == 2 && frames >= at && frames < at + 4) s->pad.buttons |= uint16_t(b);
            p = std::strchr(p, ',');
            if (p) ++p;
        }
        return 0;
    }
    s->pad.lx = frames / 40 % 2 ? 30000 : -30000;
    s->pad.rx = 30000;
    if (frames % 50 < 5) s->pad.buttons |= kA;
    if (frames % 100 == 99) s->pad.buttons |= kRB;
    return 0;
}
void terminate() {
    std::printf("xexrun: title terminated\n");
    std::fflush(stdout);
    _exit(frames_wanted ? 1 : 0);
}
void dbg(const char* fmt, ...) { va_list ap; va_start(ap, fmt); std::vprintf(fmt, ap); va_end(ap); std::fflush(stdout); }
struct Start { void (*f)(void*); void* a; };
void* trampoline(void* p) { Start s = *static_cast<Start*>(p); s.f(s.a); die("thread returned"); }
int32_t create_thread(uint32_t* h, uint32_t, uint32_t* id, void* xapi, void (*f)(void*), void* a, uint32_t) {
    if (xapi) die("unexpected xapi startup");
    pthread_t t;
    if (pthread_create(&t, nullptr, trampoline, new Start{f, a})) return -1;
    *h = 0x10; *id = 1;
    return 0;
}
int32_t delay(uint32_t, uint32_t, const int64_t* t) {
    if (*t >= 0) die("absolute delay");
    usleep(useconds_t(-*t / 10));
    return 0;
}
void sem_initialize(Semaphore* s, int32_t n, int32_t limit) { s->header[0] = 0x05000000; s->limit = limit;
    sem_t* real = new sem_t;
    sem_init(real, 0, unsigned(n));
    s->header[2] = uint32_t(real);
}
sem_t* real(void* s) { return reinterpret_cast<sem_t*>(static_cast<Semaphore*>(s)->header[2]); }
int32_t sem_release(Semaphore* s, uint32_t, int32_t n, uint32_t) {
    if (s->header[0] != 0x05000000 || n != 1) die("bad semaphore release");
    return sem_post(real(s));
}
int32_t wait(void* o, uint32_t, uint32_t, uint32_t, const int64_t* t) {
    if (static_cast<Semaphore*>(o)->header[0] != 0x05000000 || t) die("bad wait");
    return sem_wait(real(o));
}
uint32_t frequency() {
    uint32_t a, b;
    timespec t{0, 100000000}, s, e;
    clock_gettime(CLOCK_MONOTONIC, &s);
    asm volatile("mftb %0" : "=r"(a));
    nanosleep(&t, nullptr);
    asm volatile("mftb %0" : "=r"(b));
    clock_gettime(CLOCK_MONOTONIC, &e);
    double dt = double(e.tv_sec - s.tv_sec) + double(e.tv_nsec - s.tv_nsec) * 1e-9;
    return uint32_t((b - a) / dt);
}
void* map_at(uint32_t& next, uint32_t size) {
    void* want = reinterpret_cast<void*>(next);
    void* p = mmap(want, size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE, -1, 0);
    if (p != want) die("cannot map guest memory", next);
    next += (size + 0x1FFFF) & ~0xFFFFu;  // leaves an unmapped gap
    return p;
}
void* alloc_phys(uint32_t, uint32_t size, uint32_t prot, uint32_t, uint32_t, uint32_t) {
    static uint32_t next = 0xA1000000;
    if (!(prot & kPageReadWrite)) return nullptr;
    return map_at(next, size);
}
uint32_t phys_of(const void* p) {
    uint32_t a = uint32_t(p);
    if (a >> 28 != 0xA) die("not physical memory", a);
    return a & 0x1FFFFFFF;
}
int32_t alloc_virtual(void** base, uint32_t* size, uint32_t type, uint32_t prot, uint32_t) {
    static uint32_t next = 0x50000000;
    if (*base || !(type & 0x1000) || prot != kPageReadWrite || *size & 0xFFFF) die("bad NtAllocateVirtualMemory");
    *base = map_at(next, *size);
    return 0;
}
int32_t nt_close(uint32_t h) { return close(int(h)); }
int32_t nt_create(uint32_t* h, uint32_t access, const ObjectAttributes* oa, IoStatus* io, const uint64_t*, uint32_t,
                  uint32_t share, uint32_t disposition) {
    uint32_t options;  // ninth argument, at 0x54 in the caller's frame
    asm("lwz %0,0(1); lwz %0,0x54(%0)" : "=b"(options));
    if (oa->root != kDosDevices || std::strncmp(oa->name->text, "game:\\", 6) || oa->name->length != std::strlen(oa->name->text))
        die("unexpected file name");
    if (access == 0x40100000) {  // the log
        if (share != 1 || disposition != 5 || options != 0x60) die("NtCreateFile arguments", options);
        *h = 2;
        return 0;
    }
    if (access != 0x80100000 || share != 1 || disposition != 1 || options != 0x60) die("NtCreateFile arguments", options);
    int fd = open((std::string(pack_path) + "/" + (oa->name->text + 6)).c_str(), O_RDONLY);
    if (fd < 0) return int32_t(0xC0000034);
    *h = uint32_t(fd);
    io->status = 0;
    return 0;
}
int32_t nt_query(uint32_t h, IoStatus*, FileNetworkOpenInfo* info, uint32_t len, uint32_t cls) {
    struct stat st;
    if (cls != kFileNetworkOpenInfo || len != 56 || fstat(int(h), &st)) die("NtQueryInformationFile");
    info->size = uint64_t(st.st_size);
    return 0;
}
int32_t nt_read(uint32_t h, uint32_t, void*, void*, IoStatus* io, void* buf, uint32_t n, const uint64_t* at) {
    ssize_t r = pread64(int(h), buf, n, off64_t(*at));
    if (r <= 0) return int32_t(0xC0000011);
    io->information = uint32_t(r);
    return 0;
}
int32_t nt_write(uint32_t h, uint32_t, void*, void*, IoStatus* io, const void* buf, uint32_t n, const uint64_t* at) {
    static uint64_t end;
    if (h != 2 || *at != end) die("NtWriteFile arguments");
    end += n;
    io->information = n;
    return write(2, buf, n) == ssize_t(n) ? 0 : -1;
}
void ring_init(uint32_t p, uint32_t log2) { if (log2 != 9) die("ring size"); ring_phys = p; }
void vd_swap(uint32_t* ring, const uint32_t* f, void*, void*, void*, const uint32_t* fb, const uint32_t* fmt, const uint32_t* space) {
    const uint32_t *w, *h;  // arguments nine and ten
    uint32_t sp;
    asm("lwz %0,0(1)" : "=b"(sp));
    w = *reinterpret_cast<uint32_t**>(sp + 0x54);
    h = *reinterpret_cast<uint32_t**>(sp + 0x5C);
    if (phys_of(ring) < ring_phys || phys_of(ring) + 256 > ring_phys + 4096) die("ring pointer", phys_of(ring));
    if ((f[1] & 0xFFFFF000) != *fb || *fmt != 6 || *space || (f[2] & 0x1FFF) + 1 != *w || (f[2] >> 13 & 0x1FFF) + 1 != *h ||
        f[0] >> 31 != 1)
        die("VdSwap arguments");
    std::memset(ring, 0, 256);
    show(reinterpret_cast<uint8_t*>(*fb), *w, *h, (f[0] >> 22 & 0x1FF) * 32);
}
void (*audio_cb)(void*);
void* audio_clock(void* arg) {
    for (;;) { usleep(5333); audio_cb(arg); }
}
int32_t audio_register(void* const* c, uint32_t* driver) {
    static void* arg;
    arg = c[1];
    audio_cb = reinterpret_cast<void (*)(void*)>(c[0]);
    *driver = 0x41550000;
    pthread_t t;
    return pthread_create(&t, nullptr, audio_clock, &arg);
}
int32_t audio_submit(uint32_t driver, const float* s) {
    if (driver != 0x41550000) die("audio driver handle");
    for (int i = 0; wav && i < 256; ++i)
        for (int ch = 0; ch < 2; ++ch) std::fwrite(&s[ch * 256 + i], 4, 1, wav);  // raw f32be stereo
    return 0;
}

// Register page: the bench plays the display controller by moving the line counter and watching the surface address.
void* display(void*) {
    uint32_t last = 0;
    for (;;) {
        usleep(500);
        ++kRegs[0x6530 / 4];
        uint32_t a = kRegs[0x6110 / 4];
        if (a && a != last && !kRegs[0x6144 / 4]) { last = a; show(static_cast<uint8_t*>(phys(a)), kRegs[0x6134 / 4], kRegs[0x6138 / 4], kRegs[0x6120 / 4]); }
    }
}

template <class F> uint32_t fn(F* f) { return uint32_t(reinterpret_cast<void*>(f)); }
}  // namespace

// AES-128 decryption (FIPS 197), written apart from tools/mkxex.py so that the two check each other.
struct Aes {
    uint8_t box[256], inv[256], key[176];
    static uint8_t twice(uint8_t a) { return uint8_t(a << 1 ^ (a >> 7) * 0x1B); }
    static uint8_t mul(uint8_t a, uint8_t b) { uint8_t r = 0; for (; b; b >>= 1, a = twice(a)) if (b & 1) r ^= a; return r; }
    explicit Aes(const uint8_t* k) {
        for (int i = 0; i < 256; ++i) {
            uint8_t v = 1;
            for (int n = 0; n < 254; ++n) v = mul(v, uint8_t(i));  // inverse
            uint8_t s = 0x63;
            for (int n = 0; n < 5; ++n) s ^= uint8_t(v << n | v >> (8 - n));
            box[i] = s;
            inv[s] = uint8_t(i);
        }
        std::memcpy(key, k, 16);
        uint8_t round = 1;
        for (int i = 16; i < 176; i += 4) {
            uint8_t t[4];
            std::memcpy(t, key + i - 4, 4);
            if (i % 16 == 0) { uint8_t f = t[0]; t[0] = box[t[1]] ^ round; t[1] = box[t[2]]; t[2] = box[t[3]]; t[3] = box[f]; round = twice(round); }
            for (int j = 0; j < 4; ++j) key[i + j] = key[i - 16 + j] ^ t[j];
        }
        for (int i = 0; i < 256; ++i) for (int j = 0; j < 4; ++j) { static const uint8_t m[4] = {14, 9, 13, 11}; mix[i][j] = mul(uint8_t(i), m[j]); }
    }
    uint8_t mix[256][4];
    void block(uint8_t* p) const {
        auto add = [&](int r) { for (int i = 0; i < 16; ++i) p[i] ^= key[r * 16 + i]; };
        add(10);
        for (int r = 9; r >= 0; --r) {
            uint8_t t[16];
            for (int i = 0; i < 16; ++i) t[(i + 4 * (i % 4)) % 16] = inv[p[i]];
            std::memcpy(p, t, 16);
            add(r);
            for (int c = 0; r && c < 16; c += 4) {
                uint8_t a[4];
                std::memcpy(a, p + c, 4);
                for (int i = 0; i < 4; ++i) p[c + i] = mix[a[i]][0] ^ mix[a[(i + 3) % 4]][1] ^ mix[a[(i + 2) % 4]][2] ^ mix[a[(i + 1) % 4]][3];
            }
        }
    }
};

int main(int argc, char** argv) {
    const char* path = nullptr;
    for (int i = 1; i < argc; ++i) {
        std::string a = argv[i];
        if (a == "--scanout") scanout = true;
        else if (a == "--frames" && i + 1 < argc) frames_wanted = std::atoi(argv[++i]);
        else if (a == "--dump" && i + 1 < argc) dump = argv[++i];
        else if (a == "--every" && i + 1 < argc) every = std::max(1, std::atoi(argv[++i]));
        else if (a == "--pad" && i + 1 < argc) pad = argv[++i];
        else if (a == "--wav" && i + 1 < argc) wav_path = argv[++i];
        else if (a[0] != '-' && !path) path = argv[i];
        else if (a[0] != '-' && !pack_path) pack_path = argv[i];
        else { path = nullptr; break; }
    }
    if (!path || !pack_path) {
        std::fprintf(stderr, "usage: xexrun XEX DIR [--frames N (0 = run until the title exits)] [--dump PREFIX [--every N]] [--pad FRAME:BUTTONS,...] [--scanout] [--wav FILE]\n");
        return 2;
    }
    std::FILE* f = std::fopen(path, "rb");
    if (!f) die("cannot open the XEX");
    uint8_t buf[65536];
    for (size_t n; (n = std::fread(buf, 1, sizeof buf, f));) xex.insert(xex.end(), buf, buf + n);
    std::fclose(f);
    if (wav_path && !(wav = std::fopen(wav_path, "wb"))) die("cannot write audio");
    if (be(0) != 0x58455832) die("not a XEX2");

    uint32_t header = be(8), sec = be(16), entry = 0, base = 0, imports = 0, format = 0;
    for (uint32_t i = 0; i < be(20); ++i) {
        uint32_t k = be(24 + 8 * i), v = be(28 + 8 * i);
        if (k == 0x10100) entry = v;
        if (k == 0x10201) base = v;
        if (k == 0x103FF) imports = v;
        if (k == 0x3FF) format = v;
    }
    uint32_t size = uint32_t(xex.size()) - header;
    void* image = reinterpret_cast<void*>(base);
    if (mmap(image, size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE, -1, 0) != image)
        die("cannot map the image", base);
    if (be(format) != 16 || be(format + 4) != 0x00010001 || be(format + 8) != size || be(format + 12)) die("image format", be(format + 4));
    static const uint8_t retail[16] = {0x20, 0xB1, 0x85, 0xA5, 0x9D, 0x28, 0xFD, 0xC3, 0x40, 0x58, 0x3F, 0xBB, 0x08, 0x96, 0xBF, 0x91};
    Aes(retail).block(&xex[sec + 0x150]);
    const Aes aes(&xex[sec + 0x150]);
    uint8_t* out = static_cast<uint8_t*>(image);
    std::memcpy(out, &xex[header], size);
    for (uint32_t i = 0; i < size; i += 16) {
        aes.block(out + i);
        for (int j = 0; i && j < 16; ++j) out[i + j] ^= xex[header + i - 16 + j];
    }
    if (out[0] != 'M' || out[1] != 'Z') die("decrypted image has no MZ header");

    const std::map<uint32_t, uint32_t> table = {
        {0x00191, fn(input)}, {0x001A9, fn(terminate)}, {0x10003, fn(dbg)}, {0x1000D, fn(create_thread)},
        {0x1005A, fn(delay)}, {0x10074, fn(sem_initialize)}, {0x10083, fn(frequency)}, {0x10088, fn(sem_release)},
        {0x100B0, fn(wait)}, {0x100BA, fn(alloc_phys)}, {0x100BE, fn(phys_of)}, {0x100CC, fn(alloc_virtual)},
        {0x100CF, fn(nt_close)}, {0x100D2, fn(nt_create)}, {0x100E8, fn(nt_query)}, {0x100F0, fn(nt_read)}, {0x100FF, fn(nt_write)},
        {0x101C3, fn(ring_init)}, {0x101F3, fn(audio_register)}, {0x101F5, fn(audio_submit)}, {0x1025B, fn(vd_swap)},
    };
    for (uint32_t at = imports + 12 + be(imports + 4); at < imports + be(imports); at += be(at)) {
        uint32_t w = be(at + 36), lib = w >> 16, n = w & 0xFFFF;
        for (uint32_t i = 0; i < n; ++i) {
            uint32_t* slot = reinterpret_cast<uint32_t*>(be(at + 40 + 4 * i));
            if (*slot >> 24 == 1 && slot[1] != *slot + 0x01000000) die("import thunk", slot[1]);
            if (*slot >> 24 == 0) { *slot = 0xDEADC0DE; continue; }
            auto it = table.find(lib << 16 | (*slot & 0xFFFF));
            if (it == table.end()) die("import not provided by the bench", *slot);
            slot[0] = 0x3D600000 | it->second >> 16;     // lis r11, hi
            slot[1] = 0x616B0000 | (it->second & 0xFFFF);  // ori r11, r11, lo
        }
    }
    uint32_t at = base;
    for (uint32_t i = 0; i < be(sec + 0x180); ++i) {
        uint32_t d = be(sec + 0x184 + 24 * i), bytes = (d >> 4) << 16, kind = d & 15;
        if (mprotect(reinterpret_cast<void*>(at), bytes, kind == 1 ? PROT_READ | PROT_EXEC : kind == 2 ? PROT_READ | PROT_WRITE : PROT_READ))
            die("mprotect", at);
        at += bytes;
    }
    if (mmap(kRegs, 0x10000, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE, -1, 0) != kRegs)
        die("cannot map the GPU registers");
    kRegs[0x6530 / 4] = 0x2D0;
    if (scanout) {
        kRegs[0x6134 / 4] = 1280; kRegs[0x6138 / 4] = 720; kRegs[0x6120 / 4] = 1280;
        pthread_t t;
        pthread_create(&t, nullptr, display, nullptr);
    }
    reinterpret_cast<void (*)()>(entry)();
    die("entry point returned");
}
