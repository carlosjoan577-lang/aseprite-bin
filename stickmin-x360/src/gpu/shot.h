#pragma once
#include "../ui.h"

namespace gpu {
const char* shot(ui::Menu& menu, draw::Target& t, const ui::Stream* instead = nullptr);  // null, or what went wrong
}  // namespace gpu
