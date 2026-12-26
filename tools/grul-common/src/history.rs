//! Journal des modifications GRUL — "qu'est-ce qui a changé sur mon système ?"
//! Chaque action importante (profil, update, fix, upgrade OS) est journalisée
//! en JSON-lines : /var/log/grul/history.jsonl (root) ou ~/.local/share/grul/history.jsonl.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn history_path() -> PathBuf {
    let root = is_root();
    if root {
        PathBuf::from("/var/log/grul/history.jsonl")
    } else {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(home).join(".local/share/grul/history.jsonl")
    }
}

fn is_root() -> bool {
    Command::new("id").arg("-u").output().map(|o| String::from_utf8_lossy(&o.stdout).trim() == "0").unwrap_or(false)
}

fn now_ts() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Ajoute une entrée. Ne fait jamais échouer l'opération appelante.
pub fn log(action: &str, detail: &str, undo: Option<&str>) {
    let path = history_path();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let undo_json = match undo {
        Some(u) => format!("\"{}\"", u.replace('"', "\\\"")),
        None => "null".into(),
    };
    let line = format!(
        "{{\"ts\":{},\"action\":\"{}\",\"detail\":\"{}\",\"undo\":{}}}",
        now_ts(),
        action.replace('"', "\\\""),
        detail.replace('"', "\\\"").replace('\n', " "),
        undo_json
    );
    let _ = fs::OpenOptions::new().create(true).append(true).open(&path).and_then(|mut f| {
        use std::io::Write;
        writeln!(f, "{line}")
    });
}

#[derive(Debug, Clone)]
pub struct HistoryEntry {
    pub ts: u64,
    pub action: String,
    pub detail: String,
    pub undo: Option<String>,
}

pub fn read_all() -> Vec<HistoryEntry> {
    let content = fs::read_to_string(history_path()).unwrap_or_default();
    content.lines().filter_map(|l| {
        // parse JSON-lines minimal
        let get = |key: &str| -> Option<String> {
            let pat = format!("\"{key}\":\"");
            let s = l.find(&pat)? + pat.len();
            let e = l[s..].find('"')? + s;
            Some(l[s..e].to_string())
        };
        let ts = l.find("\"ts\":").and_then(|i| l[i + 5..].split(',').next()?.trim().parse().ok())?;
        let undo = if l.contains("\"undo\":null") { None } else { get("undo") };
        Some(HistoryEntry {
            ts,
            action: get("action")?,
            detail: get("detail")?,
            undo,
        })
    }).collect()
}
