# AURIX bootable image

This directory starts the transition from a development workspace running inside
Codespaces to an independently bootable AURIX system.

## Current image design

The first x86_64 image uses:

- The upstream Linux kernel, built by Buildroot.
- A Buildroot-generated root filesystem using musl and BusyBox.
- AURIX-owned root filesystem identity and early startup scripts.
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
  libncurses-dev libssl-dev libelf-dev grub-common grub-pc-bin \
  grub-efi-amd64-bin xorriso mtools
```

Then build the ISO from the repository root:

```sh
chmod +x scripts/build-aurix-iso.sh
./scripts/build-aurix-iso.sh
```

The script downloads the Buildroot 2025.02 stable series into a separate build
directory, configures the AURIX external tree, builds the kernel and initramfs,
and assembles `dist/aurix-x86_64.iso`.

Set `AURIX_BUILD_DIR` to move Buildroot's source and output directories.
Set `AURIX_ISO_OUTPUT` to choose another ISO output path.

## Boot and current limitations

Boot the ISO in a VM using a UEFI or BIOS-compatible x86_64 virtual machine.
The initial image is a console-first bring-up image. It verifies that AURIX can
boot with its own root filesystem, independently of Ubuntu's installed
userspace.

The graphical compositor, login/session manager, Rust service supervisor,
installer, networking configuration, firmware handling, and VGPU integration
are not yet wired into this image. The image must not be described as a
finished graphical desktop distribution until those components are integrated
and tested.

The next integration milestone is to cross-build/package AuriCompositor,
AuriSession, AuriServices, and the native applications for the Buildroot
userspace, then start the graphical session from AURIX init.
