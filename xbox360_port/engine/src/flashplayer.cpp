#include "flashplayer.h"
#include "streaming.h"

#include <algorithm>
#include <cmath>
#include <cstring>
#include <map>
#include <unordered_set>

#include "assets.h"
#include "byteorder.h"

namespace hs {
using namespace av;

bool Xf::Invert(Xf* o) const {
  const float det = a * d - b * c; if (std::fabs(det) < 1e-14f) return false;
  const float i = 1.f / det; Xf r; r.a = d * i; r.b = -b * i; r.c = -c * i; r.d = a * i; r.tx = -(r.a * tx + r.c * ty); r.ty = -(r.b * tx + r.d * ty); *o = r; return true;
}
static Xf X(const float* m) { return {m[0], m[1], m[2], m[3], m[4], m[5]}; }

void Disp::Trace(VM& vm) { Obj::Trace(vm); for (auto& l : on) vm.Mark(l.fn); }
void Node::Trace(VM& vm) {
  Disp::Trace(vm); vm.Mark(parent); for (Node* k : kids) vm.Mark(k); for (Node* k : hit) vm.Mark(k);
  vm.Mark(filterArr); vm.Mark(labels); vm.Mark(content); vm.Mark(loaderInfo); for (auto& s : scripts) vm.Mark(s.second);
}

// ---------------------------------------------------------------- loading
namespace {
struct Rd {
  const uint8_t* p; size_t n, o = 0; bool bad = false;
  bool Need(size_t k) { if (o + k > n) { bad = true; return false; } return true; }
  uint8_t u8() { return Need(1) ? p[o++] : 0; }
  uint16_t u16() { if (!Need(2)) return 0; uint16_t v = ReadBE16(p + o); o += 2; return v; }
  uint32_t u32() { if (!Need(4)) return 0; uint32_t v = ReadBE32(p + o); o += 4; return v; }
  float f32() { uint32_t v = u32(); float f; std::memcpy(&f, &v, 4); return f; }
  std::string str() { uint16_t l = u16(); if (!Need(l)) return {}; std::string s(reinterpret_cast<const char*>(p + o), l); o += l; return s; }
};
uint32_t NextCp(const std::string& s, size_t* i) {
  uint8_t b = uint8_t(s[(*i)++]); int k = b < 0x80 ? 0 : b < 0xE0 ? 1 : b < 0xF0 ? 2 : 3; uint32_t v = k == 0 ? b : k == 1 ? b & 31u : k == 2 ? b & 15u : b & 7u;
  while (k-- && *i < s.size()) v = (v << 6) | (uint8_t(s[(*i)++]) & 63u);
  return v;
}
// Flash "HTML" of authored text fields -> plain text (one style per field in these files); <p> ends a line.
std::string StripHtml(const std::string& h, float* spacing) {
  std::string o; bool first = true;
  for (size_t i = 0; i < h.size();) {
    if (h[i] == '<') {
      size_t e = h.find('>', i); if (e == std::string::npos) break; std::string t = h.substr(i + 1, e - i - 1); i = e + 1;
      if (t.rfind("p ", 0) == 0 || t == "p") { if (!first) o += '\n'; first = false; } else if (t.rfind("br", 0) == 0) o += '\n';
      size_t ls = t.find("letterSpacing=\""); if (ls != std::string::npos) *spacing = std::strtof(t.c_str() + ls + 15, nullptr);
    } else if (h[i] == '&') {
      size_t e = h.find(';', i); if (e == std::string::npos) { o += h[i++]; continue; } std::string t = h.substr(i + 1, e - i - 1); i = e + 1;
      o += t == "amp" ? "&" : t == "lt" ? "<" : t == "gt" ? ">" : t == "apos" ? "'" : t == "quot" ? "\"" : t == "nbsp" ? " " : "";
    } else o += h[i++];
  }
  return o;
}
}  // namespace

bool Player::ParseCode(Lib& l, std::string* err) {
  Rd r{l.code.data(), l.code.size()};
  if (l.code.size() < 8 || std::memcmp(l.code.data(), "HAC1", 4) != 0) { if (err) *err = "bad HAC1 magic"; return false; }
  r.o = 4;
  for (uint32_t c = r.u32(); c && !r.bad; --c) {
    std::vector<std::pair<std::string, std::string>> defs(r.u16()); for (auto& d : defs) { d.first = r.str(); d.second = r.str(); }
    uint32_t n = r.u32(); if (!r.Need(n)) break;
    uint32_t ix = vm_.AddAbc(r.p + r.o, n, &l); r.o += n; for (auto& d : defs) vm_.AddDef(d.first, d.second, ix);
  }
  for (uint32_t c = r.u32(); c && !r.bad; --c) { uint16_t id = r.u16(); std::string s = r.str(); l.symbols[id] = s; l.byClass[s] = id; }
  for (uint32_t c = r.u32(); c && !r.bad; --c) {
    EditDef e; e.id = r.u16(); for (auto& f : e.box) f = r.f32(); e.font = r.u16(); e.height = r.f32(); for (auto& b : e.rgba) b = r.u8(); e.align = r.u8(); e.flags = r.u8();
    e.leftM = r.f32(); e.rightM = r.f32(); e.indent = r.f32(); e.leading = r.f32(); e.text = r.str(); if (e.flags & 4) e.text = StripHtml(e.text, &e.spacing); l.edits[e.id] = std::move(e);
  }
  for (uint32_t c = r.u32(); c && !r.bad; --c) {
    Font f; f.id = r.u16(); f.bold = r.u8() != 0; f.italic = r.u8() != 0; f.name = r.str(); f.em = r.f32(); f.ascent = r.f32(); f.descent = r.f32(); f.leading = r.f32(); f.pack = &l.glyphs;
    for (uint16_t n = r.u16(); n && !r.bad; --n) { uint16_t cp = r.u16(), g = r.u16(); f.glyphs[cp] = {g, r.f32()}; }
    l.fonts[f.id] = std::move(f);
  }
  for (uint32_t c = r.u32(); c && !r.bad; --c) {
    uint16_t id = r.u16(); ButtonDef b;
    for (uint16_t n = r.u16(); n && !r.bad; --n) { ButtonDef::Rec q; q.states = r.u8(); q.ch = r.u16(); q.depth = r.u16(); for (auto& f : q.m) f = r.f32(); for (auto& f : q.cx) f = r.f32(); b.recs.push_back(q); }
    std::stable_sort(b.recs.begin(), b.recs.end(), [](const ButtonDef::Rec& x, const ButtonDef::Rec& y) { return x.depth < y.depth; });
    l.buttons[id] = std::move(b);
  }
  for (uint32_t c = r.u32(); c && !r.bad; --c) { uint16_t id = r.u16(); l.sounds[id] = r.f32(); }
  for (uint32_t c = r.u32(); c && !r.bad; --c) { uint16_t id = r.u16(); StreamDef s; s.first = r.u16(); s.seconds = r.f32(); s.frames = r.u16(); l.streams[id] = s; }
  if (r.bad) { if (err) *err = "truncated HAC1"; return false; }
  return true;
}

Lib* Player::FindLib(const std::string& name) { for (auto& l : libs_) if (l->name == name) return l.get(); return nullptr; }
// Notices that come up over a running scene, with nothing on any timeline to announce them: their art stays in memory.
static const char* const kPopups[] = {"BioUnlock", "AchievementUnlocked", "CrewmatesMainbar"};
static void LoadImages(IFileSystem& fs, const std::string& dir, ShapePack* to) {
  for (const std::string& f : fs.List(dir)) {
    if (f.size() < 5 || f.substr(f.size() - 4) != ".png") continue;
    std::vector<uint8_t> png; Image img; if (fs.ReadAll(fs.Join(dir, f), &png) && DecodePng(png, &img)) to->AddImage(uint16_t(std::atoi(f.c_str())), std::move(img));
  }
}

Lib* Player::LoadLib(const std::string& name, std::string* err) {
  if (Lib* l = FindLib(name)) return l;
  auto l = std::make_unique<Lib>(); l->name = name; l->dir = fs_.Join(cfg_.root, name); std::vector<uint8_t> b;
  auto P = [&](const char* f) { return fs_.Join(l->dir, f); };
  if (!fs_.ReadAll(P("code.hac"), &l->code)) { if (err) *err = "missing " + P("code.hac"); return nullptr; }
  if (!fs_.ReadAll(P("timeline.htl"), &b)) { if (err) *err = "missing " + P("timeline.htl"); return nullptr; }
  if (!l->tl.Open(std::move(b), err)) return nullptr;
  if (!l->shapes.OpenFile(fs_, P("shapes.hvg"), err) || !fs_.ReadAll(P("glyphs.hvg"), &b) || !l->glyphs.Open(std::move(b), err)) return nullptr;
  l->shapes.SetLoader(cfg_.loader);
  if (!ParseCode(*l, err)) return nullptr;
  LoadImages(fs_, P("images"), &l->shapes); UseArt(l.get());
  libs_.push_back(std::move(l)); Lib* r = libs_.back().get();
  if (cfg_.loader) { std::unordered_set<uint32_t> seen; for (const char* n : kPopups) { auto it = r->byClass.find(n); if (it != r->byClass.end()) WantChar(r, it->second, 0, &seen, 0, true); } }
  return r;
}

Player::Player(IFileSystem& fs, IAudio* audio, PlayerConfig cfg) : fs_(fs), audio_(audio), cfg_(std::move(cfg)) {
  vm_.user = this; vm_.log = cfg_.log; vm_.trace = cfg_.trace; InstallCore(vm_); Install();
  vm_.onClass = [](Class* c) {
    Lib* l = static_cast<Lib*>(c->lib); if (!l) return;
    size_t p = c->qname.rfind("::"); std::string n = p ? c->qname.substr(0, p) + "." + c->name : c->name;
    auto it = l->byClass.find(n); if (it != l->byClass.end()) c->symbol = it->second;
  };
  vm_.roots.push_back([this](VM& vm) {
    vm.Mark(stage_); vm.Mark(hover_); vm.Mark(down_); vm.Mark(rdown_);
    for (auto& v : voices_) if (v.active) { vm.Mark(v.chan); vm.Mark(v.node); }
    for (Node* n : loads_) vm.Mark(n);
    for (Obj* t : timers_) vm.Mark(t);
  });
}
Player::~Player() { if (audio_) audio_->StopAll(); }

bool Player::Boot(std::string* err) {
  common_ = std::make_unique<Lib>(); common_->name = "common"; common_->dir = fs_.Join(cfg_.root, "common");
  if (!fs_.ReadAll(fs_.Join(common_->dir, "code.hac"), &common_->code) || !common_->glyphs.OpenFile(fs_, fs_.Join(common_->dir, "glyphs.hvg"), err) || !ParseCode(*common_, err)) { if (err && err->empty()) *err = "common font pack missing"; return false; }
  LoadLanguages();
  Lib* l = LoadLib("Henry", err); if (!l) return false;
  fps_ = l->tl.fps(); stageW_ = l->tl.stage[0]; stageH_ = l->tl.stage[1];
  stage_ = static_cast<Node*>(vm_.Alloc(cStage_)); stage_->isStage = true; stage_->built = true; stage_->name = "stage";
  bool found = false; Value c = vm_.FindDefByName(l->symbols[0], &found);
  if (!found || !c.IsObj()) { vm_.Report("boot"); if (err) *err = "document class " + l->symbols[0] + " missing"; return false; }
  Node* root = static_cast<Node*>(vm_.Alloc(static_cast<Class*>(c.o))); Bind(root, l, 0xFFFF); root->name = "root1"; Attach(stage_, root, -1);
  ConstructNode(root); return true;
}

// ---------------------------------------------------------------- subtitle languages
static const char* const kGames[] = {"BtB", "EtP", "StD", "ItA", "FtC", "CtM"};
void Player::LoadLanguages() {
  std::vector<uint8_t> b; if (!fs_.ReadAll(fs_.Join(fs_.Join(cfg_.root, "lang"), "languages.txt"), &b)) return;  // optional
  std::string line; b.push_back('\n');
  for (uint8_t c : b) { if (c == '\r') continue; if (c != '\n') { line += char(c); continue; } const size_t e = line.find('='); if (e != std::string::npos && e) { langs_.emplace_back(); langs_.back().code = line.substr(0, e); langs_.back().name = line.substr(e + 1); } line.clear(); }
  langFonts_.resize(langs_.size()); menuFont_ = LoadFont("menu"); size_t use = 0;
  if (fs_.ReadAll(fs_.Join(fs_.Join(cfg_.root, "lang"), "menu.txt"), &b)) {  // code|title|no subtitles|choose|confirm|back|how to open the menu|example
    line.clear(); b.push_back('\n');
    for (uint8_t c : b) {
      if (c == '\r') continue; if (c != '\n') { line += char(c); continue; }
      std::vector<std::string> f(1); for (char q : line) if (q == '|') f.emplace_back(); else f.back() += q;
      if (f.size() >= 8) for (Language& l : langs_) if (l.code == f[0]) { l.title = f[1]; l.off = f[2]; l.choose = f[3]; l.ok = f[4]; l.back = f[5]; l.hint = f[6]; l.sample = f[7]; }
      line.clear();
    }
  }
  if (fs_.ReadAll(fs_.Join(cfg_.saveDir, "language.txt"), &b)) { const std::string code(b.begin(), b.end()); for (size_t i = 0; i < langs_.size(); ++i) if (langs_[i].code == code) { use = i; chosen_ = true; } }
  if (!langs_.empty()) { UseLanguage(use); subsOn_ = chosen_ && SubtitlesOn(); }
}
std::unique_ptr<Lib> Player::LoadFont(const std::string& dir) {
  auto f = std::make_unique<Lib>(); f->name = "lang"; f->dir = fs_.Join(fs_.Join(cfg_.root, "lang"), dir); std::vector<uint8_t> b; std::string err;
  if (!fs_.Exists(fs_.Join(f->dir, "font.hac"))) return nullptr;
  if (fs_.ReadAll(fs_.Join(f->dir, "font.hac"), &f->code) && fs_.ReadAll(fs_.Join(f->dir, "glyphs.hvg"), &b) && f->glyphs.Open(std::move(b), &err) && ParseCode(*f, &err)) return f;
  if (cfg_.log) cfg_.log("font of " + dir + " unreadable " + err);
  return nullptr;
}
void Player::UseLanguage(size_t i) { lang_ = i; if (!langFonts_[i]) langFonts_[i] = LoadFont(langs_[i].code); }
void Player::UseArt(Lib* l) {
  l->alt = nullptr; if (!subsOn_ || lang_ >= langs_.size()) return;
  auto it = l->art.find(lang_);
  if (it == l->art.end()) {
    const std::string dir = fs_.Join(fs_.Join(fs_.Join(fs_.Join(cfg_.root, "lang"), langs_[lang_].code), "art"), l->name); std::unique_ptr<ShapePack> p; std::string err;
    if (fs_.Exists(dir + ".hvg")) { p = std::make_unique<ShapePack>(); if (p->OpenFile(fs_, dir + ".hvg", &err)) { p->SetLoader(cfg_.loader); LoadImages(fs_, dir, p.get()); } else { if (cfg_.log) cfg_.log(dir + ".hvg unreadable " + err); p.reset(); } }
    it = l->art.emplace(lang_, std::move(p)).first;
  }
  l->alt = it->second.get();
}
std::string Player::MapFile(const std::string& path) const {
  const size_t s = path.find_last_of("/\\:"), n = s == std::string::npos ? 0 : s + 1; if (langs_.empty() || path.size() < n + 8 || path[n + 3] != '_' || path.substr(path.size() - 4) != ".txt" || path.substr(n + 4) == "none.txt") return path;
  std::string g = path.substr(n, 3); for (const char* k : kGames) { std::string l = k; for (char& c : l) if (c < 'a') c = char(c + 32); if (g == l) return fs_.Join(fs_.Join(fs_.Join(cfg_.root, "lang"), langs_[lang_].code), g + ".txt"); }
  return path;
}
Value Player::Launcher() {
  bool ok = false; const Value c = vm_.FindDef("com.innersloth.henry", "MainScene", &ok); if (!ok) { vm_.thrown = false; return Value(); }
  return vm_.Get(c, "instance");
}
bool Player::SubtitlesOn() {
  const Value m = Launcher(); if (m.IsObj()) return vm_.ToStr(vm_.Get(m, "subs")) != "none";
  std::vector<uint8_t> b; if (!fs_.ReadAll(fs_.Join(cfg_.saveDir, "settings.txt"), &b)) return false;
  return std::string(b.begin(), b.end()).find("subs=english") != std::string::npos;
}
void Player::SetSubtitles(bool on) {
  const Value m = Launcher();
  if (m.IsObj()) { if (on != SubtitlesOn()) { vm_.Set(m, vm_.Intern("subs"), vm_.Str(on ? "english" : "none")); vm_.CallMethod(m, vm_.Intern("SaveSettings"), nullptr, 0); if (vm_.thrown) vm_.Report("SaveSettings"); } }
  else {  // the title screen has not read them yet: change that line, keep the rest
    std::vector<uint8_t> b; std::string keep, line; fs_.ReadAll(fs_.Join(cfg_.saveDir, "settings.txt"), &b); b.push_back('\n');
    for (uint8_t c : b) { if (c == '\r') continue; if (c != '\n') { line += char(c); continue; } if (!line.empty() && line.compare(0, 5, "subs=") != 0) keep += line + "\r\n"; line.clear(); }
    keep = std::string("subs=") + (on ? "english" : "none") + "\r\n" + keep; fs_.WriteAtomic(fs_.Join(cfg_.saveDir, "settings.txt"), std::vector<uint8_t>(keep.begin(), keep.end()));
  }
  chosen_ = true; if (lang_ < langs_.size()) { const std::string& code = langs_[lang_].code; fs_.WriteAtomic(fs_.Join(cfg_.saveDir, "language.txt"), std::vector<uint8_t>(code.begin(), code.end())); }
  subsOn_ = on; for (auto& l : libs_) UseArt(l.get());
  LoadGameSubs(on);
}
void Player::SetLanguage(size_t i) {
  if (i >= langs_.size()) return;
  UseLanguage(i); SetSubtitles(true);
}
void Player::LoadGameSubs(bool on) {  // a game reads its subtitles when it opens; the running ones are told here
  bool ok = false;
  for (const char* g : kGames) {
    const Value gc = vm_.FindDef(std::string("com.innersloth.henry.") + g, std::string(g) + "Main", &ok); if (!ok) { vm_.thrown = false; continue; }
    const Value gi = vm_.Get(gc, "instance"); if (!gi.IsObj()) continue;
    auto key = [&](const std::string& said) -> std::string {  // of the line on screen, to show it in the new language at once
      const Value all = vm_.Get(gi, "allSubs"); if (!said.empty() && all.IsObj()) for (auto& e : all.o->dyn.e) if (e.live && !Props::IsObjKey(e.k) && vm_.ToStr(e.v) == said) return vm_.AtomStr(Atom(e.k));
      return "";
    };
    Value t = vm_.Get(gi, "subsTarget"); const std::string now = t.IsObj() ? key(vm_.ToStr(vm_.Get(t, "text"))) : "";
    const Value a = vm_.Str(on ? "english" : "none"); vm_.CallMethod(gi, vm_.Intern("LoadSubs"), &a, 1); if (vm_.thrown) vm_.Report("LoadSubs");
    t = vm_.Get(gi, "subsTarget");  // new when subtitles were off so far: the games place it only when a scene starts
    if (t.IsObj()) { const Value all = vm_.Get(gi, "allSubs"), v = on && !now.empty() && all.IsObj() ? vm_.Get(all, now.c_str()) : Value(); vm_.Set(t, vm_.Intern("text"), v.IsNil() ? vm_.Str("") : v); }
    if (t.IsObj()) { vm_.Set(t, vm_.Intern("x"), Value::Num((stageW_ - 700) / 2.0)); vm_.Set(t, vm_.Intern("y"), Value::Num(stageH_ - 120.0)); }
  }
}
void Player::DrawLabel(const std::string& text, float x, float y, float size, float scale, float alpha, const LabelStyle& st, std::vector<DrawCmd>* out) {
  Node n; n.type = kCharEdit; n.tx = std::make_unique<TextState>(); n.tx->text = text; n.tx->device = true; n.tx->bold = st.bold; EditDef& f = n.tx->fmt; const float w = st.wrap > 0 ? st.wrap * 20 + 80 : 40000;
  f.box[0] = st.align == 0 ? -40 : st.align == 1 ? 40 - w : -w / 2; f.box[2] = f.box[0] + w; f.box[3] = 8000; f.height = size * 20; f.align = st.align; f.flags = st.wrap > 0 ? 1 : 0; for (uint8_t& v : f.rgba) v = 255;
  const float cx[8] = {st.rgb[0], st.rgb[1], st.rgb[2], alpha, 0, 0, 0, 0}; EmitText(&n, Xf{scale / 20, 0, 0, scale / 20, x * scale, y * scale}, cx, out);
}

Node* Player::ShowSprite(const std::string& lib, uint16_t id, float scale) {
  std::string err; Lib* l = LoadLib(lib, &err); if (!l || !l->tl.Sprite(id)) return nullptr;
  raw_ = true; loads_.clear(); timers_.clear(); while (!stage_->kids.empty()) Detach(stage_->kids.back(), false);
  Node* n = NewNode(l, id, cClip_); Attach(stage_, n, -1); n->m[0] = n->m[3] = scale; ConstructNode(n); return n;
}

// ---------------------------------------------------------------- nodes
Node* Player::NewNode(Lib* lib, uint16_t ch, Class* cls) { Node* n = static_cast<Node*>(vm_.Alloc(cls)); if (lib) Bind(n, lib, ch); return n; }

void Player::Bind(Node* n, Lib* lib, uint16_t ch) {
  n->lib = lib; n->ch = ch; n->type = ch == 0xFFFF ? kCharSprite : lib->tl.TypeOf(ch); n->born = tick_;
  if (n->type == kCharSprite) { n->def = lib->tl.Sprite(ch); if (!n->def || n->def->frames <= 1) n->playing = false; }
  else if (n->type == kCharButton) { auto it = lib->buttons.find(ch); n->btn = it == lib->buttons.end() ? nullptr : &it->second; }
  else if (n->type == kCharEdit) { n->tx = std::make_unique<TextState>(); auto it = lib->edits.find(ch); if (it != lib->edits.end()) { n->tx->fmt = it->second; n->tx->text = it->second.text; } }
}

void Player::ApplyProps(Node* n, const Place& p) {
  if (!n->scripted) { if (p.flags & 4) { std::memcpy(n->m, p.m, sizeof n->m); n->decomposed = false; } if (p.flags & 8) std::memcpy(n->cx, p.cx, sizeof n->cx); }
  if (p.flags & 16) n->ratio = p.ratio;
  if (p.flags & 64) n->clip = p.clip;
  if ((p.flags & 256) && n->filterArr.IsNil()) n->filters = p.filters;
  if (p.flags & 512) n->visible = p.visible != 0;
}

Node* Player::PlaceChild(Node* p, const Place& pl, uint16_t frame, std::vector<Node*>* fresh) {
  const CharType t = p->lib->tl.TypeOf(pl.ch); if (t == kCharNone || t == kCharSound || t == kCharFont) return nullptr;
  Class* c = t == kCharSprite ? cClip_ : t == kCharButton ? cButton_ : t == kCharEdit ? cText_ : cShape_;
  auto s = p->lib->symbols.find(pl.ch);
  if (!raw_ && s != p->lib->symbols.end()) {
    bool f = false; Value v = vm_.FindDefByName(s->second, &f); if (vm_.thrown) vm_.Report(s->second.c_str());
    if (f && v.IsObj() && v.o->kind == K::Class && static_cast<Class*>(v.o)->Is(cNode_)) c = static_cast<Class*>(v.o);
  }
  Node* n = NewNode(p->lib, pl.ch, c); n->depth = pl.depth; n->placeFrame = frame; ApplyProps(n, pl);
  size_t at = p->kids.size(); for (size_t i = 0; i < p->kids.size(); ++i) if (p->kids[i]->depth && p->kids[i]->depth > pl.depth) { at = i; break; }
  p->kids.insert(p->kids.begin() + std::ptrdiff_t(at), n); n->parent = p;
  if (pl.flags & 32) {
    n->name = p->lib->tl.Str(pl.name); Value self = Value::O(p); Atom a = vm_.Intern(n->name);
    if (p->cls->isDynamic || vm_.Has(self, a)) { vm_.Set(self, a, Value::O(n)); if (vm_.thrown) vm_.Report("instance name"); }
  }
  fresh->push_back(n); return n;
}

static Node* AtDepth(Node* p, uint16_t d) { for (Node* k : p->kids) if (k->depth == d) return k; return nullptr; }

void Player::Detach(Node* n, bool timeline) {
  Node* p = n->parent; if (!p) return;
  auto it = std::find(p->kids.begin(), p->kids.end(), n); if (it != p->kids.end()) p->kids.erase(it);
  n->parent = nullptr;
  if (timeline && !n->name.empty()) { Value self = Value::O(p); Atom a = vm_.Intern(n->name); if (vm_.Has(self, a)) { Value v = vm_.Get(self, a); if (v.IsObj() && v.o == n) vm_.Set(self, a, Value::Null()); vm_.thrown = false; } }
  if (!timeline) n->depth = 0;
}
void Player::Attach(Node* p, Node* c, int index) {
  if (c->parent) Detach(c, false);
  c->depth = 0; c->parent = p; if (index < 0 || size_t(index) > p->kids.size()) p->kids.push_back(c); else p->kids.insert(p->kids.begin() + index, c);
}

void Player::Apply(Node* n, const Cmd& c, std::vector<Node*>* fresh) {
  if (c.op == 2) { if (Node* k = AtDepth(n, c.depth)) Detach(k, true); return; }
  if (c.op != 1) return;
  const Place& p = c.p; Node* k = AtDepth(n, p.depth);
  if (!(p.flags & 2)) { if (p.flags & 1) { if (k) Detach(k, true); PlaceChild(n, p, c.frame, fresh); } return; }
  if (!k) { if (p.flags & 1) PlaceChild(n, p, c.frame, fresh); return; }
  if (!(p.flags & 1) || p.ch == k->ch) { ApplyProps(k, p); return; }
  if (k->type != kCharSprite && k->type != kCharButton && k->type != kCharEdit) { const CharType t = n->lib->tl.TypeOf(p.ch); if (t == kCharShape || t == kCharMorph || t == kCharText || t == kCharBitmap) { k->ch = p.ch; k->type = t; k->placeFrame = c.frame; ApplyProps(k, p); return; } }
  Place q = p; q.flags |= 4 | 8; if (!(p.flags & 4)) std::memcpy(q.m, k->m, sizeof q.m); if (!(p.flags & 8)) std::memcpy(q.cx, k->cx, sizeof q.cx);
  Detach(k, true); PlaceChild(n, q, c.frame, fresh);
}

// Display list as of `frame`. Children placed by the same command keep their identity (and state); the rest are recreated.
void Player::Build(Node* n, uint16_t frame, std::vector<Node*>* fresh) {
  if (!n->def) return;
  struct St { Place p; uint16_t at = 0; }; std::map<uint16_t, St> st;
  for (const Cmd& c : n->def->cmds) {
    if (c.frame > frame) break;
    if (c.op == 2) { st.erase(c.depth); continue; }
    if (c.op != 1) continue;
    const Place& p = c.p; auto it = st.find(p.depth);
    if ((p.flags & 2) && it != st.end()) {
      Place& q = it->second.p;
      if ((p.flags & 1) && p.ch != q.ch) { q.ch = p.ch; it->second.at = c.frame; }
      if (p.flags & 4) std::memcpy(q.m, p.m, sizeof q.m);
      if (p.flags & 8) std::memcpy(q.cx, p.cx, sizeof q.cx);
      if (p.flags & 16) q.ratio = p.ratio;
      if (p.flags & 32) q.name = p.name;
      if (p.flags & 64) q.clip = p.clip;
      if (p.flags & 128) q.blend = p.blend;
      if (p.flags & 256) q.filters = p.filters;
      if (p.flags & 512) q.visible = p.visible;
      q.flags |= p.flags;
    } else if (p.flags & 1) st[p.depth] = {p, c.frame};
  }
  std::vector<Node*> old; for (Node* k : n->kids) if (k->depth) old.push_back(k);
  for (Node* k : old) { auto s = st.find(k->depth); if (s == st.end() || s->second.p.ch != k->ch || s->second.at != k->placeFrame) Detach(k, true); }
  for (auto& [d, s] : st) {
    if (Node* k = AtDepth(n, d)) { Place q = s.p; q.flags |= 4 | 8; ApplyProps(k, q); } else PlaceChild(n, s.p, s.at, fresh);
  }
  n->frame = frame;
}

void Player::ConstructNode(Node* n) { if (n->cls) { vm_.RunCtor(n->cls, n, nullptr, 0); if (vm_.thrown) vm_.Report((n->cls->name + " constructor").c_str()); } if (!n->built) OnConstruct(n); }
void Player::ConstructAll(std::vector<Node*>& fresh) { for (size_t i = 0; i < fresh.size(); ++i) if (fresh[i]->parent && !fresh[i]->built) ConstructNode(fresh[i]); }

void Player::OnConstruct(Node* n) {
  if (n->built) return;
  n->built = true;
  if (n->def) { std::vector<Node*> fresh; Build(n, 1, &fresh); n->pending = true; ConstructAll(fresh); }
  else if (n->btn) {
    for (auto& r : n->btn->recs) if (r.states & 8) { Node* t = NewNode(n->lib, r.ch, cShape_); std::memcpy(t->m, r.m, sizeof t->m); if (t->def) { std::vector<Node*> f; Build(t, 1, &f); } n->hit.push_back(t); }
    SetBtnState(n, 1);
  }
}

void Player::SetBtnState(Node* n, uint8_t s) {
  if (!n->btn) return;
  n->btnState = s; std::vector<Node*> old = n->kids, fresh; for (Node* k : old) Detach(k, true);
  for (auto& r : n->btn->recs) if (r.states & s) { Place p; p.depth = r.depth; p.flags = 1 | 4 | 8; p.ch = r.ch; std::memcpy(p.m, r.m, sizeof p.m); std::memcpy(p.cx, r.cx, sizeof p.cx); PlaceChild(n, p, 1, &fresh); }
  ConstructAll(fresh);
}

// ---------------------------------------------------------------- timeline
void Player::Advance(Node* n, std::vector<Node*>* fresh) {
  if (n->born == tick_ && !n->isStage) return;
  std::vector<Node*> kids = n->kids;
  if (n->def && n->built && n->playing && !n->pending && n->def->frames > 1) {  // a frame whose script has not run yet is never skipped
    uint16_t f = uint16_t(n->frame + 1);
    if (f > n->def->frames) { f = 1; Build(n, 1, fresh); }
    else { for (uint32_t k = n->def->frameStart[f]; k < n->def->frameStart[size_t(f) + 1]; ++k) Apply(n, n->def->cmds[k], fresh); n->frame = f; }
    n->pending = true;
  }
  for (Node* k : kids) if (k->parent == n) Advance(k, fresh);
}

void Player::RunScripts(Node* n, int depth) {
  if (depth > 60) { vm_.Throw("Error", "frame scripts recurse too deep"); vm_.Report(Describe(n).c_str()); return; }
  if (n->pending) {
    n->pending = false; FrameSounds(n, n->frame);
    auto s = n->scripts.find(n->frame);
    if (s != n->scripts.end()) {
      Value f = s->second; n->inScript = true; vm_.Call(f, Value::O(n), nullptr, 0); n->inScript = false;
      if (vm_.thrown) vm_.Report((Describe(n) + " frame " + std::to_string(n->frame)).c_str());
      if (n->queued) { uint16_t q = n->queued; n->queued = 0; DoGoto(n, q); }
    }
  }
  std::vector<Node*> kids = n->kids; for (Node* k : kids) if (k->parent == n) RunScripts(k, depth + 1);
}

void Player::Goto(Node* n, uint16_t frame, bool play) {
  if (!n->def) return;
  frame = std::clamp<uint16_t>(frame, 1, std::max<uint16_t>(1, n->def->frames)); n->playing = play && n->def->frames > 1;
  if (n->inScript) { n->queued = frame; return; }
  DoGoto(n, frame);
}
void Player::DoGoto(Node* n, uint16_t frame) {
  if (frame == n->frame) return;
  static int nest = 0; if (nest > 40) { vm_.Throw("Error", "goto recursion"); return; }
  ++nest; std::vector<Node*> fresh; Build(n, frame, &fresh); n->pending = true; ConstructAll(fresh);
  const bool had = vm_.thrown; const Value ex = vm_.exc; vm_.thrown = false; RunScripts(n, 0);
  Node* top = n; while (top->parent) top = top->parent;  // Flash also runs what is pending elsewhere: the menu sends its new game buttons to "up" one by one,
  if (top != n) RunScripts(top, 0);                      // and their click handlers are added by the frame 1 script that would be skipped
  vm_.thrown = had; vm_.exc = ex; --nest;
}

bool Player::OnStage(const Node* n) const { while (n && !n->isStage) n = n->parent; return n != nullptr; }

// ---------------------------------------------------------------- sound
int Player::StartVoice(const std::string& path, double offset, double length, int loops, float vol, Obj* chan, Node* node) {
  size_t i = 0; while (i < voices_.size() && voices_[i].active) ++i;
  if (i == voices_.size()) voices_.emplace_back();
  Voice& v = voices_[i]; v = Voice{}; v.active = true; v.chan = chan; v.node = node; v.start = time_; v.offset = offset; v.length = length; v.loops = std::max(1, loops); v.volume = vol; v.path = path;
  v.handle = audio_ ? audio_->Play(path, offset, v.loops, vol) : -1; return int(i);
}
void Player::StopVoice(int i) { if (i < 0 || size_t(i) >= voices_.size() || !voices_[size_t(i)].active) return; Voice& v = voices_[size_t(i)]; v.active = false; if (audio_ && v.handle >= 0) audio_->Stop(v.handle); if (v.node && v.node->stream == i) v.node->stream = -1; v.chan = nullptr; v.node = nullptr; }

void Player::FrameSounds(Node* n, uint16_t f) {
  if (!n->def || size_t(f) + 1 >= n->def->frameStart.size()) return;
  for (uint32_t k = n->def->frameStart[f]; k < n->def->frameStart[size_t(f) + 1]; ++k) {
    const Cmd& c = n->def->cmds[k]; if (c.op != 3) continue;
    auto s = n->lib->sounds.find(c.a); const std::string path = fs_.Join(n->lib->dir, "audio/snd/" + std::to_string(c.a) + ".wav");
    if (c.b & 0x20) continue;  // SyncStop: nothing in these files keeps an event sound past its clip
    StartVoice(path, 0, s == n->lib->sounds.end() ? 0 : s->second, 1, 1.f, nullptr, nullptr);
  }
  auto st = n->lib->streams.find(n->ch); if (st == n->lib->streams.end()) return;
  const StreamDef& d = st->second; const bool in = f >= d.first && f < d.first + d.frames; const double at = (f - d.first) / double(fps_);
  if (n->stream >= 0) { const Voice& v = voices_[size_t(n->stream)]; const double pos = v.offset + (time_ - v.start); if (in && std::fabs(pos - at) < 0.25) return; StopVoice(n->stream); }
  if (in && n->playing && at < d.seconds) n->stream = StartVoice(fs_.Join(n->lib->dir, "audio/stream/" + std::to_string(n->ch) + ".wav"), at, d.seconds, 1, 1.f, nullptr, n);
}
void Player::SyncStreams() {
  for (size_t i = 0; i < voices_.size(); ++i) { Voice& v = voices_[i]; if (v.active && v.node && (!v.node->playing || !OnStage(v.node))) StopVoice(int(i)); }
}

// ---------------------------------------------------------------- events
void Player::Dispatch(Disp* target, const char* type, Class* cls, const std::vector<std::pair<const char*, Value>>& props, bool bubbles) {
  const Atom t = vm_.Intern(type); std::vector<Disp*> path{target};
  if (bubbles && target->kind == K::Node) for (Node* p = static_cast<Node*>(target)->parent; p; p = p->parent) path.push_back(p);
  bool any = false; for (Disp* d : path) any = any || d->Has(t);
  if (!any) return;
  Obj* e = vm_.Alloc(cls); auto set = [&](const char* k, Value v) { e->dyn.Set(Props::Key(vm_.Intern(k)), v); };
  set("type", vm_.AtomValue(t)); set("target", Value::O(target)); for (auto& p : props) set(p.first, p.second);
  for (Disp* d : path) {
    std::vector<Value> fns; for (auto& l : d->on) if (l.type == t) fns.push_back(l.fn);
    if (fns.empty()) continue;
    set("currentTarget", Value::O(d)); Value ev = Value::O(e);
    for (auto& f : fns) { vm_.Call(f, Value(), &ev, 1);  // closures see the global object as `this`; bound methods keep their own
      if (vm_.thrown) vm_.Report((std::string(type) + " on " + (d->kind == K::Node ? Describe(static_cast<Node*>(d)) : d->cls->name)).c_str()); }
  }
}

Xf Player::StageXf(const Node* n) const { Xf m; for (; n && !n->isStage; n = n->parent) m = X(n->m) * m; return m; }

void Player::MouseEvent(Node* t, const char* type, bool bubbles) {
  Xf inv; Xf m = StageXf(t); float lx = 0, ly = 0; if (m.Invert(&inv)) { lx = (inv.a * mx_ * 20 + inv.c * my_ * 20 + inv.tx) / 20; ly = (inv.b * mx_ * 20 + inv.d * my_ * 20 + inv.ty) / 20; }
  Dispatch(t, type, cMouse_, {{"stageX", Value::Num(mx_)}, {"stageY", Value::Num(my_)}, {"localX", Value::Num(lx)}, {"localY", Value::Num(ly)}}, bubbles);
}

bool Player::HitShape(Node* n, const Xf& m, float x, float y) {
  if (n->type == kCharEdit) { if (!n->tx) return false; Xf i; if (!m.Invert(&i)) return false; float u = i.a * x + i.c * y + i.tx, v = i.b * x + i.d * y + i.ty; const float* b = n->tx->fmt.box; return u >= b[0] && u <= b[2] && v >= b[1] && v <= b[3]; }
  if (n->type != kCharShape && n->type != kCharMorph && n->type != kCharText && n->type != kCharBitmap) return false;
  const uint16_t id = n->type == kCharMorph ? n->lib->shapes.MorphShape(n->ch, n->ratio) : n->ch;
  Xf i; if (!m.Invert(&i)) return false;
  const float u = i.a * x + i.c * y + i.tx, v = i.b * x + i.d * y + i.ty; float b[4]; if (!n->lib->shapes.BoundsOf(id, b) || u < b[0] || u > b[2] || v < b[1] || v > b[3]) return false;
  const Shape* s = n->lib->shapes.Get(id); if (!s) return false;
  for (const ShapePart& p : s->parts) for (size_t k = 0; k + 2 < p.idx.size(); k += 3) {
    const float *A = &p.v[p.idx[k] * 2], *B = &p.v[p.idx[k + 1] * 2], *C = &p.v[p.idx[k + 2] * 2];
    const float d0 = (B[0] - A[0]) * (v - A[1]) - (B[1] - A[1]) * (u - A[0]), d1 = (C[0] - B[0]) * (v - B[1]) - (C[1] - B[1]) * (u - B[0]), d2 = (A[0] - C[0]) * (v - C[1]) - (A[1] - C[1]) * (u - C[0]);
    if ((d0 >= 0 && d1 >= 0 && d2 >= 0) || (d0 <= 0 && d1 <= 0 && d2 <= 0)) return true;
  }
  return false;
}
bool Player::HitAny(Node* n, const Xf& pm, float x, float y) {  // geometry only, ignores mouse flags
  const Xf m = pm * X(n->m); if (HitShape(n, m, x, y)) return true;
  for (Node* k : n->kids) if (k->visible && !k->clip && HitAny(k, m, x, y)) return true;
  return false;
}
// Front-most interactive object under the point. *any reports a hit on plain graphics, which the caller owns.
Node* Player::Hit(Node* n, const Xf& pm, float x, float y, bool* any) {
  *any = false; if (!n->visible) return nullptr;
  const Xf m = pm * X(n->m);
  if (n->type == kCharButton && n->btn) {
    if (!n->mouseEnabled) return nullptr;
    for (Node* t : n->hit) if (HitAny(t, m, x, y)) return n;
    return nullptr;
  }
  if (n->type != kCharSprite) { if (!HitShape(n, m, x, y)) return nullptr; if (n->type == kCharEdit) { if (n->mouseEnabled) return n; return nullptr; } *any = true; return nullptr; }
  bool own = false;
  for (size_t i = n->kids.size(); i-- > 0;) {
    Node* k = n->kids[i]; if (k->clip) continue;
    bool masked = false; for (size_t j = 0; j < i; ++j) { Node* q = n->kids[j]; if (q->clip && k->depth > q->depth && k->depth <= q->clip && !HitAny(q, m, x, y)) { masked = true; break; } }
    if (masked) continue;
    bool g = false; Node* h = Hit(k, m, x, y, &g);
    if (h) { if (!n->mouseChildren) { if (n->mouseEnabled) return n; continue; } return h; }
    if (g) { own = true; break; }
  }
  if (own && !n->isStage) { if (n->mouseEnabled) return n; }
  return nullptr;
}

void Player::UpdateHover() {
  bool g; Node* h = Hit(stage_, Xf{1.f / 20, 0, 0, 1.f / 20, 0, 0}, mx_, my_, &g); if (!h) h = stage_;
  if (h == hover_) return;
  Node* old = hover_; hover_ = h; std::vector<Node*> a, b;
  for (Node* p = old; p; p = p->parent) a.push_back(p);
  for (Node* p = h; p; p = p->parent) b.push_back(p);
  auto in = [](const std::vector<Node*>& v, Node* n) { return std::find(v.begin(), v.end(), n) != v.end(); };
  if (old) { MouseEvent(old, "mouseOut", true); if (old->type == kCharButton) SetBtnState(old, 1); }
  for (Node* p : a) if (!in(b, p)) MouseEvent(p, "rollOut", false);
  for (size_t i = b.size(); i-- > 0;) if (!in(a, b[i])) MouseEvent(b[i], "rollOver", false);
  MouseEvent(h, "mouseOver", true); if (h->type == kCharButton) SetBtnState(h, down_ == h ? 4 : 2);
}
void Player::MouseMove(float x, float y) { if (x == mx_ && y == my_) return; mx_ = x; my_ = y; UpdateHover(); if (hover_) MouseEvent(hover_, "mouseMove", true); }
void Player::MouseDown(bool r) { UpdateHover(); (r ? rdown_ : down_) = hover_; if (!r && hover_->type == kCharButton) SetBtnState(hover_, 4); MouseEvent(hover_, r ? "rightMouseDown" : "mouseDown", true); }
void Player::MouseUp(bool r) {
  UpdateHover(); Node* d = r ? rdown_ : down_; (r ? rdown_ : down_) = nullptr; Node* h = hover_; if (!r && h->type == kCharButton) SetBtnState(h, 2);
  MouseEvent(h, r ? "rightMouseUp" : "mouseUp", true); if (d == h) MouseEvent(h, r ? "rightClick" : "click", true);
}
void Player::KeyDown(int c) { Dispatch(stage_, "keyDown", cKey_, {{"charCode", Value::Int(c)}, {"keyCode", Value::Int(c >= 'a' && c <= 'z' ? c - 32 : c)}}, false); }

static bool AnyWants(const Node* n, Atom t) { if (n->Has(t)) return true; for (const Node* k : n->kids) if (AnyWants(k, t)) return true; return false; }
bool Player::Wants(const char* e) const { return stage_ && AnyWants(stage_, const_cast<VM&>(vm_).Intern(e)); }

Node* Player::Clickable(float x, float y) {
  bool g; Node* h = Hit(stage_, Xf{1.f / 20, 0, 0, 1.f / 20, 0, 0}, x, y, &g); const Atom c = vm_.Intern("click"), d = vm_.Intern("mouseDown"), u = vm_.Intern("mouseUp");
  for (; h && !h->isStage; h = h->parent) if (h->Has(c) || h->Has(d) || h->Has(u)) return h;
  return nullptr;
}
void Player::Targets(std::vector<ClickTarget>* out) {
  out->clear(); const Atom c = vm_.Intern("click"), d = vm_.Intern("mouseDown"), u = vm_.Intern("mouseUp"); struct W { Node* n; Xf pm; }; std::vector<W> q{{stage_, Xf{1.f / 20, 0, 0, 1.f / 20, 0, 0}}};
  while (!q.empty()) {
    W w = q.back(); q.pop_back(); if (!w.n->visible) continue;
    if (!w.n->isStage && (w.n->Has(c) || w.n->Has(d) || w.n->Has(u))) {
      ClickTarget t; t.node = w.n;
      if (Bounds(w.n, w.pm, t.box, true)) {
        float x0 = std::max(0.f, t.box[0]), y0 = std::max(0.f, t.box[1]), x1 = std::min(stageW_, t.box[2]), y1 = std::min(stageH_, t.box[3]); bool ok = false;
        static const std::vector<int> order = [] { std::vector<int> o(81); for (int i = 0; i < 81; ++i) o[size_t(i)] = i; auto r = [](int i) { return (i % 9 - 4) * (i % 9 - 4) + (i / 9 - 4) * (i / 9 - 4); }; std::stable_sort(o.begin(), o.end(), [&](int p, int q) { return r(p) < r(q); }); return o; }();
        if (x1 > x0 && y1 > y0) for (int i : order) {  // the reachable sample closest to the centre
          const float x = x0 + (x1 - x0) * (float(i % 9) + 0.5f) / 9, y = y0 + (y1 - y0) * (float(i / 9) + 0.5f) / 9; if (Clickable(x, y) == w.n) { t.x = x; t.y = y; ok = true; break; }
        }
        if (ok) out->push_back(t);
      }
    }
    for (Node* k : w.n->kids) q.push_back({k, w.pm * X(w.n->m)});
  }
}

// ---------------------------------------------------------------- frame
void Player::Tick() {
  ++tick_; const double dt = 1.0 / fps_; time_ += dt;
  if (tick_ % 12 == 0 && !langs_.empty()) {  // the title screen has its own switch for subtitles
    const Value m = Launcher(); if (m.IsObj()) { const std::string s = vm_.ToStr(vm_.Get(m, "subs")); if ((s == "none" && subsOn_) || (s == "english" && !subsOn_)) { subsOn_ = !subsOn_; for (auto& l : libs_) UseArt(l.get()); } }
  }
  if (!loads_.empty()) {  // one SWF per frame
    Node* n = loads_.back(); loads_.pop_back();  // last request first: Main adds a title screen per COMPLETE once FtC and CtM are in
     std::string err, url = vm_.ToStr(n->content); n->content = Value::Null();
    size_t a = url.find_last_of("/\\:"); std::string f = a == std::string::npos ? url : url.substr(a + 1); if (f.size() > 4) f.resize(f.size() - 4);
    Lib* l = LoadLib(f, &err); bool ok = false; Value c = l ? vm_.FindDefByName(l->symbols[0], &ok) : Value();
    if (ok && c.IsObj()) { Node* r = static_cast<Node*>(vm_.Alloc(static_cast<Class*>(c.o))); Bind(r, l, 0xFFFF); Attach(n, r, -1); ConstructNode(r); n->content = Value::O(r); Dispatch(static_cast<Disp*>(n->loaderInfo.o), "complete", cEvent_, {}, false); }
    else { vm_.Report("loader"); if (cfg_.log) cfg_.log("load failed: " + f + " " + err); Dispatch(static_cast<Disp*>(n->loaderInfo.o), "ioError", cEvent_, {}, false); }
  }
  { std::vector<Obj*> ts = timers_; for (Obj* t : ts) { Value& due = *t->dyn.Find(Props::Key(vm_.Intern("$due"))); const double per = std::max(1.0, vm_.ToNum(vm_.Get(Value::O(t), "delay"))) / 1000;
      for (int k = 0; k < 4 && std::find(timers_.begin(), timers_.end(), t) != timers_.end() && vm_.ToNum(due) <= time_ + 1e-9; ++k) { due = Value::Num(vm_.ToNum(due) + per); Dispatch(static_cast<Disp*>(t), "timer", cTimerEv_, {}, false); } } }
  for (size_t i = 0; i < voices_.size(); ++i) { Voice& v = voices_[i]; if (!v.active) continue; const double one = std::max(0.0, v.length - v.offset); if (time_ - v.start < one * v.loops) continue; Obj* ch = v.chan; if (audio_ && v.handle >= 0) audio_->Stop(v.handle); if (v.node) v.node->stream = -1; v.active = false; v.chan = nullptr; v.node = nullptr; if (ch) Dispatch(static_cast<Disp*>(ch), "soundComplete", cEvent_, {}, false); }
  std::vector<Node*> fresh; Advance(stage_, &fresh); ConstructAll(fresh);
  if (Wants("frameConstructed")) { std::vector<Node*> q{stage_}; while (!q.empty()) { Node* n = q.back(); q.pop_back(); q.insert(q.end(), n->kids.begin(), n->kids.end()); if (n->Has(vm_.Intern("frameConstructed"))) Dispatch(n, "frameConstructed", cEvent_, {}, false); } }
  RunScripts(stage_, 0); SyncStreams(); UpdateHover();
  if (cfg_.loader) { std::unordered_set<uint32_t> seen; cfg_.loader->Take(); Prefetch(stage_, &seen); }
  if (tick_ % 48 == 0 && vm_.liveCells() > liveAfterGc_ + 20000) Collect();
}

void Player::Collect() {
  if (hover_ && !OnStage(hover_)) hover_ = nullptr;
  vm_.Collect(); liveAfterGc_ = vm_.liveCells();
  std::unordered_set<const SpriteDef*> used; std::vector<Node*> q;  // sprites used by anything alive that scripts can still show
  vm_.EachCell([&](Cell* c) { if (c->isObj && static_cast<Obj*>(c)->kind == K::Node) if (Node* n = static_cast<Node*>(c); n->def) used.insert(n->def); });
  for (auto& l : libs_) l->tl.Trim([&](const SpriteDef* d) { return used.count(d) != 0; });
}
// Shapes the running clips are about to show, a second before they do.
static constexpr int kAhead = 24, kAheadInside = 12;
void Player::WantChar(Lib* l, uint16_t ch, uint16_t ratio, std::unordered_set<uint32_t>* seen, int depth, bool pin) {  // pin: every frame, kept for good
  const CharType t = l->tl.TypeOf(ch); auto want = [&](uint16_t id) { if (pin) l->shapes.Pin(id); else l->shapes.Prefetch(id); };
  if (t == kCharMorph) { if (const uint16_t id = l->shapes.MorphShape(ch, ratio)) want(id); return; }
  if (t == kCharShape || t == kCharText || t == kCharBitmap) { if (l->alt && l->alt->Has(ch)) { if (pin) l->alt->Pin(ch); else l->alt->Prefetch(ch); } else want(ch); return; }
  size_t li = 0; while (li < libs_.size() && libs_[li].get() != l) ++li;
  if (depth > 12 || !seen->insert(ch | uint32_t(li) << 16).second) return;
  if (t == kCharButton) { auto b = l->buttons.find(ch); if (b != l->buttons.end()) for (auto& r : b->second.recs) WantChar(l, r.ch, 0, seen, depth + 1, pin); return; }
  const SpriteDef* d = t == kCharSprite ? l->tl.Sprite(ch) : nullptr; if (!d) return;
  for (const Cmd& c : d->cmds) { if (c.frame > kAheadInside && !(pin && depth == 0)) break; if (c.op == 1 && (c.p.flags & 1)) WantChar(l, c.p.ch, c.p.ratio, seen, depth + 1, pin); }
}
void Player::Prefetch(Node* n, std::unordered_set<uint32_t>* seen) {
  if (n->def && n->lib && n->playing && n->def->frames > 1) {
    if (n->frame < n->aheadFrom || n->frame > n->ahead) n->ahead = n->frame;
    n->aheadFrom = n->frame; const int to = std::min<int>(n->frame + kAhead, n->def->frames);
    if (n->ahead < to) {
      for (uint32_t k = n->def->frameStart[size_t(n->ahead) + 1]; k < n->def->frameStart[size_t(to) + 1]; ++k) {
        const Cmd& c = n->def->cmds[k]; if (c.op != 1) continue;
        if (c.p.flags & 1) WantChar(n->lib, c.p.ch, c.p.ratio, seen, 0);
        else if (c.p.flags & 16) { Node* m = AtDepth(n, c.p.depth); if (m && m->type == kCharMorph) WantChar(n->lib, m->ch, c.p.ratio, seen, 0); }
      }
      n->ahead = uint16_t(to);
    }
  }
  for (Node* k : n->kids) Prefetch(k, seen);
}
void Player::Preload(const std::vector<DrawCmd>& list) {
  std::vector<std::pair<ShapePack*, std::vector<uint16_t>>> by;
  for (const DrawCmd& c : list) if (c.op == DrawCmd::Shape && c.pack) { size_t i = 0; while (i < by.size() && by[i].first != c.pack) ++i; if (i == by.size()) by.push_back({c.pack, {}}); by[i].second.push_back(c.id); }
  for (auto& b : by) b.first->Preload(b.second);
}
Player::Voice* Player::Lead() {  // the outermost stream: it started first
  Voice* m = nullptr; for (Voice& v : voices_) if (v.active && v.node && v.handle >= 0 && (!m || v.start < m->start)) m = &v; return m;
}
bool Player::StreamDrift(double* sec, double* heard) {
  const Voice* m = audio_ ? Lead() : nullptr; const double at = m ? audio_->Position(m->handle) : -1; if (at < 0) return false;
  *sec = m->base + at - (time_ - m->start); if (heard) *heard = m->base + at; return true;
}
void Player::RestartStream() {
  Voice* m = audio_ ? Lead() : nullptr; if (!m) return;
  audio_->Stop(m->handle); m->base = time_ - m->start; m->handle = audio_->Play(m->path, m->offset + m->base, 1, m->volume);
}
void Player::Trim(size_t b) { for (auto& l : libs_) { l->shapes.Trim(b); for (auto& a : l->art) if (a.second) a.second->Trim(b / 8); } }

std::string Player::Describe(const Node* n) const {
  std::string s; for (; n && !n->isStage; n = n->parent) { std::string e = n->cls ? n->cls->name : "?"; if (!n->name.empty()) e += "(" + n->name + ")"; if (n->def && n->def->frames > 1) e += "@" + std::to_string(n->frame); s = s.empty() ? e : e + "/" + s; }
  return s;
}

bool Player::Bounds(const Node* n, const Xf& pm, float out[4], bool ha) {
  const Xf m = pm * X(n->m); float b[4]; bool any = false;
  auto add = [&](const float* q) { for (int c = 0; c < 4; ++c) { float x = (c & 1) ? q[2] : q[0], y = (c & 2) ? q[3] : q[1], u = m.a * x + m.c * y + m.tx, v = m.b * x + m.d * y + m.ty; if (!any) { out[0] = out[2] = u; out[1] = out[3] = v; any = true; } out[0] = std::min(out[0], u); out[1] = std::min(out[1], v); out[2] = std::max(out[2], u); out[3] = std::max(out[3], v); } };
  if (n->type == kCharEdit) { if (n->tx) add(n->tx->fmt.box); return any; }
  if (n->type != kCharSprite && n->type != kCharButton) { if (n->lib && (n->type == kCharMorph ? n->lib->shapes.BoundsOf(n->lib->shapes.MorphShape(n->ch, n->ratio), b) : n->lib->For(n->ch).BoundsOf(n->ch, b)) && b[2] > b[0]) add(b); return any; }
  for (const Node* k : ha && n->btn ? n->hit : n->kids) { if (!k->visible) continue; float q[4]; if (!Bounds(k, m, q, ha)) continue; if (!any) { std::memcpy(out, q, sizeof q); any = true; } else { out[0] = std::min(out[0], q[0]); out[1] = std::min(out[1], q[1]); out[2] = std::max(out[2], q[2]); out[3] = std::max(out[3], q[3]); } }
  return any;
}

// ---------------------------------------------------------------- draw list
void Player::EmitKids(Node* n, const Xf& m, const float cx[8], std::vector<DrawCmd>* out) {
  for (size_t i = 0; i < n->kids.size(); ++i) {
    Node* k = n->kids[i];
    if (!k->clip) { Emit(k, m, cx, out); continue; }
    size_t j = i + 1; while (j < n->kids.size() && n->kids[j]->depth && n->kids[j]->depth <= k->clip) ++j;
    if (j > i + 1) {
      static const float id[8] = {1, 1, 1, 1, 0, 0, 0, 0}; DrawCmd c; c.op = DrawCmd::MaskBegin; out->push_back(c); const bool v = k->visible; k->visible = true; Emit(k, m, id, out); k->visible = v; c.op = DrawCmd::MaskContent; out->push_back(c);
      for (size_t q = i + 1; q < j; ++q) if (!n->kids[q]->clip) Emit(n->kids[q], m, cx, out);
      c.op = DrawCmd::MaskEnd; out->push_back(c);
    }
    i = j - 1;
  }
}

void Player::Emit(Node* n, const Xf& pm, const float pcx[8], std::vector<DrawCmd>* out) {
  if (!n->visible) return;
  const Xf m = pm * X(n->m); float cx[8]; for (int k = 0; k < 4; ++k) { cx[k] = pcx[k] * n->cx[k]; cx[4 + k] = pcx[k] * n->cx[4 + k] + pcx[4 + k]; }
  if (cx[3] <= 0 && cx[7] <= 0) return;
  size_t layer = SIZE_MAX;
  if (!n->filters.empty()) {
    DrawCmd c; c.op = DrawCmd::LayerBegin; if (!Bounds(n, pm, c.box)) return;
    float spill = 2; const float z = drawScale_;
    for (auto& f : n->filters) { if (f.type == 1 && f.v.size() >= 2) spill += std::max(f.v[0], f.v[1]) * z * 1.5f; else if ((f.type == 0 || f.type == 2) && f.v.size() >= 8) spill += (std::max(f.v[4], f.v[5]) * 1.5f + (f.type == 0 ? std::fabs(f.v[7]) : 0)) * z; }
    c.box[0] -= spill; c.box[1] -= spill; c.box[2] += spill; c.box[3] += spill; layer = out->size(); out->push_back(c);
  }
  if (n->type == kCharEdit) EmitText(n, m, cx, out);
  else if (n->type == kCharSprite || n->type == kCharButton) EmitKids(n, m, cx, out);
  else if (n->lib) { DrawCmd c; const bool morph = n->type == kCharMorph; c.pack = morph ? &n->lib->shapes : &n->lib->For(n->ch); c.id = morph ? c.pack->MorphShape(n->ch, n->ratio) : n->ch; c.m = m; std::memcpy(c.cx, cx, sizeof cx); if (c.id) out->push_back(c); }
  if (layer != SIZE_MAX) { DrawCmd c = (*out)[layer]; if (out->size() == layer + 1) out->pop_back(); else { c.op = DrawCmd::LayerEnd; c.filters = &n->filters; out->push_back(c); } }
}

void Player::EmitText(Node* n, const Xf& m, const float cx[8], std::vector<DrawCmd>* out) {
  if (!n->tx) return;
  const TextState& t = *n->tx; const EditDef& f = t.fmt; const Font* own = nullptr; if (n->lib && !t.device) { auto it = n->lib->fonts.find(f.font); if (it != n->lib->fonts.end()) own = &it->second; }
  const bool bold = t.bold || (own && own->bold); const Font* fb = nullptr; for (auto& e : common_->fonts) if (!fb || e.second.bold == bold) fb = &e.second;
  if (!fb) return;
  auto glyph = [&](uint32_t c, const Font** fo) -> const FontGlyph* { if (own) { auto g = own->glyphs.find(c); if (g != own->glyphs.end()) { *fo = own; return &g->second; } } auto g = fb->glyphs.find(c); if (g != fb->glyphs.end()) { *fo = fb; return &g->second; } for (Lib* l : {lang_ < langFonts_.size() ? langFonts_[lang_].get() : nullptr, menuFont_.get()}) if (l) for (auto& e : l->fonts) { auto q = e.second.glyphs.find(c); if (q != e.second.glyphs.end()) { *fo = &e.second; return &q->second; } } return nullptr; };
  const Font* mf = own && !own->glyphs.empty() ? own : fb; const float asc = mf->ascent / mf->em * f.height, lineH = (mf->ascent + mf->descent) / mf->em * f.height + f.leading; const float x0 = f.box[0] + 40 + f.leftM, w = f.box[2] - f.box[0] - 80 - f.leftM - f.rightM;
  struct G { const Font* f; const FontGlyph* g; float x; bool space, cut; };  // cut: a line may end right after it
  // Chinese runs without spaces and breaks between any two characters, but no line starts with closing punctuation. Korean breaks at spaces.
  auto han = [](uint32_t c) { return (c >= 0x2E80 && c < 0xA000) || (c >= 0xF900 && c < 0xFB00) || (c >= 0xFF00 && c < 0xFFF0); };
  auto closes = [](uint32_t c) { for (uint32_t k : {0x3001u, 0x3002u, 0x300Bu, 0x300Du, 0x300Fu, 0x3011u, 0xFF01u, 0xFF09u, 0xFF0Cu, 0xFF0Eu, 0xFF1Au, 0xFF1Bu, 0xFF1Fu, 0x2026u, uint32_t('!'), uint32_t('?'), uint32_t('.'), uint32_t(','), uint32_t(')'), uint32_t(']')}) if (c == k) return true; return false; };
  uint32_t prev = 0; std::vector<std::vector<G>> lines(1); std::vector<float> widths(1, 0.f); float x = 0;
  for (size_t i = 0; i < t.text.size();) {
    uint32_t c = NextCp(t.text, &i); if (c == '\n' || c == '\r') { if (c == '\r' && i < t.text.size() && t.text[i] == '\n') ++i; lines.emplace_back(); widths.push_back(0); x = 0; continue; }
    const Font* gf = nullptr; const FontGlyph* g = glyph(c, &gf); if (!g) continue;
    const float adv = g->advance / gf->em * f.height + f.spacing * 20;
    if (!lines.back().empty() && (han(c) || han(prev)) && !closes(c)) lines.back().back().cut = true;
    prev = c;
    if ((f.flags & 1) && x + adv > w + 1 && c != ' ' && !lines.back().empty()) {  // back to the last place a line may end; a word or number wider than the field stays whole
      auto& L = lines.back(); size_t b = L.size(); while (b > 0 && !L[b - 1].space && !L[b - 1].cut) --b;
      if (!b && t.device) b = L.size();  // subtitles: a scream longer than the line may be cut anywhere
      if (b > 0) {
        std::vector<G> tail(L.begin() + std::ptrdiff_t(b), L.end()); L.resize(b); const float base = tail.empty() ? x : tail[0].x; for (auto& q : tail) q.x -= base;
        while (!L.empty() && L.back().space) L.pop_back();
        widths.back() = L.empty() ? 0 : L.back().x + L.back().g->advance / L.back().f->em * f.height + f.spacing * 20;
        x -= base; lines.push_back(std::move(tail)); widths.push_back(x);
      }
    }
    lines.back().push_back({gf, g, x, c == ' ', false}); x += adv; widths.back() = x;
  }
  const float lift = t.device && f.box[3] > 0 ? std::max(0.0f, float(lines.size()) * lineH + 40 - (f.box[3] - f.box[1])) : 0;  // a fourth subtitle line would fall off the screen: move all of them up
  for (size_t l = 0; l < lines.size(); ++l) {
    const float off = f.align == 1 ? w - widths[l] : f.align == 2 ? (w - widths[l]) / 2 : 0, y = f.box[1] + 40 + asc + float(l) * lineH - lift;
    for (auto& g : lines[l]) { DrawCmd c; c.pack = g.f->pack; c.id = g.g->shape; const float s = f.height / g.f->em; c.m = m * Xf{s, 0, 0, s, x0 + off + g.x, y}; for (int k = 0; k < 4; ++k) { c.cx[k] = f.rgba[k] / 255.f * cx[k]; c.cx[4 + k] = cx[4 + k]; } if (!g.space) out->push_back(c); }
  }
}

void Player::BuildDrawList(float scale, std::vector<DrawCmd>* out) {
  out->clear(); drawScale_ = scale; const float id[8] = {1, 1, 1, 1, 0, 0, 0, 0}; EmitKids(stage_, Xf{scale / 20, 0, 0, scale / 20, 0, 0}, id, out);
}
}  // namespace hs
