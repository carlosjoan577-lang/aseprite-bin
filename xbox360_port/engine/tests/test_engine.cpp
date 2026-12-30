// test_engine.cpp - usage: hstests [<baked dir>]   Without the data only the parts that need none run.
#include <atomic>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <map>
#include <memory>
#include <set>
#include <thread>

#include "frontend.h"
#include "mixer.h"
#include "platform_host.h"
#include "streaming.h"
#ifdef HS_VK
#include "vkoffscreen.h"
#endif
using namespace hs;
using av::Value;
using av::VM;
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

static void TestPackedShapes() {  // version 3 (tools/pack_shapes.py): two shapes in one block, the second with the lists of the first
  MemFs fs; std::vector<uint8_t> raw, front; auto put = [](std::vector<uint8_t>& o, std::initializer_list<uint32_t> v, int n) { for (uint32_t x : v) for (int i = n; i-- > 0;) o.push_back(uint8_t(x >> (8 * i))); };
  put(raw, {4, 6}, 4); put(raw, {2, 0}, 1); put(raw, {2}, 2);  // square (-32768,-32768) (32767,-32768) (32767,32767) (-32768,32767): steps -32768, -1, 0, 1 and -32768, 0, -1, 0
  put(raw, {0xFF, 1, 0, 2, 0xFF, 0, 0, 0, 0xFF, 0, 1, 0, 0xFF, 0, 0, 0}, 1);
  put(raw, {0, 2, 2, 0, 0, 2, 0, 0, 0, 0, 0, 0}, 1);          // 0 1 2, 0 2 3
  for (uint32_t s = 0; s < 2; ++s) { put(raw, {1}, 2); put(raw, {0, 0}, 1); put(raw, {0xFFFF}, 2); put(raw, {9 + s, 8, 7, 255}, 1); put(raw, {4, 6, 0, 0, 0, 0x3F800000}, 4); put(raw, {s, s}, 2); }
  std::vector<uint8_t> z; put(z, {1, uint32_t(raw.size() & 255), uint32_t(raw.size() >> 8), uint32_t(~raw.size() & 255), uint32_t((~raw.size() >> 8) & 255)}, 1); z.insert(z.end(), raw.begin(), raw.end());  // stored
  const uint32_t at = 28 + 2 * 24 + 12 + 4; put(front, {0x48564731, 3, 2, 0, at - 4, 1, at}, 4);
  for (uint32_t s = 0; s < 2; ++s) { put(front, {100 + s, s}, 2); put(front, {0, 0, 0x477FFF00, 0x477FFF00, 0}, 4); }
  put(front, {at, uint32_t(z.size()), uint32_t(raw.size()), 0}, 4); fs.f = front; fs.f.insert(fs.f.end(), z.begin(), z.end());
  ShapePack p; std::string err; CHECK(p.OpenFile(fs, "x", &err));
  for (uint16_t id = 100; id < 102; ++id) {
    const Shape* s = p.Get(id); CHECK(s && s->parts.size() == 1); if (!s) return; const ShapePart& q = s->parts[0];
    CHECK(q.rgba[0] == 9 + id - 100); CHECK((q.v == std::vector<float>{0, 0, 65535, 0, 65535, 65535, 0, 65535})); CHECK((q.idx == std::vector<uint32_t>{0, 1, 2, 0, 2, 3}));
  }
  for (size_t i = 0; i < z.size(); ++i) { MemFs bad; bad.f = fs.f; bad.f[at + i] ^= 0x55; ShapePack b; if (b.OpenFile(bad, "x", &err)) { b.Get(100); b.Get(101); } }  // damage must not crash it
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

// ---------------------------------------------------------------- reported from consoles
static void TestSaves() {
  struct Log : HostFs { std::vector<std::string> did; std::map<std::string, std::vector<uint8_t>> f; bool fail = false;
    bool ReadAll(const std::string& p, std::vector<uint8_t>* o) override { auto i = f.find(p); if (i == f.end()) return false; *o = i->second; return true; }
    bool WriteAtomic(const std::string& p, const std::vector<uint8_t>& d) override { did.push_back("w " + p); if (fail) return false; f[p] = d; return true; }
    bool Exists(const std::string& p) override { return f.count(p) != 0; }
    bool Remove(const std::string& p) override { did.push_back("r " + p); return f.erase(p) != 0; } } disk;
  int errors = 0; SaveBehindFs fs(disk, [&](const std::string&) { ++errors; }); std::vector<uint8_t> b; const std::vector<uint8_t> one{1}, two{2};
  CHECK(fs.WriteAtomic("a.temp", one) && fs.ReadAll("a.temp", &b) && b == one && fs.WriteAtomic("a.sav", b) && fs.Remove("a.temp"));  // what File.moveTo does
  CHECK(disk.did.empty()); CHECK(!fs.Exists("a.temp")); CHECK(fs.Exists("a.sav")); fs.WriteAtomic("a.sav", two); CHECK(fs.ReadAll("a.sav", &b) && b == two);
  fs.Flush(); CHECK(disk.did.size() == 1 && disk.did[0] == "w a.sav"); CHECK(disk.f["a.sav"] == two);  // one write in all
  CHECK(fs.Remove("a.sav")); CHECK(!fs.ReadAll("a.sav", &b)); CHECK(!fs.Remove("a.sav")); fs.Flush(); CHECK(disk.f.empty());
  disk.fail = true; fs.WriteAtomic("b", one); fs.Flush(); CHECK(errors == 1);
}

struct Ctm {  // a player standing in Completing the Mission's hub, with every game open
  HostFs fs; PlayerConfig cfg; std::unique_ptr<Frontend> fe; int errors = 0; Value main;
  Ctm(const std::string& baked, const char* save, IAudio* au, ShapeLoader* ld) {
    cfg.root = baked; cfg.saveDir = save; cfg.loader = ld; cfg.log = [this](const std::string& s) { ++errors; std::printf("player: %s\n", s.c_str()); };
    for (auto& f : fs.List(save)) fs.Remove(fs.Join(save, f));
    std::vector<uint8_t> r; for (const std::string u : {"u_5", "1_1", "s_5"}) { r.push_back(0); r.push_back(uint8_t(u.size())); r.insert(r.end(), u.begin(), u.end()); }
    std::vector<uint8_t> d{1, uint8_t(r.size()), 0, uint8_t(~r.size()), 0xFF}; d.insert(d.end(), r.begin(), r.end()); fs.WriteAtomic(fs.Join(save, "main.sav"), d);
    fe = std::make_unique<Frontend>(fs, au, cfg); std::string err; CHECK(fe->Boot(&err)); std::vector<ClickTarget> t; Player& p = fe->player();
    for (const char* n : {"Titlescreen", "playbutt"}) for (int k = 0; k < 400; ++k) { p.Tick(); p.Targets(&t); const ClickTarget* f = nullptr; for (auto& e : t) if (p.Describe(e.node).find(n) != std::string::npos) f = &e; if (f) { p.MouseMove(f->x, f->y); p.MouseDown(); p.MouseUp(); break; } }
    for (int k = 0; k < 60; ++k) p.Tick();
    bool ok = false; main = p.vm().Get(p.vm().FindDef("com.innersloth.henry.CtM", "CtMMain", &ok), "instance"); CHECK(ok && main.IsObj());
  }
  void Call(const char* fn, const char* arg) { VM& vm = fe->player().vm(); Value a = vm.Str(arg); vm.CallMethod(main, vm.Intern(fn), &a, 1); CHECK(!vm.thrown); }
};

static void TestCrewmateBar(const std::string& baked) {  // it stayed on screen when the scene changed while it was moving
  Ctm g(baked, "/tmp/hstests_bar", nullptr, nullptr); Player& p = g.fe->player(); const char* mates[] = {"lime", "green", "pink"}; const int at[] = {1, 20, 41};
  for (int i = 0; i < 3; ++i) {
    g.Call("StartScene", "CtMHub"); g.Call("UnlockCrewmate", mates[i]); Node* bar = static_cast<Node*>(p.vm().Get(g.main, "crewmateBar").o); bool seen = false;
    for (int k = 0; k < 60; ++k) { if (k == at[i]) g.Call("StartScene", "CtMHub"); p.Tick(); seen = seen || !bar->kids.empty(); }
    CHECK(seen); CHECK(bar->parent != nullptr); CHECK(bar->kids.empty()); CHECK(!bar->playing);
  }
  CHECK(g.errors == 0);
}

static void TestSubtitles(const std::string& baked) {  // every language loads through the games' own parser, and numbers stay on one line
  {
    VM vm; InstallCore(vm); auto call = [&](const Value& s, const char* fn, std::vector<Value> a) { return vm.CallMethod(s, vm.Intern(fn), a.data(), int(a.size())); };
    const Value s = vm.Str("a=\xC3\xA9\xE4\xB8\xAD\nb=c\n"); const auto at = [&](const char* w, int from) { return vm.ToInt(call(s, "indexOf", {vm.Str(w), Value::Int(from)})); };
    CHECK(at("=", 0) == 1); CHECK(at("=", 2) == 6); CHECK(at("=", 7) == -1); CHECK(at("\n", 0) == 4); CHECK(at("a", 99) == -1); CHECK(at("=", -3) == 1);
    CHECK(vm.ToStr(call(s, "slice", {Value::Int(2), Value::Int(4)})) == "\xC3\xA9\xE4\xB8\xAD"); CHECK(vm.ToStr(call(s, "slice", {Value::Int(5), Value::Int(6)})) == "b"); CHECK(vm.ToInt(call(s, "charCodeAt", {Value::Int(3)})) == 0x4E2D);
  }
  Ctm g(baked, "/tmp/hstest_subs", nullptr, nullptr); Player& p = g.fe->player(); if (p.languages().empty()) { std::puts("no baked/lang: languages skipped"); return; }
  CHECK(p.languages().size() == 10); std::vector<DrawCmd> list; PadState pad; auto press = [&](uint16_t b) { pad.buttons = b; g.fe->Update(pad, 1.0 / 60); pad.buttons = 0; g.fe->Update(pad, 1.0 / 60); };
  std::unordered_set<std::string> seen;
  for (size_t i = 0; i < p.languages().size(); ++i) {
    CHECK(p.language() == i); press(pad::RB); if (!i) { CHECK(p.SubtitlesOn()); CHECK(p.language() == 0); press(pad::RB); }  // the first press only turns them on
    const Value subs = p.vm().Get(g.main, "allSubs"); seen.insert(p.vm().ToStr(p.vm().Get(subs, "f1_wolo_outfighting")) + p.vm().ToStr(p.vm().Get(subs, "l3_midnight_foolishfall")));
  }
  CHECK(p.language() == 0); CHECK(seen.size() == 10); press(pad::LB); CHECK(p.language() == 9);
  std::vector<uint8_t> b; CHECK(g.fs.ReadAll("/tmp/hstest_subs/language.txt", &b) && std::string(b.begin(), b.end()) == "zh-hant"); CHECK(g.errors == 0);
  g.fe->Draw(1, &list); CHECK(!list.empty());
  for (const auto& [lib, id] : {std::pair<const char*, uint16_t>{"Henry", 6012}, {"Henry", 17324}, {"Henry", 27374}, {"Henry", 30009}, {"HenryFtC", 7981}, {"HenryFtC", 16940}}) {  // result sheets: "60" is a hair wider than its field
    p.ShowSprite(lib, id, 1); p.BuildDrawList(1, &list); std::map<int, int> rows; for (auto& d : list) if (d.op == DrawCmd::Shape && d.pack == &p.FindLib(lib)->glyphs) ++rows[int(d.m.ty)];
    CHECK(!rows.empty()); for (auto& r : rows) CHECK(r.second % 2 == 0);
  }
}

static void TestArt(const std::string& baked) {  // words drawn as shapes follow the language, and go with the subtitles
  Ctm g(baked, "/tmp/hstest_art", nullptr, nullptr); Player& p = g.fe->player(); size_t ru = 0; while (ru < p.languages().size() && p.languages()[ru].code != "ru") ++ru;
  if (ru == p.languages().size() || !g.fs.Exists(baked + "/lang/ru/art/HenryCtM.hvg")) { std::puts("no redrawn shapes: skipped"); return; }
  Lib* l = p.FindLib("HenryCtM"); std::vector<DrawCmd> list; auto from = [&](const ShapePack* k) { p.ShowSprite("HenryCtM", 8122, 1); p.BuildDrawList(1, &list); for (auto& d : list) if (d.op == DrawCmd::Shape && d.id == 8117) return d.pack == k && d.pack->Get(d.id) != nullptr; return false; };
  p.SetLanguage(0); CHECK(!l->alt); CHECK(from(&l->shapes)); p.SetLanguage(ru); CHECK(l->alt != nullptr); const ShapePack* art = l->alt; CHECK(from(art)); CHECK(!art->GetImage(1)); CHECK(art->GetImage(37990) != nullptr);
  p.SetSubtitles(false); CHECK(from(&l->shapes)); p.SetSubtitles(true); CHECK(from(art));
  const Value m = p.Launcher(); if (m.IsObj()) { p.vm().Set(m, p.vm().Intern("subs"), p.vm().Str("none")); for (int i = 0; i < 12; ++i) p.Tick(); CHECK(!l->alt); }  // the title screen's own switch
  p.SetLanguage(0); CHECK(!l->alt); CHECK(g.errors == 0);
}

static void TestMenu(const std::string& baked) {  // the language menu: before the game, and over it with R3
  HostFs fs; PlayerConfig cfg; cfg.root = baked; cfg.saveDir = "/tmp/hstest_menu"; int errors = 0; cfg.log = [&](const std::string& s) { ++errors; std::printf("player: %s\n", s.c_str()); };
  for (auto& f : fs.List(cfg.saveDir)) fs.Remove(fs.Join(cfg.saveDir, f));
  const auto text = [&](const char* f) { std::vector<uint8_t> b; fs.ReadAll(fs.Join(cfg.saveDir, f), &b); return std::string(b.begin(), b.end()); };
  {
    std::vector<uint8_t> r; for (const std::string u : {"u_5", "1_1"}) { r.push_back(0); r.push_back(uint8_t(u.size())); r.insert(r.end(), u.begin(), u.end()); }
    std::vector<uint8_t> d{1, uint8_t(r.size()), 0, uint8_t(~r.size()), 0xFF}; d.insert(d.end(), r.begin(), r.end()); fs.WriteAtomic(fs.Join(cfg.saveDir, "main.sav"), d);
    Rec au; Frontend fe(fs, &au, cfg); std::string err; CHECK(fe.Boot(&err)); Player& p = fe.player(); if (p.languages().empty()) return;
    const size_t n = p.languages().size(); PadState pad; std::vector<DrawCmd> list; auto tap = [&](uint16_t b) { pad.buttons = b; fe.Update(pad, 1.0 / 60); pad.buttons = 0; fe.Update(pad, 1.0 / 60); };
    fe.OpenMenu(true); CHECK(fe.menuOpen()); CHECK(au.paused); CHECK(fe.menuRow() == 0); CHECK(!p.languageChosen());
    for (int i = 0; i < 60; ++i) CHECK(fe.Update(pad, 1.0 / 60)); CHECK(p.tick() == 0); tap(pad::B); tap(pad::R3); CHECK(fe.menuOpen());  // nothing to go back to yet
    auto letters = [](const std::string& t) { size_t k = 0; for (const char c : t) k += c != ' ' && (uint8_t(c) & 0xC0) != 0x80; return k; };  // each must be drawn, in whatever language the row is
    std::set<size_t> rows; for (size_t i = 0; i < n; ++i) {
      while (fe.menuRow() != i) { const size_t was = fe.menuRow(); if ((i ^ was) & 1) tap(pad::Right); else tap(pad::Down); if (fe.menuRow() == was) break; }
      rows.insert(fe.menuRow()); fe.Draw(1, &list); const Player::Language& l = p.languages()[i]; size_t want = letters(l.title + l.off + l.choose + l.ok + l.hint + l.sample) + 2, got = 0; for (auto& q : p.languages()) want += letters(q.name);
      for (auto& d : list) got += d.pack && d.pack != &p.FindLib("Henry")->shapes; CHECK(!l.sample.empty()); CHECK(got == want + 1 + 2 * (n + 2) + 5);  // shade, cards, strip and icons
    }
    CHECK(rows.size() == n); while (fe.menuRow() != n) tap(pad::Down); tap(pad::Down); CHECK(fe.menuRow() == 0); tap(pad::Up); CHECK(fe.menuRow() == n); tap(pad::Up); CHECK(fe.menuRow() == n - 2); while (fe.menuRow() != 0) tap(pad::Up);
    pad.ly = -32768; for (int i = 0; i < 40; ++i) fe.Update(pad, 1.0 / 60); pad.ly = 0; fe.Update(pad, 1.0 / 60); CHECK(fe.menuRow() == 8); while (fe.menuRow() != 0) tap(pad::Up);  // held stick: one at once, then repeats
    tap(pad::Right); tap(pad::A); CHECK(!fe.menuOpen()); CHECK(!au.paused); CHECK(p.language() == 1); CHECK(text("language.txt") == "pt-br"); CHECK(text("settings.txt").find("subs=english\r\n") == 0);
    std::vector<ClickTarget> t; auto see = [&](const char* w) { p.Targets(&t); for (auto& e : t) if (p.Describe(e.node).find(w) != std::string::npos) return true; return false; };
    for (int i = 0; i < 400 && !see("Titlescreen"); ++i) fe.Update(pad, 1.0 / 24); tap(pad::A); for (int i = 0; i < 400 && !see("playbutt"); ++i) fe.Update(pad, 1.0 / 24);
    CHECK(p.SubtitlesOn()); for (const char* b : {"startbtb", "startetp", "startstd", "startita", "startftc", "startctm"}) CHECK(see(b));  // every open episode takes a click
    CHECK(errors == 0);
  }
  {  // the console's loop draws only when Update() says so: the menu untouched, then no picture until the game has ticked
    HostFs f3; Frontend fe(f3, nullptr, cfg); std::string err; CHECK(fe.Boot(&err)); fe.OpenMenu(true); PadState pad; std::vector<DrawCmd> list; int first = -1; size_t least = 1u << 30;
    for (int i = 0; i < 120; ++i) { pad.buttons = i == 30 ? pad::A : 0; if (!fe.Update(pad, 1.0 / 60)) continue; if (first < 0) first = i; fe.Draw(1, &list); if (!fe.player().tick()) least = std::min(least, list.size()); }  // the game's own first two ticks are empty
    CHECK(first == 0); CHECK(least > 0); CHECK(!fe.menuOpen()); CHECK(fe.player().tick() > 0);
  }
  { HostFs f2; Frontend fe(f2, nullptr, cfg); std::string err; CHECK(fe.Boot(&err)); fe.OpenMenu(true); CHECK(fe.menuRow() == 1); PadState pad; pad.buttons = pad::Start; fe.Update(pad, .02); CHECK(!fe.menuOpen()); fe.Update(pad, .02); pad.buttons = 0; fe.Update(pad, .02); CHECK(!fe.paused()); }  // next time: remembered, and Start does not leak into the game
  Rec au; Ctm g(baked, "/tmp/hstest_menu2", &au, nullptr); Player& p = g.fe->player(); PadState pad; auto tap = [&](uint16_t b) { pad.buttons = b; g.fe->Update(pad, 1.0 / 60); pad.buttons = 0; g.fe->Update(pad, 1.0 / 60); };
  auto line = [&] { const Value s = p.vm().Get(g.main, "subsTarget"); return s.IsObj() ? p.vm().ToStr(p.vm().Get(s, "text")) : std::string(); };
  tap(pad::RB); tap(pad::RB); g.Call("DriveSub", "e5_swap_wantthisjob"); const std::string pt = line(); CHECK(p.language() == 1 && !pt.empty());
  tap(pad::R3); CHECK(g.fe->menuOpen()); CHECK(au.paused); CHECK(g.fe->menuRow() == 1); const uint32_t at = p.tick(); for (int i = 0; i < 60; ++i) g.fe->Update(pad, 1.0 / 60); CHECK(p.tick() == at);
  tap(pad::Down); tap(pad::B); CHECK(!g.fe->menuOpen()); CHECK(!au.paused); CHECK(p.language() == 1); CHECK(line() == pt);  // left as it was
  tap(pad::L3); tap(pad::Down); tap(pad::A); CHECK(p.language() == 3); CHECK(!line().empty() && line() != pt);                  // the line on screen changes with it
  tap(pad::Start); tap(pad::R3); tap(pad::R3); CHECK(g.fe->paused() && au.paused); tap(pad::Start); CHECK(!au.paused);          // over the pause, which stays
  tap(pad::R3); for (int i = 0; i < 9 && g.fe->menuRow() != p.languages().size(); ++i) tap(pad::Down); tap(pad::A); CHECK(!p.SubtitlesOn()); CHECK(line().empty()); g.Call("DriveSub", "e5_swap_wantthisjob"); CHECK(line().empty());
  tap(pad::R3); CHECK(g.fe->menuRow() == p.languages().size()); tap(pad::Down); tap(pad::A); CHECK(p.SubtitlesOn() && p.language() == 0); CHECK(g.errors == 0);
}

static void TestSync(const std::string& baked) {  // sound and picture must meet again after a stall, a slow start, and a slow drive
  HostFs fs; Mixer mix(fs, 48000); Ctm g(baked, "/tmp/hstests_sync", &mix, nullptr); PadState pad; std::vector<float> l(256), r(256); double owed = 0; bool pump = true;
  auto sound = [&](double s) { owed += s * 48000; while (owed >= 256) { if (pump) while (mix.Pump()) {} mix.Mix(l.data(), r.data(), 256); owed -= 256; } };
  auto run = [&](double s) { for (int i = int(s * 60); i > 0; --i) { g.fe->Update(pad, 1.0 / 60); sound(1.0 / 60); } };
  auto drift = [&] { double d = 9; if (!g.fe->player().StreamDrift(&d)) return 9.0; return std::fabs(d); };
  pump = false; g.Call("StartScene", "CtM_A0Intro"); run(.4); CHECK(drift() < .1); pump = true; run(1); CHECK(drift() < .1);  // the picture waited for the late sound
  sound(1.5); g.fe->Update(pad, 1.5); run(.5); CHECK(drift() < .1);                                                            // the game was stuck: the sound waited
  for (int i = 0; i < 6; ++i) { sound(.12); g.fe->Update(pad, .12); } run(.5); CHECK(drift() < .1);                              // slow frames: the picture caught up
  pump = false; run(4); pump = true; run(2); CHECK(drift() < .1); CHECK(g.errors == 0);                                         // the drive stopped delivering for a while
}

static void TestReadAhead(const std::string& baked) {  // reading ahead changes when shapes are read, never what is drawn
  ShapeLoader ld; std::atomic<bool> quit{false}; std::thread w([&] { while (!quit) if (!ld.Step()) std::this_thread::sleep_for(std::chrono::microseconds(200)); });
  {
    Ctm a(baked, "/tmp/hstests_a", nullptr, nullptr), b(baked, "/tmp/hstests_b", nullptr, &ld); std::vector<DrawCmd> la, lb; bool same = true; size_t shapes = 0;
    for (const char* s : {"CtM_A0Intro", "CtMUnderBattle", "CtMCannon"}) {
      a.Call("StartScene", s); b.Call("StartScene", s);
      for (int k = 0; k < 120; ++k) {
        a.fe->Update(PadState(), 1 / 24.0); b.fe->Update(PadState(), 1 / 24.0); a.fe->Draw(1, &la); b.fe->Draw(1, &lb); same = same && la.size() == lb.size();
        for (size_t i = 0; same && i < la.size(); ++i) { if (la[i].op != DrawCmd::Shape) continue; const Shape *x = la[i].pack->Get(la[i].id), *y = lb[i].pack->Get(lb[i].id); ++shapes; same = la[i].id == lb[i].id && x && y && x->parts.size() == y->parts.size(); for (size_t q = 0; same && q < x->parts.size(); ++q) same = x->parts[q].v == y->parts[q].v && x->parts[q].idx == y->parts[q].idx; }
        a.fe->player().Trim(1u << 20); b.fe->player().Trim(1u << 20);
      }
    }
    CHECK(same); CHECK(shapes > 1000); CHECK(a.errors + b.errors == 0); quit = true; w.join();
  }
}

int main(int argc, char** argv) {
  TestIma(); TestPackedShapes(); TestMixer(); TestSaves(); if (argc > 1) { TestGame(argv[1]); TestCrewmateBar(argv[1]); TestSync(argv[1]); TestSubtitles(argv[1]); TestArt(argv[1]); TestMenu(argv[1]); TestReadAhead(argv[1]); } else std::printf("no data folder given: game tests skipped\n");
  std::printf("%d checks, %d failed\n", checks, fails); return fails ? 1 : 0;
}
