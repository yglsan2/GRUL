#!/usr/bin/env bash
# build-image.sh — construit une image Grulphone OS bootable (Debian arm64, façon Mobian,
# mais minimal : debootstrap + notre shell, pas de pile GNOME complète).
#
# Usage : sudo ./build-image.sh [--profile minimal|phosh] [--encrypt] [--output grulphone.img]
# Cible de test : QEMU aarch64. Appareils réels : PinePhone/PinePhone Pro, Librem 5, Pixel (mainline).
set -euo pipefail

PROFILE="${PROFILE:-minimal}"
ENCRYPT=0
OUTPUT="grulphone-os.img"
ARCH="arm64"
SUITE="trixie"
MIRROR="https://deb.debian.org/debian"
ROOTFS="/tmp/grulphone-rootfs"
SIZE_MB="${SIZE_MB:-4096}"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --profile) PROFILE="$2"; shift 2;;
    --encrypt) ENCRYPT=1; shift;;
    --output) OUTPUT="$2"; shift 2;;
    *) echo "option inconnue: $1" >&2; exit 2;;
  esac
done

echo "== Grulphone OS image builder (profil=$PROFILE, chiffrement=$ENCRYPT) =="

# 1. Rootfs Debian minimal via debootstrap (même base que Mobian)
if [[ ! -d "$ROOTFS" ]]; then
  debootstrap --arch="$ARCH" --variant=minbase "$SUITE" "$ROOTFS" "$MIRROR"
fi

# 2. Paquets système : Wayland léger + outils de base (profil minimal = cage, kiosk Wayland)
chroot "$ROOTFS" /bin/bash -c "
  export DEBIAN_FRONTEND=noninteractive
  apt-get update
  apt-get install -y --no-install-recommends \
    systemd systemd-sysv dbus sudo ca-certificates \
    linux-image-arm64 \
    wayland-protocols cage seatd \
    network-manager wpasupplicant \
    nftables apparmor apparmor-utils \
    openssh-server \
    alsa-utils pipewire wireplumber \
    fonts-dejavu-core locales \
    cryptsetup lvm2 \
    debootstrap parted dosfstools
  if [ '$PROFILE' = 'phosh' ]; then
    apt-get install -y --no-install-recommends phosh phoc squeekboard
  fi
  apt-get clean
"

# 3. Nos composants Grulphone (deb construits dans os/packages, copiés dans le chroot)
mkdir -p "$ROOTFS/opt/grulphone"
cp -r ../packages/grulcore-daemon "$ROOTFS/opt/grulphone/" 2>/dev/null || true
cp -r ../packages/grulphone-doctor "$ROOTFS/opt/grulphone/" 2>/dev/null || true
cp -r ../../app/build/linux/arm64/release/bundle "$ROOTFS/opt/grulphone/shell" 2>/dev/null || true

# 4. Services systemd : cœur Rust + orchestration Go + shell plein écran
mkdir -p "$ROOTFS/etc/systemd/system"
cp ../packages/grulcore-daemon/grulcore.service "$ROOTFS/etc/systemd/system/"
cp ../packages/grulphone-doctor/grulphone-doctor.service "$ROOTFS/etc/systemd/system/"
cat > "$ROOTFS/etc/systemd/system/grulphone-shell.service" << 'EOF'
[Unit]
Description=Grulphone Shell (lanceur plein écran, wayland cage)
After=systemd-user-sessions.service

[Service]
Type=simple
ExecStart=/usr/bin/cage /opt/grulphone/shell/grulphone_shell
Restart=always

[Install]
WantedBy=graphical.target
EOF

# 5. Hardening : pare-feu nftables de base + profils AppArmor + locale FR
cp ../image/nftables.conf "$ROOTFS/etc/nftables.conf"
chroot "$ROOTFS" systemctl enable nftables grulcore grulphone-doctor grulphone-shell
chroot "$ROOTFS" /bin/bash -c "echo 'fr_FR.UTF-8 UTF-8' > /etc/locale.gen && locale-gen fr_FR.UTF-8"
chroot "$ROOTFS" /bin/bash -c "useradd -m -s /bin/bash grul && echo 'grul:grul' | chpasswd && usermod -aG sudo,video,audio,input,seat grul"

# 6. Image disque bootable (ext4, éventuellement chiffrée LUKS)
IMG="/tmp/grulphone.img"
dd if=/dev/zero of="$IMG" bs=1M count="$SIZE_MB" status=none
if [[ "$ENCRYPT" = "1" ]]; then
  echo "== Chiffrement LUKS (mot de passe demandé) =="
  cryptsetup luksFormat "$IMG"
  cryptsetup open "$IMG" grulphone_root
  mkfs.ext4 /dev/mapper/grulphone_root
  mount /dev/mapper/grulphone_root /mnt
  rsync -aHAX "$ROOTFS/" /mnt/
  umount /mnt && cryptsetup close grulphone_root
else
  mkfs.ext4 -F "$IMG"
  mount "$IMG" /mnt -o loop
  rsync -aHAX "$ROOTFS/" /mnt/
  umount /mnt
fi
mv "$IMG" "$OUTPUT"
echo "== Image prête : $OUTPUT =="
