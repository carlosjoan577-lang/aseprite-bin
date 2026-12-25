// vecdemo - render a sprite from the vector packs at a given frame to a PPM (RGBA over a flat background), for verification.
// usage: vecdemo <shapes.hvg> <timeline.htl> <spriteId> <frame> <out.ppm> [--zoom 1] [--w N --h N] [--ox px --oy px]
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>

#include "vector.h"

static std::vector<uint8_t> ReadAll(const char* p) {
  std::vector<uint8_t> v; FILE* f = std::fopen(p, "rb");
  if (!f) return v;
  uint8_t buf[1 << 16]; size_t n;
  while ((n = std::fread(buf, 1, sizeof buf, f)) > 0) v.insert(v.end(), buf, buf + n);
  std::fclose(f); return v;
}

int main(int argc, char** argv) {
  if (argc < 6) { std::fprintf(stderr, "usage: vecdemo shapes.hvg timeline.htl spriteId frame out.ppm [--zoom z] [--w W --h H] [--ox X --oy Y] [--bg r,g,b]\n"); return 2; }
  float zoom = 1; int W = 0, H = 0; float ox = 0, oy = 0; int bg[3] = {255, 255, 255};
  for (int i = 6; i + 1 < argc; i += 2) {
    std::string k = argv[i];
    if (k == "--zoom") zoom = float(std::atof(argv[i + 1]));
    else if (k == "--w") W = std::atoi(argv[i + 1]);
    else if (k == "--h") H = std::atoi(argv[i + 1]);
    else if (k == "--ox") ox = float(std::atof(argv[i + 1]));
    else if (k == "--oy") oy = float(std::atof(argv[i + 1]));
    else if (k == "--bg") std::sscanf(argv[i + 1], "%d,%d,%d", &bg[0], &bg[1], &bg[2]);
  }
  hs::ShapePack sp; hs::TimelinePack tl; std::string err;
  if (!sp.Open(ReadAll(argv[1]), &err)) { std::fprintf(stderr, "shapes: %s\n", err.c_str()); return 1; }
  if (!tl.Open(ReadAll(argv[2]), &err)) { std::fprintf(stderr, "timeline: %s\n", err.c_str()); return 1; }
  hs::VectorPlayer pl(tl);
  uint16_t id = uint16_t(std::atoi(argv[3])), frame = uint16_t(std::atoi(argv[4]));
  hs::Inst* r = pl.Start(id);
  if (!r) return 1;
  pl.GotoFrame(*r, frame);
  if (!W) W = int(tl.stage[0] * zoom);
  if (!H) H = int(tl.stage[1] * zoom);
  hs::Canvas cv(W, H);
  // translate so (ox,oy) px of the sprite space lands at 0,0
  r->m[4] -= ox * 20.f; r->m[5] -= oy * 20.f;
  hs::RenderInst(*r, sp, tl, cv, zoom);
  auto px = hs::CanvasToRgba8(cv);
  FILE* f = std::fopen(argv[5], "wb");
  std::fprintf(f, "P6\n%d %d\n255\n", W, H);
  for (size_t k = 0; k < size_t(W) * H; ++k) {
    float a = px[k * 4 + 3] / 255.f;
    for (int c = 0; c < 3; ++c) { uint8_t v = uint8_t(px[k * 4 + c] * a + bg[c] * (1 - a) + 0.5f); std::fputc(v, f); }
  }
  std::fclose(f);
  return 0;
}
