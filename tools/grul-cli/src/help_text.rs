//! Aide contextualisée — grul help [commande]

pub fn print_help(topic: Option<&str>) {
    match topic {
        None => print_general(),
        Some("doctor") => print_doctor(),
        Some("update") | Some("upgrade") => print_update(),
        Some("release") => print_release(),
        Some("setup") | Some("profile") | Some("config") => print_profile(),
        Some("optimize") => print_optimize(),
        Some("vm") => print_vm(),
        Some("rollback") | Some("backup") | Some("restore") => print_snap(),
        Some("repair") => print_repair(),
        Some("benchmark") => print_benchmark(),
        Some(other) => {
            println!("Commande « {other} » — voir docs/CLI.md");
            print_general();
        }
    }
}

fn print_general() {
    println!(
        r#"GRUL — aide

Commandes courantes :

  grul doctor          Diagnostic et score santé
  grul update          Mise à jour complète (souvent le plus simple)
  grul release         Versions de l'OS : check / upgrade (style Ubuntu)
  sudo grul setup dev  Installer un profil d'environnement (dev, devops, server…)
  grul profile list    Profils disponibles / appliqués / supprimer
  grul config export f.yaml   Exporter la config (reproductible)
  sudo grul config apply f.yaml  Appliquer une config exportée
  grul optimize        Tuning selon le profil détecté
  grul status          État mises à jour + santé
  grul info            Version et profil
  grul vm detect       Détection hyperviseur
  sudo grul vm optimize  Setup VM de base
  sudo grul vm tune      Réglages selon hyperviseur
  grul vm compact      Alléger disque (apt, journaux, fstrim)
  grul vm clone        Préparer template golden
  grul vm export       Aide export qcow2
  sudo grul vm create ma-vm --profile dev   Créer une VM prête (KVM/VBox/VMware)
  grul vm list         Lister les VM de l'hôte
  grul benchmark       Mesures CPU, RAM, disque, réseau
  grul rollback        Restaurer snapshot (Btrfs)
  grul repair          Réparer apt/paquets
  grul drivers         Guest agents / pilotes VM
  grul install         Installateur interactif
  grul center          Menu GRUL Center
  grul clean           Nettoyage apt
  grul uninstall       Retirer la couche GRUL

  grul help <cmd>      Aide détaillée

GRUL n remplace pas apt ni systemd — il les regroupe.
Docs : docs/commands/README.md
"#
    );
}

fn print_doctor() {
    println!(
        r#"grul doctor — diagnostic système

  grul doctor              Rapport complet + score
  grul doctor quick        Vérification rapide
  grul doctor vm-setup     Configuration VM (sudo)
  sudo grul doctor fix     Explique chaque alerte et corrige (sûr, confirmé)

Analyse : disque, RAM, profil, mises à jour, guest agent, timer sécurité.
"#
    );
}

fn print_profile() {
    println!(
        r#"grul setup / profile / config — environnements reproductibles

  grul profile list                 Profils disponibles
  grul profile show dev-python      Détail d'un profil
  sudo grul setup dev -y            Installer un profil (sans confirmation)
  sudo grul setup dev --dry-run     Simulation
  grul profile status               Profils appliqués sur cette machine
  sudo grul profile remove dev      Retirer un profil (paquets + services)
  grul config export ma-conf.yaml   Exporter la config actuelle
  sudo grul config apply ma-conf.yaml  Recréer l'environnement ailleurs

Profils embarqués : dev, dev-python, dev-web, dev-java, devops, server, minimal, desktop.
Un profil = paquets APT + services + notes. L'état est enregistré dans
/var/lib/grul/profiles/ pour permettre un retrait propre.
"#
    );
}

fn print_release() {
    println!(
        r#"grul release — versions du système (style Ubuntu)

  grul release              Voir la version actuelle + la suivante proposée
  grul release check        Idem (grul-update os-check)
  sudo grul release upgrade  Monter à la version Debian suivante
  sudo grul release upgrade --dry-run   Simulation

Passage bookworm → trixie → forky : réécrit les sources APT,
apt update + full-upgrade + autoremove, puis redémarrage conseillé.
"#
    );
}

fn print_update() {
    println!(
        r#"grul update — mise à jour en une commande

  grul update              Interactive
  grul update -y           Sans confirmation
  grul update --dry-run    Simulation
  grul update --preview    Voir ce qui sera modifié (paquets, espace, services)

Équivalent : refresh + upgrade + autoremove + clean (via grul-update + apt).
Canaux : Core (Stable) + Current (opt-in) — voir /etc/grul/channel.toml
"#
    );
}

fn print_optimize() {
    println!(
        r#"grul optimize — tuning automatique

  sudo grul optimize         Applique le profil suggéré (grul-detect → grul-tune)
  sudo grul optimize -y      Sans confirmation

Profils : vm-minimal, desktop-balanced, dev-performance, server-minimal, gaming-latency
Chaque réglage est réversible : sudo grul-tune reset
"#
    );
}

fn print_vm() {
    println!(
        r#"grul vm — machines virtuelles

  grul vm detect           Hyperviseur + profil suggéré
  sudo grul vm optimize    Profil vm-minimal + guest agent + sécurité auto
  sudo grul vm tune        Réglages KVM / VMware / VirtualBox / Hyper-V
  sudo grul vm compact     Nettoyage disque dans la VM
  sudo grul vm clone       Template pour clonage (cloud-init, machine-id)
  grul vm export           Instructions export disque
  grul vm clean            Nettoyage (apt clean)

Guide : docs/VM.md
"#
    );
}

fn print_snap() {
    println!(
        r#"Snapshots (optionnel — paquet grul-snap, Btrfs)

  sudo grul backup         Créer un snapshot
  sudo grul rollback       Revenir au dernier snapshot (+ reboot)
  sudo grul restore --last Idem rollback

Désactivé par défaut sur VMs (canal Core only). Activer : grul-snap enable
"#
    );
}

fn print_benchmark() {
    println!(
        r#"grul benchmark — mesures performance

  grul benchmark           Mesures complètes (~1 s)
  grul benchmark --quick   Version courte
  grul benchmark --json    Sortie JSON (scripts)

Mesure : CPU (score relatif), RAM, disque /tmp, ping, temps de boot systemd.
"#
    );
}

fn print_repair() {
    println!(
        r#"grul repair — réparation système

  sudo grul repair              dpkg + apt -f + apt check + grub + reset-failed
  sudo grul repair --vacuum-journal
  sudo grul repair --dry-run

Prévu : permissions fichiers
"#
    );
}
