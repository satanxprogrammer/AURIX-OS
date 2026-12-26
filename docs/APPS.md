# AURIX standalone applications

The first-party applications live in `crates/aurix-apps`. They are separate from AuriShell: the app crate owns its own optional Winit/Softbuffer window and does not call or modify AuriShell.

## Build and launch

Install the system development packages required by Winit/Softbuffer, then run:

```bash
cargo run -p aurix-apps --features gui -- gui
```

The GUI is a single lightweight app hub with separate Files, Terminal, Settings, Tasks, Store and Network pages. It uses a CPU framebuffer and redraw-on-demand event loop; it is not yet a Vulkan-rendered client.

CLI-only commands (no graphical dependencies):

```bash
cargo run -p aurix-apps -- files [path]
cargo run -p aurix-apps -- tasks
cargo run -p aurix-apps -- store
cargo run -p aurix-apps -- network status
cargo run -p aurix-apps -- network scan
cargo run -p aurix-apps -- network on
cargo run -p aurix-apps -- network off
cargo run -p aurix-apps -- network connect "Saved profile name"
cargo run -p aurix-apps -- network disconnect
```

## Controls

- Home: Up/Down + Enter, number keys 1–5, or click an app row.
- Files: Up/Down + Enter to open a folder or preview a UTF-8 text file; Backspace goes to the parent; F5 refreshes.
- Terminal: type a program and arguments, then Enter. The program is spawned directly; shell operators, pipes, substitutions and quoting are not interpreted.
- Settings: Up/Down selects a setting; Left/Right changes it; Enter saves to `~/.config/aurix/aurix.conf`.
- Tasks: F5 refreshes the Linux process/memory snapshot.
- Network: F5 requests a Wi-Fi rescan; Enter toggles Wi-Fi, requests a scan, disconnects, or activates a saved profile according to the selected row. Requires NetworkManager and `nmcli`.
- Escape returns to the previous level or Home.

## Current boundaries

- Files is read-only. It does not yet copy, move, rename, delete, search or edit files. Text preview is limited to the first 80 lines.
- Terminal is a basic direct process runner, not a full interactive terminal emulator: no PTY, shell, job control, terminal resize protocol or persistent interactive session.
- Settings currently edits the supported AURIX config keys. Live compositor integration and full validation UI remain future work.
- Tasks reads Linux `/proc`; it does not send signals or change process priority.
- Store is an offline catalogue only. It does not install packages or contact a repository.
- Network uses NetworkManager through `nmcli`; it does not configure systems without NetworkManager. The app activates existing saved profiles only; it does not collect or store Wi-Fi passwords. Ethernet and advanced VPN/proxy configuration are not exposed yet.
- The GUI currently uses a small bitmap font and software framebuffer. Accessibility, theming polish, clipboard, drag-and-drop, window integration and Vulkan presentation are not implemented.
