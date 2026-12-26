# AURIX graphical development session

AURIX currently has two separate graphical layers:

- **Smithay nested compositor**: creates a Wayland server inside an existing desktop session and composites Wayland client surfaces through its Winit/GLES backend.
- **AuriShell**: the Slint-backed native shell frontend, launched as a Wayland client of that nested compositor.

This is a development session, not yet a boot-to-desktop image. The direct DRM probe initializes devices and discovers connectors, but it does not perform KMS modesetting or present frames. Buildroot remains console-first until the graphical runtime, drivers, permissions, and service startup are packaged and tested together.

## Run locally or in Codespaces

In Codespaces, first start the existing noVNC desktop:

```bash
bash scripts/codespaces-gui.sh
```

Then run the integrated AURIX session in another terminal:

```bash
bash scripts/run-aurix-desktop.sh
```

The script starts the nested Smithay compositor, waits for its Wayland socket, then starts the Slint AuriShell client. Closing AuriShell stops the nested compositor.

## Build checks

```bash
cargo check -p aurix-compositor --features smithay-winit
cargo check -p aurix-shell --features slint-ui
cargo check -p aurix-shell --features gui
cargo test --workspace
```

## Current boundaries

- The Slint frontend is wired into the AuriShell binary through the `slint-ui` feature.
- The nested Smithay compositor can accept and composite Wayland toplevel surfaces.
- The Slint desktop's navigation currently changes its visible selection/status; it does not yet spawn the separate Files, Terminal, Settings, or Network application processes.
- The legacy lightweight framebuffer shell remains available with `--features gui`.
- Direct DRM/KMS output presentation, input-seat completeness, multi-window policy, app lifecycle management, and boot-time graphical session startup remain unfinished.
- The Buildroot ISO is deliberately unchanged by this development-only integration and remains a minimal console image.
