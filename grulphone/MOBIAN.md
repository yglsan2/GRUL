# Inspirations Mobian (Debian sur mobile)

**Mobian** apporte un Debian complet (apt, dépôts officiels, Phosh) sur smartphone.
Son défaut : un démarrage lourd, hérité de la pile GNOME complète.

Grulphone garde l'esprit « Debian-like » de Mobian mais l'allège :

| Mobian | Grulphone |
|---|---|
| Debian complet + Phosh (lourd au boot) | Lanceur Flutter + cœur natif Kotlin/Rust/Go (boot éclair) |
| `apt install` depuis les dépôts Debian | Liste/lancement des apps déjà installées (`PackageManager` = `apt list --installed` mobile) |
| Apps Debian recompilées pour mobile | Apps embarquées en sous-modules (Kdenza, RadioR-veil) réutilisées telles quelles |
| Chiffrement disque complet | Délégué au chiffrement FBE d'Android (verified boot conseillé) |

L'idée retenue de Mobian : **réutiliser l'existant plutôt que réinventer** —
les deux apps du projet sont embarquées telles quelles, comme des paquets.
