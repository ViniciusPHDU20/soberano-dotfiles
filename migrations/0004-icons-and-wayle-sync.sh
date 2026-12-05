#!/usr/bin/env bash
# 0004 — sincronizar novos ícones Wayle, links HUD e preset após upgrade amplo
# Garante importação de cm-theme-* e cm-mod-* mesmo em máquinas que vêm de
# builds antigos antes do carimbo soberano_wayle_icons.stamp.
set -uo pipefail

DOTFILES_DIR="${DOTFILES_DIR:-$(cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/.." && pwd)}"
CACHE_DIR="${CACHE_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}}"

if command -v wayle >/dev/null 2>&1 && [ -d "$DOTFILES_DIR/config/wayle/icons" ]; then
    wayle icons setup >/dev/null 2>&1 || true
    wayle icons import "$DOTFILES_DIR/config/wayle/icons" >/dev/null 2>&1 || true
    wayle icons sync >/dev/null 2>&1 || true
    mkdir -p "$CACHE_DIR" 2>/dev/null || true
    touch "$CACHE_DIR/soberano_wayle_icons.stamp" 2>/dev/null || true
fi

if [ -x "$DOTFILES_DIR/scripts/WayleBarPresetSelect.sh" ] && [ -f "$CACHE_DIR/soberano_wayle_preset.txt" ]; then
    if [ ! -f "$DOTFILES_DIR/config/wayle/styles/index.scss" ] || ! grep -q '"icons_depth"' "$DOTFILES_DIR/config/wayle/styles/index.scss" 2>/dev/null; then
        saved_p="$(tr -d '[:space:]' < "$CACHE_DIR/soberano_wayle_preset.txt" 2>/dev/null || true)"
        if [[ "$saved_p" =~ ^[0-9]+$ ]]; then
            "$DOTFILES_DIR/scripts/WayleBarPresetSelect.sh" "$saved_p" >/dev/null 2>&1 || true
        fi
    fi
fi

exit 0
