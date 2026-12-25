// vector_frames.h - IFrameSource backed by the vector packs: renders (symbol, frame) of a sprite with the VectorPlayer exactly
// like the ffdec-baked PNGs it replaces (nested clips run on the parent's clock). Desktop path = software rasteriser.
#pragma once
#include <list>
#include <map>
#include <memory>
#include <string>

#include "assets.h"
#include "vector.h"

namespace hs {

class VectorFrames : public IFrameSource {
 public:
  VectorFrames(float zoom, int w, int h) : zoom_(zoom), w_(w), h_(h) {}
  bool Open(IFileSystem& fs, const std::string& dir, std::string* err);  // <dir>/shapes.hvg + timeline.htl
  bool Has(uint32_t symbol) const override;
  uint32_t FrameCount(uint32_t symbol) const override;
  bool Render(uint32_t symbol, uint32_t frame, Image* out) override;
  TimelinePack& timeline() { return tl_; }
  ShapePack& shapes() { return shapes_; }

 private:
  struct Run { std::unique_ptr<VectorPlayer> player; Inst* root = nullptr; uint32_t at = 0; };
  Run* RunFor(uint32_t symbol);
  float zoom_; int w_, h_;
  TimelinePack tl_; ShapePack shapes_;
  std::map<uint32_t, Run> runs_;
  std::list<uint32_t> order_;
};

}  // namespace hs
