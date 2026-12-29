#pragma once
#include <cstdint>
#include <vector>

#include "sim.h"

namespace draw {

// Linear software target in Xenos framebuffer word order (B<<24 | G<<16 | R<<8).
struct Target {
    int w, h;
    std::vector<uint32_t> px;
};

void frame(Target& t, const sim::Game& g, const pack::Pack& p);

}  // namespace draw
