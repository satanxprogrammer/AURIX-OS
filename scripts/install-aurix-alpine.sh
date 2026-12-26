#!/bin/sh
# Install the AURIX Rust desktop on an existing Alpine Linux x86_64 system.
# Run from the repository with: doas ./scripts/install-aurix-alpine.sh
set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
if [ "$(id -u)" -ne 0 ]; then
    echo "Run this installer as root (for example: doas $0)." >&2
    exit 1
fi
if [ ! -f /etc/alpine-release ]; then
    echo "This installer targets an installed Alpine Linux system." >&2
    exit 1
fi

BUILD_USER="${SUDO_USER:-${DOAS_USER:-}}"
if [ -z "$BUILD_USER" ] || [ "$BUILD_USER" = root ]; then
    echo "Run it through doas/sudo from your normal user account so Rust builds do not run as root." >&2
    exit 1
fi
if ! id "$BUILD_USER" >/dev/null 2>&1; then
    echo "Could not find invoking user: $BUILD_USER" >&2
    exit 1
fi

echo "[AURIX] Installing the lean graphical and Rust build dependencies…"
apk add --no-cache \
    bash git build-base cmake pkgconf rust cargo \
    openssl-dev fontconfig-dev freetype-dev \
    libxkbcommon-dev libx11-dev libxcb-dev libxrandr-dev \
    libxinerama-dev libxcursor-dev libxi-dev mesa-dev wayland-dev \
    xorg-server xf86-video-modesetting xf86-video-vesa \
    mesa-dri-gallium xinit openbox dbus elogind seatd \
    networkmanager wpa_supplicant

echo "[AURIX] Enabling base services…"
for service in dbus elogind seatd NetworkManager; do
    if [ -x "/etc/init.d/$service" ]; then
        rc-update add "$service" default || true
    fi
done

echo "[AURIX] Building AuriShell and native app windows as $BUILD_USER…"
su - "$BUILD_USER" -c "cd '$ROOT' && cargo build --release -p aurix-apps --features gui"
su - "$BUILD_USER" -c "cd '$ROOT' && cargo build --release -p aurix-shell --features slint-ui"

install -Dm755 "$ROOT/target/release/aurix-apps" /usr/local/bin/aurix-apps
install -Dm755 "$ROOT/target/release/aurix-shell" /usr/local/bin/aurix-shell

install -d -m755 /usr/local/bin
cat > /usr/local/bin/aurix-session <<'SESSION'
#!/bin/sh
# Let startx load the user's ~/.xinitrc, which starts Openbox before AuriShell.
exec startx -- -keeptty
SESSION
chmod 755 /usr/local/bin/aurix-session

USER_HOME="$(getent passwd "$BUILD_USER" | cut -d: -f6)"
if [ -z "$USER_HOME" ] || [ ! -d "$USER_HOME" ]; then
    echo "Could not resolve home directory for $BUILD_USER" >&2
    exit 1
fi
cat > "$USER_HOME/.xinitrc" <<'XINIT'
#!/bin/sh
openbox-session &
exec /usr/local/bin/aurix-shell
XINIT
chown "$BUILD_USER" "$USER_HOME/.xinitrc"
chmod 755 "$USER_HOME/.xinitrc"

for group in video input seat audio; do
    if getent group "$group" >/dev/null 2>&1; then
        addgroup "$BUILD_USER" "$group" || true
    fi
done

echo
echo "AURIX desktop installed."
echo "Log out and back in if group membership changed, then run: aurix-session"
echo "Launcher apps: Files, Terminal, Settings, Network, Tasks and Store."
echo "Note: this is the current X11-hosted AuriShell prototype; direct DRM/KMS boot is not implemented yet."
