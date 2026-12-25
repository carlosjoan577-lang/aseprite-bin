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
  bool batch = std::strcmp(argv[3], "-") == 0;
  char line[1024]; int jid = 0, jf = 0; char jout[900];
  while (true) {
  if (batch) { if (!std::fgets(line, sizeof line, stdin)) break; if (std::sscanf(line, "%d %d %899s", &jid, &jf, jout) != 3) continue; }
  else { jid = std::atoi(argv[3]); jf = std::atoi(argv[4]); std::snprintf(jout, sizeof jout, "%s", argv[5]); }
  hs::VectorPlayer pl(tl);
  uint16_t id = uint16_t(jid), frame = uint16_t(jf);
  hs::Inst* r = pl.Start(id);
  if (!r) { if (batch) continue; return 1; }
  for (uint16_t t = 1; t < frame; ++t) pl.Tick();  // run the timeline like Flash does, so nested clips animate with their parent
  int w = W ? W : int(tl.stage[0] * zoom), h = H ? H : int(tl.stage[1] * zoom);
  if (const char* e = std::getenv("HS_ERASE")) r->kids.erase(uint16_t(std::atoi(e)));
  if (std::getenv("HS_DUMP")) { struct D { static void Go(const hs::Inst& i, int d) { for (auto& k : i.kids) { std::fprintf(stderr, "%*sdepth %u ch %u type %d clip %u vis %d frame %u name '%s' a=%.2f\n", d * 2, "", k.first, k.second->ch, int(k.second->type), k.second->clip, k.second->visible, k.second->frame, k.second->name.c_str(), k.second->cx[3]); Go(*k.second, d + 1); } } }; D::Go(*r, 0); }
  hs::Canvas cv(w, h);
  // translate so (ox,oy) px of the sprite space lands at 0,0
  r->m[4] = -ox * 20.f; r->m[5] = -oy * 20.f;
  hs::RenderInst(*r, sp, tl, cv, zoom);
  auto px = hs::CanvasToRgba8(cv);
  FILE* f = std::fopen(jout, "wb");
  std::fprintf(f, "P6\n%d %d\n255\n", w, h);
  for (size_t k = 0; k < size_t(w) * h; ++k) {
    float a = px[k * 4 + 3] / 255.f;
    for (int c = 0; c < 3; ++c) { uint8_t v = uint8_t(px[k * 4 + c] * a + bg[c] * (1 - a) + 0.5f); std::fputc(v, f); }
  }
  std::fclose(f);
  if (!batch) break;
  }
  return 0;
}
