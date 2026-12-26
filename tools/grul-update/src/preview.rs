//! Aperçu des mises à jour (`grul update --preview`) :
//! simule l'upgrade et affiche ce qui sera modifié, l'espace disque nécessaire,
//! les services concernés et la possibilité de revenir en arrière (snapshot).

use crate::apt::run_refresh;
use crate::config::GrulChannelConfig;
use std::process::Command;

pub fn run_preview(config: &GrulChannelConfig, full: bool, security_only: bool) -> Result<(), String> {
    println!("GRUL — aperçu des mises à jour (simulation, aucune modification)");
    println!("=================================================================\n");

    println!("Actualisation des index…");
    for line in run_refresh(false)? {
        println!("  {line}");
    }
    println!();

    let mut cmd = Command::new("apt-get");
    cmd.arg("-s").env("DEBIAN_FRONTEND", "noninteractive");
    if security_only {
        cmd.args(["-s", "upgrade"]);
        // security_only : on filtre ensuite les lignes Inst avec /security
    } else if full {
        cmd.arg("full-upgrade");
    } else {
        cmd.arg("upgrade");
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let all = format!("{text}{stderr}");

    let mut installed: Vec<String> = vec![];
    let mut removed: Vec<String> = vec![];
    let mut upgraded: Vec<String> = vec![];
    let mut need_get = String::new();
    let mut after_op = String::new();

    for line in all.lines() {
        if let Some(rest) = line.strip_prefix("Inst ") {
            let pkg = rest.split_whitespace().next().unwrap_or("").to_string();
            if line.contains(" (") && !line.contains("newly installed") {
                upgraded.push(pkg);
            } else {
                installed.push(pkg);
            }
        } else if let Some(rest) = line.strip_prefix("Remv ") {
            removed.push(rest.split_whitespace().next().unwrap_or("").to_string());
        } else if line.starts_with("Need to get") {
            need_get = line.to_string();
        } else if line.starts_with("After this operation") {
            after_op = line.to_string();
        }
    }

    if security_only {
        // ne garder que les paquets venant de security.debian.org
        let sec = Command::new("apt-get")
            .args(["-s", "upgrade"])
            .env("DEBIAN_FRONTEND", "noninteractive")
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default();
        // filtre simple : lignes Inst contenant security dans l'URL de version
        upgraded.retain(|p| sec.lines().any(|l| l.starts_with("Inst ") && l.contains(p) && l.contains("security")));
    }

    let total = installed.len() + upgraded.len() + removed.len();
    if total == 0 {
        println!("✓ Système à jour — aucune opération nécessaire.");
        return Ok(());
    }

    println!("Résumé de l'opération :");
    println!("  • {total} paquet(s) concerné(s) : {} mis à jour, {} nouveau(x), {} supprimé(s)",
        upgraded.len(), installed.len(), removed.len());
    if !need_get.is_empty() {
        println!("  • Téléchargement : {need_get}");
    }
    if !after_op.is_empty() {
        println!("  • Espace disque : {after_op}");
    }

    // services potentiellement redémarrés (paquets avec unité systemd)
    let mut services: Vec<String> = vec![];
    for pkg in upgraded.iter().chain(installed.iter()) {
        let unit = format!("{pkg}.service");
        let ok = Command::new("systemctl")
            .args(["cat", &unit, "--no-pager"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if ok {
            services.push(unit);
        }
    }
    if !services.is_empty() {
        println!("  • Services pouvant être redémarrés : {}", services.join(", "));
    }

    println!();
    println!("Paquets mis à jour (aperçu) :");
    for p in upgraded.iter().take(15) {
        println!("  ~ {p}");
    }
    if upgraded.len() > 15 {
        println!("  … et {} de plus", upgraded.len() - 15);
    }
    if !installed.is_empty() {
        println!("Nouveaux paquets : {}", installed.join(", "));
    }
    if !removed.is_empty() {
        println!("Paquets supprimés : {}", removed.join(", "));
    }

    println!();
    println!("Sécurité : un snapshot Btrfs sera créé avant l'opération si");
    println!("`snapshot_before_current = true` (voir /etc/grul/*.toml) et grul-snap installé.");
    println!();
    println!("Pour appliquer : sudo grul update -y");
    println!("Pour revenir en arrière : sudo grul rollback");
    Ok(())
}
