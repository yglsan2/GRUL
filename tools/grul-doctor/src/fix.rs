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
/// Source unique des explications : crate::explain.
pub fn propose_fixes(report: &DoctorReport) -> Vec<ProposedFix> {
    let mut fixes = Vec::new();
    for c in &report.checks {
        if matches!(c.status, CheckStatus::Ok | CheckStatus::Info) {
            continue;
        }
        let e = crate::explain::explain(&c.label, c.status, &c.detail);
        fixes.push(ProposedFix {
            label: c.label.clone(),
            why: e.why,
            consequence: e.consequence,
            command: e.fix.as_ref().map(|f| f.command.clone()).unwrap_or_default(),
            sudo: e.fix.as_ref().map(|f| f.sudo).unwrap_or(false),
            safe: e.fix.as_ref().map(|f| f.safe).unwrap_or(false),
        });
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

    let applied_count = applicable.len();
    for f in applicable {
        println!("\n→ {}{}", if f.sudo { "sudo " } else { "" }, f.command.join(" "));
        let prog = if f.sudo { "sudo" } else { &f.command[0] };
        let args: Vec<&str> = if f.sudo { f.command.iter().map(|s| s.as_str()).collect() } else { f.command[1..].iter().map(|s| s.as_str()).collect() };
        let out = Command::new(prog).args(&args).env("DEBIAN_FRONTEND", "noninteractive").output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            eprintln!("  ⚠ échec : {}", String::from_utf8_lossy(&out.stderr).lines().next().unwrap_or(""));
        }
    }
    grul_common::history::log("doctor-fix", &format!("{applied_count} correction(s) appliquée(s)"), None);
    println!("\n✓ Corrections appliquées. Relancez `grul doctor` pour vérifier.");
    Ok(())
}
