//! Logique de création, liste, rollback et purge des snapshots.

use crate::btrfs;
use crate::zfs;
use crate::config::{GrulSnapConfig, SnapMode};
use crate::state::{SnapshotRecord, SnapshotState};
use chrono::Utc;
use std::path::{Path, PathBuf};

pub struct CreateOptions {
    pub reason: String,
    pub dry_run: bool,
    pub force: bool,
}

pub struct CreateResult {
    pub id: String,
    pub path: PathBuf,
    pub message: String,
}

pub fn print_status(config: &GrulSnapConfig) -> Result<(), String> {
    let btrfs_ok = btrfs::detect_btrfs_root().is_some();
    let zfs_ok = zfs::detect_zfs_root().is_some();
    let fs = btrfs::root_fs_type().or_else(zfs::root_fs_type).unwrap_or_else(|| "inconnu".into());

    println!("GRUL Snap — état");
    println!("================");
    println!("Mode        : {}", config.mode().label());
    println!("Backend     : {}", config.snap.backend);
    println!("FS racine   : {fs}");
    println!(
        "Btrfs       : {}",
        if btrfs_ok { "disponible ✓" } else { "non disponible ✗" }
    );
    println!(
        "ZFS         : {}",
        if zfs_ok { "disponible ✓" } else { "non disponible ✗" }
    );
    println!("Répertoire  : {}", config.snap.snapshot_dir);
    println!("Max snaps   : {}", config.snap.max_snapshots);
    println!(
        "fail_open   : {} (n'bloque pas grul-update si échec)",
        config.snap.fail_open
    );
    println!();

    let state = SnapshotState::load();
    if state.snapshots.is_empty() {
        println!("Aucun snapshot enregistré.");
    } else {
        println!("{} snapshot(s) enregistré(s) :", state.snapshots.len());
        for s in &state.snapshots {
            println!(
                "  • {} — {} ({})",
                s.id, s.created_at, s.reason
            );
        }
    }

    println!();
    if config.mode() == SnapMode::Disabled {
        println!("Snapshots désactivés. Activer : sudo grul-snap enable");
    } else if !btrfs_ok && !zfs_ok && config.mode() == SnapMode::Enabled {
        println!("⚠ Mode activé mais Btrfs/ZFS absent — les snapshots échoueront.");
        println!("  Installez sur Btrfs ou ZFS ou passez en mode auto/disabled.");
    } else if (btrfs_ok || zfs_ok) && config.mode() == SnapMode::Auto {
        println!("Mode auto : snapshots pris avant upgrades Current (si grul-snap installé).");
    }

    Ok(())
}

pub fn create_snapshot(config: &GrulSnapConfig, opts: &CreateOptions) -> Result<CreateResult, String> {
    let btrfs_root = btrfs::detect_btrfs_root();
    let zfs_root = zfs::detect_zfs_root();
    let storage_ok = btrfs_root.is_some() || zfs_root.is_some();

    if !opts.force && !config.should_attempt(storage_ok) {
        return Err(format!(
            "snapshots en mode « {} » — rien à faire (utilisez --force pour forcer)",
            config.mode().label()
        ));
    }

    let id = format!("grul-{}", Utc::now().format("%Y%m%d-%H%M%S"));

    if config.snap.backend == "zfs" {
        return create_zfs_snapshot(config, opts, &id, zfs_root);
    }

    let Some(root) = btrfs_root else {
        if zfs_root.is_some() {
            return Err("backend btrfs mais racine ZFS — configurez snap.backend = \"zfs\"".into());
        }
        return Err("Btrfs requis pour les snapshots — partition / non Btrfs/ZFS".into());
    };
    let dest = PathBuf::from(&config.snap.snapshot_dir).join(&id);

    if opts.dry_run {
        return Ok(CreateResult {
            id,
            message: format!("[dry-run] btrfs subvolume snapshot -r / {:?}", dest),
            path: dest,
        });
    }

    require_root()?;
    btrfs::create_readonly_snapshot(&root.mount_point, &dest)?;

    let subvol_id = btrfs::subvolume_id(&dest).ok();
    let record = SnapshotRecord {
        id: id.clone(),
        path: dest.clone(),
        created_at: Utc::now().to_rfc3339(),
        reason: opts.reason.clone(),
        subvolume_id: subvol_id,
    };

    let mut state = SnapshotState::load();
    state.push(record);
    let removed = trim_old_snapshots(config, &mut state, false)?;
    state.save()?;
    for msg in removed {
        eprintln!("  {msg}");
    }

    Ok(CreateResult {
        id,
        message: format!("Snapshot créé : {:?}", dest),
        path: dest,
    })
}

fn create_zfs_snapshot(
    _config: &GrulSnapConfig,
    opts: &CreateOptions,
    id: &str,
    zfs_root: Option<zfs::ZfsRoot>,
) -> Result<CreateResult, String> {
    let Some(root) = zfs_root else {
        return Err("ZFS requis — configurez / sur ZFS et snap.backend = \"zfs\"".into());
    };

    let snap_path = zfs::snapshot_path(&root.dataset, id);

    let zfs_name = format!("{}@{}", root.dataset, id);
    if opts.dry_run {
        return Ok(CreateResult {
            id: id.into(),
            message: format!("[dry-run] zfs snapshot {zfs_name}"),
            path: snap_path,
        });
    }

    require_root()?;
    zfs::create_readonly_snapshot(&root.dataset, id)?;

    let record = SnapshotRecord {
        id: id.into(),
        path: snap_path.clone(),
        created_at: Utc::now().to_rfc3339(),
        reason: opts.reason.clone(),
        subvolume_id: None,
    };

    let mut state = SnapshotState::load();
    state.push(record);
    let removed = trim_old_snapshots(_config, &mut state, false)?;
    state.save()?;
    for msg in removed {
        eprintln!("  {msg}");
    }

    Ok(CreateResult {
        id: id.into(),
        path: snap_path,
        message: format!("Snapshot ZFS créé : {zfs_name}"),
    })
}

pub fn list_snapshots() -> Result<(), String> {
    let state = SnapshotState::load();
    if state.snapshots.is_empty() {
        println!("Aucun snapshot GRUL.");
        return Ok(());
    }

    println!("Snapshots GRUL :\n");
    for (i, s) in state.snapshots.iter().enumerate() {
        let id_hint = s
            .subvolume_id
            .map(|n| format!(" (subvol #{n})"))
            .unwrap_or_default();
        println!(
            "  [{i}] {} — {}{}",
            s.id, s.created_at, id_hint
        );
        println!("      raison : {}", s.reason);
        println!("      chemin : {:?}", s.path);
    }

    Ok(())
}

pub fn rollback(snapshot_id: Option<String>, dry_run: bool) -> Result<(), String> {
    let state = SnapshotState::load();
    let record = if let Some(id) = snapshot_id {
        state
            .snapshots
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| format!("snapshot introuvable: {id}"))?
            .clone()
    } else {
        state
            .last()
            .ok_or("aucun snapshot disponible")?
            .clone()
    };

    let path_str = record.path.to_string_lossy().to_string();
    let is_zfs = path_str.contains('@');

    if !is_zfs && !record.path.exists() {
        return Err(format!("chemin snapshot absent: {:?}", record.path));
    }

    if dry_run {
        println!("[dry-run] rollback snapshot {}", record.id);
        println!("Puis redémarrage si nécessaire.");
        return Ok(());
    }

    require_root()?;

    if is_zfs {
        let (dataset, snap) = path_str
            .split_once('@')
            .ok_or("chemin ZFS invalide")?;
        zfs::rollback_snapshot(dataset, snap)?;
        println!("✓ ZFS rollback → {}", record.id);
        return Ok(());
    }

    let subvol_id = record
        .subvolume_id
        .or_else(|| btrfs::subvolume_id(&record.path).ok())
        .ok_or("ID subvolume introuvable")?;

    btrfs::set_default_subvolume(subvol_id, Path::new("/"))?;

    println!("✓ Subvolume par défaut → {} (#{subvol_id})", record.id);
    println!();
    println!("⚠ Redémarrage requis pour revenir à cet état :");
    println!("  sudo reboot");
    Ok(())
}

pub fn prune(config: &GrulSnapConfig, dry_run: bool) -> Result<Vec<String>, String> {
    let mut state = SnapshotState::load();
    if !dry_run {
        require_root()?;
    }
    let actions = trim_old_snapshots(config, &mut state, dry_run)?;
    if !dry_run && !actions.is_empty() {
        state.save()?;
    }
    Ok(actions)
}

fn trim_old_snapshots(
    config: &GrulSnapConfig,
    state: &mut SnapshotState,
    dry_run: bool,
) -> Result<Vec<String>, String> {
    let mut actions = Vec::new();
    while state.snapshots.len() > config.snap.max_snapshots {
        let oldest = state.snapshots.remove(0);
        if dry_run {
            actions.push(format!("supprimerait : {}", oldest.id));
        } else if oldest.path.to_string_lossy().contains('@') {
            zfs::delete_snapshot(&oldest.path.to_string_lossy())?;
            actions.push(format!("Supprimé ZFS : {}", oldest.id));
        } else if oldest.path.exists() {
            btrfs::delete_snapshot(&oldest.path)?;
            actions.push(format!("Supprimé : {}", oldest.id));
        } else {
            actions.push(format!("Retiré (absent) : {}", oldest.id));
        }
    }
    Ok(actions)
}

pub fn set_mode(config: &mut GrulSnapConfig, mode: SnapMode) -> Result<(), String> {
    config.snap.mode = match mode {
        SnapMode::Disabled => "disabled",
        SnapMode::Auto => "auto",
        SnapMode::Enabled => "enabled",
    }
    .into();
    config.save()
}

pub fn is_available() -> bool {
    btrfs::detect_btrfs_root().is_some() || zfs::detect_zfs_root().is_some()
}

pub fn should_snapshot_for_update(config: &GrulSnapConfig, has_current_updates: bool) -> bool {
    if config.mode() == SnapMode::Disabled {
        return false;
    }
    match config.snap.trigger.as_str() {
        "any-upgrade" => config.should_attempt(is_available()),
        _ => has_current_updates && config.should_attempt(is_available()),
    }
}

fn require_root() -> Result<(), String> {
    #[cfg(unix)]
    {
        let uid = unsafe { libc::geteuid() };
        if uid != 0 {
            return Err("root requis — relancez avec sudo".into());
        }
    }
    #[cfg(not(unix))]
    {
        return Err("grul-snap nécessite Linux".into());
    }
    Ok(())
}
