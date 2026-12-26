#!/usr/bin/env bash
# Build ISO / image GRUL
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$ROOT/dist/iso"

if command -v debos >/dev/null 2>&1; then
  echo "==> debos image VM"
  debos "$ROOT/packaging/iso/grul-vm.yaml"
  if command -v qemu-img >/dev/null 2>&1; then
    qemu-img convert -f raw -O qcow2 "$ROOT/dist/iso/grul-vm.img" "$ROOT/dist/iso/grul-vm.qcow2" 2>/dev/null || true
    echo "QCOW2 : dist/iso/grul-vm.qcow2"
  fi
  exit 0
fi

if command -v lb >/dev/null 2>&1; then
  bash "$ROOT/packaging/iso/build-live-iso.sh"
  exit 0
fi

bash "$ROOT/scripts/build-iso.sh" 2>/dev/null || {
  echo "Installez debos ou live-build — voir packaging/iso/"
  exit 1
}
