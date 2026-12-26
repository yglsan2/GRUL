//! grul-vmhost — crée des VM GRUL prêtes à l'emploi sur l'hôte.
//!
//! Hyperviseurs supportés : KVM/libvirt (virt-install), VirtualBox (VBoxManage),
//! VMware (vmrun). Le profil choisit la taille (RAM/CPU/disque) automatiquement.

use clap::{Parser, Subcommand};
use std::process::Command;

#[derive(Parser)]
#[command(name = "grul-vmhost", about = "Créer/gérer des VM GRUL sur l'hôte (KVM, VirtualBox, VMware)")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    /// Sans confirmation
    #[arg(long, short = 'y', global = true)]
    yes: bool,
    /// Simulation
    #[arg(long, global = true)]
    dry_run: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Hyperviseur hôte détecté + capacité
    Detect,
    /// Lister les VM GRUL existantes
    List,
    /// Créer une VM prête à l'emploi
    Create {
        /// Nom de la VM
        name: String,
        /// Profil : minimal, server, dev, dev-python, dev-web, dev-java, devops, desktop
        #[arg(long, default_value = "dev")]
        profile: String,
        /// ISO GRUL à monter (live ou install)
        #[arg(long)]
        iso: Option<String>,
        /// RAM en Mo (sinon selon profil)
        #[arg(long)]
        ram: Option<u64>,
        /// Disque en Go (sinon selon profil)
        #[arg(long)]
        disk: Option<u64>,
    },
    /// Démarrer une VM
    Start { name: String },
    /// Arrêter une VM
    Stop { name: String },
    /// Supprimer une VM
    Delete { name: String },
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Host {
    Kvm,      // virt-install / libvirt
    VirtualBox,
    Vmware,
    None,
}

impl Host {
    fn label(self) -> &'static str {
        match self {
            Host::Kvm => "KVM/libvirt (virt-install)",
            Host::VirtualBox => "VirtualBox (VBoxManage)",
            Host::Vmware => "VMware (vmrun)",
            Host::None => "aucun hyperviseur détecté",
        }
    }
}

fn detect_host() -> Host {
    if which("virt-install") {
        return Host::Kvm;
    }
    if which("VBoxManage") {
        return Host::VirtualBox;
    }
    if which("vmrun") {
        return Host::Vmware;
    }
    Host::None
}

fn which(cmd: &str) -> bool {
    Command::new("sh")
        .args(["-c", &format!("command -v {cmd}")])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Taille selon le profil (petite config → grosse config).
fn sizing(profile: &str, ram: Option<u64>, disk: Option<u64>) -> (u64, u64, u64) {
    let (def_ram, def_vcpu, def_disk) = match profile {
        "minimal" => (1024, 1, 8),
        "server" => (2048, 2, 20),
        "desktop" => (4096, 2, 30),
        _ => (4096, 4, 40), // dev, dev-*, devops
    };
    (ram.unwrap_or(def_ram), def_vcpu, disk.unwrap_or(def_disk))
}

fn run(cmd: &[&str], dry_run: bool) -> Result<(), String> {
    println!("  {}", cmd.join(" "));
    if dry_run {
        return Ok(());
    }
    let out = Command::new(&cmd[0])
        .args(&cmd[1..])
        .output()
        .map_err(|e| format!("{} introuvable : {e}", cmd[0]))?;
    if !out.status.success() {
        return Err(format!(
            "{} a échoué :\n{}",
            cmd.join(" "),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(())
}

fn main() {
    if let Err(e) = run_cli() {
        eprintln!("Erreur: {e}");
        std::process::exit(1);
    }
}

fn run_cli() -> Result<(), String> {
    let cli = Cli::parse();
    let dry = cli.dry_run;
    match cli.command {
        Commands::Detect => {
            let h = detect_host();
            println!("Hyperviseur hôte : {}", h.label());
            if h == Host::None {
                println!("Installez un hyperviseur : kvm (libvirt) recommandé, ou VirtualBox / VMware.");
            }
            Ok(())
        }
        Commands::List => {
            let h = detect_host();
            match h {
                Host::Kvm => run(&["virsh", "list", "--all"], dry),
                Host::VirtualBox => run(&["VBoxManage", "list", "vms"], dry),
                Host::Vmware => run(&["vmrun", "list"], dry),
                Host::None => Err("Aucun hyperviseur hôte détecté.".into()),
            }
        }
        Commands::Create { name, profile, iso, ram, disk } => {
            let h = detect_host();
            if h == Host::None {
                return Err("Aucun hyperviseur hôte (kvm/libvirt, VirtualBox ou VMware) détecté.".into());
            }
            let (ram_mb, vcpu, disk_gb) = sizing(&profile, ram, disk);
            let iso = iso.unwrap_or_else(|| "dist/iso/grul-desktop.iso".to_string());
            println!("Création VM « {name} » — profil {profile} : {ram_mb} Mo RAM, {vcpu} vCPU, {disk_gb} Go disque");
            println!("ISO : {iso}");
            if !cli.yes && !dry {
                print!("Confirmer ? [O/n] ");
                use std::io::{self, Write};
                io::stdout().flush().map_err(|e| e.to_string())?;
                let mut s = String::new();
                io::stdin().read_line(&mut s).map_err(|e| e.to_string())?;
                let a = s.trim().to_lowercase();
                if !(a.is_empty() || a == "o" || a == "oui" || a == "y") {
                    println!("Annulé.");
                    return Ok(());
                }
            }
            match h {
                Host::Kvm => {
                    run(&["virt-install",
                        "--name", &name,
                        "--memory", &ram_mb.to_string(),
                        "--vcpus", &vcpu.to_string(),
                        "--disk", &format!("size={disk_gb}"),
                        "--cdrom", &iso,
                        "--network", "network=default",
                        "--graphics", "spice",
                        "--os-variant", "debian12",
                        "--extra-args", "auto=true priority=critical preseed/file=/cdrom/preseed/grul-desktop.cfg console=ttyS0",
                        "--noautoconsole",
                    ], dry)?;
                }
                Host::VirtualBox => {
                    run(&["VBoxManage", "createvm", "--name", &name, "--ostype", "Debian_64", "--register"], dry)?;
                    run(&["VBoxManage", "modifyvm", &name, "--memory", &ram_mb.to_string(), "--cpus", &vcpu.to_string()], dry)?;
                    run(&["VBoxManage", "createmedium", "disk", "--filename", &format!("{name}.vdi"), "--size", &(disk_gb * 1024).to_string()], dry)?;
                    run(&["VBoxManage", "storagectl", &name, "--name", "SATA", "--add", "sata"], dry)?;
                    run(&["VBoxManage", "storageattach", &name, "--storagectl", "SATA", "--port", "0", "--device", "0", "--type", "hdd", "--medium", &format!("{name}.vdi")], dry)?;
                    run(&["VBoxManage", "storageattach", &name, "--storagectl", "SATA", "--port", "1", "--device", "0", "--type", "dvddrive", "--medium", &iso], dry)?;
                    run(&["VBoxManage", "startvm", &name, "--type", "gui"], dry)?;
                }
                Host::Vmware => {
                    let vmx = format!("{name}.vmx");
                    run(&["vmrun", "-T", "ws", "createVM", &vmx], dry)?;
                    let mem_kb = (ram_mb * 1024).to_string();
                    run(&["vmrun", "-T", "ws", "writeVariable", &vmx, "memsize", &mem_kb], dry)?;
                    run(&["vmrun", "-T", "ws", "writeVariable", &vmx, "cpuid.coresPerSocket", &vcpu.to_string()], dry)?;
                    run(&["vmrun", "-T", "ws", "start", &vmx, "gui"], dry)?;
                }
                Host::None => unreachable!(),
            }
            if !dry {
                println!("\n✓ VM « {name} » créée. Démarrez-la avec : grul vm start {name}");
                println!("  (profil {profile} sera appliqué au premier boot via grul-firstboot)");
            } else {
                println!("\n[dry-run] Aucune VM créée.");
            }
            Ok(())
        }
        Commands::Start { name } => match detect_host() {
            Host::Kvm => run(&["virsh", "start", &name], dry),
            Host::VirtualBox => run(&["VBoxManage", "startvm", &name, "--type", "gui"], dry),
            Host::Vmware => run(&["vmrun", "-T", "ws", "start", &format!("{name}.vmx"), "gui"], dry),
            Host::None => Err("Aucun hyperviseur détecté.".into()),
        },
        Commands::Stop { name } => match detect_host() {
            Host::Kvm => run(&["virsh", "shutdown", &name], dry),
            Host::VirtualBox => run(&["VBoxManage", "controlvm", &name, "acpipowerbutton"], dry),
            Host::Vmware => run(&["vmrun", "-T", "ws", "stop", &format!("{name}.vmx")], dry),
            Host::None => Err("Aucun hyperviseur détecté.".into()),
        },
        Commands::Delete { name } => match detect_host() {
            Host::Kvm => {
                run(&["virsh", "shutdown", &name], dry).ok();
                run(&["virsh", "undefine", &name, "--remove-all-storage"], dry)
            }
            Host::VirtualBox => run(&["VBoxManage", "unregistervm", &name, "--delete"], dry),
            Host::Vmware => run(&["vmrun", "-T", "ws", "deleteVM", &format!("{name}.vmx")], dry),
            Host::None => Err("Aucun hyperviseur détecté.".into()),
        },
    }
}
