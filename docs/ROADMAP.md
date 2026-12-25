# Roadmap

## M0 — Workspace bootstrap
- [x] Cargo workspace
- [x] Shared configuration model
- [x] Config loader and validation
- [x] CLI and diagnostic output
- [x] Terminal shell layout preview

## M1 — Native graphical foundation
- [x] Select and pin Smithay 0.7.1
- [x] Add the aurix-compositor workspace crate and binary scaffold
- [x] Document the optional nested Winit backend feature
- [ ] Implement a minimal Wayland compositor event loop
- [ ] Add rendering, keyboard, and pointer handling
- [ ] Add DRM/KMS and input backends
- [ ] Launch and verify a test Wayland client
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
