// mixer.h - software mixer behind IAudio: streams the baked IMA ADPCM files a few blocks ahead, so no file is ever held whole.
// Three callers: the game thread (Play/Stop/...), one loader thread (Pump, does the file reads), one audio thread (Mix).
#pragma once
#include <atomic>
#include <memory>
#include <string>
#include <vector>

#include "platform.h"

namespace hs {

// One mono/stereo IMA ADPCM block (Microsoft layout) -> interleaved PCM16; returns samples per channel.
int DecodeImaBlock(const uint8_t* block, size_t size, int channels, int16_t* out);

class Mixer final : public IAudio {
 public:
  Mixer(IFileSystem& fs, int rate) : fs_(fs), rate_(rate) {}
  int PlayStream(const std::string& path, bool loop, float volume) override { return Play(path, 0, loop ? 0x7FFFFFFF : 1, volume); }
  int Play(const std::string& path, double startSec, int loops, float volume) override;
  void SetVolume(int handle, float volume) override;
  void Stop(int handle) override;
  void StopAll() override;
  void SetPaused(bool p) override { paused_.store(p); }
  double Position(int handle) override;
  void Alive() override { beat_.store(0); }

  bool Pump();                                // loader thread: true if it read something
  void Mix(float* left, float* right, int n);  // audio thread: adds nothing outside [-1, 1]
  int Active();

 private:
  static constexpr int kVoices = 24, kChunks = 4, kChunkBlocks = 16;  // 4 chunks of 16 KB = about 2 s of stereo
  struct Chunk { std::vector<uint8_t> data; };
  struct Voice {
    int id = 0; std::string path; bool used = false, opened = false, failed = false, eof = false; float volume = 1; double start = 0; int loops = 1;
    uint32_t dataOff = 0, dataSize = 0, block = 0, blocks = 0, perBlock = 0, samples = 0; int ch = 0, rate = 0;
    uint32_t nextRead = 0;                    // next block to read, loops included
    std::vector<Chunk> q;                     // blocks read ahead
    uint32_t chunkPos = 0;                    // byte position inside q.front()
    std::vector<int16_t> pcm; int have = 0; double pos = 0; uint32_t skip = 0, playBlock = 0; uint64_t heard = 0;
  };
  bool Header(Voice* v);
  bool NextBlock(Voice& v);
  void Lock() { while (lock_.test_and_set(std::memory_order_acquire)) {} }
  void Unlock() { lock_.clear(std::memory_order_release); }

  IFileSystem& fs_;
  const int rate_;
  std::atomic_flag lock_ = ATOMIC_FLAG_INIT;
  std::atomic<bool> paused_{false};
  std::atomic<int> beat_{-1};                 // samples mixed since Alive(), -1 before the first call
  bool held_ = false;                         // audio thread only
  int next_ = 1;
  Voice v_[kVoices];
};

}  // namespace hs
