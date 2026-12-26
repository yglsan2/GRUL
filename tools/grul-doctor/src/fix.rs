//! grul-doctor fix — diagnostic intelligent : chaque alerte est expliquée
//! (pourquoi c'est un problème, conséquence, correction) et peut être corrigée
//! avec `grul doctor fix` (confirmation requise, --dry-run possible).

use crate::report::{CheckStatus, DoctorReport};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct ProposedFix {
    pub label: String,
    pub why: String,
    pub consequence: String,
    pub command: Vec<String>,
    pub sudo: bool,
    /// correction sûre et réversible (appliquée par défaut avec --yes)
    pub safe: bool,
}

/// Analyse le rapport et propose une correction documentée par alerte.
pub fn propose_fixes(report: &DoctorReport) -> Vec<ProposedFix> {
    let mut fixes = Vec::new();
    for c in &report.checks {
        if matches!(c.status, CheckStatus::Ok | CheckStatus::Info) {
            continue;
        }
        let l = c.label.to_lowercase();
        let d = c.detail.to_lowercase();
        let text = format!("{l} {d}");

        if text.contains("disque") || text.contains("espace") {
            fixes.push(ProposedFix {
                label: c.label.clone(),
                why: "Le disque système approche de la saturation.".into(),
                consequence: "Plus d'espace disque = échec des mises à jour, des logs, des builds ; le système peut devenir instable.".into(),
                command: vec!["apt-get", "autoremove", "-y", "--purge"]
                    .into_iter().map(String::from).chain(["apt-get", "clean"].into_iter().map(String::from)).collect(),
                sudo: true,
                safe: true,
            });
            fixes.push(ProposedFix {
                label: c.label.clone(),
                why: "Le journal systemd peut aussi occuper beaucoup de place.".into(),
                consequence: "Journal volumineux = gaspillage d'espace sur les petites VM.".into(),
                command: vec!["journalctl", "--vacuum-time=7d"].into_iter().map(String::from).collect(),
                sudo: true,
                safe: true,
            });
        } else if text.contains("mise à jour") || text.contains("paquets") || text.contains("update") {
            fixes.push(ProposedFix {
                label: c.label.clone(),
                why: "Des mises à jour de sécurité ou de paquets sont en attente.".into(),
                consequence: "Sans elles, des failles de sécurité connues restent ouvertes.".into(),
                command: vec!["apt-get", "update"].into_iter().map(String::from).collect(),
                sudo: true,
                safe: true,
            });
            fixes.push(ProposedFix {
                label: c.label.clone(),
                why: "Des mises à jour de sécurité ou de paquets sont en attente.".into(),
                consequence: "Sans elles, des failles de sécurité connues restent ouvertes.".into(),
                command: vec!["apt-get", "upgrade", "-y"].into_iter().map(String::from).collect(),
                sudo: true,
                safe: true,
            });
        } else if text.contains("sécurité") || text.contains("timer") {
            fixes.push(ProposedFix {
                label: c.label.clone(),
                why: "Les mises à jour automatiques de sécurité ne sont pas programmées.".into(),
                consequence: "Le système peut rester vulnérable longtemps sans que personne ne s'en aperçoive.".into(),
                command: vec!["systemctl", "enable", "--now", "apt-daily-upgrade.timer"].into_iter().map(String::from).collect(),
                sudo: true,
                safe: true,
            });
        } else if text.contains("guest") || text.contains("agent") || text.contains("hyperviseur") || text.contains("vm") {
            fixes.push(ProposedFix {
                label: c.label.clone(),
                why: "L'agent invité de l'hyperviseur n'est pas installé/actif.".into(),
                consequence: "Pas de redimensionnement d'écran, presse-papiers partagé, infos hôte↔VM : la VM paraît lente et mal intégrée.".into(),
                command: vec!["grul-doctor", "drivers", "install"].into_iter().map(String::from).collect(),
                sudo: true,
                safe: true,
            });
        } else if text.contains("profil") {
            fixes.push(ProposedFix {
                label: c.label.clone(),
                why: "Aucun profil GRUL n'est appliqué : le système n'est pas adapté au matériel.".into(),
                consequence: "Performances et consommation mémoire non optimisées pour cette machine (VM ou PC).".into(),
                command: vec!["grul", "optimize", "--auto"].into_iter().map(String::from).collect(),
                sudo: true,
                safe: true,
            });
        } else {
            // alerte générique : on explique sans action automatique (jamais de modification aveugle)
            fixes.push(ProposedFix {
                label: c.label.clone(),
                why: format!("Détail : {}", c.detail),
                consequence: "Voir le détail ci-dessus ; aucune correction automatique proposée pour cette alerte.".into(),
                command: vec![],
                sudo: false,
                safe: false,
            });
        }
    }
    fixes
}

/// Affiche les explications puis applique les corrections sûres.
pub fn run_fix(report: &DoctorReport, yes: bool, dry_run: bool) -> Result<(), String> {
    let fixes = propose_fixes(report);
    if fixes.is_empty() {
        println!("✓ Aucune alerte à corriger — le système est sain.");
        return Ok(());
    }

    println!("GRUL Doctor — corrections proposées\n====================================");
    for (i, f) in fixes.iter().enumerate() {
        println!("\n[{}] {}", i + 1, f.label);
        println!("  Pourquoi : {}", f.why);
        println!("  Conséquence : {}", f.consequence);
        if f.command.is_empty() {
            println!("  Correction : manuelle — aucune action automatique (sécurité).");
        } else {
            println!("  Correction : {}{}", if f.sudo { "sudo " } else { "" }, f.command.join(" "));
        }
    }

    let applicable: Vec<&ProposedFix> = fixes.iter().filter(|f| f.safe && !f.command.is_empty()).collect();
    if applicable.is_empty() {
        println!("\nAucune correction automatique sûre — corrigez manuellement les points ci-dessus.");
        return Ok(());
    }

    println!("\n{} correction(s) automatique(s) proposée(s).", applicable.len());
    if dry_run {
        println!("[dry-run] Aucune modification effectuée.");
        return Ok(());
    }
    if !yes {
        print!("Appliquer ces corrections ? [O/n] ");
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

    for f in applicable {
        println!("\n→ {}{}", if f.sudo { "sudo " } else { "" }, f.command.join(" "));
        let prog = if f.sudo { "sudo" } else { &f.command[0] };
        let args: Vec<&str> = if f.sudo { f.command.iter().map(|s| s.as_str()).collect() } else { f.command[1..].iter().map(|s| s.as_str()).collect() };
        let out = Command::new(prog).args(&args).env("DEBIAN_FRONTEND", "noninteractive").output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            eprintln!("  ⚠ échec : {}", String::from_utf8_lossy(&out.stderr).lines().next().unwrap_or(""));
        }
    }
    println!("\n✓ Corrections appliquées. Relancez `grul doctor` pour vérifier.");
    Ok(())
}
