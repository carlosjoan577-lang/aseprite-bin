// explore.cpp - plays a game by itself, always taking the least-tried choice, and reports script errors, dead ends and coverage.
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <map>
#include <set>

#include "flashplayer.h"
#include "platform_host.h"
using namespace hs;

namespace {
void Utf(std::vector<uint8_t>* b, const std::string& s) { b->push_back(uint8_t(s.size() >> 8)); b->push_back(uint8_t(s.size())); b->insert(b->end(), s.begin(), s.end()); }
const Node* Scene(const Node* stage) {  // newest scene clip of the *Main sprite (fail screens and unlock pop-ups included)
  for (size_t i = stage->kids.size(); i-- > 0;) { const Node* m = stage->kids[i]; if (m->cls && m->cls->name.find("Main") != std::string::npos && !m->kids.empty()) { const Node* s = m->kids.back(); for (size_t k = m->kids.size(); k-- > 0;) if (m->kids[k]->def && m->kids[k]->def->frames > 60) { s = m->kids[k]; break; } return s; } }
  return stage;
}
std::string Plain(std::string d) { std::string o; for (size_t i = 0; i < d.size(); ++i) { if (d[i] == '@') { while (i + 1 < d.size() && d[i + 1] != '/') ++i; continue; } o += d[i]; } return o; }
bool Avoid(const std::string& s) { for (const char* k : {"enu", "ENU", "ap_butt", "apbutt", "apButt", "MapB", "mapb", "Map_B", "quitB", "QuitB", "ack_b", "AchMain", "BiosMain", "achButton", "biosButton", "chieve", "BioScreen", "(bio", "(ach", "iosbut", "sountrack", "credits", "BioUnlock", "achieve", "(ach)", "(bios)", "(map)", "steam", "discord", "twitter", "siteButt"}) if (s.find(k) != std::string::npos) return true; return false; }
}  // namespace

int main(int argc, char** argv) {
  if (argc < 4) { std::fputs("usage: explore <baked dir> <game 0-5> <seconds> [seed] [-v]\n  clicks through one game, prints script errors, dead ends and scene coverage; exit 0 clean, 2 problems found\n", stderr); return 1; }
  const int game = std::atoi(argv[2]); const double budget = std::atof(argv[3]); unsigned seed = argc > 4 ? unsigned(std::atoi(argv[4])) : 1; const bool verbose = argc > 5;
  HostFs fs; PlayerConfig cfg; cfg.root = argv[1]; cfg.saveDir = "/tmp/hsexplore_" + std::string(argv[2]) + "_" + std::to_string(seed); for (auto& f : fs.List(cfg.saveDir)) fs.Remove(fs.Join(cfg.saveDir, f));
  std::map<std::string, int> errs; cfg.log = [&](const std::string& s) { if (!errs[s]++) std::printf("ERR %s\n", s.c_str()); };
  { std::vector<uint8_t> r; Utf(&r, "u_5"); Utf(&r, "1_1"); Utf(&r, "s_" + std::to_string(game)); std::vector<uint8_t> d{1, uint8_t(r.size()), uint8_t(r.size() >> 8), uint8_t(~r.size()), uint8_t(~r.size() >> 8)}; d.insert(d.end(), r.begin(), r.end()); fs.WriteAtomic(fs.Join(cfg.saveDir, "main.sav"), d); }
  Player p(fs, nullptr, cfg); std::string err; if (!p.Boot(&err)) { std::printf("boot: %s\n", err.c_str()); return 1; }
  auto now = [] { return std::chrono::duration<double>(std::chrono::steady_clock::now().time_since_epoch()).count(); }; const double t0 = now();
  auto rnd = [&] { seed = seed * 1103515245u + 12345u; return (seed >> 16) & 0x7fff; };
  std::map<std::string, int> tried; std::set<std::string> scenes; std::map<std::string, int> dead; std::vector<ClickTarget> t; std::string lastScene; uint32_t calm = 0, clicks = 0, restarts = 0; uint16_t lastFrame = 0;
  auto start = [&] { for (int k = 0; k < 400; ++k) { p.Tick(); p.Targets(&t); for (auto& e : t) { std::string d = p.Describe(e.node); if (d.find("playbutt") != std::string::npos || d.compare(0, 11, "Titlescreen") == 0) { p.MouseMove(e.x, e.y); p.MouseDown(); p.MouseUp(); if (d.find("playbutt") != std::string::npos) { for (int q = 0; q < 200; ++q) { p.Tick(); const Node* c = Scene(p.stage()); if (c->cls && c->cls->name != "menu_MainMenu") return true; } } break; } } } return false; };
  if (!start()) { std::printf("could not reach the menu\n"); return 2; }
  while (now() - t0 < budget && !p.exited()) {
    p.Tick(); p.Trim(120u << 20); for (const Node* m : p.stage()->kids) for (const Node* k : m->kids) if (k->cls && k->def && k->def->frames > 60) scenes.insert(k->cls->name);
    const Node* s = Scene(p.stage()); const std::string sn = s->cls ? s->cls->name : "?"; if (scenes.insert(sn).second && verbose) std::printf("scene %s tick %u\n", sn.c_str(), p.tick());
    if (sn == lastScene && s->frame == lastFrame) ++calm; else calm = 0; lastScene = sn; lastFrame = s->frame;
    if (sn == "menu_MainMenu") { ++restarts; if (!start()) { std::printf("menu restart failed\n"); break; } continue; }
    if (p.tick() % 10) continue;
    p.Targets(&t); const ClickTarget* best = nullptr; int bn = 1 << 30; std::string bk;
    for (auto& e : t) { std::string d = p.Describe(e.node); const bool av = Avoid(d); if (av && calm < 400) continue; std::string k = sn + (s->def && calm > 5 ? "@" + std::to_string(s->frame) : "") + "|" + Plain(d); if (d.find("skip") != std::string::npos || d.find("Skip") != std::string::npos) if (rnd() % 100 > 50) continue; int n = tried[k] * 8 + int(rnd() % 6) + (av ? 100000 : 0); if (n < bn) { bn = n; best = &e; bk = k; } }
    if (best && (rnd() % 12)) { ++tried[bk]; ++clicks; if (verbose) std::printf("  click %s\n", bk.c_str()); p.MouseMove(best->x, best->y); p.MouseDown(); p.MouseUp(); if (p.Wants("keyDown")) p.KeyDown('f'); calm = 0; }
    else if (!best && calm > 2400) { std::string k = sn + "@" + std::to_string(s->frame); if (!dead[k]++) std::printf("DEAD %s tick %u targets %zu\n", k.c_str(), p.tick(), t.size()); if (p.Wants("keyDown")) p.KeyDown('f'); calm = 0;
      if (dead[k] > 1) { Node* m = p.stage()->kids.back(); (void)m; break; } }
  }
  std::printf("game %d: %u ticks, %u clicks, %zu scenes, %zu distinct choices, %u menu returns, %zu distinct errors, %zu dead ends, %.0fs\nSCENES", game, p.tick(), clicks, scenes.size(), tried.size(), restarts, errs.size(), dead.size(), now() - t0);
  for (auto& s : scenes) std::printf(" %s", s.c_str()); std::printf("\n");
  return errs.empty() && dead.empty() ? 0 : 2;
}
