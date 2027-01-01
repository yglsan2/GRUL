# Grulphone OS — un vrai système bootable (pas une app Android)

Grulphone OS est une **image Linux bootable pour téléphone**, construite comme
Mobian (debootstrap Debian) mais **minimale et rapide** : pas de pile GNOME,
un shell Flutter plein écran sous **cage** (Wayland kiosk), un cœur **Rust**
en service systemd et l'orchestration **Go**.

## Chaîne de boot

```
Bootloader (déverrouillé) → noyau Linux mainline → systemd → cage (Wayland)
  → grulphone-shell (Flutter, plein écran, lib/shell_main.dart)
  → grulcore-daemon (Rust, socket /run/grulcore.sock)
  → grulphone-doctor (Go, diagnostic façon `grul doctor`)
```

## Profils d'image

| Profil | Contenu | Usage |
|---|---|---|
| `minimal` (défaut) | cage + shell Grulphone + outils système | Rapide, léger, kiosk téléphone |
| `phosh` | + Phosh/phoc/squeekboard (stack Mobian) | Expérience Mobian complète |

## Installation sur appareil (remplace Android)

⚠️ **Une app Android ne peut pas désinstaller Android** : la partition `system`
est protégée et le bootloader verrouillé bloque le flash. Le remplacement se fait
**depuis un PC (fastboot) ou un Linux live** :

```bash
# Depuis un PC, téléphone en mode bootloader :
fastboot flash grulphone grulphone-os.img

# Ou depuis un Linux live sur l'appareil (efface Android proprement) :
sudo os/image/install-grulphone.sh --device /dev/mmcblk0 --image grulphone-os.img
```

L'app Android Grulphone contient une page guide « Installer Grulphone OS à la
place d'Android » avec la checklist pré-vol (sauvegarde, batterie > 50 %,
bootloader déverrouillé).

## Build de l'image

```bash
sudo os/image/build-image.sh --profile minimal --encrypt --output grulphone-os.img
```

Cibles : test d'abord sous **QEMU aarch64**, puis appareils mainline
(PinePhone / PinePhone Pro, Librem 5, Pixel avec noyau mainline).

## Sécurité (voir ../SECURITY.md)

- Chiffrement disque complet **LUKS** (`--encrypt`) ;
- pare-feu **nftables** (profil par défaut restrictif) ;
- **AppArmor** ;
- cœur Rust : hasard `OsRng`, SHA-256, audit — hors de tout runtime lourd.

Honnêteté : sans noyau durci GrapheneOS et sans verified boot custom, on ne
 prétend pas égaler GrapheneOS ; on vise le meilleur rapport sécurité/légèreté
 sur noyau mainline.
