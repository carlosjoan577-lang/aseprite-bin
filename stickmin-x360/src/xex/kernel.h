#pragma once
// The part of the Xbox 360 kernel/XAM interface the game uses. Ordinals are in kernel.S.
#include <cstdint>

struct AnsiString { uint16_t length, max_length; const char* text; };
struct ObjectAttributes { uint32_t root; const AnsiString* name; uint32_t attributes; };
struct IoStatus { int32_t status; uint32_t information; };
struct FileNetworkOpenInfo { uint64_t created, accessed, written, changed, allocated, size; uint32_t attributes, pad; };
struct Semaphore { uint32_t header[4]; int32_t limit; };
struct Gamepad { uint16_t buttons; uint8_t lt, rt; int16_t lx, ly, rx, ry; };
struct InputState { uint32_t packet; Gamepad pad; };

static_assert(sizeof(FileNetworkOpenInfo) == 56 && sizeof(Semaphore) == 20 && sizeof(InputState) == 16, "ABI");

enum : uint32_t {
    kDosDevices = 0xFFFFFFFD,       // ObjectAttributes::root for "game:\..." names
    kFileNetworkOpenInfo = 34,
    kMemCommitReserve = 0x3000,
    kMemLargePages = 0x20000000,
    kPageReadWrite = 0x04,
    kPageWriteCombine = 0x400,
};
enum : uint16_t { kStart = 0x0010, kBack = 0x0020, kUp = 1, kDown = 2, kLeft = 4, kRight = 8, kLB = 0x0100, kRB = 0x0200, kA = 0x1000, kY = 0x8000 };

extern "C" {
uint32_t XamInputGetState(uint32_t user, uint32_t flags, InputState* state);
[[noreturn]] void XamLoaderTerminateTitle();
void DbgPrint(const char* fmt, ...);
int32_t ExCreateThread(uint32_t* handle, uint32_t stack, uint32_t* id, void* xapi_start, void (*start)(void*), void* arg,
                       uint32_t flags);
int32_t KeDelayExecutionThread(uint32_t mode, uint32_t alertable, const int64_t* interval);
void KeInitializeSemaphore(Semaphore* s, int32_t count, int32_t limit);
uint32_t KeQueryPerformanceFrequency();
int32_t KeReleaseSemaphore(Semaphore* s, uint32_t increment, int32_t count, uint32_t wait);
int32_t KeWaitForSingleObject(void* object, uint32_t reason, uint32_t mode, uint32_t alertable, const int64_t* timeout);
void* MmAllocatePhysicalMemoryEx(uint32_t flags, uint32_t size, uint32_t protect, uint32_t min, uint32_t max,
                                 uint32_t alignment);
uint32_t MmGetPhysicalAddress(const void* p);
int32_t NtAllocateVirtualMemory(void** base, uint32_t* size, uint32_t type, uint32_t protect, uint32_t debug);
int32_t NtClose(uint32_t handle);
int32_t NtCreateFile(uint32_t* handle, uint32_t access, const ObjectAttributes* oa, IoStatus* io, const uint64_t* alloc,
                     uint32_t attributes, uint32_t share, uint32_t disposition, uint32_t options);
int32_t NtQueryInformationFile(uint32_t handle, IoStatus* io, void* info, uint32_t length, uint32_t cls);
int32_t NtReadFile(uint32_t handle, uint32_t event, void* apc, void* apc_ctx, IoStatus* io, void* buffer,
                   uint32_t length, const uint64_t* offset);
int32_t NtWriteFile(uint32_t handle, uint32_t event, void* apc, void* apc_ctx, IoStatus* io, const void* buffer,
                    uint32_t length, const uint64_t* offset);
void VdInitializeRingBuffer(uint32_t physical, uint32_t size_log2);
void VdSwap(void* ring, const uint32_t* fetch, void* writeback, void* sys_a, void* sys_b, const uint32_t* frontbuffer,
            const uint32_t* format, const uint32_t* color_space, const uint32_t* width, const uint32_t* height);
int32_t XAudioRegisterRenderDriverClient(void* const* callback_and_arg, uint32_t* driver);
int32_t XAudioSubmitRenderDriverFrame(uint32_t driver, const float* samples);

void audio_callback();  // kernel.S: releases audio_ready
}
