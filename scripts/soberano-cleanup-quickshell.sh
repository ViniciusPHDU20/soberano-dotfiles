#!/usr/bin/env bash
# ==============================================================================
# Soberano — aposentadoria do Quickshell
# O overview nativo (soberano-overview-rs) substituiu o QML. A dotfile não
# referencia mais o `qs`; este script remove o pacote do sistema quando ele
# não é usado por mais nada.
#
# Uso: soberano-cleanup-quickshell [--yes] [--dry-run]
# ==============================================================================
set -uo pipefail

YES=false
DRY=false
for arg in "$@"; do
    case "$arg" in
        --yes|-y) YES=true ;;
        --dry-run|-n) DRY=true ;;
    esac
done

say() { printf '%s\n' "$*" >&2; }

command -v pacman >/dev/null 2>&1 || { say "pacman não encontrado; nada a fazer."; exit 0; }

if ! pacman -Qq quickshell >/dev/null 2>&1; then
    say "quickshell não está instalado."
    exit 0
fi

# Não remove um pacote que ainda sustenta outra coisa.
required=$(LC_ALL=C pacman -Qi quickshell 2>/dev/null | awk -F': ' '/^Required By/{print $2; exit}')
if [ -n "$required" ] && [ "$required" != "None" ]; then
    say "quickshell ainda é dependência de: $required"
    exit 1
fi

if pgrep -x qs >/dev/null 2>&1; then
    say "qs ainda está rodando; encerre com 'pkill qs' e tente de novo."
    exit 1
fi

if [ "$DRY" = true ]; then
    say "[dry-run] sudo pacman -Rns quickshell"
    exit 0
fi

if [ "$YES" != true ]; then
    printf 'Remover o pacote quickshell do sistema? [s/N] ' >&2
    read -r answer
    case "${answer:-}" in
        s|S|y|Y) ;;
        *) say "mantido."; exit 0 ;;
    esac
fi

sudo pacman -Rns --noconfirm quickshell
