#pragma once
#include "draw.h"

// Shows finished frames through Vulkan4Xenon: each one is uploaded, copied to a texture and drawn over the screen.
namespace video {
const char* init();  // null, or what went wrong; the log has the details
void present(const draw::Target& t);
}  // namespace video
