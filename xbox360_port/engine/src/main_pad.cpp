// main_pad.cpp - desktop rehearsal of the console build: the same Frontend, Mixer and GPU back-end, a scripted gamepad at 60 Hz,
// recorded to a video (ffmpeg). usage: hspad --data <baked> [--save dir] [--menu] [--out file.mp4] [--shots prefix] <step>...
//   wait:SECONDS  A B X Y LB RB L3 R3 start up down left right (taps)  hold:A,SECONDS  stick:X,Y,SECONDS (-1..1, +y up)  shot:NAME  until:TEXT[,SECONDS]
//   game:N (first step only: fresh save that boots into game N, 0 BtB .. 5 CtM)   scene:PREFIX,NAME (starts a scene of the running game)
#include <algorithm>
#include <cstdio>
#include <cstdlib>
#include <cstring>

#include "frontend.h"
#include "mixer.h"
#include "platform_host.h"
#include "vkoffscreen.h"

using namespace hs;

int main(int argc, char** argv) {
  PlayerConfig cfg; cfg.saveDir = "/tmp/hspad_save"; std::string out, shots; std::vector<std::string> steps; bool verbose = false, menu = false;
  for (int i = 1; i < argc; ++i) { const std::string a = argv[i]; if (a == "--data" && i + 1 < argc) cfg.root = argv[++i]; else if (a == "--save" && i + 1 < argc) cfg.saveDir = argv[++i]; else if (a == "--out" && i + 1 < argc) out = argv[++i]; else if (a == "--shots" && i + 1 < argc) shots = argv[++i]; else if (a == "-v") verbose = true; else if (a == "--menu") menu = true; else steps.push_back(a); }
  if (cfg.root.empty() || steps.empty()) { std::fputs("usage: hspad --data <baked> [--save dir] [--out file.mp4] [--shots prefix] step...  (see the top of main_pad.cpp)\n", stderr); return 1; }
  int errors = 0; cfg.log = [&](const std::string& s) { ++errors; std::fprintf(stderr, "player: %s\n", s.c_str()); };
  HostFs fs;
  if (steps[0].compare(0, 5, "game:") == 0) {  // same record format the games write: u16 length + text, in a stored deflate block
    std::vector<uint8_t> r; for (const std::string& u : {std::string("u_5"), std::string("1_1"), "s_" + steps[0].substr(5)}) { r.push_back(0); r.push_back(uint8_t(u.size())); r.insert(r.end(), u.begin(), u.end()); }
    std::vector<uint8_t> d{1, uint8_t(r.size()), 0, uint8_t(~r.size()), 0xFF}; d.insert(d.end(), r.begin(), r.end()); fs.WriteAtomic(fs.Join(cfg.saveDir, "main.sav"), d); steps.erase(steps.begin());
  }
  Mixer mix(fs, 48000); Frontend fe(fs, &mix, cfg); std::string err; if (!fe.Boot(&err)) { std::fprintf(stderr, "boot: %s\n", err.c_str()); return 1; }
  if (menu) fe.OpenMenu(true);
  OffscreenVk vk; std::vector<uint8_t> px; std::vector<DrawCmd> list; FILE *video = nullptr, *pcm = nullptr; const std::string raw = out + ".pcm", silent = out + ".video.mp4";
  if (!out.empty()) { video = popen(("ffmpeg -v error -y -f rawvideo -pix_fmt rgba -s 1280x720 -r 30 -i - -c:v libx264 -preset veryfast -crf 21 -pix_fmt yuv420p '" + silent + "'").c_str(), "w"); pcm = std::fopen(raw.c_str(), "wb"); if (!video || !pcm) return 1; }
  uint64_t n = 0; bool dirty = true; PadState pad;
  auto render = [&] { if (!dirty) return true; fe.Draw(1, &list); dirty = false; return vk.Render(list, 1280, 720, &px); };
  auto step = [&](double sec) { for (int k = int(sec * 60 + .5); k > 0; --k) {
    dirty |= fe.Update(pad, 1.0 / 60); fe.player().Trim(16u << 20); ++n; while (mix.Pump()) {} float l[800], r[800]; mix.Mix(l, r, 800);
    if (pcm) { std::vector<int16_t> s(1600); for (size_t i = 0; i < 800; ++i) { s[i * 2] = int16_t(l[i] * 32767); s[i * 2 + 1] = int16_t(r[i] * 32767); } std::fwrite(s.data(), 2, s.size(), pcm); }
    if (video && n % 2 == 0) { if (!render()) std::exit(2); std::fwrite(px.data(), 1, px.size(), video); } } };
  auto button = [](const std::string& s) -> int { static const struct { const char* n; uint16_t b; } k[] = {{"A", pad::A}, {"B", pad::B}, {"X", pad::X}, {"Y", pad::Y}, {"start", pad::Start}, {"up", pad::Up}, {"down", pad::Down}, {"left", pad::Left}, {"right", pad::Right}, {"LB", pad::LB}, {"RB", pad::RB}, {"L3", pad::L3}, {"R3", pad::R3}}; for (auto& e : k) if (s == e.n) return e.b; return 0; };
  for (const std::string& s : steps) {
    const size_t c = s.find(':'); const std::string op = s.substr(0, c), arg = c == std::string::npos ? "" : s.substr(c + 1);
    if (op == "wait") step(std::atof(arg.c_str()));
    else if (op == "hold") { pad.buttons = uint16_t(button(arg.substr(0, arg.find(',')))); step(std::atof(arg.substr(arg.find(',') + 1).c_str())); pad.buttons = 0; step(.05); }
    else if (op == "stick") { float x = 0, y = 0, t = 0; if (std::sscanf(arg.c_str(), "%f,%f,%f", &x, &y, &t) != 3) return 1; pad.lx = int16_t(x * 32767); pad.ly = int16_t(y * 32767); step(t); pad.lx = pad.ly = 0; step(.05); }
    else if (op == "until") { const std::string w = arg.substr(0, arg.find(',')); double left = arg.find(',') == std::string::npos ? 60 : std::atof(arg.substr(arg.find(',') + 1).c_str()); bool hit = false; std::vector<ClickTarget> t; for (; left > 0 && !hit; left -= .25) { step(.25); fe.player().Targets(&t); for (auto& e : t) hit |= fe.player().Describe(e.node).find(w) != std::string::npos; } if (!hit) std::printf("not seen: %s\n", w.c_str()); }
    else if (op == "scene") { av::VM& vm = fe.player().vm(); const std::string m = arg.substr(0, arg.find(',')); bool ok = false; av::Value c = vm.FindDef("com.innersloth.henry." + m, m + "Main", &ok), i = vm.Get(c, "instance"), nm = vm.Str(arg.substr(arg.find(',') + 1)); if (!ok) return 1; vm.CallMethod(i, vm.Intern("StartScene"), &nm, 1); }
    else if (op == "shot") { dirty = true; if (!render()) return 2; Image im; im.w = 1280; im.h = 720; im.rgba = px; SoftRenderer r(1280, 720); r.Begin(0xFFFFFFFF); r.DrawTexture(r.CreateTexture(im), {0, 0, 1280, 720}, {0, 0, 1280, 720}, 0xFFFFFFFF); r.SavePng(shots + arg + ".png"); }
    else if (const int b = button(op)) { pad.buttons = uint16_t(b); step(.1); pad.buttons = 0; step(.1); }
    else { std::fprintf(stderr, "unknown step %s\n", s.c_str()); return 1; }
    if (verbose) { Player& p = fe.player(); Node* k = p.Clickable(fe.cursorX(), fe.cursorY()); std::printf("%6.1fs %-24s pointer %.0f,%.0f on %s, %d voices\n", double(n) / 60, s.c_str(), fe.cursorX(), fe.cursorY(), k ? p.Describe(k).c_str() : "-", mix.Active()); }
  }
  if (video) { pclose(video); std::fclose(pcm); if (std::system(("ffmpeg -v error -y -i '" + silent + "' -f s16le -ar 48000 -ac 2 -i '" + raw + "' -c:v copy -c:a aac -b:a 160k -shortest '" + out + "' && rm '" + silent + "' '" + raw + "'").c_str())) return 1; }
  return errors ? 3 : 0;
}
