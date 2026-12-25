// assets.h - frame index + LRU texture cache, bitmap font, WAV streaming reader.
#pragma once
#include <cstdint>
#include <list>
#include <map>
#include <string>
#include <unordered_map>
#include <vector>

#include "platform.h"

namespace hs {

// Decodes a PNG (stb_image) into straight-alpha RGBA. false on failure.
bool DecodePng(const std::vector<uint8_t>& bytes, Image* out);

// Produces a frame image on demand (vector renderer) in place of a baked PNG.
class IFrameSource {
 public:
  virtual ~IFrameSource() = default;
  virtual bool Has(uint32_t symbol) const = 0;
  virtual uint32_t FrameCount(uint32_t symbol) const = 0;
  virtual bool Render(uint32_t symbol, uint32_t frame, Image* out) = 0;
};

// <root>/frames/<symbol>/<n>.png  ->  sorted frame numbers per symbol.
class FrameIndex {
 public:
  void Scan(IFileSystem& fs, const std::string& framesRoot);
  // Highest baked frame <= wanted (a held frame); 0 if none.
  uint32_t Resolve(uint32_t symbol, uint32_t wanted) const;
  void SetSource(IFrameSource* s) { src_ = s; }
  bool Has(uint32_t symbol) const { return (src_ && src_->Has(symbol)) || frames_.count(symbol) != 0; }
  size_t SymbolCount() const { return frames_.size(); }

 private:
  std::unordered_map<uint32_t, std::vector<uint32_t>> frames_;
  IFrameSource* src_ = nullptr;
};

// Budgeted by *power-of-two* texture bytes, because that is what the console actually allocates.
class TextureCache {
 public:
  TextureCache(IRenderer& r, IFileSystem& fs, std::string framesRoot, size_t budgetBytes)
      : r_(r), fs_(fs), root_(std::move(framesRoot)), budget_(budgetBytes) {}
  ~TextureCache() { Clear(); }
  void SetSource(IFrameSource* s) { src_ = s; }
  TexId Get(uint32_t symbol, uint32_t frame, int* w = nullptr, int* h = nullptr);
  void Clear();
  size_t BytesUsed() const { return used_; }
  size_t Entries() const { return map_.size(); }

 private:
  struct Entry { TexId tex; size_t bytes; int w, h; std::list<uint64_t>::iterator lru; };
  IRenderer& r_;
  IFileSystem& fs_;
  std::string root_;
  IFrameSource* src_ = nullptr;
  size_t budget_, used_ = 0;
  std::unordered_map<uint64_t, Entry> map_;
  std::list<uint64_t> order_;  // front = most recent
};

// Baked by tools/bake_font.py: 'HFN1' big-endian metrics + PNG atlas.
class BitmapFont {
 public:
  bool Load(IFileSystem& fs, IRenderer& r, const std::string& bmfPath, const std::string& atlasPath, std::string* err);
  void Draw(IRenderer& r, const std::string& utf8, int x, int y, float scale, uint32_t rgba) const;
  int Measure(const std::string& utf8, float scale) const;
  int LineHeight() const { return lineH_; }

 private:
  struct Glyph { uint16_t x, y, w, h; int16_t xoff, yoff; uint16_t adv; };
  std::unordered_map<uint32_t, Glyph> g_;
  TexId atlas_ = kNoTex;
  int lineH_ = 0;
};

// Streams 16-bit PCM from a RIFF/WAVE file in chunks; converts to host order (Xenon: byte swap).
class WavStream {
 public:
  bool Open(const std::vector<uint8_t>& fileBytes, std::string* err);  // keeps a view into fileBytes' copy
  // Fills up to maxBytes of host-order PCM; returns bytes written (0 at end).
  size_t Read(uint8_t* dst, size_t maxBytes);
  void Rewind() { pos_ = 0; }
  int channels() const { return channels_; }
  int sampleRate() const { return rate_; }
  size_t dataBytes() const { return size_; }

 private:
  std::vector<uint8_t> bytes_;
  size_t dataOff_ = 0, size_ = 0, pos_ = 0;
  int channels_ = 0, rate_ = 0;
};

}  // namespace hs
