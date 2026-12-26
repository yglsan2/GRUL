//! Application des réglages hyperviseur — VirtualBox, VMware, KVM, Hyper-V.

use grul_common::hypervisor::{sysctl_filename, tune_for, tune_label, HypervisorTune};
use grul_common::vm::{detect_vm, VirtKind};
use std::fs;
use std::path::Path;
use std::process::Command;

pub struct HypervisorTuneOptions {
    pub dry_run: bool,
}

pub fn run_hypervisor_tune(opts: &HypervisorTuneOptions) -> Result<Vec<String>, String> {
    let vm = detect_vm();
    if !vm.is_virtual {
        return Err("hypervisor-tune : réservé aux machines virtuelles".into());
    }

    let plan = tune_for(vm.kind);
    let mut actions = vec![format!(
        "Hyperviseur : {} — {}",
        vm.kind.label(),
        tune_label(vm.kind)
    )];

    for note in &plan.notes {
        actions.push(format!("Note : {note}"));
    }

    if plan.is_empty() {
        actions.push("Aucun réglage automatique pour cet hyperviseur.".into());
        return Ok(actions);
    }

    if opts.dry_run {
        for (k, v) in &plan.sysctl {
            actions.push(format!("[dry-run] sysctl {k}={v}"));
        }
        for m in &plan.modules {
            actions.push(format!("[dry-run] modprobe {m}"));
        }
        for s in &plan.mask_services {
            actions.push(format!("[dry-run] systemctl mask {s}"));
        }
        for s in &plan.enable_services {
            actions.push(format!("[dry-run] systemctl enable --now {s}"));
        }
        return Ok(actions);
    }

    require_root()?;
    apply_sysctl(vm.kind, &plan, &mut actions)?;
    load_modules(&plan, &mut actions);
    mask_services(&plan, &mut actions);
    enable_services(&plan, &mut actions);
    actions.push("Réglages hyperviseur appliqués.".into());
    Ok(actions)
}

fn apply_sysctl(kind: VirtKind, plan: &HypervisorTune, actions: &mut Vec<String>) -> Result<(), String> {
    if plan.sysctl.is_empty() {
        return Ok(());
    }
    let path = format!("/etc/sysctl.d/{}", sysctl_filename(kind));
    let mut body = String::from("# GRUL hypervisor tune\n");
    for (k, v) in &plan.sysctl {
        body.push_str(&format!("{k} = {v}\n"));
    }
    fs::write(&path, body).map_err(|e| format!("écriture {path}: {e}"))?;
    actions.push(format!("sysctl → {path}"));

    let output = Command::new("sysctl").arg("--system").output();
    if let Ok(o) = output {
        if o.status.success() {
            actions.push("sysctl --system".into());
        }
    }
    Ok(())
}

fn load_modules(plan: &HypervisorTune, actions: &mut Vec<String>) {
    for m in &plan.modules {
        let ok = Command::new("modprobe").arg(m).status().map(|s| s.success()).unwrap_or(false);
        actions.push(if ok {
            format!("modprobe {m}")
        } else {
            format!("modprobe {m} (module absent ou déjà chargé)")
        });
    }
}

fn mask_services(plan: &HypervisorTune, actions: &mut Vec<String>) {
    for unit in &plan.mask_services {
        if !service_exists(unit) {
            continue;
        }
        let _ = Command::new("systemctl").args(["mask", "--now", unit]).output();
        actions.push(format!("systemctl mask {unit}"));
    }
}

fn enable_services(plan: &HypervisorTune, actions: &mut Vec<String>) {
    for unit in &plan.enable_services {
        if !service_exists(unit) {
            actions.push(format!("  (service {unit} absent — ignoré)"));
            continue;
        }
        let _ = Command::new("systemctl")
            .args(["enable", "--now", unit])
            .output();
        actions.push(format!("systemctl enable --now {unit}"));
    }
}

fn service_exists(unit: &str) -> bool {
    Command::new("systemctl")
        .args(["cat", unit])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn require_root() -> Result<(), String> {
    #[cfg(unix)]
    {
        if unsafe { libc::geteuid() } != 0 {
            return Err("root requis — sudo grul vm tune".into());
        }
    }
    Ok(())
}

pub fn hypervisor_tune_path(kind: VirtKind) -> String {
    format!("/etc/sysctl.d/{}", sysctl_filename(kind))
}

pub fn remove_hypervisor_tune(kind: VirtKind, actions: &mut Vec<String>) {
    let path = hypervisor_tune_path(kind);
    if Path::new(&path).exists() {
        let _ = fs::remove_file(&path);
        actions.push(format!("supprimé {path}"));
    }
}
