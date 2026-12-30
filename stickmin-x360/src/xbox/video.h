#pragma once
#include "../ui.h"

// Shows finished frames through Vulkan4Xenon, drawn by src/gpu.
namespace video {
const char* init();  // null, or what went wrong; the log has the details
// menu may be null when the streams only hold plain triangles; back: red, green, blue, alpha
void present(ui::Menu* menu, const ui::Stream* const* streams, int count, const float* back);
}  // namespace video
