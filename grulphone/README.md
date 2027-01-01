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
└── vendor/         Sous-modules : Kdenza (agenda) et RadioR-veil (radio-réveil)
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
- **Kdenza** (agenda / liste de courses) et **RadioR-veil** (radio-réveil) embarqués **en source**
  dans `vendor/` (sous-modules Git, façon Mobian) et ouverts d'un tap depuis les tuiles
  (elles se lancent si leurs APK sont installés, sinon la tuile indique le dépôt source).
- **Centre sécurité** :
  - pare-feu **par app** via VPN local (idée GrapheneOS, sans root) ;
  - audit des permissions avec score de risque (Privacy Guard façon LineageOS) ;
  - infos sur le moteur natif actif.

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

## Tests

```bash
cd core-rs && cargo test --release
cd core-go && go test ./...
cd app && flutter analyze && flutter test
```
