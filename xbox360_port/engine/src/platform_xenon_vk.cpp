// platform_xenon_vk.cpp - the console's window: a vulkan4xenon device, its 1280x720 swapchain on the display plane, and VkDrawer
// drawing into it. Calls and limits from vulkan4xenon's docs/SUPPORT.md and tests/harness.c.
#include <vulkan/vulkan.h>
#include <vulkan4xenon.h>

#include <memory>

#include "vkdraw.h"
#include "video_xenon.h"
#include "xsdk/log.h"

namespace hs {
namespace {
constexpr uint32_t kW = 1280, kH = 720, kMaxImages = 4;
bool Ok(const char* what, VkResult r) { if (r == VK_SUCCESS) return true; xsdk_log_write("video: %s failed (%d)", what, int(r)); return false; }

class Video final : public IVideo {
 public:
  bool Init();
  bool Present(const std::vector<DrawCmd>& cmds) override {
    uint32_t i = 0; if (!drawer_.WaitIdle()) return false;  // semaphores are free again once the last frame is done
    if (!Ok("acquire", vkAcquireNextImageKHR(dev_, swap_, UINT64_MAX, acquired_, VK_NULL_HANDLE, &i))) return false;
    if (!drawer_.Draw(target_[i], cmds, 1, acquired_, drawn_)) return false;
    VkPresentInfoKHR p{}; p.sType = VK_STRUCTURE_TYPE_PRESENT_INFO_KHR; p.waitSemaphoreCount = 1; p.pWaitSemaphores = &drawn_; p.swapchainCount = 1; p.pSwapchains = &swap_; p.pImageIndices = &i;
    return Ok("present", vkQueuePresentKHR(queue_, &p));
  }
  const VkDrawStats& stats() const override { return drawer_.stats(); }

 private:
  VkInstance inst_ = VK_NULL_HANDLE; VkPhysicalDevice phys_ = VK_NULL_HANDLE; VkDevice dev_ = VK_NULL_HANDLE; VkQueue queue_ = VK_NULL_HANDLE; VkSurfaceKHR surface_ = VK_NULL_HANDLE; VkSwapchainKHR swap_ = VK_NULL_HANDLE; VkSemaphore acquired_ = VK_NULL_HANDLE, drawn_ = VK_NULL_HANDLE;
  int target_[kMaxImages]{};
  VkDrawer drawer_;
};

bool Video::Init() {
  const char* ie[] = {VK_KHR_SURFACE_EXTENSION_NAME, VK_KHR_DISPLAY_EXTENSION_NAME}; const char* de[] = {VK_KHR_SWAPCHAIN_EXTENSION_NAME};
  VkApplicationInfo app{}; app.sType = VK_STRUCTURE_TYPE_APPLICATION_INFO; app.pApplicationName = "HenryStickmin"; app.apiVersion = VK_API_VERSION_1_0;
  VkInstanceCreateInfo ic{}; ic.sType = VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO; ic.pApplicationInfo = &app; ic.enabledExtensionCount = 2; ic.ppEnabledExtensionNames = ie;
  uint32_t n = 1; if (!Ok("instance", vkCreateInstance(&ic, nullptr, &inst_)) || !Ok("physical device", vkEnumeratePhysicalDevices(inst_, &n, &phys_))) return false;
  const float prio = 1; VkDeviceQueueCreateInfo qi{}; qi.sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO; qi.queueCount = 1; qi.pQueuePriorities = &prio;
  VkDeviceCreateInfo dc{}; dc.sType = VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO; dc.queueCreateInfoCount = 1; dc.pQueueCreateInfos = &qi; dc.enabledExtensionCount = 1; dc.ppEnabledExtensionNames = de;
  if (!Ok("device", vkCreateDevice(phys_, &dc, nullptr, &dev_))) return false;
  vkGetDeviceQueue(dev_, 0, 0, &queue_);
  VkDisplayPropertiesKHR disp; n = 1; if (!Ok("display", vkGetPhysicalDeviceDisplayPropertiesKHR(phys_, &n, &disp))) return false;
  VkDisplayModePropertiesKHR mode; n = 1; if (!Ok("display mode", vkGetDisplayModePropertiesKHR(phys_, disp.display, &n, &mode))) return false;
  VkDisplaySurfaceCreateInfoKHR si{}; si.sType = VK_STRUCTURE_TYPE_DISPLAY_SURFACE_CREATE_INFO_KHR; si.displayMode = mode.displayMode; si.transform = VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR; si.alphaMode = VK_DISPLAY_PLANE_ALPHA_OPAQUE_BIT_KHR; si.imageExtent = mode.parameters.visibleRegion;
  if (!Ok("surface", vkCreateDisplayPlaneSurfaceKHR(inst_, &si, nullptr, &surface_))) return false;
  VkSwapchainCreateInfoKHR sc{}; sc.sType = VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR; sc.surface = surface_; sc.minImageCount = 2; sc.imageFormat = VK_FORMAT_B8G8R8A8_UNORM; sc.imageColorSpace = VK_COLOR_SPACE_SRGB_NONLINEAR_KHR; sc.imageExtent = {kW, kH}; sc.imageArrayLayers = 1; sc.imageUsage = VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT; sc.preTransform = VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR; sc.compositeAlpha = VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR; sc.presentMode = VK_PRESENT_MODE_FIFO_KHR; sc.clipped = VK_TRUE;
  VkImage img[kMaxImages]; n = kMaxImages; if (!Ok("swapchain", vkCreateSwapchainKHR(dev_, &sc, nullptr, &swap_)) || !Ok("swapchain images", vkGetSwapchainImagesKHR(dev_, swap_, &n, img))) return false;
  VkSemaphoreCreateInfo sm{}; sm.sType = VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO; if (!Ok("semaphore", vkCreateSemaphore(dev_, &sm, nullptr, &acquired_)) || !Ok("semaphore", vkCreateSemaphore(dev_, &sm, nullptr, &drawn_))) return false;
  VkDrawConfig c; c.phys = phys_; c.dev = dev_; c.queue = queue_; c.w = kW; c.h = kH; c.log = [](const char* s) { xsdk_log_write("%s", s); };
  if (!drawer_.Init(c)) return false;
  for (uint32_t i = 0; i < n; ++i) if ((target_[i] = drawer_.AddTarget(img[i])) < 0) return false;
  return true;
}
}  // namespace
std::unique_ptr<IVideo> CreateXenonVideo() { auto v = std::make_unique<Video>(); if (!v->Init()) return nullptr; return v; }
}  // namespace hs
