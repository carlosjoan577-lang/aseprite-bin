#include "vm/vm.h"

#include <algorithm>
#include <memory>

namespace vm {

uint8_t* pages[kPages];
uint8_t written[kPages];
Cpu cpu;
Table tables[kTableCount];
const uint8_t* pcm;
void (*report)(const char*) = nullptr;
std::vector<Handler> handlers;
uint32_t last_import = 0;

namespace {

constexpr uint32_t kHeapBase = 0x10000000;
constexpr uint32_t kHeapRoom = 32u << 20;  // beyond the image
constexpr uint32_t kStackBase = 0x20000000, kStackSize = 1u << 20;
constexpr uint32_t kGrain = 16;

uint32_t be(const uint8_t* p) { return uint32_t(p[0]) << 24 | uint32_t(p[1]) << 16 | uint32_t(p[2]) << 8 | p[3]; }

const char* pool = nullptr;
uint32_t pool_size = 0;
uint32_t first = 0, top = 0, limit = 0;  // dynamic part of the heap
std::vector<uint8_t> start, mark_;       // one flag per grain: an object begins here / is alive
std::vector<std::pair<uint32_t, uint32_t>> holes;
uint32_t since = 0;
void (*rooter)(void (*)(uint32_t)) = nullptr;
std::vector<uint32_t> work;

bool keeping = false;                                             // a checkpoint exists
uint8_t ever[kPages];                                             // written at least once: only these image pages can point into the heap
std::vector<std::pair<uint32_t, std::unique_ptr<uint8_t[]>>> old_pages;  // as they were at the checkpoint

struct Jump { void* buf[5]; };
Jump* jump = nullptr;

void put_hex(std::string& s, uint64_t v) {
    char b[17];
    int n = 0;
    do { b[n++] = "0123456789abcdef"[v & 15]; v >>= 4; } while (v);
    while (n) s += b[--n];
}

[[noreturn]] void raise() {
    if (!jump) __builtin_trap();
    __builtin_longjmp(jump->buf, 1);
}

uint32_t grain(uint32_t a) { return (a - first) / kGrain; }

void mark(uint32_t p) {
    if (p < first || p >= top) return;
    uint32_t g = grain(p);
    while (g && !start[g]) --g;  // interior pointers count
    if (!start[g] || mark_[g]) return;
    mark_[g] = 1;
    work.push_back(g);
}

void scan(uint32_t from, uint32_t to) {
    for (uint32_t a = (from + 7) & ~7u; a + 8 <= to; a += 8) {
        uint64_t v = r64(a);
        if (v >= first && v < top) mark(uint32_t(v));
    }
}

}  // namespace

void first_write(uint32_t page) {
    written[page] = ever[page] = 1;
    if (!keeping) return;
    std::unique_ptr<uint8_t[]> copy(new uint8_t[1u << kPageBits]);
    std::memcpy(copy.get(), pages[page], 1u << kPageBits);
    old_pages.push_back({page, std::move(copy)});
}

uint32_t Row::operator[](int i) const { return be(p + i * 4); }
float Row::f(int i) const { return asf(be(p + i * 4)); }

void note(const char* what, uint64_t v) {
    if (!report) return;
    std::string s = what;
    s += ' ';
    put_hex(s, v);
    report(s.c_str());
}

[[noreturn]] static void trouble() {
    note("  near", cpu.x[30]);
    if (report) {
        std::string s = "  x8 x19 x20 x21 x22 ";
        for (int i : {8, 19, 20, 21, 22}) { put_hex(s, cpu.x[i]); s += ' '; }
        report(s.c_str());
    }
    if (report && last_import < kImportCount && kImports[last_import].name) report((std::string("  after ") + kImports[last_import].name).c_str());
    raise();
}

void fault(uint64_t a) { note("bad access", a); trouble(); }
void unreachable(uint64_t pc) { note("exception at", pc); trouble(); }

bool guard(void (*body)(void*), void* arg) {
    Jump here, *outer = jump;
    Cpu saved = cpu;
    // locals live across the jump only through memory
    Jump* volatile keep = outer;
    if (__builtin_setjmp(here.buf)) {
        jump = keep;
        cpu = saved;
        return false;
    }
    jump = &here;
    body(arg);
    jump = keep;
    return true;
}

const Target* target(uint64_t a) {
    const Target* e = kTargets + kTargetCount;
    const Target* t = std::lower_bound(kTargets, e, a, [](const Target& t, uint64_t v) { return t.addr < v; });
    return t != e && t->addr == a ? t : nullptr;
}

void import(Cpu& c, uint32_t id) {
    if (kImports[id].name) { last_import = id; handlers[id](c); }
    else c.x[0] = kImports[id].str;
}

Fn delegate_entry;
void (*special_entry)(Cpu& c, uint32_t which);

void icall(Cpu& c, uint64_t a) {
    if (a == kDelegateEntry) return delegate_entry(c);
    if (a - kSpecialEntry < 16) return special_entry(c, (a - kSpecialEntry) / 4);
    const Target* t = target(a);
    if (!t) { note("call to unknown code", a); raise(); }
    if (t->fn) t->fn(c);
    else import(c, uint32_t(t->import));
}

uint64_t call(uint32_t to, std::initializer_list<uint64_t> args, std::initializer_list<float> fargs) {
    uint64_t sp = cpu.sp, fp = cpu.x[29], lr = cpu.x[30];
    int i = 0;
    for (uint64_t v : args) cpu.x[i++] = v;
    while (i < 8) cpu.x[i++] = 0;
    i = 0;
    for (float v : fargs) ss(cpu, i++, v);
    icall(cpu, to);
    cpu.sp = sp; cpu.x[29] = fp; cpu.x[30] = lr;
    return cpu.x[0];
}

const char* load(uint8_t* d, size_t size) {
    constexpr uint32_t head = 20 + 8 * kTableCount + 16;
    if (size < head || be(d) != 0x58564D31) return "not an XVM1 file";
    if (be(d + 4) != 1) return "unsupported XVM version";
    if (be(d + 8) != size) return "truncated code file";
    if (be(d + 12) != kBuild) return "code file belongs to another build";
    top = be(d + 16);
    const uint8_t* t = d + 20 + 8 * kTableCount;
    uint32_t a1 = be(t), a2 = be(t + 4), a3 = be(t + 8);
    pool_size = be(t + 12);
    if (a1 > size || pool_size > size - a1 || a2 > size || a3 > size || a2 > a3 || !pool_size || d[a1 + pool_size - 1]) return "bad code header";
    pool = reinterpret_cast<const char*>(d + a1);
    pcm = d + a3;
    static const uint8_t kWords[kTableCount] = {2, 3, 2, 19, 11, 14, 6, 4, 2, 1, 2, 3, 3, 4, 12, 2, 3, 2, 2, 3, 2, 1};
    for (int i = 0; i < kTableCount; ++i) {
        uint32_t n = be(d + 20 + 8 * i), at = be(d + 24 + 8 * i);
        if (at > a1 || uint64_t(n) * kWords[i] * 4 > a1 - at) return "bad code table";
        tables[i].p = d + at; tables[i].rows = n; tables[i].words = kWords[i];
    }
    for (uint32_t i = 0; i < tables[kPage].rows; ++i) {
        uint32_t pg = tables[kPage][i][0], off = tables[kPage][i][1];
        if (pg >= kPages || off > a3 - a2 || a3 - a2 - off < 65536) return "bad memory image";
        pages[pg] = d + a2 + off;
    }
    // the last image page is shared with the dynamic heap; round up so that every object there is tracked
    first = (top + 0xFFFF) & ~0xFFFFu;
    top = first;
    limit = first + kHeapRoom;
    uint8_t* more = static_cast<uint8_t*>(::operator new(kHeapRoom + kStackSize));
    std::memset(more, 0, kHeapRoom + kStackSize);
    for (uint32_t a = 0; a < kHeapRoom; a += 65536) pages[(first + a) >> kPageBits] = more + a;
    for (uint32_t a = 0; a < kStackSize; a += 65536) pages[(kStackBase + a) >> kPageBits] = more + kHeapRoom + a;
    start.assign(kHeapRoom / kGrain, 0);
    mark_.assign(kHeapRoom / kGrain, 0);
    cpu.sp = kStackBase + kStackSize - 4096;
    bind_imports();
    return nullptr;
}

const char* text(uint32_t off) { return off < pool_size ? pool + off : ""; }

uint32_t alloc(uint32_t n) {
    if (n > 4u << 20) { note("huge allocation", n); raise(); }
    n = (n + kGrain - 1) & ~(kGrain - 1);
    since += n;
    for (auto& h : holes)
        if (h.second >= n) {
            uint32_t p = h.first;
            h.first += n; h.second -= n;
            start[grain(p)] = 1;
            if (h.second) start[grain(h.first)] = 1;
            return p;
        }
    if (top + n > limit) { note("guest heap exhausted", n); raise(); }
    uint32_t p = top;
    top += n;
    start[grain(p)] = 1;
    return p;
}

void root(void (*visit)(void (*)(uint32_t))) { rooter = visit; }

void collect_if_needed() {
    if (since < 6u << 20) return;
    since = 0;
    std::fill(mark_.begin(), mark_.end(), 0);
    for (uint32_t i = 0; i < tables[kPage].rows; ++i) {  // as exported, the image does not point into the dynamic heap
        uint32_t pg = tables[kPage][i][0];
        if (ever[pg]) scan(pg << kPageBits, (pg + 1) << kPageBits);
    }
    if (rooter) rooter(mark);
    auto extent = [](uint32_t g) {
        uint32_t e = g + 1, n = grain(top);
        while (e < n && !start[e]) ++e;
        return e;
    };
    while (!work.empty()) {
        uint32_t g = work.back();
        work.pop_back();
        scan(first + g * kGrain, first + extent(g) * kGrain);
    }
    holes.clear();
    uint32_t n = grain(top);
    for (uint32_t g = 0; g < n;) {
        uint32_t e = extent(g);
        if (!mark_[g]) {  // free blocks keep their start flag, so the next pass sees them again
            uint32_t a = first + g * kGrain, len = (e - g) * kGrain;
            for (uint32_t i = 0; i < len; i += kGrain) std::memset(to(a + i), 0, kGrain);
            if (!holes.empty() && holes.back().first + holes.back().second == a) { holes.back().second += len; start[g] = 0; }
            else holes.push_back({a, len});
        }
        g = e;
    }
    if (!holes.empty() && holes.back().first + holes.back().second == top) {
        top = holes.back().first;
        start[grain(top)] = 0;
        holes.pop_back();
    }
    holes.erase(std::remove_if(holes.begin(), holes.end(), [](const std::pair<uint32_t, uint32_t>& h) { return h.second < 64; }), holes.end());
}

namespace {
struct Kept {
    std::vector<uint8_t> start;
    std::vector<std::pair<uint32_t, uint32_t>> holes;
    uint32_t top = 0, since = 0;
    Cpu cpu;
} kept;
}  // namespace

void checkpoint() {
    old_pages.clear();
    std::memset(written, 0, sizeof written);
    keeping = true;
    kept.start = start; kept.holes = holes; kept.top = top; kept.since = since; kept.cpu = cpu;
}

void rewind() {
    if (!keeping) return;
    for (const auto& p : old_pages) std::memcpy(pages[p.first], p.second.get(), 1u << kPageBits);
    old_pages.clear();
    std::memset(written, 0, sizeof written);
    start = kept.start; holes = kept.holes; top = kept.top; since = kept.since; cpu = kept.cpu;
}

uint32_t object(uint32_t k, uint32_t size) { uint32_t p = alloc(size); w64(p, k); return p; }

uint32_t array(uint32_t k, uint32_t n) {
    uint32_t p = alloc(32 + r32(k + kClassSize) * n + 8);
    w64(p, k);
    w64(p + 24, n);
    return p;
}

uint32_t klass(const char* name) {
    const Table& t = tables[kClass];
    for (uint32_t i = 0; i < t.rows; ++i)
        if (!std::strcmp(text(t[i][1]), name)) return t[i][0];
    return 0;
}

bool is_a(uint32_t k, uint32_t base) {
    uint32_t d = r8(base + kClassDepth);
    return d && r8(k + kClassDepth) >= d && r64(r64(k + kClassChain) + 8 * (d - 1)) == base;
}

uint32_t str(const std::string& s) {
    static uint32_t k = klass("System.String");
    std::vector<uint16_t> u;
    for (size_t i = 0; i < s.size();) {
        uint8_t c = uint8_t(s[i++]);
        uint32_t v = c;
        int n = c < 0x80 ? 0 : c >= 0xF0 ? 3 : c >= 0xE0 ? 2 : 1;
        if (n) v = c & (0x3F >> n);
        while (n-- && i < s.size()) v = v << 6 | (uint8_t(s[i++]) & 0x3F);
        if (v >= 0x10000) { v -= 0x10000; u.push_back(uint16_t(0xD800 | v >> 10)); u.push_back(uint16_t(0xDC00 | (v & 0x3FF))); }
        else u.push_back(uint16_t(v));
    }
    uint32_t p = object(k, 0x18 + 2 * uint32_t(u.size()));
    w32(p + 16, uint32_t(u.size()));
    for (size_t i = 0; i < u.size(); ++i) w16(p + 20 + 2 * i, u[i]);
    return p;
}

std::string str(uint64_t p) {
    std::string s;
    if (!p) return s;
    uint32_t n = r32(p + 16);
    for (uint32_t i = 0; i < n; ++i) {
        uint32_t v = r16(p + 20 + 2 * i);
        if (v >= 0xD800 && v < 0xDC00 && i + 1 < n) v = 0x10000 + ((v & 0x3FF) << 10 | (r16(p + 20 + 2 * ++i) & 0x3FF));
        if (v < 0x80) s += char(v);
        else if (v < 0x800) { s += char(0xC0 | v >> 6); s += char(0x80 | (v & 63)); }
        else if (v < 0x10000) { s += char(0xE0 | v >> 12); s += char(0x80 | (v >> 6 & 63)); s += char(0x80 | (v & 63)); }
        else { s += char(0xF0 | v >> 18); s += char(0x80 | (v >> 12 & 63)); s += char(0x80 | (v >> 6 & 63)); s += char(0x80 | (v & 63)); }
    }
    return s;
}

}  // namespace vm
