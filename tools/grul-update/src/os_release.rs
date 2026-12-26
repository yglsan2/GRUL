//! Montée de version de l'OS — équivalent léger de `do-release-upgrade` (style Ubuntu).
//!
//! Détecte la version Debian installée (/etc/os-release), propose la suivante,
//! réécrit les sources APT vers le nouveau nom de version, puis apt full-upgrade.

use std::fs;
use std::path::Path;
use std::process::Command;

/// Nom de version suivant (Debian) : bullseye → bookworm → trixie → forky.
fn next_codename(current: &str) -> Option<&'static str> {
    match current {
        "bullseye" => Some("bookworm"),
        "bookworm" => Some("trixie"),
        "trixie" => Some("forky"),
        _ => None,
    }
}

pub fn current_os() -> (String, String) {
    let content = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let get = |key: &str| -> String {
        content
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{key}=")))
            .map(|v| v.trim_matches('"').to_string())
            .unwrap_or_default()
    };
    (
        get("VERSION_CODENAME"),
        get("PRETTY_NAME"),
    )
}

fn sources_files() -> Vec<std::path::PathBuf> {
    let mut files = vec![std::path::PathBuf::from("/etc/apt/sources.list")];
    if let Ok(rd) = fs::read_dir("/etc/apt/sources.list.d") {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().map(|x| x == "list").unwrap_or(false) {
                files.push(p);
            }
        }
    }
    files
}

fn rewrite_sources(from: &str, to: &str, dry_run: bool) -> Result<usize, String> {
    let mut changed = 0;
    for f in sources_files() {
        if !f.exists() {
            continue;
        }
        let content = fs::read_to_string(&f).map_err(|e| e.to_string())?;
        if !content.contains(from) {
            continue;
        }
        let new = content.replace(from, to);
        changed += 1;
        println!("  {} : {} → {}", f.display(), from, to);
        if !dry_run {
            fs::write(&f, new).map_err(|e| e.to_string())?;
        }
    }
    Ok(changed)
}

fn apt(args: &[&str], dry_run: bool) -> Result<(), String> {
    println!("  apt-get {}", args.join(" "));
    if dry_run {
        return Ok(());
    }
    let out = Command::new("apt-get")
        .args(args)
        .env("DEBIAN_FRONTEND", "noninteractive")
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "apt-get {} a échoué :\n{}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(())
}

/// `grul-update os-check` — affiche la version OS et la suivante proposée.
pub fn run_os_check() -> Result<(), String> {
    let (codename, pretty) = current_os();
    println!("GRUL — version du système");
    println!("==========================");
    println!("Système   : {pretty}");
    println!("Codename  : {codename}");
    match next_codename(&codename) {
        Some(next) => {
            println!();
            println!("⬆ Version suivante disponible : Debian {next}");
            println!("  Passage de version : sudo grul-update os-upgrade");
            println!("  Simulation         : sudo grul-update os-upgrade --dry-run");
        }
        None => {
            println!();
            println!("✓ Version récente — aucune montée de version connue après {codename}.");
        }
    }
    Ok(())
}

/// `grul-update os-upgrade` — passe à la version Debian suivante (style do-release-upgrade).
pub fn run_os_upgrade(dry_run: bool, yes: bool) -> Result<(), String> {
    let (codename, pretty) = current_os();
    let next = next_codename(&codename)
        .ok_or_else(|| format!("Aucune version suivante connue après « {codename} »."))?;

    println!("GRUL OS Upgrade (style do-release-upgrade)");
    println!("==========================================");
    println!("{pretty} ({codename})  →  Debian {next}");
    println!();
    println!("Étapes : réécriture des sources APT, apt update, full-upgrade, autoremove.");
    println!();

    if !yes && !dry_run {
        print!("Continuer la montée de version ? [O/n] ");
        use std::io::{self, Write};
        io::stdout().flush().map_err(|e| e.to_string())?;
        let mut input = String::new();
        io::stdin().read_line(&mut input).map_err(|e| e.to_string())?;
        let a = input.trim().to_lowercase();
        if !(a.is_empty() || a == "o" || a == "oui" || a == "y") {
            println!("Annulé.");
            return Ok(());
        }
    }
    if !dry_run {
        crate::apt::require_root_for_apply(false)?;
    }

    let n = rewrite_sources(&codename, next, dry_run)?;
    if n == 0 {
        println!("Aucune source APT ne mentionne « {codename} » — rien à réécrire.");
    }
    apt(&["update"], dry_run)?;
    apt(&["full-upgrade", "-y"], dry_run)?;
    apt(&["autoremove", "-y", "--purge"], dry_run)?;
    apt(&["clean"], dry_run)?;

    if dry_run {
        println!();
        println!("[dry-run] Aucune modification effectuée. Relancez sans --dry-run pour appliquer.");
    } else {
        println!();
        grul_common::history::log("os-upgrade", &format!("Debian {codename} → {next}"), Some("sudo grul rollback  # si snapshot Btrfs actif"));
        println!("✓ Montée de version vers Debian {next} terminée. Redémarrez : sudo reboot");
    }
    Ok(())
}
