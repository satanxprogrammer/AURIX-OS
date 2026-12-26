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

if ! require_command Xvfb || ! require_command x11vnc || ! require_command websockify || \
   ! require_command xdpyinfo || ! require_command flock || ! require_command dbus-run-session || \
   ! require_command notify-send || ! require_command curl; then
  if ! command -v apt-get >/dev/null 2>&1; then
    echo "Install Xvfb, x11vnc, noVNC, websockify, X11 utilities, D-Bus and curl." >&2
    exit 1
  fi
  if [[ "$(id -u)" -eq 0 ]]; then APT=(apt-get); elif command -v sudo >/dev/null 2>&1; then APT=(sudo apt-get); else
    echo "Install GUI prerequisites with sudo apt-get." >&2
    exit 1
  fi
  "${APT[@]}" update
  "${APT[@]}" install -y xvfb x11vnc novnc websockify x11-utils util-linux dbus libnotify-bin curl ca-certificates
fi

NOVNC_WEB=""
for candidate in /usr/share/novnc /usr/share/noVNC; do
  if [[ -f "$candidate/vnc.html" ]]; then NOVNC_WEB="$candidate"; break; fi
done
if [[ -z "$NOVNC_WEB" ]]; then
  echo "Could not find noVNC's vnc.html (expected under /usr/share/novnc)." >&2
  exit 1
fi

mkdir -p "$RUNTIME_DIR"
chmod 700 "$RUNTIME_DIR"

if [[ -z "${DBUS_SESSION_BUS_ADDRESS:-}" && "${AURIX_DBUS_SESSION:-0}" != "1" ]]; then
  export AURIX_DBUS_SESSION=1
  exec dbus-run-session -- "$0" "$@"
fi

export DISPLAY="$DISPLAY_NUMBER"
export XDG_RUNTIME_DIR="$RUNTIME_DIR"
export XDG_SESSION_TYPE=x11
export XDG_CURRENT_DESKTOP="AURIX:Hexface"
export DESKTOP_SESSION=aurix
export GDK_BACKEND=x11
unset WAYLAND_DISPLAY WAYLAND_SOCKET

# Keep the user's normal data/config directories; add AURIX's launcher entries.
export XDG_DATA_DIRS="$ROOT/target/aurix-data/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
export PATH="$ROOT/target/debug:$ROOT/target/aurix/bin:$PATH"

exec 9>"$RUNTIME_DIR/codespaces-gui.lock"
if ! flock -n 9; then
  echo "AURIX GUI is already running. Reuse forwarded port $DISPLAY_PORT instead of starting another copy." >&2
  exit 1
fi

PIDS=()
cleanup() {
  for pid in "${PIDS[@]:-}"; do kill "$pid" 2>/dev/null || true; done
  for pid in "${PIDS[@]:-}"; do wait "$pid" 2>/dev/null || true; done
}
trap cleanup EXIT INT TERM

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
websockify --web="$NOVNC_WEB" "0.0.0.0:$DISPLAY_PORT" "localhost:$VNC_PORT" >/tmp/aurix-websockify.log 2>&1 &
PIDS+=("$!")

if ! ldconfig -p 2>/dev/null | grep -q "libxkbcommon-x11\.so"; then
  if [[ "$(id -u)" -eq 0 ]]; then APT=(apt-get); else APT=(sudo apt-get); fi
  "${APT[@]}" update
  "${APT[@]}" install -y libxkbcommon-x11-0
fi

echo
echo "AURIX graphical display is ready."
echo "Open forwarded port $DISPLAY_PORT in Codespaces, then visit:"
echo "  /vnc.html?autoconnect=true&resize=remote"
echo "Keep port $DISPLAY_PORT Private; x11vnc listens on localhost only."
notify-send --app-name="AURIX OS" "Preparing AURIX Desktop" "Building Hexface and AURIX Studio." || true

bash scripts/prepare-aurix-desktop.sh
echo "Building AURIX first-party utility apps..."
cargo build -p aurix-apps --features gui

BUNDLE="$ROOT/target/aurix-hexface/bundle/current"
export PATH="$ROOT/target/debug:$ROOT/target/aurix/bin:$BUNDLE:$PATH"
test -x "$BUNDLE/hextk-desktop-session"
notify-send --app-name="AURIX OS" "AURIX Desktop ready" "Hexface desktop and AURIX Studio are available." || true

echo "Starting AURIX Desktop (Hexface X11 session)..."
"$BUNDLE/hextk-desktop-session" >/tmp/aurix-desktop-session.log 2>&1 &
APP_PID="$!"
PIDS+=("$APP_PID")
if ! kill -0 "$APP_PID" 2>/dev/null; then
  echo "Hexface session exited during startup. See /tmp/aurix-desktop-session.log." >&2
  cat /tmp/aurix-desktop-session.log >&2 || true
  exit 1
fi
wait "$APP_PID"
