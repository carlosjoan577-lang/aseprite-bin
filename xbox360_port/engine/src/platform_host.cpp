#include "platform_host.h"

#include <algorithm>
#include <cstdio>
#include <filesystem>
#include <fstream>

#define STB_IMAGE_WRITE_IMPLEMENTATION
#define STBI_WRITE_NO_STDIO
#include "stb/stb_image_write.h"

namespace fs = std::filesystem;

namespace hs {

TexId SoftRenderer::CreateTexture(const Image& img) {
  if (img.w <= 0 || img.h <= 0 || img.rgba.size() != size_t(img.w) * img.h * 4) return kNoTex;
  Image p;
  p.w = int(NextPow2(img.w)); p.h = int(NextPow2(img.h));
  p.rgba.assign(size_t(p.w) * p.h * 4, 0);
  for (int y = 0; y < img.h; ++y)
    std::copy_n(img.rgba.data() + size_t(y) * img.w * 4, size_t(img.w) * 4, p.rgba.data() + size_t(y) * p.w * 4);
  TexId id = next_++;
  tex_[id] = std::move(p);
  return id;
}

void SoftRenderer::Begin(uint32_t c) {
  uint8_t px[4] = {uint8_t(c >> 24), uint8_t(c >> 16), uint8_t(c >> 8), 255};
  for (size_t i = 0; i < fb_.rgba.size(); i += 4) std::copy_n(px, 4, &fb_.rgba[i]);
}

static inline void Blend(uint8_t* d, int r, int g, int b, int a) {
  d[0] = uint8_t((r * a + d[0] * (255 - a)) / 255);
  d[1] = uint8_t((g * a + d[1] * (255 - a)) / 255);
  d[2] = uint8_t((b * a + d[2] * (255 - a)) / 255);
}

void SoftRenderer::FillRect(Rect r, uint32_t c) {
  int x0 = std::max(r.x, 0), y0 = std::max(r.y, 0), x1 = std::min(r.x + r.w, w_), y1 = std::min(r.y + r.h, h_);
  int a = c & 255;
  for (int y = y0; y < y1; ++y)
    for (int x = x0; x < x1; ++x) Blend(&fb_.rgba[(size_t(y) * w_ + x) * 4], (c >> 24) & 255, (c >> 16) & 255, (c >> 8) & 255, a);
}

void SoftRenderer::DrawTexture(TexId id, Rect dst, Rect src, uint32_t tint) {
  auto it = tex_.find(id);
  if (it == tex_.end() || dst.w <= 0 || dst.h <= 0 || src.w <= 0 || src.h <= 0) return;
  const Image& t = it->second;
  int tr = (tint >> 24) & 255, tg = (tint >> 16) & 255, tb = (tint >> 8) & 255, ta = tint & 255;
  for (int y = 0; y < dst.h; ++y) {
    int dy = dst.y + y;
    if (dy < 0 || dy >= h_) continue;
    int sy = src.y + y * src.h / dst.h;
    if (sy < 0 || sy >= t.h) continue;
    for (int x = 0; x < dst.w; ++x) {
      int dx = dst.x + x;
      if (dx < 0 || dx >= w_) continue;
      int sx = src.x + x * src.w / dst.w;
      if (sx < 0 || sx >= t.w) continue;
      const uint8_t* s = &t.rgba[(size_t(sy) * t.w + sx) * 4];
      int a = s[3] * ta / 255;
      if (!a) continue;
      Blend(&fb_.rgba[(size_t(dy) * w_ + dx) * 4], s[0] * tr / 255, s[1] * tg / 255, s[2] * tb / 255, a);
    }
  }
}

bool SoftRenderer::SavePng(const std::string& path) const {
  std::vector<uint8_t> out;
  auto cb = [](void* ctx, void* data, int n) {
    auto* v = static_cast<std::vector<uint8_t>*>(ctx);
    v->insert(v->end(), static_cast<uint8_t*>(data), static_cast<uint8_t*>(data) + n);
  };
  if (!stbi_write_png_to_func(cb, &out, w_, h_, 4, fb_.rgba.data(), w_ * 4)) return false;
  std::ofstream f(path, std::ios::binary);
  f.write(reinterpret_cast<const char*>(out.data()), std::streamsize(out.size()));
  return bool(f);
}

bool HostFs::ReadAll(const std::string& p, std::vector<uint8_t>* out) {
  std::ifstream f(p, std::ios::binary | std::ios::ate);
  if (!f) return false;
  std::streamsize n = f.tellg();
  if (n < 0) return false;
  out->resize(size_t(n));
  f.seekg(0);
  return bool(f.read(reinterpret_cast<char*>(out->data()), n)) || n == 0;
}

bool HostFs::ReadRange(const std::string& p, uint64_t off, size_t len, std::vector<uint8_t>* out) {
  std::ifstream f(p, std::ios::binary);
  if (!f) return false;
  out->resize(len);
  f.seekg(std::streamoff(off));
  return len == 0 || bool(f.read(reinterpret_cast<char*>(out->data()), std::streamsize(len)));
}

bool HostFs::WriteAtomic(const std::string& p, const std::vector<uint8_t>& d) {
  std::error_code ec;
  fs::create_directories(fs::path(p).parent_path(), ec);
  std::string tmp = p + ".temp";
  {
    std::ofstream f(tmp, std::ios::binary | std::ios::trunc);
    if (!f) return false;
    f.write(reinterpret_cast<const char*>(d.data()), std::streamsize(d.size()));
    if (!f) return false;
  }
  fs::rename(tmp, p, ec);
  return !ec;
}

bool HostFs::Exists(const std::string& p) { std::error_code ec; return fs::exists(p, ec); }

bool HostFs::Remove(const std::string& p) { std::error_code ec; return fs::remove(p, ec); }

std::vector<std::string> HostFs::List(const std::string& d) {
  std::vector<std::string> v;
  std::error_code ec;
  for (auto& e : fs::directory_iterator(d, ec)) v.push_back(e.path().filename().string());
  return v;
}

std::string HostFs::Join(const std::string& a, const std::string& b) { return (fs::path(a) / b).string(); }

}  // namespace hs
