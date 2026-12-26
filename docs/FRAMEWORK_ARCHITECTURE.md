# AURIX framework architecture

This document defines the framework boundaries for the Rust-first AURIX
userspace. It is an integration plan backed by the workspace crates; it does
not claim that every subsystem is already operational in the boot image.

## Adopted stack

| Layer | Standard | Current status |
| --- | --- | --- |
| Kernel and base userspace | Linux + Buildroot + musl | Console-first boot image is under bring-up |
| Primary language | Rust | Workspace implementation language |
| Wayland compositor | Smithay 0.7.x | Existing compositor crate; DRM device/session discovery exists, full KMS presentation is still pending |
| First-party app UI | Slint | New `aurix-ui` crate; optional `slint-ui` feature keeps CLI/base builds lean |
| Graphics policy | Vulkan via ash, software fallback | Vulkan loader/device/logical-device probing and software rasterizer exist; frame submission and display presentation are not yet integrated |
| GPU portability | wgpu (future renderer layer) | Not wired into the compositor; evaluate after direct Vulkan/Smithay presentation is stable |
| Async services | Tokio | Adopt for services that need concurrent I/O; do not put a runtime into every small utility |
| IPC | D-Bus, Rust clients such as zbus | Add when the service APIs and lifecycle are defined |
| Configuration | Serde + TOML | Use for structured service and desktop configuration |
| Networking | Linux kernel networking + NetworkManager or a lean AURIX network service | Linux networking is primary; smoltcp is not a replacement for the host kernel network stack |
| Audio | PipeWire | Optional graphical-profile component, not part of the minimal console image |
| Browser | Servo (long-term evaluation) | Not yet packaged; browser engine integration is a separate milestone |
| Filesystem | Linux VFS; ext4 where selected | Kernel-managed filesystem support |
| Packaging | Buildroot for base image; AURIX package format/manager later | Existing store catalogue is not yet a package installer |

## Workspace boundaries

- `aurix-compositor`: Smithay compositor, output/input/session lifecycle.
- `aurix-shell`: lightweight shell rendering and desktop policy; keep independent
  from the app toolkit.
- `aurix-ui`: shared first-party Slint frontend boundary. Slint is opt-in with
  `--features slint-ui` so non-GUI builds do not pull in windowing dependencies.
- `aurix-vgpu`: GPU discovery, Vulkan device initialization, memory budgets,
  and software fallback.
- `aurix-apps`: app services and standalone app host. New first-party GUI
  surfaces should use `aurix-ui` rather than each app choosing a different
  toolkit.
- `aurix-config`: shared configuration model and persistence.
- `aurix-core`: common system types and policies.

## Build and validation

The minimal workspace remains buildable without enabling Slint:

```sh
cargo test --workspace
cargo check -p aurix-ui
```

The Slint frontend is explicitly opt-in:

```sh
cargo check -p aurix-ui --features slint-ui
```

The latter requires the host build dependencies supported by Slint and does
not imply that the current Buildroot image contains a graphical session.

## Integration order

1. Keep the console-first Buildroot image and finish its boot/QEMU validation.
2. Finish Smithay DRM/GBM output selection, KMS commits, frame presentation,
   input routing, and session lifecycle.
3. Add the Slint frontend to the graphical image profile and prove one
   first-party app can run in the native Wayland session.
4. Connect service APIs over D-Bus; use Tokio only for services that need
   asynchronous concurrency.
5. Integrate audio, networking UI, browser engine, and package management as
   independently testable services.
6. Add wgpu only where its cross-backend abstraction is useful; keep one clear
   owner for GPU device and presentation lifecycle.

## Resource policy

The 512 MiB target is a constrained optimization goal, not a verified desktop
minimum. Keep services on-demand where possible, avoid duplicate runtimes,
bound caches and framebuffers, and measure the complete booted system before
setting memory claims. Vulkan availability does not guarantee that a given
GPU can render the desktop efficiently.
