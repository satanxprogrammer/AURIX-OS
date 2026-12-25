# AuriShell

AuriShell is the separate graphical shell client for AURIX. The first prototype
uses a small CPU-painted framebuffer and a simple window, keeping effects and
background work intentionally minimal.

## Run

```sh
cargo run -p aurix-shell --features gui
```

The current prototype draws the desktop background, top panel, and dock. It is
an ordinary Wayland/X11 window, not yet a layer-shell surface attached to
AuriCompositor. It has no launcher actions, status integrations, text rendering,
or window-management IPC yet.

## Low-memory rules

- No blur, shadows, transparency effects, or continuous animation.
- Redraw on demand and sleep while idle.
- Keep shell state small and avoid background polling.
- Use bounded buffers and release surfaces on resize.
- Prefer hardware composition when a real backend is available.
