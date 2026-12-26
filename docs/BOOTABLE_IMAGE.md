# AURIX OS: lightweight x86_64 base

The base image is deliberately small and console-first. It is not Ubuntu:
it boots its own Linux kernel and Buildroot root filesystem.

## Base components

- Linux x86_64 kernel with simple framebuffer and VirtIO-GPU display support.
- Buildroot, musl, BusyBox, and a compressed initramfs.
- BusyBox DHCP client for wired networking.
- wpa_supplicant and iw for manually configured Wi-Fi.
- Common wired drivers for Intel, Realtek, VirtIO, and VMware adapters.
- AURIX command-line tools when the Rust userspace build is installed.

The base deliberately excludes NetworkManager, D-Bus, eudev, Mesa, Vulkan
loader/tools, browser engines, development toolchains, and the graphical
desktop. Those are optional layers and must not be dependencies of the core.

## Build

Install host dependencies:

```sh
sudo apt-get update
sudo apt-get install -y build-essential git bc cpio unzip rsync file wget \
  python3 perl make gcc g++ patch bzip2 xz-utils gzip bison flex \
  libncurses-dev libssl-dev libelf-dev musl-tools grub-common \
  grub-pc-bin grub-efi-amd64-bin xorriso mtools
```

Build the Rust CLI (optional), then the image:

```sh
./scripts/build-aurix-rust-userspace.sh
AURIX_BUILD_JOBS=2 ./scripts/build-aurix-iso.sh
```

The ISO script checks available disk space before starting. Keep at least
8 GiB free for a clean Buildroot build; more is recommended on a constrained
Codespace. Build output is stored under `.build/aurix-image`.

## Networking

Wired interfaces are brought up and offered DHCP using BusyBox `udhcpc`.
Wi-Fi requires firmware plus a configured `wpa_supplicant` profile; the base
does not run a heavyweight network manager. Connectivity must be verified
after boot with `ip addr`, `ip route`, and a DNS lookup.

## Optional desktop and graphics

The desktop is a separate layer. It can add the Rust compositor, AuriShell,
native applications, Mesa, and Vulkan only on systems with compatible drivers.
The base image does not claim hardware Vulkan acceleration. VirtIO Venus
requires Venus support on both the guest device and host renderer. Physical
GPU support requires the appropriate kernel driver, firmware, and userspace
ICD.

## Current status

This is a minimal bootable-image foundation, not a finished desktop release.
The graphical session, login/session manager, installer, package store,
browser integration, Wi-Fi provisioning, and Vulkan rendering/presentation
must be implemented and tested separately.
