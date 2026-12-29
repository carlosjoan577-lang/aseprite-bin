#include "platform.h"

#include <fcntl.h>
#include <semaphore.h>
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

constexpr int kWorkers = 2;
constexpr size_t kLargePage = 0x10000;
constexpr size_t kReadStep = 1u << 20;

sem_t work_ready[kWorkers], work_done;
void (*work_body)(void*);
void* work_arg;
bool workers;

uint32_t worker(void* ready) {
    for (;;) {
        while (sem_wait(static_cast<sem_t*>(ready)) != 0) {}
        work_body(work_arg);
        sem_post(&work_done);
    }
}

// 64 KB pages where the kernel gives them, as painting reads all over the packs.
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

bool platform::start_workers() {
    if (sem_init(&work_done, 0, 0) != 0) return false;
    for (int i = 0; i < kWorkers; ++i) {
        HANDLE thread;
        // one per core besides the main thread's: hardware threads 2 and 4
        if (sem_init(&work_ready[i], 0, 0) != 0 ||
            !NT_SUCCESS(xsdk_thread_create_on(&thread, 0, worker, &work_ready[i], uint32_t(2 + 2 * i)))) return false;
    }
    return workers = true;
}

void platform::parallel(void (*body)(void*), void* arg) {
    work_body = body;
    work_arg = arg;
    for (int i = 0; workers && i < kWorkers; ++i) sem_post(&work_ready[i]);
    body(arg);
    for (int i = 0; workers && i < kWorkers; ++i) while (sem_wait(&work_done) != 0) {}
}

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
