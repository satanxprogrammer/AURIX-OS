# AuriCompositor development

AuriCompositor is AURIX's Wayland compositor. The first runnable backend is
**nested Winit**: it opens as a window inside an existing desktop session.
It is intended for development and virtual-machine testing, not as a
replacement for the host desktop session.

## Implemented in this milestone

- Smithay is pinned to **0.7.1**.
- A Wayland server socket named `wayland-aurix` is created.
- The compositor advertises the core compositor, shared-memory, seat, and
  xdg-shell protocols.
- New xdg toplevels are configured and rendered through Smithay's GLES path.
- Keyboard events are forwarded to the focused Wayland surface.
- Pointer motion is observed and can assign initial keyboard focus. Full
  pointer motion/button routing and cursor handling remain future work.
- Frame callbacks are completed after rendering.

## Build prerequisites

On Ubuntu/Debian, install the development libraries needed by the nested
Winit/OpenGL stack:

    sudo apt-get update
    sudo apt-get install -y build-essential pkg-config libwayland-dev libxkbcommon-dev libegl1-mesa-dev libgles2-mesa-dev libx11-dev libxkbcommon-x11-dev

For the direct DRM/libseat feature, install its additional native dependencies
(the Rust bindings use `pkg-config` to locate these system libraries):

    sudo apt-get update
    sudo apt-get install -y pkg-config libseat-dev libudev-dev libdrm-dev libinput-dev

Then build and test:

    cargo check -p aurix-compositor
    cargo test -p aurix-compositor
    cargo check -p aurix-compositor --features smithay-winit
    cargo run -p aurix-compositor --features smithay-winit

The feature-enabled build needs a graphical Linux session (Wayland or X11).
This environment has not yet been built or runtime-tested, so treat the first
compile as an integration check and report any compiler diagnostics before
adding more features.

## Connect a test client

Keep the compositor running. In a second terminal on the same machine:

    WAYLAND_DISPLAY=wayland-aurix wayland-info

A graphical test client can be launched from that same terminal with the
same environment variable. Do not point ordinary desktop applications at
this experimental socket unless you intend to test them.

## Current limitations

- This is a nested compositor, not a bootable desktop session.
- DRM/KMS, libinput, session management, multi-output support, pointer
  forwarding, clipboard/data-device support, and shell UI are not implemented.
- The host desktop remains responsible for the physical display and input
  devices.

## Next steps

1. Compile the Smithay feature on Linux and fix any version-specific API
   differences found by the compiler.
2. Add full pointer routing, cursor rendering, and keyboard focus policy.
3. Add a minimal AuriShell Wayland client.
4. Add DRM/KMS only after the nested backend is stable.


## Direct DRM session bring-up

The `smithay-drm` feature enables Smithay's DRM, udev, and libseat
backends. The first hardware milestone is an explicit device-access probe:

```sh
cargo check -p aurix-compositor --features smithay-drm
cargo run -p aurix-compositor --features smithay-drm -- --probe-drm
```

The command acquires the active seat through libseat, opens each DRM primary
node through the session API, initializes Smithay's `DrmDevice`, and enumerates
connector states and supported display modes. It leaves the existing connector
configuration unchanged. Run it from a real local graphical/seat session. A
container or Codespaces environment may enumerate DRM nodes without an active
libseat session; in that case it reports that hardware discovery cannot run and
exits successfully. That is an environment limitation, not a successful
hardware-access test.

This milestone exercises Smithay's DRM device abstraction and output discovery,
but it is **not yet a working DRM/KMS desktop**. It does not create GBM scanout
buffers, initialize EGL/GLES on a DRM device, select and configure a CRTC, commit
a display surface, or present frames. Input routing, session pause/resume, and
hotplug handling are also outstanding. The existing `smithay-winit` backend
remains the usable development compositor.

AuriCompositor is AURIX's Wayland compositor. The first runnable backend is
**nested Winit**: it opens as a window inside an existing desktop session.
It is intended for development and virtual-machine testing, not as a
replacement for the host desktop session.

## Implemented in this milestone

- Smithay is pinned to **0.7.1**.
- A Wayland server socket named `wayland-aurix` is created.
- The compositor advertises the core compositor, shared-memory, seat, and
  xdg-shell protocols.
- New xdg toplevels are configured and rendered through Smithay's GLES path.
- Keyboard events are forwarded to the focused Wayland surface.
- Pointer motion is observed and can assign initial keyboard focus. Full
  pointer motion/button routing and cursor handling remain future work.
- Frame callbacks are completed after rendering.

## Build prerequisites

On Ubuntu/Debian, install the development libraries needed by the nested
Winit/OpenGL stack:

    sudo apt-get update
    sudo apt-get install -y build-essential pkg-config libwayland-dev libxkbcommon-dev libegl1-mesa-dev libgles2-mesa-dev libx11-dev libxkbcommon-x11-dev

For the direct DRM/libseat feature, install its additional native dependencies
(the Rust bindings use `pkg-config` to locate these system libraries):

    sudo apt-get update
    sudo apt-get install -y pkg-config libseat-dev libudev-dev libdrm-dev libinput-dev

Then build and test:

    cargo check -p aurix-compositor
    cargo test -p aurix-compositor
    cargo check -p aurix-compositor --features smithay-winit
    cargo run -p aurix-compositor --features smithay-winit

The feature-enabled build needs a graphical Linux session (Wayland or X11).
This environment has not yet been built or runtime-tested, so treat the first
compile as an integration check and report any compiler diagnostics before
adding more features.

## Connect a test client

Keep the compositor running. In a second terminal on the same machine:

    WAYLAND_DISPLAY=wayland-aurix wayland-info

A graphical test client can be launched from that same terminal with the
same environment variable. Do not point ordinary desktop applications at
this experimental socket unless you intend to test them.

## Current limitations

- This is a nested compositor, not a bootable desktop session.
- DRM/KMS, libinput, session management, multi-output support, pointer
  forwarding, clipboard/data-device support, and shell UI are not implemented.
- The host desktop remains responsible for the physical display and input
  devices.

## Next steps

1. Compile the Smithay feature on Linux and fix any version-specific API
   differences found by the compiler.
2. Add full pointer routing, cursor rendering, and keyboard focus policy.
3. Add a minimal AuriShell Wayland client.
4. Add DRM/KMS only after the nested backend is stable.


## Direct DRM session bring-up

The `smithay-drm` feature enables Smithay's DRM, udev, and libseat
backends. The first hardware milestone is an explicit device-access probe:

```sh
cargo check -p aurix-compositor --features smithay-drm
cargo run -p aurix-compositor --features smithay-drm -- --probe-drm
```

The probe acquires the active seat through libseat, enumerates DRM primary
nodes assigned to that seat, and attempts to open each node through the
session API. Run it from a real local graphical/seat session. A container or
Codespaces environment may enumerate DRM nodes without having an active
libseat session; in that case the probe now reports that device access cannot
be tested and exits successfully, rather than attempting an unauthorized open.
A successful diagnostic exit in this case does **not** mean DRM access works.

This is **not yet a DRM/KMS compositor**. It does not choose connectors or
CRTCs, create GBM/EGL render targets, configure modes, process libinput events,
or present frames. Those are the next integration stages. The existing
`smithay-winit` backend remains the development compositor until those
stages are implemented and tested on hardware or a suitable VM.


## GBM buffer allocation validation

The `smithay-drm` probe now also initializes Smithay's GBM device using the same libseat-authorized `DrmDeviceFd` used for DRM access. It creates a small 64×64 ARGB8888 buffer with rendering and scanout usage flags to verify that GBM allocation works on the selected device. The probe reports GBM initialization and allocation failures per device and continues discovery where possible.

This is an allocation smoke test only. The buffer is not attached to a DRM framebuffer or CRTC, no display mode is changed, and no frame is presented. EGL display/context creation, GLES rendering into GBM buffers, DRM framebuffer registration, output selection, KMS commits/page flips, and input routing remain future work. Codespaces with no active libseat session still cannot reach this stage.

Install `libgbm-dev` in addition to the DRM session dependencies when building the `smithay-drm` feature on Debian/Ubuntu.
