// main_xenon.cpp - console entry. xsdk titles start at int main(void) and show the vulkan4xenon splash first
// (vulkan4xenon/CLAUDE.md: "Every title starts with the xsdk_splash_show"; tests/main.c shows the layer's own entry).
// Not compiled against xsdk (repo unreachable from here). FILL markers are the only unknowns.
#include <cstdio>
#include <memory>

#include "game.h"
#include "platform_host.h"  // NullAudio until the xsdk audio backend exists

// FILL: umbrella/splash header for xsdk_splash_show and the vblank/time source. Candidates live in <xsdk>/include/xsdk/:
//       splash.h?, thread.h (xsdk_thread_sleep is used by vulkan4xenon's harness), present.h, display.h.
#include "xsdk/log.h"

namespace hs {
std::unique_ptr<IRenderer> CreateXenonVkRenderer();
bool XenonPollPad(PadState* out);
class XenonFs;  // defined in platform_xenon.cpp
std::unique_ptr<IFileSystem> CreateXenonFs();
}  // namespace hs

using namespace hs;

int main(void) {
  xsdk_log_write("Henry Stickmin port");
  // FILL: xsdk_splash_show();  (name from vulkan4xenon/CLAUDE.md; confirm signature in <xsdk>/include/xsdk/*.h)
  // vkCreateDevice shows the layer's boot logo itself; apps that skip the splash still must call it per the project rule.

  GameConfig cfg;
  cfg.gameRoot = "game:/baked/HenryFtC";             // FILL: "game:\" is the title's install root in vulkan4xenon's logs
                                                     //       (bench writes game:\vkbench_frames.csv); confirm the separator
  cfg.saveDir = "hdd1:/HenryStickmin";               // FILL: mount name + separator (see platform_xenon.cpp)
  auto renderer = CreateXenonVkRenderer();
  if (!renderer) { xsdk_log_write("renderer init failed"); return 1; }
  auto fs = CreateXenonFs();
  NullAudio audio;
  Game game(cfg, *renderer, audio, *fs);
  std::string err;
  if (!game.Init(&err)) { xsdk_log_write("game init failed: %s", err.c_str()); return 2; }

  InputMapper mapper;
  const double dt = 1.0 / 60.0;  // FILL: replace with measured frame time from xsdk's timer; present is FIFO (vsync) so 1/60 holds
  for (;;) {
    PadState pad;
    XenonPollPad(&pad);
    game.Update(mapper.Update(pad, dt), dt);
    game.Render();
  }
}
