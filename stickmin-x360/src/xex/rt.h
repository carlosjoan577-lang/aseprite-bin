#pragma once
#include <cstdint>

namespace rt {
void* reserve(uint32_t size);  // zeroed 64 KB pages straight from the kernel; null on failure
bool heap_init(uint32_t size);
[[noreturn]] void fatal(const char* what);
}  // namespace rt
