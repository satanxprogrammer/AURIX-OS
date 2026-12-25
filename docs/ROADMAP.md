# Roadmap

## M0 — Workspace bootstrap
- [x] Cargo workspace
- [x] Shared configuration model
- [x] Config loader and validation
- [x] CLI and diagnostic output
- [x] Terminal shell layout preview

## M1 — Native graphical foundation
- [x] Select and pin Smithay 0.7.1
- [x] Add the aurix-compositor workspace crate
- [x] Implement a nested Winit Wayland server/event loop
- [x] Add xdg-shell toplevel creation and GLES surface rendering
- [x] Forward keyboard events to the focused surface
- [ ] Full pointer motion/button routing and cursor rendering
- [ ] DRM/KMS and physical input backends
- [ ] Launch and verify a test Wayland client on Linux
- [ ] Add a reproducible development VM image

## M2 — AuriShell
- [x] Add a minimal CPU-framebuffer shell prototype
- [x] Add an optional Winit/softbuffer GUI entry point
- [ ] Convert shell to a Wayland layer-shell surface
- [ ] Top bar, dock, launcher, and control center interactions
- [ ] Notifications and status items
- [ ] Theme tokens, typography, and icon system

## M3 — Universal VGPU
- [x] Add Linux PCI display-adapter discovery
- [x] Classify common physical and virtual GPU vendors
- [x] Detect DRM render nodes and select a backend policy
- [ ] Initialize EGL/OpenGL and Vulkan backends
- [ ] Implement bounded software rasterizer
- [ ] Add buffer pooling, shader cache, and telemetry
- [ ] Benchmark real hardware and virtual machines

## M4 — Desktop integration
- [ ] Session manager integration
- [ ] Settings daemon and IPC protocol
- [ ] Audio/network status integrations
- [ ] Accessibility and keyboard navigation

## M5 — First-party applications
- [ ] AuriFiles
- [ ] AuriTerm
- [ ] AuriSettings
- [ ] AuriTask
- [ ] AuriStore

## M6 — Distribution
- [ ] Choose a Linux base distribution
- [ ] Package AURIX components
- [ ] Installer and recovery environment
- [ ] Secure update and signing process
