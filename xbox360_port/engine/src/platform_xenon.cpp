// platform_xenon.cpp - Xbox 360 back-end pieces that are not video: stdio filesystem, pad polling, audio.
// Target: the xsdk homebrew SDK (xenosworks) + vulkan4xenon. Video lives in platform_xenon_vk.cpp (real API, from
// vulkan4xenon's headers and docs). The xsdk repository itself is not reachable from this container (it answers 403
// to anonymous clones), so every xsdk entry point other than xsdk_log_write / xsdk_splash_show (seen in vulkan4xenon's
// own sources) is a // FILL: with the exact job. Nothing here was compiled against xsdk or run on a console.
#include <cstdio>
#include <cstring>
#include <memory>
#include <string>
#include <vector>

#include <dirent.h>
#include <sys/stat.h>
#include <atomic>

#include "assets.h"
#include "platform.h"

// xsdk (xenosworks/xsdk @ include/xsdk): kernel.h has XamInputGetState + INPUT_STATE, audio.h the 48 kHz 6-channel
// float frame feeder, thread.h xsdk_thread_create. Guarded so the file still builds on the host (syntax check, tests).
#if defined(HS_XENON_SDK)
#include "xsdk/audio.h"
#include "xsdk/kernel.h"
#include "xsdk/log.h"
#include "xsdk/thread.h"
#endif

namespace hs {

// ---- storage -------------------------------------------------------------------------------------------------
// Device roots for saves, per xsdk docs/GUIDE.md "Files and paths": "hdd:" is the hard disk's data partition, "usb:"/"usb0:"
// the first USB drive, "game:" the folder the title was launched from; '/' and '\\' both work. A missing drive fails ENOENT.
const char* const kSaveRootHdd = "hdd:/HenryStickmin";
const char* const kSaveRootUsb = "usb0:/HenryStickmin";

static void MakeDirs(const std::string& path) {  // mkdir -p for the file's parent
  for (size_t i = 0; i < path.size(); ++i)
    if ((path[i] == '/' || path[i] == '\\') && i > 0 && path[i - 1] != ':') mkdir(path.substr(0, i).c_str(), 0777);
}

class XenonFs : public IFileSystem {
 public:
  bool ReadAll(const std::string& path, std::vector<uint8_t>* out) override {
    std::FILE* f = std::fopen(path.c_str(), "rb");
    if (!f) return false;
    std::fseek(f, 0, SEEK_END);
    long n = std::ftell(f);
    std::fseek(f, 0, SEEK_SET);
    bool ok = n >= 0;
    if (ok) {
      out->resize(size_t(n));
      ok = n == 0 || std::fread(out->data(), 1, size_t(n), f) == size_t(n);
    }
    std::fclose(f);
    return ok;
  }
  bool ReadRange(const std::string& path, uint64_t off, size_t len, std::vector<uint8_t>* out) override {
    std::FILE* f = std::fopen(path.c_str(), "rb");
    if (!f) return false;
    out->resize(len);
    bool ok = std::fseek(f, long(off), SEEK_SET) == 0 && (len == 0 || std::fread(out->data(), 1, len, f) == len);  // FILL: >2 GB offsets need fseeko on xsdk; packs are < 1 GB
    std::fclose(f);
    return ok;
  }
  bool WriteAtomic(const std::string& path, const std::vector<uint8_t>& data) override {
    MakeDirs(path);
    std::string tmp = path + ".temp";
    std::FILE* f = std::fopen(tmp.c_str(), "wb");
    if (!f) return false;
    bool ok = data.empty() || std::fwrite(data.data(), 1, data.size(), f) == data.size();
    ok = (std::fflush(f) == 0) && ok;
    std::fclose(f);
    if (!ok) { std::remove(tmp.c_str()); return false; }
    std::remove(path.c_str());  // xsdk: an open file can't be removed/renamed; nothing here holds one (closed above)
    return std::rename(tmp.c_str(), path.c_str()) == 0;
  }
  bool Exists(const std::string& path) override {
    std::FILE* f = std::fopen(path.c_str(), "rb");
    if (f) std::fclose(f);
    return f != nullptr;
  }
  std::vector<std::string> List(const std::string& dir) override {
    std::vector<std::string> names;
    if (DIR* d = opendir(dir.c_str())) {  // opendir/readdir work on xsdk (docs/GUIDE.md)
      while (dirent* e = readdir(d)) if (e->d_name[0] != '.') names.emplace_back(e->d_name);
      closedir(d);
    }
    return names;
  }
  std::string Join(const std::string& a, const std::string& b) override {
    if (a.empty()) return b;
    char last = a.back();
    return (last == '/' || last == '\\' || last == ':') ? a + b : a + "/" + b;
  }
};

std::unique_ptr<IFileSystem> CreateXenonFs() { return std::make_unique<XenonFs>(); }

// ---- input ---------------------------------------------------------------------------------------------------
// Polls pad 0 into hs::PadState (bit layout == hs::pad::*, i.e. XInput's wButtons; lx/ly signed 16-bit, +y up).
// Returns false when no controller is connected.
bool XenonPollPad(PadState* out) {
#if defined(HS_XENON_SDK)
  INPUT_STATE st;
  std::memset(&st, 0, sizeof st);
  if (XamInputGetState(0, 0, &st) != 0) return false;  // 0 == ERROR_SUCCESS; FILL-free: kernel.h:856
  uint16_t b = 0;
  auto map = [&](uint16_t from, uint16_t to) { if (st.gamepad.buttons & from) b |= to; };
  map(INPUT_GAMEPAD_DPAD_UP, pad::Up);   map(INPUT_GAMEPAD_DPAD_DOWN, pad::Down);
  map(INPUT_GAMEPAD_DPAD_LEFT, pad::Left); map(INPUT_GAMEPAD_DPAD_RIGHT, pad::Right);
  map(INPUT_GAMEPAD_START, pad::Start);  map(INPUT_GAMEPAD_BACK, pad::Back);
  map(INPUT_GAMEPAD_A, pad::A); map(INPUT_GAMEPAD_B, pad::B); map(INPUT_GAMEPAD_X, pad::X); map(INPUT_GAMEPAD_Y, pad::Y);
  out->buttons = b;
  out->lx = st.gamepad.thumb_lx;
  out->ly = st.gamepad.thumb_ly;
  return true;
#else
  (void)out;
  return false;
#endif
}

// ---- audio ---------------------------------------------------------------------------------------------------
// IAudio over xsdk_audio_*: one feeder thread fills 256-sample x 6-channel 48 kHz float frames (front L/R only, others
// silent) mixing up to kVoices PCM16 streams, resampled linearly from the baked 32 kHz. Streams are loaded whole at
// PlayStream (largest FtC stream: 60 s = 7.7 MB). The voice table is guarded by a spin flag; the feeder only ever
// holds it for one frame's mix.
#if defined(HS_XENON_SDK)
class XenonAudio final : public IAudio {
 public:
  explicit XenonAudio(IFileSystem& fs) : fs_(fs) {}
  ~XenonAudio() override { if (open_) { xsdk_audio_close(); if (thread_) xsdk_thread_sleep(150); } }
  bool Start() {
    if (!NT_SUCCESS(xsdk_audio_open(0))) return false;
    open_ = true;
    return NT_SUCCESS(xsdk_thread_create(&thread_, 64 * 1024, &XenonAudio::Feed, this));
  }
  int PlayStream(const std::string& path, bool loop, float volume) override {
    std::vector<uint8_t> bytes;
    WavStream ws;
    std::string err;
    if (!fs_.ReadAll(path, &bytes) || !ws.Open(bytes, &err) || ws.channels() < 1 || ws.channels() > 2) return -1;
    Voice v;
    v.pcm.resize(ws.dataBytes() / 2);
    size_t got = ws.Read(reinterpret_cast<uint8_t*>(v.pcm.data()), ws.dataBytes());
    v.pcm.resize(got / 2);
    v.ch = ws.channels(); v.step = double(ws.sampleRate()) / XSDK_AUDIO_RATE_HZ; v.loop = loop; v.vol = volume;
    Lock();
    int h = -1;
    for (int i = 0; i < kVoices; ++i) if (!voices_[i].active) { v.active = true; voices_[i] = std::move(v); h = i + 1; break; }
    Unlock();
    return h;
  }
  void Stop(int h) override { Lock(); if (h >= 1 && h <= kVoices) voices_[h - 1].active = false; Unlock(); }
  void StopAll() override { Lock(); for (auto& v : voices_) v.active = false; Unlock(); }

 private:
  static constexpr int kVoices = 6;
  struct Voice { bool active = false, loop = false; std::vector<int16_t> pcm; int ch = 2; double pos = 0, step = 1; float vol = 1; };
  void Lock() { while (lock_.test_and_set(std::memory_order_acquire)) {} }
  void Unlock() { lock_.clear(std::memory_order_release); }
  static uint32_t Feed(void* ctx) {
    auto* self = static_cast<XenonAudio*>(ctx);
    for (;;) {
      float* frame = nullptr;
      NTSTATUS st = xsdk_audio_next_frame(100, &frame);
      if (st == STATUS_IO_TIMEOUT) continue;
      if (st != STATUS_SUCCESS) return 0;
      self->Mix(frame);
      xsdk_audio_queue_frame();
    }
  }
  void Mix(float* frame) {
    float l[XSDK_AUDIO_FRAME_SAMPLES] = {}, r[XSDK_AUDIO_FRAME_SAMPLES] = {};
    Lock();
    for (auto& v : voices_) {
      if (!v.active) continue;
      const size_t frames = v.pcm.size() / v.ch;
      for (int i = 0; i < XSDK_AUDIO_FRAME_SAMPLES; ++i) {
        size_t i0 = size_t(v.pos);
        if (i0 + 1 >= frames) { if (v.loop && frames > 1) { v.pos -= double(i0); i0 = 0; } else { v.active = false; break; } }
        double f = v.pos - double(i0);
        auto at = [&](size_t fr, int c) { return v.pcm[fr * v.ch + (v.ch == 2 ? c : 0)] / 32768.0f; };
        l[i] += (at(i0, 0) * float(1 - f) + at(i0 + 1, 0) * float(f)) * v.vol;
        r[i] += (at(i0, 1) * float(1 - f) + at(i0 + 1, 1) * float(f)) * v.vol;
        v.pos += v.step;
      }
    }
    Unlock();
    volatile float* out = frame;  // GPU/kernel-shared memory: plain stores, as xsdk's sound sample does
    for (int c = 0; c < XSDK_AUDIO_CHANNELS; ++c)
      for (int i = 0; i < XSDK_AUDIO_FRAME_SAMPLES; ++i) {
        float v = c == XSDK_AUDIO_FRONT_LEFT ? l[i] : c == XSDK_AUDIO_FRONT_RIGHT ? r[i] : 0.0f;
        out[c * XSDK_AUDIO_FRAME_SAMPLES + i] = v > 1 ? 1 : v < -1 ? -1 : v;
      }
  }
  IFileSystem& fs_;
  HANDLE thread_ = 0;
  bool open_ = false;
  std::atomic_flag lock_ = ATOMIC_FLAG_INIT;
  Voice voices_[kVoices];
};
std::unique_ptr<IAudio> CreateXenonAudio(IFileSystem& fs) {
  auto a = std::make_unique<XenonAudio>(fs);
  if (!a->Start()) return nullptr;
  return a;
}
#else
std::unique_ptr<IAudio> CreateXenonAudio(IFileSystem&) { return nullptr; }
#endif

}  // namespace hs
