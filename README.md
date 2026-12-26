# AURIX OS

A Rust-first Linux desktop and operating-system project.

AURIX uses the upstream Linux kernel for hardware, drivers, and process management. AURIX-owned services and applications are designed in Rust, with selected upstream Rust desktop components integrated as pinned dependencies.

## Project status

AURIX is under active development. The native application foundation and independent x86_64 image scaffold are in progress. The Buildroot image is intended to provide an AURIX-owned musl/BusyBox root filesystem instead of relying on Ubuntu's userspace.

The initial image remains console-first. The full graphical desktop described below is currently brought up in the Codespaces development session; it is **not yet integrated into the bootable ISO**. The installer, production package manager, and complete hardware integration also remain in progress. See [Bootable image status](docs/BOOTABLE_IMAGE.md).

## Desktop stack

AURIX uses three pinned upstream Rust projects rather than a placeholder desktop:

- **Hexface → AURIX Desktop.** The actual desktop session, X11 window manager, panels, application finder, workspaces, session tools, display controls, notifications, and Thunar-based file manager.
- **Umbra → AURIX Studio.** The full native Rust editor with project navigation, tabs, syntax highlighting, build/run settings, CodeGraph indexing, and its optional local-model assistant. Its application menu and selected in-app labels use AURIX branding.
- **HexTk → shared UI toolkit.** Hexface and Umbra currently require the matching patched HexTk 0.6.0 SDK. AURIX keeps that compatibility build separate from the newer HexTk source submodule.

Upstream internal package names and configuration directories are retained where changing them would break compatibility. Source attribution and license notices are preserved in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Build the Rust workspace

Requirements: stable Rust and Cargo.

```sh
cargo build --workspace
cargo test --workspace
cargo run -p aurix-cli -- version
cargo run -p aurix-cli -- doctor
cargo run -p aurix-cli -- config
cargo run -p aurix-cli -- shell-demo
```

Configuration is read from `~/.config/aurix/aurix.conf`, or from the path in `AURIX_CONFIG`. Defaults are used when no config file exists.

## Build and run AURIX Desktop in GitHub Codespaces

The desktop build uses the release-pinned, checksum-verified Hexface source archive to build the patched HexTk 0.6.0 SDK, then compiles Hexface and Umbra with their required Rust toolchain.

```sh
git switch os/lightweight-core
git pull --ff-only
git submodule update --init --recursive
chmod +x scripts/codespaces-gui.sh scripts/prepare-aurix-desktop.sh
./scripts/codespaces-gui.sh
```

The script starts Xvfb, localhost-only VNC, and noVNC on port **6080**. In the Codespaces **Ports** tab, open port 6080 and visit:

```text
/vnc.html?autoconnect=true&resize=remote
```

Keep port 6080 **Private**. The VNC server itself listens only on localhost. The default virtual screen is 1280x800; override it with `AURIX_VNC_SCREEN=1600x900x24` if desired. Stop the session with Ctrl+C.

The first desktop build needs network access to retrieve the published Hexface source archive and Rust dependencies, plus permission to install the locally built HexTk SDK packages. The archive is checked against its published SHA-256 before extraction.

## First-party AURIX applications

The desktop's application finder exposes AURIX launchers for Studio, Files, Browser, Terminal, Settings, Network, Tasks, and Store. Files uses Hexface's Thunar-based manager. AURIX Studio is the renamed application entry and in-app product label for the pinned Umbra editor; its upstream config and process identifiers remain intact.

The browser launcher currently delegates to an installed system browser; it is not an embedded browser engine. The separate AURIX Store and system utilities remain first-party app implementations under active development.

## Build the independent x86_64 image

The Buildroot external tree builds a separate AURIX root filesystem using musl and BusyBox. Ubuntu may be used as the build host in Codespaces, but the generated image does not use Ubuntu's root filesystem at runtime.

Follow [the bootable image guide](docs/BOOTABLE_IMAGE.md) to install build dependencies and run:

```sh
./scripts/build-aurix-iso.sh
```

The intended output is `dist/aurix-x86_64.iso`. The current milestone is a console-first bootable base, not yet the finished graphical AURIX desktop.
