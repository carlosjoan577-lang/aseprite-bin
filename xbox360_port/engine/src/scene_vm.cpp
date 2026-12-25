#include "scene_vm.h"

#include <algorithm>
#include <cstdlib>

namespace hs {

std::vector<std::string> SceneVM::Args(const Op& op, size_t from) const {
  std::vector<std::string> v;
  for (size_t i = from; i < op.args.size(); ++i) v.push_back(pack_.Str(op.args[i]));
  return v;
}

void SceneVM::Reset() { scene_ = nullptr; handlers_.clear(); buttons_.clear(); frame_ = 0; playing_ = false; self_ = 0; if (player_) { player_->ClearOverlays(); player_->ClearQueue(); } }

bool SceneVM::StartScene(const std::string& key) {
  ResolvedStart r = pack_.ResolveStart(key);
  if (!r.scene) {
    host_.OnUnhandled("StartScene", {key});
    return false;
  }
  scene_ = r.scene;
  key_ = key;
  handlers_.clear();
  buttons_.clear();
  playing_ = true;
  jumped_ = true;
  host_.OnSceneChanged(*scene_);
  if (player_) {
    if (!player_->tl().Sprite(uint16_t(scene_->symbol))) { host_.OnUnhandled("StartScene(no vector art)", {key}); }
    Inst* root = player_->Start(uint16_t(scene_->symbol));
    player_->ClearQueue();
    uint32_t lf = 1;
    if (!r.label.empty()) { uint32_t l = pack_.LabelFrame(*scene_, r.label); if (l) lf = l; }
    if (root) { if (lf != 1) player_->GotoFrame(*root, uint16_t(lf)); player_->Enter(*root, uint16_t(lf)); }
    player_->RunQueued();
    return true;
  }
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
        if (!replaced) handlers_.push_back({t, 0, h.event, &h.ops, f});
      }
    }
  }
  --depth_;
}

void SceneVM::Tick() {
  if (player_) {
    if (!scene_) return;
    // handlers whose clip (or target) is gone cannot fire any more
    handlers_.erase(std::remove_if(handlers_.begin(), handlers_.end(), [&](const ActiveHandler& h) { return TargetInst(h) == nullptr; }), handlers_.end());
    player_->Tick();
    return;
  }
  if (!scene_ || !playing_) return;
  if (frame_ >= scene_->frames) {
    EnterFrame(1);  // MovieClip loops when the end is reached without stop()
    return;
  }
  EnterFrame(frame_ + 1);
}

bool SceneVM::GotoClip(Inst& c, const std::string& l, bool play) {
  uint16_t f = 0;
  char* end = nullptr;
  long n = std::strtol(l.c_str(), &end, 10);
  if (end && *end == 0 && !l.empty()) f = n > 0 ? uint16_t(n) : 0;
  else if (!player_->LabelFrame(c, l, &f)) f = 0;
  if (!f || !c.def || f > c.def->frames) { host_.OnUnhandled("goto", {l}); return true; }
  uint64_t uid = c.uid;
  handlers_.erase(std::remove_if(handlers_.begin(), handlers_.end(), [&](const ActiveHandler& h) { return h.owner == uid; }), handlers_.end());
  c.playing = play;
  jumped_ = true;
  player_->GotoFrame(c, f);
  player_->Enter(c, f);
  return false;
}

void SceneVM::AttachPlayer(VectorPlayer* p) {
  player_ = p;
  p->SetEnterHook([this](Inst& i, uint16_t f) { OnClipEnter(i, f); });
}

Inst* SceneVM::TargetInst(const ActiveHandler& h) const {
  if (!player_) return nullptr;
  Inst* o = h.owner ? player_->Find(h.owner) : player_->root();
  return o ? player_->Resolve(*o, h.target) : nullptr;
}

void SceneVM::SetHover(size_t i, bool over) {
  if (!player_ || i >= handlers_.size()) return;
  Inst* t = TargetInst(handlers_[i]);
  if (!t) return;
  for (const ButtonSetup& b : buttons_) {
    if (b.uid != t->uid || !b.over || t->disabled) continue;
    uint16_t f = 0;
    const char* lab = over ? (t->selected ? "s_over" : "over") : (t->selected ? "selected" : "up");
    if (player_->LabelFrame(*t, lab, &f)) { t->playing = false; player_->GotoFrame(*t, f); player_->Enter(*t, f); player_->RunQueued(); }
    return;
  }
}

void SceneVM::DrainQueued() { if (player_) player_->RunQueued(); }

void SceneVM::OnClipEnter(Inst& i, uint16_t frame) {
  const Scene* sc = (&i == player_->root() && scene_) ? scene_ : pack_.FindBySymbol(i.ch);
  if (!sc || ++depth_ > 64) { if (sc) --depth_; return; }
  uint64_t saved = self_;
  self_ = i.uid;
  if (const FrameScript* fs = sc->ScriptAt(frame)) {
    jumped_ = false;
    uint32_t before = i.frame;
    bool cont = Run(fs->ops);
    if (cont && i.frame == before && player_->Find(i.uid)) {
      for (const Handler& h : fs->handlers) {
        std::string t = pack_.Str(h.target);
        if (!player_->Resolve(i, t)) continue;  // addEventListener on a missing clip would have thrown: no listener
        bool replaced = false;
        for (auto& a : handlers_) if (a.owner == i.uid && a.target == t && a.event == h.event) { a.ops = &h.ops; a.frame = frame; replaced = true; }
        if (!replaced) handlers_.push_back({t, i.uid, h.event, &h.ops, frame});
      }
    }
  }
  self_ = saved;
  --depth_;
}

bool SceneVM::Goto(const std::string& l, bool play) {
  if (player_) { Inst* s = Self(); return s ? GotoClip(*s, l, play) : true; }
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
  if (player_) {  // identifiers like "this.failwordLabel" are fields the host set on the clip (or an ancestor)
    Inst* self = Self();
    for (auto& v : a) {
      if (v.rfind("this.", 0) != 0 || !self) continue;
      for (Inst* c = self; c; c = c->parent) { auto it = c->vars.find(v.substr(5)); if (it != c->vars.end()) { v = it->second; break; } }
    }
  }
  auto arg = [&](size_t i) -> const std::string& { static const std::string e; return i < a.size() ? a[i] : e; };
  switch (op.code) {
    case Opcode::NOP: break;
    case Opcode::DRIVE_SUB: host_.OnSubtitle(arg(0)); break;
    case Opcode::SHOW_FAIL: {
      std::string name = a.size() > 2 && !a[2].empty() ? a[2] : arg(0);
      state_.RegisterFail(name);
      bool all = state_.HasAllFails();
      if (all && state_.achievements.insert(state_.game + "_fails").second) host_.OnAchievement(state_.game + "_fails");
      host_.OnSave();
      host_.OnShowFail(arg(0), arg(1), name);
      break;
    }
    case Opcode::SET_PATH: state_.SetPath(arg(0), std::atoi(arg(1).c_str())); host_.OnSave(); break;
    case Opcode::START_SCENE: StartScene(arg(0)); return false;
    case Opcode::GOTO_PLAY: return Goto(arg(0), true);
    case Opcode::GOTO_STOP: return Goto(arg(0), false);
    case Opcode::STOP: if (player_) { if (Inst* c = Self()) c->playing = false; } else playing_ = false; break;
    case Opcode::PLAY: if (player_) { if (Inst* c = Self()) c->playing = true; } else playing_ = true; break;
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
    case Opcode::SETUP_BUTTON: {    // Helpers.CreateButton(clip, over, down): shows "up"; with over=true ROLL_OVER/OUT swap "over"/"up"
      if (!player_) break;
      Inst* self = Self();
      Inst* t = self ? (arg(0).empty() ? self : player_->Resolve(*self, arg(0))) : nullptr;
      if (!t) break;
      uint16_t f = 0;
      if (player_->LabelFrame(*t, "up", &f)) { t->playing = false; player_->GotoFrame(*t, f); player_->Enter(*t, f); }
      bool over = arg(1) == "true";
      for (auto& b : buttons_) if (b.uid == t->uid) { b.over = over; over = false; break; }
      if (over) buttons_.push_back({t->uid, true});
      else if (std::none_of(buttons_.begin(), buttons_.end(), [&](const ButtonSetup& b) { return b.uid == t->uid; })) buttons_.push_back({t->uid, false});
      break;
    }
    case Opcode::CHILD_GOTO_PLAY:
    case Opcode::CHILD_GOTO_STOP: {
      if (!player_) break;  // legacy path: nested clips are baked into the frame image
      Inst* self = Self();
      Inst* c = self ? player_->Resolve(*self, arg(0)) : nullptr;
      if (!c) break;
      GotoClip(*c, arg(1), op.code == Opcode::CHILD_GOTO_PLAY);
      jumped_ = false;  // the parent script keeps running: only the child jumped
      break;
    }
    case Opcode::CHILD_STOP:
    case Opcode::CHILD_PLAY: {
      if (!player_) break;
      Inst* self = Self();
      Inst* c = self ? player_->Resolve(*self, arg(0)) : nullptr;
      if (c) c->playing = op.code == Opcode::CHILD_PLAY;
      break;
    }
    case Opcode::SETUP_PAINTING:    // StDMain.SetupPainting: unclaimed paintings are clickable once (-> frame 2); claimed ones show frame 2
    case Opcode::SETUP_DONUT: {     // EtPMain.SetupDonut: click hides the donut; 5 -> etp_donuts
      if (!player_) break;
      const bool painting = op.code == Opcode::SETUP_PAINTING;
      Inst* self = Self();
      Inst* t = self ? (arg(0).empty() ? self : player_->Resolve(*self, arg(0))) : nullptr;
      if (!t) break;
      auto& got = state_.collected[painting ? "paintings" : "donuts"];
      const std::string name = t->name;
      const uint64_t uid = t->uid, owner = self_;
      if (got.count(name)) {
        if (painting) { t->playing = false; player_->GotoFrame(*t, 2); player_->Enter(*t, 2); } else t->visible = false;
        break;
      }
      ActiveHandler h{arg(0), owner, Event::Click, nullptr, 0};
      h.once = true;
      h.fn = [this, painting, name, uid]() {
        Inst* c = player_ ? player_->Find(uid) : nullptr;
        auto& set = state_.collected[painting ? "paintings" : "donuts"];
        if (!set.insert(name).second) return;
        if (c) { if (painting) { c->playing = false; player_->GotoFrame(*c, 2); player_->Enter(*c, 2); } else c->visible = false; }
        const size_t goal = painting ? 30 : 5;
        if (set.size() == goal) { const std::string id = painting ? "std_paintings" : "etp_donuts"; if (state_.achievements.insert(id).second) host_.OnAchievement(id); }
        host_.OnSave();
      };
      handlers_.push_back(std::move(h));
      break;
    }
    case Opcode::SETUP_MAP_BUTTON2: {  // EtPMain.SetupMapButton(target, bg, scene): hover shows the map bg label, click starts the scene
      if (!player_ || arg(2).empty() || arg(2) == "null") break;
      ActiveHandler h{arg(0), self_, Event::Click, nullptr, 0};
      const std::string scene = arg(2);
      h.fn = [this, scene]() { StartScene(scene); };
      handlers_.push_back(std::move(h));
      break;
    }
    case Opcode::SETUP_MAP_BUTTON:  // map overlay is a separate screen (not in the prototype)
    case Opcode::BIO_UNLOCKER:
    case Opcode::SETUP_GMAN:
    case Opcode::SAVE_STATE:
      break;
    case Opcode::UNKNOWN: host_.OnUnhandled(arg(0), Args(op, 1)); break;
  }
  return true;
}

bool SceneVM::Activate(size_t i) {
  if (i >= handlers_.size()) return false;
  const std::vector<Op>* ops = handlers_[i].ops;  // handlers_ may be rebuilt while running
  if (handlers_[i].fn) {
    auto fn = handlers_[i].fn;
    if (handlers_[i].once) handlers_[i].event = Event::Other;
    fn();
    if (player_) player_->RunQueued();
    return true;
  }
  if (!ops) return false;
  jumped_ = false;
  uint64_t saved = self_;
  self_ = handlers_[i].owner ? handlers_[i].owner : (player_ && player_->root() ? player_->root()->uid : 0);
  Run(*ops);
  self_ = saved;
  if (player_) player_->RunQueued();
  return true;
}

bool SceneVM::ActivateByTarget(const std::string& t) {
  for (size_t i = 0; i < handlers_.size(); ++i)
    if (handlers_[i].target == t && handlers_[i].event == Event::Click) return Activate(i);
  return false;
}

}  // namespace hs
