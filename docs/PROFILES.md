# Profils d'environnement GRUL

Un profil = un **environnement complet reproductible** : paquets APT + services + notes.
Objectif : passer de « Debian fraîche » à « machine prête à travailler » en une commande.

## Utilisation

```bash
grul profile list                  # profils disponibles
grul profile show dev-python       # contenu d'un profil
sudo grul setup dev -y             # installer le profil « dev » sans confirmation
sudo grul setup dev --dry-run      # voir ce qui serait fait
grul profile status                # profils appliqués sur cette machine
sudo grul profile remove dev       # retirer proprement un profil
```

## Reproductibilité (export / apply)

```bash
grul config export ma-conf.yaml            # exporte la config actuelle
sudo grul config apply ma-conf.yaml        # recrée l'environnement sur une autre machine
```

## Profils embarqués

| Profil | Contenu |
|--------|---------|
| `dev` | Git, build-essential, éditeurs, Docker, Python de base |
| `dev-python` | Python + pipx, uv, pytest, ruff |
| `dev-web` | Node.js, npm, pnpm, Chromium |
| `dev-java` | JDK, Maven, Gradle |
| `devops` | Ansible, Terraform, Docker, kubectl, AWS CLI |
| `server` | SSH, UFW, fail2ban, monitoring léger |
| `minimal` | VM légère : sudo, curl, vim, htop |
| `desktop` | Bureau XFCE complet + Firefox + bureautique |

## Ajouter un profil

Déposer un fichier YAML dans `/etc/grul/profiles/<nom>.yaml` :

```yaml
name: mon-profil
description: "Ce que fait ce profil"
packages: [git, htop]
services:
  enable: [docker]
notes:
  - "Une note utile après l'installation."
```

Puis : `sudo grul setup mon-profil`.

## Implémentation

- Binaire : `tools/grul-profile` (crate `grul-profile`)
- Profils embarqués : `tools/grul-profile/profiles/*.yaml`
- État local : `/var/lib/grul/profiles/<nom>.json` (permet `remove` propre)
