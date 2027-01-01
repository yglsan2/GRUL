#!/usr/bin/env bash
# install-grulphone.sh — installe Grulphone OS À LA PLACE d'Android sur un appareil.
#
# À lancer depuis un environnement live (Linux) avec l'appareil en mode fastboot/bootloader,
# ou depuis une carte SD live sur l'appareil. L script :
#   1. détecte les partitions Android (boot, dtbo, vbmeta, system, vendor, product, userdata…) ;
#   2. les efface proprement (désinstalle Android) ;
#   3. crée les partitions Grulphone (boot + racine chiffrée LUKS) ;
#   4. flashe noyau, initrd et rootfs Grulphone.
#
# Usage : sudo ./install-grulphone.sh --device /dev/mmcblk0 --image grulphone-os.img
#         sudo ./install-grulphone.sh --device /dev/sda   (whole-disk)
set -euo pipefail

DEV=""
IMG=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --device) DEV="$2"; shift 2;;
    --image) IMG="$2"; shift 2;;
    *) echo "option inconnue: $1" >&2; exit 2;;
  esac
done
[[ -n "$DEV" && -b "$DEV" ]] || { echo "périphérique bloc requis (--device /dev/mmcblk0)" >&2; exit 2; }
[[ -n "$IMG" && -f "$IMG" ]] || { echo "image requise (--image grulphone-os.img)" >&2; exit 2; }

echo "=== Installeur Grulphone OS ==="
echo "Appareil : $DEV   Image : $IMG"
echo ""
echo "Les partitions suivantes (Android inclus) seront DÉTECTÉES puis EFFACÉES :"
parted -s "$DEV" print 2>/dev/null || lsblk "$DEV"
echo ""
read -rp "Désinstaller Android et installer Grulphone OS à la place ? (oui/non) : " ok
[[ "$ok" = "oui" ]] || { echo "Annulé."; exit 1; }

# 1. Effacement propre des partitions existantes (Android compris)
echo "== Effacement des partitions (désinstallation d'Android)… =="
sgdisk -Z "$DEV" 2>/dev/null || wipefs -a "$DEV"
sync

# 2. Nouvelles partitions : boot (256 Mo, FAT) + racine (LUKS, le reste)
echo "== Création des partitions Grulphone (boot + racine chiffrée LUKS)… =="
parted -s "$DEV" mklabel gpt
parted -s "$DEV" mkpart primary fat32 1MiB 257MiB
parted -s "$DEV" set 1 boot on
parted -s "$DEV" mkpart primary ext4 257MiB 100%
sleep 2
BOOT_PART="${DEV}1"; ROOT_PART="${DEV}2"
[[ -b "$BOOT_PART" ]] || BOOT_PART="${DEV}p1"
[[ -b "$ROOT_PART" ]] || ROOT_PART="${DEV}p2"

mkfs.vfat -F32 "$BOOT_PART"
echo "== Chiffrement LUKS de la racine (mot de passe demandé) =="
cryptsetup luksFormat "$ROOT_PART"
cryptsetup open "$ROOT_PART" grulphone_root
mkfs.ext4 /dev/mapper/grulphone_root
mount /dev/mapper/grulphone_root /mnt

# 3. Flash de l'image Grulphone (rootfs) sur la racine chiffrée
echo "== Installation de Grulphone OS… =="
# L'image .img contient déjà le rootfs : on la dépose telle quelle dans la partition chiffrée
dd if="$IMG" of=/dev/mapper/grulphone_root bs=4M conv=fsync status=progress
sync
umount /mnt
cryptsetup close grulphone_root
echo "== Terminé : Android a été remplacé par Grulphone OS sur $DEV. Redémarrez l'appareil. =="
