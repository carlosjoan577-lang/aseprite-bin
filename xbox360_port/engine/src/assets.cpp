#include "assets.h"

#define STB_IMAGE_IMPLEMENTATION
#define STBI_ONLY_PNG
#define STBI_NO_STDIO
#include "stb/stb_image.h"

namespace hs {

bool DecodePng(const std::vector<uint8_t>& bytes, Image* out) {
  int w = 0, h = 0, n = 0;
  unsigned char* px = stbi_load_from_memory(bytes.data(), static_cast<int>(bytes.size()), &w, &h, &n, 4);
  if (!px) return false;
  out->w = w; out->h = h;
  out->rgba.assign(px, px + size_t(w) * h * 4);
  stbi_image_free(px);
  return true;
}

bool Unpack(const uint8_t* d, size_t n, size_t size, std::vector<uint8_t>* out) {
  out->resize(size);
  return stbi_zlib_decode_noheader_buffer(reinterpret_cast<char*>(out->data()), int(size), reinterpret_cast<const char*>(d), int(n)) == int(size);
}

}  // namespace hs
