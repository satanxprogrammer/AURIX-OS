# AURIX Universal VGPU

The `aurix-vgpu` crate is the common graphics discovery and backend-policy
layer for AURIX desktop components and applications.

## Current implementation

- Reads Linux PCI display-class devices from sysfs.
- Classifies Intel, AMD, NVIDIA, VirtIO, VMware, and VirtualBox vendor IDs.
- Detects DRM render nodes under `/dev/dri`.
- Selects a hardware-renderer plan when a render node exists and a software
  fallback plan otherwise.
- Has no third-party dependencies.

## Not implemented yet

This is not a virtual GPU, driver, shader compiler, Vulkan/OpenGL implementation,
or performance accelerator yet. A detected render node still needs a real
backend (for example, EGL/OpenGL or Vulkan), device initialization, capability
queries, and resource management. Virtual adapters are detected only when the
hypervisor exposes them to Linux through PCI/sysfs.

## Performance strategy

- Keep compositor and shell effects disabled by default.
- Prefer direct GPU rendering and avoid unnecessary CPU/GPU copies.
- Reuse buffers and cache compiled shaders in future hardware backends.
- Cap software-renderer resolution and use simple raster operations.
- Expose frame-time and memory telemetry before making FPS claims.

100+ FPS is a workload- and hardware-dependent target, not a guarantee. Minecraft
Java Edition has its own JVM, memory, CPU, and graphics requirements; 512 MB
total system RAM is not a realistic supported target for a modern Java client.
