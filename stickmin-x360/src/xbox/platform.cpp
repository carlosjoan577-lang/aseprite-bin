#include "platform.h"

#include <fcntl.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

#include <cerrno>
#include <cstdlib>
#include <cstring>

#include "xsdk/audio.h"
#include "xsdk/kernel.h"
#include "xsdk/log.h"
#include "xsdk/thread.h"

namespace {

constexpr size_t kLargePage = 0x10000;
constexpr size_t kReadStep = 1u << 20;

// 64 KB pages where the kernel gives them, as the game reads all over the packs.
uint8_t* reserve(size_t size) {
    void* base = nullptr;
    uint32_t bytes = uint32_t((size + kLargePage - 1) & ~(kLargePage - 1));
    if (NT_SUCCESS(NtAllocateVirtualMemory(&base, &bytes, MEM_RESERVE | MEM_COMMIT | MEM_LARGE_PAGES, PAGE_READWRITE, 0)))
        return static_cast<uint8_t*>(base);
    return static_cast<uint8_t*>(std::malloc(size));
}

}  // namespace

void (*platform::show_error)(const char*, const char*);

void platform::fatal(const char* what, const char* detail) {
    static bool again;
    xsdk_log_write("fatal: %s %s", what, detail);
    if (show_error && !again) { again = true; show_error(what, detail); }
    (void)xsdk_audio_close();
    _exit(1);
}

uint64_t platform::now_ns() {
    timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return uint64_t(t.tv_sec) * 1000000000u + uint64_t(t.tv_nsec);
}

void platform::sleep_ms(uint32_t ms) { (void)xsdk_thread_sleep(ms); }

uint8_t* platform::load_file(const char* path, size_t& size) {
    xsdk_log_write("loading %s", path);
    int file = open(path, O_RDONLY);
    if (file < 0) fatal("file not found", path);
    struct stat info;
    if (fstat(file, &info) != 0 || info.st_size <= 0 || info.st_size > (400 << 20)) fatal("impossible file size", path);
    size = size_t(info.st_size);
    uint8_t* data = reserve(size);
    if (!data) fatal("not enough memory for the file", path);
    for (size_t at = 0; at < size;) {
        ssize_t n = read(file, data + at, size - at < kReadStep ? size - at : kReadStep);
        if (n <= 0) fatal("cannot read the file", path);
        at += size_t(n);
    }
    close(file);
    return data;
}

int platform::open_file(const char* path) {
    const int file = open(path, O_RDONLY);
    if (file < 0) fatal("file not found", path);
    return file;
}

bool platform::read_at(int file, uint64_t at, uint8_t* out, size_t size) {
    if (lseek(file, off_t(at), SEEK_SET) != off_t(at)) return false;
    while (size) {
        const ssize_t n = read(file, out, size < kReadStep ? size : kReadStep);
        if (n <= 0) return false;
        out += n;
        size -= size_t(n);
    }
    return true;
}

// Two files take turns, so that one whole save is always there: magic, count, size, sum, data; words big-endian.
namespace {

const char* const kSaves[2] = {"game:/save0.bin", "game:/save1.bin"};
constexpr uint32_t kSaveMagic = 0x53445331;  // SDS1
struct SaveHead { uint32_t magic, count, size, sum; };
uint32_t saves;  // how many were written, over all runs

uint32_t sum_of(const uint8_t* d, size_t n) {
    uint32_t h = 2166136261u;
    for (size_t i = 0; i < n; ++i) h = (h ^ d[i]) * 16777619u;
    return h;
}

bool read_save(const char* path, SaveHead& head, std::vector<uint8_t>& data) {
    const int file = open(path, O_RDONLY);
    if (file < 0) return false;
    bool good = platform::read_at(file, 0, reinterpret_cast<uint8_t*>(&head), sizeof head) && head.magic == kSaveMagic && head.size <= (4u << 20);
    if (good) {
        data.resize(head.size);
        good = platform::read_at(file, sizeof head, data.data(), head.size) && sum_of(data.data(), data.size()) == head.sum;
    }
    close(file);
    return good;
}

}  // namespace

std::vector<uint8_t> platform::load_save() {
    std::vector<uint8_t> best, data;
    for (const char* path : kSaves) {
        SaveHead head;
        if (!read_save(path, head, data)) continue;
        if (best.empty() || head.count > saves) { saves = head.count; best = data; }
    }
    return best;
}

bool platform::store_save(const std::vector<uint8_t>& data) {
    const char* path = kSaves[(saves + 1) % 2];
    const SaveHead head{kSaveMagic, saves + 1, uint32_t(data.size()), sum_of(data.data(), data.size())};
    const int file = open(path, O_WRONLY | O_CREAT | O_TRUNC, 0666);
    if (file < 0) return false;
    bool good = write(file, &head, sizeof head) == ssize_t(sizeof head) && write(file, data.data(), data.size()) == ssize_t(data.size());
    good = fsync(file) == 0 && good;
    good = close(file) == 0 && good;
    if (good) ++saves;
    return good;
}
