//! grul-profile — profils d'environnement GRUL (setup / apply / export reproductible).
//!
//! Commandes :
//!   grul-profile list                     — profils prédéfinis disponibles
//!   grul-profile show <nom>               — détail d'un profil
//!   grul-profile apply <nom> [-y] [--dry-run]   — installe un profil (apt + services)
//!   grul-profile remove <nom>             — retire les paquets d'un profil appliqué
//!   grul-profile status                   — profils appliqués sur cette machine
//!   grul-profile export <fichier.yaml>    — exporte la config actuelle en YAML
//!   grul-profile apply-config <fichier.yaml>    — applique une config exportée

use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

// ---------- Modèle ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub packages: Vec<String>,
    #[serde(default)]
    pub services: Services,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Services {
    #[serde(default)]
    pub enable: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AppliedRecord {
    profile: String,
    packages: Vec<String>,
    services: Vec<String>,
    applied_at: String,
}

// ---------- Profils embarqués ----------

const EMBEDDED: &[(&str, &str)] = &[
    ("dev", include_str!("../profiles/dev.yaml")),
    ("dev-python", include_str!("../profiles/dev-python.yaml")),
    ("dev-web", include_str!("../profiles/dev-web.yaml")),
    ("dev-java", include_str!("../profiles/dev-java.yaml")),
    ("devops", include_str!("../profiles/devops.yaml")),
    ("server", include_str!("../profiles/server.yaml")),
    ("minimal", include_str!("../profiles/minimal.yaml")),
    ("desktop", include_str!("../profiles/desktop.yaml")),
];

fn load_embedded() -> Vec<Profile> {
    EMBEDDED
        .iter()
        .filter_map(|(name, content)| {
            serde_yaml::from_str::<Profile>(content)
                .ok()
                .or_else(|| {
                    eprintln!("Profil embarqué invalide : {name}");
                    None
                })
        })
        .collect()
}

fn find_profile(name: &str) -> Option<Profile> {
    // 1) embarqué, 2) fichier local profiles/<name>.yaml, 3) chemin direct
    if let Some(p) = load_embedded().into_iter().find(|p| p.name == name) {
        return Some(p);
    }
    for dir in ["/etc/grul/profiles", "/usr/share/grul/profiles", "profiles"] {
        let f = Path::new(dir).join(format!("{name}.yaml"));
        if f.exists() {
            if let Ok(c) = fs::read_to_string(&f) {
                if let Ok(p) = serde_yaml::from_str::<Profile>(&c) {
                    return Some(p);
                }
            }
        }
    }
    let direct = PathBuf::from(name);
    if direct.exists() {
        if let Ok(c) = fs::read_to_string(&direct) {
            if let Ok(p) = serde_yaml::from_str::<Profile>(&c) {
                return Some(p);
            }
        }
    }
    None
}

// ---------- État local ----------

const STATE_DIR: &str = "/var/lib/grul/profiles";

fn state_file(name: &str) -> PathBuf {
    Path::new(STATE_DIR).join(format!("{name}.json"))
}

fn is_root() -> bool {
    Command::new("id").arg("-u").output().map(|o| String::from_utf8_lossy(&o.stdout).trim() == "0").unwrap_or(false)
}

fn now() -> String {
    Command::new("date")
        .arg("-Iseconds")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".into())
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
        return Err(format!("apt-get {} a échoué :\n{}", args.join(" "), String::from_utf8_lossy(&out.stderr)));
    }
    Ok(())
}

fn systemctl(args: &[&str], dry_run: bool) -> Result<(), String> {
    println!("  systemctl {}", args.join(" "));
    if dry_run {
        return Ok(());
    }
    Command::new("systemctl")
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    Ok(())
}

// ---------- CLI ----------

#[derive(Parser)]
#[command(name = "grul-profile", about = "Profils d'environnement GRUL — reproductibles")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    /// Sans confirmation
    #[arg(long, short = 'y', global = true)]
    yes: bool,
    /// Simulation
    #[arg(long, global = true)]
    dry_run: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Lister les profils disponibles
    List,
    /// Détail d'un profil
    Show { name: String },
    /// Appliquer un profil (installe paquets + active services)
    Apply { name: String },
    /// Retirer un profil appliqué
    Remove { name: String },
    /// Profils appliqués sur cette machine
    Status,
    /// Exporter la configuration actuelle en YAML
    Export { file: String },
    /// Appliquer un fichier de configuration YAML
    ApplyConfig { file: String },
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Erreur: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    match cli.command {
        Commands::List => {
            println!("Profils GRUL disponibles :");
            for p in load_embedded() {
                println!("  {:<12} {}", p.name, p.description);
            }
            println!();
            println!("Appliquer : sudo grul setup <nom>   (ou sudo grul-profile apply <nom>)");
            Ok(())
        }
        Commands::Show { name } => {
            let p = find_profile(&name).ok_or_else(|| format!("Profil « {name} » introuvable. Lancez : grul-profile list"))?;
            println!("{}", serde_yaml::to_string(&p).map_err(|e| e.to_string())?);
            Ok(())
        }
        Commands::Apply { name } => {
            let p = find_profile(&name).ok_or_else(|| format!("Profil « {name} » introuvable. Lancez : grul-profile list"))?;
            println!("Profil « {} » — {}", p.name, p.description);
            println!("Paquets ({}) : {}", p.packages.len(), p.packages.join(", "));
            if !p.services.enable.is_empty() {
                println!("Services à activer : {}", p.services.enable.join(", "));
            }
            if !cli.yes && !cli.dry_run {
                print!("Appliquer ce profil ? [O/n] ");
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
            if !cli.dry_run {
                if !is_root() {
                    return Err("Cette commande doit être lancée en root (sudo).".into());
                }
                apt(&["update"], cli.dry_run)?;
            }
            if !p.packages.is_empty() {
                let mut args = vec!["install", "-y"];
                args.extend(p.packages.iter().map(|s| s.as_str()));
                apt(&args, cli.dry_run)?;
            }
            for svc in &p.services.enable {
                systemctl(&["enable", svc], cli.dry_run)?;
                systemctl(&["start", svc], cli.dry_run)?;
            }
            // enregistre l'état pour pouvoir retirer le profil plus tard
            if !cli.dry_run {
                fs::create_dir_all(STATE_DIR).map_err(|e| e.to_string())?;
                let rec = AppliedRecord {
                    profile: p.name.clone(),
                    packages: p.packages.clone(),
                    services: p.services.enable.clone(),
                    applied_at: now(),
                };
                let json = serde_json_lite(&rec);
                fs::write(state_file(&p.name), json).map_err(|e| e.to_string())?;
                grul_common::history::log("profile-apply", &format!("profil {} ({} paquets)", p.name, p.packages.len()), Some(&format!("sudo grul profile remove {}", p.name)));
                println!("✓ Profil « {} » appliqué et enregistré. Retrait : sudo grul profile remove {}", p.name, p.name);
            } else {
                println!("[dry-run] Aucune modification.");
            }
            for n in &p.notes {
                println!("Note : {n}");
            }
            Ok(())
        }
        Commands::Remove { name } => {
            let f = state_file(&name);
            if !f.exists() {
                return Err(format!("Le profil « {name} » n'est pas appliqué ici (voir : grul-profile status)."));
            }
            if !cli.dry_run && !is_root() {
                return Err("Commande root requise (sudo).".into());
            }
            let content = fs::read_to_string(&f).map_err(|e| e.to_string())?;
            let rec: AppliedRecord = parse_record(&content)?;
            if !cli.yes && !cli.dry_run {
                print!("Retirer le profil « {} » ({} paquets) ? [O/n] ", rec.profile, rec.packages.len());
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
            for svc in &rec.services {
                systemctl(&["disable", "--now", svc], cli.dry_run)?;
            }
            if !rec.packages.is_empty() {
                let mut args = vec!["remove", "-y", "--purge"];
                args.extend(rec.packages.iter().map(|s| s.as_str()));
                apt(&args, cli.dry_run)?;
                apt(&["autoremove", "-y"], cli.dry_run)?;
            }
            if !cli.dry_run {
                fs::remove_file(&f).ok();
                grul_common::history::log("profile-remove", &format!("profil {} retiré ({} paquets)", rec.profile, rec.packages.len()), Some(&format!("sudo grul setup {}", rec.profile)));
                println!("✓ Profil « {} » retiré.", rec.profile);
            }
            Ok(())
        }
        Commands::Status => {
            let dir = Path::new(STATE_DIR);
            if !dir.exists() {
                println!("Aucun profil appliqué sur cette machine.");
                return Ok(());
            }
            println!("Profils appliqués :");
            for e in fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
                let c = fs::read_to_string(e.path()).unwrap_or_default();
                if let Ok(rec) = parse_record(&c) {
                    println!("  {:<12} appliqué le {} — {} paquets", rec.profile, rec.applied_at, rec.packages.len());
                }
            }
            Ok(())
        }
        Commands::Export { file } => {
            // Exporte les profils appliqués + paquets explicitement installés récemment
            let mut profiles: Vec<String> = vec![];
            let dir = Path::new(STATE_DIR);
            if dir.exists() {
                for e in fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
                    let c = fs::read_to_string(e.path()).unwrap_or_default();
                    if let Ok(rec) = parse_record(&c) {
                        profiles.push(rec.profile);
                    }
                }
            }
            let yaml = format!(
                "# Configuration GRUL exportée le {}\n# Appliquer sur une autre machine : sudo grul config apply <fichier>\nprofiles:\n{}\n",
                now(),
                profiles.iter().map(|p| format!("  - {p}")).collect::<Vec<_>>().join("\n")
            );
            fs::write(&file, yaml).map_err(|e| e.to_string())?;
            println!("✓ Configuration exportée dans {file}");
            Ok(())
        }
        Commands::ApplyConfig { file } => {
            let content = fs::read_to_string(&file).map_err(|e| format!("Lecture de {file} : {e}"))?;
            #[derive(Deserialize)]
            struct ConfigFile {
                #[serde(default)]
                profiles: Vec<String>,
            }
            let cfg: ConfigFile = serde_yaml::from_str(&content).map_err(|e| format!("YAML invalide : {e}"))?;
            if cfg.profiles.is_empty() {
                return Err("Aucun profil listé dans ce fichier.".into());
            }
            for name in &cfg.profiles {
                println!("==> Application du profil « {name} »");
                // réutilise la logique apply
                let p = find_profile(name).ok_or_else(|| format!("Profil « {name} » introuvable."))?;
                if !cli.dry_run {
                    if !is_root() {
                        return Err("Commande root requise (sudo).".into());
                    }
                    apt(&["update"], cli.dry_run)?;
                }
                if !p.packages.is_empty() {
                    let mut args = vec!["install", "-y"];
                    args.extend(p.packages.iter().map(|s| s.as_str()));
                    apt(&args, cli.dry_run)?;
                }
                for svc in &p.services.enable {
                    systemctl(&["enable", svc], cli.dry_run)?;
                    systemctl(&["start", svc], cli.dry_run)?;
                }
                if !cli.dry_run {
                    fs::create_dir_all(STATE_DIR).ok();
                    let rec = AppliedRecord {
                        profile: p.name.clone(),
                        packages: p.packages.clone(),
                        services: p.services.enable.clone(),
                        applied_at: now(),
                    };
                    fs::write(state_file(&p.name), serde_json_lite(&rec)).ok();
                    grul_common::history::log("profile-apply", &format!("profil {} via config apply", p.name), Some(&format!("sudo grul profile remove {}", p.name)));
                }
            }
            println!("✓ Configuration appliquée.");
            Ok(())
        }
    }
}

// ---------- JSON minimal sans serde_json (évite une dépendance) ----------

fn serde_json_lite(r: &AppliedRecord) -> String {
    let pkgs = r.packages.iter().map(|p| format!("\"{p}\"")).collect::<Vec<_>>().join(",");
    let svcs = r.services.iter().map(|p| format!("\"{p}\"")).collect::<Vec<_>>().join(",");
    format!(
        "{{\"profile\":\"{}\",\"packages\":[{}],\"services\":[{}],\"applied_at\":\"{}\"}}",
        r.profile, pkgs, svcs, r.applied_at
    )
}

fn parse_record(content: &str) -> Result<AppliedRecord, String> {
    // parse JSON minimal produit par serde_json_lite
    let get_str = |key: &str| -> Option<String> {
        let pat = format!("\"{key}\":\"");
        let start = content.find(&pat)? + pat.len();
        let end = content[start..].find('"')? + start;
        Some(content[start..end].to_string())
    };
    let get_arr = |key: &str| -> Vec<String> {
        let pat = format!("\"{key}\":[");
        let Some(start) = content.find(&pat) else { return vec![] };
        let start = start + pat.len();
        let Some(end) = content[start..].find(']') else { return vec![] };
        content[start..start + end]
            .split(',')
            .filter_map(|s| {
                let t = s.trim().trim_matches('"');
                if t.is_empty() { None } else { Some(t.to_string()) }
            })
            .collect()
    };
    Ok(AppliedRecord {
        profile: get_str("profile").unwrap_or_default(),
        packages: get_arr("packages"),
        services: get_arr("services"),
        applied_at: get_str("applied_at").unwrap_or_default(),
    })
}
