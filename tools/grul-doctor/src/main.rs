mod drivers;
mod explain;
mod fix;
mod hypervisor_tune;
mod repair;
mod report;
mod security;
mod vm_setup;
mod vm_tools;

use clap::{Parser, Subcommand};
use drivers::{run_install, DriverInstallOptions};
use fix::run_fix;
use hypervisor_tune::{run_hypervisor_tune, HypervisorTuneOptions};
use repair::{run_repair, RepairOptions};
use report::{print_report, report_json, run_full_report, run_quick_report};
use security::{print_security_report, run_security_report};
use vm_setup::{run_vm_setup, VmSetupOptions};
use vm_tools::{run_clone_prep, run_compact, run_export, VmToolOptions};

#[derive(Parser)]
#[command(
    name = "grul-doctor",
    version,
    about = "Diagnostics GRUL — santé, setup VM, guide désinstallation"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    #[arg(long, global = true)]
    dry_run: bool,

    /// Sortie JSON (supervision / integration pro)
    #[arg(long, global = true)]
    json: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Rapport complet (défaut)
    Full,

    /// Vérification rapide
    Quick,

    /// Configure une VM (profil, guest agent, sécurité auto)
    VmSetup {
        #[arg(long, short = 'y')]
        yes: bool,
    },

    /// Réglages spécifiques hyperviseur (KVM, VMware, VirtualBox, Hyper-V)
    VmTune,

    /// Réduit l'empreinte disque dans la VM
    VmCompact,

    /// Prépare un template golden (cloud-init, logs, machine-id)
    VmClone,

    /// Aide export disque (qemu-img / hyperviseur)
    VmExport,

    /// Affiche comment désinstaller GRUL proprement
    UninstallGuide,

    /// Guest agents / pilotes hyperviseur
    Drivers {
        #[command(subcommand)]
        action: Option<DriversAction>,
    },

    /// Réparation apt, dpkg, services, grub
    Repair {
        #[arg(long)]
        vacuum_journal: bool,
    },

    /// État sécurité et mises à jour critiques
    Security,

    /// Explique chaque alerte et applique les corrections sûres
    Fix {
        #[arg(long, short = 'y')]
        yes: bool,
    },
}

#[derive(Subcommand)]
enum DriversAction {
    /// Installe les guest tools pour l'hyperviseur détecté
    Install,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Erreur: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    let tool_opts = VmToolOptions {
        dry_run: cli.dry_run,
    };

    match cli.command {
        None | Some(Commands::Full) => {
            let report = run_full_report();
            if cli.json {
                println!("{}", report_json(&report));
            } else {
                print_report(&report);
                print_footer();
            }
        }
        Some(Commands::Quick) => {
            print_report(&run_quick_report());
        }
        Some(Commands::VmSetup { yes: _ }) => {
            let opts = VmSetupOptions {
                dry_run: cli.dry_run,
                yes: true,
            };
            println!("GRUL VM Setup");
            println!("=============\n");
            for line in run_vm_setup(&opts)? {
                println!("  • {line}");
            }
        }
        Some(Commands::VmTune) => {
            print_vm_tool_header("tune");
            for line in run_hypervisor_tune(&HypervisorTuneOptions {
                dry_run: cli.dry_run,
            })? {
                println!("  • {line}");
            }
        }
        Some(Commands::VmCompact) => {
            print_vm_tool_header("compact");
            for line in run_compact(&tool_opts)? {
                println!("  • {line}");
            }
        }
        Some(Commands::VmClone) => {
            print_vm_tool_header("clone");
            for line in run_clone_prep(&tool_opts)? {
                println!("  • {line}");
            }
        }
        Some(Commands::VmExport) => {
            print_vm_tool_header("export");
            for line in run_export(&tool_opts)? {
                println!("  • {line}");
            }
        }
        Some(Commands::UninstallGuide) => {
            print_uninstall_guide();
        }
        Some(Commands::Drivers { action }) => match action {
            None | Some(DriversAction::Install) => {
                for line in run_install(&DriverInstallOptions {
                    dry_run: cli.dry_run,
                })? {
                    println!("  • {line}");
                }
            }
        },
        Some(Commands::Repair { vacuum_journal }) => {
            for line in run_repair(&RepairOptions {
                dry_run: cli.dry_run,
                vacuum_journal,
            })? {
                println!("  • {line}");
            }
        }
        Some(Commands::Fix { yes }) => {
            let report = run_full_report();
            print_report(&report);
            println!();
            run_fix(&report, yes, cli.dry_run)?;
        }

        Some(Commands::Security) => {
            print_security_report(&run_security_report());
        }
    }

    Ok(())
}

fn print_vm_tool_header(kind: &str) {
    println!("GRUL VM — {kind}");
    println!("{}\n", "=".repeat(12 + kind.len()));
}

fn print_footer() {
    let vm = grul_common::vm::detect_vm();
    println!();
    if vm.is_virtual {
        println!("Commandes VM utiles :");
        println!("  sudo grul vm optimize");
        println!("  sudo grul vm tune");
        println!("  sudo grul vm compact");
        println!("  sudo grul update -y");
    } else {
        println!("Prochaines étapes :");
        println!("  sudo grul optimize");
        println!("  grul status");
    }
}

fn print_uninstall_guide() {
    println!("GRUL — guide de désinstallation");
    println!("================================");
    println!();
    println!("GRUL ne modifie pas Debian en profondeur. Désinstallation en 3 étapes :");
    println!();
    println!("  1. Annuler le tuning :");
    println!("       sudo grul-tune reset");
    println!();
    println!("  2. Désinstaller les paquets (si installés via .deb) :");
    println!("       sudo apt remove grul-core grul-cli grul-detect grul-tune grul-update grul-doctor grul-benchmark grul-snap");
    println!();
    println!("  3. Script complet (binaires + config) :");
    println!("       sudo bash /usr/share/grul/scripts/uninstall-grul.sh");
    println!("     ou depuis le repo :");
    println!("       sudo bash scripts/uninstall-grul.sh");
    println!();
    println!("Le script conserve une sauvegarde dans /var/lib/grul/backup/ avant suppression.");
    println!("Debian reste intact — seule la couche GRUL est retirée.");
}
