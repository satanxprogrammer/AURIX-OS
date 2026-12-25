# AURIX architecture

## Platform

AURIX targets Linux and Wayland. The upstream Linux kernel, kernel drivers, firmware, and foundational Linux services remain the platform base. AURIX-owned userspace components are written in Rust.

## Planned process boundaries

- **AuriCompositor** — Wayland compositor, output/input handling, surfaces, focus, and window placement. Smithay is the planned Rust foundation.
- **AuriShell** — panel, dock, launcher, overview, notifications, and control center. Runs as a Wayland client, separate from the compositor.
- **AuriSession** — starts and supervises the user's desktop session.
- **AuriServices** — focused user services for settings, notifications, and desktop integration.
- **AuriApps** — independent native applications.

## Hybrid interaction model

- Hyprland influence: keyboard-first controls, tiling, workspaces, and animation.
- macOS influence: dock, global search, polished top bar, and coherent visual hierarchy.
- Windows influence: familiar taskbar, app launcher, and discoverable settings.

## Initial configuration contract

- `desktop.theme`: `midnight` or `light`
- `desktop.layout`: `hybrid`, `tiling`, or `floating`
- `desktop.animations`: boolean
- `desktop.workspaces`: integer from 1 to 10
- `launcher.show_favorites`: boolean

The current parser intentionally supports a small INI-like subset. A future milestone will specify versioning and migration.
