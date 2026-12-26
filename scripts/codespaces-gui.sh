#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
# Make the built-in app launcher discoverable by Fluxbox's menus and AuriShell.
export PATH="$ROOT/target/debug:$PATH"

DISPLAY_NUMBER="${AURIX_VNC_DISPLAY:-:99}"
DISPLAY_PORT=6080
VNC_PORT=5900
SCREEN="${AURIX_VNC_SCREEN:-1280x800x24}"
RUNTIME_DIR="${XDG_RUNTIME_DIR:-/tmp/aurix-runtime-$(id -u)}"

require_command() {
  command -v "$1" >/dev/null 2>&1
}

if ! require_command Xvfb || ! require_command x11vnc || ! require_command websockify || ! require_command xdpyinfo || ! require_command flock || ! require_command fluxbox || ! require_command wmctrl || ! require_command dbus-run-session || ! require_command dunst || ! require_command notify-send || ! pkg-config --exists gtk+-3.0; then
  if ! command -v apt-get >/dev/null 2>&1; then
    echo "Missing Xvfb, x11vnc, websockify or xdpyinfo. Install the required packages with your distro package manager." >&2
    exit 1
  fi
  if [[ "$(id -u)" -eq 0 ]]; then
    APT=(apt-get)
  elif command -v sudo >/dev/null 2>&1; then
    APT=(sudo apt-get)
  else
    echo "Install dependencies with sudo: xvfb x11vnc novnc websockify x11-utils libxkbcommon-x11-0" >&2
    exit 1
  fi
  "${APT[@]}" update
  "${APT[@]}" install -y xvfb x11vnc novnc websockify x11-utils util-linux fluxbox wmctrl dbus dunst libnotify-bin libgtk-3-dev
fi

NOVNC_WEB=""
for candidate in /usr/share/novnc /usr/share/noVNC; do
  if [[ -f "$candidate/vnc.html" ]]; then
    NOVNC_WEB="$candidate"
    break
  fi
done
if [[ -z "$NOVNC_WEB" ]]; then
  echo "Could not find noVNC's vnc.html (expected under /usr/share/novnc)." >&2
  exit 1
fi

mkdir -p "$RUNTIME_DIR"
chmod 700 "$RUNTIME_DIR"

# Start a real per-session notification bus for desktop applications.
if [[ -z "${DBUS_SESSION_BUS_ADDRESS:-}" && "${AURIX_DBUS_SESSION:-0}" != "1" ]]; then
  export AURIX_DBUS_SESSION=1
  exec dbus-run-session -- "$0" "$@"
fi

export DISPLAY="$DISPLAY_NUMBER"
export XDG_RUNTIME_DIR="$RUNTIME_DIR"

# Prevent duplicate display stacks from competing for :99 / 5900 / 6080.
exec 9>"$RUNTIME_DIR/codespaces-gui.lock"
if ! flock -n 9; then
  echo "AURIX GUI is already running. Reuse forwarded port $DISPLAY_PORT instead of starting another copy." >&2
  exit 1
fi

PIDS=()
cleanup() {
  for pid in "${PIDS[@]:-}"; do
    kill "$pid" 2>/dev/null || true
  done
  for pid in "${PIDS[@]:-}"; do
    wait "$pid" 2>/dev/null || true
  done
}
trap cleanup EXIT INT TERM

# Xvfb emits host-level X11/XKB compatibility warnings on some Codespaces images.
# Keep the terminal readable while preserving the full diagnostics for troubleshooting.
Xvfb "$DISPLAY" -screen 0 "$SCREEN" -nolisten tcp -ac >/tmp/aurix-xvfb.log 2>&1 &
PIDS+=("$!")
for _ in $(seq 1 50); do
  if xdpyinfo -display "$DISPLAY" >/dev/null 2>&1; then break; fi
  sleep 0.2
done
if ! xdpyinfo -display "$DISPLAY" >/dev/null 2>&1; then
  echo "Xvfb failed to start on $DISPLAY." >&2
  exit 1
fi

x11vnc -display "$DISPLAY" -localhost -forever -shared -nopw -rfbport "$VNC_PORT" >/tmp/aurix-x11vnc.log 2>&1 &
PIDS+=("$!")

# Use repository-owned AURIX Fluxbox resources without modifying the user's home config.
FLUXBOX_CONFIG="$RUNTIME_DIR/fluxbox"
mkdir -p "$FLUXBOX_CONFIG"
cat >"$FLUXBOX_CONFIG/init" <<EOF
session.styleFile: $ROOT/config/fluxbox/aurix.style
session.menuFile: $ROOT/config/fluxbox/aurix.menu
session.keyFile: $ROOT/config/fluxbox/aurix.keys
session.screen0.windowMenu: $ROOT/config/fluxbox/aurix.windowmenu
session.screen0.workspaces: 4
session.screen0.toolbar.visible: false
session.screen0.focusModel: ClickToFocus
session.screen0.focusNewWindows: true
EOF

# The AURIX desktop provides its own panel and dock; Fluxbox supplies window
# borders, move/resize/minimize/maximize, keyboard shortcuts and context menus.
fluxbox -display "$DISPLAY" -rc "$FLUXBOX_CONFIG/init" -no-toolbar >/tmp/aurix-fluxbox.log 2>&1 &
PIDS+=("$!")
dunst -config "$ROOT/config/dunst/dunstrc" >/tmp/aurix-dunst.log 2>&1 &
PIDS+=("$!")
websockify --web="$NOVNC_WEB" "0.0.0.0:$DISPLAY_PORT" "localhost:$VNC_PORT" >/tmp/aurix-websockify.log 2>&1 &
PIDS+=("$!")

# Give Fluxbox time to claim the display. Some Fluxbox builds do not publish
# all EWMH properties expected by wmctrl; keep the session usable in that case.
WM_READY=false
for _ in $(seq 1 40); do
  if wmctrl -m >/dev/null 2>&1; then WM_READY=true; break; fi
  sleep 0.25
done
if [[ "$WM_READY" != true ]]; then
  echo "Warning: Fluxbox is running but wmctrl cannot read EWMH metadata; continuing with X11 windows." >&2
fi
# Configure workspaces when the window manager exposes the EWMH workspace API.
wmctrl -n 4 >/dev/null 2>&1 || true
wmctrl -s 0 >/dev/null 2>&1 || true

if ! pgrep -x x11vnc >/dev/null 2>&1 || ! pgrep -af "websockify.*6080" >/dev/null 2>&1 || ! pgrep -af "fluxbox.*:99" >/dev/null 2>&1 || ! pgrep -x dunst >/dev/null 2>&1; then
  echo "A display service failed to start. Check /tmp/aurix-{xvfb,x11vnc,websockify,fluxbox,dunst}.log" >&2
  exit 1
fi

# winit uses xkbcommon-x11 dynamically on X11; install it explicitly even when
# the other GUI packages were already present in the Codespaces image.
if command -v apt-get >/dev/null 2>&1 && ! ldconfig -p 2>/dev/null | grep -q "libxkbcommon-x11\.so"; then
  if [[ "$(id -u)" -eq 0 ]]; then APT=(apt-get); else APT=(sudo apt-get); fi
  "${APT[@]}" update
  "${APT[@]}" install -y libxkbcommon-x11-0
  # The package post-install trigger refreshes the linker cache as root.
fi

echo
echo "AURIX native GUI display is ready."
echo "Open forwarded port $DISPLAY_PORT in Codespaces, then visit:"
echo "  /vnc.html?autoconnect=true&resize=remote"
echo
echo "The VNC server is localhost-only; keep Codespaces port $DISPLAY_PORT private."
notify-send --app-name="AURIX OS" "AURIX desktop started" "Workspace, dock and application launcher are ready." || true
echo "Building AURIX first-party app windows..."
cargo build -p aurix-apps --features gui

echo "Starting GTK-based AURIX desktop..."
cargo run -p aurix-desktop &
APP_PID=$!
# Slint's X11 window may initially appear at its preferred 800x600 size.
# Promote the actual AURIX window to fullscreen after the window manager maps it.
for _ in $(seq 1 40); do
  if wmctrl -l 2>/dev/null | grep -q "AURIX Desktop"; then
    wmctrl -r "AURIX Desktop" -b add,fullscreen,sticky || true
    break
  fi
  sleep 0.25
done
wait "$APP_PID"
