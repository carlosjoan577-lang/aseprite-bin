#pragma once
#include <cstddef>
#include <cstdint>

// The console services the game needs, on top of xSDK.
namespace platform {

// The log is xSDK's: <name of the XEX>.log next to it, readable while the title runs.
[[noreturn]] void fatal(const char* what, const char* detail = "");
extern void (*show_error)(const char* what, const char* detail);  // tells the player before a fatal exit

uint64_t now_ns();
void sleep_ms(uint32_t ms);

bool start_workers();
// Runs body(arg) on every worker and on the caller, and returns when all are done.
void parallel(void (*body)(void* arg), void* arg);

// Reads a whole file that sits next to the XEX; the memory is never given back. Any failure ends the title.
uint8_t* load_file(const char* path, size_t& size);

}  // namespace platform
