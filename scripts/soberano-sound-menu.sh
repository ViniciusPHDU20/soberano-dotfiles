#!/usr/bin/env bash
# ==============================================================================
# Soberano Sound Menu (Fuzzel)
# Bound to: Super + Alt + M
# Ponto de entrada visual para o mesmo controle do soberano-sound-ctl.sh.
# ==============================================================================
set -uo pipefail

SCRIPT_PATH="$(readlink -f "${BASH_SOURCE[0]}")"
SCRIPT_DIR="$(cd "$(dirname "$SCRIPT_PATH")" && pwd)"
CTL="$SCRIPT_DIR/soberano-sound-ctl.sh"
CONF="${XDG_CONFIG_HOME:-$HOME/.config}/soberano/sound.conf"

current_volume=55
current_enabled=1
if [ -r "$CONF" ]; then
    while IFS='=' read -r k v; do
        k="${k//[[:space:]]/}"
        v="${v%%#*}"
        v="${v//[[:space:]]/}"
        case "$k" in
            volume)  case "$v" in ''|*[!0-9]*) ;; *) current_volume=$((10#$v)) ;; esac ;;
            enabled) case "$v" in 0) current_enabled=0 ;; 1) current_enabled=1 ;; esac ;;
        esac
    done < "$CONF"
fi

mark() { [ "$1" = "$2" ] && printf '👉 ' || printf '   '; }

options=(
    "$(mark 100 "$current_volume")󰕾 Volume 100%"
    "$(mark 75  "$current_volume")󰕾 Volume 75%"
    "$(mark 55  "$current_volume")󰕾 Volume 55% (padrão)"
    "$(mark 50  "$current_volume")󰕾 Volume 50%"
    "$(mark 25  "$current_volume")󰕾 Volume 25%"
    "$(mark 0   "$current_volume")󰖁 Volume 0% (mudo)"
)

if [ "$current_enabled" -eq 1 ]; then
    options+=("   󰒲 Desligar os sons")
else
    options+=("   󰒓 Ligar os sons")
fi

options+=(
    "   󰋋 Testar som"
    "   󰒓 Editar configuração"
    "   󰑐 Restaurar padrão (55%)"
)

chosen=$(printf '%s\n' "${options[@]}" | fuzzel --dmenu -p "󰕾 Sons do Sistema ❯ " -w 34 -l 10 || true)
[ -z "$chosen" ] && exit 0

choice="${chosen#👉 }"
choice="${choice#   }"

case "$choice" in
    *"Volume 100%"*) "$CTL" volume 100 ;;
    *"Volume 75%"*)  "$CTL" volume 75 ;;
    *"Volume 55%"*)  "$CTL" volume 55 ;;
    *"Volume 50%"*)  "$CTL" volume 50 ;;
    *"Volume 25%"*)  "$CTL" volume 25 ;;
    *"Volume 0%"*)   "$CTL" volume 0 ;;
    *"Desligar os sons") "$CTL" off ;;
    *"Ligar os sons")    "$CTL" on ;;
    *"Testar som")       "$CTL" test theme ;;
    *"Editar configuração")
        mkdir -p "$(dirname "$CONF")"
        [ -f "$CONF" ] || "$CTL" reset >/dev/null
        "${TERMINAL:-kitty}" -e "${EDITOR:-nano}" "$CONF" >/dev/null 2>&1 &
        ;;
    *"Restaurar padrão"*) "$CTL" reset ;;
esac
