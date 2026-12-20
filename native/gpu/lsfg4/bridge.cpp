// SPDX-License-Identifier: GPL-3.0-only
#define NOMINMAX
#define VK_USE_PLATFORM_WIN32_KHR
#include <cstdio>
#include <d3d12.h>
#include <memory>
#include <stdexcept>
#include <windows.h>
#include <wrl/client.h>
// Adapted from LSFG4-VK examples/replay.cpp. External textures stay on the GPU.
#include <algorithm>
#include <array>
#include <cstring>
#include <ff4/session.hpp>
#include <string>
#include <vector>

namespace {
void check(VkResult result, const char *operation) {
  if (result != VK_SUCCESS)
    throw std::runtime_error(std::string(operation) + " failed (" +
                             std::to_string(result) + ")");
}
struct Gpu {
  VkInstance instance{};
  ff4::Device device{};
  uint32_t family{};
  VkQueue queue{};
  VkCommandPool pool{};
  VkCommandBuffer cmd{};

  std::array<VkDeviceMemory, 8> backing{};
  std::array<VkImage, 8> image{};
  VkExtent2D size{};

  Gpu() = default;
  Gpu(const Gpu &) = delete;
  Gpu &operator=(const Gpu &) = delete;
  ~Gpu() {
    auto d = device.device;
    if (d) {
      vkDeviceWaitIdle(d);
      vkDestroyCommandPool(d, pool, nullptr);

      for (size_t i = 0; i < image.size(); ++i) {
        vkDestroyImage(d, image[i], nullptr);
        vkFreeMemory(d, backing[i], nullptr);
      }
      vkDestroyDevice(d, nullptr);
    }
    if (instance)
      vkDestroyInstance(instance, nullptr);
  }

  void open(LUID luid, bool mixed) {
    VkApplicationInfo app{VK_STRUCTURE_TYPE_APPLICATION_INFO};
    uint32_t loader = 0;
    check(vkEnumerateInstanceVersion(&loader), "Vulkan loader");
    app.apiVersion = std::min(loader, uint32_t(VK_API_VERSION_1_2));
    app.pApplicationName = "OpenPlayer";
    VkInstanceCreateInfo ci{VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO};
    ci.pApplicationInfo = &app;
    check(vkCreateInstance(&ci, nullptr, &instance), "vkCreateInstance");
    uint32_t count = 0;
    check(vkEnumeratePhysicalDevices(instance, &count, nullptr),
          "enumerate GPUs");
    std::vector<VkPhysicalDevice> devices(count);
    check(vkEnumeratePhysicalDevices(instance, &count, devices.data()),
          "enumerate GPUs");
    std::string why = "D3D12 LUID " + std::to_string(luid.LowPart);
    for (auto p : devices) {
      VkPhysicalDeviceProperties props{};
      vkGetPhysicalDeviceProperties(p, &props);
      VkPhysicalDeviceIDProperties id{
          VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES};
      VkPhysicalDeviceProperties2 p2{
          VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2, &id};
      vkGetPhysicalDeviceProperties2(p, &p2);
      LUID found{};
      memcpy(&found, id.deviceLUID, sizeof found);
      why += " Vulkan " + std::to_string(found.LowPart);
      if (props.apiVersion < VK_API_VERSION_1_2 || !id.deviceLUIDValid ||
          memcmp(&luid, id.deviceLUID, sizeof luid))
        continue;
      why += " matched";
      if (props.deviceType == VK_PHYSICAL_DEVICE_TYPE_CPU || !ff4::supports(p))
        continue;
      if (mixed && !ff4::supportsMixedPrecision(p))
        continue;
      uint32_t n = 0;
      vkGetPhysicalDeviceQueueFamilyProperties(p, &n, nullptr);
      std::vector<VkQueueFamilyProperties> qs(n);
      vkGetPhysicalDeviceQueueFamilyProperties(p, &n, qs.data());
      for (uint32_t i = 0; i < n; ++i) {
        if (!(qs[i].queueFlags & VK_QUEUE_COMPUTE_BIT))
          continue;
        float priority = 1.f;
        VkDeviceQueueCreateInfo queueInfo{
            VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO};
        queueInfo.pQueuePriorities = &priority;
        queueInfo.queueFamilyIndex = i;
        queueInfo.queueCount = 1;
        VkPhysicalDeviceVulkanMemoryModelFeatures memory{
            VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_MEMORY_MODEL_FEATURES};
        memory.vulkanMemoryModel = VK_TRUE;
        VkPhysicalDeviceShaderFloat16Int8Features precision{
            VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FLOAT16_INT8_FEATURES};
        if (mixed) {
          precision.shaderFloat16 = VK_TRUE;
          memory.pNext = &precision;
        }
        VkPhysicalDeviceFeatures f{};
        f.robustBufferAccess = f.shaderStorageImageExtendedFormats =
            f.shaderStorageImageWriteWithoutFormat = VK_TRUE;
        VkDeviceCreateInfo dc{VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO, &memory};
        const char *ext[] = {"VK_KHR_external_memory_win32",
                             "VK_KHR_external_semaphore_win32"};
        dc.ppEnabledExtensionNames = ext;
        dc.enabledExtensionCount = 2;
        VkPhysicalDeviceTimelineSemaphoreFeatures tf{
            VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TIMELINE_SEMAPHORE_FEATURES};
        tf.timelineSemaphore = VK_TRUE;
        tf.pNext = memory.pNext;
        memory.pNext = &tf;
        dc.pEnabledFeatures = &f;
        dc.queueCreateInfoCount = 1;
        dc.pQueueCreateInfos = &queueInfo;
        VkDevice d{};
        auto result = vkCreateDevice(p, &dc, nullptr, &d);
        if (result != VK_SUCCESS) {
          why += " vkCreateDevice=" + std::to_string(result);
          continue;
        }
        device = {p, d};
        device.mixedWeightDots = mixed;
        family = i;
        vkGetDeviceQueue(d, i, 0, &queue);
        device.probeQueue = queue;
        device.probeFamily = family;
        return;
      }
    }
    throw std::runtime_error("No eligible Vulkan queue. " + why);
  }
  ff4::Images prepare(ff4::Config config) {
    size = config.extent;

    auto d = device.device;
    VkCommandPoolCreateInfo pi{VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO};
    pi.queueFamilyIndex = family;
    pi.flags = VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT;
    check(vkCreateCommandPool(d, &pi, nullptr, &pool), "create pool");
    VkCommandBufferAllocateInfo ai{
        VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO};
    ai.commandPool = pool;
    ai.commandBufferCount = 1;
    check(vkAllocateCommandBuffers(d, &ai, &cmd), "allocate commands");
    const unsigned count = config.multiplier * 2;
    for (uint32_t i = 0; i < count; ++i) {
      VkImageCreateInfo info{VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO};
      VkExternalMemoryImageCreateInfo em{
          VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO};
      em.handleTypes = VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_RESOURCE_BIT;
      info.pNext = &em;
      info.imageType = VK_IMAGE_TYPE_2D;
      info.format = VK_FORMAT_R8G8B8A8_UNORM;
      info.extent = {size.width, size.height, 1};
      info.arrayLayers = info.mipLevels = 1;
      info.samples = VK_SAMPLE_COUNT_1_BIT;
      info.usage =
          i < 2
              ? (VK_IMAGE_USAGE_SAMPLED_BIT | VK_IMAGE_USAGE_TRANSFER_DST_BIT)
              : (VK_IMAGE_USAGE_STORAGE_BIT | VK_IMAGE_USAGE_TRANSFER_SRC_BIT);
      check(vkCreateImage(d, &info, nullptr, &image[i]), "create image");
    }
    return {image[0], image[1], {image.begin() + 2, image.begin() + count}};
  }
};
using Microsoft::WRL::ComPtr;
void ok(HRESULT h) {
  if (FAILED(h))
    throw std::runtime_error("DX error " + std::to_string(h));
}
using Tex = ComPtr<ID3D12Resource>;
struct Bridge {
  Gpu &g;
  ComPtr<ID3D12Device> dx;
  ComPtr<ID3D12CommandQueue> q;
  ComPtr<ID3D12CommandAllocator> alloc;
  ComPtr<ID3D12GraphicsCommandList> list;
  ComPtr<ID3D12Fence> fence;
  VkSemaphore timeline{};
  std::array<Tex, 8> shared;
  uint32_t bank{}, first{}, count{};
  struct Handle {
    HANDLE h{};
    ~Handle() {
      if (h)
        CloseHandle(h);
    }
  };
  Handle event{CreateEventW(nullptr, FALSE, FALSE, nullptr)};
  uint64_t serial = 0;
  unsigned mult;
  HANDLE handle(ID3D12DeviceChild *obj) {
    HANDLE h{};
    ok(dx->CreateSharedHandle(obj, nullptr, GENERIC_ALL, nullptr, &h));
    return h;
  }
  Tex resource(bool storage) {
    D3D12_HEAP_PROPERTIES props{D3D12_HEAP_TYPE_DEFAULT};
    D3D12_RESOURCE_DESC d{};
    d.Dimension = D3D12_RESOURCE_DIMENSION_TEXTURE2D;
    d.Width = g.size.width;
    d.Height = g.size.height;
    d.DepthOrArraySize = d.MipLevels = d.SampleDesc.Count = 1;
    d.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
    d.Layout = D3D12_TEXTURE_LAYOUT_UNKNOWN;
    if (storage)
      d.Flags = D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS;
    Tex t;
    ok(dx->CreateCommittedResource(&props, D3D12_HEAP_FLAG_SHARED, &d,
                                   D3D12_RESOURCE_STATE_COMMON, nullptr,
                                   IID_PPV_ARGS(&t)));
    return t;
  }
  Bridge(Gpu &gpu, unsigned m, ID3D12Device *device, ID3D12CommandQueue *queue)
      : g(gpu), dx(device), q(queue), mult(m) {}
  void init() {
    if (!event.h)
      throw std::runtime_error("CreateEvent");
    auto dev = g.device.device;
    const auto desc = q->GetDesc();
    ok(dx->CreateCommandAllocator(desc.Type, IID_PPV_ARGS(&alloc)));
    ok(dx->CreateCommandList(0, desc.Type, alloc.Get(), nullptr,
                             IID_PPV_ARGS(&list)));
    ok(list->Close());
    ok(dx->CreateFence(0, D3D12_FENCE_FLAG_SHARED, IID_PPV_ARGS(&fence)));
    VkSemaphoreTypeCreateInfo type{
        VK_STRUCTURE_TYPE_SEMAPHORE_TYPE_CREATE_INFO};
    type.semaphoreType = VK_SEMAPHORE_TYPE_TIMELINE;
    VkSemaphoreCreateInfo create{VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO,
                                 &type};
    check(vkCreateSemaphore(dev, &create, nullptr, &timeline), "timeline");
    VkImportSemaphoreWin32HandleInfoKHR imp{
        VK_STRUCTURE_TYPE_IMPORT_SEMAPHORE_WIN32_HANDLE_INFO_KHR};
    imp.semaphore = timeline;
    imp.handleType = VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_D3D12_FENCE_BIT;
    Handle fh{handle(fence.Get())};
    imp.handle = fh.h;
    auto importFn = (PFN_vkImportSemaphoreWin32HandleKHR)vkGetDeviceProcAddr(
        dev, "vkImportSemaphoreWin32HandleKHR");
    if (!importFn)
      throw std::runtime_error("semaphore import unsupported");
    check(importFn(dev, &imp), "import fence");
    VkPhysicalDeviceMemoryProperties mp{};
    vkGetPhysicalDeviceMemoryProperties(g.device.physical, &mp);
    auto memPropsFn =
        (PFN_vkGetMemoryWin32HandlePropertiesKHR)vkGetDeviceProcAddr(
            dev, "vkGetMemoryWin32HandlePropertiesKHR");
    if (!memPropsFn)
      throw std::runtime_error("memory import unsupported");
    for (unsigned i = 0; i < 2 * mult; i++) {
      shared[i] = resource(i >= 2);
      VkMemoryDedicatedAllocateInfo ded{
          VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO};
      ded.image = g.image[i];
      VkImportMemoryWin32HandleInfoKHR win{
          VK_STRUCTURE_TYPE_IMPORT_MEMORY_WIN32_HANDLE_INFO_KHR, &ded};
      win.handleType = VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_RESOURCE_BIT;
      Handle th{handle(shared[i].Get())};
      win.handle = th.h;
      VkMemoryWin32HandlePropertiesKHR props{
          VK_STRUCTURE_TYPE_MEMORY_WIN32_HANDLE_PROPERTIES_KHR};
      check(memPropsFn(dev, win.handleType, win.handle, &props),
            "memory props");
      VkMemoryRequirements req;
      vkGetImageMemoryRequirements(dev, g.image[i], &req);
      VkMemoryAllocateInfo ai{VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO, &win};
      ai.allocationSize = req.size;
      unsigned j = 0;
      for (; j < mp.memoryTypeCount; j++)
        if ((props.memoryTypeBits & req.memoryTypeBits & (1u << j)) &&
            (mp.memoryTypes[j].propertyFlags &
             VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT))
          break;
      if (j == mp.memoryTypeCount)
        throw std::runtime_error("memory type");
      ai.memoryTypeIndex = j;
      check(vkAllocateMemory(dev, &ai, nullptr, &g.backing[i]),
            "import texture");
      check(vkBindImageMemory(dev, g.image[i], g.backing[i], 0), "bind");
    }
    beginVk();
    ownership(false, true);
    submitVk();
    waitIdle();
  }
  ~Bridge() {
    vkDeviceWaitIdle(g.device.device);
    vkDestroySemaphore(g.device.device, timeline, nullptr);
  }
  void beginVk() {
    VkCommandBufferBeginInfo b{VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO};
    check(vkBeginCommandBuffer(g.cmd, &b), "begin");
  }
  void ownership(bool acq, bool first = false) {
    for (unsigned i = 0; i < 2 * mult; i++) {
      VkImageMemoryBarrier b{VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER};
      b.image = g.image[i];
      b.oldLayout = first ? VK_IMAGE_LAYOUT_UNDEFINED : VK_IMAGE_LAYOUT_GENERAL;
      b.newLayout = VK_IMAGE_LAYOUT_GENERAL;
      b.subresourceRange = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1};
      b.srcQueueFamilyIndex = acq ? VK_QUEUE_FAMILY_EXTERNAL : g.family;
      b.dstQueueFamilyIndex = acq ? g.family : VK_QUEUE_FAMILY_EXTERNAL;
      if (acq)
        b.dstAccessMask =
            VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_SHADER_WRITE_BIT;
      else if (!first)
        b.srcAccessMask =
            VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_SHADER_WRITE_BIT;
      vkCmdPipelineBarrier(g.cmd, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
                           VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, 0, 0, nullptr, 0,
                           nullptr, 1, &b);
    }
  }
  void submitVk() {
    check(vkEndCommandBuffer(g.cmd), "end");
    const uint64_t before = serial;
    const uint64_t after = ++serial;
    VkTimelineSemaphoreSubmitInfo t{
        VK_STRUCTURE_TYPE_TIMELINE_SEMAPHORE_SUBMIT_INFO};
    t.waitSemaphoreValueCount = t.signalSemaphoreValueCount = 1;
    t.pWaitSemaphoreValues = &before;
    t.pSignalSemaphoreValues = &after;
    VkSubmitInfo si{VK_STRUCTURE_TYPE_SUBMIT_INFO, &t};
    si.commandBufferCount = 1;
    si.pCommandBuffers = &g.cmd;
    VkPipelineStageFlags stages = VK_PIPELINE_STAGE_ALL_COMMANDS_BIT;
    si.waitSemaphoreCount = si.signalSemaphoreCount = 1;
    si.pWaitSemaphores = si.pSignalSemaphores = &timeline;
    si.pWaitDstStageMask = &stages;
    check(vkQueueSubmit(g.queue, 1, &si, VK_NULL_HANDLE), "submit");
    ok(q->Wait(fence.Get(), after));
  }
  void beginDx() {
    ok(alloc->Reset());
    ok(list->Reset(alloc.Get(), nullptr));
  }
  void submitDx() {
    ok(list->Close());
    ID3D12CommandList *l = list.Get();
    q->ExecuteCommandLists(1, &l);
    ok(q->Signal(fence.Get(), ++serial));
  }
  void waitIdle() {
    ok(fence->SetEventOnCompletion(serial, event.h));
    if (WaitForSingleObject(event.h, 10000) != WAIT_OBJECT_0 ||
        fence->GetCompletedValue() == UINT64_MAX)
      throw std::runtime_error("Interpolation device lost or stalled");
  }

  uint32_t interpolate(ff4::Session &session, ID3D12Resource *input,
                       bool reset) {
    if (reset)
      bank = 0;
    else
      bank ^= 1;
    beginDx();
    list->CopyResource(shared[bank].Get(), input);
    submitDx();
    beginVk();
    ownership(true);
    auto range = session.record(
        g.cmd, bank, reset ? ff4::Step::seed : ff4::Step::interpolate,
        bank != 0);
    ownership(false);
    submitVk();
    first = range.first + 2;
    count = range.count;
    return count + 1;
  }
  // Each output is on the same direct queue. Reuse the command list, but
  // reset its allocator only after the previous batch's fence has completed.
  void output(ID3D12Resource *dest, unsigned i) {
    if (i > count)
      throw std::runtime_error("Invalid frame index");
    ok(list->Reset(alloc.Get(), nullptr));
    list->CopyResource(dest, shared[i == count ? bank : first + i].Get());
    submitDx();
  }
};
struct State {
  Gpu gpu;
  std::unique_ptr<Bridge> bridge;
  std::unique_ptr<ff4::Session> session;
  ~State() {
    if (gpu.device.device)
      vkDeviceWaitIdle(gpu.device.device);
  }
};
struct Pipeline {
  ComPtr<ID3D12Device> dx;
  ComPtr<ID3D12CommandQueue> queue;
  std::vector<uint8_t> bytes;
  std::unique_ptr<State> state;
  std::array<unsigned, 5> key{};
  bool pending = false;
  void drain() {
    if (pending) {
      state->bridge->waitIdle();
      pending = false;
    }
  }
  ~Pipeline() {
    try {
      drain();
    } catch (...) {
      state.release();
    }
  }
  bool prepare(unsigned width, unsigned height, unsigned mult, unsigned scale,
               unsigned mixed) {
    drain();
    std::array<unsigned, 5> next{width, height, mult, scale, mixed};
    if (!state || next != key) {
      state.reset();
      auto s = std::make_unique<State>();
      s->gpu.open(dx->GetAdapterLuid(), mixed != 0);
      ff4::Config config{{width, height}, scale / 100.f, mult};
      auto images = s->gpu.prepare(config);
      s->bridge = std::make_unique<Bridge>(s->gpu, mult, dx.Get(), queue.Get());
      s->bridge->init();
      s->session =
          std::make_unique<ff4::Session>(s->gpu.device, config, images, bytes);
      state = std::move(s);
      key = next;
      return true;
    }
    return false;
  }
  unsigned process(ID3D12Resource *input, unsigned width, unsigned height,
                   unsigned mult, unsigned scale, unsigned mixed, bool reset) {
    reset = prepare(width, height, mult, scale, mixed) || reset;
    pending = true;
    return state->bridge->interpolate(*state->session, input, reset);
  }
};
} // namespace
extern "C" uint64_t op_adapter(uint64_t source) noexcept {
  try {
    Gpu gpu;
    VkApplicationInfo app{VK_STRUCTURE_TYPE_APPLICATION_INFO};
    app.apiVersion = VK_API_VERSION_1_2;
    VkInstanceCreateInfo info{VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO};
    info.pApplicationInfo = &app;
    check(vkCreateInstance(&info, nullptr, &gpu.instance),
          "enumerate Vulkan adapters");
    uint32_t count = 0;
    check(vkEnumeratePhysicalDevices(gpu.instance, &count, nullptr),
          "adapter count");
    std::vector<VkPhysicalDevice> devices(count);
    check(vkEnumeratePhysicalDevices(gpu.instance, &count, devices.data()),
          "adapter list");
    uint64_t first = 0;
    for (auto device : devices) {
      VkPhysicalDeviceIDProperties id{
          VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES};
      VkPhysicalDeviceProperties2 p{
          VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2, &id};
      vkGetPhysicalDeviceProperties2(device, &p);
      if (!id.deviceLUIDValid || p.properties.apiVersion < VK_API_VERSION_1_2 ||
          p.properties.deviceType == VK_PHYSICAL_DEVICE_TYPE_CPU ||
          !ff4::supports(device))
        continue;
      uint64_t luid{};
      memcpy(&luid, id.deviceLUID, sizeof luid);
      if (source == luid)
        return luid;
      if (!first)
        first = luid;
    }
    return first;
  } catch (...) {
    return 0;
  }
}
extern "C" void op_destroy(Pipeline *p) noexcept { delete p; }
extern "C" Pipeline *op_create(ID3D12Device *device, ID3D12CommandQueue *queue,
                               const uint8_t *bytes, size_t len,
                               const unsigned *args, char *message) noexcept {
  try {
    auto p = std::make_unique<Pipeline>();
    p->dx = device;
    p->queue = queue;
    p->bytes.assign(bytes, bytes + len);
    if (!ff4::accepts(p->bytes))
      return nullptr;
    p->prepare(args[0], args[1], args[2], args[3], args[4]);
    return p.release();
  } catch (const std::exception &e) {
    snprintf(message, 384, "%s", e.what());
    return nullptr;
  } catch (...) {
    return nullptr;
  }
}
extern "C" int op_step(Pipeline *p, ID3D12Resource *input, const unsigned *args,
                       char *message) noexcept {
  try {
    if (!args[0]) {
      if (!p->state)
        throw std::runtime_error("No interpolation batch");
      p->state->bridge->output(input, args[1]);
      return 0;
    }
    return p->process(input, args[0], args[1], args[2], args[3], args[4],
                      args[5] != 0);
  } catch (const std::exception &e) {
    snprintf(message, 384, "%s", e.what());
    return -1;
  } catch (...) {
    return -1;
  }
}
