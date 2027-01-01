#!/usr/bin/env bash
# flash.sh — flashe l'image Grulphone OS sur une carte SD / un appareil.
# Usage : sudo ./flash.sh grulphone-os.img /dev/sdX
set -euo pipefail
IMG="${1:?image manquante}"
DEV="${2:?périphérique manquant (ex. /dev/sdX)}"
echo "Flash de $IMG sur $DEV — TOUT LE CONTENU DE $DEV SERA ÉCRASÉ."
read -rp "Confirmer (oui) : " ok
[[ "$ok" = "oui" ]] || exit 1
dd if="$IMG" of="$DEV" bs=4M conv=fsync status=progress
sync
echo "Terminé. Retirez la carte et démarrez l'appareil."
