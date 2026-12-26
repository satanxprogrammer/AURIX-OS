# AURIX OS

A Rust-first Linux desktop and operating-system project.

AURIX uses the upstream Linux kernel for hardware, drivers, and process management. AURIX-owned desktop userspace components and first-party applications are designed in Rust.

## Project status

AURIX is under active development. The native application foundation and first independent x86_64 image scaffold are in progress. The Buildroot image is intended to provide an AURIX-owned musl/BusyBox root filesystem instead of relying on Ubuntu's userspace.

The initial image is console-first. The graphical compositor/session, installer, package manager, and complete hardware integration are not yet integrated into the boot image. See [Bootable image status](docs/BOOTABLE_IMAGE.md).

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

See [Architecture](docs/ARCHITECTURE.md), [Roadmap](docs/ROADMAP.md), and [Bootable image](docs/BOOTABLE_IMAGE.md).

## Build the independent x86_64 image

The Buildroot external tree builds a separate AURIX root filesystem using musl and BusyBox. Ubuntu may be used as the build host in Codespaces, but the generated image does not use Ubuntu's root filesystem at runtime.

Follow [the bootable image guide](docs/BOOTABLE_IMAGE.md) to install build dependencies and run:

```sh
chmod +x scripts/build-aurix-iso.sh
./scripts/build-aurix-iso.sh
```

The intended output is `dist/aurix-x86_64.iso`. The first milestone is a console-first bootable base; it is not yet the finished graphical AURIX desktop.

## Run the native GUI in GitHub Codespaces

Codespaces terminals are headless by default. To run the Winit/Softbuffer app and view its window in your browser, use the Xvfb + Fluxbox + VNC/noVNC helper:

```sh
git fetch origin
git merge --ff-only origin/apps/first-party-apps-foundation
chmod +x scripts/codespaces-gui.sh
./scripts/codespaces-gui.sh
```

The script installs the required Ubuntu/Debian packages if needed, starts a virtual X11 display, and launches the native AURIX app. In the Codespaces **Ports** tab, open port **6080** in the browser, then visit:

```text
/vnc.html?autoconnect=true&resize=remote
```

Keep port 6080 **Private**. The VNC server itself listens only on localhost; noVNC is served through the forwarded port. Stop the app with Ctrl+C to shut down the display services. The default virtual screen is 1280x800; override it with `AURIX_VNC_SCREEN=1600x900x24` if desired.

## Native first-party applications

Build and launch the native app hub:

```sh
cargo run -p aurix-apps --features gui -- gui
```

Launch an individual app directly:

```sh
cargo run -p aurix-apps --features gui -- gui files
cargo run -p aurix-apps --features gui -- gui terminal
cargo run -p aurix-apps --features gui -- gui settings
cargo run -p aurix-apps --features gui -- gui tasks
cargo run -p aurix-apps --features gui -- gui store
cargo run -p aurix-apps --features gui -- gui network
```

Install the native binary and per-app desktop menu entries into the current user's local application directories:

```sh
bash scripts/install-native-apps.sh
```

The installer builds the GUI-enabled binary, places it in `~/.local/bin`, and installs six `.desktop` launchers. Ensure `~/.local/bin` is on `PATH` for desktop launchers.
