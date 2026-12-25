#include "vector_frames.h"

#include <cstdlib>
#include <cstring>

namespace hs {

bool VectorFrames::Open(IFileSystem& fs, const std::string& dir, std::string* err) {
  std::vector<uint8_t> b;
  if (!fs.ReadAll(fs.Join(dir, "timeline.htl"), &b)) { if (err) *err = "vector packs missing in " + dir; return false; }
  if (!(shapes_.OpenFile(fs, fs.Join(dir, "shapes.hvg"), err) && tl_.Open(b, err))) return false;
  std::string idir = fs.Join(dir, "images");  // optional: <id>.png, exported by tools/bake_images.py
  for (const std::string& f : fs.List(idir)) {
    char* e = nullptr; unsigned long id = std::strtoul(f.c_str(), &e, 10);
    if (!e || std::strcmp(e, ".png") != 0 || id > 0xFFFF) continue;
    std::vector<uint8_t> bytes; Image img;
    if (fs.ReadAll(fs.Join(idir, f), &bytes) && DecodePng(bytes, &img)) shapes_.AddImage(uint16_t(id), std::move(img));
  }
  return true;
}

bool VectorFrames::Has(uint32_t s) const { return s < 0xFFFF && tl_.Sprite(uint16_t(s)) != nullptr; }
uint32_t VectorFrames::FrameCount(uint32_t s) const { const SpriteDef* d = s < 0xFFFF ? tl_.Sprite(uint16_t(s)) : nullptr; return d ? d->frames : 0; }

VectorFrames::Run* VectorFrames::RunFor(uint32_t symbol) {
  auto it = runs_.find(symbol);
  if (it != runs_.end()) { order_.remove(symbol); order_.push_front(symbol); return &it->second; }
  if (runs_.size() >= 6) { runs_.erase(order_.back()); order_.pop_back(); }
  Run& r = runs_[symbol]; r.player = std::make_unique<VectorPlayer>(tl_); order_.push_front(symbol);
  return &r;
}

bool VectorFrames::Render(uint32_t symbol, uint32_t frame, Image* out) {
  if (!Has(symbol) || frame == 0) return false;
  shapes_.Trim();
  Run* r = RunFor(symbol);
  if (!r->root || frame < r->at) { r->root = r->player->Start(uint16_t(symbol)); r->at = 1; }  // restart: timelines only run forward
  while (r->at < frame) { r->player->Tick(); ++r->at; }
  Canvas cv(w_, h_);
  RenderInst(*r->root, shapes_, tl_, cv, zoom_);
  out->w = w_; out->h = h_; out->rgba = CanvasToRgba8(cv);
  return true;
}

}  // namespace hs
