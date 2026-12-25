# AuriCompositor development

AuriCompositor is the planned Wayland compositor for AURIX. It is a separate
process from AuriShell: the compositor owns Wayland clients, input focus,
outputs, and window placement; AuriShell will be an ordinary Wayland client.

## Current state

- Smithay is pinned to **0.7.1** in the compositor crate manifest.
- Smithay is optional so the rest of the Rust workspace can be developed
  without installing graphics-system development packages.
- The smithay-winit feature selects Smithay's nested Winit, OpenGL renderer,
  and Wayland frontend feature set.
- The compositor binary currently reports build configuration only. It does
  **not** start a Wayland display server, render windows, or handle input.

## Build

Check the platform-independent bootstrap:

    cargo check -p aurix-compositor
    cargo test -p aurix-compositor
    cargo run -p aurix-compositor

Resolve and compile the optional Smithay development backend:

    cargo check -p aurix-compositor --features smithay-winit

The optional backend may require native system libraries for graphics and
window-system integration. A successful dependency check is not a substitute
for testing in a Linux graphical session.

## Next implementation steps

1. Implement the Smithay display, compositor, seat, and xdg-shell state.
2. Add a nested Winit event loop and a basic surface renderer.
3. Add keyboard and pointer handling with safe focus rules.
4. Add DRM/KMS and session/input integration after the nested backend works.
5. Test with a small Wayland client in a disposable development VM.
