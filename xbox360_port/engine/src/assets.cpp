#include "assets.h"

#include <algorithm>
#include <cstdlib>
#include <cstring>

#define STB_IMAGE_IMPLEMENTATION
#define STBI_ONLY_PNG
#define STBI_NO_STDIO
#include "stb/stb_image.h"

#include "byteorder.h"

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

void FrameIndex::Scan(IFileSystem& fs, const std::string& root) {
  frames_.clear();
  for (const std::string& d : fs.List(root)) {
    char* e = nullptr;
    unsigned long sym = std::strtoul(d.c_str(), &e, 10);
    if (!e || *e) continue;
    auto& v = frames_[static_cast<uint32_t>(sym)];
    for (const std::string& f : fs.List(fs.Join(root, d))) {
      unsigned long n = std::strtoul(f.c_str(), &e, 10);
      if (e && std::strcmp(e, ".png") == 0 && n > 0) v.push_back(static_cast<uint32_t>(n));
    }
    std::sort(v.begin(), v.end());
    if (v.empty()) frames_.erase(static_cast<uint32_t>(sym));
  }
}

uint32_t FrameIndex::Resolve(uint32_t symbol, uint32_t wanted) const {
  if (src_ && src_->Has(symbol)) { uint32_t n = src_->FrameCount(symbol); return n ? std::min(std::max(wanted, 1u), n) : 0; }
  auto it = frames_.find(symbol);
  if (it == frames_.end()) return 0;
  auto& v = it->second;
  auto u = std::upper_bound(v.begin(), v.end(), wanted);
  if (u == v.begin()) return v.front();  // before the first baked frame: show the first one
  return *(u - 1);
}

TexId TextureCache::Get(uint32_t symbol, uint32_t frame, int* w, int* h) {
  uint64_t key = (uint64_t(symbol) << 32) | frame;
  auto it = map_.find(key);
  if (it != map_.end()) {
    order_.splice(order_.begin(), order_, it->second.lru);
    if (w) *w = it->second.w;
    if (h) *h = it->second.h;
    return it->second.tex;
  }
  std::vector<uint8_t> bytes;
  Image img;
  std::string p = fs_.Join(fs_.Join(root_, std::to_string(symbol)), std::to_string(frame) + ".png");
  if (src_ && src_->Has(symbol)) { if (!src_->Render(symbol, frame, &img)) return kNoTex; }
  else if (!fs_.ReadAll(p, &bytes) || !DecodePng(bytes, &img)) return kNoTex;
  size_t cost = size_t(NextPow2(img.w)) * NextPow2(img.h) * 4;
  while (!order_.empty() && used_ + cost > budget_) {  // evict least recently used
    uint64_t victim = order_.back();
    auto vi = map_.find(victim);
    r_.DestroyTexture(vi->second.tex);
    used_ -= vi->second.bytes;
    map_.erase(vi);
    order_.pop_back();
  }
  TexId t = r_.CreateTexture(img);
  if (t == kNoTex) return kNoTex;
  order_.push_front(key);
  map_[key] = {t, cost, img.w, img.h, order_.begin()};
  used_ += cost;
  if (w) *w = img.w;
  if (h) *h = img.h;
  return t;
}

void TextureCache::Clear() {
  for (auto& kv : map_) r_.DestroyTexture(kv.second.tex);
  map_.clear(); order_.clear(); used_ = 0;
}

bool BitmapFont::Load(IFileSystem& fs, IRenderer& r, const std::string& bmf, const std::string& atlas, std::string* err) {
  std::vector<uint8_t> b, a;
  Image img;
  if (!fs.ReadAll(bmf, &b) || b.size() < 12 || ReadBE32(b.data()) != 0x48464E31) { if (err) *err = "bad font metrics"; return false; }
  if (!fs.ReadAll(atlas, &a) || !DecodePng(a, &img)) { if (err) *err = "bad font atlas"; return false; }
  lineH_ = ReadBE16(b.data() + 8);
  uint16_t n = ReadBE16(b.data() + 10);
  if (b.size() < 12 + size_t(n) * 18) { if (err) *err = "truncated glyph table"; return false; }
  const uint8_t* p = b.data() + 12;
  for (uint16_t i = 0; i < n; ++i, p += 18) {
    Glyph g{ReadBE16(p + 4), ReadBE16(p + 6), ReadBE16(p + 8), ReadBE16(p + 10),
            static_cast<int16_t>(ReadBE16(p + 12)), static_cast<int16_t>(ReadBE16(p + 14)), ReadBE16(p + 16)};
    g_[ReadBE32(p)] = g;
  }
  atlas_ = r.CreateTexture(img);
  return atlas_ != kNoTex;
}

static uint32_t NextCp(const std::string& s, size_t& i) {  // minimal UTF-8 decoder, invalid -> '?'
  unsigned char c = s[i++];
  if (c < 0x80) return c;
  int n = (c >= 0xF0) ? 3 : (c >= 0xE0) ? 2 : (c >= 0xC0) ? 1 : 0;
  if (!n) return '?';
  uint32_t cp = c & (0x3F >> n);
  while (n-- && i < s.size() && (static_cast<unsigned char>(s[i]) & 0xC0) == 0x80) cp = (cp << 6) | (s[i++] & 0x3F);
  return cp;
}

void BitmapFont::Draw(IRenderer& r, const std::string& s, int x, int y, float sc, uint32_t rgba) const {
  float pen = float(x);
  for (size_t i = 0; i < s.size();) {
    uint32_t cp = NextCp(s, i);
    auto it = g_.find(cp);
    if (it == g_.end()) it = g_.find('?');
    if (it == g_.end()) continue;
    const Glyph& g = it->second;
    if (g.w && g.h)
      r.DrawTexture(atlas_, {int(pen + g.xoff * sc), int(y + g.yoff * sc), int(g.w * sc + 0.5f), int(g.h * sc + 0.5f)},
                    {g.x, g.y, g.w, g.h}, rgba);
    pen += g.adv * sc;
  }
}

int BitmapFont::Measure(const std::string& s, float sc) const {
  float w = 0;
  for (size_t i = 0; i < s.size();) {
    auto it = g_.find(NextCp(s, i));
    if (it != g_.end()) w += it->second.adv * sc;
  }
  return int(w);
}

bool WavStream::Open(const std::vector<uint8_t>& f, std::string* err) {
  auto fail = [&](const char* m) { if (err) *err = m; return false; };
  if (f.size() < 44 || std::memcmp(f.data(), "RIFF", 4) || std::memcmp(f.data() + 8, "WAVE", 4)) return fail("not RIFF/WAVE");
  size_t pos = 12;
  bool haveFmt = false;
  while (pos + 8 <= f.size()) {
    uint32_t sz = ReadLE32(f.data() + pos + 4);
    const uint8_t* body = f.data() + pos + 8;
    size_t avail = f.size() - (pos + 8);
    if (!std::memcmp(f.data() + pos, "fmt ", 4)) {
      if (sz < 16 || avail < 16) return fail("short fmt");
      if (ReadLE16(body) != 1 || ReadLE16(body + 14) != 16) return fail("only 16-bit PCM supported");
      channels_ = ReadLE16(body + 2);
      rate_ = static_cast<int>(ReadLE32(body + 4));
      if (channels_ < 1 || channels_ > 2 || rate_ < 8000) return fail("bad fmt");
      haveFmt = true;
    } else if (!std::memcmp(f.data() + pos, "data", 4)) {
      if (!haveFmt) return fail("data before fmt");
      size_ = std::min<size_t>(sz, avail);  // tolerate streamed WAVs whose size field is 0xFFFFFFFF
      size_ &= ~size_t(channels_ * 2 - 1);
      dataOff_ = pos + 8;
      bytes_ = f;
      pos_ = 0;
      return true;
    }
    pos += 8 + size_t(sz) + (sz & 1);
  }
  return fail("no data chunk");
}

size_t WavStream::Read(uint8_t* dst, size_t maxBytes) {
  size_t n = std::min(maxBytes & ~size_t(1), size_ - pos_);
  std::memcpy(dst, bytes_.data() + dataOff_ + pos_, n);
  PcmLe16ToHost(dst, n);
  pos_ += n;
  return n;
}

}  // namespace hs
