#include "video.h"

#include <vulkan4xenon.h>

#include <cstring>

#include "platform.h"
#include "xsdk/log.h"

extern "C" {
#include "screen_shaders.h"
}

namespace {

constexpr uint32_t kWidth = 1280, kHeight = 720, kFrameBytes = kWidth * kHeight * 4;
constexpr uint32_t kFrames = 2, kMaxImages = 4;
constexpr VkFormat kFormat = VK_FORMAT_B8G8R8A8_UNORM;  // the byte order of a draw::Target word
constexpr uint64_t kTimeout = 5000000000;               // the Guide can hold a frame up for seconds
constexpr VkImageSubresourceRange kWhole{VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1};

VkInstance instance;
VkPhysicalDevice gpu;
VkDevice device;
VkQueue queue;
VkSwapchainKHR swapchain;
VkRenderPass pass;
VkFramebuffer framebuffers[kMaxImages];
VkPipelineLayout layout;
VkPipeline pipeline;
VkDescriptorSet set;
VkBuffer quad;
VkImage texture;
VkSemaphore acquired, drawn;

struct Frame {  // one is painted by the CPU while the GPU may still read the other
    VkBuffer staging;
    uint8_t* pixels;
    VkCommandBuffer commands;
    VkFence done;
} frames[kFrames];
uint32_t turn;

const char* failed;

bool ok(VkResult r, const char* call) {
    if (r == VK_SUCCESS) return true;
    xsdk_log_write("video: %s returned %d", call, int(r));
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

bool allocate(const VkMemoryRequirements& need, VkDeviceMemory& memory) {
    auto info = make<VkMemoryAllocateInfo>(VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO);
    info.allocationSize = need.size;
    info.memoryTypeIndex = 0;  // device local and host visible; the copy below only runs on the GPU from this type
    TRY(vkAllocateMemory, device, &info, nullptr, &memory);
    return true;
}

bool make_buffer(VkBufferUsageFlags usage, uint32_t size, VkBuffer& buffer, uint8_t*& data) {
    auto info = make<VkBufferCreateInfo>(VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO);
    info.size = size;
    info.usage = usage;
    TRY(vkCreateBuffer, device, &info, nullptr, &buffer);
    VkMemoryRequirements need;
    vkGetBufferMemoryRequirements(device, buffer, &need);
    VkDeviceMemory memory;
    if (!allocate(need, memory)) return false;
    TRY(vkBindBufferMemory, device, buffer, memory, 0);
    void* mapped;
    TRY(vkMapMemory, device, memory, 0, VK_WHOLE_SIZE, 0, &mapped);
    data = static_cast<uint8_t*>(mapped);
    return true;
}

bool make_view(VkImage image, VkImageView& view) {
    auto info = make<VkImageViewCreateInfo>(VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO);
    info.image = image;
    info.viewType = VK_IMAGE_VIEW_TYPE_2D;
    info.format = kFormat;
    info.subresourceRange = kWhole;
    TRY(vkCreateImageView, device, &info, nullptr, &view);
    return true;
}

bool make_device() {
    auto app = make<VkApplicationInfo>(VK_STRUCTURE_TYPE_APPLICATION_INFO);
    app.pApplicationName = "stickmin-x360";
    app.apiVersion = VK_API_VERSION_1_0;
    static const char* const surface_extensions[] = {VK_KHR_SURFACE_EXTENSION_NAME, VK_KHR_DISPLAY_EXTENSION_NAME};
    auto info = make<VkInstanceCreateInfo>(VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO);
    info.pApplicationInfo = &app;
    info.enabledExtensionCount = 2;
    info.ppEnabledExtensionNames = surface_extensions;
    TRY(vkCreateInstance, &info, nullptr, &instance);
    uint32_t count = 1;
    TRY(vkEnumeratePhysicalDevices, instance, &count, &gpu);

    const float priority = 1;
    auto queue_info = make<VkDeviceQueueCreateInfo>(VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO);
    queue_info.queueCount = 1;
    queue_info.pQueuePriorities = &priority;
    static const char* const swapchain_extension = VK_KHR_SWAPCHAIN_EXTENSION_NAME;
    auto device_info = make<VkDeviceCreateInfo>(VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO);
    device_info.queueCreateInfoCount = 1;
    device_info.pQueueCreateInfos = &queue_info;
    device_info.enabledExtensionCount = 1;
    device_info.ppEnabledExtensionNames = &swapchain_extension;
    TRY(vkCreateDevice, gpu, &device_info, nullptr, &device);
    vkGetDeviceQueue(device, 0, 0, &queue);
    return true;
}

bool make_pass() {
    VkAttachmentDescription screen{};
    screen.format = kFormat;
    screen.samples = VK_SAMPLE_COUNT_1_BIT;
    screen.loadOp = VK_ATTACHMENT_LOAD_OP_DONT_CARE;  // the frame covers it
    screen.storeOp = VK_ATTACHMENT_STORE_OP_STORE;
    screen.stencilLoadOp = VK_ATTACHMENT_LOAD_OP_DONT_CARE;
    screen.stencilStoreOp = VK_ATTACHMENT_STORE_OP_DONT_CARE;
    screen.finalLayout = VK_IMAGE_LAYOUT_PRESENT_SRC_KHR;
    const VkAttachmentReference reference{0, VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL};
    VkSubpassDescription subpass{};
    subpass.colorAttachmentCount = 1;
    subpass.pColorAttachments = &reference;
    auto info = make<VkRenderPassCreateInfo>(VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO);
    info.attachmentCount = 1;
    info.pAttachments = &screen;
    info.subpassCount = 1;
    info.pSubpasses = &subpass;
    TRY(vkCreateRenderPass, device, &info, nullptr, &pass);
    return true;
}

bool make_swapchain() {
    uint32_t count = 1;
    VkDisplayPropertiesKHR display;
    TRY(vkGetPhysicalDeviceDisplayPropertiesKHR, gpu, &count, &display);
    count = 1;
    VkDisplayModePropertiesKHR mode;
    TRY(vkGetDisplayModePropertiesKHR, gpu, display.display, &count, &mode);
    auto surface_info = make<VkDisplaySurfaceCreateInfoKHR>(VK_STRUCTURE_TYPE_DISPLAY_SURFACE_CREATE_INFO_KHR);
    surface_info.displayMode = mode.displayMode;
    surface_info.transform = VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR;
    surface_info.alphaMode = VK_DISPLAY_PLANE_ALPHA_OPAQUE_BIT_KHR;
    surface_info.imageExtent = {kWidth, kHeight};
    VkSurfaceKHR surface;
    TRY(vkCreateDisplayPlaneSurfaceKHR, instance, &surface_info, nullptr, &surface);

    auto info = make<VkSwapchainCreateInfoKHR>(VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR);
    info.surface = surface;
    info.minImageCount = 3;
    info.imageFormat = kFormat;
    info.imageColorSpace = VK_COLOR_SPACE_SRGB_NONLINEAR_KHR;
    info.imageExtent = {kWidth, kHeight};
    info.imageArrayLayers = 1;
    info.imageUsage = VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT;
    info.preTransform = VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR;
    info.compositeAlpha = VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR;
    info.presentMode = VK_PRESENT_MODE_FIFO_KHR;
    info.clipped = VK_TRUE;
    TRY(vkCreateSwapchainKHR, device, &info, nullptr, &swapchain);

    VkImage images[kMaxImages];
    count = kMaxImages;
    TRY(vkGetSwapchainImagesKHR, device, swapchain, &count, images);
    for (uint32_t i = 0; i < count; ++i) {
        VkImageView view;
        if (!make_view(images[i], view)) return false;
        auto target = make<VkFramebufferCreateInfo>(VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO);
        target.renderPass = pass;
        target.attachmentCount = 1;
        target.pAttachments = &view;
        target.width = kWidth;
        target.height = kHeight;
        target.layers = 1;
        TRY(vkCreateFramebuffer, device, &target, nullptr, &framebuffers[i]);
    }
    return true;
}

bool make_texture() {
    auto info = make<VkImageCreateInfo>(VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO);
    info.imageType = VK_IMAGE_TYPE_2D;
    info.format = kFormat;
    info.extent = {kWidth, kHeight, 1};
    info.mipLevels = 1;
    info.arrayLayers = 1;
    info.samples = VK_SAMPLE_COUNT_1_BIT;
    info.tiling = VK_IMAGE_TILING_OPTIMAL;
    info.usage = VK_IMAGE_USAGE_SAMPLED_BIT | VK_IMAGE_USAGE_TRANSFER_DST_BIT;
    TRY(vkCreateImage, device, &info, nullptr, &texture);
    VkMemoryRequirements need;
    vkGetImageMemoryRequirements(device, texture, &need);
    VkDeviceMemory memory;
    if (!allocate(need, memory)) return false;
    TRY(vkBindImageMemory, device, texture, memory, 0);
    VkDescriptorImageInfo sampled{};
    sampled.imageLayout = VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL;
    if (!make_view(texture, sampled.imageView)) return false;
    auto sampler = make<VkSamplerCreateInfo>(VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO);
    sampler.addressModeU = sampler.addressModeV = sampler.addressModeW = VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE;
    TRY(vkCreateSampler, device, &sampler, nullptr, &sampled.sampler);  // nearest: one texel is one pixel

    VkDescriptorSetLayoutBinding binding{};
    binding.descriptorType = VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER;
    binding.descriptorCount = 1;
    binding.stageFlags = VK_SHADER_STAGE_FRAGMENT_BIT;
    auto set_info = make<VkDescriptorSetLayoutCreateInfo>(VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO);
    set_info.bindingCount = 1;
    set_info.pBindings = &binding;
    VkDescriptorSetLayout set_layout;
    TRY(vkCreateDescriptorSetLayout, device, &set_info, nullptr, &set_layout);
    auto layout_info = make<VkPipelineLayoutCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO);
    layout_info.setLayoutCount = 1;
    layout_info.pSetLayouts = &set_layout;
    TRY(vkCreatePipelineLayout, device, &layout_info, nullptr, &layout);

    const VkDescriptorPoolSize size{VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, 1};
    auto pool_info = make<VkDescriptorPoolCreateInfo>(VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO);
    pool_info.maxSets = 1;
    pool_info.poolSizeCount = 1;
    pool_info.pPoolSizes = &size;
    VkDescriptorPool pool;
    TRY(vkCreateDescriptorPool, device, &pool_info, nullptr, &pool);
    auto set_allocate = make<VkDescriptorSetAllocateInfo>(VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO);
    set_allocate.descriptorPool = pool;
    set_allocate.descriptorSetCount = 1;
    set_allocate.pSetLayouts = &set_layout;
    TRY(vkAllocateDescriptorSets, device, &set_allocate, &set);
    auto write = make<VkWriteDescriptorSet>(VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET);
    write.dstSet = set;
    write.descriptorCount = 1;
    write.descriptorType = VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER;
    write.pImageInfo = &sampled;
    vkUpdateDescriptorSets(device, 1, &write, 0, nullptr);
    return true;
}

bool make_shader(const uint32_t* spirv, size_t size, VkShaderModule& module) {
    auto info = make<VkShaderModuleCreateInfo>(VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO);
    info.codeSize = size;
    info.pCode = spirv;
    TRY(vkCreateShaderModule, device, &info, nullptr, &module);
    return true;
}

bool make_pipeline() {
    static const float corners[6][6] = {
        {-1, -1, 0, 1, 0, 0}, {1, -1, 0, 1, 1, 0}, {-1, 1, 0, 1, 0, 1},
        {1, -1, 0, 1, 1, 0},  {1, 1, 0, 1, 1, 1},  {-1, 1, 0, 1, 0, 1},
    };
    uint8_t* vertices;
    if (!make_buffer(VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, sizeof corners, quad, vertices)) return false;
    std::memcpy(vertices, corners, sizeof corners);

    VkPipelineShaderStageCreateInfo stages[2] = {
        make<VkPipelineShaderStageCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO),
        make<VkPipelineShaderStageCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO)};
    stages[0].stage = VK_SHADER_STAGE_VERTEX_BIT;
    stages[1].stage = VK_SHADER_STAGE_FRAGMENT_BIT;
    stages[0].pName = stages[1].pName = "main";
    if (!make_shader(screen_vert_spirv, SCREEN_VERT_SPIRV_BYTES, stages[0].module) ||
        !make_shader(screen_frag_spirv, SCREEN_FRAG_SPIRV_BYTES, stages[1].module)) return false;

    const VkVertexInputBindingDescription binding{0, sizeof corners[0], VK_VERTEX_INPUT_RATE_VERTEX};
    const VkVertexInputAttributeDescription attributes[] = {{0, 0, VK_FORMAT_R32G32B32A32_SFLOAT, 0},
                                                            {1, 0, VK_FORMAT_R32G32_SFLOAT, 16}};
    auto input = make<VkPipelineVertexInputStateCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO);
    input.vertexBindingDescriptionCount = 1;
    input.pVertexBindingDescriptions = &binding;
    input.vertexAttributeDescriptionCount = 2;
    input.pVertexAttributeDescriptions = attributes;
    auto assembly =
        make<VkPipelineInputAssemblyStateCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO);
    assembly.topology = VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST;
    const VkViewport area{0, 0, float(kWidth), float(kHeight), 0, 1};
    const VkRect2D scissor{{0, 0}, {kWidth, kHeight}};
    auto viewport = make<VkPipelineViewportStateCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO);
    viewport.viewportCount = viewport.scissorCount = 1;
    viewport.pViewports = &area;
    viewport.pScissors = &scissor;
    auto raster = make<VkPipelineRasterizationStateCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO);
    raster.polygonMode = VK_POLYGON_MODE_FILL;
    raster.cullMode = VK_CULL_MODE_NONE;
    raster.lineWidth = 1;
    auto samples = make<VkPipelineMultisampleStateCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO);
    samples.rasterizationSamples = VK_SAMPLE_COUNT_1_BIT;
    VkPipelineColorBlendAttachmentState opaque{};
    opaque.colorWriteMask = 0xF;
    auto blend = make<VkPipelineColorBlendStateCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO);
    blend.attachmentCount = 1;
    blend.pAttachments = &opaque;

    auto info = make<VkGraphicsPipelineCreateInfo>(VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO);
    info.stageCount = 2;
    info.pStages = stages;
    info.pVertexInputState = &input;
    info.pInputAssemblyState = &assembly;
    info.pViewportState = &viewport;
    info.pRasterizationState = &raster;
    info.pMultisampleState = &samples;
    info.pColorBlendState = &blend;
    info.layout = layout;
    info.renderPass = pass;
    TRY(vkCreateGraphicsPipelines, device, VK_NULL_HANDLE, 1, &info, nullptr, &pipeline);
    return true;
}

bool make_frames() {
    auto pool_info = make<VkCommandPoolCreateInfo>(VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO);
    pool_info.flags = VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT;
    VkCommandPool pool;
    TRY(vkCreateCommandPool, device, &pool_info, nullptr, &pool);
    auto semaphore = make<VkSemaphoreCreateInfo>(VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO);
    TRY(vkCreateSemaphore, device, &semaphore, nullptr, &acquired);
    TRY(vkCreateSemaphore, device, &semaphore, nullptr, &drawn);
    for (Frame& f : frames) {
        if (!make_buffer(VK_BUFFER_USAGE_TRANSFER_SRC_BIT, kFrameBytes, f.staging, f.pixels)) return false;
        auto commands = make<VkCommandBufferAllocateInfo>(VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO);
        commands.commandPool = pool;
        commands.level = VK_COMMAND_BUFFER_LEVEL_PRIMARY;
        commands.commandBufferCount = 1;
        TRY(vkAllocateCommandBuffers, device, &commands, &f.commands);
        auto fence = make<VkFenceCreateInfo>(VK_STRUCTURE_TYPE_FENCE_CREATE_INFO);
        fence.flags = VK_FENCE_CREATE_SIGNALED_BIT;
        TRY(vkCreateFence, device, &fence, nullptr, &f.done);
    }
    return true;
}

void move(VkCommandBuffer c, VkAccessFlags from, VkAccessFlags to, VkImageLayout before, VkImageLayout after,
          VkPipelineStageFlags first, VkPipelineStageFlags then) {
    auto barrier = make<VkImageMemoryBarrier>(VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER);
    barrier.srcAccessMask = from;
    barrier.dstAccessMask = to;
    barrier.oldLayout = before;
    barrier.newLayout = after;
    barrier.srcQueueFamilyIndex = barrier.dstQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED;
    barrier.image = texture;
    barrier.subresourceRange = kWhole;
    vkCmdPipelineBarrier(c, first, then, 0, 0, nullptr, 0, nullptr, 1, &barrier);
}

bool record(const Frame& f, uint32_t image) {
    VkCommandBuffer c = f.commands;
    auto begin = make<VkCommandBufferBeginInfo>(VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO);
    begin.flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT;
    TRY(vkBeginCommandBuffer, c, &begin);
    move(c, 0, VK_ACCESS_TRANSFER_WRITE_BIT, VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
         VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT);
    VkBufferImageCopy copy{};
    copy.imageSubresource = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1};
    copy.imageExtent = {kWidth, kHeight, 1};
    vkCmdCopyBufferToImage(c, f.staging, texture, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &copy);
    move(c, VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_SHADER_READ_BIT, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
         VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT);
    auto info = make<VkRenderPassBeginInfo>(VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO);
    info.renderPass = pass;
    info.framebuffer = framebuffers[image];
    info.renderArea.extent = {kWidth, kHeight};
    vkCmdBeginRenderPass(c, &info, VK_SUBPASS_CONTENTS_INLINE);
    vkCmdBindPipeline(c, VK_PIPELINE_BIND_POINT_GRAPHICS, pipeline);
    vkCmdBindDescriptorSets(c, VK_PIPELINE_BIND_POINT_GRAPHICS, layout, 0, 1, &set, 0, nullptr);
    const VkDeviceSize start = 0;
    vkCmdBindVertexBuffers(c, 0, 1, &quad, &start);
    vkCmdDraw(c, 6, 1, 0, 0);
    vkCmdEndRenderPass(c);
    TRY(vkEndCommandBuffer, c);
    return true;
}

// Scaled to the screen by nearest texel where the target is smaller. memcpy, as this memory takes no merged stores.
void upload(uint8_t* pixels, const draw::Target& t) {
    if (uint32_t(t.w) == kWidth && uint32_t(t.h) == kHeight) {
        std::memcpy(pixels, t.px.data(), kFrameBytes);
        return;
    }
    static uint32_t row[kWidth];
    for (uint32_t y = 0; y < kHeight; ++y) {
        const uint32_t* src = &t.px[size_t(y * uint32_t(t.h) / kHeight) * size_t(t.w)];
        for (uint32_t x = 0; x < kWidth; ++x) row[x] = src[x * uint32_t(t.w) / kWidth];
        std::memcpy(pixels + y * sizeof row, row, sizeof row);
    }
}

bool show(const draw::Target& t) {
    Frame& f = frames[turn];
    turn = (turn + 1) % kFrames;
    TRY(vkWaitForFences, device, 1, &f.done, VK_TRUE, kTimeout);
    TRY(vkResetFences, device, 1, &f.done);
    upload(f.pixels, t);
    uint32_t image;
    TRY(vkAcquireNextImageKHR, device, swapchain, kTimeout, acquired, VK_NULL_HANDLE, &image);
    if (!record(f, image)) return false;
    const VkPipelineStageFlags stage = VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT;
    auto submit = make<VkSubmitInfo>(VK_STRUCTURE_TYPE_SUBMIT_INFO);
    submit.waitSemaphoreCount = submit.signalSemaphoreCount = submit.commandBufferCount = 1;
    submit.pWaitSemaphores = &acquired;
    submit.pWaitDstStageMask = &stage;
    submit.pCommandBuffers = &f.commands;
    submit.pSignalSemaphores = &drawn;
    TRY(vkQueueSubmit, queue, 1, &submit, f.done);
    auto info = make<VkPresentInfoKHR>(VK_STRUCTURE_TYPE_PRESENT_INFO_KHR);
    info.waitSemaphoreCount = info.swapchainCount = 1;
    info.pWaitSemaphores = &drawn;
    info.pSwapchains = &swapchain;
    info.pImageIndices = &image;
    TRY(vkQueuePresentKHR, queue, &info);
    return true;
}

}  // namespace

const char* video::init() {
    return make_device() && make_pass() && make_swapchain() && make_texture() && make_pipeline() && make_frames() ? nullptr
                                                                                                                  : failed;
}

void video::present(const draw::Target& t) {
    if (show(t)) return;
    platform::show_error = nullptr;  // there is no screen to show it on
    platform::fatal("the display stopped working:", failed);
}
