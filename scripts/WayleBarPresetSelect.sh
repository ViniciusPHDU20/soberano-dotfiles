#!/usr/bin/env bash
# ==============================================================================
# Soberano Wayle Bar Preset Selector — Compatibility Shim for `soberano-theme-rs`
# Zero Python runtime: delegates all 26 bar presets and Hyprland sync to Rust.
# ==============================================================================
set -euo pipefail

SCRIPT_PATH="$(readlink -f "${BASH_SOURCE[0]}")"
SCRIPT_DIR="$(cd "$(dirname "$SCRIPT_PATH")" && pwd)"
DOTFILES_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
BIN="$SCRIPT_DIR/soberano-theme-rs"

if [ ! -x "$BIN" ] && [ -x "$DOTFILES_DIR/tools/build.sh" ]; then
    bash "$DOTFILES_DIR/tools/build.sh" --no-sudo --only soberano-theme-rs >/dev/null 2>&1 || true
fi

if [ ! -x "$BIN" ]; then
    echo "Erro: binário nativo $BIN ausente. Rode: bash $DOTFILES_DIR/tools/build.sh --only soberano-theme-rs" >&2
    exit 1
fi

exec "$BIN" preset "$@"
