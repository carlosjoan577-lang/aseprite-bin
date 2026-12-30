// flashplayer.h - display list, events, sound, files and text for the AVM2 interpreter: enough of the Flash/AIR runtime to boot
// Henry.swf's own document class. Output is a flat draw list, consumed by the software rasteriser (desktop) or a GPU back-end.
#pragma once
#include <map>
#include <memory>
#include <string>
#include <unordered_map>
#include <unordered_set>
#include <vector>

#include "avm.h"
#include "platform.h"
#include "vector.h"

namespace hs {

struct Xf {  // x' = a x + c y + tx ; y' = b x + d y + ty
  float a = 1, b = 0, c = 0, d = 1, tx = 0, ty = 0;
  Xf operator*(const Xf& l) const { return {a * l.a + c * l.b, b * l.a + d * l.b, a * l.c + c * l.d, b * l.c + d * l.d, a * l.tx + c * l.ty + tx, b * l.tx + d * l.ty + ty}; }
  bool Invert(Xf* o) const;
};
struct DrawCmd {
  enum Op : uint8_t { Shape, MaskBegin, MaskContent, MaskEnd, LayerBegin, LayerEnd } op = Shape;
  uint16_t id = 0;
  ShapePack* pack = nullptr;
  Xf m;                       // shape units -> output pixels
  float cx[8] = {1, 1, 1, 1, 0, 0, 0, 0};
  float box[4] = {0, 0, 0, 0};  // LayerBegin: output-pixel bounds including filter spill
  const std::vector<Filter>* filters = nullptr;  // LayerEnd
};

struct FontGlyph { uint16_t shape; float advance; };
struct Font { uint16_t id = 0; bool bold = false, italic = false; std::string name; float em = 1024, ascent = 0, descent = 0, leading = 0; std::unordered_map<uint32_t, FontGlyph> glyphs; ShapePack* pack = nullptr; };
struct EditDef { uint16_t id = 0; float box[4] = {0, 0, 0, 0}; uint16_t font = 0; float height = 240; uint8_t rgba[4] = {0, 0, 0, 255}; uint8_t align = 0, flags = 0; float leftM = 0, rightM = 0, indent = 0, leading = 0, spacing = 0; std::string text; };
struct ButtonDef { struct Rec { uint8_t states; uint16_t ch, depth; float m[6], cx[8]; }; std::vector<Rec> recs; };
struct StreamDef { uint16_t first = 1, frames = 0; float seconds = 0; };

struct Lib {  // one SWF
  std::string name, dir;
  ShapePack shapes, glyphs;
  std::map<size_t, std::unique_ptr<ShapePack>> art;  // by language: shapes with words, redrawn in it (tools/bake_art.py); null: has none. Kept, the GPU knows them by address
  ShapePack* alt = nullptr;                          // the one in use
  ShapePack& For(uint16_t id) { return alt && alt->Has(id) ? *alt : shapes; }
  TimelinePack tl;
  std::vector<uint8_t> code;
  std::unordered_map<uint16_t, std::string> symbols;
  std::unordered_map<std::string, uint16_t> byClass;
  std::unordered_map<uint16_t, EditDef> edits;
  std::unordered_map<uint16_t, Font> fonts;
  std::unordered_map<uint16_t, ButtonDef> buttons;
  std::unordered_map<uint16_t, float> sounds;
  std::unordered_map<uint16_t, StreamDef> streams;
};

struct Disp : av::Obj {  // EventDispatcher
  struct L { av::Atom type; av::Value fn; };
  std::vector<L> on;
  bool Has(av::Atom t) const { for (auto& l : on) if (l.type == t) return true; return false; }
  void Trace(av::VM& vm) override;
};

struct TextState { std::string text; EditDef fmt; std::string fontName; bool bold = false; bool device = false; };

struct Node final : Disp {
  Lib* lib = nullptr;
  uint16_t ch = 0;
  CharType type = kCharSprite;
  const SpriteDef* def = nullptr;
  const ButtonDef* btn = nullptr;
  Node* parent = nullptr;
  std::vector<Node*> kids;      // back to front
  std::vector<Node*> hit;       // SimpleButton: the (invisible) hit-state shapes
  uint16_t depth = 0;           // timeline depth, 0 = placed by script
  uint16_t ratio = 0, clip = 0, frame = 1, placeFrame = 0;
  uint8_t btnState = 1;
  float m[6] = {1, 0, 0, 1, 0, 0}, cx[8] = {1, 1, 1, 1, 0, 0, 0, 0};
  double sx = 1, sy = 1, rot = 0, skew = 0; bool decomposed = false;
  bool visible = true, playing = true, scripted = false, built = false, pending = false, inScript = false, mouseEnabled = true, mouseChildren = true, isStage = false, enabled = true;
  uint16_t queued = 0;
  uint32_t born = 0;
  uint16_t aheadFrom = 0, ahead = 0;  // frames already looked at by Prefetch
  std::string name;
  std::vector<Filter> filters;
  av::Value filterArr, labels, content, loaderInfo;
  std::unordered_map<uint16_t, av::Value> scripts;
  std::unique_ptr<TextState> tx;
  int stream = -1;              // channel index in Player::voices_
  void Trace(av::VM& vm) override;
};

struct ClickTarget { Node* node; float box[4]; float x, y; };  // stage pixels; (x,y) is a point that really hits the node

struct PlayerConfig {
  std::string root;     // directory holding Henry/, HenryFtC/, HenryCtM/, HenryCtM2/, common/
  std::string saveDir;
  std::function<void(const std::string&)> log, trace;
  class ShapeLoader* loader = nullptr;  // reads shapes ahead on another thread; null: read when needed
};

class Player {
 public:
  Player(IFileSystem& fs, IAudio* audio, PlayerConfig cfg);
  ~Player();
  bool Boot(std::string* err);
  Node* ShowSprite(const std::string& lib, uint16_t id, float scale);  // tests: one clip alone on the stage, timeline only, no scripts
  void Tick();                               // one frame at frameRate()
  float frameRate() const { return fps_; }
  float stageW() const { return stageW_; }
  float stageH() const { return stageH_; }
  bool exited() const { return exit_; }
  bool loading() const { return !loads_.empty(); }

  void MouseMove(float x, float y);          // stage pixels
  void MouseDown(bool right = false);
  void MouseUp(bool right = false);
  void KeyDown(int charCode);
  bool cursorHidden() const { return cursorHidden_; }
  float mouseX() const { return mx_; }
  float mouseY() const { return my_; }
  bool Wants(const char* event) const;       // someone listens for this event anywhere on stage
  void Targets(std::vector<ClickTarget>* out);
  Node* Clickable(float x, float y);         // innermost node under the point that reacts to clicks (itself or an ancestor)

  void BuildDrawList(float scale, std::vector<DrawCmd>* out);
  void Trim(size_t bytesPerLib);
  void Preload(const std::vector<DrawCmd>& list);  // everything the list shows, in few reads
  // How far the sound of the running scene is ahead of its timeline (negative: behind), and how much of it was heard.
  bool StreamDrift(double* sec, double* heard = nullptr);
  void RestartStream();                      // plays that sound again from where the timeline is now
  bool Bounds(const Node* n, const Xf& m, float out[4], bool hitArea = false);  // hitArea: buttons count with their hit state
  Xf StageXf(const Node* n) const;

  av::VM& vm() { return vm_; }
  Node* stage() { return stage_; }
  uint32_t tick() const { return tick_; }
  // Subtitle languages: <root>/lang/languages.txt lists them, lang/<code>/ holds the texts (tools/bake_lang.py).
  struct Language { std::string code, name; std::string title, off, choose, ok, back, hint, sample; };  // the rest from lang/menu.txt: the language menu's words
  const std::vector<Language>& languages() const { return langs_; }
  size_t language() const { return lang_; }
  av::Value Launcher();                      // MainScene.instance, or not an object before the title screen
  bool languageChosen() const { return chosen_; }  // false until the player first picks one, or none
  bool SubtitlesOn();                        // before the launcher exists, what its settings.txt says
  void SetSubtitles(bool on);                // the launcher's own option, on a running game too
  void SetLanguage(size_t i);                // also turns subtitles on, tells the running games, and remembers it
  struct LabelStyle { uint8_t align = 2; bool bold = false; float rgb[3] = {1, 1, 1}, wrap = 0; };  // align about x: 0 starts there, 1 ends there, 2 centred; wrap: line width, 0 = one line
  void DrawLabel(const std::string& text, float x, float y, float size, float scale, float alpha, std::vector<DrawCmd>* out) { DrawLabel(text, x, y, size, scale, alpha, LabelStyle(), out); }
  void DrawLabel(const std::string& text, float x, float y, float size, float scale, float alpha, const LabelStyle& st, std::vector<DrawCmd>* out);
  std::string Describe(const Node* n) const;  // "Class@frame/name" path, for logs and tests
  Lib* FindLib(const std::string& name);

 private:
  friend struct Api;
  struct Voice { int handle = -1; av::Obj* chan = nullptr; Node* node = nullptr; double start = 0, offset = 0, length = 0; int loops = 1; float volume = 1; bool active = false; std::string path; double base = 0; };
  Lib* LoadLib(const std::string& name, std::string* err);
  bool ParseCode(Lib& l, std::string* err);
  void Install();                            // flash.* classes
  Node* NewNode(Lib* lib, uint16_t ch, av::Class* cls);
  void Bind(Node* n, Lib* lib, uint16_t ch);
  Node* PlaceChild(Node* p, const Place& pl, uint16_t frame, std::vector<Node*>* fresh);
  void ApplyProps(Node* n, const Place& p);
  void Apply(Node* n, const Cmd& c, std::vector<Node*>* fresh);
  void Build(Node* n, uint16_t frame, std::vector<Node*>* fresh);
  void ConstructNode(Node* n);
  void ConstructAll(std::vector<Node*>& fresh);
  void OnConstruct(Node* n);                 // native part of the DisplayObject constructor
  void Advance(Node* n, std::vector<Node*>* fresh);
  void RunScripts(Node* n, int depth);
  void Goto(Node* n, uint16_t frame, bool play);
  void DoGoto(Node* n, uint16_t frame);
  void Detach(Node* n, bool timeline);
  void Attach(Node* p, Node* c, int index);
  void SetBtnState(Node* n, uint8_t st);
  bool OnStage(const Node* n) const;
  void FrameSounds(Node* n, uint16_t f);
  void SyncStreams();
  void StopVoice(int i);
  int StartVoice(const std::string& path, double offset, double length, int loops, float vol, av::Obj* chan, Node* node);
  void Dispatch(Disp* target, const char* type, av::Class* cls, const std::vector<std::pair<const char*, av::Value>>& props, bool bubbles);
  void MouseEvent(Node* target, const char* type, bool bubbles);
  void UpdateHover();
  bool HitShape(Node* n, const Xf& m, float x, float y);
  Node* Hit(Node* n, const Xf& pm, float x, float y, bool* any);
  bool HitAny(Node* n, const Xf& pm, float x, float y);
  void Emit(Node* n, const Xf& pm, const float pcx[8], std::vector<DrawCmd>* out);
  void EmitKids(Node* n, const Xf& m, const float cx[8], std::vector<DrawCmd>* out);
  void EmitText(Node* n, const Xf& m, const float cx[8], std::vector<DrawCmd>* out);
  void Collect();
  void LoadLanguages();
  void UseLanguage(size_t i);
  void UseArt(Lib* l);
  void LoadGameSubs(bool on);
  bool chosen_ = false;
  std::unique_ptr<Lib> LoadFont(const std::string& dir);  // null: no such font
  std::string MapFile(const std::string& path) const;  // <root>/btb_english.txt -> <root>/lang/<code>/btb.txt
  Voice* Lead();
  void Prefetch(Node* n, std::unordered_set<uint32_t>* seen);
  void WantChar(Lib* l, uint16_t ch, uint16_t ratio, std::unordered_set<uint32_t>* seen, int depth, bool pin = false);
  double now() const { return time_; }

  av::VM vm_;
  IFileSystem& fs_;
  IAudio* audio_;
  PlayerConfig cfg_;
  std::vector<std::unique_ptr<Lib>> libs_;
  std::unique_ptr<Lib> common_;
  std::vector<Language> langs_; size_t lang_ = 0;
  std::unique_ptr<Lib> menuFont_;            // what the menu shows of every language at once
  bool subsOn_ = false;                          // subtitles as last set: the redrawn shapes go with them
  std::vector<std::unique_ptr<Lib>> langFonts_;  // per language, null until used or when common_ has every glyph; kept, the GPU cache knows them by address
  Node* stage_ = nullptr;
  Node *hover_ = nullptr, *down_ = nullptr, *rdown_ = nullptr;
  float mx_ = -1000, my_ = -1000, fps_ = 24, stageW_ = 853, stageH_ = 480;
  uint32_t tick_ = 0;
  double time_ = 0;
  bool raw_ = false, exit_ = false, cursorHidden_ = false;
  float drawScale_ = 1;
  size_t liveAfterGc_ = 0;
  std::vector<Voice> voices_;
  std::vector<Node*> loads_;
  std::vector<av::Obj*> timers_;
  av::Class *cDisp_ = nullptr, *cNode_ = nullptr, *cSprite_ = nullptr, *cClip_ = nullptr, *cText_ = nullptr, *cButton_ = nullptr, *cStage_ = nullptr, *cShape_ = nullptr, *cLoader_ = nullptr, *cEvent_ = nullptr, *cMouse_ = nullptr, *cKey_ = nullptr, *cTimerEv_ = nullptr;
};

// Software back-end for a draw list (desktop, tests).
void Rasterize(const std::vector<DrawCmd>& cmds, Canvas* out, float filterScale);

}  // namespace hs
