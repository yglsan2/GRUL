#!/usr/bin/env bash
# build-desktop-iso.sh — construit l'ISO GRUL Desktop (live bootable + installable)
# Cible : VM (VirtualBox / VMware / KVM-QEMU). Base : Debian Stable (bookworm).
#
# Prérequis (sur une Debian/WSL) :
#   sudo apt install live-build xorriso debootstrap
#   cargo build --release dans tools/ + bash scripts/build-debs.sh (paquets GRUL)
#
# Usage :
#   sudo GRUL_REPO=$PWD bash packaging/iso/build-desktop-iso.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
export GRUL_REPO="${GRUL_REPO:-$ROOT}"
LB_DIR="$ROOT/dist/live-build-desktop"
OUT="$ROOT/dist/iso"

command -v lb >/dev/null || { echo "live-build absent : sudo apt install live-build"; exit 1; }
mkdir -p "$LB_DIR" "$OUT"

cd "$LB_DIR"
rm -rf config
cp -r "$ROOT/packaging/iso/live-build/config" config

# Si les .deb GRUL sont prêts, les embarquer pour le hook chroot
if [[ -d "$ROOT/dist/debs" ]]; then
  mkdir -p /build/grul
  cp -r "$ROOT"/scripts /build/grul/ 2>/dev/null || true
  mkdir -p /build/grul/dist
  cp -r "$ROOT/dist/debs" /build/grul/dist/
fi

echo "==> lb config (Debian bookworm, amd64, ISO hybrid BIOS+UEFI, bureau XFCE)"
lb config noauto \
  --architectures amd64 \
  --distribution bookworm \
  --archive-areas "main" \
  --bootloader syslinux \
  --memtest none \
  --binary-images iso-hybrid \
  --bootappend-live "boot=live components quiet" \
  --include="$ROOT/packaging/iso/preseed/grul-desktop.cfg"

echo "==> lb build"
lb build

ISO=$(find . -maxdepth 2 -name 'live-image-*.hybrid.iso' | head -1)
[[ -n "$ISO" ]] || { echo "ISO non trouvée"; exit 1; }
cp "$ISO" "$OUT/grul-desktop.iso"
echo "OK — $OUT/grul-desktop.iso"
echo "Boot VM :   qemu-system-x86_64 -m 2048 -cdrom $OUT/grul-desktop.iso"
echo "Install :  boot avec auto=true priority=critical preseed/file=/cdrom/preseed/grul-desktop.cfg"
