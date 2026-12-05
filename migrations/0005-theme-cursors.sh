#!/usr/bin/env bash
# 0005 — gerar os 16 pacotes de cursor por tema (Hyprcursor + Xcursor)
# Compila uma única vez em ~/.local/share/icons/Soberano-* e aplica o cursor
# correspondente ao tema ativo sem interromper o compositor.
set -uo pipefail

DOTFILES_DIR="${DOTFILES_DIR:-$(cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/.." && pwd)}"
GEN="$DOTFILES_DIR/scripts/soberano-cursors-gen-rs"

if [ -x "$GEN" ]; then
    "$GEN" --all --restore --quiet >/dev/null 2>&1 || true
fi

exit 0
