#!/usr/bin/env bash
set -Eeuo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
: "${HOME:?HOME must be set}"
printf 'Building AURIX native applications...\\n'
cargo build --release -p aurix-apps --features gui
install -Dm755 target/release/aurix-apps "$HOME/.local/bin/aurix-apps"
for desktop in packaging/applications/*.desktop; do
  install -Dm644 "$desktop" "$HOME/.local/share/applications/$(basename "$desktop")"
done
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$HOME/.local/share/applications" || true
fi
printf 'Installed AuriFiles, AuriTerm, AuriSettings, AuriTask, AuriStore, AuriNetwork and AuriGame Center.\\n'
printf 'Ensure %s/.local/bin is on PATH, then launch them from your desktop app menu.\\n' "$HOME"
