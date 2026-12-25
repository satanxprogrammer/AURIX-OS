# Roadmap

## M0 — Workspace bootstrap
- [x] Cargo workspace, shared config, config loader, CLI and layout preview

## M1 — Native graphical foundation
- [x] Smithay 0.7.1 nested Winit Wayland server and GLES surface rendering
- [x] xdg-shell toplevels and keyboard forwarding
- [ ] Full pointer routing, cursor rendering, DRM/KMS backend and test-client verification

## M2 — AuriShell
- [x] Minimal low-overhead framebuffer shell
- [x] Optional Winit/Softbuffer graphical client
- [x] Development session script to host AuriShell inside AuriCompositor
- [ ] Wayland layer-shell surface, launcher actions, control center and notifications

## M3 — Universal VGPU
- [x] PCI adapter discovery and virtual-vendor classification
- [x] DRM render-node discovery
- [x] Runtime Vulkan loader and instance initialization
- [x] Physical-device discovery, graphics-queue selection and logical-device creation
- [x] Bounded software framebuffer and triangle rasterizer
- [x] Byte-budgeted resource tracker
- [x] Bounded shader-source cache
- [ ] Vulkan command submission and offscreen rendering
- [ ] Vulkan swapchain/presentation and Wayland buffer integration
- [ ] Driver-backed VRAM allocation, SPIR-V compilation cache and telemetry
- [ ] Hardware/VM benchmarks

## M4 — Gaming and performance
- [ ] Low-overhead gaming session profile and frame-time telemetry
- [ ] Minecraft Java profiling on supported hardware; no unsupported FPS promises

## M5 — First-party applications
- [ ] AuriFiles, AuriTerm, AuriSettings, AuriTask and AuriStore

## M6 — Distribution
- [ ] Base distribution, packages, installer, recovery and signed updates
