// platform.h - the only surface the game talks to. Host (Linux/Windows) and Xenon back-ends implement it.
#pragma once
#include <cstdint>
#include <string>
#include <vector>

namespace hs {

struct Image {
  int w = 0, h = 0;
  std::vector<uint8_t> rgba;  // straight alpha, row-major, w*h*4
};
struct Rect { int x = 0, y = 0, w = 0, h = 0; };
using TexId = uint32_t;
constexpr TexId kNoTex = 0;

constexpr uint32_t NextPow2(uint32_t v) { uint32_t p = 1; while (p < v) p <<= 1; return p; }
constexpr uint32_t Rgba(uint8_t r, uint8_t g, uint8_t b, uint8_t a = 255) {
  return (uint32_t(r) << 24) | (uint32_t(g) << 16) | (uint32_t(b) << 8) | a;
}

class IRenderer {
 public:
  virtual ~IRenderer() = default;
  virtual int Width() const = 0;
  virtual int Height() const = 0;
  // Backends must store textures in power-of-two dimensions (Xenon requirement); the image is top-left aligned.
  virtual TexId CreateTexture(const Image& img) = 0;
  virtual void DestroyTexture(TexId id) = 0;
  virtual void Begin(uint32_t clearRgba) = 0;
  virtual void FillRect(Rect dst, uint32_t rgba) = 0;
  virtual void DrawTexture(TexId id, Rect dst, Rect src, uint32_t tintRgba) = 0;
  virtual void End() = 0;  // present
};

class IAudio {
 public:
  virtual ~IAudio() = default;
  virtual int PlayStream(const std::string& wavPath, bool loop, float volume) = 0;  // returns handle or -1
  // Plays from `startSec`, `loops` times (each repeat starts at startSec, like Sound.play). Returns a handle or -1.
  virtual int Play(const std::string& wavPath, double startSec, int loops, float volume) { (void)startSec; return PlayStream(wavPath, loops > 1, volume); }
  virtual void SetVolume(int handle, float volume) { (void)handle; (void)volume; }
  virtual void SetPaused(bool paused) { (void)paused; }
  virtual double Position(int handle) { (void)handle; return -1; }  // seconds heard since Play, 0 while it is still loading, -1 if unknown or over
  // The game says it is running. After the first call, sound holds its place whenever the game has been stuck for kStall seconds.
  static constexpr double kStall = 0.15;
  virtual void Alive() {}
  virtual void Stop(int handle) = 0;
  virtual void StopAll() = 0;
};

class IFileSystem {
 public:
  virtual ~IFileSystem() = default;
  virtual bool ReadAll(const std::string& path, std::vector<uint8_t>* out) = 0;
  // Reads exactly len bytes at off (large packs are streamed, never loaded whole: the console has 512 MB). Default: via ReadAll.
  virtual bool ReadRange(const std::string& path, uint64_t off, size_t len, std::vector<uint8_t>* out) {
    std::vector<uint8_t> all;
    if (!ReadAll(path, &all) || off + len > all.size()) return false;
    out->assign(all.begin() + std::ptrdiff_t(off), all.begin() + std::ptrdiff_t(off + len));
    return true;
  }
  // Must be atomic: write "<path>.temp" then rename (the original did the same with ftc.temp -> ftc.sav).
  virtual bool WriteAtomic(const std::string& path, const std::vector<uint8_t>& data) = 0;
  virtual bool Exists(const std::string& path) = 0;
  virtual bool Remove(const std::string& path) = 0;
  virtual std::vector<std::string> List(const std::string& dir) = 0;  // file names only
  virtual std::string Join(const std::string& a, const std::string& b) = 0;
};

// XInput bit values (identical on Windows and Xbox 360).
namespace pad {
constexpr uint16_t Up = 0x0001, Down = 0x0002, Left = 0x0004, Right = 0x0008, Start = 0x0010, Back = 0x0020,
                   L3 = 0x0040, R3 = 0x0080, LB = 0x0100, RB = 0x0200, A = 0x1000, B = 0x2000, X = 0x4000, Y = 0x8000;
constexpr int kLeftThumbDeadzone = 7849;  // XINPUT_GAMEPAD_LEFT_THUMB_DEADZONE
}  // namespace pad

struct PadState {
  uint16_t buttons = 0;
  int16_t lx = 0, ly = 0;  // -32768..32767, +y = up (XInput convention)
};

// Edge-detected, deadzoned actions derived from PadState. D-pad and left stick both navigate.
struct InputFrame {
  bool up = false, down = false, left = false, right = false;  // press edges (with repeat)
  bool confirm = false, back = false, pause = false, altX = false, altY = false;
};

class InputMapper {
 public:
  InputFrame Update(const PadState& p, double dt);

 private:
  uint16_t prev_ = 0;
  uint16_t dir_ = 0;     // directions currently held (dpad | stick)
  double repeat_ = 0;
  bool dirHeld_ = false;
};

}  // namespace hs
