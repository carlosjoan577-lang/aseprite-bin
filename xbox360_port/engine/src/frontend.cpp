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

bool Frontend::Update(const PadState& pad, double dt) {
  if (audio_) audio_->Alive();
  dt = std::min(dt, IAudio::kStall);  // after a longer stall the sound held its place too
  const uint16_t edge = uint16_t(pad.buttons & ~last_.buttons), up = uint16_t(last_.buttons & ~pad.buttons); last_ = pad;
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

void Frontend::Draw(float scale, std::vector<DrawCmd>* out) {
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
