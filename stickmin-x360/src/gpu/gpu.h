#pragma once
#include "vk.h"

#include "../ui.h"

// Draws what ui::Menu records with plain Vulkan 1.0, within what Vulkan4Xenon supports. The same code runs on a PC.
namespace gpu {

constexpr uint32_t kTurns = 2;  // frames the CPU may be ahead

struct Device { VkPhysicalDevice physical; VkDevice device; VkQueue queue; VkCommandPool pool; VkRenderPass pass; };
struct Stats { uint32_t corners, draws, loads, textures; uint64_t bytes; };

const char* init(const Device& d);  // null, or the call that failed
// Copies the frame's triangles and brings in the pictures it needs. The GPU must be done with the last frame of the
// same turn. menu may be null when the streams only hold plain triangles.
bool prepare(uint32_t turn, ui::Menu* menu, const ui::Stream* const* streams, int count);
// The picture behind ui::kFilm for the next frame prepared: BC1 blocks, multiples of 4 on each side.
void film(const uint8_t* blocks, uint32_t w, uint32_t h);
void draw(uint32_t turn, VkCommandBuffer c);  // inside the render pass
const char* error();
Stats stats();
extern void (*report)(const char* what, int code);

}  // namespace gpu
