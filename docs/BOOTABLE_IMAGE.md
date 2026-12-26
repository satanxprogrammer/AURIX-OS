# AURIX bootable image

This directory starts the transition from a development workspace running inside
Codespaces to an independently bootable AURIX system.

## Current image design

The first x86_64 image uses:

- The upstream Linux kernel, built by Buildroot.
- A Buildroot-generated root filesystem using musl and BusyBox.
- AURIX-owned root filesystem identity and early startup scripts.
- NetworkManager, nmcli, D-Bus, eudev, and wpa_supplicant for wired/Wi-Fi management.
- Common virtio, VMware, Intel, and Realtek wired network drivers in the kernel profile.
- Mesa, the Vulkan loader, the Mesa VirtIO/Venus Vulkan ICD, and Vulkan diagnostic tools.
- AURIX CLI and non-GUI application tools cross-compiled for musl and copied
  into the root filesystem overlay.
- A compressed initramfs and GRUB El Torito ISO boot image.

This is **not Ubuntu** and does not use the host machine's Ubuntu userspace at
runtime. Ubuntu may still be used as a build host in Codespaces or CI; the
generated image has its own root filesystem.

## Build

On a Debian/Ubuntu build host, install the host tools:

```sh
sudo apt-get update
sudo apt-get install -y build-essential git bc cpio unzip rsync file wget \
  python3 perl make gcc g++ patch bzip2 xz-utils gzip bison flex \
  libncurses-dev libssl-dev libelf-dev musl-tools grub-common grub-pc-bin \
  grub-efi-amd64-bin xorriso mtools
```

Install Rust stable with rustup if it is not already installed. Then build the
Rust userspace for the musl target and assemble the ISO:

```sh
chmod +x scripts/build-aurix-rust-userspace.sh scripts/build-aurix-iso.sh
./scripts/build-aurix-rust-userspace.sh
AURIX_BUILD_JOBS=2 ./scripts/build-aurix-iso.sh
```

The Rust build places `aurix` and `aurix-apps` in the Buildroot rootfs overlay.
The ISO script downloads the Buildroot 2025.02 stable series into a separate
build directory, configures the AURIX external tree, builds the kernel and
initramfs, and assembles `dist/aurix-x86_64.iso`.

Set `AURIX_BUILD_DIR` to move Buildroot's source and output directories.
Set `AURIX_ISO_OUTPUT` to choose another ISO output path.
Set `AURIX_RUST_TARGET` to override the default Rust musl target.

## Vulkan graphics stack

The x86_64 profile enables the Vulkan loader and Mesa's VirtIO/Venus ICD,
alongside the Mesa VirGL Gallium driver and EGL support. The kernel profile
enables `CONFIG_DRM_VIRTIO_GPU`. The `vulkan-tools` package provides
`vulkaninfo` for runtime diagnostics.

After booting an image built with this profile, run:

```sh
vulkaninfo --summary
```

A successful result should list a Vulkan physical device and its driver. A
loader-only installation is not proof of acceleration: if no ICD is found,
the device cannot be initialized, or the graphics queue is unavailable, AURIX
must report Vulkan as unavailable and use its bounded software renderer.

**Virtual-machine requirement:** the Mesa VirtIO Vulkan driver uses the Venus
protocol. The guest's VirtIO-GPU device and the host's QEMU/renderer stack must
both support and enable Venus. A generic VirtIO-GPU device or ordinary
software-only VM display does not automatically provide Vulkan acceleration.

**Physical GPU limitation:** this Buildroot profile uses musl. In Buildroot
2025.02, Mesa's Intel Vulkan driver has a glibc toolchain requirement, so it
cannot be enabled in this musl profile. This change therefore does not claim
working Vulkan acceleration on arbitrary Intel, AMD, or NVIDIA hardware.
Supporting additional physical GPUs needs compatible Mesa ICDs, kernel
drivers, firmware, and a deliberate toolchain/profile decision. The Rust
software rasterizer remains the fallback; it is not a Vulkan software ICD.

The Rust `aurix-vgpu` crate already loads the system Vulkan loader and attempts
to enumerate a physical device and create a graphics-queue logical device.
That is device initialization only: command-buffer rendering, swapchains,
buffer presentation, and compositor integration remain unfinished.

## Boot and current limitations

Boot the ISO in a VM using a UEFI or BIOS-compatible x86_64 virtual machine.
The initial image is a console-first bring-up image. It verifies that AURIX can
boot with its own root filesystem, independently of Ubuntu's installed
userspace, and provides the AURIX CLI and non-GUI app commands.

The graphical compositor, login/session manager, Rust service supervisor,
installer, firmware handling, and VGPU presentation integration are not yet
wired into this image. NetworkManager, nmcli, D-Bus, eudev, and wpa_supplicant
are selected in the Buildroot configuration, and early startup attempts to
launch package services and enable networking. This is configuration only:
DHCP, DNS, actual internet access, Wi-Fi firmware, and reconnect behavior have
not yet been validated in the booted image. The GUI-enabled app binary is
deliberately not included yet because its native Wayland/X11 runtime libraries
and session integration still need packaging. The image must not be described
as a finished graphical desktop distribution until those components are
integrated and tested.

The next integration milestone is to package the compositor's DRM/GBM/EGL
runtime dependencies and add a native AURIX session launcher, then start the
graphical session from AURIX init. Network support still needs validation in
QEMU and on real wired and wireless adapters, including DHCP, DNS, saved Wi-Fi
profiles, firmware availability, and reconnect behavior.

## Graphics bring-up foundations

The x86_64 image enables the Linux DRM/KMS core and common display drivers
for virtual and physical hardware (simpledrm, Bochs, VirtIO GPU, VMware, Intel,
AMD, and Nouveau), plus framebuffer console and evdev input support. The
Buildroot configuration selects Mesa's VirtIO graphics stack and Vulkan
userspace, but these selections still require boot-time validation on a
compatible host.

At startup, AURIX reports any DRM card and render-node devices exposed under
`/dev/dri`. This is a hardware-discovery checkpoint, not proof that a
compositor is running.

**The graphical desktop is not enabled by this change.** The current Smithay
runtime is a nested Winit backend and cannot be launched as the machine's
DRM/KMS session. A direct DRM backend, seat management, compositor packaging,
and session lifecycle still need to be implemented and tested before the
image can start a native graphical desktop. The image intentionally remains
console-first until that work is complete.

## AuriGame Center

The native applications host includes a lightweight Game Center page. It scans
standard system and per-user application directories for visible `.desktop`
entries categorized as games, lists the discovered launchers, and starts the
selected game's executable directly without invoking a command shell. It does
not download games, install game packages, provide Windows compatibility, or
include a game engine. Those capabilities require separate package/repository
and compatibility-layer work. The Game Center itself is on-demand and does
not run a background service. Its launcher is installed by
`scripts/install-native-apps.sh`.
