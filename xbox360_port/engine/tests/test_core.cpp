// test_core.cpp - checks that run without the console. Real-data tests need HS_ROOT=<baked/HenryFtC>.
#include <cstdio>
#include <cstdlib>
#include <cstring>

#include "assets.h"
#include "byteorder.h"
#include "game.h"
#include "platform_host.h"

using namespace hs;

static int g_fail = 0, g_run = 0;
#define CHECK(c) do { ++g_run; if (!(c)) { ++g_fail; std::fprintf(stderr, "FAIL %s:%d  %s\n", __FILE__, __LINE__, #c); } } while (0)

struct RecHost : VmHost {
  std::vector<std::string> subs, fails, unh, ach;
  int saves = 0, menu = 0;
  void OnSubtitle(const std::string& k) override { subs.push_back(k); }
  void OnShowFail(const std::string& l, const std::string& last, const std::string&) override { fails.push_back(l + ">" + last); }
  void OnMainMenu() override { ++menu; }
  void OnToggle(const char*) override {}
  void OnNextGame() override {}
  void OnMusic(bool, const std::string&, const std::vector<std::string>&) override {}
  void OnAchievement(const std::string& id) override { ach.push_back(id); }
  void OnOpenUrl(const std::string&) override {}
  void OnSceneChanged(const Scene&) override {}
  void OnUnhandled(const std::string& c, const std::vector<std::string>&) override { unh.push_back(c); }
  void OnSave() override { ++saves; }
};

static void TestEndian() {
  const uint8_t b[4] = {0x12, 0x34, 0x56, 0x78};
  CHECK(ReadBE32(b) == 0x12345678u && ReadLE32(b) == 0x78563412u);
  CHECK(ReadBE16(b) == 0x1234 && ReadLE16(b) == 0x3412);
  CHECK(Swap32(0x12345678u) == 0x78563412u && Swap16(0x1234) == 0x3412);
  uint8_t pcm[4] = {1, 2, 3, 4};
  PcmLe16ToHost(pcm, 4);
  CHECK(kHostBigEndian ? (pcm[0] == 2 && pcm[1] == 1) : (pcm[0] == 1 && pcm[1] == 2));
  uint8_t w[4]; WriteBE32(w, 0xA1B2C3D4u); CHECK(w[0] == 0xA1 && w[3] == 0xD4);
  CHECK(NextPow2(1280) == 2048 && NextPow2(720) == 1024 && NextPow2(1) == 1 && NextPow2(1024) == 1024);
}

static void TestState() {
  GameState s;
  s.SetPath("a", 2); CHECK(s.GetPath("a") == 2 && s.mostRecentPath == "a1");
  s.SetPath("a", 1); CHECK(s.GetPath("a") == 2);  // never goes backwards
  s.SetPath("c", 10); CHECK(s.GetPath("c") == 10);
  s.SetPath("c", 9); CHECK(s.GetPath("c") == 11);  // FtCMain.SetPath: reaching 9 after 10 merges to 11 (val==9 && cur==10)
  s.SetPath("a", 8); s.SetPath("e", 6); CHECK(s.EndingCount() == 3);  // a>7, c>4, e>5
  CHECK(s.RegisterFail("ftc_command") && !s.RegisterFail("ftc_command") && s.totalFails == 2);
  CHECK(!s.RegisterFail("ftc_mlg") && s.totalFails == 2);
  CHECK(s.FailsByGroup("a1") == 1 && s.FailsByGroup("zz") == 0);
  s.nailed.insert("x"); s.achievements.insert("ftc_fails"); s.bios.insert("ftc_henry");
  auto bytes = SaveCodec::Encode(s);
  GameState t; std::string e;
  CHECK(SaveCodec::Decode(bytes, &t, &e));
  CHECK(t.uniqueFails == s.uniqueFails && t.paths == s.paths && t.totalFails == s.totalFails && t.nailed == s.nailed &&
        t.achievements == s.achievements && t.bios == s.bios);
  bytes[bytes.size() / 2] ^= 0x40;
  CHECK(!SaveCodec::Decode(bytes, &t, &e) && e == "crc mismatch");
  CHECK(!SaveCodec::Decode({}, &t, &e));
  CHECK(SaveCodec::Crc32(reinterpret_cast<const uint8_t*>("123456789"), 9) == 0xCBF43926u);  // standard check value
}

static void TestInput() {
  InputMapper m;
  PadState p; p.buttons = pad::Down;
  auto f = m.Update(p, 0.016); CHECK(f.down);
  f = m.Update(p, 0.016); CHECK(!f.down);              // held, inside initial delay
  f = m.Update(p, 0.4); CHECK(f.down);                 // repeat fires
  p.buttons = 0; p.ly = 7000; f = m.Update(p, 0.016); CHECK(!f.up);   // inside deadzone
  p.ly = 9000; f = m.Update(p, 0.016); CHECK(f.up);                   // outside deadzone
  p.ly = 0; p.buttons = pad::A; f = m.Update(p, 0.016); CHECK(f.confirm);
  f = m.Update(p, 0.016); CHECK(!f.confirm);           // edge only
}

static void TestWav() {
  std::vector<uint8_t> w = {'R','I','F','F',0,0,0,0,'W','A','V','E','f','m','t',' ',16,0,0,0,1,0,2,0,0x44,0xAC,0,0,0x10,0xB1,2,0,4,0,16,0,
                            'L','I','S','T',2,0,0,0,'x','x','d','a','t','a',8,0,0,0, 1,2,3,4,5,6,7,8};
  WavStream s; std::string e;
  CHECK(s.Open(w, &e) && s.channels() == 2 && s.sampleRate() == 44100 && s.dataBytes() == 8);
  uint8_t buf[16]; size_t n = s.Read(buf, 6);
  CHECK(n == 6 && (kHostBigEndian ? buf[0] == 2 : buf[0] == 1));
  CHECK(s.Read(buf, 16) == 2 && s.Read(buf, 16) == 0);
  w[20] = 3;  // not PCM
  CHECK(!WavStream().Open(w, &e));
  CHECK(!WavStream().Open({1, 2, 3}, &e));
}

static void TestTextureCache() {
  SoftRenderer r(64, 64);
  HostFs fs;
  std::string dir = "/tmp/hs_test_frames";
  std::string cmd = "rm -rf " + dir + " && mkdir -p " + dir + "/7";
  CHECK(std::system(cmd.c_str()) == 0);
  for (int i = 1; i <= 4; ++i) {  // 40x20 images -> POT 64x32x4 = 8192 bytes each
    SoftRenderer t(40, 20);
    t.Begin(Rgba(i * 10, 0, 0));
    CHECK(t.SavePng(dir + "/7/" + std::to_string(i) + ".png"));
  }
  FrameIndex idx; idx.Scan(fs, dir);
  CHECK(idx.Has(7) && idx.Resolve(7, 3) == 3 && idx.Resolve(7, 99) == 4 && idx.Resolve(7, 0) == 1 && idx.Resolve(8, 1) == 0);
  TextureCache c(r, fs, dir, 2 * 8192 + 100);  // room for two
  CHECK(c.Get(7, 1) != kNoTex && c.Get(7, 2) != kNoTex);
  CHECK(c.Entries() == 2 && c.BytesUsed() == 2 * 8192);
  CHECK(c.Get(7, 3) != kNoTex);  // evicts frame 1 (LRU)
  CHECK(c.Entries() == 2 && r.LiveTextures() == 2);
  CHECK(c.Get(7, 9) == kNoTex);  // missing file
  c.Clear(); CHECK(r.LiveTextures() == 0);
}

static void TestRealPack(const std::string& root) {
  HostFs fs;
  std::vector<uint8_t> b; std::string e;
  CHECK(fs.ReadAll(root + "/scenes.hsp", &b));
  ScenePack p; CHECK(p.Load(b, &e));
  CHECK(p.SceneCount() > 600 && p.Fps() == 30.f);
  { auto bad = b; bad[0] = 'X'; ScenePack q; CHECK(!q.Load(bad, &e)); }
  { auto cut = b; cut.resize(cut.size() / 2); ScenePack q; CHECK(!q.Load(cut, &e)); }
  { auto cut = b; cut.resize(10); ScenePack q; CHECK(!q.Load(cut, &e)); }
  auto r = p.ResolveStart("storagesolo");
  CHECK(r.scene && p.Str(r.scene->name) == "FtC_A1_Storage" && r.label == "storagesolo" && p.LabelFrame(*r.scene, "storagesolo") == 313);
  CHECK(p.ResolveStart("FtCCommand").scene && p.ResolveStart("FtCCommand").label.empty());
  CHECK(!p.ResolveStart("does_not_exist").scene);

  // QTE window: FtC_A2_Powerjump - click 'landing' during frames 97..160 => "yes"(162), timeout at 161 => "no"(206).
  GameState gs; RecHost h; SceneVM vm(p, gs, h);
  CHECK(vm.StartScene("FtCPowerJump") && vm.frame() == 1);
  for (int i = 0; i < 96; ++i) vm.Tick();
  CHECK(vm.frame() == 97 && vm.handlers().size() == 1 && vm.handlers()[0].target == "landing");
  CHECK(vm.ActivateByTarget("landing"));
  CHECK(vm.frame() == 162 && gs.nailed.count("powerjump") == 1 && vm.handlers().empty());
  GameState gs2; RecHost h2; SceneVM vm2(p, gs2, h2);
  vm2.StartScene("FtCPowerJump");
  for (int i = 0; i < 160; ++i) vm2.Tick();
  CHECK(vm2.frame() == 161 || vm2.frame() == 206);  // 161 script jumps straight to "no"
  CHECK(vm2.frame() == 206 && gs2.nailed.empty());

  // Fail flow: choice screen -> Command scene -> frame 392 ShowFail -> retry key returns to the choice label.
  GameState gs3; RecHost h3; SceneVM vm3(p, gs3, h3);
  CHECK(vm3.StartScene("storagesolo") && vm3.frame() == 313 && vm3.playing() == false);
  CHECK(gs3.GetPath("a") == 2);
  CHECK(vm3.ActivateByTarget("command") && p.Str(vm3.scene()->name) == "FtC_A1_Command");
  for (int i = 0; i < 400 && h3.fails.empty(); ++i) vm3.Tick();
  CHECK(h3.fails.size() == 1 && h3.fails[0] == "ftc_command>storagesolo");
  CHECK(gs3.uniqueFails.count("ftc_command") == 1 && gs3.totalFails == 1 && h3.saves >= 2);
  CHECK(vm3.StartScene(gs3.uniqueFails.empty() ? "" : "storagesolo") && vm3.frame() == 313);

  // Intro: skip button jumps to the choice label, whose handlers start the 4 branches.
  GameState gs4; RecHost h4; SceneVM vm4(p, gs4, h4);
  vm4.StartScene("FtCIntro");
  for (int i = 0; i < 40; ++i) vm4.Tick();
  CHECK(vm4.ActivateByTarget("skipbutton") && vm4.frame() == 767 && !vm4.playing());
  CHECK(vm4.ActivateByTarget("dead") && p.Str(vm4.scene()->name) == "FtC_AA0_Dead");
}

static void TestGameFlow(const std::string& root) {
  SoftRenderer r(1280, 720); NullAudio a; HostFs fs;
  std::string save = "/tmp/hs_test_save";
  CHECK(std::system(("rm -rf " + save).c_str()) == 0);
  GameConfig cfg; cfg.gameRoot = root; cfg.saveDir = save;
  Game g(cfg, r, a, fs);
  std::string e;
  CHECK(g.Init(&e));
  CHECK(g.mode() == Mode::MainMenu);
  InputFrame confirm; confirm.confirm = true;
  InputFrame down; down.down = true;
  g.StartAt("storagesolo");
  CHECK(g.mode() == Mode::Playing && g.vm().frame() == 313);
  auto t = g.FocusableTargets();
  CHECK(t.size() == 4 && t[0] == "command");  // registration order == FtC_A1_Storage.frame313
  // Spatial focus on baked layout (1112@313): command is top-left, pickpocket top-right, whoopee bottom-left, sprint bottom-right.
  g.Update(InputFrame{}, 0.016);
  CHECK(g.focusTarget() == "command");
  InputFrame right; right.right = true;
  InputFrame dn; dn.down = true;
  InputFrame lf; lf.left = true;
  g.Update(right, 0.016); CHECK(g.focusTarget() == "pickpocket");
  g.Update(dn, 0.016);    CHECK(g.focusTarget() == "sprint");
  g.Update(lf, 0.016);    CHECK(g.focusTarget() == "whoopee");
  InputFrame up; up.up = true;
  g.Update(up, 0.016);    CHECK(g.focusTarget() == "command");
  g.Render();             // draws the over-state overlay for the focused button
  g.Update(confirm, 0.016);
  CHECK(g.pack().Str(g.vm().scene()->name) == "FtC_A1_Command");
  for (int i = 0; i < 400 && g.mode() == Mode::Playing; ++i) g.StepTimeline();
  CHECK(g.mode() == Mode::Fail && g.failLabel() == "ftc_command");
  g.Update(confirm, 0.016);  CHECK(g.mode() == Mode::Fail);       // buttons not bound before frame 14
  for (int i = 0; i < 15; ++i) g.StepTimeline();
  g.Render();
  g.Update(confirm, 0.016);
  CHECK(g.mode() == Mode::Playing && g.vm().frame() == 313);       // retry -> choice screen
  // persistence: a second Game on the same save dir sees the fail
  Game g2(cfg, r, a, fs); CHECK(g2.Init(&e));
  CHECK(g2.state().uniqueFails.count("ftc_command") == 1 && g2.state().totalFails == 1);
  // corrupt save => fresh state, no crash
  std::vector<uint8_t> junk = {1, 2, 3};
  CHECK(fs.WriteAtomic(save + "/ftc.hsv", junk));
  Game g3(cfg, r, a, fs); CHECK(g3.Init(&e) && g3.state().uniqueFails.empty());
}

int main() {
  TestEndian(); TestState(); TestInput(); TestWav(); TestTextureCache();
  if (const char* root = std::getenv("HS_ROOT")) { TestRealPack(root); TestGameFlow(root); }
  else std::printf("HS_ROOT not set: real-data tests skipped\n");
  std::printf("%d checks, %d failed\n", g_run, g_fail);
  return g_fail ? 1 : 0;
}
