# AURIX Desktop Preview

A browser-based UI prototype for developing and reviewing the planned AURIX desktop without requiring a Wayland or X11 display server in GitHub Codespaces.

## Run locally

From the repository root:

```bash
cd web/desktop-preview
python3 -m http.server 8080
```

Open the forwarded port 8080 in the Codespaces Ports panel. The preview is a static page and requires no npm install or build step.

## Included in 0.1

- Desktop background, shortcuts, top bar, live clock and dock
- Searchable application launcher
- Control Centre with clearly simulated toggles
- Draggable, minimizable, maximizable and closable app windows
- AuriFiles demo browser
- AuriTerm simulated command prompt (does not execute host commands)
- Settings preview with light/dark appearance and desktop icon toggle
- Task Manager with illustrative, non-system metrics
- AuriStore catalogue preview

## Important boundaries

This is a frontend prototype only. It does not connect to the Linux host, read real files, execute commands, inspect processes, control hardware, install packages, or replace `aurix-shell` / `aurix-compositor`. The Rust native desktop remains a separate implementation.

All preferences are temporary and reset on reload.
