// frontend.h - gamepad front-end shared by the desktop test program and the console: the games keep their own mouse interface,
// the pad drives the pointer. The object under the pointer shows it with the game's own "over" art; there is no choice list.
//   left stick   moves the pointer                 D-pad  jumps to the next clickable object in that direction
//   A            mouse button                      B      Skip button if the scene has one, else its back/close button
//   X            right mouse button                Y      the F key ("pay respects" on a fail screen)
//   Start        freeze / resume                   LB RB  previous / next subtitle language
#pragma once
#include <memory>
#include <string>
#include <vector>

#include "flashplayer.h"

namespace hs {

class Frontend {
 public:
  Frontend(IFileSystem& fs, IAudio* audio, PlayerConfig cfg);
  bool Boot(std::string* err);
  // Advances by dt seconds; true if the picture changed and should be drawn.
  bool Update(const PadState& pad, double dt);
  void Draw(float scale, std::vector<DrawCmd>* out);
  bool exited() const { return p_.exited(); }
  bool paused() const { return paused_; }
  Player& player() { return p_; }
  float cursorX() const { return x_; }
  float cursorY() const { return y_; }

 private:
  void Jump(int dx, int dy);
  void Back();
  void Point(float x, float y);
  Player p_;
  IFileSystem& fs_;
  IAudio* audio_;
  std::string root_;
  ShapePack art_;               // pointer shapes: 1 arrow, 2 hand, 3 unit rectangle, 4 pause bars
  bool haveArt_ = false, paused_ = false, shown_ = false;
  PadState last_;
  InputMapper map_;
  float x_ = 640, y_ = 360, speed_ = 0;
  double label_ = 0;            // seconds the language name stays up
  double acc_ = 0, idle_ = 0, held_ = 0, heard_ = 0;
  std::vector<ClickTarget> t_;
};

}  // namespace hs
