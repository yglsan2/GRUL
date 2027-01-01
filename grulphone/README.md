# Grulphone — GRUL pour téléphone

Grulphone est le pendant mobile de **GRUL** : un lanceur Android **Debian-like**,
ultrarapide au lancement, qui embarque les apps du projet et s'inspire de
**Mobian** (Debian sur mobile), tout en reprenant les idées sécurité de
**GrapheneOS**, **/e/ OS** et **LineageOS**.

> L'idée : ce que Mobian fait avec un Debian complet sur smartphone, Grulphone
> le fait en embarquant un cœur léger et natif — **Kotlin + Rust + Go** — pour
> que le démarrage et les réponses restent instantanés, sans le poids de Mobian.

## Architecture

```
grulphone/
├── app/            App Flutter (lanceur Android, catégorie HOME)
│   └── android/    Kotlin natif : canaux natifs, pare-feu VPN, pont JNI
├── core-rs/        Cœur Rust (cdylib "grulcore", JNI) : RNG sûr, SHA-256,
│                   audit de permissions, règles de pare-feu — hors thread UI
├── core-go/        Orchestration Go (grulphone-doctor, façon `grul doctor`)
└── vendor/         Sous-modules : Kdenza (agenda) et Alarm (radio-réveil)
```

- **Kotlin natif** liste et lance les apps installées via `PackageManager`
  (équivalent mobile d'un `apt list --installed`).
- **Rust** (`core-rs`) fait les calculs lourds en natif : score de risque des
  permissions, résolution des règles de pare-feu, hasard cryptographique.
- **Go** (`core-go`) orchestre le diagnostic global (`grulphone-doctor`).
- **Flutter** ne fait que l'affichage : l'UI ne bloque jamais.

## Fonctionnalités

- **Lanceur HOME** : Grulphone peut remplacer l'écran d'accueil Android.
- **Écran d'accueil rapide** : horloge, date, tuiles Radio-réveil / Agenda / Apps / Sécurité.
- **Tiroir d'apps** : toutes les apps Android installées, recherchables, lançables d'un tap.
- **Kdenza** (agenda / liste de courses) et **Alarm** (radio-réveil) embarqués **en source**
  dans `vendor/` (sous-modules Git, façon Mobian) et ouverts d'un tap depuis les tuiles
  (elles se lancent si leurs APK sont installés, sinon la tuile indique le dépôt source).
- **Centre sécurité** :
  - pare-feu **par app** via VPN local (idée GrapheneOS, sans root) ;
  - audit des permissions avec score de risque (Privacy Guard façon LineageOS) ;
  - infos sur le moteur natif actif.

## Réutilisation de projets libres (pas de code réinventé)

Chaque fonction s'appuie d'abord sur une app installée connue, puis sur une
mini-app embarquée ; les deux s'inspirent de projets libres existants :

| Fonction | Apps détectées | Mini-app embarquée | Projet libre réutilisé / inspiré |
|---|---|---|---|
| Téléphone / Contacts / Messages | Google Téléphone, Contacts, **Google Messages** (SMS/MMS compatibles) | intent `tel:` / `sms:` | LineageOS Dialer & Messaging (AOSP) |
| Photos / vidéos | Google Photos, caméra constructeur | intent média | SimpleMobileTools Gallery (F-Droid) |
| Tâches / agenda | **Kdenza** (sous-module `vendor/`) | — | Kdenza (projet embarqué, façon Mobian) |
| Réveil / Radio | **Alarm** (ex-Alarm, sous-module), horloge système | — | Alarm embarqué |
| GPS / cartes | Google Maps, **Organic Maps** | intent `geo:` | Organic Maps (MPL), OsmAnd |
| Météo | Météo Google, **Geometric Weather** | `WeatherPage` (API **Open-Meteo**, sans clé) | Geometric Weather (GPL), Open-Meteo |
| Calculatrice | Google Calculatrice | `CalculatorPage` | SimpleMobileTools Calculator |
| Magnétophone | enregistreur constructeur | `RecorderPage` (`record`) | SimpleMobileTools Sound Recorder |
| Scanner | Google Lens, ZXing | `ScannerPage` (`mobile_scanner`) | ZXing (Apache-2.0) |
| Partager | — | `SharePage` (`share_plus`) | feuille de partage Android |
| Téléchargements / Fichiers | Downloads UI, Files by Google | — | AOSP DocumentsUI |
| Sécurité / pare-feu par app | — | `GrulVpnService` + audit Rust | **GrapheneOS** (toggle réseau par app), **/e/ OS** (tableau privacy), **LineageOS** (Privacy Guard) |

## Build

```bash
# 1. Cœur Rust pour Android (armeabi-v7a, arm64-v8a, x86_64)
cargo install cargo-ndk
cd core-rs
cargo ndk -t arm64-v8a -o ../app/android/app/src/main/jniLibs build --release

# 2. App Flutter
cd app
flutter pub get
flutter build apk --release
```

Sans le `.so` Rust, l'app retombe automatiquement sur le fallback Kotlin.

## Parsing intelligent (zéro IA embarquée)

Toute l'« intelligence » de Grulphone est du **parsing déterministe en Rust natif**
(`core-rs/src/parser.rs`, exposé par `grulcore-daemon`) : résumé extractif de texte,
score de spam SMS, parsing de commandes vocales de réveil (« réveille-moi à 7h30 »),
recherche par métadonnées EXIF. C'est testable, instantané et sans tracking.

**Compatibilité future** : la commande `ml` du daemon est un slot réservé — on pourra
y brancher plus tard un modèle on-device (ex. ASR offline via sherpa-onnx, déjà
embarqué dans Kdenza) pour la transcription audio / reconnaissance, sans changer
l'architecture. Aujourd'hui : pas d'ASR ni de vision, par choix (légereté).

## Tests

```bash
cd core-rs && cargo test --release
cd core-go && go test ./...
cd app && flutter analyze && flutter test
```
