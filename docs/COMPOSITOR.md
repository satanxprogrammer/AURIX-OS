# AuriCompositor development

AuriCompositor is AURIX's Wayland compositor. The nested Winit backend runs
inside an existing desktop session and remains the primary development target
while direct DRM/KMS support is brought up.

## Nested Winit backend

The Smithay 0.7.1 Winit backend creates a Wayland server socket named
`wayland-aurix`, advertises core compositor, shared-memory, seat, and xdg-shell
protocols, configures xdg toplevels, renders through GLES, forwards keyboard
events, and completes frame callbacks. Pointer routing and cursor handling
remain incomplete.

Build prerequisites on Ubuntu/Debian:

```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libwayland-dev libxkbcommon-dev libegl1-mesa-dev libgles2-mesa-dev libx11-dev libxkbcommon-x11-dev
cargo check -p aurix-compositor --features smithay-winit
cargo test -p aurix-compositor --features smithay-winit
```

Run from a graphical Linux session:

```sh
cargo run -p aurix-compositor --features smithay-winit
```

## Direct DRM, GBM, EGL, and GLES probe

The `smithay-drm` feature uses libseat to acquire the active seat and opens
assigned DRM primary nodes through the session API. For each accessible node,
the probe now attempts to:

1. Initialize Smithay's `DrmDevice` and inspect connector states and modes.
2. Initialize a GBM device using the same session-authorized DRM file
   descriptor.
3. Create a headless EGL display using Smithay's GBM EGL platform support.
4. Create an EGL context and initialize Smithay's GLES renderer.
5. Allocate a small 64×64 ARGB8888 GBM buffer with rendering and scanout usage.

The EGL/GLES step confirms that a hardware or software driver can initialize
the rendering stack for that GBM device. The GBM buffer allocation checks that
the allocator can create a compatible buffer. The probe then calls Smithay's
`framebuffer_from_bo` helper to register the allocated buffer as a DRM
framebuffer. It retains both the GBM buffer and framebuffer for the duration
of the probe. It still does not render into the buffer, attach it to a CRTC,
change a display mode, or present a frame.

Build prerequisites and checks on Ubuntu/Debian:

```sh
sudo apt-get update
sudo apt-get install -y pkg-config libseat-dev libudev-dev libdrm-dev libgbm-dev libegl1-mesa-dev libgles2-mesa-dev libinput-dev libxkbcommon-dev
cargo check -p aurix-compositor --features smithay-drm
cargo test -p aurix-compositor --features smithay-drm
cargo run -p aurix-compositor --features smithay-drm -- --probe-drm
```

A Codespaces/container session may report `Session active: false`. In that
case the probe intentionally exits before opening DRM devices, so it cannot
test GBM, EGL, GLES, or connector discovery there. A successful compile does
not establish hardware access.

## Not implemented yet

This probe initializes the EGL/GLES stack, allocates a GBM buffer, and
registers it as a DRM framebuffer. It does not yet create a GLES render target
backed by that buffer, select and configure a CRTC/connector, perform atomic
KMS commits or page flips, or present frames. It also does not route libinput
events or handle session pause/resume and hotplug. The next output milestone
is to render into a GBM-backed target, then bring up a selected DRM output and
present frames with correct buffer lifetime and page-flip handling.

## Lightweight desktop requirements

AURIX should remain a small system rather than becoming a thin reskin of a
large general-purpose desktop. Keep the Buildroot base minimal; do not add a
full desktop environment or X server as a runtime dependency. Start only the
services required for the current hardware and session, and start optional
services on demand. Keep compositor effects disabled or inexpensive by
default, avoid unnecessary background polling, and prefer redraw-on-demand
for static UI. Use hardware rendering when available and retain a bounded
software fallback. Measure idle and active RAM, boot time, CPU usage, and
frame-time percentiles on target hardware before setting release claims or
minimum hardware requirements. A 512 MB profile is a stretch target to
validate, not a currently verified guarantee.
