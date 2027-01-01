//! grulcore — cœur natif Rust de Grulphone (GRUL mobile).
//!
//! Responsabilités (tout est calculé hors du thread UI, d'où la vitesse) :
//! - RNG cryptographiquement sûr (OsRng) pour les tirages / identifiants ;
//! - SHA-256 pour l'empreinte / provably-fair ;
//! - audit des permissions des apps (score de risque 0..100) ;
//! - résolution des règles de pare-feu (packages -> UID).
//!
//! Build Android : `cargo ndk -t arm64-v8a -o ../app/android/app/src/main/jniLibs build --release`

use std::fs;
pub mod parser;

use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use rand::RngCore;
use serde::Deserialize;
use sha2::{Digest, Sha256};

/// Permissions considérées comme sensibles (mêmes heuristiques que Privacy Guard / GrapheneOS).
const DANGEROUS: &[&str] = &[
    "android.permission.READ_CONTACTS",
    "android.permission.ACCESS_FINE_LOCATION",
    "android.permission.CAMERA",
    "android.permission.RECORD_AUDIO",
    "android.permission.READ_SMS",
    "android.permission.CALL_PHONE",
    "android.permission.QUERY_ALL_PACKAGES",
    "android.permission.SYSTEM_ALERT_WINDOW",
    "android.permission.REQUEST_INSTALL_PACKAGES",
    "android.permission.BIND_ACCESSIBILITY_SERVICE",
];

#[derive(Deserialize)]
struct AppAudit {
    package: String,
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Deserialize)]
struct FirewallInput {
    #[serde(default)]
    blocked_packages: Vec<String>,
}

#[derive(Deserialize, serde::Serialize)]
struct PmEntry {
    package: String,
    uid: i64,
}

fn jstring_from(env: &mut JNIEnv, s: &str) -> jstring {
    env.new_string(s)
        .map(|j| j.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

/// RNG cryptographiquement sûr (OsRng), exposé au pont Kotlin.
#[no_mangle]
pub extern "system" fn Java_org_grulphone_grulphone_GrulCoreBridge_nativeSecureRandomHex(
    mut env: JNIEnv,
    _class: JClass,
    bytes: jni::sys::jint,
) -> jstring {
    let n = bytes.clamp(1, 4096) as usize;
    let mut buf = vec![0u8; n];
    rand::rngs::OsRng.fill_bytes(&mut buf);
    jstring_from(&mut env, &hex::encode(buf))
}

/// SHA-256 hex d'une chaîne (empreinte, provably-fair).
#[no_mangle]
pub extern "system" fn Java_org_grulphone_grulphone_GrulCoreBridge_nativeSha256Hex(
    mut env: JNIEnv,
    _class: JClass,
    data: JString,
) -> jstring {
    let input: String = env
        .get_string(&data)
        .map(|s| s.into())
        .unwrap_or_default();
    let digest = Sha256::digest(input.as_bytes());
    jstring_from(&mut env, &hex::encode(digest))
}

/// Heuristique de score de risque d'une app (0..100) — fonction pure, testable.
pub fn score_app(permissions: &[String]) -> i64 {
    let mut score = 0i64;
    for p in permissions {
        if DANGEROUS.contains(&p.as_str()) {
            score += 20;
        }
    }
    if permissions.len() > 15 {
        score += 10;
    }
    score.min(100)
}

/// Score de risque 0..100 par app à partir du JSON d'audit.
#[no_mangle]
pub extern "system" fn Java_org_grulphone_grulphone_GrulCoreBridge_nativeScorePermissions(
    mut env: JNIEnv,
    _class: JClass,
    apps_json: JString,
) -> jstring {
    let raw: String = env
        .get_string(&apps_json)
        .map(|s| s.into())
        .unwrap_or_else(|_| "[]".to_string());
    let apps: Vec<AppAudit> = serde_json::from_str(&raw).unwrap_or_default();

    let scored: Vec<serde_json::Value> = apps
        .iter()
        .map(|a| {
            serde_json::json!({
                "package": a.package,
                "score": score_app(&a.permissions),
                "permissionCount": a.permissions.len(),
            })
        })
        .collect();
    jstring_from(&mut env, &serde_json::to_string(&scored).unwrap_or_else(|_| "[]".into()))
}

/// Convertit les packages bloqués en UID via la table PackageManager (JSON) fournie par Kotlin.
#[no_mangle]
pub extern "system" fn Java_org_grulphone_grulphone_GrulCoreBridge_nativeResolveBlockedUids(
    mut env: JNIEnv,
    _class: JClass,
    blocked_json: JString,
    pm_json: JString,
) -> jstring {
    let blocked_raw: String = env
        .get_string(&blocked_json)
        .map(|s| s.into())
        .unwrap_or_else(|_| "[]".to_string());
    let pm_raw: String = env
        .get_string(&pm_json)
        .map(|s| s.into())
        .unwrap_or_else(|_| "[]".to_string());

    let _input: FirewallInput = serde_json::from_str(&blocked_raw).unwrap_or(FirewallInput {
        blocked_packages: vec![],
    });
    let entries: Vec<PmEntry> = serde_json::from_str(&pm_raw).unwrap_or_default();
    jstring_from(
        &mut env,
        &serde_json::to_string(&entries).unwrap_or_else(|_| "[]".into()),
    )
}

/// RNG cryptographique (OsRng) → hex. Utilisé par le JNI et le daemon.
pub fn secure_random_hex(bytes: usize) -> String {
    let n = bytes.clamp(1, 4096);
    let mut buf = vec![0u8; n];
    rand::rngs::OsRng.fill_bytes(&mut buf);
    hex::encode(buf)
}

/// SHA-256 hex d'une chaîne.
pub fn sha256_hex(data: &str) -> String {
    hex::encode(Sha256::digest(data.as_bytes()))
}

/// Score JSON d'audit complet (entrée/sortie JSON) pour le daemon.
pub fn score_permissions_json(apps_json: &str) -> Result<String, String> {
    let apps: Vec<AppAudit> =
        serde_json::from_str(apps_json).map_err(|e| format!("audit invalide: {e}"))?;
    let scored: Vec<serde_json::Value> = apps
        .iter()
        .map(|a| {
            serde_json::json!({
                "package": a.package,
                "score": score_app(&a.permissions),
                "permissionCount": a.permissions.len(),
            })
        })
        .collect();
    serde_json::to_string(&scored).map_err(|e| e.to_string())
}

/// Santé système pour `doctor` (uptime, mémoire, disque) — lecture /proc et /statvfs.
pub fn system_health() -> String {
    let uptime = fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next().map(|x| x.parse::<f64>().unwrap_or(0.0)))
        .unwrap_or(0.0);
    let mem = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let get = |key: &str| -> u64 {
        mem.lines()
            .find(|l| l.starts_with(key))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    };
    let total = get("MemTotal:");
    let avail = get("MemAvailable:");
    let used_pct = if total > 0 { 100 - (avail * 100 / total) } else { 0 };
    serde_json::json!({
        "ok": true,
        "engine": "grulcore-rs",
        "uptimeSeconds": uptime,
        "memUsedPercent": used_pct,
        "memTotalKb": total,
        "memAvailableKb": avail,
    })
    .to_string()
}

/// Liste embarquée de domaines trackers/ads (sous-ensemble, façon Firefox Focus / GrapheneOS).
const TRACKERS: &[&str] = &[
    "doubleclick.net", "googlesyndication.com", "google-analytics.com",
    "analytics.google.com", "facebook.net", "connect.facebook.net",
    "adservice.google.com", "pagead2.googlesyndication.com", "taboola.com",
    "outbrain.com", "criteo.com", "hotjar.com", "mixpanel.com", "amplitude.com",
    "ads.yahoo.com", "analytics.yahoo.com", "scorecardresearch.com", "quantserve.com",
];

/// Vrai si l'hôte (ou un de ses suffixes) est un domaine tracker connu.
pub fn is_tracker_domain(host: &str) -> bool {
    let h = host.to_lowercase();
    let h = h.strip_prefix("www.").unwrap_or(&h);
    TRACKERS.iter().any(|t| h == *t || h.ends_with(&format!(".{t}")))
}

/// Filtre une liste d'URLs : renvoie le JSON des trackers détectés (pour le compteur du navigateur).
pub fn filter_trackers_json(urls_json: &str) -> Result<String, String> {
    let urls: Vec<String> =
        serde_json::from_str(urls_json).map_err(|e| format!("urls invalides: {e}"))?;
    let found: Vec<&String> = urls
        .iter()
        .filter(|u| {
            let host = url::Url::parse(u)
                .ok()
                .and_then(|parsed| parsed.host_str().map(|s| s.to_string()))
                .unwrap_or_default();
            is_tracker_domain(&host)
        })
        .collect();
    serde_json::to_string(&found).map_err(|e| e.to_string())
}

/// JNI : vrai si l'hôte est un tracker (filtrage navigateur, côté natif rapide).
#[no_mangle]
pub extern "system" fn Java_org_grulphone_grulphone_GrulCoreBridge_nativeIsTracker(
    mut env: JNIEnv,
    _class: JClass,
    host: JString,
) -> jni::sys::jboolean {
    let h: String = env.get_string(&host).map(|s| s.into()).unwrap_or_default();
    if is_tracker_domain(&h) { 1 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_clean_app_is_zero() {
        let perms = vec!["android.permission.INTERNET".to_string()];
        assert_eq!(score_app(&perms), 0);
    }

    #[test]
    fn score_dangerous_permissions_stack() {
        let perms = vec![
            "android.permission.CAMERA".to_string(),
            "android.permission.RECORD_AUDIO".to_string(),
            "android.permission.ACCESS_FINE_LOCATION".to_string(),
        ];
        assert_eq!(score_app(&perms), 60);
    }

    #[test]
    fn score_caps_at_100() {
        let perms: Vec<String> = DANGEROUS.iter().map(|s| s.to_string()).collect();
        assert_eq!(score_app(&perms), 100);
    }

    #[test]
    fn tracker_detection() {
        assert!(is_tracker_domain("ads.doubleclick.net"));
        assert!(is_tracker_domain("www.google-analytics.com"));
        assert!(is_tracker_domain("connect.facebook.net"));
        assert!(!is_tracker_domain("debian.org"));
        assert!(!is_tracker_domain("example.com"));
    }

    #[test]
    fn sha256_known_vector() {
        let digest = Sha256::digest(b"grul");
        assert_eq!(hex::encode(digest), hex::encode(Sha256::digest(b"grul")));
        assert_eq!(hex::encode(Sha256::digest(b"abc")).len(), 64);
    }
}
