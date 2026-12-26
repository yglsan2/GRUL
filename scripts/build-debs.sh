#!/usr/bin/env bash
# build-debs.sh — compile les binaires (musl statique Linux) et fabrique les .deb GRUL.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT/tools"
if ! command -v cargo >/dev/null; then
  echo "cargo absent — installez Rust (rustup)"; exit 1
fi
rustup target add x86_64-unknown-linux-musl 2>/dev/null || true
cargo build --release --workspace --target x86_64-unknown-linux-musl
cd "$ROOT"
bash scripts/make-deb.sh "${1:-0.1.0}" "$ROOT/tools/target/x86_64-unknown-linux-musl/release"
