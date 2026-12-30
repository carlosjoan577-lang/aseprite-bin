// platform_xenon.cpp - Xbox 360 files, pad and sound on xsdk (github.com/xenosworks/xsdk). Video: platform_xenon_vk.cpp.
#include <dirent.h>
#include <sys/stat.h>

#include <atomic>
#include <cstdio>
#include <cstring>
#include <memory>
#include <mutex>
#include <string>
#include <vector>

#include "mixer.h"
#include "platform.h"
#include "streaming.h"

#include "xsdk/audio.h"
#include "xsdk/kernel.h"
#include "xsdk/log.h"
#include "xsdk/thread.h"

namespace hs {

// ---------------------------------------------------------------- files
// "game:" is the folder the title was launched from, "hdd:" the hard disk's data partition, "usb0:" the first USB drive
// (xsdk docs/GUIDE.md, "Files and paths"). Read from the game thread and the sound loader, so the pack cache takes a lock.
class XenonFs final : public IFileSystem {
 public:
  ~XenonFs() override { for (Open& o : open_) if (o.f) std::fclose(o.f); }
  bool ReadAll(const std::string& path, std::vector<uint8_t>* out) override {
    std::FILE* f = std::fopen(path.c_str(), "rb");
    if (!f) return false;
    std::fseek(f, 0, SEEK_END); const long n = std::ftell(f); std::fseek(f, 0, SEEK_SET);
    bool ok = n >= 0;
    if (ok) { out->resize(size_t(n)); ok = n == 0 || std::fread(out->data(), 1, size_t(n), f) == size_t(n); }
    std::fclose(f); return ok;
  }
  bool ReadRange(const std::string& path, uint64_t off, size_t len, std::vector<uint8_t>* out) override {
    if (off + len > 0x7FFFFFFFull) return false;  // packs stay under 2 GB (FATX allows 4)
    std::lock_guard<std::mutex> lock(mutex_);
    std::FILE* f = Handle(path); if (!f) return false;
    out->resize(len); return std::fseek(f, long(off), SEEK_SET) == 0 && (len == 0 || std::fread(out->data(), 1, len, f) == len);
  }
  bool WriteAtomic(const std::string& path, const std::vector<uint8_t>& data) override {
    for (size_t i = 1; i < path.size(); ++i) if (path[i] == '/' && path[i - 1] != ':') mkdir(path.substr(0, i).c_str(), 0777);
    const std::string tmp = path + ".temp"; std::FILE* f = std::fopen(tmp.c_str(), "wb");
    if (!f) return false;
    bool ok = data.empty() || std::fwrite(data.data(), 1, data.size(), f) == data.size(); ok = std::fflush(f) == 0 && ok; ok = std::fclose(f) == 0 && ok;
    if (!ok) { std::remove(tmp.c_str()); return false; }
    return std::rename(tmp.c_str(), path.c_str()) == 0;  // replaces the old file (docs/HARDWARE.md, "Files renamed on the console")
  }
  bool Exists(const std::string& path) override { struct stat s; return stat(path.c_str(), &s) == 0; }
  bool Remove(const std::string& path) override { return std::remove(path.c_str()) == 0; }
  std::vector<std::string> List(const std::string& dir) override {
    std::vector<std::string> names; if (DIR* d = opendir(dir.c_str())) { while (dirent* e = readdir(d)) if (e->d_name[0] != '.') names.emplace_back(e->d_name); closedir(d); } return names;
  }
  std::string Join(const std::string& a, const std::string& b) override { return a.empty() || a.back() == '/' || a.back() == '\\' || a.back() == ':' ? a + b : a + "/" + b; }

 private:
  struct Open { std::string path; std::FILE* f = nullptr; uint32_t used = 0; };
  std::FILE* Handle(const std::string& path) {  // the packs and playing streams are read in pieces: keep the last few open
    Open* old = &open_[0];
    for (Open& o : open_) { if (o.f && o.path == path) { o.used = ++clock_; return o.f; } if (o.used < old->used) old = &o; }
    std::FILE* f = std::fopen(path.c_str(), "rb"); if (!f) return nullptr;
    if (old->f) std::fclose(old->f); old->f = f; old->path = path; old->used = ++clock_; return f;
  }
  std::mutex mutex_; Open open_[12]; uint32_t clock_ = 0;
};
std::unique_ptr<IFileSystem> CreateXenonFs() { return std::make_unique<XenonFs>(); }

// ---------------------------------------------------------------- reading ahead and saving
// Two threads of the second core, so a slow save never delays the shapes the next frames need.
namespace {
struct XenonIo { ShapeLoader* shapes; SaveBehindFs* saves; std::atomic<bool> quit{false}; std::atomic<int> live{0}; } g_io;
uint32_t ReadAhead(void*) { while (!g_io.quit) if (!g_io.shapes->Step()) xsdk_thread_sleep(2); --g_io.live; return 0; }
uint32_t WriteSaves(void*) { while (!g_io.quit) if (!g_io.saves->Step()) xsdk_thread_sleep(20); --g_io.live; return 0; }
}  // namespace
bool StartXenonIo(ShapeLoader* shapes, SaveBehindFs* saves) {
  g_io.shapes = shapes; g_io.saves = saves; HANDLE a = 0, b = 0;
  ++g_io.live; if (!NT_SUCCESS(xsdk_thread_create_on(&a, 128 * 1024, &ReadAhead, nullptr, 3))) { --g_io.live; return false; }
  ++g_io.live; if (!NT_SUCCESS(xsdk_thread_create_on(&b, 128 * 1024, &WriteSaves, nullptr, 2))) { --g_io.live; return false; }
  return true;
}
void StopXenonIo() { g_io.quit = true; while (g_io.live > 0) xsdk_thread_sleep(2); if (g_io.saves) g_io.saves->Flush(); }

// ---------------------------------------------------------------- pad
// First connected controller; button bits and stick range are XInput's, as hs::pad has them.
bool XenonPollPad(PadState* out) {
  *out = PadState();
  for (uint32_t user = 0; user < 4; ++user) {
    INPUT_STATE st; std::memset(&st, 0, sizeof st); if (XamInputGetState(user, 0, &st) != 0) continue;
    const struct { uint16_t from, to; } map[] = {{INPUT_GAMEPAD_DPAD_UP, pad::Up}, {INPUT_GAMEPAD_DPAD_DOWN, pad::Down}, {INPUT_GAMEPAD_DPAD_LEFT, pad::Left}, {INPUT_GAMEPAD_DPAD_RIGHT, pad::Right}, {INPUT_GAMEPAD_START, pad::Start}, {INPUT_GAMEPAD_BACK, pad::Back}, {INPUT_GAMEPAD_LEFT_THUMB, pad::L3}, {INPUT_GAMEPAD_RIGHT_THUMB, pad::R3}, {INPUT_GAMEPAD_LEFT_SHOULDER, pad::LB}, {INPUT_GAMEPAD_RIGHT_SHOULDER, pad::RB}, {INPUT_GAMEPAD_A, pad::A}, {INPUT_GAMEPAD_B, pad::B}, {INPUT_GAMEPAD_X, pad::X}, {INPUT_GAMEPAD_Y, pad::Y}};
    for (auto& m : map) if (st.gamepad.buttons & m.from) out->buttons = uint16_t(out->buttons | m.to);
    out->lx = st.gamepad.thumb_lx; out->ly = st.gamepad.thumb_ly; return true;
  }
  return false;
}

// ---------------------------------------------------------------- sound
// Mixer on two threads of the third core: one feeds the kernel 256-sample 48 kHz frames, one reads files ahead.
class XenonAudio {
 public:
  explicit XenonAudio(IFileSystem& fs) : mixer(fs, XSDK_AUDIO_RATE_HZ) {}
  ~XenonAudio() { quit_ = true; if (open_) xsdk_audio_close(); xsdk_thread_sleep(200); }
  bool Start() {
    if (!NT_SUCCESS(xsdk_audio_open(0))) return false;
    open_ = true; HANDLE a = 0, b = 0;
    return NT_SUCCESS(xsdk_thread_create_on(&a, 64 * 1024, &Feed, this, 4)) && NT_SUCCESS(xsdk_thread_create_on(&b, 128 * 1024, &Load, this, 2));
  }
  Mixer mixer;

 private:
  static uint32_t Feed(void* p) {
    auto* s = static_cast<XenonAudio*>(p); static float l[XSDK_AUDIO_FRAME_SAMPLES], r[XSDK_AUDIO_FRAME_SAMPLES];
    while (!s->quit_) {
      float* frame = nullptr; const NTSTATUS st = xsdk_audio_next_frame(100, &frame);
      if (st == STATUS_IO_TIMEOUT) continue; if (st != STATUS_SUCCESS) break;
      s->mixer.Mix(l, r, XSDK_AUDIO_FRAME_SAMPLES);
      volatile float* o = frame;  // memory shared with the kernel's driver: plain stores, as xsdk's sound sample does
      for (int c = 0; c < XSDK_AUDIO_CHANNELS; ++c) for (int i = 0; i < XSDK_AUDIO_FRAME_SAMPLES; ++i) o[c * XSDK_AUDIO_FRAME_SAMPLES + i] = c == XSDK_AUDIO_FRONT_LEFT ? l[i] : c == XSDK_AUDIO_FRONT_RIGHT ? r[i] : 0.f;
      xsdk_audio_queue_frame();
    }
    return 0;
  }
  static uint32_t Load(void* p) { auto* s = static_cast<XenonAudio*>(p); while (!s->quit_) if (!s->mixer.Pump()) xsdk_thread_sleep(5); return 0; }
  bool open_ = false; std::atomic<bool> quit_{false};
};
IAudio* StartXenonAudio(IFileSystem& fs) {  // lives as long as the title
  static std::unique_ptr<XenonAudio> a; a = std::make_unique<XenonAudio>(fs); return a->Start() ? &a->mixer : nullptr;
}
}  // namespace hs
