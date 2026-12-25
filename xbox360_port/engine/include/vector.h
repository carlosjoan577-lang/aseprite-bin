// vector.h - route B: the games' own vector art. ShapePack (HVG1 meshes), TimelinePack (HTL1 display lists), VectorPlayer
// (Flash timeline semantics) and a software rasteriser used on the desktop to verify output against ffdec renders.
// Packs are big-endian on disk; every read is byte-wise (no unaligned loads) so the same code runs on Xenon.
#pragma once
#include <array>
#include <cstdint>
#include <deque>
#include <functional>
#include <map>
#include <memory>
#include <string>
#include <unordered_map>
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
  bool Open(std::vector<uint8_t> bytes, std::string* err);                      // whole pack in memory
  bool OpenFile(class IFileSystem& fs, const std::string& path, std::string* err);  // index in memory, shape blobs streamed on demand
  const Shape* Get(uint16_t id);  // decoded lazily, cached; pointers stay valid until the next Trim()
  void Trim(size_t maxBytes = 48u << 20);  // call between frames: drops the decoded-shape cache when it exceeds maxBytes
  bool BoundsOf(uint16_t id, float out[4]) const { auto it = index_.find(id); if (it == index_.end()) return false; for (int i = 0; i < 4; ++i) out[i] = it->second.bounds[i]; return true; }  // no decode
  const Paint& GetPaint(uint16_t i) const { return paints_[i]; }
  size_t ShapeCount() const { return index_.size(); }
  void AddImage(uint16_t id, Image img) { images_[id] = std::move(img); }
  const Image* GetImage(uint16_t id) const { auto it = images_.find(id); return it == images_.end() ? nullptr : &it->second; }
  uint16_t MorphShape(uint16_t ch, uint16_t ratio) const;  // nearest baked step, 0 if none
 private:
  std::vector<uint8_t> b_;
  struct Ent { float bounds[4]; uint32_t off; uint32_t size; };
  bool ParseHeader(const uint8_t* d, size_t n, uint32_t* morphOff, std::string* err);
  const Shape* Decode(const uint8_t* d, size_t n, uint16_t id, const Ent& e);
  class IFileSystem* fs_ = nullptr; std::string path_;
  std::unordered_map<uint16_t, Ent> index_;
  std::vector<Paint> paints_;
  std::unordered_map<uint16_t, Image> images_;  // straight-alpha RGBA bitmaps used by bitmap fills
  std::unordered_map<uint16_t, std::vector<std::pair<uint16_t, uint16_t>>> morphs_;
  std::unordered_map<uint16_t, std::unique_ptr<Shape>> cache_;
  size_t cacheBytes_ = 0;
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

// ---------------------------------------------------------------- player
class VectorPlayer;
struct Inst {
  uint16_t ch = 0, depth = 0, ratio = 0, clip = 0, frame = 1;
  CharType type = kCharNone;
  const SpriteDef* def = nullptr;
  float m[6] = {1, 0, 0, 1, 0, 0};
  float cx[8] = {1, 1, 1, 1, 0, 0, 0, 0};
  std::string name;
  uint8_t blend = 0;
  bool visible = true, playing = true;
  uint32_t born = 0;  // player tick of creation: a clip does not advance on the tick that created it
  uint64_t uid = 0;   // unique for the player's lifetime; scripts/handlers refer to clips by uid, never by pointer
  Inst* parent = nullptr;
  std::map<std::string, std::string> vars;  // script-visible fields set by the host (e.g. failwordLabel)
  bool disabled = false, selected = false;  // MovieClip.disabled / .selected as used by Helpers.CreateButton
  std::vector<Filter> filters;
  std::map<uint16_t, std::unique_ptr<Inst>> kids;  // depth -> instance
  VectorPlayer* owner = nullptr;
  ~Inst();
  Inst* Child(const std::string& n) const;
};

class VectorPlayer {
 public:
  using EnterHook = std::function<void(Inst&, uint16_t frame)>;  // a clip entered `frame`: run that frame's script
  VectorPlayer(TimelinePack& tl) : tl_(tl) {}
  ~VectorPlayer() { root_.reset(); }
  // Instantiates `sprite` at the origin (frame 1 applied, its script queued) and returns it.
  Inst* Start(uint16_t sprite);
  // One timeline frame: every clip that is playing advances (parents first, clips created this tick wait), then queued frame
  // scripts run through the hook (scripts may goto/stop/replace clips; their follow-up enter events are queued and drained too).
  void Tick();
  void SetEnterHook(EnterHook h) { hook_ = std::move(h); }
  void RunQueued();
  void ClearQueue() { queue_.clear(); }
  // gotoAndStop semantics: rebuilds the display list as of `frame`, keeping clips whose depth+character still match. No hook call.
  void GotoFrame(Inst& i, uint16_t frame);
  void Enter(Inst& i, uint16_t frame) { queue_.push_back({i.uid, frame}); }  // schedule i's frame script (after a script-driven goto)
  bool LabelFrame(const Inst& i, const std::string& label, uint16_t* frame) const;
  Inst* Find(uint64_t uid) const { auto it = live_.find(uid); return it == live_.end() ? nullptr : it->second; }
  // "this.a.b" / "a.b" / "parent.x" relative to `from`; nullptr if any step is missing.
  Inst* Resolve(Inst& from, const std::string& path) const;
  Inst* root() { return root_.get(); }
  // Overlay clips sit above the root (fail screen, map, panels) like children added to the Main sprite. Cleared by Start().
  Inst* PushOverlay(uint16_t sprite);
  void ClearOverlays() { overlays_.clear(); }
  const std::vector<std::unique_ptr<Inst>>& overlays() const { return overlays_; }
  bool IsOverlay(const Inst* i) const { while (i && i->parent) i = i->parent; for (auto& o : overlays_) if (o.get() == i) return true; return false; }
  TimelinePack& tl() { return tl_; }
  uint32_t tick() const { return tick_; }
  void Unreg(uint64_t uid) { live_.erase(uid); }

 private:
  void Apply(Inst& i, const Cmd& c);
  void Step(Inst& i);
  void Build(Inst& i, uint16_t frame);
  std::unique_ptr<Inst> Make(uint16_t ch, const Place* p, Inst* parent);
  TimelinePack& tl_;
  std::unique_ptr<Inst> root_;
  std::vector<std::unique_ptr<Inst>> overlays_;
  uint32_t tick_ = 0;
  uint64_t nextUid_ = 1;
  std::unordered_map<uint64_t, Inst*> live_;
  std::deque<std::pair<uint64_t, uint16_t>> queue_;
  EnterHook hook_;
};

// Union of the shapes under `i` in canvas pixels (zoom as in RenderInst); false if empty.
bool InstBounds(const Inst& i, ShapePack& shapes, float zoom, float out[4]);

// ---------------------------------------------------------------- software rasteriser (desktop verification)
struct Canvas { int w = 0, h = 0; std::vector<float> px; /* premultiplied RGBA */ Canvas(int W = 0, int H = 0) : w(W), h(H), px(size_t(W) * H * 4, 0.f) {} };
void RenderInst(const Inst& root, ShapePack& shapes, const TimelinePack& tl, Canvas& c, float zoom);
std::vector<uint8_t> CanvasToRgba8(const Canvas& c);

}  // namespace hs
