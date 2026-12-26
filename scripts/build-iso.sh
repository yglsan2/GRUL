#!/usr/bin/env bash
# Squelette ISO GRUL v0.1 — à lancer sur une machine Debian de build.
# Prérequis : live-build OU debos (voir ci-dessous).
#
# Usage :
#   sudo bash scripts/build-iso.sh
#   GRUL_ISO_PROFILE=vm sudo bash scripts/build-iso.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${ROOT}/dist/iso"
PROFILE="${GRUL_ISO_PROFILE:-vm}"

echo "GRUL — build ISO (profil: ${PROFILE})"
echo "========================================"
echo ""

if ! command -v lb >/dev/null 2>&1 && ! command -v debos >/dev/null 2>&1; then
  echo "Aucun outil ISO détecté (live-build ou debos)."
  echo ""
  echo "Option A — live-build (Debian officiel) :"
  echo "  sudo apt install live-build"
  echo "  # Puis configurer config/iso/live-build/ (à venir)"
  echo ""
  echo "Option B — debos (recette YAML) :"
  echo "  sudo apt install debos"
  echo "  debos packaging/iso/grul-vm.yaml"
  echo ""
  echo "En attendant l'ISO : installez GRUL sur netinst Debian :"
  echo "  sudo bash scripts/vm-bootstrap.sh"
  echo "  sudo grul install"
  exit 1
fi

mkdir -p "$OUT"

if command -v debos >/dev/null 2>&1 && [[ -f "$ROOT/packaging/iso/grul-vm.yaml" ]]; then
  echo "==> debos packaging/iso/grul-vm.yaml"
  debos "$ROOT/packaging/iso/grul-vm.yaml"
  echo "OK — voir dist/iso/"
  exit 0
fi

echo "live-build : configuration packaging/iso/live-build/ requise (v0.1 en cours)."
echo "Sortie prévue : ${OUT}/grul-${PROFILE}-*.iso"
exit 1
