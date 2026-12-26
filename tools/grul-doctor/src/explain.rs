//! Explications structurées des alertes GRUL Doctor.
//!
//! Chaque check reçoit une explication : catégorie, pourquoi c'est un problème,
//! conséquence si on ne corrige pas, et correction proposée (commande + sudo + sûre).
//! Aucune règle ici ne modifie le système : l'application est faite par `fix`.

use crate::report::CheckStatus;

#[derive(Debug, Clone)]
pub struct FixCmd {
    pub command: Vec<String>,
    pub sudo: bool,
    /// sûre = réversible, jamais destructrice pour les données utilisateur
    pub safe: bool,
}

#[derive(Debug, Clone)]
pub struct Explanation {
    pub category: &'static str,
    pub why: String,
    pub consequence: String,
    pub fix: Option<FixCmd>,
}

fn cmd(parts: &[&str], sudo: bool, safe: bool) -> Option<FixCmd> {
    Some(FixCmd {
        command: parts.iter().map(|s| s.to_string()).collect(),
        sudo,
        safe,
    })
}

/// Explication associée à un check, d'après son libellé et son statut.
pub fn explain(label: &str, status: CheckStatus, detail: &str) -> Explanation {
    if matches!(status, CheckStatus::Ok | CheckStatus::Info) {
        return Explanation {
            category: category_of(label),
            why: String::new(),
            consequence: String::new(),
            fix: None,
        };
    }
    let l = label.to_lowercase();
    let d = detail.to_lowercase();

    if l.contains("outil") {
        Explanation {
            category: "GRUL",
            why: "Des binaires de la couche GRUL sont manquants : la CLI unifiée est incomplète.".into(),
            consequence: "Certaines commandes `grul ...` échoueront.".into(),
            fix: cmd(&["apt-get", "install", "-y", "grul-core", "grul-cli"], true, true),
        }
    } else if l.contains("profil") {
        Explanation {
            category: "Performance",
            why: "Aucun profil GRUL appliqué : le système n'est pas adapté à ce matériel.".into(),
            consequence: "RAM/CPU/disque non optimisés — la machine peut sembler lente ou gourmande.".into(),
            fix: cmd(&["grul", "optimize", "--auto"], true, true),
        }
    } else if l.contains("disque") || l.contains("espace") {
        Explanation {
            category: "Stockage",
            why: format!("La partition / est presque pleine ({detail})."),
            consequence: "Échec des mises à jour, des logs et des builds ; risque d'instabilité.".into(),
            fix: Some(FixCmd {
                command: vec!["grul".into(), "clean".into()],
                sudo: true,
                safe: true,
            }),
        }
    } else if l.contains("boot") {
        Explanation {
            category: "Stockage",
            why: format!("La partition /boot est presque pleine ({detail})."),
            consequence: "Impossible d'installer un nouveau noyau → risque de ne plus pouvoir démarrer après mise à jour.".into(),
            fix: cmd(&["apt-get", "autoremove", "-y", "--purge"], true, true),
        }
    } else if l.contains("mise à jour") || l.contains("paquet") || l.contains("sécurité") && l.contains("mise") {
        Explanation {
            category: "Sécurité",
            why: format!("Des mises à jour sont en attente ({detail})."),
            consequence: "Des failles de sécurité connues restent ouvertes ; le système vieillit.".into(),
            fix: cmd(&["grul-update", "upgrade", "-y"], true, true),
        }
    } else if l.contains("pare-feu") || l.contains("ufw") || l.contains("firewall") {
        Explanation {
            category: "Sécurité",
            why: "Aucun pare-feu actif : tous les ports ouverts sont exposés au réseau.".into(),
            consequence: "Surface d'attaque élargie, surtout sur un serveur ou un réseau partagé.".into(),
            fix: cmd(&["ufw", "enable"], true, false), // jamais auto : peut couper SSH
        }
    } else if l.contains("ssh") {
        Explanation {
            category: "Sécurité",
            why: format!("{detail}"),
            consequence: "Connexion root ouverte = cible privilégiée des attaques par dictionnaire.".into(),
            fix: cmd(&["sed", "-i", "s/^#?PermitRootLogin.*/PermitRootLogin prohibit-password/", "/etc/ssh/sshd_config"], true, false),
        }
    } else if l.contains("service") {
        Explanation {
            category: "Performance",
            why: format!("{detail} services actifs au démarrage."),
            consequence: "Démarrage plus lent et consommation mémoire inutile.".into(),
            fix: None, // jamais de désactivation aveugle
        }
    } else if l.contains("mémoire") || l.contains("ram") || l.contains("swap") || l.contains("zram") {
        Explanation {
            category: "Performance",
            why: format!("{detail}"),
            consequence: "Sur une petite config, le système peut swapper et paraître très lent.".into(),
            fix: cmd(&["grul", "optimize", "--profile", "low-memory"], true, true),
        }
    } else if l.contains("heure") || l.contains("chrony") || l.contains("ntp") {
        Explanation {
            category: "Système",
            why: "L'horloge système n'est pas synchronisée.".into(),
            consequence: "Certificats TLS invalides, journaux incohérents, échec d'authentification.".into(),
            fix: cmd(&["systemctl", "enable", "--now", "systemd-timesyncd"], true, true),
        }
    } else if l.contains("dpkg") || l.contains("orphelin") {
        Explanation {
            category: "Système",
            why: "dpkg signale des paquets en état incohérent/orphelins.".into(),
            consequence: "Les futures installations de paquets peuvent échouer.".into(),
            fix: cmd(&["dpkg", "--configure", "-a"], true, true),
        }
    } else if l.contains("guest") || l.contains("agent") {
        Explanation {
            category: "VM",
            why: "L'agent invité de l'hyperviseur est absent ou inactif.".into(),
            consequence: "Pas d'intégration hôte↔VM : écran non redimensionnable, pas de presse-papiers partagé, arrêts propres impossibles.".into(),
            fix: cmd(&["grul-doctor", "drivers", "install"], true, true),
        }
    } else if l.contains("timer") || (l.contains("sécurité") && l.contains("auto")) {
        Explanation {
            category: "Sécurité",
            why: "Les mises à jour de sécurité automatiques ne sont pas programmées.".into(),
            consequence: "Le système peut rester vulnérable des semaines sans que personne ne s'en aperçoive.".into(),
            fix: cmd(&["systemctl", "enable", "--now", "grul-update-security.timer"], true, true),
        }
    } else {
        Explanation {
            category: "Général",
            why: detail.to_string(),
            consequence: "Voir le détail ci-dessus.".into(),
            fix: None,
        }
    }
}

fn category_of(label: &str) -> &'static str {
    let l = label.to_lowercase();
    if l.contains("outil") || l.contains("profil grul") {
        "GRUL"
    } else if l.contains("disque") || l.contains("boot") {
        "Stockage"
    } else if l.contains("sécurité") || l.contains("pare-feu") || l.contains("ssh") || l.contains("mise à jour") {
        "Sécurité"
    } else if l.contains("service") || l.contains("mémoire") || l.contains("ram") {
        "Performance"
    } else if l.contains("guest") || l.contains("vm") || l.contains("machine") {
        "VM"
    } else {
        "Système"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_check_has_no_fix() {
        let e = explain("Mises à jour", CheckStatus::Ok, "système à jour");
        assert!(e.fix.is_none());
        assert_eq!(e.category, "Sécurité");
    }

    #[test]
    fn disk_warn_has_safe_fix() {
        let e = explain("Espace disque /", CheckStatus::Warn, "Use% 85%");
        let f = e.fix.expect("fix proposé");
        assert!(f.safe);
        assert!(f.sudo);
    }

    #[test]
    fn firewall_fix_is_not_safe_auto() {
        let e = explain("Pare-feu", CheckStatus::Fail, "ufw inactif");
        let f = e.fix.expect("fix proposé");
        assert!(!f.safe, "jamais d'activation auto du pare-feu (risque de couper SSH)");
    }

    #[test]
    fn unknown_label_falls_back() {
        let e = explain("Quelque chose", CheckStatus::Warn, "détail x");
        assert_eq!(e.category, "Général");
        assert!(e.fix.is_none());
    }
}
