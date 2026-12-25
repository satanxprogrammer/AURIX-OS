# AURIX Universal VGPU

The VGPU crate is the common graphics policy and resource layer for AURIX.

## Implemented foundation

- Linux PCI display-class adapter discovery and common vendor classification.
- DRM render-node detection.
- Bounded RGBA software surfaces, clipped rectangle drawing and integer triangle rasterization.
- Byte-budgeted resource allocation tracker.
- Bounded shader-source cache with duplicate detection and FIFO eviction.

## Hardware backend status

A DRM render node is only a candidate device. A production hardware backend must
open it, initialize EGL/OpenGL or Vulkan, query capabilities, compile shaders,
and handle device loss. That backend initialization is not yet implemented.
The shader cache currently caches source strings, not compiled GPU binaries.
The memory budget currently tracks allocations in AURIX; it does not allocate
or evict driver-owned VRAM objects.

## Performance approach

- Prefer a validated hardware backend; never infer acceleration from vendor ID alone.
- Avoid CPU/GPU readbacks and redundant buffer copies.
- Reuse bounded buffers and cache shader compilation results once a real backend exists.
- Keep the software path simple and cap render dimensions under memory pressure.
- Record frame time, render path, and memory usage before making FPS claims.

Minecraft Java Edition needs a suitable JVM, game memory, CPU and graphics stack.
The OS cannot make a 512 MB machine run a modern Java game at 100 FPS.
