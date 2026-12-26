# AURIX OS: lightweight x86_64 base

The base is a small, console-first Linux system built with Buildroot. It is
not Ubuntu and does not bundle a desktop environment.

## Base contents

- Linux x86_64 kernel.
- musl C library and BusyBox init/userspace.
- SATA/AHCI, NVMe, VirtIO block, USB storage, ext4 and VFAT.
- Common wired Intel, Realtek, VirtIO and VMware network drivers.
- BusyBox DHCP for wired interfaces.
- Compressed initramfs.

No Rust toolchain, Rust CLI, compositor, browser, Wi-Fi stack, NetworkManager,
D-Bus, eudev, Mesa, Vulkan SDK, or development tools are copied into the
runtime image. Those are development or optional desktop components.

## Build

Install host dependencies:

```sh
sudo apt-get update
sudo apt-get install -y build-essential git bc cpio unzip rsync file wget \
  python3 perl patch bzip2 xz-utils gzip bison flex \
  libncurses-dev libssl-dev libelf-dev grub-common \
  grub-pc-bin grub-efi-amd64-bin xorriso mtools
```

Build the ISO:

```sh
AURIX_BUILD_JOBS=2 ./scripts/build-aurix-iso.sh
```

The script checks free disk space before building and does not delete existing
output automatically. Keep at least 8 GiB free; more is recommended. Output
is stored under `.build/aurix-image`.

## Networking

Wired interfaces are brought up and offered DHCP with BusyBox `udhcpc`.
Wi-Fi is excluded from the base and can be added as a separate package layer.

## Optional components

The compositor, AuriShell, native apps, browser, Wi-Fi firmware/tools, Mesa
and Vulkan belong in separately selected layers. They are not dependencies of
the base image and are not included in its runtime filesystem.

## Status

This is a minimal bootable-image foundation, not a finished graphical release.
The graphical session, installer, package manager, browser integration,
Wi-Fi provisioning, and Vulkan rendering/presentation still require
implementation and boot testing.
