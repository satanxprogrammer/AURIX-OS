# AURIX on Alpine Linux

This profile uses Alpine Linux as the lightweight, musl-based host and installs
AURIX's Rust desktop and first-party app windows on top. It does not replace
Alpine's kernel or turn the stock Alpine ISO into an AURIX-branded ISO.

## Install

1. Install Alpine Linux x86_64 Virtual Edition to a disk/VM first. The live ISO
   alone is not a persistent installed system.
2. Boot the installed Alpine system and sign in as a normal user.
3. Clone the AURIX repository and select the lightweight branch:

   ```sh
   git clone --branch os/lightweight-core https://github.com/satanxprogrammer/AURIX-OS.git
   cd AURIX-OS
   doas ./scripts/install-aurix-alpine.sh
   ```

4. Sign out and back in if the installer added your account to device groups.
5. Start the desktop:

   ```sh
   aurix-session
   ```

The installer builds the Slint AuriShell and GUI-enabled AURIX apps locally,
then installs them under `/usr/local/bin`. The desktop launcher opens the
existing Files, Terminal, Settings, Network, Tasks and Store app windows.

## Scope and limitations

- Alpine provides the Linux kernel, musl userspace, package manager and OpenRC.
- AURIX provides the desktop frontend and Rust application layer.
- Xorg/Openbox are currently the host windowing session for this prototype.
- The Smithay compositor's current runtime is nested; a complete direct
  DRM/KMS compositor, display manager, installer, package-store backend and
  system update service are not yet complete.
- Network controls depend on NetworkManager and working device firmware.
- This script builds from source and therefore needs network access and enough
  disk space for Rust dependencies and build artifacts.
