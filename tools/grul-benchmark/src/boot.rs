use std::process::Command;

pub struct BootResult {
    pub seconds: Option<f64>,
    pub note: String,
}

pub fn read() -> Result<BootResult, String> {
    let output = Command::new("systemd-analyze").arg("time").output();

    match output {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout);
            if let Some(s) = parse_systemd_analyze(&text) {
                Ok(BootResult {
                    seconds: Some(s),
                    note: "systemd-analyze time".into(),
                })
            } else {
                Ok(BootResult {
                    seconds: None,
                    note: format!("sortie non reconnue: {}", text.trim()),
                })
            }
        }
        Ok(_) => Ok(BootResult {
            seconds: None,
            note: "systemd-analyze indisponible ou échec".into(),
        }),
        Err(_) => {
            // Fallback : uptime courant (pas le boot, mais utile en VM)
            if let Ok(uptime) = std::fs::read_to_string("/proc/uptime") {
                let secs: f64 = uptime
                    .split_whitespace()
                    .next()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0.0);
                Ok(BootResult {
                    seconds: Some(secs),
                    note: "uptime session (/proc/uptime) — pas le temps de boot systemd".into(),
                })
            } else {
                Ok(BootResult {
                    seconds: None,
                    note: "temps de boot non mesurable".into(),
                })
            }
        }
    }
}

fn parse_systemd_analyze(text: &str) -> Option<f64> {
    for line in text.lines() {
        if line.contains('=') {
            let rhs = line.split('=').nth(1)?.trim();
            return parse_duration(rhs);
        }
    }
    None
}

fn parse_duration(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.ends_with('s') && !s.contains('m') {
        return s.trim_end_matches('s').parse().ok();
    }
    if s.contains("min") {
        let parts: Vec<_> = s.split_whitespace().collect();
        let mut total = 0.0f64;
        let mut i = 0;
        while i < parts.len() {
            if parts[i].ends_with("min") {
                let m: f64 = parts[i].trim_end_matches("min").parse().ok()?;
                total += m * 60.0;
            } else if parts[i].ends_with('s') {
                let sec: f64 = parts[i].trim_end_matches('s').parse().ok()?;
                total += sec;
            }
            i += 1;
        }
        return Some(total);
    }
    s.parse().ok()
}
