#!/usr/bin/env bash
set -Eeuo pipefail

REPO_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET="${AURIX_RUST_TARGET:-x86_64-unknown-linux-musl}"
OVERLAY_BIN="$REPO_ROOT/os/buildroot/board/aurix/rootfs-overlay/usr/bin"

for tool in cargo rustup musl-gcc; do
  command -v "$tool" >/dev/null 2>&1 || {
    printf 'Missing required tool: %s\\n' "$tool" >&2
    printf 'Install Rust stable and musl-tools first.\\n' >&2
    exit 1
  }
done

rustup target add "$TARGET"
cd "$REPO_ROOT"

# Only build the small command-line system utility for the base image.
# GUI apps and compositor dependencies belong in the optional desktop layer.
cargo build --release --target "$TARGET" -p aurix-cli

install -D -m 0755 "target/$TARGET/release/aurix" "$OVERLAY_BIN/aurix"
printf 'Installed the AURIX CLI into the minimal rootfs overlay: %s/aurix\\n' "$OVERLAY_BIN"
