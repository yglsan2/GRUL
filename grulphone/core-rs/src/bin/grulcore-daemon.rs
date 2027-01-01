//! grulcore-daemon — service système Rust de Grulphone OS.
//!
//! Écoute sur une socket Unix (/run/grulcore.sock) et répond en JSON :
//!   {"cmd":"random","bytes":32}  -> hex aléatoire (OsRng)
//!   {"cmd":"sha256","data":"..."} -> empreinte hex
//!   {"cmd":"score","appsJson":"..."} -> audit permissions scoré
//!   {"cmd":"doctor"}              -> santé système (uptime, mémoire, disque)
//!
//! Équivalent OS du cœur JNI d'Android : même code Rust, exposé en service.

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::io::{BufRead, BufReader, Write};
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
#[cfg(unix)]
use std::path::Path;

use grulcore::{score_permissions_json, sha256_hex, secure_random_hex, system_health};

const SOCK: &str = "/run/grulcore.sock";

fn handle(req: &str) -> String {
    let v: serde_json::Value = match serde_json::from_str(req) {
        Ok(v) => v,
        Err(_) => return r#"{"error":"requete invalide"}"#.to_string(),
    };
    match v["cmd"].as_str().unwrap_or("") {
        "random" => {
            let n = v["bytes"].as_u64().unwrap_or(32) as usize;
            serde_json::json!({"ok":true,"hex":secure_random_hex(n)}).to_string()
        }
        "sha256" => {
            let d = v["data"].as_str().unwrap_or("");
            serde_json::json!({"ok":true,"hex":sha256_hex(d)}).to_string()
        }
        "score" => {
            let apps = v["appsJson"].as_str().unwrap_or("[]");
            match score_permissions_json(apps) {
                Ok(s) => s,
                Err(e) => serde_json::json!({"error":e}).to_string(),
            }
        }
        "doctor" => system_health(),
        // Parsing intelligent (remplace l'IA embarquée, déterministe et rapide)
        "summarize" => {
            let text = v["text"].as_str().unwrap_or("");
            let n = v["sentences"].as_u64().unwrap_or(3) as usize;
            serde_json::json!({"ok":true,"summary":grulcore::parser::summarize(text, n)}).to_string()
        }
        "spam" => {
            let text = v["text"].as_str().unwrap_or("");
            serde_json::json!({"ok":true,"score":grulcore::parser::spam_score(text)}).to_string()
        }
        "alarm" => {
            let text = v["text"].as_str().unwrap_or("");
            match grulcore::parser::parse_alarm_command(text) {
                Some((h, m)) => serde_json::json!({"ok":true,"hour":h,"minute":m}).to_string(),
                None => r#"{"ok":false}"#.to_string(),
            }
        }
        "search" => {
            let items = v["items"].as_array().cloned().unwrap_or_default();
            let pairs: Vec<(String, String)> = items
                .iter()
                .filter_map(|it| Some((it[0].as_str()?.to_string(), it[1].as_str()?.to_string())))
                .collect();
            let refs: Vec<(&str, &str)> = pairs.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
            let q = v["query"].as_str().unwrap_or("");
            let found = grulcore::parser::search_metadata(&refs, q);
            serde_json::json!({"ok":true,"results":found}).to_string()
        }
        // Slot réservé : à l'avenir, branchements ML on-device (ex. ASR offline sherpa-onnx)
        "ml" => r#"{"ok":false,"error":"ml non embarqué — parsing déterministe uniquement (voir parser.rs)"}"#.to_string(),
        _ => r#"{"error":"commande inconnue"}"#.to_string(),
    }
}

#[cfg(unix)]
fn serve(stream: UnixStream) {
    let mut reader = BufReader::new(stream.try_clone().expect("clone"));
    let mut line = String::new();
    if reader.read_line(&mut line).is_ok() {
        let mut out = stream;
        let _ = writeln!(out, "{}", handle(line.trim()));
    }
}

#[cfg(unix)]
fn main() {
    if Path::new(SOCK).exists() {
        let _ = fs::remove_file(SOCK);
    }
    let listener = UnixListener::bind(SOCK).expect("bind /run/grulcore.sock");
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(SOCK, fs::Permissions::from_mode(0o660));
    }
    eprintln!("grulcore-daemon écoute sur {SOCK}");
    for stream in listener.incoming() {
        match stream {
            Ok(s) => serve(s),
            Err(e) => eprintln!("connexion: {e}"),
        }
    }
}

#[cfg(not(unix))]
fn main() {
    eprintln!("grulcore-daemon est un service Linux (Grulphone OS) — compilation Windows non supportée.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_hex_length() {
        let r = handle(r#"{"cmd":"random","bytes":16}"#);
        let v: serde_json::Value = serde_json::from_str(&r).unwrap();
        assert_eq!(v["hex"].as_str().unwrap().len(), 32);
    }

    #[test]
    fn sha256_abc() {
        let r = handle(r#"{"cmd":"sha256","data":"abc"}"#);
        let v: serde_json::Value = serde_json::from_str(&r).unwrap();
        assert_eq!(
            v["hex"].as_str().unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn score_and_doctor() {
        let r = handle(r#"{"cmd":"score","appsJson":"[{\"package\":\"a\",\"permissions\":[\"android.permission.CAMERA\"]}]"}"#);
        assert!(r.contains("\"score\":20"));
        let d = handle(r#"{"cmd":"doctor"}"#);
        assert!(d.contains("grulcore-rs"));
        assert!(handle(r#"{"cmd":"inconnu"}"#).contains("commande inconnue"));
    }
}

#[cfg(test)]
mod parser_tests {
    use super::*;

    #[test]
    fn daemon_summarize_and_spam() {
        let r = handle(r#"{"cmd":"summarize","text":"Le chat dort sur le canapé. Il fait très beau, le soleil brille. Le chat rêve de souris. Il faudra arroser les plantes demain.","sentences":2}"#);
        assert!(r.contains("\"ok\":true"));
        let s = handle(r#"{"cmd":"spam","text":"Félicitations vous avez gagné un cadeau gratuit cliquez ici http://x"}"#);
        assert!(s.contains("\"score\":"));
        let a = handle(r#"{"cmd":"alarm","text":"réveille-moi à 7h30"}"#);
        assert!(a.contains("\"hour\":7") && a.contains("\"minute\":30"));
        let m = handle(r#"{"cmd":"ml","text":"test"}"#);
        assert!(m.contains("non embarqué"));
    }
}
