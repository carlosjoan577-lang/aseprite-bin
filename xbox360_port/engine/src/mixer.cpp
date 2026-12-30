#include "mixer.h"

#include <algorithm>
#include <cmath>

namespace hs {
namespace {
const int16_t kStep[89] = {7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767};
const int8_t kIndex[8] = {-1, -1, -1, -1, 2, 4, 6, 8};
uint32_t L32(const uint8_t* p) { return uint32_t(p[0]) | uint32_t(p[1]) << 8 | uint32_t(p[2]) << 16 | uint32_t(p[3]) << 24; }
uint32_t L16(const uint8_t* p) { return uint32_t(p[0]) | uint32_t(p[1]) << 8; }
}  // namespace

int DecodeImaBlock(const uint8_t* b, size_t size, int ch, int16_t* out) {
  if (ch < 1 || ch > 2 || size < size_t(ch) * 4) return 0;
  int pred[2] = {0, 0}, idx[2] = {0, 0};
  for (int c = 0; c < ch; ++c) { pred[c] = int16_t(L16(b + c * 4)); idx[c] = std::min<int>(b[c * 4 + 2], 88); out[c] = int16_t(pred[c]); }
  const size_t groups = (size - size_t(ch) * 4) / (size_t(ch) * 4); const uint8_t* p = b + ch * 4;
  for (size_t g = 0; g < groups; ++g) for (int c = 0; c < ch; ++c) for (int k = 0; k < 8; ++k) {
    const int nib = (p[(g * size_t(ch) + size_t(c)) * 4 + size_t(k / 2)] >> ((k & 1) * 4)) & 15, st = kStep[idx[c]];
const int d = ((nib & 7) * 2 + 1) * st >> 3;
    pred[c] = std::clamp(pred[c] + (nib & 8 ? -d : d), -32768, 32767); idx[c] = std::clamp(idx[c] + kIndex[nib & 7], 0, 88);
    out[(1 + g * 8 + size_t(k)) * size_t(ch) + size_t(c)] = int16_t(pred[c]);
  }
  return int(1 + groups * 8);
}

int Mixer::Play(const std::string& path, double start, int loops, float volume) {
  Voice v; v.path = path; v.used = true; v.start = std::max(0.0, start); v.loops = std::max(1, loops); v.volume = volume;
  Lock(); int slot = -1; for (int i = 0; i < kVoices && slot < 0; ++i) if (!v_[i].used) slot = i;
  int id = -1; if (slot >= 0) { v.id = id = next_; next_ = next_ >= 0x3FFFFFFF ? 1 : next_ + 1; std::swap(v_[slot], v); }
  Unlock(); return id;  // the old voice's buffers are freed here, outside the lock
}
void Mixer::SetVolume(int h, float vol) { Lock(); for (Voice& v : v_) if (v.used && v.id == h) v.volume = vol; Unlock(); }
void Mixer::Stop(int h) { Voice dead; Lock(); for (Voice& v : v_) if (v.used && v.id == h) { std::swap(v, dead); break; } Unlock(); }
void Mixer::StopAll() { Voice dead[kVoices]; Lock(); for (int i = 0; i < kVoices; ++i) if (v_[i].used) std::swap(v_[i], dead[i]); Unlock(); }
double Mixer::Position(int h) { double p = -1; Lock(); for (Voice& v : v_) if (v.used && v.id == h) p = double(v.heard) / rate_; Unlock(); return p; }
int Mixer::Active() { int n = 0; Lock(); for (Voice& v : v_) n += v.used; Unlock(); return n; }

bool Mixer::Header(Voice* v) {  // RIFF walk over the first bytes; our baker writes fmt, fact, data in the first block of the file
  std::vector<uint8_t> h; size_t n = 4096; while (n >= 64 && !fs_.ReadRange(v->path, 0, n, &h)) n /= 4;
  if (h.size() < 44 || L32(&h[0]) != 0x46464952 || L32(&h[8]) != 0x45564157) return false;
  bool fmt = false; uint32_t facts = 0;
  for (size_t p = 12; p + 8 <= h.size();) {
    const uint32_t id = L32(&h[p]), len = L32(&h[p + 4]); const uint8_t* d = &h[p + 8];
    if (id == 0x20746D66 && p + 28 <= h.size()) { if (L16(d) != 0x11) return false; v->ch = int(L16(d + 2)); v->rate = int(L32(d + 4)); v->block = L16(d + 12); fmt = v->ch >= 1 && v->ch <= 2 && v->rate > 0 && v->block > size_t(v->ch) * 4; }
    else if (id == 0x74636166 && p + 12 <= h.size()) facts = L32(d);
    else if (id == 0x61746164) { if (!fmt) return false; v->dataOff = uint32_t(p + 8); v->dataSize = len; v->blocks = (len + v->block - 1) / v->block; v->perBlock = (v->block - uint32_t(v->ch) * 4) / (uint32_t(v->ch) * 4) * 8 + 1; v->samples = v->blocks * v->perBlock; if (facts && facts < v->samples) v->samples = facts; return v->blocks > 0; }
    p += 8 + len + (len & 1);
  }
  return false;
}

bool Mixer::Pump() {
  bool did = false;
  for (int i = 0; i < kVoices; ++i) {
    Lock(); Voice& s = v_[i]; const bool want = s.used && !s.failed && !s.eof && (!s.opened || s.q.size() < size_t(kChunks)); if (!want) { Unlock(); continue; }
    Voice v; v.id = s.id; v.path = s.path; v.opened = s.opened; v.start = s.start; v.loops = s.loops; v.dataOff = s.dataOff; v.dataSize = s.dataSize; v.block = s.block; v.blocks = s.blocks; v.perBlock = s.perBlock; v.samples = s.samples; v.ch = s.ch; v.rate = s.rate; v.nextRead = s.nextRead; v.skip = s.skip; v.playBlock = s.playBlock; Unlock();
    did = true; bool ok = true; Chunk c;
    if (!v.opened) {
      ok = Header(&v); if (ok) { uint64_t at = uint64_t(v.start * v.rate); if (at >= v.samples) ok = false; else { v.nextRead = v.playBlock = uint32_t(at / v.perBlock); v.skip = uint32_t(at % v.perBlock); } }
    }
    bool eof = false;
    if (ok) {
      const uint32_t n = std::min<uint32_t>(kChunkBlocks, v.blocks - v.nextRead); const uint32_t off = v.nextRead * v.block, len = std::min(n * v.block, v.dataSize - off);
      ok = fs_.ReadRange(v.path, uint64_t(v.dataOff) + off, len, &c.data); v.nextRead += n;
      if (v.nextRead >= v.blocks) { if (v.loops > 1) { --v.loops; v.nextRead = std::min(uint32_t(uint64_t(v.start * v.rate) / v.perBlock), v.blocks - 1); } else eof = true; }
    }
    Lock();
    if (s.used && s.id == v.id) {
      if (!ok) { s.failed = true; s.used = false; }
      else { if (!s.opened) { s.dataOff = v.dataOff; s.dataSize = v.dataSize; s.block = v.block; s.blocks = v.blocks; s.perBlock = v.perBlock; s.samples = v.samples; s.ch = v.ch; s.rate = v.rate; s.skip = v.skip; s.playBlock = v.playBlock; s.pcm.resize(size_t(v.perBlock) * size_t(v.ch) + 2); s.opened = true; } s.nextRead = v.nextRead; s.loops = v.loops; s.eof = eof; s.q.push_back(std::move(c)); }
    }
    Unlock();
  }
  return did;
}

// Decodes the next block into pcm, keeping the last frame in front so interpolation runs across blocks.
bool Mixer::NextBlock(Voice& v) {
  if (v.q.empty()) return false;
  std::vector<uint8_t>& d = v.q.front().data; const size_t n = std::min<size_t>(v.block, d.size() - v.chunkPos); const size_t ch = size_t(v.ch);
  int16_t last[2] = {0, 0}; if (v.have) for (size_t c = 0; c < ch; ++c) last[c] = v.pcm[size_t(v.have - 1) * ch + c];
  int got = DecodeImaBlock(&d[v.chunkPos], n, v.ch, v.pcm.data() + ch); uint32_t end = v.samples - std::min(v.samples, v.playBlock * v.perBlock); got = int(std::min<uint32_t>(uint32_t(got), end));
  if (!v.have) for (size_t c = 0; c < ch; ++c) last[c] = v.pcm[ch + c];
  for (size_t c = 0; c < ch; ++c) v.pcm[c] = last[c];
  v.pos = (v.have ? std::max(0.0, v.pos - double(v.have - 1)) : 1.0) + double(v.skip);  // index 0 is the previous block's last frame
  v.have = got + 1; v.skip = 0;
  if (++v.playBlock >= v.blocks) { const uint64_t at = uint64_t(v.start * v.rate); v.playBlock = std::min(uint32_t(at / v.perBlock), v.blocks - 1); v.skip = uint32_t(at % v.perBlock); }
  v.chunkPos += uint32_t(n); if (v.chunkPos >= d.size()) { v.q.erase(v.q.begin()); v.chunkPos = 0; }
  return true;
}

void Mixer::Mix(float* l, float* r, int n) {
  std::fill(l, l + n, 0.f); std::fill(r, r + n, 0.f); if (paused_.load()) return;
  int b = beat_.load(); while (b >= 0 && !beat_.compare_exchange_weak(b, std::min(b, 1 << 28) + n)) {}
  const bool hold = b > int(kStall * rate_), was = held_; held_ = hold; if (hold && was) return;  // the game is stuck: wait for it, or the picture falls behind
  Lock();
  for (Voice& v : v_) {
    if (!v.used || !v.opened) continue;
    const double step = double(v.rate) / rate_; const size_t ch = size_t(v.ch); const float g = v.volume / 32768.f;
    for (int i = 0; i < n; ++i) {
      while (v.pos >= double(v.have - 1)) if (!NextBlock(v)) { if (v.eof) v.used = false; break; }
      if (!v.used || v.pos >= double(v.have - 1)) break;  // finished, or the loader is late: resume where we are
      const size_t k = size_t(v.pos); const float f = float(v.pos - double(k)); const int16_t* a = &v.pcm[k * ch]; const size_t c1 = ch - 1;
      l[i] += (float(a[0]) + float(a[ch] - a[0]) * f) * g; r[i] += (float(a[c1]) + float(a[ch + c1] - a[c1]) * f) * g; v.pos += step; ++v.heard;
    }
  }
  Unlock();
  if (hold != was) for (int i = 0; i < n; ++i) { const float k = float(hold ? n - i : i) / float(n); l[i] *= k; r[i] *= k; }  // no click at either end
  for (int i = 0; i < n; ++i) { l[i] = std::clamp(l[i], -1.f, 1.f); r[i] = std::clamp(r[i], -1.f, 1.f); }
}
}  // namespace hs
