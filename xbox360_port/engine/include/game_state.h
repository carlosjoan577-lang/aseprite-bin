// game_state.h - progress model shared by FtC/CtM (paths, unique fails, nailed-its, bios, achievements).
// Mirrors FtCMain.as semantics; persistence uses the same record strings as the original ftc.sav
// ("f_", "n_", "s_", "g_", "tfc", "p_name=val") but is NOT the original zlib container (see SaveCodec).
#pragma once
#include <cstdint>
#include <map>
#include <set>
#include <string>
#include <string_view>
#include <vector>

namespace hs {

struct GameState {
  static constexpr int kTotalUniqueFails = 60;  // FtCMain.TotalUniqueFailCount (default)
  int totalUniqueFails = kTotalUniqueFails;     // per game: BtB 5, EtP 18, StD 40, ItA 60, FtC 60, CtM 164
  std::string game = "ftc";                      // achievement prefix ("<game>_fails")

  std::set<std::string> uniqueFails, nailed, shoops, gmen, achievements, bios;
  std::map<std::string, int> paths;
  std::map<std::string, std::set<std::string>> collected;  // per-game collectibles: "paintings" (StD), "donuts" (EtP)
  int totalFails = 0;
  std::string mostRecentPath = "intro";

  int GetPath(const std::string& n) const { auto it = paths.find(n); return it == paths.end() ? 0 : it->second; }
  // FtCMain.SetPath: max(old||1, val); mostRecentPath = name+(val-1); path "c" 9+10 -> 11.
  void SetPath(const std::string& name, int val);
  int EndingCount() const;  // thresholds a>7 b>7 c>4 d>7 e>5
  // Records a fail; returns true if it was a new unique fail. "ftc_mlg" is never counted (as in the original).
  bool RegisterFail(const std::string& failName);
  bool HasAllFails() const { return int(uniqueFails.size()) == totalUniqueFails; }
  int FailsByGroup(const std::string& group) const;  // FtCMain.GetFailsByGroup
};

// Serialises to: 'HSV1' | u32 recordCount | records(u16 BE len + UTF-8) | u32 crc32(all previous bytes), all BE.
struct SaveCodec {
  static std::vector<uint8_t> Encode(const GameState& s);
  static bool Decode(const std::vector<uint8_t>& bytes, GameState* out, std::string* err);
  static uint32_t Crc32(const uint8_t* p, size_t n);
};

}  // namespace hs
