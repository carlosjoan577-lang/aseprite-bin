// vector.h - the games' own vector art: ShapePack (HVG1 meshes) and TimelinePack (HTL1 display lists).
// Packs are big-endian on disk; every read is byte-wise (no unaligned loads) so the same code runs on Xenon.
#pragma once
#include <array>
#include <cstdint>
#include <deque>
#include <functional>
#include <map>
#include <memory>
#include <mutex>
#include <string>
#include <unordered_map>
#include <unordered_set>
#include <vector>

#include "platform.h"

namespace hs {

// ---------------------------------------------------------------- shapes (HVG1)
struct Paint {  // gradient / bitmap fill descriptor
  uint8_t type = 0;  // 1 linear 2 radial 3 focal 4 bitmap
  uint8_t spread = 0, interp = 0;
  float m[6] = {1, 0, 0, 1, 0, 0};  // gradient/bitmap matrix (twips)
  float focal = 0;
  uint16_t bitmapId = 0xFFFF;
  bool repeat = false, smooth = false;
  struct Stop { uint8_t ratio, r, g, b, a; };
  std::vector<Stop> stops;
};
struct ShapePart {
  uint8_t kind = 0;      // 0 fill, 1 line
  uint8_t fillType = 0;  // 0 solid, 1 paint
  uint16_t paint = 0xFFFF;
  uint8_t rgba[4] = {0, 0, 0, 255};
  std::vector<float> v;        // x,y pairs, twips
  std::vector<uint32_t> idx;   // 3 per triangle
};
struct Shape { float bounds[4] = {0, 0, 0, 0}; std::vector<ShapePart> parts; };

class ShapePack {
 public:
  bool Open(std::vector<uint8_t> bytes, std::string* err);                      // whole pack in memory, version 2 only
  bool OpenFile(class IFileSystem& fs, const std::string& path, std::string* err);  // index in memory, shape blobs streamed on demand
  const Shape* Get(uint16_t id);  // decoded lazily, cached; pointers stay valid until the next Trim()
  void Trim(size_t maxBytes = 48u << 20);  // call between frames: above maxBytes, forgets the shapes used longest ago
  // Reading ahead. NextBatch and ReadBatch only look at the index, so the loader thread may call them at any time.
  struct Loaded { uint16_t id = 0; std::unique_ptr<Shape> shape; };
  void SetLoader(class ShapeLoader* l) { loader_ = l; }
  void Prefetch(uint16_t id);                     // have it ready soon; nothing without a loader
  void Pin(uint16_t id) { if (loader_) { pinned_.insert(id); Prefetch(id); } }  // and never forget it
  void Preload(const std::vector<uint16_t>& ids);  // have them ready now, in as few reads as possible
  std::vector<uint16_t> NextBatch(uint16_t first, std::vector<uint16_t> ids) const;  // the part of ids one read with `first` covers
  void ReadBatch(const std::vector<uint16_t>& ids, std::vector<Loaded>* out) const;
  void Adopt(Loaded s);
  bool Cached(uint16_t id) const { return cache_.count(id) != 0; }
  void SetResident(uint16_t id, bool on) { if (on) resident_.insert(id); else resident_.erase(id); }  // the GPU holds its mesh: no need to read it again
  bool BoundsOf(uint16_t id, float out[4]) const { auto it = index_.find(id); if (it == index_.end()) return false; for (int i = 0; i < 4; ++i) out[i] = it->second.bounds[i]; return true; }  // no decode
  const Paint& GetPaint(uint16_t i) const { return paints_[i]; }
  bool Has(uint16_t id) const { return index_.count(id) != 0; }
  size_t ShapeCount() const { return index_.size(); }
  void AddImage(uint16_t id, Image img) { images_[id] = std::move(img); }
  const Image* GetImage(uint16_t id) const { auto it = images_.find(id); return it == images_.end() ? nullptr : &it->second; }
  uint16_t MorphShape(uint16_t ch, uint16_t ratio) const;  // nearest baked step, 0 if none
 private:
  std::vector<uint8_t> b_;
  struct Ent { float bounds[4]; uint32_t off; uint32_t size; uint32_t raw; uint16_t at; };  // version 3: where its block is, and its place in it
  bool ParseHeader(const uint8_t* d, size_t n, uint32_t* morphOff, std::string* err);
  static std::unique_ptr<Shape> Decode(const uint8_t* d, size_t n, const Ent& e);
  const Shape* Keep(uint16_t id, std::unique_ptr<Shape> s);
  // Version 3 (tools/pack_shapes.py): neighbours in the file share a deflated block, unpacked here into the shapes of version 2.
  struct Block { uint32_t off = 0; std::vector<uint8_t> b; std::vector<uint32_t> at; };
  static std::shared_ptr<const Block> OpenBlock(const uint8_t* d, const Ent& e);
  std::shared_ptr<const Block> Held(uint32_t off) const;
  void Hold(std::shared_ptr<const Block> b) const;
  static constexpr size_t kBlocks = 24;           // the last ones used, some 64 KB each
  uint32_t version_ = 2;
  mutable std::mutex hold_; mutable std::vector<std::shared_ptr<const Block>> blocks_;  // newest last; both threads read
  class IFileSystem* fs_ = nullptr; std::string path_;
  std::unordered_map<uint16_t, Ent> index_;
  std::vector<Paint> paints_;
  std::unordered_map<uint16_t, Image> images_;  // straight-alpha RGBA bitmaps used by bitmap fills
  std::unordered_map<uint16_t, std::vector<std::pair<uint16_t, uint16_t>>> morphs_;
  struct Entry { std::unique_ptr<Shape> shape; size_t bytes = 0; uint32_t used = 0; };
  std::unordered_map<uint16_t, Entry> cache_;
  std::unordered_set<uint16_t> resident_, pinned_;
  class ShapeLoader* loader_ = nullptr;
  size_t cacheBytes_ = 0; uint32_t clock_ = 0;
};

// ---------------------------------------------------------------- timelines (HTL1)
struct Filter { uint8_t type = 0; std::vector<float> v; };
struct Place {
  uint16_t depth = 0, flags = 0, ch = 0, ratio = 0, clip = 0;
  float m[6] = {1, 0, 0, 1, 0, 0};
  float cx[8] = {1, 1, 1, 1, 0, 0, 0, 0};
  int32_t name = -1;
  uint8_t blend = 0, visible = 1;
  std::vector<Filter> filters;
};
struct Cmd { uint16_t frame = 0; uint8_t op = 0; uint16_t depth = 0; uint16_t a = 0, b = 0; uint32_t bytes = 0; Place p; };
enum CharType : uint8_t { kCharNone = 0, kCharShape = 1, kCharSprite = 2, kCharMorph = 3, kCharText = 4, kCharEdit = 5, kCharButton = 6, kCharBitmap = 7, kCharSound = 8, kCharFont = 9 };
struct SpriteDef {
  uint16_t id = 0, frames = 1;
  std::vector<std::pair<std::string, uint16_t>> labels;
  std::vector<Cmd> cmds;                 // sorted by frame (file order)
  std::vector<uint32_t> frameStart;      // frameStart[f] = first cmd index with frame >= f (size frames+2)
};
class TimelinePack {
 public:
  bool Open(std::vector<uint8_t> bytes, std::string* err);  // keeps the packed bytes; sprites are decoded on first use
  const SpriteDef* Sprite(uint16_t id) const;
  void Trim(const std::function<bool(const SpriteDef*)>& inUse);  // forgets decoded sprites nobody references
  CharType TypeOf(uint16_t id) const { auto it = types_.find(id); return it == types_.end() ? kCharNone : it->second; }
  const std::string& Str(int32_t i) const { static const std::string e; return i < 0 || size_t(i) >= strs_.size() ? e : strs_[size_t(i)]; }
  float fps() const { return fps_; }
  float stage[2] = {0, 0};
 private:
  float fps_ = 24;
  std::vector<std::string> strs_;
  std::unordered_map<uint16_t, CharType> types_;
  std::vector<uint8_t> b_;
  std::unordered_map<uint16_t, uint32_t> at_;                                     // sprite record offsets
  mutable std::unordered_map<uint16_t, std::unique_ptr<SpriteDef>> sprites_;
};

// ---------------------------------------------------------------- canvas (desktop verification)
struct Canvas { int w = 0, h = 0; std::vector<float> px; /* premultiplied RGBA */ Canvas(int W = 0, int H = 0) : w(W), h(H), px(size_t(W) * H * 4, 0.f) {} };
std::vector<uint8_t> CanvasToRgba8(const Canvas& c);

}  // namespace hs
