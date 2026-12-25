// main_host.cpp - headless/desktop driver: runs a scripted session and writes PNG snapshots.
// Usage: hsdemo --root <baked/HenryFtC> --save <dir> --out <dir> [--start <sceneKey>] [--script "a,b,c"] [-v]
//   script steps: press:A|B|X|Y|S|U|D|L|R   tick:N (timeline frames, rendered)   fast:N (no render)   snap:name
//                 menu:N (move menu N down)  expect:<mode>  (Title|Menu|Playing|Fail|Pause|Panel) -> exit 3 on mismatch
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <sstream>

#include "game.h"
#include "platform_host.h"

using namespace hs;

static const char* ModeName(Mode m) {
  switch (m) { case Mode::Title: return "Title"; case Mode::MainMenu: return "Menu"; case Mode::Playing: return "Playing"; case Mode::Fail: return "Fail";
               case Mode::Pause: return "Pause"; case Mode::Panel: return "Panel"; }
  return "?";
}

int main(int argc, char** argv) {
  GameConfig cfg;
  std::string out = ".", start, script;
  bool verbose = false; int gameIdx = -1;
  for (int i = 1; i < argc; ++i) {
    auto next = [&](std::string& dst) { if (i + 1 < argc) dst = argv[++i]; };
    if (!std::strcmp(argv[i], "--root")) next(cfg.gameRoot);
    else if (!std::strcmp(argv[i], "--save")) next(cfg.saveDir);
    else if (!std::strcmp(argv[i], "--out")) next(out);
    else if (!std::strcmp(argv[i], "--start")) next(start);
    else if (!std::strcmp(argv[i], "--script")) next(script);
    else if (!std::strcmp(argv[i], "--ui")) next(cfg.uiRoot);
    else if (!std::strcmp(argv[i], "--vector")) next(cfg.vectorRoot);
    else if (!std::strcmp(argv[i], "--live")) cfg.vectorLive = true;
    else if (!std::strcmp(argv[i], "--collection")) next(cfg.collectionRoot);
    else if (!std::strcmp(argv[i], "--game")) { std::string g; next(g); gameIdx = std::atoi(g.c_str()); }
    else if (!std::strcmp(argv[i], "--zoom")) { std::string z; next(z); cfg.vectorZoom = float(std::atof(z.c_str())); }
    else if (!std::strcmp(argv[i], "--fail")) next(cfg.failScreenClass);
    else if (!std::strcmp(argv[i], "--subs")) next(cfg.subsFile);
    else if (!std::strcmp(argv[i], "-v")) verbose = true;
    else { std::fprintf(stderr, "unknown arg %s\n", argv[i]); return 2; }
  }
  if ((cfg.gameRoot.empty() && cfg.collectionRoot.empty()) || cfg.saveDir.empty()) {
    std::fprintf(stderr, "usage: hsdemo --root <dir> --save <dir> [--out dir] [--start key] [--script steps] [-v]\n");
    return 2;
  }
  SoftRenderer r(1280, 720);
  NullAudio audio;
  HostFs fs;
  Game g(cfg, r, audio, fs);
  g.SetLog([&](const std::string& s) { if (verbose) std::fprintf(stderr, "[game] %s\n", s.c_str()); });
  std::string err;
  if (!g.Init(&err)) { std::fprintf(stderr, "init failed: %s\n", err.c_str()); return 1; }
  if (gameIdx >= 0 && !g.LoadProfile(size_t(gameIdx), &err)) { std::fprintf(stderr, "game: %s\n", err.c_str()); return 1; }
  if (!start.empty()) g.StartAt(start);

  InputMapper mapper;
  auto press = [&](uint16_t b) {
    PadState p; p.buttons = b;
    g.Update(mapper.Update(p, 1.0 / 60), 1.0 / 60);
    g.Update(mapper.Update(PadState{}, 1.0 / 60), 1.0 / 60);
  };
  std::istringstream ss(script);
  std::string step;
  while (std::getline(ss, step, ',')) {
    auto c = step.find(':');
    std::string cmd = step.substr(0, c), arg = c == std::string::npos ? "" : step.substr(c + 1);
    if (cmd == "press") {
      static const struct { char k; uint16_t b; } m[] = {{'A', pad::A}, {'B', pad::B}, {'X', pad::X}, {'Y', pad::Y}, {'S', pad::Start},
                                                          {'U', pad::Up}, {'D', pad::Down}, {'L', pad::Left}, {'R', pad::Right}};
      for (auto& e : m) if (!arg.empty() && e.k == arg[0]) press(e.b);
    } else if (cmd == "tick" || cmd == "fast") {
      for (int n = std::atoi(arg.c_str()); n > 0; --n) { g.StepTimeline(); if (cmd == "tick") { g.Render(); } }
    } else if (cmd == "snap") {
      g.Render();
      std::string p = out + "/" + arg + ".png";
      if (!r.SavePng(p)) { std::fprintf(stderr, "cannot write %s\n", p.c_str()); return 1; }
      std::printf("snap %s mode=%s scene=%s frame=%u\n", p.c_str(), ModeName(g.mode()),
                  g.vm().scene() ? g.pack().Str(g.vm().scene()->name).c_str() : "-", g.vm().frame());
    } else if (cmd == "expect") {
      if (arg != ModeName(g.mode())) { std::fprintf(stderr, "expect %s but mode=%s\n", arg.c_str(), ModeName(g.mode())); return 3; }
    } else if (cmd == "menu") {
      for (int n = std::atoi(arg.c_str()); n > 0; --n) press(pad::Down);
    } else if (!cmd.empty()) { std::fprintf(stderr, "bad step '%s'\n", step.c_str()); return 2; }
  }
  std::printf("done mode=%s fails total=%d unique=%zu unhandled=%zu\n", ModeName(g.mode()), g.state().totalFails,
              g.state().uniqueFails.size(), g.unhandled().size());
  return 0;
}
