#!/usr/bin/env bash
# 0006 — registrar os temas 17 (Portal C-137) e 18 (Baphomet Sigil): cursores e ícones Wayle
set -uo pipefail

DOTFILES_DIR="${DOTFILES_DIR:-$(cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/.." && pwd)}"
GEN="$DOTFILES_DIR/scripts/soberano-cursors-gen-rs"

if [ -x "$GEN" ]; then
    "$GEN" --theme portal --quiet >/dev/null 2>&1 || true
    "$GEN" --theme baphomet --quiet >/dev/null 2>&1 || true
fi

if command -v wayle >/dev/null 2>&1 && [ -d "$DOTFILES_DIR/config/wayle/icons" ]; then
    wayle icons import "$DOTFILES_DIR/config/wayle/icons" >/dev/null 2>&1 || true
    wayle icons sync >/dev/null 2>&1 || true
    rm -f "${XDG_CACHE_HOME:-$HOME/.cache}/soberano_wayle_icons.stamp" 2>/dev/null || true
fi

exit 0
