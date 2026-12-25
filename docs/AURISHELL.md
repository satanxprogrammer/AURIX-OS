# AuriShell

AuriShell is a separate graphical Wayland client. The shell prototype draws a
minimal desktop background, top panel and dock without blur, shadows, or
continuous animation. It sleeps between events and redraws only on demand.

## Run inside the AURIX nested compositor

On a Linux desktop with the native build dependencies installed:

```sh
chmod +x scripts/aurix-dev-session.sh
./scripts/aurix-dev-session.sh
```

The script builds and starts AuriCompositor, then starts AuriShell with
`WAYLAND_DISPLAY=wayland-aurix`, so the shell window is hosted by the AURIX
nested compositor rather than the host desktop.

This is a development integration, not yet a layer-shell desktop surface:
AuriShell is still a normal toplevel window. Dock actions, launcher, control
center, status services and layer-shell protocol support remain future work.
