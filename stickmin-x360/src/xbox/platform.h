#pragma once
#include <cstddef>
#include <cstdint>
#include <vector>

// The console services the game needs, on top of xSDK.
namespace platform {

// The log is xSDK's: <name of the XEX>.log next to it, readable while the title runs.
[[noreturn]] void fatal(const char* what, const char* detail = "");
extern void (*show_error)(const char* what, const char* detail);  // tells the player before a fatal exit

uint64_t now_ns();
void sleep_ms(uint32_t ms);

// Reads a whole file that sits next to the XEX; the memory is never given back. Any failure ends the title.
uint8_t* load_file(const char* path, size_t& size);

// Files read a piece at a time. One thread to a file.
int open_file(const char* path);  // ends the title when it is not there
bool read_at(int file, uint64_t at, uint8_t* out, size_t size);

// The player's progress, next to the XEX. Empty when there is none.
std::vector<uint8_t> load_save();
bool store_save(const std::vector<uint8_t>& data);

}  // namespace platform
