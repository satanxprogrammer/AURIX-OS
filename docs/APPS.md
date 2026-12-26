# AURIX standalone applications

The first-party applications live in `crates/aurix-apps`. They are separate from AuriShell: the app crate owns its own optional Winit/Softbuffer window and does not call or modify AuriShell.

## Build and launch

Install the system development packages required by Winit/Softbuffer, then run:

```bash
cargo run -p aurix-apps --features gui -- gui
```

The GUI is a single lightweight app hub with separate Files, Terminal, Settings, Tasks, Store and Network pages. AuriFiles now supports common file operations and text editing; AuriTerm runs a persistent PTY-backed interactive shell with a VT100 screen parser. It uses a CPU framebuffer and redraw-on-demand event loop; it is not yet a Vulkan-rendered client.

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

- Home: Up/Down + Enter, number keys 1–6, or click an app row.
- Files: Up/Down + Enter opens folders or edits UTF-8 text files (up to 2 MiB). Ctrl+S saves; F2 renames; F3 copies; F4 pastes; Ctrl+X cuts; Ctrl+V pastes; Delete removes files or empty folders; F6 creates a file; F7 creates a folder; F8 searches recursively; Backspace goes to the parent or exits search; F5 refreshes.
- Terminal: opens the user's `$SHELL` (defaults to `/bin/sh`) in a persistent PTY. Type commands normally; Enter, Backspace, Tab, arrow keys, Ctrl+C, Ctrl+D and Ctrl+L are forwarded to the shell. The VT100 parser handles terminal control sequences; the current framebuffer renderer displays plain text.
- Settings: Up/Down selects a setting; Left/Right changes it; Enter saves to `~/.config/aurix/aurix.conf`.
- Tasks: F5 refreshes the Linux process/memory snapshot.
- Network: F5 requests a Wi-Fi rescan; Enter toggles Wi-Fi, requests a scan, disconnects, or activates a saved profile according to the selected row. Requires NetworkManager and `nmcli`.
- Escape returns to the previous level or Home.

## Current boundaries

- Files can create, edit, rename, copy, move, search and delete regular files. Directories can be created, copied and moved; deletion is limited to empty directories. Recursive copy refuses symbolic links. Moves use filesystem rename and therefore do not yet fall back across mounted filesystems. The text editor has a 2 MiB size limit and does not yet provide syntax highlighting or clipboard integration.
- Terminal now has a real PTY and persistent interactive shell with terminal resize and VT100 control-sequence parsing. The minimal framebuffer currently renders monochrome text rather than full terminal colours, font attributes or mouse reporting; advanced terminal features and a richer renderer remain future work.
- Settings currently edits the supported AURIX config keys. Live compositor integration and full validation UI remain future work.
- Tasks reads Linux `/proc`; it does not send signals or change process priority.
- Store is an offline catalogue only. It does not install packages or contact a repository.
- Network uses NetworkManager through `nmcli`; it does not configure systems without NetworkManager. The app activates existing saved profiles only; it does not collect or store Wi-Fi passwords. Ethernet and advanced VPN/proxy configuration are not exposed yet.
- The GUI currently uses a small bitmap font and software framebuffer. Accessibility, theming polish, clipboard, drag-and-drop, window integration and Vulkan presentation are not implemented.
