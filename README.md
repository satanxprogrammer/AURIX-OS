# AURIX OS

A Rust-first Linux desktop and operating-system project.

AURIX uses the upstream Linux kernel for hardware, drivers, and process management. AURIX-owned desktop userspace components and first-party applications are designed in Rust.

## Project status

**Milestone 0 — workspace bootstrap.** This repository contains an early developer workspace, a typed desktop configuration model, a small configuration parser, a CLI, and a terminal layout preview.

The graphical compositor, graphical shell, installer, package manager, and bootable distribution are not implemented yet.

## Build

Requirements: Rust stable and Cargo.

```sh
cargo build --workspace
cargo test --workspace
cargo run -p aurix-cli -- version
cargo run -p aurix-cli -- doctor
cargo run -p aurix-cli -- config
cargo run -p aurix-cli -- shell-demo
```

Configuration is read from `~/.config/aurix/aurix.conf`, or from the path in `AURIX_CONFIG`. Defaults are used when no config file exists.

## Workspace crates

- **aurix-core** — shared types and defaults.
- **aurix-config** — configuration loading and validation.
- **aurix-cli** — developer and system inspection commands.
- **aurix-shell** — terminal information-architecture preview; not yet a graphical shell.

## Design goals

- Rust-first AURIX userspace on Linux.
- Wayland-native desktop architecture.
- A hybrid workflow: Hyprland-inspired tiling and keyboard controls, macOS-inspired dock and global search, and Windows-inspired taskbar and settings discoverability.
- Native AURIX applications as the first-party app ecosystem.
- Separate compositor, shell, services, and applications with explicit interfaces.

See [Architecture](docs/ARCHITECTURE.md) and [Roadmap](docs/ROADMAP.md).
