//! GRUL — CLI principale (`grul`).

mod dispatch;
mod help_text;
mod info;

use clap::{Parser, Subcommand};
use dispatch::run_command;

#[derive(Parser)]
#[command(
    name = "grul",
    version,
    about = "GRUL — outils Debian pour dev, VMs et admin",
    long_about = "Couche légère sur Debian Stable : installer, mettre à jour, diagnostiquer.\n\
                  Bash, apt et systemd restent au cœur du système."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
pub enum ReleaseAction {
    /// Voir la version actuelle et la suivante proposée
    Check,
    /// Passer à la version Debian suivante (sources APT + full-upgrade)
    Upgrade,
}

#[derive(Subcommand)]
pub enum ProfileAction {
    /// Lister les profils disponibles
    List,
    /// Détail d'un profil
    Show { name: String },
    /// Profils appliqués sur cette machine
    Status,
    /// Retirer un profil appliqué
    Remove { name: String },
}

#[derive(Subcommand)]
pub enum HistoryAction {
    /// Voir l'entrée n° N
    Show { n: usize },
    /// Annuler l'entrée n° N (si une commande d'undo est connue)
    Undo { n: usize },
}

#[derive(Subcommand)]
pub enum ConfigAction {
    /// Exporter la configuration actuelle en YAML
    Export { file: String },
    /// Appliquer un fichier de configuration YAML
    Apply { file: String },
}

#[derive(Subcommand)]
enum Commands {
    /// Diagnostic système, score /100, recommandations
    Doctor {
        #[command(subcommand)]
        action: Option<DoctorAction>,
    },

    /// Mise à jour complète (refresh + upgrade + nettoyage)
    Update {
        #[arg(long, short = 'y')]
        yes: bool,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        preview: bool,
    },

    /// Alias de update — mise à niveau système
    Upgrade {
        #[arg(long, short = 'y')]
        yes: bool,
        #[arg(long)]
        dry_run: bool,
    },

    /// Versions de l/OS : check (version suivante) et upgrade (style Ubuntu)
    Release {
        #[command(subcommand)]
        action: Option<ReleaseAction>,
        #[arg(long, short = 'y')]
        yes: bool,
        #[arg(long)]
        dry_run: bool,
    },

    /// Installer un profil d'environnement (dev, dev-python, devops, server…)
    Setup {
        profile: String,
        #[arg(long, short = 'y')]
        yes: bool,
        #[arg(long)]
        dry_run: bool,
    },

    /// Gérer les profils appliqués (list, show, status, remove)
    Profile {
        #[command(subcommand)]
        action: Option<ProfileAction>,
    },

    /// Exporter / appliquer une configuration reproductible (YAML)
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },

    /// Optimisation automatique selon le matériel
    Optimize {
        #[arg(long, short = 'y')]
        yes: bool,
        #[arg(long)]
        dry_run: bool,
    },

    /// État global GRUL + mises à jour
    Status,

    /// Informations système et version GRUL
    Info,

    /// Rollback vers le dernier snapshot (Btrfs, si grul-snap actif)
    Rollback {
        #[arg(long)]
        dry_run: bool,
    },

    /// Outils machines virtuelles
    Vm {
        #[command(subcommand)]
        action: VmAction,
    },

    /// Réparation système (apt, grub, paquets cassés…)
    Repair {
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        vacuum_journal: bool,
    },

    /// Mesures performance (CPU, RAM, disque, réseau)
    Benchmark {
        #[arg(long)]
        json: bool,
        #[arg(long)]
        quick: bool,
    },

    /// Snapshots et sauvegarde
    Backup {
        #[arg(long)]
        dry_run: bool,
    },

    /// Restauration depuis snapshot
    Restore {
        #[arg(long)]
        last: bool,
        #[arg(long)]
        dry_run: bool,
    },

    /// Pilotes et guest agents
    Drivers {
        #[command(subcommand)]
        action: Option<DriversAction>,
    },

    /// État sécurité et mises à jour critiques
    Security,

    /// Journaux utiles au diagnostic
    Logs,

    /// Services systemd (état, profil GRUL)
    Services,

    /// Paquets et canaux GRUL
    Packages,

    /// Nettoyage (cache apt, journaux…)
    Clean {
        #[arg(long)]
        dry_run: bool,
    },

    /// Désinstallation propre de la couche GRUL
    Uninstall,

    /// Menu interactif GRUL Center
    Center,

    /// Installation interactive GRUL sur Debian (v0.2)
    Install,

    /// Historique des modifications GRUL (list / show N / undo N)
    History {
        #[command(subcommand)]
        action: Option<HistoryAction>,
    },

    /// Aide détaillée par commande
    Help {
        #[arg(value_name = "COMMANDE")]
        topic: Option<String>,
    },
}

#[derive(Subcommand)]
enum DriversAction {
    /// Installe les guest agents selon l'hyperviseur détecté
    Install {
        #[arg(long, short = 'y')]
        yes: bool,
    },
}

#[derive(Subcommand)]
enum DoctorAction {
    /// Check rapide
    Quick,
    /// Configuration de base pour une VM
    VmSetup {
        #[arg(long, short = 'y')]
        yes: bool,
    },
    /// Explique chaque alerte et applique les corrections sûres
    Fix {
        #[arg(long, short = 'y')]
        yes: bool,
    },
}

#[derive(Subcommand)]
enum VmAction {
    /// Détecte l'hyperviseur et le profil recommandé
    Detect,
    /// Optimise la VM (profil, guest agent, sécurité auto)
    Optimize {
        #[arg(long, short = 'y')]
        yes: bool,
    },
    /// Réglages hyperviseur (KVM, VMware, VirtualBox, Hyper-V)
    Tune {
        #[arg(long)]
        dry_run: bool,
    },
    /// Réduit l'empreinte disque dans la VM
    Compact {
        #[arg(long)]
        dry_run: bool,
    },
    /// Prépare un template golden pour clonage
    Clone {
        #[arg(long)]
        dry_run: bool,
    },
    /// Aide export image disque
    Export {
        #[arg(long)]
        dry_run: bool,
    },
    /// Nettoyage spécifique VM
    Clean {
        #[arg(long)]
        dry_run: bool,
    },
    /// Créer une VM prête à l'emploi sur l'hôte (KVM, VirtualBox, VMware)
    Create {
        name: String,
        #[arg(long, default_value = "dev")]
        profile: String,
        #[arg(long)]
        iso: Option<String>,
        #[arg(long)]
        ram: Option<u64>,
        #[arg(long)]
        disk: Option<u64>,
        #[arg(long, short = 'y')]
        yes: bool,
        #[arg(long)]
        dry_run: bool,
    },
    /// Lister les VM de l'hôte
    VmList,
    /// Démarrer une VM de l'hôte
    VmStart { name: String },
    /// Arrêter une VM de l'hôte
    VmStop { name: String },
    /// Supprimer une VM de l'hôte
    VmDelete { name: String },
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run_command(cli.command) {
        eprintln!("Erreur: {e}");
        eprintln!("Aide : grul help");
        std::process::exit(1);
    }
}
