#include "game_state.h"

#include <algorithm>
#include <cstdlib>
#include <unordered_map>

#include "byteorder.h"

namespace hs {
namespace {

// Source: FtCMain.GetFailsByGroup (HenryFtC.swf). Group -> unique fail ids that count toward it.
const std::unordered_map<std::string, std::vector<const char*>>& GroupTable() {
  static const std::unordered_map<std::string, std::vector<const char*>> t = {
      {"intro", {"ftc_dead"}},
      {"a1", {"ftc_command", "ftc_pickpocket", "ftc_sprint", "ftc_storage", "ftc_whoopee"}},
      {"a2", {"ftc_longshot", "ftc_outsec", "ftc_powerjump", "ftc_spring"}},
      {"a3", {"ftc_balloon", "ftc_bungee", "ftc_button", "ftc_security"}},
      {"a4", {"ftc_balance", "ftc_bowels", "ftc_helium", "ftc_plungerboots"}},
      {"a5", {"ftc_box", "ftc_docks", "ftc_leaf", "ftc_shadozer"}},
      {"a6", {"ftc_boat", "ftc_dinghy", "ftc_outerdocks", "ftc_rocket"}},
      {"b1", {"ftc_acrobatics", "ftc_hide", "ftc_speedshoes", "ftc_timed1"}},
      {"b2", {"ftc_item", "ftc_timed2", "ftc_toolgun", "ftc_webthrow"}},
      {"b3", {"ftc_aw", "ftc_fe", "ftc_fnaf", "ftc_grid", "ftc_punchout"}},
      {"b4", {"ftc_behindtruck", "ftc_costume", "ftc_sandwich", "ftc_truck"}},
      {"b5", {"ftc_carchase", "ftc_bail", "ftc_shoot"}},
      {"b6", {"ftc_airbag", "ftc_cliffside", "ftc_surrender", "ftc_warpstar"}},
      {"c1", {"ftc_bubbleshield", "ftc_cafeteriagovt", "ftc_earthbend", "ftc_flash"}},
      {"c2", {"ftc_charles", "ftc_fireescape", "ftc_minicopter", "ftc_snipe"}},
      {"c3", {"ftc_cdown", "ftc_helipad", "ftc_cleft", "ftc_cright", "ftc_cup"}},
      {"d1", {"ftc_bouncebros", "ftc_distract", "ftc_storage", "ftc_takedown", "ftc_tallguy"}},
      {"d2", {"ftc_gravitor", "ftc_judothrow"}},
      {"d3", {"ftc_grenadecrossbow", "ftc_grenadetaser", "ftc_snipercrossbow"}},
      {"d4", {"ftc_blendin", "ftc_hats", "ftc_passby", "ftc_toss"}},
      {"d5", {"ftc_adrenaline", "ftc_captured", "ftc_face", "ftc_knee"}},
      {"d6", {"ftc_hole", "ftc_motorcycle", "ftc_pilein", "ftc_wayout"}},
      {"e1", {"ftc_cell", "ftc_cookie", "ftc_illness", "ftc_laserplane", "ftc_sonic", "ftc_teleporter"}},
      {"e3", {"ftc_cafeteriatoppat", "ftc_drillpod", "ftc_neurotoxin", "ftc_undercover"}},
      {"e4", {"ftc_extraction", "ftc_magnet", "ftc_ride", "ftc_slingshot"}},
  };
  return t;
}

void PutUtf(std::vector<uint8_t>& out, const std::string& s) {  // AS3 ByteArray.writeUTF
  uint8_t l[2];
  WriteBE16(l, static_cast<uint16_t>(std::min<size_t>(s.size(), 0xFFFF)));
  out.insert(out.end(), l, l + 2);
  out.insert(out.end(), s.begin(), s.begin() + std::min<size_t>(s.size(), 0xFFFF));
}

}  // namespace

void GameState::SetPath(const std::string& name, int val) {
  mostRecentPath = name + std::to_string(val - 1);
  int old = GetPath(name);
  paths[name] = std::max(old ? old : 1, val);
  if (name == "c" && ((val == 9 && paths[name] == 10) || (val == 10 && paths[name] == 9))) paths[name] = 11;
}

int GameState::EndingCount() const {
  return (GetPath("a") > 7) + (GetPath("b") > 7) + (GetPath("c") > 4) + (GetPath("d") > 7) + (GetPath("e") > 5);
}

bool GameState::RegisterFail(const std::string& failName) {
  if (failName == "ftc_mlg") return false;
  ++totalFails;
  return uniqueFails.insert(failName).second;
}

int GameState::FailsByGroup(const std::string& group) const {
  auto it = GroupTable().find(group);
  if (it == GroupTable().end()) return 0;
  int n = 0;
  for (const char* f : it->second) n += uniqueFails.count(f) ? 1 : 0;
  return n;
}

uint32_t SaveCodec::Crc32(const uint8_t* p, size_t n) {
  uint32_t c = 0xFFFFFFFFu;
  for (size_t i = 0; i < n; ++i) {
    c ^= p[i];
    for (int k = 0; k < 8; ++k) c = (c >> 1) ^ (0xEDB88320u & (0u - (c & 1u)));
  }
  return ~c;
}

std::vector<uint8_t> SaveCodec::Encode(const GameState& s) {
  std::vector<std::string> recs;
  for (auto& k : s.shoops) recs.push_back("s_" + k);
  for (auto& k : s.nailed) recs.push_back("n_" + k);
  for (auto& k : s.gmen) recs.push_back("g_" + k);
  for (auto& k : s.uniqueFails) recs.push_back("f_" + k);
  for (auto& k : s.achievements) recs.push_back("a_" + k);
  for (auto& k : s.bios) recs.push_back("b_" + k);
  for (auto& kv : s.collected) for (auto& n : kv.second) recs.push_back("c_" + kv.first + ":" + n);
  recs.push_back("tfc" + std::to_string(s.totalFails));
  for (auto& kv : s.paths) recs.push_back("p_" + kv.first + "=" + std::to_string(kv.second));
  std::vector<uint8_t> out = {'H', 'S', 'V', '1', 0, 0, 0, 0};
  WriteBE32(out.data() + 4, static_cast<uint32_t>(recs.size()));
  for (auto& r : recs) PutUtf(out, r);
  uint8_t c[4];
  WriteBE32(c, Crc32(out.data(), out.size()));
  out.insert(out.end(), c, c + 4);
  return out;
}

bool SaveCodec::Decode(const std::vector<uint8_t>& b, GameState* out, std::string* err) {
  auto fail = [&](const char* m) { if (err) *err = m; return false; };
  if (b.size() < 12 || b[0] != 'H' || b[1] != 'S' || b[2] != 'V' || b[3] != '1') return fail("bad magic");
  if (ReadBE32(b.data() + b.size() - 4) != Crc32(b.data(), b.size() - 4)) return fail("crc mismatch");
  uint32_t cnt = ReadBE32(b.data() + 4);
  size_t pos = 8, end = b.size() - 4;
  GameState g;
  for (uint32_t i = 0; i < cnt; ++i) {
    if (end - pos < 2) return fail("truncated record");
    size_t len = ReadBE16(b.data() + pos);
    pos += 2;
    if (end - pos < len) return fail("truncated record body");
    std::string r(reinterpret_cast<const char*>(b.data() + pos), len);
    pos += len;
    if (r.rfind("tfc", 0) == 0) { g.totalFails = std::atoi(r.c_str() + 3); continue; }
    if (r.size() < 2) continue;
    std::string v = r.substr(2);
    switch (r[0]) {
      case 'c': { auto c = v.find(':'); if (c != std::string::npos) g.collected[v.substr(0, c)].insert(v.substr(c + 1)); break; }
      case 's': g.shoops.insert(v); break;
      case 'n': g.nailed.insert(v); break;
      case 'g': g.gmen.insert(v); break;
      case 'f': g.uniqueFails.insert(v); break;
      case 'a': g.achievements.insert(v); break;
      case 'b': g.bios.insert(v); break;
      case 'p': { auto eq = v.find('='); if (eq != std::string::npos) g.paths[v.substr(0, eq)] = std::atoi(v.c_str() + eq + 1); break; }
      default: break;
    }
  }
  if (pos != end) return fail("trailing bytes");
  *out = std::move(g);
  return true;
}

}  // namespace hs
