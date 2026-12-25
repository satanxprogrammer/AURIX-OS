#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

cargo build -p aurix-compositor --features smithay-winit
cargo build -p aurix-shell --features gui

export WAYLAND_DISPLAY=wayland-aurix
./target/debug/aurix-compositor &
COMPOSITOR_PID=$!

cleanup() {
  kill "$COMPOSITOR_PID" 2>/dev/null || true
}
trap cleanup EXIT INT TERM

for _ in $(seq 1 100); do
  if [[ -S "${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/$WAYLAND_DISPLAY" ]]; then
    break
  fi
  sleep 0.1
done

./target/debug/aurix-shell
