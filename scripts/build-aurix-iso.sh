#!/usr/bin/env bash
set -Eeuo pipefail

REPO_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="${AURIX_BUILD_DIR:-${REPO_ROOT}/.build/aurix-image}"
BUILDROOT_DIR="${BUILD_DIR}/buildroot"
OUTPUT_DIR="${BUILD_DIR}/output"
ISO_OUTPUT="${AURIX_ISO_OUTPUT:-${REPO_ROOT}/dist/aurix-x86_64.iso}"
BUILDROOT_REF="${AURIX_BUILDROOT_REF:-2025.02}"
MIN_FREE_KB="${AURIX_MIN_FREE_KB:-8388608}"

FREE_KB="$(df -Pk "$REPO_ROOT" | awk 'NR==2 {print $4}')"
if [[ -z "$FREE_KB" || "$FREE_KB" -lt "$MIN_FREE_KB" ]]; then
  printf 'Not enough free disk space: %s KiB available; need at least %s KiB.\n' \
    "${FREE_KB:-unknown}" "$MIN_FREE_KB" >&2
  printf 'Free space before building; existing output will not be deleted automatically.\n' >&2
  exit 1
fi

required_tools=(git make gcc g++ cpio rsync file perl python3 grub-mkrescue xorriso)
missing=()
for tool in "${required_tools[@]}"; do
  command -v "$tool" >/dev/null 2>&1 || missing+=("$tool")
done
if (("${#missing[@]}" > 0)); then
  printf 'Missing build tools: %s\n' "${missing[*]}" >&2
  printf 'See docs/BOOTABLE_IMAGE.md for the host dependency list.\n' >&2
  exit 1
fi

mkdir -p "$BUILD_DIR" "$(dirname -- "$ISO_OUTPUT")"
if [[ ! -d "$BUILDROOT_DIR/.git" ]]; then
  git clone --depth 1 --branch "$BUILDROOT_REF" \
    https://github.com/buildroot/buildroot.git "$BUILDROOT_DIR"
else
  printf 'Using existing Buildroot checkout: %s\n' "$BUILDROOT_DIR"
fi

make -C "$BUILDROOT_DIR" O="$OUTPUT_DIR" \
  BR2_EXTERNAL="$REPO_ROOT/os/buildroot" aurix_x86_64_defconfig
make -C "$BUILDROOT_DIR" O="$OUTPUT_DIR" \
  BR2_EXTERNAL="$REPO_ROOT/os/buildroot" olddefconfig

make_args=()
if [[ -n "${AURIX_BUILD_JOBS:-}" ]]; then
  make_args+=("-j${AURIX_BUILD_JOBS}")
fi
make -C "$BUILDROOT_DIR" O="$OUTPUT_DIR" \
  BR2_EXTERNAL="$REPO_ROOT/os/buildroot" "${make_args[@]}"

KERNEL="$OUTPUT_DIR/images/bzImage"
INITRAMFS="$OUTPUT_DIR/images/rootfs.cpio.gz"
for artifact in "$KERNEL" "$INITRAMFS"; do
  if [[ ! -s "$artifact" ]]; then
    printf 'Expected Buildroot artifact was not produced: %s\n' "$artifact" >&2
    exit 1
  fi
done

ISO_ROOT="$BUILD_DIR/iso-root"
rm -rf "$ISO_ROOT"
mkdir -p "$ISO_ROOT/boot/grub"
install -m 0644 "$KERNEL" "$ISO_ROOT/boot/bzImage"
install -m 0644 "$INITRAMFS" "$ISO_ROOT/boot/rootfs.cpio.gz"
cat > "$ISO_ROOT/boot/grub/grub.cfg" <<'GRUB'
set timeout=5
set default=0

menuentry "AURIX OS (minimal console image)" {
    linux /boot/bzImage console=tty0 console=ttyS0,115200
    initrd /boot/rootfs.cpio.gz
}
GRUB

grub-mkrescue -o "$ISO_OUTPUT" "$ISO_ROOT"
printf '\nAURIX ISO created: %s\n' "$ISO_OUTPUT"
