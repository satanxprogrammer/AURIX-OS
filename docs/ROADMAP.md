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
- [ ] Build a graphical shell client
- [ ] Top bar, dock, launcher, and control center
- [ ] Notifications and status items
- [ ] Theme tokens, typography, and icon system

## M3 — Desktop integration
- [ ] Session manager integration
- [ ] Settings daemon and IPC protocol
- [ ] Audio/network status integrations
- [ ] Accessibility and keyboard navigation

## M4 — First-party applications
- [ ] AuriFiles
- [ ] AuriTerm
- [ ] AuriSettings
- [ ] AuriTask
- [ ] AuriStore

## M5 — Distribution
- [ ] Choose a Linux base distribution
- [ ] Package AURIX components
- [ ] Installer and recovery environment
- [ ] Secure update and signing process
