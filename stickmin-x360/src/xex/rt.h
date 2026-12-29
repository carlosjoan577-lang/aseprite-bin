#pragma once
#include <cstdint>

namespace rt {
void* reserve(uint32_t size);  // zeroed 64 KB pages straight from the kernel; null on failure
// Runs body(arg) on every worker and on the caller, and returns when all are done.
void parallel(void (*body)(void* arg), void* arg);
bool start_workers();
bool heap_init(uint32_t size);
// Appends a line to game:\stickmin.log and to the debug output. The file is optional: some media are read-only.
void log(const char* what, const char* detail = "");
extern void (*show_error)(const char* what, const char* detail);  // tells the player before a fatal exit
[[noreturn]] void fatal(const char* what, const char* detail = "");
}  // namespace rt
