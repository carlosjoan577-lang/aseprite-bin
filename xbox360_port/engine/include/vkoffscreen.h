// vkoffscreen.h - host-only: runs the GPU back-end on any desktop Vulkan driver (lavapipe in CI) into an image and reads it back.
#pragma once
#include <cstdio>
#include <cstring>

#include "vkdraw.h"

namespace hs {
class OffscreenVk {
 public:
  ~OffscreenVk() { Close(); }
  bool Render(const std::vector<DrawCmd>& c, int w, int h, std::vector<uint8_t>* rgba) {
    if (!dev_ && !Open(uint32_t(w), uint32_t(h))) return false;
    if (!dr_.Draw(tgt_, c, 1, VK_NULL_HANDLE, VK_NULL_HANDLE) || !dr_.WaitIdle()) return false;
    VkCommandBufferBeginInfo bi{}; bi.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO; vkBeginCommandBuffer(cb_, &bi);
    VkBufferImageCopy r{}; r.imageSubresource = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1}; r.imageExtent = {uint32_t(w), uint32_t(h), 1}; vkCmdCopyImageToBuffer(cb_, img_, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, buf_, 1, &r); vkEndCommandBuffer(cb_);
    VkSubmitInfo si{}; si.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO; si.commandBufferCount = 1; si.pCommandBuffers = &cb_; vkQueueSubmit(q_, 1, &si, VK_NULL_HANDLE); vkQueueWaitIdle(q_);
    rgba->resize(size_t(w) * size_t(h) * 4); for (size_t i = 0; i < rgba->size(); i += 4) { (*rgba)[i] = map_[i + 2]; (*rgba)[i + 1] = map_[i + 1]; (*rgba)[i + 2] = map_[i]; (*rgba)[i + 3] = 255; }
    return true;
  }
  const VkDrawStats& stats() const { return dr_.stats(); }

 private:
  uint32_t Type(uint32_t bits, VkMemoryPropertyFlags f) { VkPhysicalDeviceMemoryProperties m; vkGetPhysicalDeviceMemoryProperties(ph_, &m); for (uint32_t i = 0; i < m.memoryTypeCount; ++i) if ((bits >> i & 1) && (m.memoryTypes[i].propertyFlags & f) == f) return i; return 0; }
  bool Open(uint32_t w, uint32_t h) {
    VkApplicationInfo ai{}; ai.sType = VK_STRUCTURE_TYPE_APPLICATION_INFO; ai.apiVersion = VK_API_VERSION_1_0; VkInstanceCreateInfo ii{}; ii.sType = VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO; ii.pApplicationInfo = &ai;
    if (vkCreateInstance(&ii, nullptr, &in_)) return false; uint32_t n = 1; vkEnumeratePhysicalDevices(in_, &n, &ph_); if (!n) return false;
    const float pr = 1; VkDeviceQueueCreateInfo qi{}; qi.sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO; qi.queueCount = 1; qi.pQueuePriorities = &pr; VkDeviceCreateInfo di{}; di.sType = VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO; di.queueCreateInfoCount = 1; di.pQueueCreateInfos = &qi;
    if (vkCreateDevice(ph_, &di, nullptr, &dev_)) return false; vkGetDeviceQueue(dev_, 0, 0, &q_);
    VkImageCreateInfo ci{}; ci.sType = VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO; ci.imageType = VK_IMAGE_TYPE_2D; ci.format = VK_FORMAT_B8G8R8A8_UNORM; ci.extent = {w, h, 1}; ci.mipLevels = ci.arrayLayers = 1; ci.samples = VK_SAMPLE_COUNT_1_BIT; ci.usage = VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VK_IMAGE_USAGE_TRANSFER_SRC_BIT; vkCreateImage(dev_, &ci, nullptr, &img_);
    VkMemoryRequirements r; vkGetImageMemoryRequirements(dev_, img_, &r); VkMemoryAllocateInfo ma{}; ma.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO; ma.allocationSize = r.size; ma.memoryTypeIndex = Type(r.memoryTypeBits, 0); vkAllocateMemory(dev_, &ma, nullptr, &im_); vkBindImageMemory(dev_, img_, im_, 0);
    VkBufferCreateInfo b{}; b.sType = VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO; b.size = VkDeviceSize(w) * h * 4; b.usage = VK_BUFFER_USAGE_TRANSFER_DST_BIT; vkCreateBuffer(dev_, &b, nullptr, &buf_); vkGetBufferMemoryRequirements(dev_, buf_, &r); ma.allocationSize = r.size; ma.memoryTypeIndex = Type(r.memoryTypeBits, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT); vkAllocateMemory(dev_, &ma, nullptr, &bm_); vkBindBufferMemory(dev_, buf_, bm_, 0); void* p; vkMapMemory(dev_, bm_, 0, VK_WHOLE_SIZE, 0, &p); map_ = static_cast<uint8_t*>(p);
    VkCommandPoolCreateInfo pi{}; pi.sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO; pi.flags = VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT; vkCreateCommandPool(dev_, &pi, nullptr, &cp_); VkCommandBufferAllocateInfo ca{}; ca.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO; ca.commandPool = cp_; ca.commandBufferCount = 1; vkAllocateCommandBuffers(dev_, &ca, &cb_);
    VkDrawConfig c; c.phys = ph_; c.dev = dev_; c.queue = q_; c.w = w; c.h = h; c.finalLayout = VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL; c.log = [](const char* s) { std::fprintf(stderr, "%s\n", s); };
    return dr_.Init(c) && (tgt_ = dr_.AddTarget(img_)) >= 0;
  }
  void Close() { if (!dev_) return; dr_.Shutdown(); vkDestroyCommandPool(dev_, cp_, nullptr); vkDestroyBuffer(dev_, buf_, nullptr); vkFreeMemory(dev_, bm_, nullptr); vkDestroyImage(dev_, img_, nullptr); vkFreeMemory(dev_, im_, nullptr); vkDestroyDevice(dev_, nullptr); vkDestroyInstance(in_, nullptr); dev_ = VK_NULL_HANDLE; }
  VkInstance in_ = VK_NULL_HANDLE; VkPhysicalDevice ph_ = VK_NULL_HANDLE; VkDevice dev_ = VK_NULL_HANDLE; VkQueue q_ = VK_NULL_HANDLE; VkImage img_ = VK_NULL_HANDLE; VkDeviceMemory im_ = VK_NULL_HANDLE, bm_ = VK_NULL_HANDLE; VkBuffer buf_ = VK_NULL_HANDLE; uint8_t* map_ = nullptr; VkCommandPool cp_ = VK_NULL_HANDLE; VkCommandBuffer cb_ = VK_NULL_HANDLE; int tgt_ = -1;
  VkDrawer dr_;
};
}  // namespace hs
