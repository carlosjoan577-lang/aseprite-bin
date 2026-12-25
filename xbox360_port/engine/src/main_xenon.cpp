// main_xenon.cpp - console entry (xsdk titles start at main(void); xenosworks/xsdk samples/*/main.c).
// Built by Makefile.xenon against xsdk + vulkan4xenon. Not run on a console from this container.
#include <cstdio>
#include <memory>
#include <string>

#include "game.h"
#include "platform_host.h"  // NullAudio fallback
#include "xsdk/log.h"

namespace hs {
std::unique_ptr<IRenderer> CreateXenonVkRenderer();
bool XenonPollPad(PadState* out);
std::unique_ptr<IFileSystem> CreateXenonFs();
std::unique_ptr<IAudio> CreateXenonAudio(IFileSystem& fs);
}  // namespace hs

using namespace hs;

int main(void) {
  xsdk_log_write("Henry Stickmin port");
  // No xsdk_splash_show: vkCreateDevice takes the GPU from XAM and shows the vulkan4xenon boot logo itself
  // (vulkan4xenon docs/SUPPORT.md, Device), which is what its CLAUDE.md "every title starts with the splash" asks for.
  GameConfig cfg;
  cfg.gameRoot = "game:/HenryFtC";     // baked/HenryFtC copied beside the .xex ("game:" = launch folder, xsdk docs/GUIDE.md)
  cfg.saveDir = "hdd:/HenryStickmin";  // hard disk data partition; usb0:/HenryStickmin is the alternative
  auto renderer = CreateXenonVkRenderer();
  if (!renderer) { xsdk_log_write("renderer init failed"); return 1; }
  auto fs = CreateXenonFs();
  auto audio = CreateXenonAudio(*fs);
  NullAudio silent;
  if (!audio) xsdk_log_write("audio init failed; running silent");
  Game game(cfg, *renderer, audio ? *audio : static_cast<IAudio&>(silent), *fs);
  std::string err;
  if (!game.Init(&err)) { xsdk_log_write("game init failed: %s", err.c_str()); return 2; }

  InputMapper mapper;
  const double dt = 1.0 / 60.0;  // FIFO present (60 Hz vblank) paces the loop; no sleeps (xsdk docs: sleeps run long)
  for (;;) {
    PadState pad;
    XenonPollPad(&pad);
    game.Update(mapper.Update(pad, dt), dt);
    game.Render();
  }
}
