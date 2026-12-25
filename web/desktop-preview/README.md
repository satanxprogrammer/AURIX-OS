# AURIX Desktop Preview

A browser-based desktop UI prototype for developing AURIX without requiring a Wayland or X11 display server in GitHub Codespaces.

## Run in Codespaces

From the repository root:

```bash
cd web/desktop-preview
python3 -m http.server 8080
```

Open the forwarded port 8080 in the Codespaces Ports panel. This is a static site: no npm install, bundler, or build step is required.

## Preview 0.2 UI

- Desktop wallpaper, shortcuts, top status bar, live clock and dock
- Searchable application launcher and keyboard shortcut (Ctrl/Cmd + Space)
- Control Centre with preview toggles, brightness and volume sliders
- Calendar popover and notifications toast
- Desktop context menu
- Draggable, focusable, minimizable, maximizable and closable windows
- AuriFiles with virtual folders and file browsing
- AuriTerm with a safe, simulated command set (does not execute host commands)
- Notes editor, basic calculator, calendar and browser mockup
- Settings preview, theme switch, accent and wallpaper concepts
- Task Manager with illustrative metrics
- AuriStore catalogue preview

## Architecture boundary

This is a frontend prototype. It does not read host files, execute commands, inspect real processes, control hardware, browse the live internet, or install packages. File operations and app data are in-memory demo data and reset on reload. The native Rust aurix-shell and aurix-compositor remain separate and are not replaced by this page.

Controls that are not connected to real services are explicitly preview-only.
