#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

DISPLAY_NUMBER="${AURIX_VNC_DISPLAY:-:99}"
DISPLAY_PORT=6080
VNC_PORT=5900
SCREEN="${AURIX_VNC_SCREEN:-1280x800x24}"
RUNTIME_DIR="${XDG_RUNTIME_DIR:-/tmp/aurix-runtime-$(id -u)}"

require_command() {
  command -v "$1" >/dev/null 2>&1
}

if ! require_command Xvfb || ! require_command x11vnc || ! require_command websockify || ! require_command xdpyinfo || ! require_command flock || ! require_command fluxbox; then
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
  "${APT[@]}" install -y xvfb x11vnc novnc websockify x11-utils util-linux fluxbox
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
# A lightweight window manager is required for X11 fullscreen hints to take effect.
# Avoid spawning a duplicate if a previous manually-started session left one behind.
if ! pgrep -x fluxbox >/dev/null 2>&1; then
  fluxbox -display "$DISPLAY" >/tmp/aurix-fluxbox.log 2>&1 &
  PIDS+=("$!")
fi
websockify --web="$NOVNC_WEB" "0.0.0.0:$DISPLAY_PORT" "localhost:$VNC_PORT" >/tmp/aurix-websockify.log 2>&1 &
PIDS+=("$!")

sleep 1
if ! pgrep -x x11vnc >/dev/null 2>&1 || ! pgrep -af "websockify.*6080" >/dev/null 2>&1; then
  echo "A display service failed to start. Check /tmp/aurix-{xvfb,x11vnc,websockify}.log" >&2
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
echo "Building AURIX first-party app windows..."
cargo build -p aurix-apps --features gui
export PATH="$ROOT/target/debug:$PATH"

echo "Starting AuriShell desktop..."
cargo run -p aurix-shell --features slint-ui
