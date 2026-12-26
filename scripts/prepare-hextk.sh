#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if ! command -v git >/dev/null 2>&1; then
  echo "Git is required to fetch the pinned HexTk source." >&2
  exit 1
fi

# HexTk is pinned to a reviewed upstream commit in the AURIX gitlink.
git submodule update --init --depth=1 vendor/hextk

MANIFEST="$ROOT/vendor/hextk/Cargo.toml"
if [[ ! -s "$MANIFEST" ]]; then
  echo "HexTk source is missing at vendor/hextk." >&2
  exit 1
fi

# Upstream's Ubuntu packaging manifest uses an absolute local registry path.
# AURIX builds from crates.io instead, keeping the toolkit source unchanged.
python3 - "$MANIFEST" <<'PY'
from pathlib import Path
import sys

manifest = Path(sys.argv[1])
text = manifest.read_text()
local = 'serde_json = { path = "/usr/share/cargo/registry/serde_json-1.0.145" }'
portable = 'serde_json = "=1.0.145"'
if local in text:
    text = text.replace(local, portable)
manifest.write_text(text)
if portable not in text:
    raise SystemExit("Could not make HexTk's serde_json dependency portable.")
PY

echo "HexTk source ready: $(git -C vendor/hextk rev-parse --short HEAD)"
