#!/usr/bin/env bash
# ==============================================================================
# Soberano Sound Control
# One place to turn the interaction sounds down, off, or back on.
#
# Usage:
#   soberano-sound-ctl.sh status          estado + volume + daemon
#   soberano-sound-ctl.sh volume <0-100>  ajusta e toca um teste
#   soberano-sound-ctl.sh on | off        liga / desliga de vez (persistente)
#   soberano-sound-ctl.sh toggle          alterna ligado/desligado
#   soberano-sound-ctl.sh test [evento]   toca um som agora
#   soberano-sound-ctl.sh reset           volta ao padrão (55%, ligado)
#
# Config: ~/.config/soberano/sound.conf — sobrevive a reboot, não depende de
# variável de ambiente. SOBERANO_SOUND_VOLUME ainda tem precedência, para
# overrides pontuais em um terminal.
# ==============================================================================
set -uo pipefail

SCRIPT_PATH="$(readlink -f "${BASH_SOURCE[0]}")"
SCRIPT_DIR="$(cd "$(dirname "$SCRIPT_PATH")" && pwd)"
DOTFILES_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
SOUND="$SCRIPT_DIR/soberano-sound.sh"

CONF_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/soberano"
CONF="$CONF_DIR/sound.conf"
RUNTIME="${XDG_RUNTIME_DIR:-/tmp}/soberano-sound"

DEFAULT_VOLUME=55
DEFAULT_ENABLED=1

CFG_VOLUME=$DEFAULT_VOLUME
CFG_ENABLED=$DEFAULT_ENABLED

read_conf() {
    CFG_VOLUME=$DEFAULT_VOLUME
    CFG_ENABLED=$DEFAULT_ENABLED
    [ -r "$CONF" ] || return 0

    local k v
    while IFS='=' read -r k v; do
        k="${k//[[:space:]]/}"
        v="${v%%#*}"
        v="${v//[[:space:]]/}"
        case "$k" in
            volume)
                case "$v" in
                    ''|*[!0-9]*) ;;
                    *) CFG_VOLUME=$((10#$v)) ;;
                esac
                ;;
            enabled)
                case "$v" in
                    0) CFG_ENABLED=0 ;;
                    1) CFG_ENABLED=1 ;;
                esac
                ;;
        esac
    done < "$CONF"

    [ "$CFG_VOLUME" -lt 0 ] 2>/dev/null && CFG_VOLUME=0
    [ "$CFG_VOLUME" -gt 100 ] 2>/dev/null && CFG_VOLUME=100
    return 0
}

write_conf() {
    mkdir -p "$CONF_DIR" || return 1
    cat > "$CONF" <<EOF
# Soberano — Sons de interação
# volume:  0 a 100
# enabled: 1 ligado | 0 desligado de vez
volume=$1
enabled=$2
EOF
}

daemon_state() {
    if flock -n "$RUNTIME/daemon.lock" true 2>/dev/null; then
        echo "parado"
    else
        echo "ativo"
    fi
}

usage() {
    sed -n '6,12p' "$SCRIPT_PATH" | sed 's/^# \{0,1\}//'
}

command="${1:-status}"
read_conf

case "$command" in
    status)
        if [ "$CFG_ENABLED" -eq 1 ]; then state="ligados"; else state="desligados"; fi
        printf 'sons      : %s\n' "$state"
        printf 'volume    : %s%%\n' "$CFG_VOLUME"
        printf 'daemon    : %s\n' "$(daemon_state)"
        printf 'config    : %s\n' "$CONF"
        if [ -f "$RUNTIME/muted" ]; then
            printf 'mudo      : sim (flag de sessão)\n'
        fi
        ;;

    volume)
        value="${2:-}"
        if [ -z "$value" ]; then
            printf 'volume atual: %s%%\n' "$CFG_VOLUME"
            exit 0
        fi
        case "$value" in
            ''|*[!0-9]*)
                printf 'volume precisa ser um número de 0 a 100\n' >&2
                exit 2
                ;;
        esac
        value=$((10#$value))
        if [ "$value" -lt 0 ] || [ "$value" -gt 100 ]; then
            printf 'volume fora da faixa: use 0 a 100\n' >&2
            exit 2
        fi
        write_conf "$value" "$CFG_ENABLED" || exit 1
        printf 'volume: %s%%\n' "$value"
        # O teste toca já com o volume novo, para o ouvido confirmar.
        SOBERANO_SOUND_VOLUME="$value" "$SOUND" theme >/dev/null 2>&1 || true
        ;;

    on)
        write_conf "$CFG_VOLUME" 1 || exit 1
        rm -f "$RUNTIME/muted" 2>/dev/null || true
        printf 'sons ligados (volume %s%%)\n' "$CFG_VOLUME"
        "$SOUND" test >/dev/null 2>&1 || true
        ;;

    off)
        write_conf "$CFG_VOLUME" 0 || exit 1
        printf 'sons desligados — reative com: %s on\n' "$(basename "$0")"
        ;;

    toggle)
        if [ "$CFG_ENABLED" -eq 1 ]; then
            "$0" off
        else
            "$0" on
        fi
        ;;

    test)
        event="${2:-theme}"
        case "$event" in
            theme|open|close|workspace|notify|error|volume|mute|shot|lock|boot) ;;
            *)
                printf 'evento inválido: %s\n' "$event" >&2
                exit 2
                ;;
        esac
        "$SOUND" "$event"
        printf 'teste: %s (volume %s%%)\n' "$event" "$CFG_VOLUME"
        ;;

    reset)
        write_conf "$DEFAULT_VOLUME" "$DEFAULT_ENABLED" || exit 1
        printf 'padrão restaurado: %s%%, ligado\n' "$DEFAULT_VOLUME"
        ;;

    -h|--help|help)
        usage
        ;;

    *)
        printf 'comando desconhecido: %s\n\n' "$command" >&2
        usage >&2
        exit 2
        ;;
esac
