# AURIX OS: lightweight x86_64 base

The base image is deliberately small and console-first. It is not Ubuntu:
it boots its own Linux kernel and Buildroot root filesystem.

## Included in the base

- Linux x86_64 kernel with firmware framebuffer and VirtIO-GPU display support.
- SATA/AHCI, NVMe, VirtIO block, USB storage and ext4/VFAT filesystem support.
- Buildroot, musl, BusyBox, and a compressed initramfs.
- BusyBox DHCP client for wired networking.
- Common wired drivers for Intel, Realtek, VirtIO, and VMware adapters.
- Small AURIX Rust command-line utility (built separately into the rootfs overlay).

The base deliberately excludes NetworkManager, D-Bus, eudev, Wi-Fi userland,
Mesa, Vulkan loader/tools, browser engines, development toolchains, and the
graphical desktop. Those belong in optional layers and are not dependencies
of the core image.

## Build

Install host dependencies:

```sh
sudo apt-get update
sudo apt-get install -y build-essential git bc cpio unzip rsync file wget \
  python3 perl make gcc g++ patch bzip2 xz-utils gzip bison flex \
  libncurses-dev libssl-dev libelf-dev musl-tools grub-common \
  grub-pc-bin grub-efi-amd64-bin xorriso mtools
```

Build the small Rust CLI and then the image:

```sh
./scripts/build-aurix-rust-userspace.sh
AURIX_BUILD_JOBS=2 ./scripts/build-aurix-iso.sh
```

The Rust userspace script builds only `aurix-cli`; it does not compile the GUI
apps, compositor, Slint, or other desktop dependencies. The ISO script checks
available disk space before starting and never deletes old output automatically.
Keep at least 8 GiB free for a clean Buildroot build; more is recommended on a
constrained Codespace. Build output is stored under `.build/aurix-image`.

## Networking

Wired interfaces are brought up and offered DHCP using BusyBox `udhcpc`.
Wi-Fi is intentionally omitted from the base; a separate Wi-Fi layer must add
firmware, `wpa_supplicant`, and `iw`. Verify connectivity after boot with
`ip addr`, `ip route`, and a DNS lookup.

## Optional desktop and graphics

The desktop is a separate layer. It can add the Rust compositor, AuriShell,
native applications, Mesa, and Vulkan only on systems with compatible drivers.
The base image does not claim hardware Vulkan acceleration. VirtIO Venus
requires Venus support on both the guest device and host renderer. Physical
GPU support requires the appropriate kernel driver, firmware, and userspace
ICD.

## Current status

This branch provides a lightweight console OS foundation, not a finished
graphical desktop release. The graphical session, login/session manager,
installer, package store, browser integration, Wi-Fi provisioning, and Vulkan
rendering/presentation still need implementation and boot testing.
