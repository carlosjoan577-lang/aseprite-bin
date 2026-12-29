#pragma once
#include <string>
#include <vector>

#include "vm/cpu.h"

// Memory image, allocator and call bridge for the recompiled game code.
namespace vm {

struct Target { uint32_t addr; Fn fn; int import; };  // import >= 0: modelled by unity.cpp
struct ImportName { const char* name; uint32_t str; };  // null name: returns the constant string str

extern const uint32_t kBuild;
extern const Target kTargets[];
extern const uint32_t kTargetCount;
extern const ImportName kImports[];
extern const uint32_t kImportCount;

// Fields the exporter stores in unused parts of the class and method descriptors.
enum : uint32_t {
    kClassSize = 0x10, kClassKind = 0x14, kClassArray = 0x18, kClassDepth = 0x130, kClassChain = 0xC8,
    kMethodCode = 0, kMethodClass = 0x30, kMethodArray = 0x38, kMethodList = 0x40, kMethodStatic = 0x48,
    kMethodSize = 0x4C, kMethodKind = 0x50
};
// Compiled C# calls delegate->invoke_impl(delegate->invoke_impl_this, args...) itself; both are filled so that this lands in the model.
constexpr uint32_t kDelegateEntry = 0x60000F00;
constexpr uint32_t kSpecialEntry = 0x60000F10;  // four entry points: see unity.cpp, special()
extern void (*special_entry)(Cpu& c, uint32_t which);
extern Fn delegate_entry;
enum : uint32_t { kKindString = 1, kKindFloat = 2 };

struct Row { const uint8_t* p; uint32_t operator[](int i) const; float f(int i) const; };
struct Table { const uint8_t* p = nullptr; uint32_t rows = 0, words = 0; Row operator[](uint32_t i) const { return {p + size_t(i) * words * 4}; } };

enum TableId {
    kPage, kCoro, kOption, kNode, kComp, kLayout, kPersist, kMethod, kEvent, kOrder, kAudio, kAsset, kAddr, kInvoke, kTween,
    kListen, kPref, kClass, kConst, kGuid, kRank, kProp, kTableCount
};

extern Cpu cpu;
extern Table tables[kTableCount];
extern const uint8_t* pcm;  // 48 kHz stereo s16 big-endian

// Null on success. The buffer is patched in place and must outlive the machine.
const char* load(uint8_t* data, size_t size);
const char* text(uint32_t off);  // string pool of the file

uint32_t alloc(uint32_t size);
uint32_t object(uint32_t klass, uint32_t size);
uint32_t array(uint32_t array_class, uint32_t n);
uint32_t str(const std::string& utf8);
std::string str(uint64_t p);
uint32_t klass(const char* name);  // by full name
bool is_a(uint32_t klass, uint32_t base);

// Host-side references that keep guest objects alive.
void root(void (*visit)(void (*mark)(uint32_t)));
void collect_if_needed();  // only between frames: guest registers are not scanned

// Guest memory as it is now, and back to it. Only between calls; one state is kept.
void checkpoint();
void rewind();

// Calls guest code. Must run inside guard(): faults and guest exceptions unwind to the innermost one.
uint64_t call(uint32_t target, std::initializer_list<uint64_t> args, std::initializer_list<float> fargs = {});
bool guard(void (*body)(void*), void* arg);
template <class F> bool guarded(F f) { return guard([](void* p) { (*static_cast<F*>(p))(); }, &f); }

extern void (*report)(const char* line);  // diagnostics; may be null
void note(const char* what, uint64_t value);

void bind_imports();                       // unity.cpp
using Handler = void (*)(Cpu&);
extern std::vector<Handler> handlers;      // by import id
extern uint32_t last_import;

}  // namespace vm
