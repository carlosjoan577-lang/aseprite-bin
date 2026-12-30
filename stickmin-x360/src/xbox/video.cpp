#include "video.h"

#include <cstring>

#include "../gpu/gpu.h"
#include "platform.h"
#include "xsdk/log.h"

namespace {

constexpr uint32_t kWidth = 1280, kHeight = 720;
constexpr uint32_t kMaxImages = 4;
constexpr VkFormat kFormat = VK_FORMAT_B8G8R8A8_UNORM;
constexpr uint64_t kTimeout = 5000000000;               // the Guide can hold a frame up for seconds
constexpr VkImageSubresourceRange kWhole{VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1};

VkInstance instance;
VkPhysicalDevice physical;
VkDevice device;
VkQueue queue;
VkSwapchainKHR swapchain;
VkRenderPass pass;
VkFramebuffer framebuffers[kMaxImages];
VkCommandPool pool;
VkSemaphore acquired, drawn;

struct Frame {  // one is recorded while the GPU may still draw the other
    VkCommandBuffer commands;
    VkFence done;
} frames[gpu::kTurns];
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
    TRY(vkEnumeratePhysicalDevices, instance, &count, &physical);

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
    TRY(vkCreateDevice, physical, &device_info, nullptr, &device);
    vkGetDeviceQueue(device, 0, 0, &queue);
    return true;
}

bool make_pass() {
    VkAttachmentDescription screen{};
    screen.format = kFormat;
    screen.samples = VK_SAMPLE_COUNT_1_BIT;
    screen.loadOp = VK_ATTACHMENT_LOAD_OP_CLEAR;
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
    TRY(vkGetPhysicalDeviceDisplayPropertiesKHR, physical, &count, &display);
    count = 1;
    VkDisplayModePropertiesKHR mode;
    TRY(vkGetDisplayModePropertiesKHR, physical, display.display, &count, &mode);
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

bool make_frames() {
    auto pool_info = make<VkCommandPoolCreateInfo>(VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO);
    pool_info.flags = VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT;
    TRY(vkCreateCommandPool, device, &pool_info, nullptr, &pool);
    auto semaphore = make<VkSemaphoreCreateInfo>(VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO);
    TRY(vkCreateSemaphore, device, &semaphore, nullptr, &acquired);
    TRY(vkCreateSemaphore, device, &semaphore, nullptr, &drawn);
    for (Frame& f : frames) {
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

bool record(const Frame& f, uint32_t image, const float* back) {
    VkCommandBuffer c = f.commands;
    auto begin = make<VkCommandBufferBeginInfo>(VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO);
    begin.flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT;
    TRY(vkBeginCommandBuffer, c, &begin);
    VkClearValue clear;
    std::memcpy(clear.color.float32, back, sizeof clear.color.float32);
    auto info = make<VkRenderPassBeginInfo>(VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO);
    info.renderPass = pass;
    info.framebuffer = framebuffers[image];
    info.renderArea.extent = {kWidth, kHeight};
    info.clearValueCount = 1;
    info.pClearValues = &clear;
    vkCmdBeginRenderPass(c, &info, VK_SUBPASS_CONTENTS_INLINE);
    gpu::draw(turn, c);
    vkCmdEndRenderPass(c);
    TRY(vkEndCommandBuffer, c);
    return true;
}

bool show(ui::Menu* menu, const ui::Stream* const* streams, int count, const float* back) {
    turn = (turn + 1) % gpu::kTurns;
    Frame& f = frames[turn];
    TRY(vkWaitForFences, device, 1, &f.done, VK_TRUE, kTimeout);
    if (!gpu::prepare(turn, menu, streams, count)) { failed = gpu::error(); return false; }
    TRY(vkResetFences, device, 1, &f.done);
    uint32_t image;
    TRY(vkAcquireNextImageKHR, device, swapchain, kTimeout, acquired, VK_NULL_HANDLE, &image);
    if (!record(f, image, back)) return false;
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
    gpu::report = [](const char* what, int code) { xsdk_log_write("video: %s returned %d", what, code); };
    if (!make_device() || !make_pass() || !make_swapchain() || !make_frames()) return failed;
    return gpu::init({physical, device, queue, pool, pass});
}

void video::present(ui::Menu* menu, const ui::Stream* const* streams, int count, const float* back) {
    if (show(menu, streams, count, back)) return;
    platform::show_error = nullptr;  // there is no screen to show it on
    platform::fatal("the display stopped working:", failed);
}
