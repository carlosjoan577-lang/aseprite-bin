#include "gpu.h"

#include <algorithm>
#include <cstring>
#include <unordered_map>

extern "C" {
#include "ui_shaders.h"
}

namespace {

constexpr VkDeviceSize kChunk = 16u << 20;          // textures live in a few large allocations, so memory never fragments
constexpr uint32_t kChunks = 7, kSlots = 1536;
constexpr VkDeviceSize kStaging = 8u << 20;
constexpr uint32_t kCorners = 150000;               // a frame's; further triangles are dropped
constexpr uint32_t kWhite = 32;                     // side of the texture behind plain triangles

gpu::Device g;
VkPhysicalDeviceMemoryProperties memory;
VkPipelineLayout layout;
VkPipeline pictures, words;
VkSampler sampler;
VkDescriptorSetLayout set_layout;
VkDescriptorPool sets;

struct Block { VkDeviceSize at, size; };
struct Chunk { VkDeviceMemory memory; std::vector<Block> free; };
std::vector<Chunk> chunks;
uint32_t texture_type = ~0u;

struct Texture {
    uint64_t key = 0;
    VkImage image = VK_NULL_HANDLE;
    VkImageView view = VK_NULL_HANDLE;
    VkDescriptorSet set = VK_NULL_HANDLE;
    int chunk = -1;
    Block block{};
    uint32_t used = 0;
    bool keep = false;
};
std::vector<Texture> textures;
std::vector<int> spare;
std::unordered_map<uint64_t, int> known;
int white = -1;

VkBuffer staging;
uint8_t* staged;
VkDeviceSize staging_at;
VkCommandBuffer loader;
VkFence loaded;
bool loading;

struct Call { int texture, style; VkRect2D scissor; uint32_t first, count; };
struct Turn {
    VkBuffer corners;
    uint8_t* data;
    std::vector<Call> calls;
    std::vector<ui::TextStyle> styles;
} turns[gpu::kTurns];

uint32_t now;  // frames prepared
struct { const uint8_t* blocks; uint32_t w, h; } reel;
gpu::Stats counted;
const char* failed;

bool ok(VkResult r, const char* call) {
    if (r == VK_SUCCESS) return true;
    if (gpu::report) gpu::report(call, int(r));
    failed = call;
    return false;
}
#define TRY(call, ...) \
    if (!ok(call(__VA_ARGS__), #call)) return false

template <typename T>
T make(VkStructureType type) {
    T info;
    std::memset(&info, 0, sizeof info);
    info.sType = type;
    return info;
}

// The first type with all of want; without one, the first the CPU can write.
uint32_t type_for(uint32_t bits, VkMemoryPropertyFlags want) {
    for (VkMemoryPropertyFlags w : {want, VkMemoryPropertyFlags(VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT)})
        for (uint32_t i = 0; i < memory.memoryTypeCount; ++i)
            if (bits >> i & 1 && (memory.memoryTypes[i].propertyFlags & w) == w) return i;
    return 0;
}

bool make_buffer(VkBufferUsageFlags usage, VkDeviceSize size, VkMemoryPropertyFlags want, VkBuffer& buffer, uint8_t*& data) {
    auto info = make<VkBufferCreateInfo>(VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO);
    info.size = size;
    info.usage = usage;
    TRY(vkCreateBuffer, g.device, &info, nullptr, &buffer);
    VkMemoryRequirements need;
    vkGetBufferMemoryRequirements(g.device, buffer, &need);
    auto grab = make<VkMemoryAllocateInfo>(VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO);
    grab.allocationSize = need.size;
    grab.memoryTypeIndex = type_for(need.memoryTypeBits, want);
    VkDeviceMemory where;
    TRY(vkAllocateMemory, g.device, &grab, nullptr, &where);
    TRY(vkBindBufferMemory, g.device, buffer, where, 0);
    void* mapped;
    TRY(vkMapMemory, g.device, where, 0, VK_WHOLE_SIZE, 0, &mapped);
    data = static_cast<uint8_t*>(mapped);
    return true;
}

// --- texture memory

void give_back(Chunk& c, Block b) {
    auto it = std::lower_bound(c.free.begin(), c.free.end(), b, [](const Block& x, const Block& y) { return x.at < y.at; });
    it = c.free.insert(it, b);
    if (it + 1 != c.free.end() && it->at + it->size == (it + 1)->at) { it->size += (it + 1)->size; c.free.erase(it + 1); }
    if (it != c.free.begin() && (it - 1)->at + (it - 1)->size == it->at) { (it - 1)->size += it->size; c.free.erase(it); }
}

bool take(const VkMemoryRequirements& need, int& chunk, Block& out) {
    const VkDeviceSize size = (need.size + need.alignment - 1) / need.alignment * need.alignment;
    for (size_t i = 0; i < chunks.size(); ++i)
        for (size_t k = 0; k < chunks[i].free.size(); ++k) {
            Block& f = chunks[i].free[k];
            const VkDeviceSize skip = (need.alignment - f.at % need.alignment) % need.alignment;
            if (f.size < skip + size) continue;
            chunk = int(i);
            out = {f.at + skip, size};
            const Block after{out.at + size, f.size - skip - size};
            if (skip) f.size = skip;
            else chunks[i].free.erase(chunks[i].free.begin() + long(k));
            if (after.size) give_back(chunks[i], after);
            return true;
        }
    return false;
}

void drop(int slot) {
    Texture& t = textures[size_t(slot)];
    if (t.view) vkDestroyImageView(g.device, t.view, nullptr);
    if (t.image) vkDestroyImage(g.device, t.image, nullptr);
    if (t.chunk >= 0) give_back(chunks[size_t(t.chunk)], t.block);
    known.erase(t.key);
    const VkDescriptorSet set = t.set;
    t = {};
    t.set = set;
    spare.push_back(slot);
}

// Frees the picture unused for longest that no frame on its way reads.
bool evict() {
    int oldest = -1;
    for (size_t i = 0; i < textures.size(); ++i) {
        const Texture& t = textures[i];
        if (!t.image || t.keep || now - t.used < gpu::kTurns) continue;
        if (oldest < 0 || t.used < textures[size_t(oldest)].used) oldest = int(i);
    }
    if (oldest < 0) return false;
    drop(oldest);
    return true;
}

bool place(VkImage image, int& chunk, Block& block) {
    VkMemoryRequirements need;
    vkGetImageMemoryRequirements(g.device, image, &need);
    if (texture_type == ~0u) texture_type = type_for(need.memoryTypeBits, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
    while (!take(need, chunk, block)) {
        if (chunks.size() < kChunks && need.size <= kChunk) {
            auto grab = make<VkMemoryAllocateInfo>(VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO);
            grab.allocationSize = kChunk;
            grab.memoryTypeIndex = texture_type;
            VkDeviceMemory where;
            if (vkAllocateMemory(g.device, &grab, nullptr, &where) == VK_SUCCESS) {
                chunks.push_back({where, {{0, kChunk}}});
                continue;
            }
        }
        if (!evict()) return ok(VK_ERROR_OUT_OF_DEVICE_MEMORY, "texture memory");
    }
    TRY(vkBindImageMemory, g.device, image, chunks[size_t(chunk)].memory, block.at);
    return true;
}

// --- loading

bool flush() {
    if (!loading) return true;
    loading = false;
    staging_at = 0;
    TRY(vkEndCommandBuffer, loader);
    auto submit = make<VkSubmitInfo>(VK_STRUCTURE_TYPE_SUBMIT_INFO);
    submit.commandBufferCount = 1;
    submit.pCommandBuffers = &loader;
    TRY(vkQueueSubmit, g.queue, 1, &submit, loaded);
    TRY(vkWaitForFences, g.device, 1, &loaded, VK_TRUE, 5000000000);
    TRY(vkResetFences, g.device, 1, &loaded);
    return true;
}

// Room for a whole picture in the staging buffer, with the loader's commands open.
uint8_t* stage(VkDeviceSize size, VkDeviceSize& at) {
    size = (size + 15) & ~VkDeviceSize(15);
    if (size > kStaging) return nullptr;
    if (staging_at + size > kStaging && !flush()) return nullptr;
    if (!loading) {
        auto begin = make<VkCommandBufferBeginInfo>(VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO);
        begin.flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT;
        if (!ok(vkBeginCommandBuffer(loader, &begin), "vkBeginCommandBuffer")) return nullptr;
        loading = true;
    }
    at = staging_at;
    staging_at += size;
    return staged + at;
}

void move(VkImage image, uint32_t levels, VkAccessFlags from, VkAccessFlags to, VkImageLayout before, VkImageLayout after,
          VkPipelineStageFlags first, VkPipelineStageFlags then) {
    auto barrier = make<VkImageMemoryBarrier>(VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER);
    barrier.srcAccessMask = from;
    barrier.dstAccessMask = to;
    barrier.oldLayout = before;
    barrier.newLayout = after;
    barrier.srcQueueFamilyIndex = barrier.dstQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED;
    barrier.image = image;
    barrier.subresourceRange = {VK_IMAGE_ASPECT_COLOR_BIT, 0, levels, 0, 1};
    vkCmdPipelineBarrier(loader, first, then, 0, 0, nullptr, 0, nullptr, 1, &barrier);
}

// One texture whose levels lie one after another in the staging buffer. Returns its slot, -1 on failure.
int upload(uint64_t key, uint32_t w, uint32_t h, uint32_t levels, VkFormat format, uint32_t block, VkDeviceSize at) {
    int slot;
    if (spare.empty() && textures.size() >= kSlots && !evict()) return -1;
    if (!spare.empty()) { slot = spare.back(); spare.pop_back(); }
    else { slot = int(textures.size()); textures.emplace_back(); }
    Texture& t = textures[size_t(slot)];
    t.key = key;
    t.used = now;
    known[key] = slot;
    auto fill = [&]() -> bool {
        auto info = make<VkImageCreateInfo>(VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO);
        info.imageType = VK_IMAGE_TYPE_2D;
        info.format = format;
        info.extent = {w, h, 1};
        info.mipLevels = levels;
        info.arrayLayers = 1;
        info.samples = VK_SAMPLE_COUNT_1_BIT;
        info.tiling = VK_IMAGE_TILING_OPTIMAL;
        info.usage = VK_IMAGE_USAGE_SAMPLED_BIT | VK_IMAGE_USAGE_TRANSFER_DST_BIT;
        TRY(vkCreateImage, g.device, &info, nullptr, &t.image);
        if (!place(t.image, t.chunk, t.block)) return false;
        move(t.image, levels, 0, VK_ACCESS_TRANSFER_WRITE_BIT, VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
             VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT);
        VkBufferImageCopy copies[6]{};
        for (uint32_t l = 0; l < levels; ++l) {
            const uint32_t lw = std::max(1u, w >> l), lh = std::max(1u, h >> l);
            copies[l].bufferOffset = at;
            copies[l].imageSubresource = {VK_IMAGE_ASPECT_COLOR_BIT, l, 0, 1};
            copies[l].imageExtent = {lw, lh, 1};
            at += block >= 8 ? VkDeviceSize((lw + 3) / 4) * ((lh + 3) / 4) * block : VkDeviceSize(lw) * lh * block;
        }
        vkCmdCopyBufferToImage(loader, staging, t.image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, levels, copies);
        move(t.image, levels, VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_SHADER_READ_BIT, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
             VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT);
        auto view = make<VkImageViewCreateInfo>(VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO);
        view.image = t.image;
        view.viewType = VK_IMAGE_VIEW_TYPE_2D;
        view.format = format;
        view.subresourceRange = {VK_IMAGE_ASPECT_COLOR_BIT, 0, levels, 0, 1};
        TRY(vkCreateImageView, g.device, &view, nullptr, &t.view);
        if (!t.set) {
            auto info2 = make<VkDescriptorSetAllocateInfo>(VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO);
            info2.descriptorPool = sets;
            info2.descriptorSetCount = 1;
            info2.pSetLayouts = &set_layout;
            TRY(vkAllocateDescriptorSets, g.device, &info2, &t.set);
        }
        const VkDescriptorImageInfo sampled{sampler, t.view, VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL};
        auto write = make<VkWriteDescriptorSet>(VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET);
        write.dstSet = t.set;
        write.descriptorCount = 1;
        write.descriptorType = VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER;
        write.pImageInfo = &sampled;
        vkUpdateDescriptorSets(g.device, 1, &write, 0, nullptr);
        return true;
    };
    ++counted.loads;
    if (fill()) return slot;
    (void)flush();  // what was recorded may name the image that goes away
    drop(slot);
    return -1;
}

int find(uint64_t key) {
    auto it = known.find(key);
    if (it == known.end()) return -1;
    textures[size_t(it->second)].used = now;
    return it->second;
}

int picture(ui::Menu& menu, int index) {
    ui::Image& i = menu.images[size_t(index)];
    const uint64_t key = i.far ? uint64_t(1) << 63 | i.far : uint64_t(uintptr_t(i.mip[0].px));
    const int have = find(key);
    if (have >= 0) return have;
    const uint32_t w = uint32_t(i.w), h = uint32_t(i.h);
    uint32_t levels = 1;
    while (levels < 6 && (w >> levels) >= 8 && (h >> levels) >= 8) ++levels;
    VkDeviceSize size = 0, at = 0;
    if (i.far) {  // see tools/vm/art.py
        const bool solid = i.far & 0x40000000u;
        const uint32_t block = solid ? 8 : 16;
        for (uint32_t l = 0; l < levels; ++l) size += VkDeviceSize((std::max(1u, w >> l) + 3) / 4) * ((std::max(1u, h >> l) + 3) / 4) * block;
        uint8_t* out = stage(size, at);
        if (!out || !menu.fetch || !menu.fetch((i.far & 0x3FFFFFFFu) * 32, out, size_t(size))) return -1;
        return upload(key, w, h, levels, solid ? VK_FORMAT_BC1_RGB_UNORM_BLOCK : VK_FORMAT_BC3_UNORM_BLOCK, block, at);
    }
    static std::vector<ui::Bitmap> maps;
    if (!menu.pixels(index, maps)) return -1;
    for (const ui::Bitmap& b : maps) size += VkDeviceSize(b.w) * uint32_t(b.h) * 4;
    uint8_t* out = stage(size, at);
    if (!out) { menu.forget(index); return -1; }
    for (const ui::Bitmap& b : maps) {
        const size_t n = size_t(b.w) * size_t(b.h);
#if __BYTE_ORDER__ == __ORDER_BIG_ENDIAN__
        std::memcpy(out, b.px, n * 4);
#else
        for (size_t k = 0; k < n; ++k) { const uint32_t v = __builtin_bswap32(b.px[k]); std::memcpy(out + k * 4, &v, 4); }
#endif
        out += n * 4;
    }
    menu.forget(index);
    return upload(key, w, h, uint32_t(maps.size()), VK_FORMAT_B8G8R8A8_UNORM, 4, at);
}

int letters(const ui::Font& f) {
    const uint64_t key = uint64_t(uintptr_t(f.px));
    const int have = find(key);
    if (have >= 0) return have;
    VkDeviceSize at;
    const size_t size = size_t(f.w) * size_t(f.h);
    uint8_t* out = stage(size, at);
    if (!out) return -1;
    std::memcpy(out, f.px, size);
    return upload(key, uint32_t(f.w), uint32_t(f.h), 1, VK_FORMAT_R8_UNORM, 1, at);
}

// A texture for each turn, written anew: the GPU may still read the other.
int picture_of_film(uint32_t turn) {
    static uint32_t w[gpu::kTurns], h[gpu::kTurns];
    const uint64_t key = 2 + turn;
    int slot = find(key);
    if (!reel.blocks) return slot;
    if (slot >= 0 && (w[turn] != reel.w || h[turn] != reel.h)) { drop(slot); slot = -1; }
    VkDeviceSize at;
    const size_t size = size_t(reel.w) * reel.h / 2;
    uint8_t* out = stage(size, at);
    if (!out) return -1;
    std::memcpy(out, reel.blocks, size);
    reel.blocks = nullptr;
    if (slot < 0) { w[turn] = reel.w; h[turn] = reel.h; return upload(key, reel.w, reel.h, 1, VK_FORMAT_BC1_RGB_UNORM_BLOCK, 8, at); }
    const VkImage image = textures[size_t(slot)].image;
    move(image, 1, 0, VK_ACCESS_TRANSFER_WRITE_BIT, VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
         VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT);
    VkBufferImageCopy copy{};
    copy.bufferOffset = at;
    copy.imageSubresource = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1};
    copy.imageExtent = {reel.w, reel.h, 1};
    vkCmdCopyBufferToImage(loader, staging, image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &copy);
    move(image, 1, VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_SHADER_READ_BIT, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
         VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT);
    return slot;
}

bool make_layout() {
    auto s = make<VkSamplerCreateInfo>(VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO);
    s.magFilter = s.minFilter = VK_FILTER_LINEAR;
    s.mipmapMode = VK_SAMPLER_MIPMAP_MODE_NEAREST;
    s.addressModeU = s.addressModeV = s.addressModeW = VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE;
    s.mipLodBias = -0.25f;  // a level goes in below 0.6 texels a pixel, as ui::Menu::level has it
    s.maxLod = 15;
    TRY(vkCreateSampler, g.device, &s, nullptr, &sampler);
    VkDescriptorSetLayoutBinding binding{};
    binding.descriptorType = VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER;
    binding.descriptorCount = 1;
    binding.stageFlags = VK_SHADER_STAGE_FRAGMENT_BIT;
    auto set_info = make<VkDescriptorSetLayoutCreateInfo>(VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO);
    set_info.bindingCount = 1;
    set_info.pBindings = &binding;
    TRY(vkCreateDescriptorSetLayout, g.device, &set_info, nullptr, &set_layout);
    const VkPushConstantRange style{VK_SHADER_STAGE_FRAGMENT_BIT, 0, sizeof(ui::TextStyle)};
    auto info = make<VkPipelineLayoutCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO);
    info.setLayoutCount = 1;
    info.pSetLayouts = &set_layout;
    info.pushConstantRangeCount = 1;
    info.pPushConstantRanges = &style;
    TRY(vkCreatePipelineLayout, g.device, &info, nullptr, &layout);
    const VkDescriptorPoolSize size{VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, kSlots};
    auto pool = make<VkDescriptorPoolCreateInfo>(VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO);
    pool.maxSets = kSlots;
    pool.poolSizeCount = 1;
    pool.pPoolSizes = &size;
    TRY(vkCreateDescriptorPool, g.device, &pool, nullptr, &sets);
    return true;
}

bool make_shader(const uint32_t* spirv, size_t size, VkShaderModule& module) {
    auto info = make<VkShaderModuleCreateInfo>(VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO);
    info.codeSize = size;
    info.pCode = spirv;
    TRY(vkCreateShaderModule, g.device, &info, nullptr, &module);
    return true;
}

bool make_pipelines() {
    VkShaderModule vertex, fragment[2];
    if (!make_shader(ui_vert_spirv, UI_VERT_SPIRV_BYTES, vertex) || !make_shader(image_frag_spirv, IMAGE_FRAG_SPIRV_BYTES, fragment[0]) ||
        !make_shader(text_frag_spirv, TEXT_FRAG_SPIRV_BYTES, fragment[1])) return false;
    const VkVertexInputBindingDescription binding{0, sizeof(ui::Corner), VK_VERTEX_INPUT_RATE_VERTEX};
    const VkVertexInputAttributeDescription attributes[] = {{0, 0, VK_FORMAT_R32G32_SFLOAT, offsetof(ui::Corner, x)},
                                                            {1, 0, VK_FORMAT_R8G8B8A8_UNORM, offsetof(ui::Corner, color)},
                                                            {2, 0, VK_FORMAT_R32G32_SFLOAT, offsetof(ui::Corner, u)}};
    auto input = make<VkPipelineVertexInputStateCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO);
    input.vertexBindingDescriptionCount = 1;
    input.pVertexBindingDescriptions = &binding;
    input.vertexAttributeDescriptionCount = 3;
    input.pVertexAttributeDescriptions = attributes;
    auto assembly = make<VkPipelineInputAssemblyStateCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO);
    assembly.topology = VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST;
    const VkViewport area{0, 0, 1280, 720, 0, 1};
    auto viewport = make<VkPipelineViewportStateCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO);
    viewport.viewportCount = viewport.scissorCount = 1;
    viewport.pViewports = &area;
    const VkDynamicState state = VK_DYNAMIC_STATE_SCISSOR;
    auto dynamic = make<VkPipelineDynamicStateCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO);
    dynamic.dynamicStateCount = 1;
    dynamic.pDynamicStates = &state;
    auto raster = make<VkPipelineRasterizationStateCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO);
    raster.polygonMode = VK_POLYGON_MODE_FILL;
    raster.cullMode = VK_CULL_MODE_NONE;
    raster.lineWidth = 1;
    auto samples = make<VkPipelineMultisampleStateCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO);
    samples.rasterizationSamples = VK_SAMPLE_COUNT_1_BIT;
    VkPipelineColorBlendAttachmentState over{};
    over.blendEnable = VK_TRUE;
    over.srcColorBlendFactor = over.srcAlphaBlendFactor = VK_BLEND_FACTOR_ONE;
    over.dstColorBlendFactor = over.dstAlphaBlendFactor = VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA;
    over.colorWriteMask = 0xF;
    auto blend = make<VkPipelineColorBlendStateCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO);
    blend.attachmentCount = 1;
    blend.pAttachments = &over;
    for (int i = 0; i < 2; ++i) {
        VkPipelineShaderStageCreateInfo stages[2] = {
            make<VkPipelineShaderStageCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO),
            make<VkPipelineShaderStageCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO)};
        stages[0].stage = VK_SHADER_STAGE_VERTEX_BIT;
        stages[0].module = vertex;
        stages[1].stage = VK_SHADER_STAGE_FRAGMENT_BIT;
        stages[1].module = fragment[i];
        stages[0].pName = stages[1].pName = "main";
        auto info = make<VkGraphicsPipelineCreateInfo>(VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO);
        info.stageCount = 2;
        info.pStages = stages;
        info.pVertexInputState = &input;
        info.pInputAssemblyState = &assembly;
        info.pViewportState = &viewport;
        info.pRasterizationState = &raster;
        info.pMultisampleState = &samples;
        info.pColorBlendState = &blend;
        info.pDynamicState = &dynamic;
        info.layout = layout;
        info.renderPass = g.pass;
        TRY(vkCreateGraphicsPipelines, g.device, VK_NULL_HANDLE, 1, &info, nullptr, i ? &words : &pictures);
    }
    return true;
}

bool make_rest() {
    auto commands = make<VkCommandBufferAllocateInfo>(VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO);
    commands.commandPool = g.pool;
    commands.level = VK_COMMAND_BUFFER_LEVEL_PRIMARY;
    commands.commandBufferCount = 1;
    TRY(vkAllocateCommandBuffers, g.device, &commands, &loader);
    auto fence = make<VkFenceCreateInfo>(VK_STRUCTURE_TYPE_FENCE_CREATE_INFO);
    TRY(vkCreateFence, g.device, &fence, nullptr, &loaded);
    constexpr VkMemoryPropertyFlags kWritten = VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;
    if (!make_buffer(VK_BUFFER_USAGE_TRANSFER_SRC_BIT, kStaging, kWritten | VK_MEMORY_PROPERTY_HOST_CACHED_BIT, staging, staged)) return false;
    for (Turn& t : turns)
        if (!make_buffer(VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, kCorners * sizeof(ui::Corner), kWritten, t.corners, t.data)) return false;
    VkDeviceSize at;
    uint8_t* out = stage(kWhite * kWhite * 4, at);
    if (!out) return false;
    std::memset(out, 255, kWhite * kWhite * 4);
    white = upload(1, kWhite, kWhite, 1, VK_FORMAT_B8G8R8A8_UNORM, 4, at);
    if (white < 0) return false;
    textures[size_t(white)].keep = true;
    return flush();
}

}  // namespace

void (*gpu::report)(const char*, int);

const char* gpu::init(const Device& d) {
    g = d;
    vkGetPhysicalDeviceMemoryProperties(g.physical, &memory);
    textures.reserve(kSlots);
    return make_layout() && make_pipelines() && make_rest() ? nullptr : failed;
}

bool gpu::prepare(uint32_t turn, ui::Menu* menu, const ui::Stream* const* streams, int count) {
    static_assert(sizeof(ui::TextStyle) == 96 && sizeof(ui::Corner) == 20, "layouts the shaders and pipelines count on");
    Turn& t = turns[turn];
    ++now;
    t.calls.clear();
    t.styles.clear();
    uint32_t corners = 0;
    for (int k = 0; k < count; ++k) {
        const ui::Stream& s = *streams[k];
        const uint32_t n = std::min(uint32_t(s.corners.size()), (kCorners - corners) / 3 * 3);
        std::memcpy(t.data + corners * sizeof(ui::Corner), s.corners.data(), n * sizeof(ui::Corner));
        const int styles = int(t.styles.size());
        t.styles.insert(t.styles.end(), s.styles.begin(), s.styles.end());
        for (const ui::Batch& b : s.batches) {
            if (b.first >= n || b.clip.x0 >= b.clip.x1 || b.clip.y0 >= b.clip.y1) continue;
            const int x = b.image == ui::kFilm ? picture_of_film(turn) : b.image >= 0 && menu ? picture(*menu, b.image) : b.font >= 0 && menu ? letters(menu->fonts[size_t(b.font)]) : white;
            if (x < 0) continue;
            Call c{x, b.font >= 0 ? styles + b.style : -1, {{b.clip.x0, b.clip.y0}, {uint32_t(b.clip.x1 - b.clip.x0), uint32_t(b.clip.y1 - b.clip.y0)}},
                   corners + b.first, std::min(b.count, n - b.first)};
            t.calls.push_back(c);
        }
        corners += n;
    }
    counted.corners = corners;
    counted.draws = uint32_t(t.calls.size());
    counted.textures = uint32_t(known.size());
    counted.bytes = 0;
    for (const Chunk& c : chunks) { counted.bytes += kChunk; for (const Block& b : c.free) counted.bytes -= b.size; }
    return flush();
}

void gpu::draw(uint32_t turn, VkCommandBuffer c) {
    const Turn& t = turns[turn];
    const VkDeviceSize start = 0;
    vkCmdBindVertexBuffers(c, 0, 1, &t.corners, &start);
    VkPipeline pipeline = VK_NULL_HANDLE;
    int texture = -1, style = -1;
    for (const Call& k : t.calls) {
        const VkPipeline want = k.style >= 0 ? words : pictures;
        if (want != pipeline) vkCmdBindPipeline(c, VK_PIPELINE_BIND_POINT_GRAPHICS, pipeline = want);
        if (k.texture != texture) {
            texture = k.texture;
            vkCmdBindDescriptorSets(c, VK_PIPELINE_BIND_POINT_GRAPHICS, layout, 0, 1, &textures[size_t(texture)].set, 0, nullptr);
        }
        if (k.style >= 0 && k.style != style) {
            style = k.style;
            vkCmdPushConstants(c, layout, VK_SHADER_STAGE_FRAGMENT_BIT, 0, sizeof(ui::TextStyle), &t.styles[size_t(style)]);
        }
        vkCmdSetScissor(c, 0, 1, &k.scissor);
        vkCmdDraw(c, k.count, 1, k.first, 0);
    }
}

void gpu::film(const uint8_t* blocks, uint32_t w, uint32_t h) { reel = {blocks, w, h}; }
const char* gpu::error() { return failed; }
gpu::Stats gpu::stats() { return counted; }
