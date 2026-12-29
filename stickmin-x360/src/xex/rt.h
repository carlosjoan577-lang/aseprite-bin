#pragma once
#include <cstdint>

namespace rt {
void* reserve(uint32_t size);  // zeroed 64 KB pages straight from the kernel; null on failure
// Runs body(arg) on every worker and on the caller, and returns when all are done.
void parallel(void (*body)(void* arg), void* arg);
bool start_workers();
bool heap_init(uint32_t size);
[[noreturn]] void fatal(const char* what);
}  // namespace rt
