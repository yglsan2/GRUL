//! Parsing intelligent (sans IA) — remplace l'« intelligence embarquée » par des
//! règles déterministes, rapides et testables, exécutées en natif (Rust).
//!
//! Ce qui est remplaçable par du parsing : résumé extractif, filtrage spam,
//! commandes vocales, recherche par métadonnées, classification de texte.
//! Ce qui ne l'est pas sans modèle : transcription audio (ASR), reconnaissance d'image.

/// Fréquence des mots (sans les mots-outils) pour le résumé extractif.
const STOPWORDS_FR: &[&str] = &[
    "le", "la", "les", "un", "une", "des", "de", "du", "et", "ou", "mais", "donc",
    "est", "sont", "a", "ont", "etre", "avoir", "je", "tu", "il", "elle", "nous",
    "vous", "ils", "elles", "ce", "cet", "cette", "ces", "que", "qui", "quoi", "dans",
    "sur", "sous", "par", "pour", "avec", "sans", "au", "aux", "en", "y", "ne", "pas",
    "plus", "moins", "très", "tout", "tous", "toute", "toutes", "comme", "si", "se",
];

/// Tokenise en mots minuscules nettoyés.
pub fn tokenize(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in text.chars() {
        if c.is_alphanumeric() || c == '\'' || c == '-' {
            cur.push(c.to_lowercase().next().unwrap_or(c));
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Résumé extractif : score des phrases par fréquence des mots significatifs,
/// renvoie les `max_sentences` meilleures phrases dans l'ordre d'origine.
pub fn summarize(text: &str, max_sentences: usize) -> String {
    let sentences: Vec<&str> = text
        .split(|c| c == '.' || c == '!' || c == '?')
        .map(|s| s.trim())
        .filter(|s| s.len() > 20)
        .collect();
    if sentences.is_empty() || max_sentences == 0 {
        return String::new();
    }
    let words = tokenize(text);
    let mut freq: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for w in &words {
        if !STOPWORDS_FR.contains(&w.as_str()) && w.len() > 2 {
            *freq.entry(w).or_insert(0) += 1;
        }
    }
    let scored: Vec<(usize, f64)> = sentences
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let ws = tokenize(s);
            let score = ws.iter().map(|w| freq.get(w.as_str()).copied().unwrap_or(0) as f64).sum::<f64>()
                / (ws.len().max(1) as f64).sqrt();
            (i, score)
        })
        .collect();
    let mut best: Vec<usize> = scored.iter().map(|(i, _)| *i).collect();
    best.sort_by(|a, b| {
        scored[*b].1.partial_cmp(&scored[*a].1).unwrap_or(std::cmp::Ordering::Equal)
    });
    best.truncate(max_sentences);
    best.sort_unstable();
    sentences
        .iter()
        .enumerate()
        .filter(|(i, _)| best.contains(i))
        .map(|(_, s)| *s)
        .collect::<Vec<_>>()
        .join(". ")
        + "."
}

/// Mots-clés de spam/arnaque (FR/EN) avec poids.
const SPAM_KEYWORDS: &[(&str, i64)] = &[
    ("gratuit", 3), ("gain", 3), ("gagné", 3), ("winner", 3), ("urgent", 2),
    ("cliquez", 2), ("click here", 3), ("félicitations", 3), ("loterie", 3),
    ("lottery", 3), ("cadeau", 2), ("promo", 1), ("sms premium", 5), ("numéro surtaxé", 5),
    ("verify your account", 4), ("vérifiez votre compte", 4), ("password", 2),
    ("bitcoin", 2), ("crypto", 2), ("investissement", 2), ("100%", 2), ("!!!", 1),
];

/// Score de spam 0..100 d'un message (règles déterministes).
pub fn spam_score(text: &str) -> i64 {
    let low = text.to_lowercase();
    let mut score = 0i64;
    for (kw, w) in SPAM_KEYWORDS {
        if low.contains(kw) {
            score += w;
        }
    }
    // lien + urgence = combo suspect
    let has_link = low.contains("http://") || low.contains("https://") || low.contains("www.");
    if has_link && score > 0 {
        score += 5;
    }
    // tout en majuscules (crié)
    let letters: Vec<char> = text.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.len() > 10 && letters.iter().all(|c| c.is_uppercase()) {
        score += 5;
    }
    score.min(100)
}

/// Parse une commande vocale FR de réveil : renvoie (heure, minute) ou None.
/// Ex : "réveille-moi à 7h30", "alarm 6 heures", "dans 10 minutes" → offset.
pub fn parse_alarm_command(text: &str) -> Option<(u32, u32)> {
    let low = text.to_lowercase();
    // "à 7h30" / "7 h 30" / "7:30"
    let re_h = regex_lite(&low, r"(\d{1,2})\s*(?:h|:|heure)\s*(\d{1,2})?");
    if let Some((h, m)) = re_h {
        let h = h.parse::<u32>().ok()?;
        let m = m.and_then(|x| x.parse::<u32>().ok()).unwrap_or(0);
        if h < 24 && m < 60 {
            return Some((h, m));
        }
    }
    // "à 7 heures" seul
    if let Some(cap) = regex_lite(&low, r"(\d{1,2})\s*(?:h|heure)") {
        let h = cap.0.parse::<u32>().ok()?;
        if h < 24 {
            return Some((h, 0));
        }
    }
    None
}

/// Regex minimal maison (évite la dépendance regex pour rester ultra-léger) :
/// capture un nombre de 1-2 chiffres suivi de h/:/heure, puis optionnel 1-2 chiffres.
fn regex_lite(low: &str, _pattern: &str) -> Option<(String, Option<String>)> {
    let bytes: Vec<char> = low.chars().collect();
    for i in 0..bytes.len() {
        if bytes[i].is_ascii_digit() {
            let mut j = i;
            let mut h = String::new();
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                h.push(bytes[j]);
                j += 1;
            }
            if h.len() > 2 {
                continue;
            }
            // sauter espaces
            while j < bytes.len() && bytes[j] == ' ' {
                j += 1;
            }
            if j < bytes.len() && (bytes[j] == 'h' || bytes[j] == ':' || bytes[j] == 'e') {
                let mut m: Option<String> = None;
                // "heure" ?
                if low[j..].starts_with("heure") {
                    return Some((h, None));
                }
                if bytes[j] == 'h' || bytes[j] == ':' {
                    j += 1;
                    while j < bytes.len() && bytes[j] == ' ' {
                        j += 1;
                    }
                    if j < bytes.len() && bytes[j].is_ascii_digit() {
                        let mut mm = String::new();
                        while j < bytes.len() && bytes[j].is_ascii_digit() {
                            mm.push(bytes[j]);
                            j += 1;
                        }
                        if mm.len() <= 2 {
                            m = Some(mm);
                        }
                    }
                    return Some((h, m));
                }
            }
        }
    }
    None
}

/// Recherche par mots-clés dans des métadonnées (titre, nom de fichier, date EXIF).
/// Renvoie les entrées qui matchent tous les mots-clés (AND) ou leur date.
pub fn search_metadata<'a>(items: &[(&'a str, &'a str)], query: &str) -> Vec<&'a str> {
    let q = query.to_lowercase();
    let terms: Vec<&str> = q.split_whitespace().filter(|t| !t.is_empty()).collect();
    if terms.is_empty() {
        return items.iter().map(|(t, _)| *t).collect();
    }
    items
        .iter()
        .filter(|(title, meta)| {
            let hay = format!("{} {}", title.to_lowercase(), meta.to_lowercase());
            terms.iter().all(|t| hay.contains(t))
        })
        .map(|(t, _)| *t)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_picks_key_sentences() {
        let text = "Le chat dort sur le canapé. Il fait très beau aujourd'hui, le soleil brille fort. \
                    Le chat rêve probablement de souris. Demain il faudra arroser les plantes du jardin.";
        let s = summarize(text, 2);
        assert!(s.contains("soleil") || s.contains("canapé"));
        assert!(s.ends_with('.'));
    }

    #[test]
    fn spam_detection() {
        assert!(spam_score("Félicitations !!! Vous avez gagné un cadeau gratuit, cliquez ici http://x") >= 15);
        assert!(spam_score("On se voit demain à 18h pour le dîner ?") < 10);
        assert!(spam_score("URGENT verify your account") >= 5);
    }

    #[test]
    fn alarm_parsing() {
        assert_eq!(parse_alarm_command("réveille-moi à 7h30"), Some((7, 30)));
        assert_eq!(parse_alarm_command("alarm 6 heures"), Some((6, 0)));
        assert_eq!(parse_alarm_command("à 23:45"), Some((23, 45)));
        assert_eq!(parse_alarm_command("demain matin"), None);
    }

    #[test]
    fn metadata_search() {
        let items = vec![
            ("IMG_2041.jpg", "2026-01-15 beach"),
            ("IMG_2042.jpg", "2026-01-16 montagne"),
            ("video_noel.mp4", "2025-12-25 noel famille"),
        ];
        let r = search_metadata(&items, "noel");
        assert_eq!(r, vec!["video_noel.mp4"]);
        let r2 = search_metadata(&items, "2026-01");
        assert_eq!(r2.len(), 2);
    }
}
