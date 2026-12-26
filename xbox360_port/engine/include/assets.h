// assets.h - PNG decoding (bitmap fills).
#pragma once
#include <cstdint>
#include <vector>

#include "platform.h"

namespace hs {
// Decodes a PNG (stb_image) into straight-alpha RGBA. false on failure.
bool DecodePng(const std::vector<uint8_t>& bytes, Image* out);
}  // namespace hs
