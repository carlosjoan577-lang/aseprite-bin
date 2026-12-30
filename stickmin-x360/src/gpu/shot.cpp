// The renderer of the console on the PC's Vulkan driver, drawing into memory. For tests.
#include "shot.h"

#include <cstring>

#include "gpu.h"

namespace {

constexpr uint32_t kW = 1280, kH = 720;
constexpr VkFormat kFormat = VK_FORMAT_B8G8R8A8_UNORM;
VkDevice device;
VkQueue queue;
VkRenderPass pass;
VkFramebuffer frame;
VkImage target;
VkBuffer out;
const uint8_t* pixels;
VkCommandBuffer commands;
VkFence done;
gpu::Device g;

template <typename T>
T make(VkStructureType type) {
    T info;
    std::memset(&info, 0, sizeof info);
    info.sType = type;
    return info;
}
#define TRY(call, ...) \
    if (call(__VA_ARGS__) != VK_SUCCESS) return #call

const char* memory_for(const VkMemoryRequirements& need, VkMemoryPropertyFlags want, VkDeviceMemory& m) {
    VkPhysicalDeviceMemoryProperties p;
    vkGetPhysicalDeviceMemoryProperties(g.physical, &p);
    auto info = make<VkMemoryAllocateInfo>(VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO);
    info.allocationSize = need.size;
    while (info.memoryTypeIndex < p.memoryTypeCount && !(need.memoryTypeBits >> info.memoryTypeIndex & 1 && (p.memoryTypes[info.memoryTypeIndex].propertyFlags & want) == want)) ++info.memoryTypeIndex;
    TRY(vkAllocateMemory, device, &info, nullptr, &m);
    return nullptr;
}

const char* start() {
    auto app = make<VkApplicationInfo>(VK_STRUCTURE_TYPE_APPLICATION_INFO);
    app.apiVersion = VK_API_VERSION_1_0;
    auto instance_info = make<VkInstanceCreateInfo>(VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO);
    instance_info.pApplicationInfo = &app;
    VkInstance instance;
    TRY(vkCreateInstance, &instance_info, nullptr, &instance);
    uint32_t count = 1;
    vkEnumeratePhysicalDevices(instance, &count, &g.physical);
    if (!count) return "no Vulkan device";
    const float priority = 1;
    auto queue_info = make<VkDeviceQueueCreateInfo>(VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO);
    queue_info.queueCount = 1;
    queue_info.pQueuePriorities = &priority;
    VkPhysicalDeviceFeatures features{};
    features.textureCompressionBC = VK_TRUE;
    auto info = make<VkDeviceCreateInfo>(VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO);
    info.queueCreateInfoCount = 1;
    info.pQueueCreateInfos = &queue_info;
    info.pEnabledFeatures = &features;
    TRY(vkCreateDevice, g.physical, &info, nullptr, &device);
    vkGetDeviceQueue(device, 0, 0, &queue);
    VkAttachmentDescription a{};
    a.format = kFormat;
    a.samples = VK_SAMPLE_COUNT_1_BIT;
    a.loadOp = VK_ATTACHMENT_LOAD_OP_CLEAR;
    a.storeOp = VK_ATTACHMENT_STORE_OP_STORE;
    a.stencilLoadOp = VK_ATTACHMENT_LOAD_OP_DONT_CARE;
    a.stencilStoreOp = VK_ATTACHMENT_STORE_OP_DONT_CARE;
    a.finalLayout = VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL;
    const VkAttachmentReference reference{0, VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL};
    VkSubpassDescription subpass{};
    subpass.colorAttachmentCount = 1;
    subpass.pColorAttachments = &reference;
    auto pass_info = make<VkRenderPassCreateInfo>(VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO);
    pass_info.attachmentCount = pass_info.subpassCount = 1;
    pass_info.pAttachments = &a;
    pass_info.pSubpasses = &subpass;
    TRY(vkCreateRenderPass, device, &pass_info, nullptr, &pass);
    auto image = make<VkImageCreateInfo>(VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO);
    image.imageType = VK_IMAGE_TYPE_2D;
    image.format = kFormat;
    image.extent = {kW, kH, 1};
    image.mipLevels = image.arrayLayers = 1;
    image.samples = VK_SAMPLE_COUNT_1_BIT;
    image.usage = VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VK_IMAGE_USAGE_TRANSFER_SRC_BIT;
    TRY(vkCreateImage, device, &image, nullptr, &target);
    VkMemoryRequirements need;
    VkDeviceMemory m;
    vkGetImageMemoryRequirements(device, target, &need);
    if (const char* e = memory_for(need, 0, m)) return e;
    TRY(vkBindImageMemory, device, target, m, 0);
    auto view_info = make<VkImageViewCreateInfo>(VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO);
    view_info.image = target;
    view_info.viewType = VK_IMAGE_VIEW_TYPE_2D;
    view_info.format = kFormat;
    view_info.subresourceRange = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1};
    VkImageView view;
    TRY(vkCreateImageView, device, &view_info, nullptr, &view);
    auto frame_info = make<VkFramebufferCreateInfo>(VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO);
    frame_info.renderPass = pass;
    frame_info.attachmentCount = frame_info.layers = 1;
    frame_info.pAttachments = &view;
    frame_info.width = kW;
    frame_info.height = kH;
    TRY(vkCreateFramebuffer, device, &frame_info, nullptr, &frame);
    auto buffer = make<VkBufferCreateInfo>(VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO);
    buffer.size = kW * kH * 4;
    buffer.usage = VK_BUFFER_USAGE_TRANSFER_DST_BIT;
    TRY(vkCreateBuffer, device, &buffer, nullptr, &out);
    vkGetBufferMemoryRequirements(device, out, &need);
    if (const char* e = memory_for(need, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT, m)) return e;
    TRY(vkBindBufferMemory, device, out, m, 0);
    void* mapped;
    TRY(vkMapMemory, device, m, 0, VK_WHOLE_SIZE, 0, &mapped);
    pixels = static_cast<const uint8_t*>(mapped);
    auto pool_info = make<VkCommandPoolCreateInfo>(VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO);
    pool_info.flags = VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT;
    VkCommandPool pool;
    TRY(vkCreateCommandPool, device, &pool_info, nullptr, &pool);
    auto allocate = make<VkCommandBufferAllocateInfo>(VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO);
    allocate.commandPool = pool;
    allocate.commandBufferCount = 1;
    TRY(vkAllocateCommandBuffers, device, &allocate, &commands);
    auto fence = make<VkFenceCreateInfo>(VK_STRUCTURE_TYPE_FENCE_CREATE_INFO);
    TRY(vkCreateFence, device, &fence, nullptr, &done);
    g.device = device; g.queue = queue; g.pool = pool; g.pass = pass;
    return gpu::init(g);
}

}  // namespace

const char* gpu::shot(ui::Menu& menu, draw::Target& t, const ui::Stream* one) {
    static const char* bad = start();
    if (bad) return bad;
    static ui::Stream stream;
    static uint32_t turn;
    if (!one) { menu.record(stream); one = &stream; }
    turn = (turn + 1) % kTurns;
    if (!prepare(turn, &menu, &one, 1)) return error();
    auto begin = make<VkCommandBufferBeginInfo>(VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO);
    TRY(vkBeginCommandBuffer, commands, &begin);
    VkClearValue back;
    menu.background(back.color.float32);
    auto info = make<VkRenderPassBeginInfo>(VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO);
    info.renderPass = pass;
    info.framebuffer = frame;
    info.renderArea.extent = {kW, kH};
    info.clearValueCount = 1;
    info.pClearValues = &back;
    vkCmdBeginRenderPass(commands, &info, VK_SUBPASS_CONTENTS_INLINE);
    draw(turn, commands);
    vkCmdEndRenderPass(commands);
    VkBufferImageCopy copy{};
    copy.imageSubresource = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1};
    copy.imageExtent = {kW, kH, 1};
    vkCmdCopyImageToBuffer(commands, target, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, out, 1, &copy);
    TRY(vkEndCommandBuffer, commands);
    auto submit = make<VkSubmitInfo>(VK_STRUCTURE_TYPE_SUBMIT_INFO);
    submit.commandBufferCount = 1;
    submit.pCommandBuffers = &commands;
    TRY(vkQueueSubmit, queue, 1, &submit, done);
    TRY(vkWaitForFences, device, 1, &done, VK_TRUE, 10000000000);
    TRY(vkResetFences, device, 1, &done);
    t.w = kW; t.h = kH;
    t.px.resize(size_t(kW) * kH);
    for (size_t i = 0; i < t.px.size(); ++i) t.px[i] = uint32_t(pixels[i * 4]) << 24 | uint32_t(pixels[i * 4 + 1]) << 16 | uint32_t(pixels[i * 4 + 2]) << 8;
    return nullptr;
}
