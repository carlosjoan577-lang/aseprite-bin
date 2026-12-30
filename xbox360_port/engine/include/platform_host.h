// platform_host.h - desktop/headless back-end used for development, CI and golden-frame checks.
#pragma once
#include <string>
#include <unordered_map>
#include <vector>

#include "platform.h"

namespace hs {

class SoftRenderer : public IRenderer {
 public:
  SoftRenderer(int w, int h) : w_(w), h_(h), fb_{w, h, std::vector<uint8_t>(size_t(w) * h * 4)} {}
  int Width() const override { return w_; }
  int Height() const override { return h_; }
  TexId CreateTexture(const Image& img) override;
  void DestroyTexture(TexId id) override { tex_.erase(id); }
  void Begin(uint32_t clearRgba) override;
  void FillRect(Rect dst, uint32_t rgba) override;
  void DrawTexture(TexId id, Rect dst, Rect src, uint32_t tint) override;
  void End() override { ++presented_; }
  const Image& Framebuffer() const { return fb_; }
  bool SavePng(const std::string& path) const;
  size_t LiveTextures() const { return tex_.size(); }
  int presented() const { return presented_; }

 private:
  int w_, h_, presented_ = 0;
  Image fb_;
  TexId next_ = 1;
  std::unordered_map<TexId, Image> tex_;  // stored POT-padded like the console would
};

class NullAudio : public IAudio {
 public:
  int PlayStream(const std::string& path, bool, float) override { played.push_back(path); return int(played.size()); }
  void Stop(int) override {}
  void StopAll() override { ++stopAll; }
  std::vector<std::string> played;
  int stopAll = 0;
};

class HostFs : public IFileSystem {
 public:
  bool ReadAll(const std::string& path, std::vector<uint8_t>* out) override;
  bool ReadRange(const std::string& path, uint64_t off, size_t len, std::vector<uint8_t>* out) override;
  bool WriteAtomic(const std::string& path, const std::vector<uint8_t>& data) override;
  bool Exists(const std::string& path) override;
  bool Remove(const std::string& path) override;
  std::vector<std::string> List(const std::string& dir) override;
  std::string Join(const std::string& a, const std::string& b) override;
};

}  // namespace hs
