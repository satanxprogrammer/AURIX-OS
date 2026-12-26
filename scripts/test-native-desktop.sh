#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

DISPLAY=:98
export DISPLAY
export WINIT_UNIX_BACKEND=x11
unset WAYLAND_DISPLAY WAYLAND_SOCKET

RUNTIME_DIR="/tmp/aurix-hextk-smoke-runtime-$(id -u)"
mkdir -p "$RUNTIME_DIR"
chmod 700 "$RUNTIME_DIR"
export XDG_RUNTIME_DIR="$RUNTIME_DIR"

PIDS=()
cleanup() {
  for pid in "${PIDS[@]:-}"; do kill "$pid" 2>/dev/null || true; done
  for pid in "${PIDS[@]:-}"; do wait "$pid" 2>/dev/null || true; done
}
trap cleanup EXIT

Xvfb "$DISPLAY" -screen 0 1280x800x24 -nolisten tcp -ac >/tmp/aurix-smoke-xvfb.log 2>&1 &
PIDS+=("$!")
for _ in $(seq 1 50); do
  xdpyinfo -display "$DISPLAY" >/dev/null 2>&1 && break
  sleep 0.1
done
xdpyinfo -display "$DISPLAY" >/dev/null

fluxbox -display "$DISPLAY" >/tmp/aurix-smoke-fluxbox.log 2>&1 &
PIDS+=("$!")
sleep 1

target/debug/aurix-desktop >/tmp/aurix-smoke-desktop.log 2>&1 &
DESKTOP_PID=$!
PIDS+=("$DESKTOP_PID")

desktop_ready=false
for _ in $(seq 1 80); do
  if wmctrl -l 2>/dev/null | grep -q "AURIX Desktop"; then desktop_ready=true; break; fi
  if ! kill -0 "$DESKTOP_PID" 2>/dev/null; then
    cat /tmp/aurix-smoke-desktop.log >&2
    echo "AURIX desktop exited before creating its window." >&2
    exit 1
  fi
  sleep 0.25
done
if [[ "$desktop_ready" != true ]]; then
  cat /tmp/aurix-smoke-desktop.log >&2
  echo "AURIX desktop window did not appear." >&2
  exit 1
fi

# Click the third dock item (Terminal) in the 1280x800 reference display.
xdotool mousemove 590 757 click 1
app_ready=false
for _ in $(seq 1 80); do
  if wmctrl -l 2>/dev/null | grep -q "AURITERM"; then app_ready=true; break; fi
  sleep 0.25
done
if [[ "$app_ready" != true ]]; then
  echo "Terminal launcher click did not create an AURITERM window." >&2
  wmctrl -l >&2 || true
  cat /tmp/aurix-smoke-desktop.log >&2
  exit 1
fi

echo "Native desktop smoke test passed: desktop window appeared and Terminal opened from the dock."
