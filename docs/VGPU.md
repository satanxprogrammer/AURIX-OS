# AURIX Universal VGPU

The VGPU crate is the common graphics policy, Vulkan device layer and resource
policy for AURIX.

## Implemented foundation

- Linux PCI display-class adapter discovery and common vendor classification.
- DRM render-node discovery.
- Runtime Vulkan loader discovery using `ash` (no link-time Vulkan SDK needed).
- Vulkan instance creation, physical-device enumeration, graphics-queue selection
  and logical-device initialization.
- Discrete and integrated GPUs are preferred over virtual, other and CPU Vulkan
  devices when selecting a graphics-capable device.
- Bounded RGBA software surfaces, clipped rectangle drawing and integer triangle rasterization.
- Byte-budgeted resource allocation tracker.
- Bounded shader-source cache with duplicate detection and FIFO eviction.

## Vulkan backend status

The current Vulkan milestone proves that the system loader and a usable Vulkan
logical device can be initialized. It does **not** yet submit rendering commands,
create a swapchain, present frames, import Wayland buffers, compile SPIR-V shaders,
or allocate driver-backed resource pools. The Smithay nested compositor still
uses its existing GLES renderer until a Vulkan-capable compositor integration is
implemented. This is intentional: Vulkan device initialization is not the same
thing as a Vulkan desktop renderer.

Use `aurix vgpu` or `aurix doctor` to inspect runtime Vulkan availability.
When the loader or a graphics device is unavailable, AURIX reports the reason
and retains its bounded CPU software rasterizer.

## Performance approach

- Prefer a validated Vulkan logical device; never infer acceleration from vendor ID alone.
- Avoid CPU/GPU readbacks and redundant buffer copies.
- Reuse bounded buffers and cache compiled shader artifacts once a real backend exists.
- Keep the software path simple and cap render dimensions under memory pressure.
- Record frame time, render path, and memory usage before making FPS claims.

Minecraft Java Edition needs a suitable JVM, game memory, CPU and graphics stack.
The OS cannot make a 512 MB machine run a modern Java game at 100 FPS.
