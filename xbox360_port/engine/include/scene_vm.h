// scene_vm.h - timeline interpreter for baked scenes (replaces the AVM2 frame scripts).
// Semantics follow Flash MovieClip: frames are 1-based, frame scripts run when the playhead enters
// the frame, goto* re-enters immediately, stop()/play() toggle the playhead.
#pragma once
#include <functional>
#include <string>
#include <vector>

#include "game_state.h"
#include "hsp_pack.h"

namespace hs {

// Services the VM needs from the application layer. All calls happen on the game thread.
class VmHost {
 public:
  virtual ~VmHost() = default;
  virtual void OnSubtitle(const std::string& key) = 0;
  virtual void OnShowFail(const std::string& label, const std::string& lastLabel, const std::string& failName) = 0;
  virtual void OnMainMenu() = 0;
  virtual void OnToggle(const char* panel /*"map"|"ach"|"bios"*/) = 0;
  virtual void OnNextGame() = 0;
  virtual void OnMusic(bool start, const std::string& name, const std::vector<std::string>& args) = 0;
  virtual void OnAchievement(const std::string& id) = 0;
  virtual void OnOpenUrl(const std::string& url) = 0;
  virtual void OnSceneChanged(const Scene& s) = 0;
  virtual void OnUnhandled(const std::string& callee, const std::vector<std::string>& args) = 0;
  virtual void OnSave() = 0;  // progress changed: persist
};

struct ActiveHandler {
  std::string target;  // instance name in the timeline ("command", "menu", "landing" ...)
  Event event = Event::Click;
  const std::vector<Op>* ops = nullptr;
  uint32_t frame = 0;  // frame whose script registered it (key of the baked button layout)
};

class SceneVM {
 public:
  SceneVM(const ScenePack& pack, GameState& state, VmHost& host) : pack_(pack), state_(state), host_(host) {}

  bool StartScene(const std::string& key);  // FtCMain.StartScene; false if unknown
  void Tick();                              // one timeline frame (call at pack.Fps())
  bool Activate(size_t handlerIndex);       // simulate CLICK on an active handler
  bool ActivateByTarget(const std::string& target);

  const Scene* scene() const { return scene_; }
  uint32_t frame() const { return frame_; }
  bool playing() const { return playing_; }
  const std::vector<ActiveHandler>& handlers() const { return handlers_; }
  const std::string& currentKey() const { return key_; }

 private:
  void EnterFrame(uint32_t f);
  // Returns false if the op sequence must stop (scene replaced / jumped).
  bool Run(const std::vector<Op>& ops);
  bool Exec(const Op& op);
  bool Goto(const std::string& labelOrFrame, bool play);
  std::vector<std::string> Args(const Op& op, size_t from = 0) const;

  const ScenePack& pack_;
  GameState& state_;
  VmHost& host_;
  const Scene* scene_ = nullptr;
  std::string key_;
  uint32_t frame_ = 0;
  bool playing_ = false;
  bool jumped_ = false;  // set when a goto/StartScene happened inside the current script
  std::vector<ActiveHandler> handlers_;
  int depth_ = 0;
};

}  // namespace hs
