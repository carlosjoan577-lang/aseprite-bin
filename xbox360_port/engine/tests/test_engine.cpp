// test_engine.cpp - usage: hstests [<baked dir>]   Without the data only the parts that need none run.
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <set>

#include "frontend.h"
#include "mixer.h"
#include "platform_host.h"
#ifdef HS_VK
#include "vkoffscreen.h"
#endif
using namespace hs;
static int fails = 0, checks = 0;
#define CHECK(c) do { ++checks; if (!(c)) { ++fails; std::printf("FAIL %s:%d: %s\n", __FILE__, __LINE__, #c); } } while (0)

struct MemFs : HostFs {  // one synthetic sound file
  std::vector<uint8_t> f;
  bool ReadAll(const std::string&, std::vector<uint8_t>* o) override { *o = f; return true; }
  bool ReadRange(const std::string&, uint64_t off, size_t n, std::vector<uint8_t>* o) override { if (off + n > f.size()) return false; o->assign(f.begin() + long(off), f.begin() + long(off + n)); return true; }
  bool Exists(const std::string&) override { return true; }
};

static void TestIma() {
  // Predictor 100, index 0, nibbles 7 then 0: step 7 -> +13 ((15*7)>>3), index 8 -> step 16 -> +2.
  const uint8_t b[8] = {100, 0, 0, 0, 0x07, 0, 0, 0}; int16_t o[16];
  CHECK(DecodeImaBlock(b, 8, 1, o) == 9); CHECK(o[0] == 100); CHECK(o[1] == 113); CHECK(o[2] == 115);
}

static void TestMixer() {
  MemFs fs; auto u = [&](uint32_t v, int n) { for (int i = 0; i < n; ++i) fs.f.push_back(uint8_t(v >> (8 * i))); }; auto t = [&](const char* s) { fs.f.insert(fs.f.end(), s, s + 4); };
  const uint32_t blocks = 40, per = 505, size = 256;  // constant 16384: predictor 16384, index 0, nibble 0/8 alternating keeps it within a few units
  t("RIFF"); u(52 + blocks * size, 4); t("WAVE"); t("fmt "); u(20, 4); u(0x11, 2); u(1, 2); u(24000, 4); u(24000 * size / per, 4); u(size, 2); u(4, 2); u(2, 2); u(per, 2); t("fact"); u(4, 4); u(blocks * per, 4); t("data"); u(blocks * size, 4);
  for (uint32_t i = 0; i < blocks; ++i) { u(16384, 2); u(0, 2); for (uint32_t k = 4; k < size; ++k) u(0x80, 1); }
  Mixer m(fs, 48000); std::vector<float> l(256), r(256); auto run = [&](int n, float* peak) { *peak = 0; for (int i = 0; i < n; ++i) { while (m.Pump()) {} m.Mix(l.data(), r.data(), 256); for (float v : l) *peak = std::max(*peak, std::fabs(v)); } };
  float p; const int h = m.Play("a", 0, 1, 1); CHECK(h > 0); run(20, &p); CHECK(std::fabs(p - .5f) < .01f); CHECK(l[7] == r[7]);
  m.SetVolume(h, .5f); run(20, &p); run(4, &p); CHECK(std::fabs(p - .25f) < .01f);
  m.SetPaused(true); run(4, &p); CHECK(p == 0); CHECK(m.Active() == 1); m.SetPaused(false);
  run(200, &p); run(2, &p); CHECK(p == 0); CHECK(m.Active() == 0);  // 0.84 s long: over by itself
  const int loop = m.Play("a", 0, 1000, 1); run(400, &p); CHECK(m.Active() == 1); m.Stop(loop); run(20, &p); run(2, &p); CHECK(p == 0);
}

struct Rec : IAudio { int plays = 0; bool paused = false; int PlayStream(const std::string&, bool, float) override { return ++plays; } void SetPaused(bool b) override { paused = b; } void Stop(int) override {} void StopAll() override {} };

static void TestGame(const std::string& baked) {
  HostFs fs; Rec au; PlayerConfig cfg; cfg.root = baked; cfg.saveDir = "/tmp/hstests_save"; int errors = 0; cfg.log = [&](const std::string& s) { ++errors; std::printf("player: %s\n", s.c_str()); };
  if (fs.Exists(cfg.saveDir + "/main.sav")) fs.Remove(cfg.saveDir + "/main.sav");
  auto fe = std::make_unique<Frontend>(fs, &au, cfg); std::string err; CHECK(fe->Boot(&err)); PadState pad;
  auto run = [&](double s) { for (int i = int(s * 60); i > 0; --i) { fe->Update(pad, 1.0 / 60); fe->player().Trim(16u << 20); } };
  auto tap = [&](uint16_t b) { pad.buttons = b; run(.1); pad.buttons = 0; run(.1); };
  auto under = [&] { Node* n = fe->player().Clickable(fe->cursorX(), fe->cursorY()); return n ? fe->player().Describe(n) : std::string(); };
  auto find = [&](const char* w) { std::vector<ClickTarget> t; fe->player().Targets(&t); for (auto& e : t) if (fe->player().Describe(e.node).find(w) != std::string::npos) return true; return false; };
  run(4); CHECK(find("Titlescreen")); tap(pad::A); run(2); CHECK(find("playbutt")); CHECK(au.plays > 0);
  tap(pad::Up); CHECK(under().find("playbutt") != std::string::npos); tap(pad::A);
  for (int i = 0; i < 40 && !find("shovelbutton"); ++i) run(1);
  CHECK(find("shovelbutton"));
  std::set<std::string> seen; for (uint16_t b : {pad::Left, pad::Left, pad::Up, pad::Up, pad::Right, pad::Right, pad::Down, pad::Left}) { tap(b); if (!under().empty()) seen.insert(under().substr(0, under().rfind('@'))); } CHECK(seen.size() == 7);  // the D-pad walks over the objects
  tap(pad::Start); CHECK(fe->paused()); CHECK(au.paused); const std::string held = under(); run(2); CHECK(under() == held); tap(pad::Start); CHECK(!fe->paused());
  const float x = fe->cursorX(); pad.lx = -32768; run(.5); pad.lx = 0; CHECK(fe->cursorX() < x - 50);
  for (int i = 0; i < 6 && under().find("shovel") == std::string::npos; ++i) tap(i % 2 ? pad::Left : pad::Up);
  CHECK(under().find("shovel") != std::string::npos); tap(pad::A); for (int i = 0; i < 40 && !find("etry"); ++i) run(1); CHECK(errors == 0);
#ifdef HS_VK
  OffscreenVk vk; std::vector<DrawCmd> list; std::vector<uint8_t> a; fe->Draw(1, &list); CHECK(vk.Render(list, 1280, 720, &a)); Canvas c(1280, 720); std::fill(c.px.begin(), c.px.end(), 1.f); Rasterize(list, &c, 1); const std::vector<uint8_t> b = CanvasToRgba8(c);
  double d = 0; for (size_t i = 0; i < a.size() && i < b.size(); ++i) d += std::abs(int(a[i]) - int(b[i])); d /= double(a.size() ? a.size() : 1); std::printf("GPU against software: mean difference %.2f of 255\n", d); CHECK(d < 2.5);
#endif
  CHECK(fs.Exists(cfg.saveDir + "/main.sav")); fe.reset(); fe = std::make_unique<Frontend>(fs, &au, cfg); CHECK(fe->Boot(&err)); run(5); tap(pad::A); run(2); CHECK(find("playbutt")); CHECK(errors == 0);  // the save loads again
}

int main(int argc, char** argv) {
  TestIma(); TestMixer(); if (argc > 1) TestGame(argv[1]); else std::printf("no data folder given: game tests skipped\n");
  std::printf("%d checks, %d failed\n", checks, fails); return fails ? 1 : 0;
}
