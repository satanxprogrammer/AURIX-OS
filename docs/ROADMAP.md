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

## M5 — First-party applications (independent of AuriShell)
- [x] Shared app services: filesystem listing, Linux process/memory snapshot, settings load/save, direct program execution API
- [x] Lightweight app-page framebuffer renderer and offline app catalogue
- [x] Initial AuriFiles, AuriTask and AuriStore CLI entry points
- [ ] Interactive native window/event loop and complete graphical app navigation
- [ ] AuriFiles file operations, previews, search and permissions UI
- [ ] AuriTerm interactive terminal, PTY, scrollback and input handling
- [ ] AuriSettings graphical controls, validation and live apply
- [ ] AuriTask sorting, refresh, process details and safe process controls
- [ ] AuriStore repository metadata, package install/remove, updates and signatures

## M6 — Distribution
- [ ] Base distribution, packages, installer, recovery and signed updates
