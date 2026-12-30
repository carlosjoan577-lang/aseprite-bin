// main_xenon.cpp - console entry. The data folder is <folder of the .xex>/baked; saves go to the hard disk, or beside the game
// when there is none. Everything the game logs is in <title>.log beside the .xex.
#include <chrono>
#include <cstdio>
#include <memory>
#include <string>

#include "frontend.h"
#include "platform.h"
#include "streaming.h"
#include "video_xenon.h"
#include "xsdk/kernel.h"
#include "xsdk/log.h"
#include "xsdk/thread.h"

namespace hs {
bool XenonPollPad(PadState* out);
std::unique_ptr<IFileSystem> CreateXenonFs();
IAudio* StartXenonAudio(IFileSystem& fs);
bool StartXenonIo(ShapeLoader* shapes, SaveBehindFs* saves);  // false: some thread is missing
void StopXenonIo();                                           // writes what is left
}  // namespace hs
using namespace hs;

static unsigned FreeKB() { MM_QUERY_STATISTICS_RESULT m = {}; m.size = sizeof m; return NT_SUCCESS(MmQueryStatistics(&m)) ? unsigned(m.title.available_pages) * 4 : 0; }
static double Now() { return std::chrono::duration<double>(std::chrono::steady_clock::now().time_since_epoch()).count(); }

int main() {
  xsdk_log_write("Henry Stickmin: start");
  auto fs = CreateXenonFs(); auto video = CreateXenonVideo(); if (!video) { xsdk_log_write("no video, giving up"); return 1; }
  IAudio* audio = StartXenonAudio(*fs); if (!audio) xsdk_log_write("no sound");
  PlayerConfig cfg; cfg.root = "game:/baked"; cfg.log = [](const std::string& s) { xsdk_log_write("player: %s", s.c_str()); };
  for (const char* dir : {"hdd:/HenryStickmin", "game:/save"}) { cfg.saveDir = dir; if (fs->WriteAtomic(cfg.saveDir + "/probe.tmp", {1})) { fs->Remove(cfg.saveDir + "/probe.tmp"); break; } }
  xsdk_log_write("saves in %s", cfg.saveDir.c_str());
  SaveBehindFs saves(*fs, cfg.log); ShapeLoader shapes; cfg.loader = &shapes;
  Frontend game(saves, audio, cfg); std::string err; double t = Now();
  if (!StartXenonIo(&shapes, &saves)) { xsdk_log_write("no reading ahead: threads missing"); return 4; }
  struct AtExit { ~AtExit() { StopXenonIo(); } } atExit;  // before the game and its packs go
  if (!game.Boot(&err)) { xsdk_log_write("boot failed: %s", err.c_str()); return 2; }
  game.OpenMenu(true);  // the subtitle language, before the first frame of the game
  xsdk_log_write("booted in %d ms", int((Now() - t) * 1000));
  std::vector<DrawCmd> list; double last = Now(), report = last, worst = 0, busy = 0, wUpdate = 0, wDraw = 0, wPresent = 0; int frames = 0; bool shown = false;
  while (!game.exited()) {
    const double now = Now(), dt = now - last; last = now; PadState pad; XenonPollPad(&pad);
    const bool changed = game.Update(pad, dt); const double t1 = Now(); double t2 = t1, t3 = t1;
    if (changed) { game.Draw(1, &list); t2 = Now(); if (!video->Present(list)) { xsdk_log_write("present failed"); return 3; } t3 = Now(); ++frames; if (!shown) { shown = true; xsdk_log_write("first picture shown"); } }
    game.player().Trim(16u << 20);
    const double used = Now() - now; busy += used; if (used > worst) { worst = used; wUpdate = t1 - now; wDraw = t2 - t1; wPresent = t3 - t2; }
    if (now - report > 10) { const VkDrawStats& s = video->stats(); xsdk_log_write("%d frames, busy %d%%, worst %d ms (game %d, reading %d, drawing %d), %u draws, %u samples, meshes %u KB, layers %u KB, images %u KB, free %u KB", frames, int(busy * 100 / (now - report)), int(worst * 1000), int(wUpdate * 1000), int(wDraw * 1000), int(wPresent * 1000), unsigned(s.draws), unsigned(s.samples), unsigned(s.meshBytes >> 10), unsigned(s.layerBytes >> 10), unsigned(s.bitmapBytes >> 10), FreeKB()); report = now; frames = 0; worst = busy = 0; }
    if (used < 0.002) xsdk_thread_sleep(2);
  }
  xsdk_log_write("Henry Stickmin: end"); return 0;
}
