#include "hsp_pack.h"

#include <algorithm>
#include <cstring>

#include "byteorder.h"

namespace hs {
namespace {

// Bounds-checked big-endian cursor: any overrun latches `ok=false`, reads then return 0.
struct Cursor {
  const uint8_t* p;
  size_t n, pos = 0;
  bool ok = true;
  bool Need(size_t k) {
    if (!ok || n - pos < k) { ok = false; return false; }
    return true;
  }
  uint32_t U32() { if (!Need(4)) return 0; uint32_t v = ReadBE32(p + pos); pos += 4; return v; }
  uint16_t U16() { if (!Need(2)) return 0; uint16_t v = ReadBE16(p + pos); pos += 2; return v; }
};

constexpr uint32_t kMagic = 0x48535031;  // 'HSP1'
constexpr uint32_t kMaxCount = 1u << 22;  // sanity bound for every table
constexpr uint16_t kMaxOpcode = static_cast<uint16_t>(Opcode::UNKNOWN);

bool ReadOps(Cursor& c, uint32_t opCount, uint32_t strCount, std::vector<Op>& out) {
  out.reserve(opCount);
  for (uint32_t i = 0; i < opCount && c.ok; ++i) {
    Op op;
    uint16_t code = c.U16(), argc = c.U16();
    if (code > kMaxOpcode || argc > 64 || !c.Need(size_t(argc) * 4)) return false;
    op.code = static_cast<Opcode>(code);
    for (uint16_t a = 0; a < argc; ++a) {
      uint32_t s = c.U32();
      if (s >= strCount) return false;
      op.args.push_back(s);
    }
    out.push_back(std::move(op));
  }
  return c.ok;
}

}  // namespace

const FrameScript* Scene::ScriptAt(uint32_t frame) const {
  auto it = std::lower_bound(scripts.begin(), scripts.end(), frame,
                             [](const FrameScript& s, uint32_t f) { return s.frame < f; });
  return (it != scripts.end() && it->frame == frame) ? &*it : nullptr;
}

bool ScenePack::Load(const std::vector<uint8_t>& bytes, std::string* err) {
  auto fail = [&](const char* m) { if (err) *err = m; return false; };
  Cursor c{bytes.data(), bytes.size()};
  if (c.U32() != kMagic) return fail("bad magic");
  if (c.U32() != 1) return fail("unsupported version");
  uint32_t fps = c.U32(), strCount = c.U32(), blobSize = c.U32(), sceneCount = c.U32(), aliasCount = c.U32(),
           regCount = c.U32();
  if (!c.ok || strCount == 0 || strCount > kMaxCount || sceneCount > kMaxCount || aliasCount > kMaxCount ||
      regCount > kMaxCount)
    return fail("bad header counts");
  fps_ = fps ? fps / 256.0f : 24.f;
  if (!c.Need(size_t(strCount) * 4)) return fail("truncated string offsets");
  std::vector<uint32_t> offs(strCount);
  for (auto& o : offs) o = c.U32();
  if (!c.Need(blobSize)) return fail("truncated string blob");
  const char* blob = reinterpret_cast<const char*>(bytes.data() + c.pos);
  strings_.assign(strCount, std::string());
  for (uint32_t i = 0; i < strCount; ++i) {
    if (offs[i] >= blobSize) return fail("string offset out of range");
    const char* e = static_cast<const char*>(memchr(blob + offs[i], 0, blobSize - offs[i]));
    if (!e) return fail("unterminated string");
    strings_[i].assign(blob + offs[i], e);
  }
  c.pos += blobSize;
  scenes_.assign(sceneCount, Scene());
  for (auto& s : scenes_) {
    s.name = c.U32(); s.symbol = c.U32(); s.frames = c.U32();
    uint16_t nl = c.U16(), ns = c.U16();
    if (!c.ok || s.name >= strCount) return fail("bad scene header");
    for (uint16_t i = 0; i < nl; ++i) {
      uint32_t n = c.U32(), f = c.U32();
      if (n >= strCount) return fail("bad label");
      s.labels.emplace_back(n, f);
    }
    s.scripts.resize(ns);
    for (auto& fs : s.scripts) {
      fs.frame = c.U32();
      uint16_t nops = c.U16(), nh = c.U16();
      if (!ReadOps(c, nops, strCount, fs.ops)) return fail("bad ops");
      fs.handlers.resize(nh);
      for (auto& h : fs.handlers) {
        h.target = c.U32();
        h.event = static_cast<Event>(c.U16());
        uint16_t hn = c.U16();
        if (h.target >= strCount || !ReadOps(c, hn, strCount, h.ops)) return fail("bad handler");
      }
    }
    if (!std::is_sorted(s.scripts.begin(), s.scripts.end(),
                        [](const FrameScript& a, const FrameScript& b) { return a.frame < b.frame; }))
      return fail("scripts not sorted");
  }
  auto readPairs = [&](uint32_t cnt, std::unordered_map<std::string, std::string>& m) {
    for (uint32_t i = 0; i < cnt; ++i) {
      uint32_t k = c.U32(), v = c.U32();
      if (!c.ok || k >= strCount || v >= strCount) return false;
      m[strings_[k]] = strings_[v];
    }
    return true;
  };
  if (!readPairs(aliasCount, alias_) || !readPairs(regCount, registry_)) return fail("bad alias/registry");
  byName_.clear();
  bySymbol_.clear();
  for (size_t i = 0; i < scenes_.size(); ++i) { byName_[strings_[scenes_[i].name]] = i; if (scenes_[i].symbol && !bySymbol_.count(scenes_[i].symbol)) bySymbol_[scenes_[i].symbol] = i; }
  return true;
}

const Scene* ScenePack::FindScene(std::string_view className) const {
  auto it = byName_.find(std::string(className));
  return it == byName_.end() ? nullptr : &scenes_[it->second];
}

const Scene* ScenePack::FindBySymbol(uint32_t symbol) const {
  auto it = bySymbol_.find(symbol);
  return it == bySymbol_.end() ? nullptr : &scenes_[it->second];
}

uint32_t ScenePack::LabelFrame(const Scene& s, std::string_view label) const {
  for (auto& l : s.labels) if (strings_[l.first] == label) return l.second;
  return 0;
}

ResolvedStart ScenePack::ResolveStart(std::string_view key) const {
  ResolvedStart r;
  std::string k(key);
  auto a = alias_.find(k);
  const std::string& regKey = (a != alias_.end()) ? a->second : k;
  std::string cls = regKey;
  if (a != alias_.end()) {
    r.label = k;
    size_t at = regKey.find('@');          // "Class@label": start at an explicit label (BtB "btb_main" -> BtBIntro@main)
    if (at != std::string::npos) { r.label = regKey.substr(at + 1); cls = regKey.substr(0, at); }
  }
  auto g = registry_.find(cls);
  if (g == registry_.end()) return r;
  r.scene = FindScene(g->second);
  return r;
}

}  // namespace hs
