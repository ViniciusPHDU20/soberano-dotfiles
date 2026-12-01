#!/usr/bin/env bash
# 0003 — links pendurados para arquivos que saíram do repo
# Scripts renomeados/removidos deixam symlinks quebrados em ~/.config e
# ~/.local/bin. Só toca em link que aponta para dentro do DOTFILES_DIR.
set -uo pipefail

say() { printf '%s\n' "$*"; }

for dir in "$CONFIG_DIR" "${XDG_BIN_HOME:-$HOME/.local/bin}"; do
    [ -d "$dir" ] || continue
    for link in "$dir"/*; do
        [ -L "$link" ] || continue
        [ -e "$link" ] && continue
        target="$(readlink "$link" 2>/dev/null || true)"
        case "$target" in
            "$DOTFILES_DIR"/*) rm -f "$link"; say "removido: $link" ;;
        esac
    done
done
exit 0
