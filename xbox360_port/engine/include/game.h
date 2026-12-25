// game.h - application layer: authored main menu, scene playback, native fail screen, pause, panels.
#pragma once
#include <functional>
#include <map>
#include <memory>
#include <string>
#include <vector>

#include "assets.h"
#include "vector_frames.h"
#include "game_state.h"
#include "platform.h"
#include "scene_vm.h"

namespace hs {

enum class Mode { Title, MainMenu, Playing, Fail, Pause, Panel };

// One of the six games of the collection. `root` is the baked folder holding its vector packs (+ audio); `pack` its scene pack.
struct GameProfile {
  std::string id, title, root, pack, introKey, skipKey, failClass, saveName;
  float zoom = 1.f;       // authored size -> 1280x720 (the original's `Scale`)
  double fps = 24;
  int totalFails = 0;
};
std::vector<GameProfile> DefaultProfiles();  // btb, etp, std, ita, ftc, ctm  (launcher order)

struct GameConfig {
  std::string gameRoot;                 // baked/HenryFtC  (scenes.hsp, frames/, audio/, ui/, fail_words.tsv)
  std::string saveDir;                  // host: any dir.  Xenon: "hdd1:/HenryStickmin" or "usb0:\\HenryStickmin" (FILL: device naming)
  std::string collectionRoot;           // e.g. baked/: when set, the launcher starts any of the six games via LoadProfile
  std::vector<GameProfile> profiles;    // empty => DefaultProfiles()
  std::string vectorRoot;               // dir with shapes.hvg + timeline.htl (route B); empty => baked PNG frames
  bool vectorLive = false;              // run the real clip timelines (child scripts, buttons from clip bounds) instead of per-frame images
  float vectorZoom = 1.5f;              // authored 853x480 -> 1280x720
  std::string uiRoot;                   // baked/Henry (title screen + launcher menu frames); empty => legacy authored menu
  std::string saveName = "ftc.hsv";
  std::string subsFile;                 // optional ftc_<lang>.txt (key=value lines); not shipped inside the SWF
  size_t textureBudget = 160u << 20;    // POT bytes; leaves room for audio buffers, code and the OS under 512 MB
  double fpsOverride = 24.0;            // MainFtC.StartFtC sets stage.frameRate = 24 (SWF header says 30)
  std::string failScreenClass = "FtC_0_FailScreen";
};

class Game : public VmHost {
 public:
  Game(const GameConfig& cfg, IRenderer& r, IAudio& a, IFileSystem& fs) : cfg_(cfg), r_(r), audio_(a), fs_(fs), vm_(pack_, state_, *this) {}
  ~Game() override { if (liveTex_ != kNoTex) r_.DestroyTexture(liveTex_); for (auto& l : layouts_) for (auto& b : l.second) if (b.over != kNoTex) r_.DestroyTexture(b.over); }
  bool Init(std::string* err);
  bool LoadProfile(size_t index, std::string* err);  // switch the running game (packs, art, saves, rules)
  int profile() const { return profile_; }

  void Update(const InputFrame& in, double dt);  // dt seconds; also steps the timeline at fps
  void StepTimeline();                           // exactly one timeline frame (tests / fast-forward)
  void Render();

  Mode mode() const { return mode_; }
  SceneVM& vm() { return vm_; }
  GameState& state() { return state_; }
  const ScenePack& pack() const { return pack_; }
  const std::string& failLabel() const { return failLabel_; }
  const std::string& failRetryKey() const { return failRetry_; }
  std::vector<std::string> FocusableTargets() const;
  size_t focus() const { return focus_; }
  const std::string& focusTarget() const { return focusTarget_; }
  const std::string& subtitle() const { return subtitleText_; }
  bool quitRequested() const { return quit_; }
  bool nextGameRequested() const { return nextGame_; }
  void StartNewGame() { BeginPlay(profile_ >= 0 && size_t(profile_) < cfg_.profiles.size() ? cfg_.profiles[size_t(profile_)].introKey : "FtCIntro"); }
  void StartAt(const std::string& key) { BeginPlay(key); }
  void SetLog(std::function<void(const std::string&)> f) { log_ = std::move(f); }
  const std::vector<std::string>& unhandled() const { return unhandled_; }

  // VmHost
  void OnSubtitle(const std::string& key) override;
  void OnShowFail(const std::string& label, const std::string& last, const std::string& failName) override;
  void OnMainMenu() override;
  void OnToggle(const char* panel) override;
  void OnNextGame() override { nextGame_ = true; Log("NextGame requested (FtC -> CtM hand-off)"); }
  void OnMusic(bool start, const std::string& name, const std::vector<std::string>&) override;
  void OnAchievement(const std::string& id) override { Log("achievement unlocked: " + id); }
  void OnOpenUrl(const std::string& url) override { Log("open url (ignored on console): " + url); }
  void OnSceneChanged(const Scene& s) override;
  void OnUnhandled(const std::string& callee, const std::vector<std::string>& args) override;
  void OnSave() override;

 private:
  void BeginPlay(const std::string& key);
  void HandlePlaying(const InputFrame& in);
  void HandleFail(const InputFrame& in);
  void HandleMenu(const InputFrame& in);
  void StepTitle();
  void HandleTitle(const InputFrame& in, double dt);
  void HandleLauncher(const InputFrame& in, double dt);
  void DrawFrameOf(uint32_t symbol, uint32_t frame, const char* fallbackTitle);
  void Text(const std::string& s, int x, int y, float sc, uint32_t c);
  void Log(const std::string& s) const { if (log_) log_(s); }
  bool IsChrome(const std::string& t) const;
  struct Btn { std::string target; Rect r; TexId over = kNoTex; Rect overR; };
  const std::vector<Btn>* LayoutFor(uint32_t symbol, uint32_t frame);
  // Candidates for the focus ring: (handler index, button) when a baked layout exists.
  std::vector<std::pair<size_t, const Btn*>> Ring();
  void MoveFocus(int dx, int dy);

  int profile_ = -1;
  GameConfig cfg_;
  IRenderer& r_;
  IAudio& audio_;
  IFileSystem& fs_;
  ScenePack pack_;
  GameState state_;
  SceneVM vm_;
  FrameIndex frames_;
  std::unique_ptr<TextureCache> cache_;
  std::unique_ptr<VectorFrames> vec_;
  std::unique_ptr<VectorPlayer> player_;  // live mode
  TexId liveTex_ = kNoTex;
  void DrawLive();
  struct VBtn { size_t handler; uint64_t owner; std::string target; Rect r; };
  std::vector<VBtn> VRing();
  void VFocus(const std::string& key);
  std::string VKey(const ActiveHandler& h) const { return std::to_string(h.owner) + ":" + h.target; }
  BitmapFont font_;
  bool haveFont_ = false;
  std::function<void(const std::string&)> log_;

  Mode mode_ = Mode::MainMenu;
  Mode before_ = Mode::Playing;  // where Pause/Panel returns to
  std::unique_ptr<TextureCache> ui_;
  int titleFrame_ = 1, menuGame_ = 4, menuFocus_ = 0, noticeTicks_ = 0;
  bool titleExit_ = false;
  double uiAcc_ = 0;
  void DrawUi(uint32_t symbol, uint32_t frame);
  size_t menuSel_ = 0, pauseSel_ = 0, focus_ = 0;
  std::string focusTarget_;  // spatial mode: focus follows the target name
  std::map<uint64_t, std::vector<Btn>> layouts_;
  double acc_ = 0, fps_ = 24;
  uint32_t uiTick_ = 0;

  // fail screen
  std::string failLabel_, failRetry_;
  uint32_t failTick_ = 0, failScreenSym_ = 0, failWordsSym_ = 0;
  struct Span { uint32_t first, last; };
  std::map<std::string, Span> failWords_;

  std::map<std::string, std::string> subs_;
  std::string subtitleText_, panelName_;
  std::vector<std::string> unhandled_;
  bool quit_ = false, nextGame_ = false;
};

}  // namespace hs
