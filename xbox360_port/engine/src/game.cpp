#include "game.h"
#include "vector_frames.h"

#include <algorithm>
#include <cstdio>
#include <cstdlib>
#include <sstream>
#include <utility>

namespace hs {
namespace {

const char* const kMenuItems[] = {"NEW GAME", "CONTINUE", "ACHIEVEMENTS", "QUIT"};
constexpr size_t kMenuCount = 4;
const char* const kPauseItems[] = {"RESUME", "MAIN MENU"};
constexpr uint32_t kFailSettleFrame = 14;  // FtC_0_FailScreen.frame14(): stop() + buttons bound

// Parses the original "key=value\n" subtitle format (FtCMain.LoadSubs): '\\n' -> newline, CR stripped.
void ParseSubs(const std::string& text, std::map<std::string, std::string>& out) {
  std::istringstream in(text);
  std::string line;
  while (std::getline(in, line)) {
    if (!line.empty() && line.back() == '\r') line.pop_back();
    auto eq = line.find('=');
    if (eq == std::string::npos) continue;
    std::string v = line.substr(eq + 1);
    for (size_t p; (p = v.find("\\n")) != std::string::npos;) v.replace(p, 2, "\n");
    out[line.substr(0, eq)] = v;
  }
}

}  // namespace

// Facts from Main.as (StartBtB/EtP/StD/ItA/FtC/CtM), each <G>Main (Scale, TotalUniqueFailCount) and the stage frame rates it sets.
std::vector<GameProfile> DefaultProfiles() {
  return {
      {"btb", "Breaking the Bank", "Henry", "btb.hsp", "BtBIntro", "btb_main", "BtB_FailScreen", "btb.hsv", 1.0f, 24, 5},
      {"etp", "Escaping the Prison", "Henry", "etp.hsp", "EtPIntro", "MainMenu", "EtP_FailScreen", "etp.hsv", 1.608f, 30, 18},
      {"std", "Stealing the Diamond", "Henry", "std.hsp", "StDIntro", "main", "StDFailScreen", "std.hsv", 1.0f, 30, 40},
      {"ita", "Infiltrating the Airship", "Henry", "ita.hsp", "ItAIntro", "mainchoice", "ItA_0_Failscreen", "ita.hsv", 1.5f, 24, 60},
      {"ftc", "Fleeing the Complex", "HenryFtC", "scenes.hsp", "FtCIntro", "mainchoice", "FtC_0_FailScreen", "ftc.hsv", 1.5f, 24, 60},
      {"ctm", "Completing the Mission", "HenryCtM", "scenes.hsp", "CtMHub", "CtMHub", "CtM_0_Failscreen", "ctm.hsv", 1.0f, 24, 164},
  };
}

bool Game::LoadProfile(size_t i, std::string* err) {
  auto fail = [&](const std::string& m) { if (err) *err = m; return false; };
  if (cfg_.profiles.empty()) cfg_.profiles = DefaultProfiles();
  if (i >= cfg_.profiles.size()) return fail("no such game");
  const GameProfile& P = cfg_.profiles[i];
  std::string root = fs_.Join(cfg_.collectionRoot, P.root), e;
  std::vector<uint8_t> bytes;
  ScenePack np;
  if (!fs_.ReadAll(fs_.Join(root, P.pack), &bytes) || !np.Load(bytes, &e)) return fail(P.id + ": scene pack: " + e);
  auto nv = std::make_unique<VectorFrames>(P.zoom, 1280, 720);
  if (!nv->Open(fs_, root, &e)) return fail(P.id + ": " + e);
  vm_.Reset();
  player_.reset();
  pack_ = std::move(np);
  vec_ = std::move(nv);
  player_ = std::make_unique<VectorPlayer>(vec_->timeline());
  vm_.AttachPlayer(player_.get());
  cfg_.gameRoot = root; cfg_.vectorRoot = root; cfg_.vectorZoom = P.zoom; cfg_.vectorLive = true;
  cfg_.failScreenClass = P.failClass; cfg_.saveName = P.saveName;
  fps_ = P.fps;
  state_ = GameState(); state_.game = P.id; state_.totalUniqueFails = P.totalFails;
  if (fs_.ReadAll(fs_.Join(cfg_.saveDir, cfg_.saveName), &bytes)) {
    GameState loaded;
    if (SaveCodec::Decode(bytes, &loaded, &e)) { loaded.game = P.id; loaded.totalUniqueFails = P.totalFails; state_ = std::move(loaded); }
  }
  focusTarget_.clear(); failLabel_.clear(); subtitleText_.clear();
  profile_ = int(i);
  Log("game: " + P.title);
  return true;
}

bool Game::Init(std::string* err) {
  auto fail = [&](const std::string& m) { if (err) *err = m; return false; };
  std::vector<uint8_t> bytes;
  if (!cfg_.collectionRoot.empty() && cfg_.gameRoot.empty()) cfg_.gameRoot = fs_.Join(cfg_.collectionRoot, "HenryFtC");
  if (!fs_.ReadAll(fs_.Join(cfg_.gameRoot, "scenes.hsp"), &bytes)) return fail("cannot read scenes.hsp");
  std::string e;
  if (!pack_.Load(bytes, &e)) return fail("scenes.hsp: " + e);
  fps_ = cfg_.fpsOverride > 0 ? cfg_.fpsOverride : pack_.Fps();

  std::string savePath = fs_.Join(cfg_.saveDir, cfg_.saveName);
  if (fs_.ReadAll(savePath, &bytes)) {
    GameState loaded;
    if (SaveCodec::Decode(bytes, &loaded, &e)) state_ = std::move(loaded);
    else Log("save ignored (" + e + "): starting fresh");
  }

  frames_.Scan(fs_, fs_.Join(cfg_.gameRoot, "frames"));
  cache_ = std::make_unique<TextureCache>(r_, fs_, fs_.Join(cfg_.gameRoot, "frames"), cfg_.textureBudget);
  if (!cfg_.vectorRoot.empty()) {
    vec_ = std::make_unique<VectorFrames>(cfg_.vectorZoom, 1280, 720);
    std::string ve;
    if (vec_->Open(fs_, cfg_.vectorRoot, &ve)) {
      if (cfg_.vectorLive) { player_ = std::make_unique<VectorPlayer>(vec_->timeline()); vm_.AttachPlayer(player_.get()); Log("vector live: " + cfg_.vectorRoot); }
      else { frames_.SetSource(vec_.get()); cache_->SetSource(vec_.get()); Log("vector frames: " + cfg_.vectorRoot); }
    }
    else { Log("vector packs not used: " + ve); vec_.reset(); }
  }
  if (const Scene* s = pack_.FindScene(cfg_.failScreenClass)) failScreenSym_ = s->symbol;

  std::vector<uint8_t> tsv;  // "#symbol <id>" then "label<TAB>first<TAB>last"
  if (fs_.ReadAll(fs_.Join(cfg_.gameRoot, "fail_words.tsv"), &tsv)) {
    std::istringstream in(std::string(tsv.begin(), tsv.end()));
    std::string line;
    while (std::getline(in, line)) {
      if (line.rfind("#symbol ", 0) == 0) { failWordsSym_ = uint32_t(std::strtoul(line.c_str() + 8, nullptr, 10)); continue; }
      char lab[128];
      unsigned a = 0, b = 0;
      if (std::sscanf(line.c_str(), "%127[^\t]\t%u\t%u", lab, &a, &b) == 3) failWords_[lab] = {a, b};
    }
  }
  std::string fe;
  haveFont_ = font_.Load(fs_, r_, fs_.Join(cfg_.gameRoot, "ui/font.bmf"), fs_.Join(cfg_.gameRoot, "ui/font.png"), &fe);
  if (!haveFont_) Log("font unavailable: " + fe);

  // Four lines hard-coded in FtCMain.LoadSubs; the rest lives in the external ftc_<lang>.txt (not in the SWF).
  subs_["b_acrobatics_whyboxes"] = "Why do we have so many boxes here anyway?";
  subs_["b_acrobatics_what"] = "What?";
  subs_["b_acrobatics_stop"] = "HEY STOP!";
  subs_["b_item_where"] = "Where did he...";
  if (!cfg_.subsFile.empty() && fs_.ReadAll(cfg_.subsFile, &bytes)) ParseSubs(std::string(bytes.begin(), bytes.end()), subs_);
  if (!cfg_.collectionRoot.empty()) {
    if (!LoadProfile(4, &e)) return fail(e);
    cfg_.uiRoot = fs_.Join(cfg_.collectionRoot, "Henry");
  }
  if (!cfg_.uiRoot.empty()) {
    ui_ = std::make_unique<TextureCache>(r_, fs_, fs_.Join(cfg_.uiRoot, "frames"), size_t(48) << 20);
    mode_ = Mode::Title; titleFrame_ = 1; titleExit_ = false;
  } else mode_ = Mode::MainMenu;
  return true;
}

void Game::BeginPlay(const std::string& key) {
  mode_ = Mode::Playing;
  acc_ = 0;
  focus_ = 0;
  subtitleText_.clear();
  if (!vm_.StartScene(key)) { Log("unknown scene key: " + key); mode_ = Mode::MainMenu; }
}

bool Game::IsChrome(const std::string& t) const {
  static const char* const k[] = {"menu", "ach", "bio", "choicemap", "map", "bios_ftc", "skipbutton", "retryButton"};
  for (auto* c : k) if (t == c) return true;
  return false;
}

std::vector<std::string> Game::FocusableTargets() const {
  std::vector<std::string> v;
  for (auto& h : vm_.handlers())
    if (h.event == Event::Click && !IsChrome(h.target)) v.push_back(h.target);
  return v;
}

// ---------------------------------------------------------------- button layout
const std::vector<Game::Btn>* Game::LayoutFor(uint32_t symbol, uint32_t frame) {
  uint64_t key = (uint64_t(symbol) << 32) | frame;
  auto it = layouts_.find(key);
  if (it != layouts_.end()) return it->second.empty() ? nullptr : &it->second;
  auto& v = layouts_[key];
  std::string base = std::to_string(symbol) + "_" + std::to_string(frame);
  std::vector<uint8_t> tsv;
  std::string dir = fs_.Join(cfg_.gameRoot, "buttons");
  if (!fs_.ReadAll(fs_.Join(dir, base + ".tsv"), &tsv)) return nullptr;
  std::istringstream in(std::string(tsv.begin(), tsv.end()));
  std::string line;
  while (std::getline(in, line)) {
    char t[64], f[160];
    int x, y, w, h, ox, oy;
    if (std::sscanf(line.c_str(), "%63[^\t]\t%d\t%d\t%d\t%d\t%159[^\t]\t%d\t%d", t, &x, &y, &w, &h, f, &ox, &oy) != 8) continue;
    Btn b{t, {x, y, w, h}, kNoTex, {ox, oy, 0, 0}};
    std::vector<uint8_t> png;
    Image img;
    if (fs_.ReadAll(fs_.Join(dir, f), &png) && DecodePng(png, &img)) {
      b.overR.w = img.w; b.overR.h = img.h;
      b.over = r_.CreateTexture(img);
    }
    v.push_back(std::move(b));
  }
  return v.empty() ? nullptr : &v;
}

std::vector<std::pair<size_t, const Game::Btn*>> Game::Ring() {
  std::vector<std::pair<size_t, const Btn*>> ring;
  const Scene* sc = vm_.scene();
  if (!sc) return ring;
  auto& hs = vm_.handlers();
  for (size_t i = 0; i < hs.size(); ++i) {
    if (hs[i].event != Event::Click) continue;
    const auto* lay = LayoutFor(sc->symbol, hs[i].frame);
    if (!lay) continue;
    for (auto& b : *lay) if (b.target == hs[i].target) ring.emplace_back(i, &b);
  }
  return ring;
}

// Nearest button in the pressed direction: primary axis distance + 2x lateral offset (classic spatial navigation).
void Game::MoveFocus(int dx, int dy) {
  auto ring = Ring();
  const Btn* cur = nullptr;
  for (auto& e : ring) if (e.second->target == focusTarget_) cur = e.second;
  if (!cur) return;
  double cx = cur->r.x + cur->r.w / 2.0, cy = cur->r.y + cur->r.h / 2.0, best = 1e18;
  const Btn* pick = nullptr;
  for (auto& e : ring) {
    const Btn* b = e.second;
    if (b == cur) continue;
    double ex = b->r.x + b->r.w / 2.0 - cx, ey = b->r.y + b->r.h / 2.0 - cy;
    double along = dx ? ex * dx : ey * dy, lateral = dx ? ey : ex;
    if (along <= 1) continue;
    double score = along + 2.0 * (lateral < 0 ? -lateral : lateral);
    if (score < best) { best = score; pick = b; }
  }
  if (pick) focusTarget_ = pick->target;
}

// Live mode: buttons are the clips the scripts registered click handlers on; their rectangle is the union of their art.
std::vector<Game::VBtn> Game::VRing() {
  std::vector<VBtn> out;
  if (!player_ || !vec_) return out;
  const bool overlay = !player_->overlays().empty();
  const auto& hs = vm_.handlers();
  for (size_t i = 0; i < hs.size(); ++i) {
    if (hs[i].event != Event::Click) continue;
    Inst* t = vm_.TargetInst(hs[i]);
    if (!t || !t->visible) continue;
    if (overlay && !player_->IsOverlay(t)) continue;  // the fail screen is modal
    float b[4];
    if (!InstBounds(*t, vec_->shapes(), cfg_.vectorZoom, b)) continue;
    // Absolute position: add the ancestors' transforms.
    float x0 = b[0], y0 = b[1], x1 = b[2], y1 = b[3];
    for (const Inst* p = t->parent; p; p = p->parent) {
      float xs[4] = {x0, x1, x0, x1}, ys[4] = {y0, y0, y1, y1}, mnx = 1e30f, mny = 1e30f, mxx = -1e30f, mxy = -1e30f;
      for (int k = 0; k < 4; ++k) {
        float X = p->m[0] * xs[k] + p->m[2] * ys[k] + p->m[4] * cfg_.vectorZoom / 20.f, Y = p->m[1] * xs[k] + p->m[3] * ys[k] + p->m[5] * cfg_.vectorZoom / 20.f;
        mnx = std::min(mnx, X); mny = std::min(mny, Y); mxx = std::max(mxx, X); mxy = std::max(mxy, Y);
      }
      x0 = mnx; y0 = mny; x1 = mxx; y1 = mxy;
    }
    out.push_back({i, hs[i].owner, hs[i].target, {int(x0), int(y0), int(x1 - x0), int(y1 - y0)}});
  }
  return out;
}

void Game::VFocus(const std::string& key) {
  if (key == focusTarget_) return;
  const auto& hs = vm_.handlers();
  for (size_t i = 0; i < hs.size(); ++i) if (VKey(hs[i]) == focusTarget_) vm_.SetHover(i, false);
  focusTarget_ = key;
  for (size_t i = 0; i < hs.size(); ++i) if (VKey(hs[i]) == key) vm_.SetHover(i, true);
}

// ---------------------------------------------------------------- VmHost
void Game::OnSubtitle(const std::string& key) {
  auto it = subs_.find(key);
  subtitleText_ = it == subs_.end() ? std::string() : it->second;  // FtCMain.DriveSub: empty when unknown
}

void Game::OnShowFail(const std::string& label, const std::string& last, const std::string& failName) {
  (void)failName;
  if (player_) {  // the original adds the fail screen on top of the running scene and tells it which words to show
    const Scene* fs = pack_.FindScene(cfg_.failScreenClass);
    if (fs && player_->tl().Sprite(uint16_t(fs->symbol))) {
      failLabel_ = label; failRetry_ = last;
      Inst* o = player_->PushOverlay(uint16_t(fs->symbol));
      o->vars["failwordLabel"] = label;
      focusTarget_.clear();
      Log("fail: " + label + " unique=" + std::to_string(state_.uniqueFails.size()));
      return;  // queued enter events run with the next Tick (labels are set before the first script)
    }
  }
  mode_ = Mode::Fail;
  failLabel_ = label;
  failRetry_ = last;
  failTick_ = 0;
  Log("fail: " + label + " (retry -> " + last + ") unique=" + std::to_string(state_.uniqueFails.size()) +
      " total=" + std::to_string(state_.totalFails));
}

void Game::OnMainMenu() { audio_.StopAll(); mode_ = Mode::MainMenu; }

void Game::OnToggle(const char* panel) {
  if (mode_ == Mode::Panel) { mode_ = before_; return; }
  before_ = mode_;
  panelName_ = panel;
  mode_ = Mode::Panel;
}

void Game::OnMusic(bool start, const std::string& name, const std::vector<std::string>&) {
  // Looping music classes are embedded Sound symbols; their PCM is baked under audio/snd (symbol-class names: FILL map).
  if (!start && name == "*") { audio_.StopAll(); return; }  // SoundMixer.stopAll()
  Log(std::string(start ? "music start: " : "music stop: ") + name);
}

void Game::OnSceneChanged(const Scene& s) {
  audio_.StopAll();
  char name[64];
  std::snprintf(name, sizeof name, "audio/stream/sprite_%05u.wav", s.symbol);
  std::string p = fs_.Join(cfg_.gameRoot, name);
  if (fs_.Exists(p)) audio_.PlayStream(p, false, 1.0f);
}

void Game::OnUnhandled(const std::string& callee, const std::vector<std::string>& args) {
  std::string s = callee + "(";
  for (size_t i = 0; i < args.size(); ++i) s += (i ? "," : "") + args[i];
  unhandled_.push_back(s + ")");
  Log("unhandled op: " + unhandled_.back());
}

void Game::OnSave() {
  if (!fs_.WriteAtomic(fs_.Join(cfg_.saveDir, cfg_.saveName), SaveCodec::Encode(state_))) Log("SAVE FAILED");
}

// ---------------------------------------------------------------- update
void Game::StepTimeline() {
  if (mode_ == Mode::Playing) vm_.Tick();
  else if (mode_ == Mode::Fail) ++failTick_;
  else if (mode_ == Mode::Title) StepTitle();
}

void Game::Update(const InputFrame& in, double dt) {
  ++uiTick_;
  switch (mode_) {
    case Mode::Title: HandleTitle(in, dt); return;
    case Mode::MainMenu: if (ui_) HandleLauncher(in, dt); else HandleMenu(in); return;
    case Mode::Playing: HandlePlaying(in); break;
    case Mode::Fail: HandleFail(in); break;
    case Mode::Pause:
      if (in.up || in.down) pauseSel_ = (pauseSel_ + 1) % 2;
      if (in.pause || in.back) mode_ = Mode::Playing;
      if (in.confirm) { if (pauseSel_ == 0) mode_ = Mode::Playing; else OnMainMenu(); }
      return;
    case Mode::Panel:
      if (in.back || in.confirm || in.pause) mode_ = before_;
      return;
  }
  if (mode_ == Mode::Playing || mode_ == Mode::Fail) {
    acc_ += dt;
    const double step = 1.0 / fps_;
    for (int n = 0; acc_ >= step && n < 4; ++n, acc_ -= step) StepTimeline();
    if (acc_ > 4 * step) acc_ = 0;
  }
}

// Titlescreen.as: plays to frame 76 and stops; a click runs gotoAndPlay("exittrans") (frame 106); frame 137 hands over to the menu.
void Game::StepTitle() {
  if (!titleExit_ && titleFrame_ >= 76) titleFrame_ = 76;
  else ++titleFrame_;
  if (titleFrame_ > 137) mode_ = Mode::MainMenu;
}

void Game::HandleTitle(const InputFrame& in, double dt) {
  uiAcc_ += dt;
  for (; uiAcc_ >= 1.0 / 24.0; uiAcc_ -= 1.0 / 24.0) { StepTitle(); if (mode_ != Mode::Title) return; }
  if (!titleExit_ && titleFrame_ >= 76 && (in.confirm || in.pause)) { titleExit_ = true; titleFrame_ = 106; }
}

// MainScene/menu_MainMenu: six games in a carousel (btb etp std ita ftc ctm), PLAY and Skip Intro under the logo.
void Game::HandleLauncher(const InputFrame& in, double) {
  if (noticeTicks_ > 0) --noticeTicks_;
  if (in.left && menuGame_ > 0) --menuGame_;
  if (in.right && menuGame_ < 5) ++menuGame_;
  if (in.up || in.down) menuFocus_ ^= 1;
  if (in.altX) menuFocus_ = 1, menuGame_ = menuGame_;  // X jumps to Skip Intro like clicking it
  if (!(in.confirm || in.altX)) return;
  if (!cfg_.collectionRoot.empty()) {
    std::string e;
    if (!LoadProfile(size_t(menuGame_), &e)) { Log(e); noticeTicks_ = 120; return; }
    const GameProfile& P = cfg_.profiles[size_t(menuGame_)];
    BeginPlay(menuFocus_ == 0 && !in.altX ? P.introKey : P.skipKey);
    return;
  }
  if (menuGame_ != 4) { noticeTicks_ = 120; return; }  // only Fleeing the Complex is ported so far
  if (menuFocus_ == 0 && !in.altX) StartNewGame(); else BeginPlay("mainchoice");
}

void Game::DrawUi(uint32_t symbol, uint32_t frame) {
  int tw = 0, th = 0;
  TexId t = ui_ ? ui_->Get(symbol, frame, &tw, &th) : kNoTex;
  if (t != kNoTex) r_.DrawTexture(t, {0, 0, r_.Width(), r_.Height()}, {0, 0, tw, th}, 0xFFFFFFFF);
  else r_.FillRect({0, 0, r_.Width(), r_.Height()}, Rgba(20, 24, 48));
}

void Game::HandleMenu(const InputFrame& in) {
  if (in.up) menuSel_ = (menuSel_ + kMenuCount - 1) % kMenuCount;
  if (in.down) menuSel_ = (menuSel_ + 1) % kMenuCount;
  if (!in.confirm) return;
  switch (menuSel_) {
    case 0: StartNewGame(); break;
    case 1: BeginPlay("mainchoice"); break;  // FtCIntro's choice screen, same entry as MainFtC(skipIntro=true)
    case 2: before_ = Mode::MainMenu; panelName_ = "ach"; mode_ = Mode::Panel; break;
    case 3: quit_ = true; break;
  }
}

void Game::HandlePlaying(const InputFrame& in) {
  if (in.pause) { pauseSel_ = 0; mode_ = Mode::Pause; return; }
  auto& hs = vm_.handlers();
  auto byTarget = [&](const char* t) -> int {
    for (size_t i = 0; i < hs.size(); ++i) if (hs[i].target == t && hs[i].event == Event::Click) return int(i);
    return -1;
  };
  if (in.back) {  // B: skip when the scene offers it, otherwise open the pause menu
    int s = byTarget("skipbutton");
    if (s >= 0) { vm_.Activate(size_t(s)); return; }
    pauseSel_ = 0; mode_ = Mode::Pause; return;
  }
  if (in.altX) { int a = byTarget("ach"); if (a >= 0) { vm_.Activate(size_t(a)); return; } }
  if (in.altY) {
    int m = byTarget("choicemap");
    if (m < 0) m = byTarget("map");
    if (m >= 0) { vm_.Activate(size_t(m)); return; }
  }
  if (player_) {
    auto vr = VRing();
    if (vr.empty()) return;
    bool have = false;
    for (auto& b : vr) if (std::to_string(b.owner) + ":" + b.target == focusTarget_) have = true;
    if (!have) {
      const VBtn* pick = &vr.front();
      for (auto& b : vr) if (!IsChrome(b.target)) { pick = &b; break; }
      VFocus(std::to_string(pick->owner) + ":" + pick->target);
    }
    auto cur = [&]() -> const VBtn* { for (auto& b : vr) if (std::to_string(b.owner) + ":" + b.target == focusTarget_) return &b; return nullptr; };
    auto move = [&](int dx, int dy) {
      const VBtn* c = cur(); if (!c) return;
      double cx = c->r.x + c->r.w / 2.0, cy = c->r.y + c->r.h / 2.0, best = 1e18; const VBtn* pk = nullptr;
      for (auto& b : vr) {
        if (&b == c) continue;
        double ex = b.r.x + b.r.w / 2.0 - cx, ey = b.r.y + b.r.h / 2.0 - cy;
        double along = dx ? ex * dx : ey * dy, lat = dx ? ey : ex;
        if (along <= 1) continue;
        double sc = along + 2.0 * (lat < 0 ? -lat : lat);
        if (sc < best) { best = sc; pk = &b; }
      }
      if (pk) VFocus(std::to_string(pk->owner) + ":" + pk->target);
    };
    if (in.left) move(-1, 0);
    if (in.right) move(1, 0);
    if (in.up) move(0, -1);
    if (in.down) move(0, 1);
    if (in.confirm) if (const VBtn* c = cur()) { size_t h = c->handler; focusTarget_.clear(); vm_.Activate(h); }
    return;
  }
  auto ring = Ring();
  if (!ring.empty()) {  // spatial mode: focus sits on the button the player sees
    bool have = false;
    for (auto& e : ring) if (e.second->target == focusTarget_) have = true;
    if (!have) {  // first non-chrome button (registration order), else the first of any
      focusTarget_ = ring.front().second->target;
      for (auto& e : ring) if (!IsChrome(e.second->target)) { focusTarget_ = e.second->target; break; }
    }
    if (in.left) MoveFocus(-1, 0);
    if (in.right) MoveFocus(1, 0);
    if (in.up) MoveFocus(0, -1);
    if (in.down) MoveFocus(0, 1);
    if (in.confirm) for (auto& e : ring) if (e.second->target == focusTarget_) { focusTarget_.clear(); vm_.Activate(e.first); break; }
    return;
  }
  // No baked layout for this screen: fall back to a cycling list over the non-chrome handlers.
  std::vector<size_t> idx;
  for (size_t i = 0; i < hs.size(); ++i) if (hs[i].event == Event::Click && !IsChrome(hs[i].target)) idx.push_back(i);
  if (idx.empty()) { focus_ = 0; return; }
  if (focus_ >= idx.size()) focus_ = 0;
  if (in.up || in.left) focus_ = (focus_ + idx.size() - 1) % idx.size();
  if (in.down || in.right) focus_ = (focus_ + 1) % idx.size();
  if (in.confirm) { vm_.Activate(idx[focus_]); focus_ = 0; }
}

void Game::HandleFail(const InputFrame& in) {
  if (failTick_ < kFailSettleFrame) return;  // buttons are bound at frame 14 in the original
  if (in.confirm) { audio_.StopAll(); BeginPlay(failRetry_); return; }  // retrybuttonClicked
  if (in.back) { OnMainMenu(); return; }                                 // menubuttonClicked
  if (in.altX) { before_ = Mode::Fail; panelName_ = "ach"; mode_ = Mode::Panel; }
  if (in.altY) { before_ = Mode::Fail; panelName_ = "map"; mode_ = Mode::Panel; }
}

// ---------------------------------------------------------------- render
void Game::Text(const std::string& s, int x, int y, float sc, uint32_t c) {
  if (!haveFont_) return;
  font_.Draw(r_, s, x + 2, y + 2, sc, Rgba(0, 0, 0, 200));  // drop shadow
  font_.Draw(r_, s, x, y, sc, c);
}

void Game::DrawLive() {
  const int W = r_.Width(), H = r_.Height();
  if (!player_ || !player_->root()) { r_.FillRect({0, 0, W, H}, Rgba(0, 0, 0)); return; }
  Canvas cv(1280, 720);
  RenderInst(*player_->root(), vec_->shapes(), vec_->timeline(), cv, cfg_.vectorZoom);
  for (const auto& o : player_->overlays()) RenderInst(*o, vec_->shapes(), vec_->timeline(), cv, cfg_.vectorZoom);
  Image img; img.w = 1280; img.h = 720; img.rgba = CanvasToRgba8(cv);
  if (liveTex_ != kNoTex) r_.DestroyTexture(liveTex_);
  liveTex_ = r_.CreateTexture(img);
  if (liveTex_ != kNoTex) r_.DrawTexture(liveTex_, {0, 0, W, H}, {0, 0, 1280, 720}, 0xFFFFFFFF);
}

void Game::DrawFrameOf(uint32_t symbol, uint32_t frame, const char* title) {
  uint32_t f = frames_.Resolve(symbol, frame);
  int tw = 0, th = 0;
  TexId t = f ? cache_->Get(symbol, f, &tw, &th) : kNoTex;
  if (t != kNoTex) { r_.DrawTexture(t, {0, 0, r_.Width(), r_.Height()}, {0, 0, tw, th}, 0xFFFFFFFF); return; }
  r_.FillRect({0, 0, r_.Width(), r_.Height()}, Rgba(24, 24, 40));
  Text(std::string("[frames not baked] ") + title + " sym=" + std::to_string(symbol) + " f=" + std::to_string(frame), 40, 40, 1.0f, Rgba(255, 200, 80));
}

void Game::Render() {
  r_.Begin(Rgba(0, 0, 0));
  const int W = r_.Width(), H = r_.Height();
  switch (mode_) {
    case Mode::Title: DrawUi(32325, uint32_t(titleFrame_)); break;
    case Mode::MainMenu: {
      if (ui_) {
        DrawUi(900001, uint32_t(menuGame_ + 1));
        const bool play = menuFocus_ == 0;
        Rect q = play ? Rect{562, 428, 168, 82} : Rect{562, 508, 168, 36};
        const int t = 4 + int(uiTick_ / 6 % 2) * 2;
        const uint32_t c = Rgba(255, 230, 60);
        r_.FillRect({q.x, q.y, q.w, t}, c); r_.FillRect({q.x, q.y + q.h - t, q.w, t}, c);
        r_.FillRect({q.x, q.y, t, q.h}, c); r_.FillRect({q.x + q.w - t, q.y, t, q.h}, c);
        if (noticeTicks_ > 0) {
          r_.FillRect({240, 300, 800, 90}, Rgba(0, 0, 0, 200));
          Text("Not ported yet - only Fleeing the Complex plays", 270, 325, 0.8f, Rgba(255, 255, 255));
        }
        break;
      }
      // Backdrop: the game's own cell art (intro choice screen), dimmed. The original menu is not in these SWFs.
      if (frames_.Has(9812)) DrawFrameOf(9812, 767, "menu"); else r_.FillRect({0, 0, W, H}, Rgba(20, 24, 48));
      r_.FillRect({0, 0, W, H}, Rgba(8, 10, 24, 215));
      float ts = 1.3f;
      const std::string title = "THE HENRY STICKMIN COLLECTION";
      if (haveFont_) while (ts > 0.5f && font_.Measure(title, ts) > W - 120) ts -= 0.05f;  // never run off screen
      Text(title, 60, 70, ts, Rgba(255, 220, 90));
      Text("Fleeing the Complex  (Xenon port prototype)", 60, 140, 0.9f, Rgba(200, 200, 220));
      for (size_t i = 0; i < kMenuCount; ++i) {
        bool sel = i == menuSel_;
        if (sel) r_.FillRect({50, 250 + int(i) * 70 - 6, 520, 58}, Rgba(255, 255, 255, 40));
        Text(std::string(sel ? "> " : "  ") + kMenuItems[i], 70, 250 + int(i) * 70, 1.4f, sel ? Rgba(255, 255, 120) : Rgba(220, 220, 220));
      }
      Text("D-Pad/Stick: move   A: select   B: back   Start: pause", 60, H - 60, 0.7f, Rgba(160, 160, 180));
      break;
    }
    case Mode::Playing:
    case Mode::Pause:
    case Mode::Panel: {
      if (player_) {
        DrawLive();
        if (mode_ == Mode::Playing) for (auto& b : VRing()) {
          if (std::to_string(b.owner) + ":" + b.target != focusTarget_) continue;
          const int t = 4 + int(uiTick_ / 6 % 2) * 2;
          Rect q{int(b.r.x * double(W) / 1280.0) - 8, int(b.r.y * double(H) / 720.0) - 8, int(b.r.w * double(W) / 1280.0) + 16, int(b.r.h * double(H) / 720.0) + 16};
          uint32_t c = Rgba(255, 230, 60);
          r_.FillRect({q.x, q.y, q.w, t}, c); r_.FillRect({q.x, q.y + q.h - t, q.w, t}, c);
          r_.FillRect({q.x, q.y, t, q.h}, c); r_.FillRect({q.x + q.w - t, q.y, t, q.h}, c);
        }
      } else if (const Scene* s = vm_.scene()) DrawFrameOf(s->symbol, vm_.frame(), pack_.Str(s->name).c_str());
      else r_.FillRect({0, 0, W, H}, Rgba(0, 0, 0));
      auto ring = player_ ? decltype(Ring()){} : Ring();
      if (!ring.empty()) {
        if (mode_ == Mode::Playing) for (auto& e : ring) {
          const Btn* b = e.second;
          if (b->target != focusTarget_) continue;
          // Same feedback as the original: the button clip jumps to its "over" frame (baked art).
          if (b->over != kNoTex) r_.DrawTexture(b->over, {int(b->overR.x * W / 1280.0), int(b->overR.y * H / 720.0), int(b->overR.w * W / 1280.0), int(b->overR.h * H / 720.0)}, {0, 0, b->overR.w, b->overR.h}, 0xFFFFFFFF);
          const int t = 4 + int(uiTick_ / 6 % 2) * 2;  // pulsing selection bracket
          Rect q = b->r;
          q.x -= 8; q.y -= 8; q.w += 16; q.h += 16;
          uint32_t c = Rgba(255, 230, 60);
          r_.FillRect({q.x, q.y, q.w, t}, c); r_.FillRect({q.x, q.y + q.h - t, q.w, t}, c);
          r_.FillRect({q.x, q.y, t, q.h}, c); r_.FillRect({q.x + q.w - t, q.y, t, q.h}, c);
        }
      } else if (!player_) {
        auto names = FocusableTargets();
        if (!names.empty()) {
          r_.FillRect({16, 16, 300, int(names.size()) * 40 + 12}, Rgba(0, 0, 0, 150));
          for (size_t i = 0; i < names.size(); ++i)
            Text(std::string(i == focus_ ? "> " : "  ") + names[i], 26, 20 + int(i) * 40, 0.9f, i == focus_ ? Rgba(255, 255, 90) : Rgba(230, 230, 230));
        }
      }
      if (!subtitleText_.empty()) Text(subtitleText_, 200, H - 110, 0.9f, Rgba(255, 255, 255));
      if (mode_ == Mode::Pause) {
        r_.FillRect({0, 0, W, H}, Rgba(0, 0, 0, 160));
        for (size_t i = 0; i < 2; ++i)
          Text(std::string(i == pauseSel_ ? "> " : "  ") + kPauseItems[i], W / 2 - 150, H / 2 - 50 + int(i) * 70, 1.4f, i == pauseSel_ ? Rgba(255, 255, 120) : Rgba(220, 220, 220));
      }
      if (mode_ == Mode::Panel) {
        r_.FillRect({0, 0, W, H}, Rgba(0, 0, 0, 200));
        std::string t = panelName_ == "ach" ? "ACHIEVEMENTS: " + std::to_string(state_.achievements.size()) + " unlocked"
                        : panelName_ == "map" ? "MAP (overlay not in prototype)  endings=" + std::to_string(state_.EndingCount())
                                              : "BIOS: " + std::to_string(state_.bios.size()) + " unlocked";
        Text(t, 80, 120, 1.2f, Rgba(255, 255, 255));
        Text("B / A: close", 80, 190, 0.8f, Rgba(180, 180, 200));
      }
      break;
    }
    case Mode::Fail: {
      if (const Scene* s = vm_.scene()) DrawFrameOf(s->symbol, vm_.frame(), pack_.Str(s->name).c_str());  // dimmed scene behind
      r_.FillRect({0, 0, W, H}, Rgba(0, 0, 0, 90));
      if (failScreenSym_) DrawFrameOf(failScreenSym_, std::min(failTick_ + 1, kFailSettleFrame), "FailScreen");
      auto w = failWords_.find(failLabel_);
      if (w != failWords_.end() && failWordsSym_) {
        uint32_t f = std::min(w->second.first + failTick_, w->second.last);
        uint32_t rf = frames_.Resolve(failWordsSym_, f);
        int tw = 0, th = 0;
        TexId t = rf ? cache_->Get(failWordsSym_, rf, &tw, &th) : kNoTex;
        if (t != kNoTex) r_.DrawTexture(t, {0, 0, W, H}, {0, 0, tw, th}, 0xFFFFFFFF);
      } else {
        Text("FAIL: " + failLabel_, 80, 260, 1.6f, Rgba(255, 90, 90));
      }
      Text("Fails: " + std::to_string(state_.totalFails) + "   Unique: " + std::to_string(state_.uniqueFails.size()) + "/" + std::to_string(GameState::kTotalUniqueFails), W - 420, 24, 0.8f, Rgba(255, 255, 255));
      if (failTick_ >= kFailSettleFrame) Text("A: Retry     B: Main menu     X: Achievements     Y: Map", 40, H - 50, 0.8f, Rgba(255, 255, 255));
      break;
    }
  }
  r_.End();
}

}  // namespace hs
