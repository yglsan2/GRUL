//! Réparation système — CdC §16 (v0.4).

use std::process::Command;

pub struct RepairOptions {
    pub dry_run: bool,
    pub vacuum_journal: bool,
}

pub fn run_repair(opts: &RepairOptions) -> Result<Vec<String>, String> {
    let mut actions = Vec::new();

    if opts.dry_run {
        actions.push("[dry-run] grul repair".into());
        actions.push("[dry-run] dpkg --configure -a".into());
        actions.push("[dry-run] apt-get install -f -y".into());
        actions.push("[dry-run] apt-get check".into());
        actions.push("[dry-run] systemctl reset-failed".into());
        actions.push("[dry-run] chmod /etc/grul".into());
        if opts.vacuum_journal {
            actions.push("[dry-run] journalctl --vacuum-time=7d".into());
        }
        return Ok(actions);
    }

    require_root()?;

    step("dpkg --configure -a", &["dpkg", "--configure", "-a"], &mut actions)?;
    step(
        "apt-get install -f -y",
        &["apt-get", "install", "-f", "-y"],
        &mut actions,
    )?;
    step("apt-get check", &["apt-get", "check"], &mut actions)?;

    let _ = Command::new("systemctl")
        .args(["reset-failed"])
        .output();
    actions.push("systemctl reset-failed".into());

    if opts.vacuum_journal {
        let _ = Command::new("journalctl")
            .args(["--vacuum-time=7d"])
            .output();
        actions.push("journalctl --vacuum-time=7d".into());
    }

    repair_grub(&mut actions)?;
    repair_permissions(&mut actions)?;

    actions.push("Réparation GRUL terminée — relancez grul doctor".into());
    Ok(actions)
}

fn repair_grub(actions: &mut Vec<String>) -> Result<(), String> {
    use std::path::Path;

    if Path::new("/usr/sbin/update-grub").exists() || Path::new("/sbin/update-grub").exists() {
        let output = Command::new("update-grub").output();
        match output {
            Ok(o) if o.status.success() => {
                actions.push("update-grub".into());
            }
            Ok(o) => {
                let err = String::from_utf8_lossy(&o.stderr);
                actions.push(format!(
                    "update-grub avertissement : {}",
                    err.trim().lines().next().unwrap_or("échec")
                ));
            }
            Err(e) => actions.push(format!("update-grub : {e}")),
        }
    } else if Path::new("/boot/grub/grub.cfg").exists() {
        actions.push("grub présent — update-grub non installé (grub2-common ?)".into());
    } else if Path::new("/boot/efi").exists() {
        actions.push("EFI détecté — vérifiez grub-efi-amd64 si le boot échoue".into());
    }
    Ok(())
}

fn repair_permissions(actions: &mut Vec<String>) -> Result<(), String> {
    use std::path::Path;

    const PATHS: &[&str] = &[
        "/etc/grul",
        "/var/lib/grul",
        "/usr/share/grul",
    ];

    for base in PATHS {
        if !Path::new(base).exists() {
            continue;
        }
        let _ = Command::new("chown")
            .args(["-R", "root:root", base])
            .output();
        let _ = Command::new("find")
            .args([base, "-type", "d", "-exec", "chmod", "755", "{}", "+"])
            .output();
        let _ = Command::new("find")
            .args([base, "-type", "f", "-exec", "chmod", "644", "{}", "+"])
            .output();
        actions.push(format!("permissions vérifiées : {base}"));
    }

    let _ = Command::new("dpkg")
        .args(["--verify", "--verifyformat=summary"])
        .output();
    actions.push("dpkg --verify (résumé)".into());

    Ok(())
}

fn step(label: &str, cmd: &[&str], actions: &mut Vec<String>) -> Result<(), String> {
    let output = Command::new(cmd[0])
        .args(&cmd[1..])
        .env("DEBIAN_FRONTEND", "noninteractive")
        .output()
        .map_err(|e| format!("{label}: {e}"))?;
    actions.push(label.into());
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!("{label} a échoué: {}", err.trim()));
    }
    Ok(())
}

fn require_root() -> Result<(), String> {
    #[cfg(unix)]
    {
        if unsafe { libc::geteuid() } != 0 {
            return Err("root requis — sudo grul repair".into());
        }
    }
    Ok(())
}
