// vector.h - route B: the games' own vector art. ShapePack (HVG1 meshes), TimelinePack (HTL1 display lists), VectorPlayer
// (Flash timeline semantics) and a software rasteriser used on the desktop to verify output against ffdec renders.
// Packs are big-endian on disk; every read is byte-wise (no unaligned loads) so the same code runs on Xenon.
#pragma once
#include <array>
#include <cstdint>
#include <map>
#include <memory>
#include <string>
#include <unordered_map>
#include <vector>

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
  bool Open(std::vector<uint8_t> bytes, std::string* err);
  const Shape* Get(uint16_t id);  // decoded lazily, cached
  const Paint& GetPaint(uint16_t i) const { return paints_[i]; }
  size_t ShapeCount() const { return index_.size(); }
  uint16_t MorphShape(uint16_t ch, uint16_t ratio) const;  // nearest baked step, 0 if none
 private:
  std::vector<uint8_t> b_;
  struct Ent { float bounds[4]; uint32_t off; };
  std::unordered_map<uint16_t, Ent> index_;
  std::vector<Paint> paints_;
  std::unordered_map<uint16_t, std::vector<std::pair<uint16_t, uint16_t>>> morphs_;
  std::unordered_map<uint16_t, std::unique_ptr<Shape>> cache_;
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
  bool Open(const std::vector<uint8_t>& bytes, std::string* err);
  const SpriteDef* Sprite(uint16_t id) const { auto it = sprites_.find(id); return it == sprites_.end() ? nullptr : &it->second; }
  CharType TypeOf(uint16_t id) const { auto it = types_.find(id); return it == types_.end() ? kCharNone : it->second; }
  const std::string& Str(int32_t i) const { static const std::string e; return i < 0 || size_t(i) >= strs_.size() ? e : strs_[size_t(i)]; }
  float fps() const { return fps_; }
  float stage[2] = {0, 0};
 private:
  float fps_ = 24;
  std::vector<std::string> strs_;
  std::unordered_map<uint16_t, CharType> types_;
  std::unordered_map<uint16_t, SpriteDef> sprites_;
};

// ---------------------------------------------------------------- player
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
  std::vector<Filter> filters;
  std::map<uint16_t, std::unique_ptr<Inst>> kids;  // depth -> instance
  Inst* Child(const std::string& n);
};

class VectorPlayer {
 public:
  VectorPlayer(TimelinePack& tl) : tl_(tl) {}
  // Instantiates `sprite` at the origin (frame 1 applied) and returns it.
  Inst* Start(uint16_t sprite);
  void Tick();                       // advance every playing clip one frame (children first), apply that frame's commands
  void GotoFrame(Inst& i, uint16_t frame);  // gotoAndStop semantics (display list rebuilt, matching depths/chars kept)
  Inst* root() { return root_.get(); }
  TimelinePack& tl() { return tl_; }
 private:
  void Apply(Inst& i, const Cmd& c);
  void Step(Inst& i);
  void Build(Inst& i, uint16_t frame);
  std::unique_ptr<Inst> Make(uint16_t ch, const Place* p);
  TimelinePack& tl_;
  std::unique_ptr<Inst> root_;
  uint32_t tick_ = 0;
};

// ---------------------------------------------------------------- software rasteriser (desktop verification)
struct Canvas { int w = 0, h = 0; std::vector<float> px; /* premultiplied RGBA */ Canvas(int W = 0, int H = 0) : w(W), h(H), px(size_t(W) * H * 4, 0.f) {} };
void RenderInst(const Inst& root, ShapePack& shapes, const TimelinePack& tl, Canvas& c, float zoom);
std::vector<uint8_t> CanvasToRgba8(const Canvas& c);

}  // namespace hs
