#!/usr/bin/env bash
# Rend chaque écran de `namfoop browse` en texte, un fichier par contexte de l'oracle du clavier,
# pour partir de l'écran réel quand on dessine une maquette (docs/design/regles-interface.md § 10).
# Sans carte son ni bibliothèque : ce sont les états des tests.
#
#   scripts/ecrans.sh [--width N] [--height N] [dossier]
#
# Par défaut : 111 × 30, la taille des maquettes, dans $TMPDIR/namfoop-ecrans.
set -euo pipefail

cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

width=111
height=30
dir="${TMPDIR:-/tmp}/namfoop-ecrans"
while [[ $# -gt 0 ]]; do
  case "$1" in
    --width) width="$2"; shift 2 ;;
    --height) height="$2"; shift 2 ;;
    -h | --help) sed -n '2,8p' "$0"; exit 0 ;;
    -*) echo "option inconnue : $1" >&2; exit 2 ;;
    *) dir="$1"; shift ;;
  esac
done
mkdir -p "$dir"
dir="$(cd "$dir" && pwd)"

NAMFOOP_SCREENS_DIR="$dir" NAMFOOP_SCREENS_WIDTH="$width" NAMFOOP_SCREENS_HEIGHT="$height" \
  cargo test -q -p namfoop --bin namfoop render_every_screen -- --ignored --nocapture 2>&1 \
  | grep -E "écrans en|panicked|error" || true
ls "$dir"/*.txt >/dev/null 2>&1 || { echo "aucun écran rendu dans $dir" >&2; exit 1; }
