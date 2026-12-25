#include <cstdlib>

#include "platform.h"

namespace hs {

InputFrame InputMapper::Update(const PadState& p, double dt) {
  InputFrame f;
  uint16_t edge = static_cast<uint16_t>(p.buttons & ~prev_);
  prev_ = p.buttons;
  f.confirm = edge & pad::A;
  f.back = edge & pad::B;
  f.pause = edge & pad::Start;
  f.altX = edge & pad::X;
  f.altY = edge & pad::Y;

  uint16_t dir = p.buttons & (pad::Up | pad::Down | pad::Left | pad::Right);
  if (p.ly > pad::kLeftThumbDeadzone) dir |= pad::Up;
  if (p.ly < -pad::kLeftThumbDeadzone) dir |= pad::Down;
  if (p.lx < -pad::kLeftThumbDeadzone) dir |= pad::Left;
  if (p.lx > pad::kLeftThumbDeadzone) dir |= pad::Right;

  uint16_t fire = 0;
  if (dir && dir != dir_) { fire = dir; repeat_ = 0.35; }  // new direction: immediate, then initial delay
  else if (dir) {
    repeat_ -= dt;
    if (repeat_ <= 0) { fire = dir; repeat_ = 0.12; }
  }
  dir_ = dir;
  f.up = fire & pad::Up; f.down = fire & pad::Down; f.left = fire & pad::Left; f.right = fire & pad::Right;
  return f;
}

}  // namespace hs
