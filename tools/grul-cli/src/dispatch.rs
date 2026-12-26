//! Exécution des sous-commandes — délègue aux outils GRUL existants.

use crate::help_text;
use crate::info;
use crate::{Commands, ConfigAction, DoctorAction, DriversAction, HistoryAction, ProfileAction, ReleaseAction, VmAction};
use std::process::{Command, ExitStatus};

pub fn run_command(cmd: Commands) -> Result<(), String> {
    match cmd {
        Commands::Doctor { action } => match action {
            None => exec("grul-doctor", &[]),
            Some(DoctorAction::Quick) => exec("grul-doctor", &["quick"]),
            Some(DoctorAction::VmSetup { yes }) => {
                let mut args = vec!["vm-setup"];
                if yes {
                    args.push("--yes");
                }
                exec("grul-doctor", &args)
            }
            Some(DoctorAction::Fix { yes }) => {
                let mut args = vec!["fix"];
                if yes {
                    args.push("--yes");
                }
                exec_or_sudo("grul-doctor", &args)
            }
        },

        Commands::Update { yes, dry_run, preview } => {
            if preview {
                return exec("grul-update", &["preview"]);
            }
            run_full_update(yes, dry_run)
        }
        Commands::Upgrade { yes, dry_run } => {
            run_full_update(yes, dry_run)
        }

        Commands::Optimize { yes, dry_run } => {
            if dry_run {
                println!("[dry-run] grul-tune apply --auto");
                return Ok(());
            }
            let mut args = vec!["apply", "--auto"];
            if yes {
                args.push("--yes");
            }
            exec_or_sudo("grul-tune", &args)
        }

        Commands::History { action } => {
            let is_undo = matches!(action, Some(HistoryAction::Undo { .. }));
            let r = run_history(action);
            if is_undo {
                // undo peut nécessiter root : on avertit
                if r.is_err() {
                    eprintln!("Si l'annulation échoue pour cause de droits : relancez avec sudo.");
                }
            }
            r
        }

        Commands::Release { action, yes, dry_run } => {
            let (sub, sudo) = match action {
                None | Some(ReleaseAction::Check) => ("os-check", false),
                Some(ReleaseAction::Upgrade) => ("os-upgrade", true),
            };
            let mut args = vec![sub];
            if dry_run { args.push("--dry-run"); }
            if yes { args.push("--yes"); }
            if sudo { exec_or_sudo("grul-update", &args) } else { exec("grul-update", &args) }
        }

        Commands::Setup { profile, yes, dry_run } => {
            let mut args = vec!["apply", &profile];
            if yes { args.push("--yes"); }
            if dry_run { args.push("--dry-run"); }
            exec_or_sudo("grul-profile", &args)
        }

        Commands::Profile { action } => {
            let is_remove = matches!(action, Some(ProfileAction::Remove { .. }));
            let args: Vec<String> = match &action {
                None | Some(ProfileAction::List) => vec!["list".into()],
                Some(ProfileAction::Show { name }) => vec!["show".into(), name.clone()],
                Some(ProfileAction::Status) => vec!["status".into()],
                Some(ProfileAction::Remove { name }) => vec!["remove".into(), name.clone()],
            };
            let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
            if is_remove { exec_or_sudo("grul-profile", &refs) } else { exec("grul-profile", &refs) }
        }

        Commands::Config { action } => {
            match action {
                ConfigAction::Export { file } => exec("grul-profile", &["export", &file]),
                ConfigAction::Apply { file } => exec_or_sudo("grul-profile", &["apply-config", &file]),
            }
        }

        Commands::Status => {
            exec("grul-update", &["status"])?;
            println!();
            exec("grul-doctor", &["quick"])
        }

        Commands::Info => {
            info::print_info();
            Ok(())
        }

        Commands::Rollback { dry_run } => {
            let mut args = vec!["rollback", "--last"];
            if dry_run {
                args.push("--dry-run");
            }
            exec_or_sudo("grul-snap", &args)
        }

        Commands::Vm { action } => match action {
            VmAction::Detect => exec("grul-detect", &[]),
            VmAction::Optimize { yes } => {
                let mut args = vec!["vm-setup"];
                if yes {
                    args.push("--yes");
                }
                exec_or_sudo("grul-doctor", &args)
            }
            VmAction::Tune { dry_run } => {
                let mut args = vec!["vm-tune"];
                if dry_run {
                    args.push("--dry-run");
                }
                exec_or_sudo("grul-doctor", &args)
            }
            VmAction::Compact { dry_run } => {
                let mut args = vec!["vm-compact"];
                if dry_run {
                    args.push("--dry-run");
                }
                exec_or_sudo("grul-doctor", &args)
            }
            VmAction::Clone { dry_run } => {
                let mut args = vec!["vm-clone"];
                if dry_run {
                    args.push("--dry-run");
                }
                exec_or_sudo("grul-doctor", &args)
            }
            VmAction::Export { dry_run } => {
                let mut args = vec!["vm-export"];
                if dry_run {
                    args.push("--dry-run");
                }
                exec_or_sudo("grul-doctor", &args)
            }
            VmAction::Clean { dry_run } => {
                if dry_run {
                    println!("[dry-run] grul clean — apt clean, journal vacuum");
                }
                stub_impl("vm clean", &["apt-get", "clean"], dry_run)
            }
            VmAction::Create { name, profile, iso, ram, disk, yes, dry_run } => {
                let mut args: Vec<String> = vec!["create".into(), name.clone(), "--profile".into(), profile.clone()];
                if let Some(iso) = &iso { args.push("--iso".into()); args.push(iso.clone()); }
                if let Some(ram) = ram { args.push("--ram".into()); args.push(ram.to_string()); }
                if let Some(disk) = disk { args.push("--disk".into()); args.push(disk.to_string()); }
                if yes { args.push("--yes".into()); }
                if dry_run { args.push("--dry-run".into()); }
                let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
                exec_or_sudo("grul-vmhost", &refs)
            }
            VmAction::VmList => exec("grul-vmhost", &["list"]),
            VmAction::VmStart { name } => exec_or_sudo("grul-vmhost", &["start", &name]),
            VmAction::VmStop { name } => exec_or_sudo("grul-vmhost", &["stop", &name]),
            VmAction::VmDelete { name } => exec_or_sudo("grul-vmhost", &["delete", &name]),
        },

        Commands::Repair { dry_run, vacuum_journal } => {
            let mut args = vec!["repair"];
            if dry_run {
                args.push("--dry-run");
            }
            if vacuum_journal {
                args.push("--vacuum-journal");
            }
            exec_or_sudo("grul-doctor", &args)
        }

        Commands::Benchmark { json, quick } => {
            let mut args = Vec::new();
            if json {
                args.push("--json");
            }
            if quick {
                args.push("--quick");
            }
            exec("grul-benchmark", &args)
        }

        Commands::Backup { dry_run } => {
            let mut args = vec!["create", "--reason", "manual-backup"];
            if dry_run {
                args.push("--dry-run");
            }
            exec_or_sudo("grul-snap", &args)
        }

        Commands::Restore { last: _, dry_run } => {
            let mut args = vec!["rollback", "--last"];
            if dry_run {
                args.push("--dry-run");
            }
            exec_or_sudo("grul-snap", &args)
        }

        Commands::Drivers { action } => match action {
            None => {
                let vm = grul_common::vm::detect_vm();
                if vm.is_virtual {
                    println!("Hyperviseur : {}", vm.kind.label());
                    println!(
                        "Guest agent QEMU : {}",
                        if vm.qemu_guest_agent {
                            "actif"
                        } else {
                            "inactif"
                        }
                    );
                    println!();
                    println!("Installer : sudo grul drivers install");
                    println!("Optimiser : sudo grul vm optimize");
                } else {
                    println!("Bare metal — pilotes via apt/Debian.");
                    println!("GPU : installez mesa-vulkan-drivers ou pilote propriétaire si besoin.");
                }
                Ok(())
            }
            Some(DriversAction::Install { yes: _ }) => exec_or_sudo("grul-doctor", &["drivers", "install"]),
        }

        Commands::Security => exec("grul-doctor", &["security"]),

        Commands::Logs => {
            exec("journalctl", &["-p", "err", "-b", "--no-pager", "-n", "30"])
        }

        Commands::Services => {
            exec("grul-tune", &["status"])?;
            println!();
            exec("systemctl", &["--failed", "--no-pager"])
        }

        Commands::Packages => exec("grul-update", &["status"]),

        Commands::Clean { dry_run } => {
            if dry_run {
                println!("[dry-run] apt-get autoremove -y && apt-get clean");
                return Ok(());
            }
            exec_or_sudo("apt-get", &["autoremove", "-y"])?;
            exec_or_sudo("apt-get", &["clean"])
        }

        Commands::Uninstall => exec("grul-doctor", &["uninstall-guide"]),

        Commands::Center => exec("grul-center", &[]),

        Commands::Install => run_install_script(),

        Commands::Help { topic } => {
            help_text::print_help(topic.as_deref());
            Ok(())
        }
    }
}

fn run_install_script() -> Result<(), String> {
    const CANDIDATES: &[&str] = &[
        "/usr/share/grul/scripts/grul-install.sh",
        "/usr/local/share/grul/scripts/grul-install.sh",
    ];

    for path in CANDIDATES {
        if std::path::Path::new(path).is_file() {
            return exec_or_sudo("bash", &[path]);
        }
    }

    // Développement : script à côté du binaire compilé ou depuis le repo
    if let Ok(exe) = std::env::current_exe() {
        if let Some(bin_dir) = exe.parent() {
            if let Some(root) = bin_dir.parent() {
                let dev = root.join("share/grul/scripts/grul-install.sh");
                if dev.is_file() {
                    return exec_or_sudo("bash", &[dev.to_string_lossy().as_ref()]);
                }
            }
        }
    }

    Err("grul-install.sh introuvable — installez grul-core ou clonez le dépôt GRUL".into())
}

fn run_history(action: Option<HistoryAction>) -> Result<(), String> {
    let entries = grul_common::history::read_all();
    if entries.is_empty() {
        println!("Aucune modification journalisée pour l'instant.");
        return Ok(());
    }
    match action {
        None => {
            println!("Historique GRUL ({} entrée(s)) :", entries.len());
            for (i, e) in entries.iter().enumerate().rev().take(20) {
                println!("  {:>3}. [{}] {} — {}", entries.len() - i, e.ts, e.action, e.detail);
            }
            println!("\nDétail : grul history show <n>   Annuler : sudo grul history undo <n>");
            Ok(())
        }
        Some(HistoryAction::Show { n }) => {
            let idx = entries.len().checked_sub(n).ok_or("Numéro invalide.")?;
            let e = &entries[idx];
            println!("Entrée n°{n} — [{}] {}", e.ts, e.action);
            println!("  Détail : {}", e.detail);
            match &e.undo {
                Some(u) => println!("  Annulation possible : {u}"),
                None => println!("  Pas d'annulation automatique connue."),
            }
            Ok(())
        }
        Some(HistoryAction::Undo { n }) => {
            let idx = entries.len().checked_sub(n).ok_or("Numéro invalide.")?;
            let e = &entries[idx];
            match &e.undo {
                Some(u) => {
                    println!("Annulation de « {} » : {}", e.action, u);
                    let parts: Vec<&str> = u.split_whitespace().collect();
                    if parts.len() < 2 {
                        return Err("Commande d'annulation invalide.".into());
                    }
                    let status = std::process::Command::new(parts[0]).args(&parts[1..]).status().map_err(|e| e.to_string())?;
                    if status.success() {
                        grul_common::history::log("history-undo", &format!("undo de l'entrée #{n} ({})", e.action), None);
                        println!("✓ Annulation effectuée.");
                        Ok(())
                    } else {
                        Err("La commande d'annulation a échoué.".into())
                    }
                }
                None => Err(format!("L'entrée #{n} ({}) n'a pas d'annulation automatique connue.", e.action)),
            }
        }
    }
}

fn run_full_update(yes: bool, dry_run: bool) -> Result<(), String> {
    if dry_run {
        println!("[dry-run] grul update");
        println!("  → grul-update refresh");
        println!("  → grul-update upgrade");
        println!("  → apt-get autoremove && apt-get clean");
        return Ok(());
    }

    exec_or_sudo("grul-update", &["refresh"])?;

    let mut args = vec!["upgrade"];
    if yes {
        args.push("-y");
    }
    exec_or_sudo("grul-update", &args)?;

    let _ = exec_or_sudo("apt-get", &["autoremove", "-y"]);
    let _ = exec_or_sudo("apt-get", &["clean"]);

    println!();
    println!("✓ Mise à jour GRUL terminée.");
    Ok(())
}

fn exec(cmd: &str, args: &[&str]) -> Result<(), String> {
    let status = Command::new(cmd).args(args).status();
    map_status(cmd, status)
}

fn exec_or_sudo(cmd: &str, args: &[&str]) -> Result<(), String> {
    let status = Command::new(cmd).args(args).status();
    if map_status(cmd, status).is_err() {
        // Retry with sudo if permission denied pattern
        let mut sudo_args = vec![cmd];
        sudo_args.extend(args.iter().copied());
        let status = Command::new("sudo").args(&sudo_args).status();
        return map_status(&format!("sudo {cmd}"), status);
    }
    Ok(())
}

fn map_status(cmd: &str, status: Result<ExitStatus, std::io::Error>) -> Result<(), String> {
    match status {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("{cmd} a échoué (code {:?})", s.code())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err(format!("{cmd} introuvable — installez grul-core ou scripts/install-tools.sh"))
        }
        Err(e) => Err(format!("{cmd}: {e}")),
    }
}

fn stub(name: &str, version: &str, desc: &str) -> Result<(), String> {
    println!("{name} — prévu {version}");
    println!("  {desc}");
    println!("  Voir docs/CAHIER-DES-CHARGES.md et docs/ROADMAP.md");
    Ok(())
}

fn stub_impl(name: &str, extra: &[&str], dry_run: bool) -> Result<(), String> {
    if dry_run {
        println!("[dry-run] {name}");
        return Ok(());
    }
    for cmd in extra {
        let parts: Vec<_> = cmd.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        exec_or_sudo(parts[0], &parts[1..])?;
    }
    Ok(())
}
