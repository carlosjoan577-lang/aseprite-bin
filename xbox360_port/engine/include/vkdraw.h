// vkdraw.h - GPU back-end for the player's draw list on plain Vulkan 1.0, inside the subset vulkan4xenon implements
// (docs/SUPPORT.md). It owns no window: the host test hands it an offscreen image, the console a swapchain image.
#pragma once
#include <vulkan/vulkan.h>

#include <functional>
#include <string>
#include <unordered_map>
#include <vector>

#include "flashplayer.h"

namespace hs {

struct VkDrawConfig {
  VkPhysicalDevice phys = VK_NULL_HANDLE;
  VkDevice dev = VK_NULL_HANDLE;
  VkQueue queue = VK_NULL_HANDLE;
  uint32_t w = 1280, h = 720;
  VkFormat format = VK_FORMAT_B8G8R8A8_UNORM;
  VkImageLayout finalLayout = VK_IMAGE_LAYOUT_PRESENT_SRC_KHR;
  uint32_t samples = 4;                 // 1, 2 or 4
  uint32_t maxTiledDraws = 1500;        // more draws than this in the main pass: that frame falls back to 1 sample (a tiled pass
                                        // records into 1 MB of packets on the console and draws nothing past it)
  size_t meshBudget = 72u << 20, layerBudget = 24u << 20, bitmapBudget = 12u << 20;
  std::function<void(const char*)> log;
};

struct VkDrawStats { uint32_t draws = 0, layers = 0, layerHits = 0, meshUploads = 0, passes = 0, samples = 0; size_t meshBytes = 0, layerBytes = 0, bitmapBytes = 0; };

class VkDrawer {
 public:
  ~VkDrawer() { Shutdown(); }
  bool Init(const VkDrawConfig& c);
  int AddTarget(VkImage image);         // colour attachment of cfg.w x cfg.h; -1 on failure
  // Records and submits one frame. Waits for the previous one first, so everything it used can be reused.
  bool Draw(int target, const std::vector<DrawCmd>& cmds, float filterScale, VkSemaphore wait, VkSemaphore signal);
  bool WaitIdle();
  void Shutdown();
  const VkDrawStats& stats() const { return st_; }

 private:
  struct Buf { VkBuffer b = VK_NULL_HANDLE; VkDeviceMemory m = VK_NULL_HANDLE; uint8_t* p = nullptr; size_t size = 0; };
  struct Img { VkImage i = VK_NULL_HANDLE; VkDeviceMemory m = VK_NULL_HANDLE; VkImageView v = VK_NULL_HANDLE; VkDescriptorSet s = VK_NULL_HANDLE; uint32_t w = 0, h = 0; size_t bytes = 0; uint64_t frame = 0; };
  struct Layer { Img img; VkFramebuffer draw = VK_NULL_HANDLE, fx = VK_NULL_HANDLE; };       // a layer texture and the framebuffers that write it
  struct Shared { Img color, depth; uint64_t frame = 0; };                                                         // multisampled + depth attachments per layer size
  struct Run { uint32_t first, count; int32_t base; uint8_t kind; bool wide; uint16_t paint; };
  struct Mesh { ShapePack* pack = nullptr; uint16_t id = 0; int block = -1; uint32_t vb = 0, ib = 0; float c[2], s[2]; std::vector<Run> runs; };
  struct Block { Buf buf; size_t used = 0; uint64_t frame = 0; std::vector<uint64_t> keys; };
  struct Cached { Layer* l = nullptr; int x = 0, y = 0; uint32_t w = 0, h = 0; uint64_t frame = 0; };
  struct Push { float x[4], y[4], mul[4], add[4], gx[4], gy[4], p[4]; };
  struct Target { VkImageView v; VkFramebuffer fb[2]; };
  struct Ctx { float w, h, ox, oy; int ms; };                                                  // pass being recorded
  enum Kind : uint8_t { kSolid, kLinear, kRadial, kBitmap, kLayer, kKinds };
  enum Mode : uint8_t { kPlain, kTest, kWrite, kModes };

  bool Ok(const char* what, VkResult r);
  void Log(const char* s) { if (cfg_.log) cfg_.log(s); }
  uint32_t MemType(uint32_t bits, bool host) const;
  bool MakeBuf(size_t size, VkBufferUsageFlags use, Buf* b);
  void FreeBuf(Buf* b);
  bool MakeImg(uint32_t w, uint32_t h, VkFormat f, VkImageUsageFlags use, VkSampleCountFlagBits s, bool set, Img* o);
  void FreeImg(Img* i);
  bool MakePass(VkSampleCountFlagBits s, VkImageLayout fin, VkRenderPass* p);
  bool MakeFb(VkRenderPass p, std::initializer_list<VkImageView> v, uint32_t w, uint32_t h, VkFramebuffer* f);
  VkPipeline MakePipe(VkRenderPass rp, VkSampleCountFlagBits s, const char* vs, const char* fs, Mode m, bool blend);
  VkShaderModule Module(const char* name);
  Shared* SharedFor(uint32_t w, uint32_t h, int ms);
  Layer* GetLayer(uint32_t w, uint32_t h);
  void DropLayer(Layer* l);
  void Reclaim();
  void Barrier(VkImage i, VkImageLayout a, VkImageLayout b);
  bool Upload(Img& i, uint32_t y, uint32_t w, uint32_t h, const uint8_t* rgba, bool first);

  Mesh* GetMesh(ShapePack* p, uint16_t id);
  int GetRamp(const Paint& p);
  Img* GetBitmap(ShapePack* p, uint16_t id);
  void Prepare(const std::vector<DrawCmd>& c);
  size_t LayerEnd(const std::vector<DrawCmd>& c, size_t i) const;
  void RenderLayer(const std::vector<DrawCmd>& c, size_t b, size_t e, float z);
  void Record(const std::vector<DrawCmd>& c, size_t b, size_t e, const Ctx& x);
  void Fx(Layer* dst, VkPipeline p, const Img& a, const Img* b, uint32_t w, uint32_t h, Push& q);
  Layer* Blur(Layer* src, uint32_t w, uint32_t h, float bx, float by, int passes, bool freeSrc);
  void Begin(VkRenderPass rp, VkFramebuffer fb, uint32_t w, uint32_t h);
  void SetArea(uint32_t w, uint32_t h);
  void DrawShape(const DrawCmd& c, const Ctx& x, Mode m);
  void DrawQuad(const float box[4], const Ctx& x, VkPipeline p, const Img* t, Push& q);
  void Bind(VkPipeline p);
  void BindSet(uint32_t slot, VkDescriptorSet s);
  void Stencil(uint32_t cmp, uint32_t write, uint32_t ref);

  VkDrawConfig cfg_;
  VkDrawStats st_;
  bool ok_ = false, pending_ = false, tight_ = false;                                           // tight_: an allocation failed this frame
  uint64_t frame_ = 0;
  VkCommandPool pool_ = VK_NULL_HANDLE;
  VkCommandBuffer cmd_ = VK_NULL_HANDLE;
  VkFence fence_ = VK_NULL_HANDLE;
  VkSampler samp_ = VK_NULL_HANDLE;
  VkDescriptorSetLayout setl_ = VK_NULL_HANDLE;
  VkDescriptorPool dpool_ = VK_NULL_HANDLE;
  VkPipelineLayout lay_ = VK_NULL_HANDLE;
  VkRenderPass rpMain_[2]{}, rpLayer_ = VK_NULL_HANDLE, rpFx_ = VK_NULL_HANDLE;                 // [0] = 1 sample, [1] = cfg.samples
  VkPipeline pipes_[2][kKinds][kModes]{}, fxBlur_ = VK_NULL_HANDLE, fxGlow_ = VK_NULL_HANDLE, fxMatrix_ = VK_NULL_HANDLE;
  std::unordered_map<std::string, VkShaderModule> mods_;
  std::vector<Target> targets_;
  std::unordered_map<uint64_t, Shared> shared_;
  std::unordered_map<uint64_t, std::vector<Layer*>> free_;
  std::vector<std::unique_ptr<Layer>> layers_;
  std::unordered_map<uint64_t, Cached> cache_;
  std::unordered_map<size_t, Cached> done_;                                              // LayerBegin index -> its finished texture, this frame
  std::unordered_map<uint64_t, Mesh> mesh_;
  std::vector<Block> blocks_;
  std::unordered_map<const Paint*, int> ramps_;
  std::unordered_map<uint64_t, Img> bitmaps_;
  Img ramp_;
  bool rampInit_ = false;
  Buf quad_;
  std::vector<Buf> trash_;                                                                      // staging, freed once the frame is done
  VkPipeline curPipe_ = VK_NULL_HANDLE;
  VkDescriptorSet curSet_[2]{};
  VkBuffer curVb_ = VK_NULL_HANDLE; VkDeviceSize curVo_ = 0;
  uint32_t curSt_[3]{};
};

}  // namespace hs
