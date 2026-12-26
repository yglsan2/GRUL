//! Rapport sécurité — mises à jour critiques, timer GRUL.

use std::process::Command;

pub struct SecurityReport {
    pub lines: Vec<String>,
}

pub fn run_security_report() -> SecurityReport {
    let mut lines = Vec::new();
    lines.push("GRUL — état sécurité".into());
    lines.push(String::new());

    lines.extend(check_security_upgrades());
    lines.extend(check_security_timer());
    lines.extend(check_unattended());

    SecurityReport { lines }
}

pub fn print_security_report(report: &SecurityReport) {
    for line in &report.lines {
        if line.is_empty() {
            println!();
        } else {
            println!("{line}");
        }
    }
}

fn check_security_upgrades() -> Vec<String> {
    let mut lines = vec!["Mises à jour sécurité Debian :".into()];

    if command_exists("grul-update") {
        let output = Command::new("grul-update")
            .args(["upgrade", "--security-only", "--dry-run", "-y"])
            .output();
        if let Ok(o) = output {
            let text = String::from_utf8_lossy(&o.stdout);
            let stderr = String::from_utf8_lossy(&o.stderr);
            let combined = format!("{text}{stderr}");
            let count = combined
                .lines()
                .filter(|l| l.contains("upgradable") || l.contains("Inst ") || l.contains("security"))
                .count();
            if combined.contains("0 upgraded") || combined.contains("0 to upgrade") {
                lines.push("  ✓ aucune mise à jour sécurité en attente (aperçu)".into());
            } else if count > 0 {
                lines.push(format!("  ⚠ mises à jour sécurité possibles — sudo grul update -y"));
            } else {
                lines.push("  ℹ lancez : grul-update upgrade --security-only --dry-run".into());
            }
            return lines;
        }
    }

    let apt = Command::new("apt-get")
        .args(["-s", "upgrade"])
        .env("DEBIAN_FRONTEND", "noninteractive")
        .output();
    match apt {
        Ok(o) => {
            let text = String::from_utf8_lossy(&o.stdout);
            if text.contains("0 upgraded") {
                lines.push("  ✓ apt : rien à mettre à niveau (simulation)".into());
            } else {
                lines.push("  ⚠ apt : mises à jour possibles — sudo grul update -y".into());
            }
        }
        _ => lines.push("  ℹ apt indisponible".into()),
    }
    lines
}

fn check_security_timer() -> Vec<String> {
    let mut lines = vec!["Timer GRUL (sécurité auto) :".into()];
    if !command_exists("systemctl") {
        lines.push("  ℹ systemd absent".into());
        return lines;
    }
    let enabled = Command::new("systemctl")
        .args(["is-enabled", "grul-update-security.timer"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    let active = Command::new("systemctl")
        .args(["is-active", "grul-update-security.timer"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if enabled && active {
        lines.push("  ✓ grul-update-security.timer actif".into());
    } else if enabled {
        lines.push("  ⚠ timer activé mais inactif — systemctl start grul-update-security.timer".into());
    } else {
        lines.push("  ℹ optionnel — sudo systemctl enable --now grul-update-security.timer".into());
    }
    lines
}

fn check_unattended() -> Vec<String> {
    let mut lines = vec!["unattended-upgrades (Debian) :".into()];
    if command_exists("unattended-upgrade") {
        let enabled = std::path::Path::new("/etc/apt/apt.conf.d/20auto-upgrades").exists();
        if enabled {
            lines.push("  ℹ configuré — coexiste avec le timer GRUL".into());
        } else {
            lines.push("  ℹ paquet présent, config non détectée".into());
        }
    } else {
        lines.push("  ℹ non installé (normal si timer GRUL utilisé)".into());
    }
    lines
}

fn command_exists(cmd: &str) -> bool {
    Command::new("sh")
        .args(["-c", &format!("command -v {cmd}")])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}
