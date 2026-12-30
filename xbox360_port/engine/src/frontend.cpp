#include "frontend.h"

#include <algorithm>
#include <cmath>
#include <cstdlib>

namespace hs {
namespace {
constexpr int kMaxCatchUp = 4;      // ticks run in one update; the rest waits for the next one
constexpr double kMaxOwed = 0.5;    // seconds of ticks owed before time is dropped
constexpr double kMaxHold = 1.0;    // seconds the picture waits for a sound that does not come
constexpr double kHideAfter = 4.0;  // seconds without pointer use before it fades out of the picture

bool Contains(const std::string& s, const char* sub) {  // case-insensitive, sub in lower case
  std::string l = s; for (char& c : l) if (c >= 'A' && c <= 'Z') c = char(c + 32);
  return l.find(sub) != std::string::npos;
}
}  // namespace

Frontend::Frontend(IFileSystem& fs, IAudio* audio, PlayerConfig cfg) : p_(fs, audio, cfg), fs_(fs), audio_(audio), root_(cfg.root) {}

bool Frontend::Boot(std::string* err) {
  if (!p_.Boot(err)) return false;
  std::string e; haveArt_ = art_.OpenFile(fs_, fs_.Join(fs_.Join(root_, "common"), "pointer.hvg"), &e);
  return true;
}

void Frontend::Point(float x, float y) {
  x_ = std::clamp(x, 0.f, p_.stageW() - 1); y_ = std::clamp(y, 0.f, p_.stageH() - 1); shown_ = true; idle_ = 0; p_.MouseMove(x_, y_);
}

void Frontend::Jump(int dx, int dy) {
  p_.Targets(&t_); if (t_.empty()) return;
  const Node* cur = p_.Clickable(x_, y_); const ClickTarget* best = nullptr; float bestCost = 1e30f;
  for (const ClickTarget& t : t_) {
    if (t.node == cur) continue;
    const float ex = t.x - x_, ey = t.y - y_, along = ex * float(dx) + ey * float(dy), side = std::fabs(ex * float(dy)) + std::fabs(ey * float(dx));
    if (along <= 4 || side > along * 2.5f) continue;  // a cone around the direction; every object is inside one of an axis's two
    const float cost = along + side * 2.2f; if (cost < bestCost) { bestCost = cost; best = &t; }
  }
  if (!best && !cur) for (const ClickTarget& t : t_) { const float d = std::hypot(t.x - x_, t.y - y_); if (d < bestCost) { bestCost = d; best = &t; } }  // nothing that way and nothing selected: nearest object
  if (best) Point(best->x, best->y);
}

void Frontend::Back() {
  p_.Targets(&t_);
  for (const char* n : {"skip", "return", "close", "gobutt", "backbut", "back"}) for (const ClickTarget& t : t_) {
    std::string d = p_.Describe(t.node); d = d.substr(d.rfind('/') == std::string::npos ? 0 : d.rfind('/') + 1);
    if (Contains(d, n)) { Point(t.x, t.y); p_.MouseDown(); p_.MouseUp(); return; }
  }
}

void Frontend::OpenMenu(bool start) {
  const size_t n = p_.languages().size(); if (!n || menu_) return;
  if (last_.buttons & pad::A) p_.MouseUp(); if (last_.buttons & pad::X) p_.MouseUp(true);
  menu_ = true; start_ = start; label_ = 0; menuMap_ = InputMapper(); row_ = p_.SubtitlesOn() || !p_.languageChosen() ? p_.language() : n; if (audio_) audio_->SetPaused(true);
}

void Frontend::CloseMenu(uint16_t held) { menu_ = false; eat_ = held; if (audio_) audio_->SetPaused(paused_); }

bool Frontend::UpdateMenu(const PadState& pad, double dt, uint16_t edge) {
  acc_ = 0; const size_t n = p_.languages().size(); const InputFrame f = menuMap_.Update(pad, dt);  // two columns, and "no subtitles" (n) below both
  if (f.up) row_ = row_ == n ? n - 1 - (n - 1) % 2 : row_ < 2 ? n : row_ - 2;
  else if (f.down) row_ = row_ == n ? 0 : row_ + 2 < n ? row_ + 2 : row_ / 2 < (n - 1) / 2 ? n - 1 : n;
  else if ((f.left || f.right) && row_ < n && (row_ ^ 1) < n) row_ ^= 1;
  if (edge & (pad::A | pad::Start)) {
    if (row_ == n) { if (p_.SubtitlesOn() || !p_.languageChosen()) p_.SetSubtitles(false); } else if (row_ != p_.language() || !p_.SubtitlesOn() || !p_.languageChosen()) p_.SetLanguage(row_);
    CloseMenu(pad.buttons); return !start_;  // the game has no picture before its first tick: the menu's stays until then
  }
  if (!start_ && (edge & (pad::B | pad::R3 | pad::L3))) { CloseMenu(pad.buttons); return true; }
  return true;  // drawn every frame: at the start nothing else has put a picture on the screen yet
}

bool Frontend::Update(const PadState& in, double dt) {
  if (audio_) audio_->Alive();
  eat_ &= in.buttons; PadState pad = in; pad.buttons = uint16_t(pad.buttons & ~eat_);
  dt = std::min(dt, IAudio::kStall);  // after a longer stall the sound held its place too
  const uint16_t edge = uint16_t(pad.buttons & ~last_.buttons), up = uint16_t(last_.buttons & ~pad.buttons); last_ = pad;
  if (menu_) return UpdateMenu(pad, dt, edge);
  if ((edge & (pad::R3 | pad::L3)) && !p_.languages().empty()) { OpenMenu(false); return true; }
  bool dirty = false;
  if (edge & pad::Start) { paused_ = !paused_; if (audio_) audio_->SetPaused(paused_); dirty = true; }
  if (paused_) { acc_ = 0; return dirty; }

  PadState d = pad; d.lx = d.ly = 0; const InputFrame f = map_.Update(d, dt);  // D-pad only, with repeat
  if (f.left) Jump(-1, 0); else if (f.right) Jump(1, 0); else if (f.up) Jump(0, -1); else if (f.down) Jump(0, 1);
  const float ax = pad.lx, ay = -float(pad.ly), len = std::hypot(ax, ay), dead = float(pad::kLeftThumbDeadzone);
  if (len > dead) {
    const float k = std::min((len - dead) / (32767.f - dead), 1.f); speed_ = std::min(speed_ + float(dt) * 2.5f, 1.f);  // short nudges stay slow
    const float v = k * k * (250.f + 950.f * speed_) * float(dt); Point(x_ + ax / len * v, y_ + ay / len * v); dirty = true;
  } else speed_ = 0;
  if (edge & pad::A) { Point(x_, y_); p_.MouseDown(); } if (up & pad::A) p_.MouseUp();
  if (edge & pad::X) p_.MouseDown(true); if (up & pad::X) p_.MouseUp(true);
  if (edge & pad::Y) p_.KeyDown('f');
  if (edge & pad::B) Back();
  if (const size_t n = p_.languages().size(); n && (edge & (pad::LB | pad::RB))) {  // subtitles off: the first press only turns them on
    p_.SetLanguage(!p_.SubtitlesOn() ? p_.language() : (p_.language() + ((edge & pad::RB) ? 1 : n - 1)) % n); label_ = 2;
  }
  if (label_ > 0) { label_ -= dt; dirty = true; }

  acc_ += dt; idle_ += dt; double drift = 0, heard = 0;
  if (p_.StreamDrift(&drift, &heard)) {  // the scene's own soundtrack is the clock, as in Flash: run up to twice as fast, or wait, until they meet
    drift -= acc_; const bool late = drift < -0.03;
    if (!late) held_ = 0; else held_ += dt;
    if (held_ >= kMaxHold && heard != heard_) { p_.RestartStream(); held_ = 0; }  // it is back, but the picture has gone on without it
    else if (std::fabs(drift) > 0.03 && held_ < kMaxHold) acc_ += std::clamp(drift, -dt, dt);
    heard_ = heard;
  } else held_ = 0;
  const double step = 1.0 / double(p_.frameRate()); int n = 0;
  while (acc_ >= step - 1e-6 && n < kMaxCatchUp) { p_.Tick(); acc_ -= step; ++n; dirty = true; }
  acc_ = std::min(acc_, kMaxOwed);
  return dirty || edge;
}

void Frontend::DrawMenu(float scale, std::vector<DrawCmd>* out) {  // laid out for 1280x720, clear of the 5 % a TV may hide
  const std::vector<Player::Language>& ls = p_.languages(); const size_t n = ls.size(); const Player::Language& w = ls[row_ < n ? row_ : p_.language()];  // its words are in the language pointed at
  struct Rgb { float r, g, b; }; constexpr Rgb kInk{.09f, .12f, .16f}, kCard{.87f, .92f, .93f}, kPick{1, .79f, .18f}, kSky{.40f, .68f, .95f}, kWhite{1, 1, 1};
  auto put = [&](ShapePack* pk, uint16_t id, float x, float y, float sx, float sy, Rgb c, float a) { DrawCmd d; d.pack = pk; d.id = id; d.m = {sx * scale, 0, 0, sy * scale, x * scale, y * scale}; d.cx[0] = c.r; d.cx[1] = c.g; d.cx[2] = c.b; d.cx[3] = a; out->push_back(d); };
  auto text = [&](const std::string& s, float x, float y, float size, Rgb c, bool bold, uint8_t align, float wrap = 0) { Player::LabelStyle t; t.align = align; t.bold = bold; t.rgb[0] = c.r; t.rgb[1] = c.g; t.rgb[2] = c.b; t.wrap = wrap; p_.DrawLabel(s, x, y, size, scale, 1, t, out); };
  Lib* art = p_.FindLib("Henry");
  if (start_) { out->clear(); if (art) put(&art->shapes, 32315, 0, 0, .05f, .05f, kWhite, 1); }  // the title screen's sky
  else { p_.BuildDrawList(scale, out); }
  put(&art_, 3, 0, 0, p_.stageW() / 1000, p_.stageH() / 1000, kWhite, start_ ? .25f : .8f);
  text(w.title.empty() ? w.name : w.title, 70, 50, 44, kWhite, true, 0);
  auto card = [&](uint16_t id, float x, float y, bool sel, bool used, const std::string& s) {
    put(&art_, uint16_t(id + 1), x, y, 1, 1, kInk, 1); put(&art_, id, x, y, 1, 1, sel ? kPick : kCard, 1); text(s, x + 24, y + 12, 28, kInk, sel, 0);
    if (used) put(&art_, 11, x + (id == 5 ? 350.f : 714.f) - 34, y + 31, 1, 1, kInk, 1);
  };
  constexpr size_t kRows = 5; const size_t rows = (n + 1) / 2, at = row_ < n ? row_ / 2 : rows - 1, first = at < kRows ? 0 : at - kRows + 1; const bool chosen = p_.languageChosen(), on = p_.SubtitlesOn();
  for (size_t i = first * 2; i < n && i / 2 < first + kRows; ++i) card(5, i % 2 ? 434 : 70, 132 + float(i / 2 - first) * 74, i == row_, on && i == p_.language(), ls[i].name);
  card(7, 70, 502, row_ == n, chosen && !on, w.off.empty() ? "-" : w.off);
  put(&art_, 10, 824, 132, 1, 1, kInk, 1); put(&art_, 9, 824, 132, 1, 1, kSky, 1);
  if (art) put(&art->shapes, 32316, 1017 - 95, 152, .033f, .033f, kWhite, 1);  // Henry thinking, from the title screen
  if (row_ < n && !w.sample.empty()) { put(&art_, 3, 834, 466, .366f, .088f, kWhite, .72f); text(w.sample, 1017, 480, 23, kWhite, false, 2, 350); }
  float x = 87; auto hint = [&](uint16_t icon, const char* key, Rgb c, const std::string& s) {
    put(&art_, icon, x, 610, 1, 1, c, 1); if (*key) text(key, x, 595, 23, kWhite, true, 2); text(s, x + 28, 594, 24, kWhite, false, 0); x += 250; };
  hint(13, "", kWhite, w.choose); hint(12, "A", {.22f, .62f, .20f}, w.ok); if (!start_) hint(12, "B", {.80f, .16f, .14f}, w.back);
  if (start_ && !w.hint.empty()) { put(&art_, 14, 87, 658, 1, 1, kWhite, 1); put(&art_, 15, 87, 658, 1, 1, kWhite, 1); text("R", 87, 650, 18, kInk, true, 2); text(w.hint, 115, 648, 20, kWhite, false, 0); }
}

void Frontend::Draw(float scale, std::vector<DrawCmd>* out) {
  if (menu_) { DrawMenu(scale, out); p_.Preload(*out); return; }
  p_.BuildDrawList(scale, out); p_.Preload(*out); if (!haveArt_) return;
  auto add = [&](uint16_t id, Xf m, float a) { DrawCmd c; c.pack = &art_; c.id = id; c.m = m; c.cx[3] = a; out->push_back(c); };
  if (paused_) { const float w = p_.stageW() * scale, h = p_.stageH() * scale; add(3, {w / 1000, 0, 0, h / 1000, 0, 0}, .55f); add(4, {scale, 0, 0, scale, w / 2, h / 2}, 1); return; }
  if (label_ > 0) {
    const float a = float(std::min(label_ * 3, 1.0)), w = 420, h = 64, x = p_.stageW() / 2, y = 40; add(3, {w * scale / 1000, 0, 0, h * scale / 1000, (x - w / 2) * scale, y * scale}, .7f * a);
    p_.DrawLabel(p_.languages()[p_.language()].name, x, y + 10, 34, scale, a, out);
  }
  if (!shown_ || p_.cursorHidden() || idle_ > kHideAfter) return;
  add(p_.Clickable(x_, y_) ? 2 : 1, {scale, 0, 0, scale, x_ * scale, y_ * scale}, 1);
}
}  // namespace hs
