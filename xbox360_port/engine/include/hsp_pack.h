// hsp_pack.h - reader for the big-endian .hsp scene pack written by tools/pack_scenes.py.
#pragma once
#include <cstdint>
#include <string>
#include <string_view>
#include <unordered_map>
#include <utility>
#include <vector>

namespace hs {

enum class Opcode : uint16_t {
#define HSP_OP(name, value) name = value,
#include "hsp_opcodes.inc"
#undef HSP_OP
};

enum class Event : uint16_t { Other = 0, Click = 1, MouseDown = 2, RollOver = 3, RollOut = 4, MouseUp = 5 };

using StrId = uint32_t;

struct Op {
  Opcode code = Opcode::NOP;
  std::vector<StrId> args;
};
struct Handler {
  StrId target = 0;
  Event event = Event::Other;
  std::vector<Op> ops;
};
struct FrameScript {
  uint32_t frame = 0;  // 1-based, as in Flash
  std::vector<Op> ops;
  std::vector<Handler> handlers;
};
struct Scene {
  StrId name = 0;
  uint32_t symbol = 0;  // SWF character id: key of the frame images
  uint32_t frames = 0;
  std::vector<std::pair<StrId, uint32_t>> labels;
  std::vector<FrameScript> scripts;  // sorted by frame
  const FrameScript* ScriptAt(uint32_t frame) const;
};

struct ResolvedStart {
  const Scene* scene = nullptr;
  std::string label;  // non-empty => gotoAndPlay(label) right after construction
};

class ScenePack {
 public:
  // Parses and fully bounds-checks `bytes`. On failure returns false and fills *err.
  bool Load(const std::vector<uint8_t>& bytes, std::string* err);

  const std::string& Str(StrId id) const { return strings_[id < strings_.size() ? id : 0]; }
  const Scene* FindScene(std::string_view className) const;
  const Scene* FindBySymbol(uint32_t symbol) const;  // nested clips run their own frame scripts: keyed by SWF character id
  uint32_t LabelFrame(const Scene& s, std::string_view label) const;  // 0 if absent
  // FtCMain.StartScene(): sceneKeys[key] -> registry class + gotoAndPlay(key); else registry[key].
  ResolvedStart ResolveStart(std::string_view key) const;
  float Fps() const { return fps_; }
  size_t SceneCount() const { return scenes_.size(); }
  const std::vector<Scene>& Scenes() const { return scenes_; }

 private:
  std::vector<std::string> strings_;
  std::vector<Scene> scenes_;
  std::unordered_map<std::string, size_t> byName_;
  std::unordered_map<uint32_t, size_t> bySymbol_;
  std::unordered_map<std::string, std::string> alias_;     // scene key -> registry key
  std::unordered_map<std::string, std::string> registry_;  // registry key -> class name
  float fps_ = 24.f;
};

}  // namespace hs
