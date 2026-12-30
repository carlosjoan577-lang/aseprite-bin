// vkdraw.cpp - see vkdraw.h. Layers with filters are drawn to textures before the main pass, so the main pass is a single render
// pass (stencil and multisampling stay in eDRAM on the console); finished layers are cached while their content does not change.
#include "vkdraw.h"

#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstring>

extern "C" {
#include "hs_shaders.h"
}

namespace hs {
namespace {
constexpr uint32_t kRampRows = 1024;
constexpr size_t kBlock = 4u << 20;
constexpr VkFormat kDepth = VK_FORMAT_D24_UNORM_S8_UINT;
struct Vtx { int16_t x, y; uint8_t c[4]; };
static_assert(sizeof(Vtx) == 8);
struct Hash { uint64_t h = 1469598103934665603ull; void Add(const void* p, size_t n) { auto* b = static_cast<const uint8_t*>(p); for (size_t i = 0; i < n; ++i) h = (h ^ b[i]) * 1099511628211ull; } template <class T> void Val(const T& v) { Add(&v, sizeof v); } };
uint32_t SizeClass(uint32_t v) { static const uint32_t k[] = {64, 128, 192, 256, 384, 512, 768, 1024, 1408, 2048, 4096}; for (uint32_t c : k) if (v <= c) return c; return 4096; }
uint64_t Key(const ShapePack* p, uint16_t id) { return (uint64_t(reinterpret_cast<uintptr_t>(p)) << 16) ^ id; }
void Set4(float* o, float a, float b, float c, float d) { o[0] = a; o[1] = b; o[2] = c; o[3] = d; }
}  // namespace

bool VkDrawer::Ok(const char* what, VkResult r) { if (r == VK_SUCCESS) return true; char b[128]; std::snprintf(b, sizeof b, "vkdraw: %s failed (%d)", what, int(r)); Log(b); return false; }

uint32_t VkDrawer::MemType(uint32_t bits, bool host) const {
  VkPhysicalDeviceMemoryProperties mp; vkGetPhysicalDeviceMemoryProperties(cfg_.phys, &mp);
  const VkMemoryPropertyFlags want = host ? VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT : VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT;
  for (uint32_t i = 0; i < mp.memoryTypeCount; ++i) if ((bits >> i & 1) && (mp.memoryTypes[i].propertyFlags & want) == want) return i;
  for (uint32_t i = 0; i < mp.memoryTypeCount; ++i) if (bits >> i & 1) return i;
  return 0;
}
bool VkDrawer::MakeBuf(size_t size, VkBufferUsageFlags use, Buf* b) {
  VkBufferCreateInfo bi{}; bi.sType = VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO; bi.size = size; bi.usage = use;
  if (!Ok("buffer", vkCreateBuffer(cfg_.dev, &bi, nullptr, &b->b))) return false;
  VkMemoryRequirements r; vkGetBufferMemoryRequirements(cfg_.dev, b->b, &r);
  VkMemoryAllocateInfo ai{}; ai.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO; ai.allocationSize = r.size; ai.memoryTypeIndex = MemType(r.memoryTypeBits, true);
  void* p = nullptr;
  if (!Ok("buffer memory", vkAllocateMemory(cfg_.dev, &ai, nullptr, &b->m)) || !Ok("bind buffer", vkBindBufferMemory(cfg_.dev, b->b, b->m, 0)) || !Ok("map", vkMapMemory(cfg_.dev, b->m, 0, VK_WHOLE_SIZE, 0, &p))) { FreeBuf(b); return false; }
  b->p = static_cast<uint8_t*>(p); b->size = size; return true;
}
void VkDrawer::FreeBuf(Buf* b) { if (b->p) vkUnmapMemory(cfg_.dev, b->m); if (b->b) vkDestroyBuffer(cfg_.dev, b->b, nullptr); if (b->m) vkFreeMemory(cfg_.dev, b->m, nullptr); *b = Buf(); }

bool VkDrawer::MakeImg(uint32_t w, uint32_t h, VkFormat f, VkImageUsageFlags use, VkSampleCountFlagBits s, bool set, Img* o) {
  VkImageCreateInfo ii{}; ii.sType = VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO; ii.imageType = VK_IMAGE_TYPE_2D; ii.format = f; ii.extent = {w, h, 1}; ii.mipLevels = ii.arrayLayers = 1; ii.samples = s; ii.tiling = VK_IMAGE_TILING_OPTIMAL; ii.usage = use;
  if (!Ok("image", vkCreateImage(cfg_.dev, &ii, nullptr, &o->i))) return false;
  VkMemoryRequirements r; vkGetImageMemoryRequirements(cfg_.dev, o->i, &r);
  VkMemoryAllocateInfo ai{}; ai.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO; ai.allocationSize = r.size; ai.memoryTypeIndex = MemType(r.memoryTypeBits, false);
  if (!Ok("image memory", vkAllocateMemory(cfg_.dev, &ai, nullptr, &o->m)) || !Ok("bind image", vkBindImageMemory(cfg_.dev, o->i, o->m, 0))) { FreeImg(o); return false; }
  VkImageViewCreateInfo vi{}; vi.sType = VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO; vi.image = o->i; vi.viewType = VK_IMAGE_VIEW_TYPE_2D; vi.format = f;
  vi.subresourceRange = {f == kDepth ? VkImageAspectFlags(VK_IMAGE_ASPECT_DEPTH_BIT | VK_IMAGE_ASPECT_STENCIL_BIT) : VkImageAspectFlags(VK_IMAGE_ASPECT_COLOR_BIT), 0, 1, 0, 1};
  if (!Ok("view", vkCreateImageView(cfg_.dev, &vi, nullptr, &o->v))) { FreeImg(o); return false; }
  o->w = w; o->h = h; o->bytes = size_t(r.size);
  if (!set) return true;
  VkDescriptorSetAllocateInfo da{}; da.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO; da.descriptorPool = dpool_; da.descriptorSetCount = 1; da.pSetLayouts = &setl_;
  if (!Ok("descriptor set", vkAllocateDescriptorSets(cfg_.dev, &da, &o->s))) { FreeImg(o); return false; }
  VkDescriptorImageInfo di{samp_, o->v, VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL};
  VkWriteDescriptorSet wr{}; wr.sType = VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET; wr.dstSet = o->s; wr.descriptorCount = 1; wr.descriptorType = VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER; wr.pImageInfo = &di;
  vkUpdateDescriptorSets(cfg_.dev, 1, &wr, 0, nullptr); return true;
}
void VkDrawer::FreeImg(Img* i) { if (i->s) vkFreeDescriptorSets(cfg_.dev, dpool_, 1, &i->s); if (i->v) vkDestroyImageView(cfg_.dev, i->v, nullptr); if (i->i) vkDestroyImage(cfg_.dev, i->i, nullptr); if (i->m) vkFreeMemory(cfg_.dev, i->m, nullptr); *i = Img(); }

// Colour (+ resolve) + depth/stencil, everything cleared.
bool VkDrawer::MakePass(VkSampleCountFlagBits s, VkImageLayout fin, VkRenderPass* p) {
  const bool ms = s != VK_SAMPLE_COUNT_1_BIT; VkAttachmentDescription a[3]{};
  a[0].format = cfg_.format; a[0].samples = s; a[0].loadOp = VK_ATTACHMENT_LOAD_OP_CLEAR; a[0].storeOp = ms ? VK_ATTACHMENT_STORE_OP_DONT_CARE : VK_ATTACHMENT_STORE_OP_STORE; a[0].stencilLoadOp = VK_ATTACHMENT_LOAD_OP_DONT_CARE; a[0].stencilStoreOp = VK_ATTACHMENT_STORE_OP_DONT_CARE; a[0].finalLayout = ms ? VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL : fin;
  a[1].format = kDepth; a[1].samples = s; a[1].loadOp = a[1].stencilLoadOp = VK_ATTACHMENT_LOAD_OP_CLEAR; a[1].storeOp = a[1].stencilStoreOp = VK_ATTACHMENT_STORE_OP_DONT_CARE; a[1].finalLayout = VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL;
  a[2] = a[0]; a[2].samples = VK_SAMPLE_COUNT_1_BIT; a[2].loadOp = VK_ATTACHMENT_LOAD_OP_DONT_CARE; a[2].storeOp = VK_ATTACHMENT_STORE_OP_STORE; a[2].finalLayout = fin;
  VkAttachmentReference c{0, VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL}, d{1, VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL}, r{2, VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL};
  VkSubpassDescription sp{}; sp.pipelineBindPoint = VK_PIPELINE_BIND_POINT_GRAPHICS; sp.colorAttachmentCount = 1; sp.pColorAttachments = &c; sp.pDepthStencilAttachment = &d; sp.pResolveAttachments = ms ? &r : nullptr;
  const VkPipelineStageFlags out = VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT | VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT, in = VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT;
  const VkAccessFlags wa = VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT | VK_ACCESS_COLOR_ATTACHMENT_READ_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT;
  VkSubpassDependency dep[2] = {{VK_SUBPASS_EXTERNAL, 0, out | in, out | in, wa | VK_ACCESS_SHADER_READ_BIT, wa | VK_ACCESS_SHADER_READ_BIT, 0}, {0, VK_SUBPASS_EXTERNAL, out, out | in, wa, wa | VK_ACCESS_SHADER_READ_BIT, 0}};
  VkRenderPassCreateInfo ri{}; ri.sType = VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO; ri.attachmentCount = ms ? 3 : 2; ri.pAttachments = a; ri.subpassCount = 1; ri.pSubpasses = &sp; ri.dependencyCount = 2; ri.pDependencies = dep;
  return Ok("render pass", vkCreateRenderPass(cfg_.dev, &ri, nullptr, p));
}
bool VkDrawer::MakeFb(VkRenderPass p, std::initializer_list<VkImageView> v, uint32_t w, uint32_t h, VkFramebuffer* f) {
  VkFramebufferCreateInfo fi{}; fi.sType = VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO; fi.renderPass = p; fi.attachmentCount = uint32_t(v.size()); fi.pAttachments = v.begin(); fi.width = w; fi.height = h; fi.layers = 1;
  return Ok("framebuffer", vkCreateFramebuffer(cfg_.dev, &fi, nullptr, f));
}
VkShaderModule VkDrawer::Module(const char* n) {
  auto it = mods_.find(n); if (it != mods_.end()) return it->second;
  struct E { const char* n; const uint32_t* w; size_t b; }; static const E e[] = {{"shape", shape_vert_spirv, SHAPE_VERT_SPIRV_BYTES}, {"paint", paint_vert_spirv, PAINT_VERT_SPIRV_BYTES}, {"solid", solid_frag_spirv, SOLID_FRAG_SPIRV_BYTES}, {"linear", linear_frag_spirv, LINEAR_FRAG_SPIRV_BYTES}, {"radial", radial_frag_spirv, RADIAL_FRAG_SPIRV_BYTES}, {"bitmap", bitmap_frag_spirv, BITMAP_FRAG_SPIRV_BYTES}, {"layer", layer_frag_spirv, LAYER_FRAG_SPIRV_BYTES}, {"mask", mask_frag_spirv, MASK_FRAG_SPIRV_BYTES}, {"blur", blur_frag_spirv, BLUR_FRAG_SPIRV_BYTES}, {"glow", glow_frag_spirv, GLOW_FRAG_SPIRV_BYTES}, {"matrix", matrix_frag_spirv, MATRIX_FRAG_SPIRV_BYTES}};
  VkShaderModule m = VK_NULL_HANDLE; for (const E& x : e) if (!std::strcmp(x.n, n)) { VkShaderModuleCreateInfo mi{}; mi.sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO; mi.codeSize = x.b; mi.pCode = x.w; Ok(n, vkCreateShaderModule(cfg_.dev, &mi, nullptr, &m)); }
  return mods_[n] = m;
}
VkPipeline VkDrawer::MakePipe(VkRenderPass rp, VkSampleCountFlagBits s, const char* vs, const char* fs, Mode m, bool blend) {
  VkPipelineShaderStageCreateInfo st[2]{}; for (int i = 0; i < 2; ++i) { st[i].sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO; st[i].pName = "main"; } st[0].stage = VK_SHADER_STAGE_VERTEX_BIT; st[0].module = Module(vs); st[1].stage = VK_SHADER_STAGE_FRAGMENT_BIT; st[1].module = Module(fs);
  if (!st[0].module || !st[1].module) return VK_NULL_HANDLE;
  VkVertexInputBindingDescription vb{0, sizeof(Vtx), VK_VERTEX_INPUT_RATE_VERTEX}; VkVertexInputAttributeDescription va[2] = {{0, 0, VK_FORMAT_R16G16_SNORM, 0}, {1, 0, VK_FORMAT_R8G8B8A8_UNORM, 4}};
  VkPipelineVertexInputStateCreateInfo vi{}; vi.sType = VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO; vi.vertexBindingDescriptionCount = 1; vi.pVertexBindingDescriptions = &vb; vi.vertexAttributeDescriptionCount = 2; vi.pVertexAttributeDescriptions = va;
  VkPipelineInputAssemblyStateCreateInfo ia{}; ia.sType = VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO; ia.topology = VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST;
  VkPipelineViewportStateCreateInfo vp{}; vp.sType = VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO; vp.viewportCount = vp.scissorCount = 1;
  VkPipelineRasterizationStateCreateInfo rs{}; rs.sType = VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO; rs.polygonMode = VK_POLYGON_MODE_FILL; rs.cullMode = VK_CULL_MODE_NONE; rs.lineWidth = 1;
  VkPipelineMultisampleStateCreateInfo ms{}; ms.sType = VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO; ms.rasterizationSamples = s;
  VkPipelineDepthStencilStateCreateInfo ds{}; ds.sType = VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO; ds.depthCompareOp = VK_COMPARE_OP_ALWAYS; ds.stencilTestEnable = m != kPlain;
  ds.front = {VK_STENCIL_OP_KEEP, m == kWrite ? VK_STENCIL_OP_REPLACE : VK_STENCIL_OP_KEEP, VK_STENCIL_OP_KEEP, VK_COMPARE_OP_EQUAL, 0xFF, 0xFF, 0}; ds.back = ds.front;
  VkPipelineColorBlendAttachmentState ba{}; ba.blendEnable = blend; ba.srcColorBlendFactor = ba.srcAlphaBlendFactor = VK_BLEND_FACTOR_ONE; ba.dstColorBlendFactor = ba.dstAlphaBlendFactor = VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA; ba.colorWriteMask = m == kWrite ? 0 : 0xF;
  VkPipelineColorBlendStateCreateInfo cb{}; cb.sType = VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO; cb.attachmentCount = 1; cb.pAttachments = &ba;
  VkDynamicState dy[5] = {VK_DYNAMIC_STATE_VIEWPORT, VK_DYNAMIC_STATE_SCISSOR, VK_DYNAMIC_STATE_STENCIL_COMPARE_MASK, VK_DYNAMIC_STATE_STENCIL_WRITE_MASK, VK_DYNAMIC_STATE_STENCIL_REFERENCE};
  VkPipelineDynamicStateCreateInfo di{}; di.sType = VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO; di.dynamicStateCount = m == kPlain ? 2 : 5; di.pDynamicStates = dy;
  VkGraphicsPipelineCreateInfo gp{}; gp.sType = VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO; gp.stageCount = 2; gp.pStages = st; gp.pVertexInputState = &vi; gp.pInputAssemblyState = &ia; gp.pViewportState = &vp; gp.pRasterizationState = &rs; gp.pMultisampleState = &ms; gp.pDepthStencilState = &ds; gp.pColorBlendState = &cb; gp.pDynamicState = &di; gp.layout = lay_; gp.renderPass = rp;
  VkPipeline p = VK_NULL_HANDLE; Ok(fs, vkCreateGraphicsPipelines(cfg_.dev, VK_NULL_HANDLE, 1, &gp, nullptr, &p)); return p;
}

bool VkDrawer::Init(const VkDrawConfig& c) {
  cfg_ = c; VkDevice d = cfg_.dev;
  VkCommandPoolCreateInfo pi{}; pi.sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO; pi.flags = VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT;
  if (!Ok("command pool", vkCreateCommandPool(d, &pi, nullptr, &pool_))) return false;
  VkCommandBufferAllocateInfo ca{}; ca.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO; ca.commandPool = pool_; ca.level = VK_COMMAND_BUFFER_LEVEL_PRIMARY; ca.commandBufferCount = 1;
  VkFenceCreateInfo fi{}; fi.sType = VK_STRUCTURE_TYPE_FENCE_CREATE_INFO;
  if (!Ok("command buffer", vkAllocateCommandBuffers(d, &ca, &cmd_)) || !Ok("fence", vkCreateFence(d, &fi, nullptr, &fence_))) return false;
  VkSamplerCreateInfo si{}; si.sType = VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO; si.magFilter = si.minFilter = VK_FILTER_LINEAR; si.addressModeU = si.addressModeV = si.addressModeW = VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE;
  if (!Ok("sampler", vkCreateSampler(d, &si, nullptr, &samp_))) return false;
  VkDescriptorSetLayoutBinding b{0, VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, 1, VK_SHADER_STAGE_FRAGMENT_BIT, nullptr};
  VkDescriptorSetLayoutCreateInfo li{}; li.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO; li.bindingCount = 1; li.pBindings = &b;
  VkDescriptorPoolSize ps{VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, 2048}; VkDescriptorPoolCreateInfo dp{}; dp.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO; dp.flags = VK_DESCRIPTOR_POOL_CREATE_FREE_DESCRIPTOR_SET_BIT; dp.maxSets = 2048; dp.poolSizeCount = 1; dp.pPoolSizes = &ps;
  if (!Ok("set layout", vkCreateDescriptorSetLayout(d, &li, nullptr, &setl_)) || !Ok("descriptor pool", vkCreateDescriptorPool(d, &dp, nullptr, &dpool_))) return false;
  VkPushConstantRange pr{VK_SHADER_STAGE_VERTEX_BIT | VK_SHADER_STAGE_FRAGMENT_BIT, 0, 128}; VkDescriptorSetLayout sl[2] = {setl_, setl_};
  VkPipelineLayoutCreateInfo pl{}; pl.sType = VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO; pl.setLayoutCount = 2; pl.pSetLayouts = sl; pl.pushConstantRangeCount = 1; pl.pPushConstantRanges = &pr;
  if (!Ok("pipeline layout", vkCreatePipelineLayout(d, &pl, nullptr, &lay_))) return false;

  const VkSampleCountFlagBits s1 = VK_SAMPLE_COUNT_1_BIT, sn = VkSampleCountFlagBits(cfg_.samples); const VkImageLayout ro = VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL;
  if (!MakePass(s1, cfg_.finalLayout, &rpMain_[0]) || !MakePass(sn, cfg_.finalLayout, &rpMain_[1]) || !MakePass(sn, ro, &rpLayer_)) return false;
  {  // filter steps: colour only
    VkAttachmentDescription a{}; a.format = cfg_.format; a.samples = s1; a.loadOp = VK_ATTACHMENT_LOAD_OP_CLEAR; a.storeOp = VK_ATTACHMENT_STORE_OP_STORE; a.stencilLoadOp = VK_ATTACHMENT_LOAD_OP_DONT_CARE; a.stencilStoreOp = VK_ATTACHMENT_STORE_OP_DONT_CARE; a.finalLayout = ro;
    VkAttachmentReference r{0, VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL}; VkSubpassDescription sp{}; sp.pipelineBindPoint = VK_PIPELINE_BIND_POINT_GRAPHICS; sp.colorAttachmentCount = 1; sp.pColorAttachments = &r;
    const VkPipelineStageFlags o = VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT, f = VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT; const VkAccessFlags w = VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT, rd = VK_ACCESS_SHADER_READ_BIT;
    VkSubpassDependency dep[2] = {{VK_SUBPASS_EXTERNAL, 0, o | f, o | f, w | rd, w | rd, 0}, {0, VK_SUBPASS_EXTERNAL, o, o | f, w, w | rd, 0}};
    VkRenderPassCreateInfo ri{}; ri.sType = VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO; ri.attachmentCount = 1; ri.pAttachments = &a; ri.subpassCount = 1; ri.pSubpasses = &sp; ri.dependencyCount = 2; ri.pDependencies = dep;
    if (!Ok("filter pass", vkCreateRenderPass(d, &ri, nullptr, &rpFx_))) return false;
  }
  static const char* const frag[kKinds] = {"solid", "linear", "radial", "bitmap", "layer"};
  for (int m = 0; m < 2; ++m) for (int k = 0; k < kKinds; ++k) for (int q = 0; q < kModes; ++q) {
    if (q == kWrite && k != kSolid && k != kLayer) continue;  // any shape writes the stencil through its geometry alone
    if (!(pipes_[m][k][q] = MakePipe(rpMain_[m], m ? sn : s1, k == kSolid ? "shape" : "paint", q == kWrite && k == kLayer ? "mask" : frag[k], Mode(q), q != kWrite))) return false;
  }
  if (!(fxBlur_ = MakePipe(rpFx_, s1, "paint", "blur", kPlain, false)) || !(fxGlow_ = MakePipe(rpFx_, s1, "paint", "glow", kPlain, false)) || !(fxMatrix_ = MakePipe(rpFx_, s1, "paint", "matrix", kPlain, false))) return false;

  if (!MakeBuf(sizeof(Vtx) * 6, VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, &quad_)) return false;
  const Vtx q[6] = {{0, 0, {255, 255, 255, 255}}, {32767, 0, {255, 255, 255, 255}}, {0, 32767, {255, 255, 255, 255}}, {32767, 0, {255, 255, 255, 255}}, {32767, 32767, {255, 255, 255, 255}}, {0, 32767, {255, 255, 255, 255}}};
  std::memcpy(quad_.p, q, sizeof q);
  if (!MakeImg(256, kRampRows, VK_FORMAT_R8G8B8A8_UNORM, VK_IMAGE_USAGE_SAMPLED_BIT | VK_IMAGE_USAGE_TRANSFER_DST_BIT, s1, true, &ramp_)) return false;
  return ok_ = true;
}

VkDrawer::Shared* VkDrawer::SharedFor(uint32_t w, uint32_t h, int ms) {
  Shared& s = shared_[uint64_t(w) << 32 | h << 1 | uint32_t(ms)]; if (s.depth.i) return &s;
  const VkSampleCountFlagBits n = ms ? VkSampleCountFlagBits(cfg_.samples) : VK_SAMPLE_COUNT_1_BIT;
  if (!MakeImg(w, h, kDepth, VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT, n, false, &s.depth)) return nullptr;
  if (n != VK_SAMPLE_COUNT_1_BIT && !MakeImg(w, h, cfg_.format, VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT, n, false, &s.color)) { FreeImg(&s.depth); return nullptr; }
  return &s;
}
int VkDrawer::AddTarget(VkImage image) {
  Target t{}; VkImageViewCreateInfo vi{}; vi.sType = VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO; vi.image = image; vi.viewType = VK_IMAGE_VIEW_TYPE_2D; vi.format = cfg_.format; vi.subresourceRange = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1};
  if (!Ok("target view", vkCreateImageView(cfg_.dev, &vi, nullptr, &t.v))) return -1;
  for (int m = 0; m < 2; ++m) { Shared* s = SharedFor(cfg_.w, cfg_.h, m); if (!s || !(s->color.v ? MakeFb(rpMain_[m], {s->color.v, s->depth.v, t.v}, cfg_.w, cfg_.h, &t.fb[m]) : MakeFb(rpMain_[m], {t.v, s->depth.v}, cfg_.w, cfg_.h, &t.fb[m]))) return -1; }
  targets_.push_back(t); return int(targets_.size()) - 1;
}
VkDrawer::Layer* VkDrawer::GetLayer(uint32_t w, uint32_t h) {
  w = SizeClass(w); h = SizeClass(h); shared_[uint64_t(w) << 32 | h << 1 | 1u].frame = frame_; auto& f = free_[uint64_t(w) << 32 | h]; if (!f.empty()) { Layer* l = f.back(); f.pop_back(); return l; }
  auto l = std::make_unique<Layer>(); Shared* s = SharedFor(w, h, 1); if (!s) { tight_ = true; return nullptr; }
  if (!MakeImg(w, h, cfg_.format, VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VK_IMAGE_USAGE_SAMPLED_BIT, VK_SAMPLE_COUNT_1_BIT, true, &l->img)) { tight_ = true; return nullptr; }
  const VkImageView v = l->img.v; const bool ok = s->color.v ? MakeFb(rpLayer_, {s->color.v, s->depth.v, v}, w, h, &l->draw) : MakeFb(rpLayer_, {v, s->depth.v}, w, h, &l->draw);
  if (!ok || !MakeFb(rpFx_, {v}, w, h, &l->fx)) { if (l->draw) vkDestroyFramebuffer(cfg_.dev, l->draw, nullptr); FreeImg(&l->img); tight_ = true; return nullptr; }
  st_.layerBytes += l->img.bytes; layers_.push_back(std::move(l)); return layers_.back().get();
}
void VkDrawer::DropLayer(Layer* l) {
  st_.layerBytes -= l->img.bytes; vkDestroyFramebuffer(cfg_.dev, l->draw, nullptr); vkDestroyFramebuffer(cfg_.dev, l->fx, nullptr); FreeImg(&l->img);
  for (auto& p : layers_) if (p.get() == l) { std::swap(p, layers_.back()); layers_.pop_back(); break; }
}
// Between frames, the GPU idle: gives back what nothing has drawn with lately, and all that's idle after an allocation failed.
void VkDrawer::Reclaim() {
  const bool tight = tight_; tight_ = false;
  if (tight) {
    for (auto& e : cache_) if (Layer* l = e.second.l) free_[uint64_t(l->img.w) << 32 | l->img.h].push_back(l); cache_.clear();
    for (Block& b : blocks_) if (b.buf.b && b.frame + 1 < frame_) { for (uint64_t k : b.keys) mesh_.erase(k); st_.meshBytes -= b.buf.size; FreeBuf(&b.buf); b = Block(); }
  }
  while (st_.bitmapBytes > cfg_.bitmapBudget || tight) {  // the one drawn longest ago, never one of the last frame's
    auto old = bitmaps_.end(); for (auto it = bitmaps_.begin(); it != bitmaps_.end(); ++it) if (it->second.i && it->second.frame + 1 < frame_ && (old == bitmaps_.end() || it->second.frame < old->second.frame)) old = it;
    if (old == bitmaps_.end()) break; st_.bitmapBytes -= old->second.bytes; FreeImg(&old->second); bitmaps_.erase(old);
  }
  for (auto it = shared_.begin(); it != shared_.end();) {  // a layer size unused for five seconds; the screen's own targets have frame 0
    Shared& s = it->second; if (!s.frame || (!tight && s.frame + 120 >= frame_)) { ++it; continue; }
    const uint32_t w = uint32_t(it->first >> 32), h = uint32_t(it->first) >> 1; auto f = free_.find(uint64_t(w) << 32 | h);
    if (f != free_.end()) { for (Layer* l : f->second) DropLayer(l); free_.erase(f); }
    bool used = false; for (auto& l : layers_) used |= l->img.w == w && l->img.h == h; if (used) { ++it; continue; }
    FreeImg(&s.color); FreeImg(&s.depth); it = shared_.erase(it);
  }
}

void VkDrawer::Barrier(VkImage i, VkImageLayout a, VkImageLayout b) {
  const bool toDst = b == VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL; VkImageMemoryBarrier m{}; m.sType = VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER; m.oldLayout = a; m.newLayout = b; m.srcQueueFamilyIndex = m.dstQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED; m.image = i; m.subresourceRange = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1};
  m.srcAccessMask = toDst ? VkAccessFlags(a == VK_IMAGE_LAYOUT_UNDEFINED ? VkAccessFlags(0) : VkAccessFlags(VK_ACCESS_SHADER_READ_BIT)) : VkAccessFlags(VK_ACCESS_TRANSFER_WRITE_BIT); m.dstAccessMask = toDst ? VK_ACCESS_TRANSFER_WRITE_BIT : VK_ACCESS_SHADER_READ_BIT;
  vkCmdPipelineBarrier(cmd_, toDst ? VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT | VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT : VK_PIPELINE_STAGE_TRANSFER_BIT, toDst ? VK_PIPELINE_STAGE_TRANSFER_BIT : VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT, 0, 0, nullptr, 0, nullptr, 1, &m);
}
bool VkDrawer::Upload(Img& i, uint32_t y, uint32_t w, uint32_t h, const uint8_t* rgba, bool first) {
  Buf b; if (!MakeBuf(size_t(w) * h * 4, VK_BUFFER_USAGE_TRANSFER_SRC_BIT, &b)) return false; std::memcpy(b.p, rgba, b.size); trash_.push_back(b);
  Barrier(i.i, first ? VK_IMAGE_LAYOUT_UNDEFINED : VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL);
  VkBufferImageCopy r{}; r.imageSubresource = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1}; r.imageOffset = {0, int32_t(y), 0}; r.imageExtent = {w, h, 1};
  vkCmdCopyBufferToImage(cmd_, b.b, i.i, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &r); Barrier(i.i, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL); return true;
}

// ---------------------------------------------------------------- resources of a frame
VkDrawer::Mesh* VkDrawer::GetMesh(ShapePack* pk, uint16_t id) {
  const uint64_t key = Key(pk, id); auto it = mesh_.find(key); if (it != mesh_.end()) { if (it->second.block >= 0) blocks_[size_t(it->second.block)].frame = frame_; return &it->second; }
  Mesh m; m.pack = pk; m.id = id; const Shape* s = pk->Get(id); size_t nv = 0; float lo[2] = {1e30f, 1e30f}, hi[2] = {-1e30f, -1e30f};
  if (s) for (const ShapePart& p : s->parts) { nv += p.v.size() / 2; for (size_t i = 0; i + 1 < p.v.size(); i += 2) for (size_t k = 0; k < 2; ++k) { lo[k] = std::min(lo[k], p.v[i + k]); hi[k] = std::max(hi[k], p.v[i + k]); } }
  if (nv) {
    for (int k = 0; k < 2; ++k) { m.c[k] = (lo[k] + hi[k]) / 2; m.s[k] = std::max((hi[k] - lo[k]) / 2, 1.f); }
    std::vector<Vtx> v; v.reserve(nv); std::vector<uint16_t> ix; std::vector<uint32_t> wide; Run* last = nullptr;
    auto align = [&] { if (ix.size() & 1) ix.push_back(0); };
    for (const ShapePart& p : s->parts) {
      const size_t n = p.v.size() / 2; if (!n || p.idx.empty()) continue;
      const bool paint = p.fillType == 1 && p.paint != 0xFFFF; uint8_t kind = kSolid; if (paint) { const uint8_t t = pk->GetPaint(p.paint).type; kind = t == 1 ? kLinear : t == 4 ? kBitmap : kRadial; }
      const uint32_t base = uint32_t(v.size()); const bool w = n > 65535;
      if (paint || w || !last || last->kind != kSolid || last->wide || base + n - uint32_t(last->base) > 65535) { if (w) align(); m.runs.push_back({uint32_t(w ? ix.size() / 2 : ix.size()), 0, int32_t(base), kind, w, p.paint}); last = &m.runs.back(); }
      const uint32_t off = base - uint32_t(last->base);
      for (size_t i = 0; i < n; ++i) { Vtx q; q.x = int16_t(std::lround((p.v[i * 2] - m.c[0]) / m.s[0] * 32767)); q.y = int16_t(std::lround((p.v[i * 2 + 1] - m.c[1]) / m.s[1] * 32767)); for (int k = 0; k < 4; ++k) q.c[k] = paint ? 255 : p.rgba[k]; v.push_back(q); }
      if (w) for (uint32_t i : p.idx) { uint16_t h[2]; std::memcpy(h, &i, 4); ix.push_back(h[0]); ix.push_back(h[1]); } else for (uint32_t i : p.idx) ix.push_back(uint16_t(i + off));
      last->count += uint32_t(p.idx.size());
    }
    const size_t vbytes = v.size() * sizeof(Vtx), ibytes = ix.size() * 2, need = (vbytes + ibytes + 63) & ~size_t(63); int at = -1;
    for (size_t b = blocks_.size(); b-- > 0 && at < 0;) if (blocks_[b].buf.b && blocks_[b].frame == frame_ && blocks_[b].used + need <= blocks_[b].buf.size) at = int(b);
    for (size_t b = 0; b < blocks_.size() && at < 0; ++b) if (blocks_[b].buf.b && blocks_[b].used + need <= blocks_[b].buf.size) at = int(b);
    auto drop = [&](Block& b) { for (uint64_t k : b.keys) { auto m = mesh_.find(k); if (m != mesh_.end()) { m->second.pack->SetResident(m->second.id, false); mesh_.erase(m); } } b.keys.clear(); b.used = 0; };
    if (at < 0) {
      const size_t size = std::max(need, kBlock); int old = -1;
      while (st_.meshBytes + size > cfg_.meshBudget) {  // recycle what was drawn longest ago, never anything this frame uses
        old = -1; for (size_t b = 0; b < blocks_.size(); ++b) if (blocks_[b].buf.b && blocks_[b].frame < frame_ && (old < 0 || blocks_[b].frame < blocks_[size_t(old)].frame)) old = int(b);
        if (old < 0) break; Block& o = blocks_[size_t(old)]; drop(o); if (o.buf.size == size) { at = old; break; } st_.meshBytes -= o.buf.size; FreeBuf(&o.buf);
      }
      if (at < 0) { size_t b = 0; while (b < blocks_.size() && blocks_[b].buf.b) ++b; if (b == blocks_.size()) blocks_.emplace_back(); blocks_[b] = Block(); if (!MakeBuf(size, VK_BUFFER_USAGE_VERTEX_BUFFER_BIT | VK_BUFFER_USAGE_INDEX_BUFFER_BIT, &blocks_[b].buf)) { tight_ = true; return nullptr; } st_.meshBytes += size; at = int(b); }
    }
    Block& b = blocks_[size_t(at)]; m.block = at; m.vb = uint32_t(b.used); m.ib = uint32_t(b.used + vbytes); std::memcpy(b.buf.p + m.vb, v.data(), vbytes); std::memcpy(b.buf.p + m.ib, ix.data(), ibytes);
    b.used += need; b.frame = frame_; b.keys.push_back(key); ++st_.meshUploads;
  }
  if (m.block >= 0) pk->SetResident(id, true);
  return &(mesh_[key] = std::move(m));
}
int VkDrawer::GetRamp(const Paint& p) {
  auto it = ramps_.find(&p); if (it != ramps_.end()) return it->second;
  if (ramps_.size() >= kRampRows) return 0;  // only within one frame that uses more than 1024 gradients
  uint8_t row[1024]; const auto& st = p.stops; size_t i = 0;
  for (int q = 0; q < 256; ++q) { while (i + 1 < st.size() && q > st[i + 1].ratio) ++i; if (st.empty()) { std::memset(row + q * 4, 0, 4); continue; } const auto &A = st[i], &B = st[std::min(i + 1, st.size() - 1)]; const float f = B.ratio == A.ratio ? 0 : std::clamp(float(q - A.ratio) / float(B.ratio - A.ratio), 0.f, 1.f); auto mix = [&](uint8_t a, uint8_t b) { return uint8_t(std::lround(float(a) + float(int(b) - int(a)) * f)); }; row[q * 4] = mix(A.r, B.r); row[q * 4 + 1] = mix(A.g, B.g); row[q * 4 + 2] = mix(A.b, B.b); row[q * 4 + 3] = mix(A.a, B.a); }
  const int n = int(ramps_.size()); Upload(ramp_, uint32_t(n), 256, 1, row, !rampInit_); rampInit_ = true; return ramps_[&p] = n;
}
VkDrawer::Img* VkDrawer::GetBitmap(ShapePack* pk, uint16_t id) {
  Img& i = bitmaps_[Key(pk, id)]; if (i.i) { i.frame = frame_; return &i; } const Image* im = pk->GetImage(id); if (!im || im->w <= 0) return nullptr;
  if (!MakeImg(uint32_t(im->w), uint32_t(im->h), VK_FORMAT_R8G8B8A8_UNORM, VK_IMAGE_USAGE_SAMPLED_BIT | VK_IMAGE_USAGE_TRANSFER_DST_BIT, VK_SAMPLE_COUNT_1_BIT, true, &i)) { tight_ = true; return nullptr; }
  if (!Upload(i, 0, i.w, i.h, im->rgba.data(), true)) { FreeImg(&i); tight_ = true; return nullptr; }
  i.frame = frame_; st_.bitmapBytes += i.bytes; return &i;
}
void VkDrawer::Prepare(const std::vector<DrawCmd>& c) {  // uploads can't happen inside a render pass
  if (ramps_.size() > kRampRows - 256) ramps_.clear();
  for (const DrawCmd& d : c) if (d.op == DrawCmd::Shape) if (Mesh* m = GetMesh(d.pack, d.id)) for (const Run& r : m->runs) { if (r.kind == kLinear || r.kind == kRadial) GetRamp(d.pack->GetPaint(r.paint)); else if (r.kind == kBitmap) GetBitmap(d.pack, d.pack->GetPaint(r.paint).bitmapId); }
}

// ---------------------------------------------------------------- recording
void VkDrawer::Bind(VkPipeline p) { if (curPipe_ != p) { vkCmdBindPipeline(cmd_, VK_PIPELINE_BIND_POINT_GRAPHICS, p); curPipe_ = p; } }
void VkDrawer::BindSet(uint32_t i, VkDescriptorSet s) { if (curSet_[i] != s) { vkCmdBindDescriptorSets(cmd_, VK_PIPELINE_BIND_POINT_GRAPHICS, lay_, i, 1, &s, 0, nullptr); curSet_[i] = s; } }
void VkDrawer::Stencil(uint32_t cmp, uint32_t wr, uint32_t ref) {
  if (curSt_[0] != cmp) vkCmdSetStencilCompareMask(cmd_, VK_STENCIL_FACE_FRONT_AND_BACK, curSt_[0] = cmp);
  if (curSt_[1] != wr) vkCmdSetStencilWriteMask(cmd_, VK_STENCIL_FACE_FRONT_AND_BACK, curSt_[1] = wr);
  if (curSt_[2] != ref) vkCmdSetStencilReference(cmd_, VK_STENCIL_FACE_FRONT_AND_BACK, curSt_[2] = ref);
}
void VkDrawer::SetArea(uint32_t w, uint32_t h) { VkViewport v{0, 0, float(w), float(h), 0, 1}; VkRect2D s{{0, 0}, {w, h}}; vkCmdSetViewport(cmd_, 0, 1, &v); vkCmdSetScissor(cmd_, 0, 1, &s); }
void VkDrawer::Begin(VkRenderPass rp, VkFramebuffer fb, uint32_t w, uint32_t h) {
  VkClearValue cv[3]{}; VkRenderPassBeginInfo b{}; b.sType = VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO; b.renderPass = rp; b.framebuffer = fb; b.renderArea = {{0, 0}, {w, h}}; b.clearValueCount = rp == rpFx_ ? 1 : 2; b.pClearValues = cv; if (rp == rpMain_[0] || rp == rpMain_[1]) Set4(cv[0].color.float32, 1, 1, 1, 1);  // the stage is white
  vkCmdBeginRenderPass(cmd_, &b, VK_SUBPASS_CONTENTS_INLINE); SetArea(w, h); curPipe_ = VK_NULL_HANDLE; curSet_[0] = curSet_[1] = VK_NULL_HANDLE; curVb_ = VK_NULL_HANDLE; for (auto& s : curSt_) s = ~0u; ++st_.passes;
}
void VkDrawer::DrawShape(const DrawCmd& c, const Ctx& x, Mode mode) {
  Mesh* m = GetMesh(c.pack, c.id); if (!m || m->runs.empty()) return; VkBuffer vb = blocks_[size_t(m->block)].buf.b;
  const float kx = 2 / x.w, ky = 2 / x.h; Push q{}; const Xf& t = c.m;  // vertex = centre + scale * snorm
  Set4(q.x, t.a * m->s[0] * kx, t.c * m->s[1] * kx, (t.a * m->c[0] + t.c * m->c[1] + t.tx - x.ox) * kx - 1, 0); Set4(q.y, t.b * m->s[0] * ky, t.d * m->s[1] * ky, (t.b * m->c[0] + t.d * m->c[1] + t.ty - x.oy) * ky - 1, 0);
  Set4(q.mul, c.cx[0], c.cx[1], c.cx[2], c.cx[3]); Set4(q.add, c.cx[4] / 255, c.cx[5] / 255, c.cx[6] / 255, c.cx[7] / 255);
  if (curVb_ != vb || curVo_ != m->vb) { curVb_ = vb; curVo_ = m->vb; vkCmdBindVertexBuffers(cmd_, 0, 1, &vb, &curVo_); }
  bool bound[2] = {false, false};
  for (const Run& r : m->runs) {
    int kind = r.kind;
    if (mode == kWrite) kind = kSolid;
    else if (kind != kSolid) {
      const Paint& p = c.pack->GetPaint(r.paint); Xf g{p.m[0], p.m[1], p.m[2], p.m[3], p.m[4], p.m[5]}, inv; if (!g.Invert(&inv)) continue; float sx, sy, ox = 0, oy = 0;
      if (kind == kBitmap) { auto bi = bitmaps_.find(Key(c.pack, p.bitmapId)); Img* im = bi == bitmaps_.end() || !bi->second.i ? nullptr : &bi->second; if (!im) continue;  // made in Prepare: no upload fits in a pass
        sx = 1 / float(im->w); sy = 1 / float(im->h); BindSet(0, im->s); Set4(q.p, p.repeat ? 1 : 0, 0, 0, 0); }
      else { sx = kind == kLinear ? 1 / 32768.f : 1 / 16384.f; sy = sx; ox = kind == kLinear ? .5f : 0; BindSet(0, ramp_.s); Set4(q.p, (float(GetRamp(p)) + .5f) / float(kRampRows), p.spread, p.type == 3 ? p.focal : 0, 0); }
      Set4(q.gx, inv.a * m->s[0] * sx, inv.c * m->s[1] * sx, (inv.a * m->c[0] + inv.c * m->c[1] + inv.tx) * sx + ox, 0); Set4(q.gy, inv.b * m->s[0] * sy, inv.d * m->s[1] * sy, (inv.b * m->c[0] + inv.d * m->c[1] + inv.ty) * sy + oy, 0);
    }
    Bind(pipes_[x.ms][kind][mode]); const size_t bytes = kind == kSolid ? 64 : sizeof q; vkCmdPushConstants(cmd_, lay_, VK_SHADER_STAGE_VERTEX_BIT | VK_SHADER_STAGE_FRAGMENT_BIT, 0, uint32_t(bytes), &q);
    if (!bound[r.wide]) { bound[r.wide] = true; bound[!r.wide] = false; vkCmdBindIndexBuffer(cmd_, vb, m->ib, r.wide ? VK_INDEX_TYPE_UINT32 : VK_INDEX_TYPE_UINT16); }
    vkCmdDrawIndexed(cmd_, r.count, 1, r.first, r.base, 0); ++st_.draws;
  }
}
void VkDrawer::DrawQuad(const float b[4], const Ctx& x, VkPipeline p, const Img* t, Push& q) {
  const float kx = 2 / x.w, ky = 2 / x.h; const float w4[2] = {q.x[3], q.y[3]}; Set4(q.x, (b[2] - b[0]) * kx, 0, (b[0] - x.ox) * kx - 1, w4[0]); Set4(q.y, 0, (b[3] - b[1]) * ky, (b[1] - x.oy) * ky - 1, w4[1]);
  if (t) BindSet(0, t->s);
  if (curVb_ != quad_.b) { curVb_ = quad_.b; curVo_ = 0; vkCmdBindVertexBuffers(cmd_, 0, 1, &curVb_, &curVo_); }
  Bind(p); vkCmdPushConstants(cmd_, lay_, VK_SHADER_STAGE_VERTEX_BIT | VK_SHADER_STAGE_FRAGMENT_BIT, 0, sizeof q, &q); vkCmdDraw(cmd_, 6, 1, 0, 0); ++st_.draws;
}
size_t VkDrawer::LayerEnd(const std::vector<DrawCmd>& c, size_t i) const { int d = 0; for (; i < c.size(); ++i) { if (c[i].op == DrawCmd::LayerBegin) ++d; else if (c[i].op == DrawCmd::LayerEnd && --d == 0) return i; } return c.size() - 1; }

// Masks use one stencil bit per nesting level: content of level d is where bits 0..d are all set.
void VkDrawer::Record(const std::vector<DrawCmd>& c, size_t b, size_t e, const Ctx& x) {
  struct M { bool content; float box[4]; }; std::vector<M> ms; const float full[4] = {x.ox, x.oy, x.ox + x.w, x.oy + x.h};
  auto mode = [&]() -> Mode {
    if (ms.empty()) return kPlain; const uint32_t d = uint32_t(std::min<size_t>(ms.size(), 8)) - 1;
    if (!ms.back().content) { Stencil((1u << d) - 1, 1u << d, (2u << d) - 1); return kWrite; }
    Stencil((2u << d) - 1, 0, (2u << d) - 1); return kTest;
  };
  for (size_t i = b; i < e; ++i) {
    const DrawCmd& d = c[i];
    switch (d.op) {
      case DrawCmd::MaskBegin: ms.push_back({false, {full[0], full[1], full[2], full[3]}}); break;
      case DrawCmd::MaskContent: if (!ms.empty()) ms.back().content = true; break;
      case DrawCmd::MaskEnd: {
        if (ms.empty()) break; const uint32_t l = uint32_t(std::min<size_t>(ms.size(), 8)) - 1; Stencil(0, 1u << l, 0); Push q{};
        DrawQuad(ms.back().box, x, pipes_[x.ms][kSolid][kWrite], nullptr, q); ms.pop_back(); break;
      }
      case DrawCmd::LayerBegin: {
        auto it = done_.find(i); i = LayerEnd(c, i); if (it == done_.end() || !it->second.l) break; const Cached& k = it->second; const Mode m = mode(); Push q{};
        const float box[4] = {float(k.x), float(k.y), float(k.x) + float(k.w), float(k.y) + float(k.h)}; Set4(q.gx, float(k.w) / float(k.l->img.w), 0, 0, 0); Set4(q.gy, 0, float(k.h) / float(k.l->img.h), 0, 0);
        DrawQuad(box, x, pipes_[x.ms][kLayer][m], &k.l->img, q); break;
      }
      case DrawCmd::LayerEnd: break;
      case DrawCmd::Shape: DrawShape(d, x, mode()); break;
    }
  }
}

void VkDrawer::Fx(Layer* dst, VkPipeline p, const Img& a, const Img* b, uint32_t w, uint32_t h, Push& q) {
  Begin(rpFx_, dst->fx, dst->img.w, dst->img.h); const Ctx x{float(dst->img.w), float(dst->img.h), 0, 0, 0}; const float box[4] = {0, 0, float(w), float(h)};
  q.gx[0] = float(w) / float(a.w); q.gx[1] = q.gx[2] = 0; q.gy[0] = 0; q.gy[1] = float(h) / float(a.h); q.gy[2] = 0; if (b) BindSet(1, b->s);
  DrawQuad(box, x, p, &a, q); vkCmdEndRenderPass(cmd_);
}
VkDrawer::Layer* VkDrawer::Blur(Layer* src, uint32_t w, uint32_t h, float bx, float by, int passes, bool freeSrc) {
  auto put = [&](Layer* l) { free_[uint64_t(l->img.w) << 32 | l->img.h].push_back(l); }; Layer* cur = src; bool own = freeSrc;
  for (int p = 0; p < std::max(1, passes); ++p) for (int ax = 0; ax < 2; ++ax) {
    const float width = ax ? by : bx, r = (width - 1) / 2; if (r <= 0) continue; const int ir = std::min(int(r), 508); const float fr = r - float(ir); Layer* d = GetLayer(w, h); if (!d) return cur;
    // whole texels 1..ir in pairs; the last, odd one shares its sample with the fractional edge
    float wt = fr, at = float(ir + 1); if (ir & 1) { wt = 1 + fr; at = float(ir) + fr / wt; } const int32_t n = ir / 2; Push t{};
    struct { float x[4], y[4], k[4], unused[4], gx[4], gy[4], step[2]; int32_t n, pad; } u{};  // blur.frag's block
    Set4(u.k, 1 / width, wt, at, 0); u.step[ax] = 1 / float(ax ? cur->img.h : cur->img.w); u.n = n; Set4(u.gx, float(w) / float(cur->img.w), 0, 0, 0); Set4(u.gy, 0, float(h) / float(cur->img.h), 0, 0); std::memcpy(&t, &u, sizeof u);
    Begin(rpFx_, d->fx, d->img.w, d->img.h); const Ctx x{float(d->img.w), float(d->img.h), 0, 0, 0}; const float box[4] = {0, 0, float(w), float(h)}; DrawQuad(box, x, fxBlur_, &cur->img, t); vkCmdEndRenderPass(cmd_);
    if (own) put(cur); cur = d; own = true;
  }
  return cur;
}

void VkDrawer::RenderLayer(const std::vector<DrawCmd>& c, size_t b, size_t e, float z) {
  const float* bx = c[b].box; const float W = float(cfg_.w), H = float(cfg_.h);
  const int x0 = int(std::floor(std::max(bx[0], -64.f))), y0 = int(std::floor(std::max(bx[1], -64.f))), x1 = int(std::ceil(std::min(bx[2], W + 64))), y1 = int(std::ceil(std::min(bx[3], H + 64)));
  Hash k; k.Val(z); k.Val(x1 - x0); k.Val(y1 - y0);
  for (size_t i = b; i <= e; ++i) {
    const DrawCmd& d = c[i]; k.Val(d.op);
    if (d.op == DrawCmd::Shape) { k.Val(d.id); k.Val(d.pack); float m[6] = {d.m.a, d.m.b, d.m.c, d.m.d, d.m.tx - float(x0), d.m.ty - float(y0)}; m[4] = std::round(m[4] * 64) / 64; m[5] = std::round(m[5] * 64) / 64; k.Val(m); k.Val(d.cx); }
    if (d.op == DrawCmd::LayerBegin && i != b) { const float r[4] = {std::floor(d.box[0]) - float(x0), std::floor(d.box[1]) - float(y0), std::ceil(d.box[2]) - float(x0), std::ceil(d.box[3]) - float(y0)}; k.Val(r); }
    if (d.op == DrawCmd::LayerEnd && d.filters) for (const Filter& f : *d.filters) { k.Val(f.type); k.Add(f.v.data(), f.v.size() * 4); }
  }
  ++st_.layers; auto it = cache_.find(k.h);
  if (it != cache_.end()) { Cached& r = it->second; r.x = x0; r.y = y0; r.frame = frame_; done_[b] = r; ++st_.layerHits; return; }
  Cached r; r.x = x0; r.y = y0; r.frame = frame_;
  if (x1 > x0 && y1 > y0) {
    r.w = uint32_t(x1 - x0); r.h = uint32_t(y1 - y0);
    for (size_t i = b + 1; i < e; ++i) if (c[i].op == DrawCmd::LayerBegin) { const size_t n = LayerEnd(c, i); RenderLayer(c, i, n, z); i = n; }
    Layer* l = GetLayer(r.w, r.h);
    if (l) {
      Begin(rpLayer_, l->draw, l->img.w, l->img.h); Record(c, b + 1, e, {float(l->img.w), float(l->img.h), float(x0), float(y0), 1}); vkCmdEndRenderPass(cmd_);
      auto put = [&](Layer* q) { free_[uint64_t(q->img.w) << 32 | q->img.h].push_back(q); };
      if (c[e].filters) for (const Filter& f : *c[e].filters) {
        const auto& v = f.v;
        if (f.type == 1 && v.size() >= 3) l = Blur(l, r.w, r.h, v[0] * z, v[1] * z, int(v[2]), true);
        else if (f.type == 6 && v.size() >= 20) {
          Layer* d = GetLayer(r.w, r.h); if (!d) break; struct { float x[4], y[4], r[4], g[4], gx[4], gy[4], b[4], a[4]; } u{}; static_assert(sizeof u == 128);
          std::memcpy(u.r, &v[0], 16); std::memcpy(u.g, &v[5], 16); std::memcpy(u.b, &v[10], 16); std::memcpy(u.a, &v[15], 16); const float kx = 2 / float(d->img.w), ky = 2 / float(d->img.h);
          Set4(u.x, float(r.w) * kx, 0, -1, v[4] / 255); Set4(u.y, 0, float(r.h) * ky, -1, v[9] / 255); Set4(u.gx, float(r.w) / float(l->img.w), 0, 0, v[14] / 255); Set4(u.gy, 0, float(r.h) / float(l->img.h), 0, v[19] / 255);
          Begin(rpFx_, d->fx, d->img.w, d->img.h); BindSet(0, l->img.s); curVb_ = quad_.b; curVo_ = 0; vkCmdBindVertexBuffers(cmd_, 0, 1, &curVb_, &curVo_); Bind(fxMatrix_);
          vkCmdPushConstants(cmd_, lay_, VK_SHADER_STAGE_VERTEX_BIT | VK_SHADER_STAGE_FRAGMENT_BIT, 0, sizeof u, &u); vkCmdDraw(cmd_, 6, 1, 0, 0); ++st_.draws; vkCmdEndRenderPass(cmd_); put(l); l = d;
        } else if ((f.type == 0 && v.size() >= 13) || (f.type == 2 && v.size() >= 11)) {
          const bool sh = f.type == 0; const size_t n = sh ? 8 : 6; const float ang = sh ? v[6] / 57.29578f : 0, dist = sh ? v[7] * z : 0; Layer* bl = Blur(l, r.w, r.h, v[4] * z, v[5] * z, int(v[n + 4]), false); Layer* d = GetLayer(r.w, r.h); if (!d) { if (bl != l) put(bl); break; }
          Push q{}; Set4(q.mul, v[0] / 255, v[1] / 255, v[2] / 255, v[3] / 255); Set4(q.add, v[n], v[n + 1] != 0 ? 1 : 0, v[n + 2] != 0 ? 1 : 0, 0); Set4(q.p, float(std::lround(std::cos(ang) * dist)) / float(bl->img.w), float(std::lround(std::sin(ang) * dist)) / float(bl->img.h), 0, 0);
          Fx(d, fxGlow_, l->img, &bl->img, r.w, r.h, q); if (bl != l) put(bl); put(l); l = d;
        }
      }
      r.l = l;
    }
  }
  done_[b] = cache_[k.h] = r;
}

bool VkDrawer::WaitIdle() {
  if (!pending_) return true; pending_ = false; const bool ok = Ok("frame wait", vkWaitForFences(cfg_.dev, 1, &fence_, VK_TRUE, 5000000000ull)); vkResetFences(cfg_.dev, 1, &fence_);
  for (Buf& b : trash_) FreeBuf(&b); trash_.clear(); return ok;
}
bool VkDrawer::Draw(int target, const std::vector<DrawCmd>& c, float z, VkSemaphore wait, VkSemaphore signal) {
  if (!ok_ || target < 0 || !WaitIdle()) return false;
  ++frame_; const size_t mb = st_.meshBytes, lb = st_.layerBytes, bb = st_.bitmapBytes; st_ = VkDrawStats(); st_.meshBytes = mb; st_.layerBytes = lb; st_.bitmapBytes = bb; done_.clear();
  // Layers unused for a second go back to the pool; past the budget, sooner, and spare textures are freed.
  for (auto it = cache_.begin(); it != cache_.end();) { if (it->second.frame + (st_.layerBytes > cfg_.layerBudget ? 1 : 24) < frame_) { if (Layer* l = it->second.l) free_[uint64_t(l->img.w) << 32 | l->img.h].push_back(l); it = cache_.erase(it); } else ++it; }
  if (st_.layerBytes > cfg_.layerBudget) for (auto& f : free_) while (!f.second.empty() && st_.layerBytes > cfg_.layerBudget * 3 / 4) {
    DropLayer(f.second.back()); f.second.pop_back(); }
  Reclaim();
  vkResetCommandBuffer(cmd_, 0); VkCommandBufferBeginInfo bi{}; bi.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO; bi.flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT; if (!Ok("begin", vkBeginCommandBuffer(cmd_, &bi))) return false;
  Prepare(c);
  for (size_t i = 0; i < c.size(); ++i) if (c[i].op == DrawCmd::LayerBegin) { const size_t n = LayerEnd(c, i); RenderLayer(c, i, n, z); i = n; }
  uint32_t est = 0; for (size_t i = 0; i < c.size(); ++i) { if (c[i].op == DrawCmd::LayerBegin) { ++est; i = LayerEnd(c, i); } else if (c[i].op == DrawCmd::Shape) { auto m = mesh_.find(Key(c[i].pack, c[i].id)); if (m != mesh_.end()) est += uint32_t(m->second.runs.size()); } else if (c[i].op == DrawCmd::MaskEnd) ++est; }
  const int ms = cfg_.samples > 1 && est <= cfg_.maxTiledDraws; st_.samples = ms ? cfg_.samples : 1;
  Begin(rpMain_[ms], targets_[size_t(target)].fb[ms], cfg_.w, cfg_.h); Record(c, 0, c.size(), {float(cfg_.w), float(cfg_.h), 0, 0, ms}); vkCmdEndRenderPass(cmd_);
  if (!Ok("end", vkEndCommandBuffer(cmd_))) return false;
  const VkPipelineStageFlags st = VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT; VkSubmitInfo si{}; si.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO; si.commandBufferCount = 1; si.pCommandBuffers = &cmd_;
  if (wait) { si.waitSemaphoreCount = 1; si.pWaitSemaphores = &wait; si.pWaitDstStageMask = &st; } if (signal) { si.signalSemaphoreCount = 1; si.pSignalSemaphores = &signal; }
  return pending_ = Ok("submit", vkQueueSubmit(cfg_.queue, 1, &si, fence_));
}

void VkDrawer::Shutdown() {
  VkDevice d = cfg_.dev; if (!d) return; vkDeviceWaitIdle(d); WaitIdle();
  for (auto& l : layers_) { vkDestroyFramebuffer(d, l->draw, nullptr); vkDestroyFramebuffer(d, l->fx, nullptr); FreeImg(&l->img); } layers_.clear(); free_.clear(); cache_.clear(); done_.clear();
  for (auto& t : targets_) { for (VkFramebuffer f : t.fb) vkDestroyFramebuffer(d, f, nullptr); vkDestroyImageView(d, t.v, nullptr); } targets_.clear();
  for (auto& s : shared_) { FreeImg(&s.second.color); FreeImg(&s.second.depth); } shared_.clear(); for (auto& b : bitmaps_) FreeImg(&b.second); bitmaps_.clear(); FreeImg(&ramp_); for (auto& b : blocks_) FreeBuf(&b.buf); blocks_.clear(); mesh_.clear(); ramps_.clear(); FreeBuf(&quad_);
  for (auto& a : pipes_) for (auto& b : a) for (VkPipeline& p : b) if (p) vkDestroyPipeline(d, p, nullptr);
  for (VkPipeline p : {fxBlur_, fxGlow_, fxMatrix_}) if (p) vkDestroyPipeline(d, p, nullptr);
  for (auto& m : mods_) if (m.second) vkDestroyShaderModule(d, m.second, nullptr); mods_.clear();
  for (VkRenderPass p : {rpMain_[0], rpMain_[1], rpLayer_, rpFx_}) if (p) vkDestroyRenderPass(d, p, nullptr);
  if (lay_) vkDestroyPipelineLayout(d, lay_, nullptr); if (dpool_) vkDestroyDescriptorPool(d, dpool_, nullptr); if (setl_) vkDestroyDescriptorSetLayout(d, setl_, nullptr); if (samp_) vkDestroySampler(d, samp_, nullptr); if (fence_) vkDestroyFence(d, fence_, nullptr); if (pool_) vkDestroyCommandPool(d, pool_, nullptr);
  cfg_.dev = VK_NULL_HANDLE; ok_ = false;
}
}  // namespace hs
