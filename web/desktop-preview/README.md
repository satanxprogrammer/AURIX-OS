# AURIX Desktop Preview

A browser-based desktop UI prototype for developing AURIX without requiring a Wayland or X11 display server in GitHub Codespaces.

## Run in Codespaces

From the repository root:

```bash
cd web/desktop-preview
python3 -m http.server 8080
```

Open the forwarded port 8080 in the Codespaces Ports panel. This is a static site: no npm install, bundler, or build step is required.

## Preview 0.4 UI

- Desktop wallpaper, shortcuts, top status bar, live clock and dock
- Searchable application launcher and Ctrl/Cmd + Space shortcut
- Control Centre with simulated Wi-Fi, Bluetooth, sound and focus toggles, brightness and volume sliders
- Draggable, focusable, minimizable, maximizable, resizable and closable app windows
- Desktop right-click context menu and Alt+Tab window switching
- AuriFiles virtual filesystem: open folders, preview and edit text files, save, search, create folders/files, rename and delete preview entries
- AuriTerm with a safe, simulated command set (does not execute host commands)
- Notes editor, basic calculator, month-navigation calendar and AURIX Browser with in-window iframe browsing, address/search bar, back/forward/reload/home controls and optional external-tab fallback
- Settings preview with light appearance, wallpaper presets, accent colour, desktop effects, icon visibility and reduced-motion controls
- AuriCode VS Code-style editor UI with project explorer, tabs, line numbers, indentation, local draft saving and language templates for Rust, Python, Java, C/C++, JavaScript, TypeScript, Go, HTML, CSS, JSON, Markdown, Shell and SQL
- Desktop Personalization app with persistent theme, wallpaper, accent colour, dock position/size, desktop icons, top panel, blur, animation, UI scale and workspace-count preferences
- Task Manager with illustrative metrics
- AuriStore catalogue preview
- Responsive layout and reduced-motion preference support

## Architecture boundary

This is a frontend prototype. It does not read host files, execute commands, inspect real processes, control hardware, or install packages. AURIX Browser loads HTTP/HTTPS pages inside its own window using the host browser's iframe engine; sites that send anti-embedding headers may refuse to display, in which case the user can choose the explicit external-tab fallback. AuriFiles changes and Notes content are held in browser memory and reset on reload. AuriCode project drafts and desktop preferences are saved in browser local storage. The native Rust aurix-shell and aurix-compositor remain separate and are not replaced by this page.

Controls that are not connected to real services are explicitly preview-only. The calculator and calendar operate locally in the page; AURIX Browser fetches user-requested web pages in its embedded frame when the destination permits framing.
