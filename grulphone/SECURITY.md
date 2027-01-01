# Sécurité & confidentialité — Grulphone

Grulphone reprend les meilleures idées de **GrapheneOS**, **/e/ OS** et **LineageOS**,
adaptées à un lanceur Android classique (sans ROM custom ni root).

## Ce qui est implémenté

| Idée | Source | Implémentation dans Grulphone |
|---|---|---|
| Toggle réseau **par app** | GrapheneOS | `GrulVpnService` : VPN local qui bloque Internet aux apps choisies, 100 % sur l'appareil |
| Audit des permissions (Privacy Guard) | LineageOS | `SecurityChannel.auditPermissions` + score de risque calculé par le cœur **Rust** |
| Tableau de bord privacy | /e/ OS | Écran « Sécurité & confidentialité » avec score global façon `grul doctor` |
| DeGooglé par défaut | /e/ OS, LineageOS | Aucun service Google requis |
| Sandbox applicatif | Android/GrapheneOS | Conservé tel quel (chaque app isolée) |
| Hasard cryptographique | GrapheneOS | `OsRng` (Rust) exposé via JNI, fallback `SecureRandom` |
| Intégrité / provably-fair | — | SHA-256 (Rust/Go) pour les empreintes vérifiables |

## Ce qui reste au niveau de l'appareil (hors portée d'une app)

- **Verified boot** et **attestation matérielle** : gérés par le bootloader/OS (GrapheneOS).
- **Randomisation MAC Wi-Fi** : active par défaut depuis Android 10, par réseau.
- **Mitigations d'exploits** (MTE, CFI…) : selon le kernel de l'appareil.

## Menaces couvertes

- App tierce qui exfiltre des données → bloquée d'Internet par le pare-feu local.
- App trop gourmande en permissions → visible et scorée dans l'audit.
- Fuite d'identifiants/tirages prévisibles → RNG cryptographique côté natif.
