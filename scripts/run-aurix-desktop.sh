#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if [[ -z "${DISPLAY:-}" && -z "${WAYLAND_DISPLAY:-}" ]]; then
  echo "AURIX nested desktop needs an existing graphical session." >&2
  echo "In Codespaces, start ./scripts/codespaces-gui.sh first." >&2
  exit 1
fi

export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/tmp/aurix-runtime-$UID}"
mkdir -p "$XDG_RUNTIME_DIR"
chmod 700 "$XDG_RUNTIME_DIR"
SOCKET="$XDG_RUNTIME_DIR/wayland-aurix"
rm -f "$SOCKET"

cargo run -p aurix-compositor --features smithay-winit &
COMPOSITOR_PID=$!
cleanup() {
  kill "$COMPOSITOR_PID" 2>/dev/null || true
  wait "$COMPOSITOR_PID" 2>/dev/null || true
}
trap cleanup EXIT INT TERM

for _ in $(seq 1 200); do
  if [[ -S "$SOCKET" ]]; then
    break
  fi
  if ! kill -0 "$COMPOSITOR_PID" 2>/dev/null; then
    echo "AURIX compositor exited before creating its Wayland socket." >&2
    wait "$COMPOSITOR_PID" || true
    exit 1
  fi
  sleep 0.1
done

if [[ ! -S "$SOCKET" ]]; then
  echo "Timed out waiting for $SOCKET" >&2
  exit 1
fi

export WAYLAND_DISPLAY=wayland-aurix
unset WAYLAND_SOCKET
echo "Starting Slint-backed AuriShell on $WAYLAND_DISPLAY"
cargo run -p aurix-shell --features slint-ui
