// assets.h - PNG decoding (bitmap fills).
#pragma once
#include <cstdint>
#include <vector>

#include "platform.h"

namespace hs {
// Decodes a PNG (stb_image) into straight-alpha RGBA. false on failure.
bool DecodePng(const std::vector<uint8_t>& bytes, Image* out);
// Raw deflate into exactly `size` bytes. false if it is damaged or of another length.
bool Unpack(const uint8_t* d, size_t n, size_t size, std::vector<uint8_t>* out);
}  // namespace hs
