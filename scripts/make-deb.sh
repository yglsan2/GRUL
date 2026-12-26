#!/usr/bin/env bash
# make-deb.sh — fabrique les .deb GRUL sans dpkg-deb (portable, fonctionne sous Git Bash).
# Usage : bash scripts/make-deb.sh <version> <dir-binaires-musl>
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
VERSION="${1:-0.1.0}"
BINS="${2:-$ROOT/tools/target/x86_64-unknown-linux-musl/release}"
OUT="$ROOT/dist/debs"
mkdir -p "$OUT"

# --- fabrique un membre d'archive ar ---
# ar_member <nom> <fichier> : écrit le header ar + contenu
ar_member() {
  local name="$1" file="$2" size
  size=$(stat -c%s "$file")
  local hdr_name="$name"
  # header ar : name(16) mtime(12) uid(6) gid(6) mode(8) size(10) magic(2)
  printf '%-16s%-12s%-6s%-6s%-8s%-10s\x60\x0a' "$hdr_name/" "0" "0" "0" "100644" "$size" >> "$AR_OUT"
  cat "$file" >> "$AR_OUT"
  # padding si taille impaire
  if (( size % 2 == 1 )); then printf '\n' >> "$AR_OUT"; fi
}

make_deb() {
  local pkg="$1" desc="$2" depends="$3" data_dir="$4" extra_control="$5"
  local work; work=$(mktemp -d)
  mkdir -p "$work/ctl"
  cat > "$work/ctl/control" <<CTRL
Package: $pkg
Version: $VERSION
Section: admin
Priority: optional
Architecture: amd64
Depends: $depends
Description: $desc
$extra_control
CTRL
  (cd "$work/ctl" && tar -czf "$work/control.tar.gz" control)
  (cd "$data_dir" && tar -czf "$work/data.tar.gz" .)
  AR_OUT="$OUT/${pkg}_${VERSION}_amd64.deb"
  printf '!<arch>\n' > "$AR_OUT"
  printf '2.0\n' > "$work/debian-binary"
  ar_member "debian-binary" "$work/debian-binary"
  ar_member "control.tar.gz" "$work/control.tar.gz"
  ar_member "data.tar.gz" "$work/data.tar.gz"
  echo "OK  $OUT/${pkg}_${VERSION}_amd64.deb  ($(stat -c%s "$AR_OUT") octets)"
  rm -rf "$work"
}

# --- paquet principal : grul-core (tous les binaires + scripts) ---
DATA=$(mktemp -d)
mkdir -p "$DATA/usr/bin" "$DATA/usr/share/grul/scripts" "$DATA/etc/grul"
for b in grul grul-doctor grul-update grul-profile grul-vmhost grul-detect grul-tune grul-snap grul-benchmark grul-center; do
  if [[ -f "$BINS/$b" ]]; then cp "$BINS/$b" "$DATA/usr/bin/"; fi
done
cp "$ROOT"/scripts/*.sh "$DATA/usr/share/grul/scripts/" 2>/dev/null || true
printf 'channel = "core"\n' > "$DATA/etc/grul/channel.toml"

make_deb "grul-core" \
  "GRUL Core — CLI unifiée et outils système (binaires Rust statiques musl)" \
  "bash, apt, systemd, sudo" \
  "$DATA" \
  "Installs: /usr/bin/grul* — lancez : grul doctor"

# --- métapaquet desktop ---
EMPTY=$(mktemp -d)
mkdir -p "$EMPTY/usr/share/doc/grul-desktop"
printf 'GRUL Desktop — métapaquet : dépend de grul-core + bureau XFCE.\n' > "$EMPTY/usr/share/doc/grul-desktop/README"
make_deb "grul-desktop" \
  "GRUL Desktop — poste de travail complet (bureau XFCE + couche GRUL)" \
  "grul-core (= $VERSION), xfce4, lightdm, firefox-esr, network-manager" \
  "$EMPTY" \
  ""

echo "Paquets prêts dans $OUT — install : sudo dpkg -i $OUT/grul-core_${VERSION}_amd64.deb"
