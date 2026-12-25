#include "scene_vm.h"

#include <cstdlib>

namespace hs {

std::vector<std::string> SceneVM::Args(const Op& op, size_t from) const {
  std::vector<std::string> v;
  for (size_t i = from; i < op.args.size(); ++i) v.push_back(pack_.Str(op.args[i]));
  return v;
}

bool SceneVM::StartScene(const std::string& key) {
  ResolvedStart r = pack_.ResolveStart(key);
  if (!r.scene) {
    host_.OnUnhandled("StartScene", {key});
    return false;
  }
  scene_ = r.scene;
  key_ = key;
  handlers_.clear();
  playing_ = true;
  jumped_ = true;
  host_.OnSceneChanged(*scene_);
  // Original: v.gotoAndPlay(label) before the first render => frame-1 script is skipped.
  uint32_t f = 1;
  if (!r.label.empty()) {
    uint32_t lf = pack_.LabelFrame(*scene_, r.label);
    if (lf) f = lf;
  }
  EnterFrame(f);
  return true;
}

void SceneVM::EnterFrame(uint32_t f) {
  if (!scene_ || ++depth_ > 64) { --depth_; return; }  // guard against goto loops inside one tick
  frame_ = f;
  const Scene* entered = scene_;
  if (const FrameScript* fs = scene_->ScriptAt(f)) {
    jumped_ = false;
    bool cont = Run(fs->ops);
    // Handlers are registered by the same script (addEventListener) unless it replaced the scene.
    if (cont && scene_ == entered && frame_ == f) {
      for (const Handler& h : fs->handlers) {
        std::string t = pack_.Str(h.target);
        bool replaced = false;
        for (auto& a : handlers_) if (a.target == t && a.event == h.event) { a.ops = &h.ops; a.frame = f; replaced = true; }
        if (!replaced) handlers_.push_back({t, h.event, &h.ops, f});
      }
    }
  }
  --depth_;
}

void SceneVM::Tick() {
  if (!scene_ || !playing_) return;
  if (frame_ >= scene_->frames) {
    EnterFrame(1);  // MovieClip loops when the end is reached without stop()
    return;
  }
  EnterFrame(frame_ + 1);
}

bool SceneVM::Goto(const std::string& l, bool play) {
  uint32_t f = 0;
  char* end = nullptr;
  long n = std::strtol(l.c_str(), &end, 10);
  if (end && *end == 0 && !l.empty()) f = n > 0 ? uint32_t(n) : 0;
  else f = pack_.LabelFrame(*scene_, l);
  if (!f || f > scene_->frames) {
    host_.OnUnhandled("goto", {l});
    return true;
  }
  handlers_.clear();  // targets that no longer exist on the new frame lose their listeners
  playing_ = play;
  jumped_ = true;
  EnterFrame(f);
  return false;
}

bool SceneVM::Run(const std::vector<Op>& ops) {
  const Scene* start = scene_;
  for (const Op& op : ops) {
    if (!Exec(op)) return false;
    if (scene_ != start) return false;
  }
  return true;
}

bool SceneVM::Exec(const Op& op) {
  auto a = Args(op);
  auto arg = [&](size_t i) -> const std::string& { static const std::string e; return i < a.size() ? a[i] : e; };
  switch (op.code) {
    case Opcode::NOP: break;
    case Opcode::DRIVE_SUB: host_.OnSubtitle(arg(0)); break;
    case Opcode::SHOW_FAIL: {
      std::string name = a.size() > 2 && !a[2].empty() ? a[2] : arg(0);
      state_.RegisterFail(name);
      bool all = state_.HasAllFails();
      if (all && state_.achievements.insert("ftc_fails").second) host_.OnAchievement("ftc_fails");
      host_.OnSave();
      host_.OnShowFail(arg(0), arg(1), name);
      break;
    }
    case Opcode::SET_PATH: state_.SetPath(arg(0), std::atoi(arg(1).c_str())); host_.OnSave(); break;
    case Opcode::START_SCENE: StartScene(arg(0)); return false;
    case Opcode::GOTO_PLAY: return Goto(arg(0), true);
    case Opcode::GOTO_STOP: return Goto(arg(0), false);
    case Opcode::STOP: playing_ = false; break;
    case Opcode::PLAY: playing_ = true; break;
    case Opcode::NAILED_IT:
      if (state_.nailed.insert(arg(0)).second) {
        host_.OnSave();
        if (state_.nailed.size() == 3 && state_.achievements.insert("ftc_nailed").second) host_.OnAchievement("ftc_nailed");
      }
      break;
    case Opcode::SHOOP_CLICK:
      if (state_.shoops.insert(arg(1)).second) {  // args: (container, name)
        host_.OnSave();
        if (state_.shoops.size() == 3 && state_.achievements.insert("ftc_bragh").second) host_.OnAchievement("ftc_bragh");
      }
      break;
    case Opcode::UNLOCK_ACH: if (state_.achievements.insert(arg(0)).second) { host_.OnSave(); host_.OnAchievement(arg(0)); } break;
    case Opcode::BIO_SILENT: state_.bios.insert(arg(0)); host_.OnSave(); break;
    case Opcode::MAIN_MENU: host_.OnMainMenu(); return false;
    case Opcode::TOGGLE_MAP: host_.OnToggle("map"); break;
    case Opcode::TOGGLE_ACH: host_.OnToggle("ach"); break;
    case Opcode::TOGGLE_BIOS: host_.OnToggle("bios"); break;
    case Opcode::NEXT_GAME: host_.OnNextGame(); return false;
    case Opcode::MUSIC_START: host_.OnMusic(true, arg(0), a); break;
    case Opcode::MUSIC_STOP: host_.OnMusic(false, arg(0), a); break;
    case Opcode::STOP_ALL_SOUNDS: host_.OnMusic(false, "*", {}); break;
    case Opcode::OPEN_URL: host_.OnOpenUrl(arg(1)); break;
    case Opcode::SETUP_BUTTON:      // focus styling only: the handler list already drives navigation
    case Opcode::SETUP_MAP_BUTTON:  // map overlay is a separate screen (not in the prototype)
    case Opcode::BIO_UNLOCKER:
    case Opcode::SETUP_GMAN:
    case Opcode::CHILD_GOTO_PLAY:   // nested clip control needs the baked display list (FILL: child timelines)
    case Opcode::CHILD_GOTO_STOP:
    case Opcode::CHILD_STOP:
    case Opcode::CHILD_PLAY:
    case Opcode::SAVE_STATE:
      break;
    case Opcode::UNKNOWN: host_.OnUnhandled(arg(0), Args(op, 1)); break;
  }
  return true;
}

bool SceneVM::Activate(size_t i) {
  if (i >= handlers_.size()) return false;
  const std::vector<Op>* ops = handlers_[i].ops;  // handlers_ may be rebuilt while running
  if (!ops) return false;
  jumped_ = false;
  Run(*ops);
  return true;
}

bool SceneVM::ActivateByTarget(const std::string& t) {
  for (size_t i = 0; i < handlers_.size(); ++i)
    if (handlers_[i].target == t && handlers_[i].event == Event::Click) return Activate(i);
  return false;
}

}  // namespace hs
