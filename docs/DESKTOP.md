# GRUL Desktop — ISO bootable (VM)

GRUL Desktop est un **vrai système bootable** : une ISO hybride (BIOS + UEFI) basée sur
**Debian Stable (bookworm)**, avec un bureau **XFCE** complet, la couche GRUL embarquée
(CLI `grul`, firstboot, dépôt APT local) et les **guest agents** pour VirtualBox, VMware
et KVM/QEMU.

Même fonctionnement et même UX que Debian — `apt`, `systemctl`, `sudo` inchangés —
mais rapide à démarrer (live) et à installer (preseed automatique).

## Construire l'ISO (sur Debian / WSL)

```bash
sudo apt install live-build xorriso debootstrap
cd tools && cargo build --release && cd ..
bash scripts/build-debs.sh                       # paquets GRUL (.deb)
sudo bash packaging/iso/build-desktop-iso.sh     # -> dist/iso/grul-desktop.iso
```

## Démarrer en live (VM)

```bash
# KVM/QEMU
qemu-system-x86_64 -m 2048 -enable-kvm -cdrom dist/iso/grul-desktop.iso
# VirtualBox / VMware : créer une VM, monter l'ISO, démarrer
```

Au boot : autologin sur le bureau XFCE (utilisateur `grul` / mot de passe `grul`).
Ouvrez un terminal : `grul doctor`, `sudo grul update`, `grul center`.

## Installer sur disque (VM) — zéro question

Démarrer l'ISO avec :

```
auto=true priority=critical preseed/file=/cdrom/preseed/grul-desktop.cfg
```

→ partitionnement automatique (disque entier, ext4), compte `grul` créé, SSH actif,
paquets bureau + guest agents installés, GRUB installé. Sans aucune interaction.

## Contenu de l'ISO

- Bureau XFCE complet + lightdm, Firefox ESR, Thunderbird, VLC, Thunar…
- Guest agents : `virtualbox-guest-utils`, `open-vm-tools`, `qemu-guest-agent`, `spice-vdagent`
- Couche GRUL : `grul-core`, `grul-cli`, `grul-desktop` via dépôt APT local embarqué
  (`/opt/grul/repo`), service `grul-firstboot` activé
- Preseed : `packaging/iso/preseed/grul-desktop.cfg`
- Paquets : `packaging/iso/live-build/config/package-lists/grul-desktop.list.chroot`
- Hook chroot : `packaging/iso/live-build/config/hooks/live/0200-grul-desktop.hook.chroot`

## Sécurité par défaut

- root désactivé (sudo), mot de passe faible accepté uniquement en live/preseed VM,
  SSH root interdit, pare-feu : politique par défaut Debian + `grul doctor` vérifie.
