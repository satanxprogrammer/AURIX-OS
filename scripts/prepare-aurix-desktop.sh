#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

HEXFACE_VERSION="0.5.0-30"
RUST_VERSION="1.93.1"
ARCHIVE_NAME="hexface-${HEXFACE_VERSION}-source.tar.gz"
ARCHIVE_URL="https://github.com/NullMagic2/Hexface/releases/download/hexface-v${HEXFACE_VERSION}/${ARCHIVE_NAME}"
ARCHIVE_SHA256="cd95e82a0ba4961bcffc617f2871241f60b8d317bb90cbfa538f8be45cf7d3cc"
CACHE="$ROOT/.build/third-party"
SOURCE="$CACHE/hexface-${HEXFACE_VERSION}-source"
HEXFACE_TARGET="$ROOT/target/aurix-hexface"
UMBRA_TARGET="$ROOT/target/aurix-umbra"
APP_PREFIX="$ROOT/target/aurix"
DATA_HOME="$ROOT/target/aurix-data"

need() {
  command -v "$1" >/dev/null 2>&1 || {
    echo "Missing required command: $1" >&2
    exit 1
  }
}

apt_install() {
  if [[ "$(id -u)" -eq 0 ]]; then
    APT=(apt-get)
  elif command -v sudo >/dev/null 2>&1; then
    APT=(sudo apt-get)
  else
    echo "Install build dependencies with apt, then rerun this script." >&2
    exit 1
  fi
  "${APT[@]}" update
  "${APT[@]}" install -y "$@"
}

for tool in git curl sha256sum tar python3 dpkg-deb dpkg rustup; do need "$tool"; done

echo "Updating the pinned AURIX desktop sources..."
git submodule update --init --depth=1 vendor/hexface vendor/umbra
test "$(git -C vendor/hexface rev-parse HEAD)" = "655ab5cdbbc1e8a190acf20c2ba0bb7aba08a284"
test "$(git -C vendor/umbra rev-parse HEAD)" = "88f723ad55d1440e0328905d7f9f328fa39bc1f2"

if [[ "${AURIX_SKIP_APT_DEPS:-0}" != "1" ]]; then
  apt_install build-essential pkg-config python3 python3-dev dpkg-dev desktop-file-utils \
    binutils libxml2-dev libsqlite3-dev libssl-dev libpam0g-dev libsystemd-dev \
    libglib2.0-dev libxcb1-dev libx11-dev libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libwayland-bin wayland-protocols libegl1-mesa-dev libgles2-mesa-dev \
    libfontconfig1-dev libdbus-1-dev libudev-dev libxrandr-dev libxinerama-dev \
    libxcursor-dev libxi-dev libxext-dev libxfixes-dev libxrender-dev libxdamage-dev \
    libxcomposite-dev libxss-dev libxtst-dev libxcb-xkb-dev curl ca-certificates
fi

if ! rustup toolchain list | grep "^$RUST_VERSION" >/dev/null; then
  rustup toolchain install "$RUST_VERSION" --profile minimal
fi
export RUSTUP_TOOLCHAIN="$RUST_VERSION"

mkdir -p "$CACHE"
ARCHIVE="$CACHE/$ARCHIVE_NAME"
if [[ ! -f "$ARCHIVE" ]] || ! echo "$ARCHIVE_SHA256  $ARCHIVE" | sha256sum --check --status; then
  rm -f "$ARCHIVE"
  echo "Downloading the matching patched HexTk SDK sources..."
  curl --fail --location --retry 3 --retry-delay 2 "$ARCHIVE_URL" -o "$ARCHIVE"
fi
echo "$ARCHIVE_SHA256  $ARCHIVE" | sha256sum --check -

if [[ ! -s "$SOURCE/BUILD.md" || ! -f "$SOURCE/dependencies/sdk/make-packages.sh" ]]; then
  STAGING="$CACHE/.extract-${HEXFACE_VERSION}-$$"
  rm -rf "$STAGING"
  mkdir -p "$STAGING"
  python3 - "$ARCHIVE" "$STAGING" <<'PY'
import pathlib
import sys
import tarfile

archive, destination = map(pathlib.Path, sys.argv[1:])
root = destination.resolve()
with tarfile.open(archive, "r:gz") as bundle:
    members = bundle.getmembers()
    names = set()
    symlinks = set()

    # The release archive is SHA-256 pinned by this script. Validate every
    # member before allowing upstream absolute symlinks to be recreated.
    for member in members:
        name = pathlib.PurePosixPath(member.name)
        if name.is_absolute() or ".." in name.parts:
            raise SystemExit(f"Unsafe archive path: {member.name}")
        normalized = pathlib.PurePosixPath(*[part for part in name.parts if part not in ("", ".")])
        if not normalized.parts:
            continue
        key = normalized.as_posix()
        if key in names:
            raise SystemExit(f"Duplicate archive path: {member.name}")
        names.add(key)
        if member.issym():
            symlinks.add(key)
        elif member.islnk():
            target = pathlib.PurePosixPath(member.linkname)
            if target.is_absolute() or ".." in target.parts:
                raise SystemExit(f"Unsafe hard-link target: {member.name} -> {member.linkname}")

    # Never extract another archive member through a symlink. This allows
    # standalone absolute symlinks shipped by the pinned source bundle while
    # preventing them from redirecting extraction outside the staging tree.
    for member in members:
        name = pathlib.PurePosixPath(member.name)
        parts = [part for part in name.parts if part not in ("", ".")]
        for index in range(1, len(parts)):
            if pathlib.PurePosixPath(*parts[:index]).as_posix() in symlinks:
                raise SystemExit(f"Archive member is nested under a symlink: {member.name}")

    bundle.extractall(root, members=members, filter="fully_trusted")
PY
  RELEASE_BUILDER="$(find "$STAGING" -type f -path '*/dependencies/sdk/make-packages.sh' -print -quit)"
  if [[ -z "$RELEASE_BUILDER" ]]; then
    echo "The verified release archive does not contain the SDK builder." >&2
    rm -rf "$STAGING"
    exit 1
  fi
  RELEASE_ROOT="${RELEASE_BUILDER%/dependencies/sdk/make-packages.sh}"
  if [[ ! -s "$RELEASE_ROOT/BUILD.md" ]]; then
    echo "The release source archive is missing BUILD.md." >&2
    rm -rf "$STAGING"
    exit 1
  fi
  rm -rf "$SOURCE"
  mv "$RELEASE_ROOT" "$SOURCE"
  rm -rf "$STAGING"
fi

SDK_BUILDER="$SOURCE/dependencies/sdk/make-packages.sh"
echo "Building the patched HexTk 0.6.0 SDK with Rust $RUST_VERSION..."
(
  cd "$SOURCE/dependencies/sdk"
  bash ./make-packages.sh
)

mapfile -t SDK_PACKAGES < <(find "$SOURCE" "$CACHE" -type f -name '*.deb' -print 2>/dev/null | sort -u)
BASE_DEB=""
WAYLAND_DEB=""
for package in "${SDK_PACKAGES[@]}"; do
  name="$(dpkg-deb -f "$package" Package 2>/dev/null || true)"
  version="$(dpkg-deb -f "$package" Version 2>/dev/null || true)"
  case "$name:$version" in
    libhextk-dev:0.6.0-39*) BASE_DEB="$package" ;;
    libhextk-wayland-dev:0.6.0-3*) WAYLAND_DEB="$package" ;;
  esac
done
if [[ -z "$BASE_DEB" || -z "$WAYLAND_DEB" ]]; then
  echo "SDK packaging finished, but the expected libhextk-dev 0.6.0-39 and" >&2
  echo "libhextk-wayland-dev 0.6.0-3 packages were not found under $CACHE." >&2
  echo "Review $SOURCE/BUILD.md and the SDK builder output before retrying." >&2
  exit 1
fi

echo "Installing the locally built HexTk SDK packages..."
if [[ "$(id -u)" -eq 0 ]]; then APT=(apt-get); else APT=(sudo apt-get); fi
"${APT[@]}" install -y "$BASE_DEB" "$WAYLAND_DEB"

SDK_ROOT="/usr/lib/x86_64-linux-gnu/hextk"
test -s "$SDK_ROOT/libhex_toolkit.rlib"
test -s "$SDK_ROOT/rustc.txt"
cmp -s <(rustup run "$RUST_VERSION" rustc -vV) "$SDK_ROOT/rustc.txt" || {
  echo "Installed HexTk SDK does not match Rust $RUST_VERSION." >&2
  exit 1
}

echo "Fetching locked Hexface X11 and Umbra dependencies..."
(
  cd "$SOURCE"
  CARGO_TARGET_DIR="$HEXFACE_TARGET" cargo fetch --locked
)
(
  cd "$ROOT/vendor/umbra"
  CARGO_TARGET_DIR="$UMBRA_TARGET" cargo fetch --locked
)

echo "Building Hexface's complete X11 desktop bundle..."
(
  cd "$SOURCE"
  CARGO_TARGET_DIR="$HEXFACE_TARGET" ./build.sh --x11-only
)
BUNDLE="$HEXFACE_TARGET/bundle/current"
test -x "$BUNDLE/hextk-desktop-session"
test -x "$BUNDLE/hexface-wm"
test -x "$BUNDLE/hexface-thunar"

echo "Applying AURIX Studio display branding, preserving upstream settings and source identity..."
python3 - "$ROOT/vendor/umbra" <<'PY'
from pathlib import Path
import sys

root = Path(sys.argv[1])
changes = {
    "src/interface/hex/mod.rs": {
        '"Umbra Agent"': '"AURIX Agent"',
    },
    "src/interface/hex/menu.rs": {
        '"About Umbra"': '"About AURIX Studio"',
        'ui.dialog("About Umbra"': 'ui.dialog("About AURIX Studio"',
        '"Umbra Code Editor "': '"AURIX Studio "',
    },
}
for relative, replacements in changes.items():
    path = root / relative
    text = path.read_text()
    for old, new in replacements.items():
        if old in text:
            text = text.replace(old, new)
        elif new not in text:
            raise SystemExit(f"Branding anchor not found in {relative}: {old}")
    path.write_text(text)
PY

echo "Building AURIX Studio..."
(
  cd "$ROOT/vendor/umbra"
  CARGO_TARGET_DIR="$UMBRA_TARGET" cargo test --locked
  CARGO_TARGET_DIR="$UMBRA_TARGET" cargo build --release --locked
)
mkdir -p "$APP_PREFIX/bin" "$APP_PREFIX/share/aurix-studio" "$DATA_HOME/share/applications"
install -m 0755 "$UMBRA_TARGET/release/umbra-code-editor" "$APP_PREFIX/bin/aurix-studio"
rm -rf "$APP_PREFIX/share/aurix-studio/syntax_highlight_modules"
cp -a "$ROOT/vendor/umbra/syntax_highlight_modules" "$APP_PREFIX/share/aurix-studio/"
ln -sfn "$APP_PREFIX/share/aurix-studio/syntax_highlight_modules" "$APP_PREFIX/bin/syntax_highlight_modules"

cat > "$DATA_HOME/share/applications/aurix-studio.desktop" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=AURIX Studio
GenericName=Code Editor
Comment=Native Rust editor with project tools and a local coding assistant
Exec=$APP_PREFIX/bin/aurix-studio %F
Icon=accessories-text-editor
Terminal=false
Categories=Development;TextEditor;IDE;
Keywords=code;editor;rust;python;java;ai;aurix;
MimeType=text/plain;text/x-csrc;text/x-c++src;text/x-chdr;text/x-python;text/x-rust;text/javascript;application/json;text/markdown;text/x-shellscript;
StartupNotify=false
StartupWMClass=Umbra
EOF

cat > "$DATA_HOME/share/applications/aurix-files.desktop" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=AURIX Files
GenericName=File Manager
Comment=Browse files and folders
Exec=hexface-thunar %U
Icon=system-file-manager
Terminal=false
Categories=System;FileManager;
StartupNotify=false
EOF

for entry in "terminal|AURIX Terminal|Terminal" "settings|AURIX Settings|System Settings" \
             "network|AURIX Network|Network Settings" "tasks|AURIX Tasks|System Monitor" \
             "store|AURIX Store|Application Store" "browser|AURIX Browser|Web Browser"; do
  IFS='|' read -r id title comment <<< "$entry"
  cat > "$DATA_HOME/share/applications/aurix-$id.desktop" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=$title
Comment=$comment
Exec=aurix-apps gui $id
Icon=applications-system
Terminal=false
Categories=System;
StartupNotify=false
EOF
done

echo
echo "AURIX desktop components are built:"
echo "  Desktop session: $BUNDLE/hextk-desktop-session"
echo "  Window manager:  $BUNDLE/hexface-wm"
echo "  File manager:    $BUNDLE/hexface-thunar"
echo "  IDE:             $APP_PREFIX/bin/aurix-studio"
echo "  Applications:    $DATA_HOME/share/applications"
