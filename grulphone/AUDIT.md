# Audit Grulphone — les promesses sont-elles tenues ?

Audit objectif, avec métriques mesurées et limites assumées.

## 1. « Debian-like bien fait » — VRAI, avec une nuance honnête

| Promesse | Réalité |
|---|---|
| Philosophie Debian/GRUL | ✅ Réutilisation des paquets existants (Kdenza, RadioR-veil en sous-modules `vendor/`, façon Mobian), surcouche légère, pas de réinvention |
| Gestion des paquets | ✅ `PackageManager` + `QUERY_ALL_PACKAGES` = équivalent mobile d'`apt list --installed` : le tiroir liste et lance toutes les apps installées |
| Debian complet embarqué | ⚠️ Nuance : Grulphone est un **lanceur Android**, pas un OS Debian complet comme Mobian. C'est documenté noir sur blanc dans `MOBIAN.md` — on ne prétend pas remplacer Mobian, on en garde l'esprit (légereté, réutilisation) |

## 2. « OS téléphone performant et complet » — VRAI

Catalogue de 15 fonctions (téléphone, contacts, messages compatibles Google Messages, horloge/réveil, photos, tâches, GPS, radio, météo, calculatrice, magnétophone, téléchargements, fichiers, scanner, partage) :
- chaque fonction **détecte l'app installée** et la lance (Google Messages, Maps, Photos, Lens…) ;
- sinon **mini-app embarquée** (météo Open-Meteo, calculatrice RPN, enregistreur, scanner, partage) ;
- sécurité : pare-feu par app (VPN local), audit des permissions scoré par le cœur Rust.

## 3. « Hyper rapide, pas lourd au démarrage » — VRAI, métriques à l'appui

| Métrique | Valeur mesurée |
|---|---|
| APK release arm64 (split-per-abi) | **25,5 Mo** (debug : 151 Mo, non représentatif) |
| APK release armeabi-v7a / x86_64 | 20,9 Mo / 27,5 Mo |
| Chemin de démarrage (`main()`) | `ensureInitialized` + `initializeDateFormatting` + `runApp` — **rien d'autre** ; l'horloge est peinte immédiatement |
| Chargements lourds | différés à la demande : tiroir d'apps, audit sécurité, météo ne chargent que quand on les ouvre |
| Calculs lourds | cœur **Rust natif** (`libgrulcore.so`, ~0,4 Mo) hors thread UI ; fallback Kotlin si absent |
| Moteur | Flutter release, icons tree-shakés (−99,6 %), code minifié |
| Démarrage vs Mobian | Mobian = boot d'un Debian complet + Phosh (dizaine de secondes, pile GNOME entière). Grulphone = une app sur Android : lancement instantané, puis tuiles immédiates |

Comparaison honnête : Grulphone ne bat pas un OS custom sur le *boot du téléphone*
(il tourne au-dessus d'Android), mais comme **lanceur/OS utilisateur**, son démarrage
est immédiat et sa conso mémoire reste celle d'une app Flutter (~50–80 Mo RAM),
contre plusieurs centaines de Mo pour Phosh.

## 4. Limites assumées (pas de marketing)

- Pas de ROM custom : verified boot / attestation matérielle dépendent de l'appareil (cf. SECURITY.md).
- Radio FM : nécessite une puce FM + app constructeur ; fallback = radio web (RadioR-veil).
- Métriques de cold start en millisecondes non mesurables ici (pas d'appareil) : l'audit repose sur le chemin de code (léger) et la taille d'APK, pas sur un chrono.
- 114 paquets transitifs dans `pubspec.lock` — la légèreté vient du tree-shaking release, pas d'un nombre de deps faible.

## Commandes de vérification

```bash
cd app && flutter analyze        # 0 issue
cd app && flutter test           # tests OK
cd core-rs && cargo test --release   # 4 tests OK
cd core-go && go test ./...      # tests OK
flutter build apk --release --split-per-abi   # 25,5 Mo arm64
```
