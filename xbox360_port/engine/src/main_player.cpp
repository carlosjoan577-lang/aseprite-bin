// main_player.cpp - desktop driver for the bytecode player: runs a script of steps and writes PNG snapshots.
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>

#include "flashplayer.h"
#ifdef HS_VK
#include "vkoffscreen.h"
#endif
#include "platform_host.h"

using namespace hs;
namespace {
const char* kHelp =
    "usage: hsplayer --data <baked dir> [--save dir] [--scale N] [--ss N] [--trace] [-v] step...\n"
    "steps: tick:N      advance N frames          snap:FILE   write a PNG of the stage\n"
    "       move:X,Y    move the pointer          click:X,Y   click at stage pixels\n"
    "       hit:NAME    click the first target whose path contains NAME\n"
    "       until:NAME[,MAX]  tick until a clickable target contains NAME\n"
    "       targets     list clickable targets    tree        dump the display list\n"
    "       scene:M,NAME start scene NAME of running main class M (e.g. scene:FtC,FtCToolgun)\n"
    "       game:N      write a save that unlocks everything, boot straight into game N (0-5, first step only)\n"
    "       sprite:LIB,ID,FRAME,SCALE,FILE  render one clip alone (no scripts), e.g. for comparison with ffdec\n"
    "       key:C       key press                 exit code: 0 ok, 1 usage/boot, 2 step failed, 3 script errors were raised\n";
void Snap(Player& p, float scale, int ss, const std::string& file) {
  std::vector<DrawCmd> l; p.BuildDrawList(scale * float(ss), &l); int w = int(p.stageW() * scale + .5f), h = int(p.stageH() * scale + .5f);
  Canvas c(w * ss, h * ss); for (size_t i = 0; i < c.px.size(); i += 4) { c.px[i] = c.px[i + 1] = c.px[i + 2] = c.px[i + 3] = 1.f; } Rasterize(l, &c, scale * float(ss));
  SoftRenderer r(w, h); Image img; img.w = w; img.h = h; img.rgba.resize(size_t(w) * size_t(h) * 4);
  for (int y = 0; y < h; ++y) for (int x = 0; x < w; ++x) for (int k = 0; k < 4; ++k) { float a = 0; for (int j = 0; j < ss; ++j) for (int i = 0; i < ss; ++i) a += c.px[(size_t(y * ss + j) * size_t(c.w) + size_t(x * ss + i)) * 4 + size_t(k)]; img.rgba[(size_t(y) * size_t(w) + size_t(x)) * 4 + size_t(k)] = uint8_t(a / float(ss * ss) * 255.f + .5f); }
  r.Begin(0xFFFFFFFF); TexId t = r.CreateTexture(img); r.DrawTexture(t, {0, 0, w, h}, {0, 0, w, h}, 0xFFFFFFFF); r.SavePng(file);
}
#ifdef HS_VK
void SavePixels(int w, int h, const std::vector<uint8_t>& px, const std::string& file) { Image im; im.w = w; im.h = h; im.rgba = px; SoftRenderer r(w, h); r.Begin(0xFFFFFFFF); r.DrawTexture(r.CreateTexture(im), {0, 0, w, h}, {0, 0, w, h}, 0xFFFFFFFF); r.SavePng(file); }
#endif
void Tree(Player& p, const Node* n, int d) {
  std::printf("%*s%s ch%d d%d %s%s%s m[%.2f %.2f %.2f %.2f %.1f %.1f] a%.2f%s\n", d * 2, "", n->cls ? n->cls->name.c_str() : "?", n->ch, n->depth, n->name.c_str(), n->def && n->def->frames > 1 ? ("@" + std::to_string(n->frame) + (n->playing ? ">" : "")).c_str() : "", n->visible ? "" : " hidden", n->m[0], n->m[1], n->m[2], n->m[3], n->m[4] / 20, n->m[5] / 20, n->cx[3], n->clip ? " MASK" : "");
  for (const Node* k : n->kids) Tree(p, k, d + 1);
}
}  // namespace

int main(int argc, char** argv) {
  PlayerConfig cfg; cfg.saveDir = "/tmp/hssave"; float scale = 1.f; int ss = 2; bool verbose = false; std::vector<std::string> steps;
  for (int i = 1; i < argc; ++i) {
    std::string a = argv[i]; auto val = [&] { return i + 1 < argc ? std::string(argv[++i]) : std::string(); };
    if (a == "--data") cfg.root = val(); else if (a == "--save") cfg.saveDir = val(); else if (a == "--scale") scale = float(std::atof(val().c_str())); else if (a == "--ss") ss = std::max(1, std::atoi(val().c_str()));
    else if (a == "--trace") cfg.trace = [](const std::string& s) { std::printf("trace: %s\n", s.c_str()); }; else if (a == "-v" || a == "--verbose") verbose = true;
    else if (a == "--help" || a == "-h") { std::fputs(kHelp, stdout); return 0; } else steps.push_back(a);
  }
  if (cfg.root.empty()) { std::fputs(kHelp, stderr); return 1; }
  cfg.log = [](const std::string& s) { std::fprintf(stderr, "player: %s\n", s.c_str()); };
  HostFs fs; int game = -1;
  if (!steps.empty() && steps[0].compare(0, 5, "game:") == 0) {
    game = std::atoi(steps[0].c_str() + 5); steps.erase(steps.begin()); std::vector<uint8_t> r; for (const std::string& u : {std::string("u_5"), std::string("1_1"), "s_" + std::to_string(game)}) { r.push_back(0); r.push_back(uint8_t(u.size())); r.insert(r.end(), u.begin(), u.end()); }
    std::vector<uint8_t> d{1, uint8_t(r.size()), 0, uint8_t(~r.size()), 0xFF}; d.insert(d.end(), r.begin(), r.end()); fs.WriteAtomic(fs.Join(cfg.saveDir, "main.sav"), d);
  }
  Player p(fs, nullptr, cfg); std::string err;
  auto now = [] { return std::chrono::duration<double>(std::chrono::steady_clock::now().time_since_epoch()).count(); }; const double t0 = now();
  if (!p.Boot(&err)) { std::fprintf(stderr, "boot failed: %s\n", err.c_str()); return 1; }
  if (verbose) std::printf("boot %.2fs\n", now() - t0);
  std::vector<ClickTarget> t;
  if (game >= 0) for (const char* n : {"Titlescreen", "playbutt"}) for (int k = 0; k < 400; ++k) { p.Tick(); p.Targets(&t); const ClickTarget* f = nullptr; for (auto& e : t) if (p.Describe(e.node).find(n) != std::string::npos) f = &e; if (f) { p.MouseMove(f->x, f->y); p.MouseDown(); p.MouseUp(); break; } }
  if (game >= 0) for (int k = 0; k < 60; ++k) p.Tick();
  for (const std::string& s : steps) {
    std::string op = s.substr(0, s.find(':')), arg = s.find(':') == std::string::npos ? "" : s.substr(s.find(':') + 1); const double t1 = now(); float x = 0, y = 0;
    if (op == "tick") for (int n = std::atoi(arg.c_str()); n > 0; --n) { p.Tick(); p.Trim(200u << 20); }
    else if (op == "snap") Snap(p, scale, ss, arg);
    else if (op == "move" || op == "click") { if (std::sscanf(arg.c_str(), "%f,%f", &x, &y) != 2) return 1; p.MouseMove(x, y); if (op == "click") { p.MouseDown(); p.MouseUp(); } }
    else if (op == "key") p.KeyDown(arg[0]);
    else if (op == "tree") Tree(p, p.stage(), 0);
    else if (op == "targets") { p.Targets(&t); std::printf("tick %u: %zu targets\n", p.tick(), t.size()); for (auto& e : t) std::printf("  (%.0f,%.0f) [%.0f %.0f %.0f %.0f] %s\n", e.x, e.y, e.box[0], e.box[1], e.box[2], e.box[3], p.Describe(e.node).c_str()); }
    else if (op == "sprite") {
      char lib[64], file[512]; int id = 0, fr = 1; float sc = 1; if (std::sscanf(arg.c_str(), "%63[^,],%d,%d,%f,%511s", lib, &id, &fr, &sc, file) != 5) return 1;
      if (!p.ShowSprite(lib, uint16_t(id), sc)) { std::fprintf(stderr, "no sprite %s\n", arg.c_str()); return 2; }
      p.Tick(); for (int k = 1; k < fr; ++k) p.Tick();
      Snap(p, scale, ss, file);
    }
#ifdef HS_VK
    else if (op == "vkcmp") {  // same draw list through the GPU back-end (offscreen) and the software one
      static OffscreenVk vk; std::vector<uint8_t> g; std::vector<DrawCmd> c; const int W = int(p.stageW()), H = int(p.stageH()); p.BuildDrawList(1, &c); if (!vk.Render(c, W, H, &g)) return 2;
      std::vector<DrawCmd> c4; p.BuildDrawList(2, &c4); Canvas big(W * 2, H * 2); Rasterize(c4, &big, 2); double sum = 0; size_t over = 0; std::vector<uint8_t> ref(size_t(W) * size_t(H) * 4, 255);
      for (int y = 0; y < H; ++y) for (int x = 0; x < W; ++x) { bool o = false; for (size_t k = 0; k < 3; ++k) { float v = 0; for (int q = 0; q < 4; ++q) { const float* f = &big.px[(size_t(y * 2 + q / 2) * size_t(W) * 2 + size_t(x * 2 + q % 2)) * 4]; v += (f[k] + 1 - f[3]) * 63.75f; } const size_t i = (size_t(y) * size_t(W) + size_t(x)) * 4 + k; ref[i] = uint8_t(std::clamp(v, 0.f, 255.f)); const int d = std::abs(int(ref[i]) - int(g[i])); sum += d; o |= d > 48; } over += o; }
      const auto& st = vk.stats(); std::printf("vkcmp %s: mean %.3f  pixels off by >48: %zu  draws %u layers %u (cached %u) passes %u samples %u meshes %.1f MB layers %.1f MB\n", arg.c_str(), sum / (double(W) * H * 3), over, st.draws, st.layers, st.layerHits, st.passes, st.samples, double(st.meshBytes) / 1048576, double(st.layerBytes) / 1048576);
      if (!arg.empty()) { SavePixels(W, H, g, arg + "_gpu.png"); SavePixels(W, H, ref, arg + "_cpu.png"); }
    }
#endif
    else if (op == "scene") {
      const std::string m = arg.substr(0, arg.find(',')), nm = arg.substr(arg.find(',') + 1); av::VM& vm = p.vm(); bool ok = false;
      av::Value c = vm.FindDef("com.innersloth.henry." + m, m + "Main", &ok), i = ok ? vm.Get(c, "instance") : av::Value(), n = vm.Str(nm); if (!i.IsObj()) { std::fprintf(stderr, "no running %sMain\n", m.c_str()); return 2; }
      vm.CallMethod(i, vm.Intern("StartScene"), &n, 1); vm.Report("scene");
    }
    else if (op == "hit" || op == "until") {
      std::string name = arg.substr(0, arg.find(',')); int max = op == "hit" ? 0 : arg.find(',') == std::string::npos ? 5000 : std::atoi(arg.c_str() + arg.find(',') + 1); const ClickTarget* f = nullptr;
      for (int k = 0; !f; ++k) { p.Targets(&t); for (auto& e : t) if (p.Describe(e.node).find(name) != std::string::npos) { f = &e; break; } if (f || k >= max) break; p.Tick(); }
      if (!f) { std::fprintf(stderr, "step failed: %s (tick %u)\n", s.c_str(), p.tick()); return 2; }
      if (op == "hit") { p.MouseMove(f->x, f->y); p.MouseDown(); p.MouseUp(); }
    } else { std::fprintf(stderr, "unknown step %s\n", s.c_str()); return 1; }
    if (verbose) std::printf("[%s] %.2fs tick %u cells %zu steps %llu\n", s.c_str(), now() - t1, p.tick(), p.vm().liveCells(), static_cast<unsigned long long>(p.vm().steps));
  }
  return p.vm().errors.empty() ? 0 : 3;
}
