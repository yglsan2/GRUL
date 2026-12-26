//! Outils VM — compact, préparation clone, export.

use std::path::Path;
use std::process::Command;

pub struct VmToolOptions {
    pub dry_run: bool,
}

pub fn run_compact(opts: &VmToolOptions) -> Result<Vec<String>, String> {
    let mut actions = Vec::new();

    if opts.dry_run {
        actions.push("[dry-run] grul vm compact".into());
        actions.push("[dry-run] apt-get clean && autoremove".into());
        actions.push("[dry-run] journalctl --vacuum-time=3d".into());
        actions.push("[dry-run] fstrim -av".into());
        return Ok(actions);
    }

    require_root()?;

    step(
        "apt-get autoremove -y",
        &["apt-get", "autoremove", "-y"],
        &mut actions,
    )?;
    step("apt-get clean", &["apt-get", "clean"], &mut actions)?;

    let _ = Command::new("journalctl")
        .args(["--vacuum-time=3d"])
        .output();
    actions.push("journalctl --vacuum-time=3d".into());

    let fstrim = Command::new("fstrim").args(["-av"]).output();
    match fstrim {
        Ok(o) if o.status.success() => actions.push("fstrim -av".into()),
        _ => actions.push("fstrim ignoré (non supporté ou absent)".into()),
    }

    let _ = Command::new("sync").status();
    actions.push("sync".into());
    actions.push("VM allégée — arrêtez la VM et compactez le disque côté hyperviseur si besoin".into());
    Ok(actions)
}

pub fn run_clone_prep(opts: &VmToolOptions) -> Result<Vec<String>, String> {
    let mut actions = Vec::new();

    if opts.dry_run {
        actions.push("[dry-run] grul vm clone".into());
        actions.push("[dry-run] cloud-init clean".into());
        actions.push("[dry-run] truncate logs + apt clean".into());
        actions.push("[dry-run] réinitialisation machine-id".into());
        return Ok(actions);
    }

    require_root()?;

    let _ = Command::new("cloud-init")
        .args(["clean", "--logs", "--seed"])
        .output();
    actions.push("cloud-init clean --logs --seed".into());

    step("apt-get clean", &["apt-get", "clean"], &mut actions)?;
    let _ = Command::new("apt-get").args(["autoremove", "-y"]).output();
    actions.push("apt-get autoremove -y".into());

    truncate_logs(&mut actions);
    reset_machine_id(&mut actions)?;

    let _ = Command::new("hostnamectl").args(["set-hostname", "grul-template"]).output();
    actions.push("hostname → grul-template".into());

    let _ = Command::new("sync").status();
    actions.push("sync".into());
    actions.push("Template prêt — éteignez la VM puis clonez/snapshottez côté hyperviseur".into());
    actions.push("Au premier boot du clone : hostname, utilisateurs, cloud-init ou grul install".into());
    Ok(actions)
}

pub fn run_export(opts: &VmToolOptions) -> Result<Vec<String>, String> {
    let mut actions = Vec::new();
    let root_dev = detect_root_device();

    actions.push(format!("Disque racine détecté : {root_dev}"));

    if opts.dry_run {
        actions.push("[dry-run] grul vm export".into());
        actions.push("[dry-run] qemu-img convert -O qcow2 ...".into());
        return Ok(actions);
    }

    let qemu = Command::new("qemu-img").arg("--version").output();
    if qemu.is_err() || !qemu.as_ref().map(|o| o.status.success()).unwrap_or(false) {
        actions.push("qemu-img absent — installez qemu-utils pour exporter".into());
        actions.push(format!(
            "Manuel : arrêtez la VM, copiez {root_dev} ou utilisez l'export de votre hyperviseur"
        ));
        return Ok(actions);
    }

    let out = format!("/var/lib/grul/export/grul-vm-{}.qcow2", chrono_date());
    actions.push(format!("Export possible avec qemu-img vers {out}"));
    actions.push("Exemple (VM arrêtée, depuis l'hôte) :".into());
    actions.push(format!(
        "  qemu-img convert -p -O qcow2 <chemin-disque-vm> {out}"
    ));
    actions.push("Proxmox : Backup → mode snapshot · KVM : virsh dumpxml + copie qcow2".into());
    Ok(actions)
}

fn truncate_logs(actions: &mut Vec<String>) {
    const LOGS: &[&str] = &[
        "/var/log/syslog",
        "/var/log/auth.log",
        "/var/log/kern.log",
        "/var/log/dpkg.log",
        "/var/log/apt/history.log",
        "/var/log/apt/term.log",
    ];
    for path in LOGS {
        if Path::new(path).exists() {
            let _ = Command::new("truncate").args(["-s", "0", path]).output();
            actions.push(format!("truncate {path}"));
        }
    }
}

fn reset_machine_id(actions: &mut Vec<String>) -> Result<(), String> {
    if Path::new("/etc/machine-id").exists() {
        std::fs::write("/etc/machine-id", "")
            .map_err(|e| format!("machine-id: {e}"))?;
        actions.push("machine-id vidé (régénéré au boot)".into());
    }
    if Path::new("/var/lib/dbus/machine-id").exists() {
        let _ = std::fs::remove_file("/var/lib/dbus/machine-id");
        actions.push("dbus machine-id supprimé".into());
    }
    Ok(())
}

fn detect_root_device() -> String {
    if let Ok(mounts) = std::fs::read_to_string("/proc/mounts") {
        for line in mounts.lines() {
            let parts: Vec<_> = line.split_whitespace().collect();
            if parts.len() >= 2 && parts[1] == "/" {
                return parts[0].to_string();
            }
        }
    }
    "/dev/sda1".into()
}

fn chrono_date() -> String {
    Command::new("date")
        .args(["+%Y%m%d"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "export".into())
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
            return Err("root requis — sudo grul vm …".into());
        }
    }
    Ok(())
}
