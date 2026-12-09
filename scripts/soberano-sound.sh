#!/usr/bin/env bash
# ==============================================================================
# Soberano Interaction Sound
# Plays one themed interaction sound for the active bundle.
#
# Usage:  soberano-sound.sh <event>
# Events: theme open close workspace notify error volume mute shot lock boot
#
# Non-blocking, self-debounced, silent on failure. Reads the active theme from
# the same state file the bundle switcher writes, so changing theme changes the
# whole interaction set without restarting anything.
# ==============================================================================
set -uo pipefail

SCRIPT_PATH="$(readlink -f "${BASH_SOURCE[0]}")"
SCRIPT_DIR="$(cd "$(dirname "$SCRIPT_PATH")" && pwd)"
DOTFILES_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

SOUNDS_DIR="${DOTFILES_DIR}/sounds/themes"
CACHE_DIR="${XDG_CACHE_HOME:-$HOME/.cache}"
THEME_STATE="${CACHE_DIR}/soberano_active_sound.txt"
RUNTIME_DIR="${XDG_RUNTIME_DIR:-/tmp}/soberano-sound"

# Preferências persistentes (soberano-sound-ctl.sh escreve este arquivo).
# Lido com read nativo: nenhum processo extra por evento.
CONF="${XDG_CONFIG_HOME:-$HOME/.config}/soberano/sound.conf"
CFG_VOLUME=55
CFG_ENABLED=1
if [ -r "$CONF" ]; then
    while IFS='=' read -r key value; do
        key="${key//[[:space:]]/}"
        value="${value%%#*}"
        value="${value//[[:space:]]/}"
        case "$key" in
            volume)
                case "$value" in
                    ''|*[!0-9]*) ;;
                    *) CFG_VOLUME=$((10#$value)) ;;
                esac
                ;;
            enabled)
                case "$value" in
                    0) CFG_ENABLED=0 ;;
                    1) CFG_ENABLED=1 ;;
                esac
                ;;
        esac
    done < "$CONF"
fi
[ "$CFG_VOLUME" -lt 0 ] 2>/dev/null && CFG_VOLUME=0
[ "$CFG_VOLUME" -gt 100 ] 2>/dev/null && CFG_VOLUME=100

# Env still wins, for one-off overrides from a terminal.
if [ -n "${SOBERANO_SOUND_VOLUME:-}" ]; then
    VOLUME="$SOBERANO_SOUND_VOLUME"
else
    VOLUME="$(printf '%d.%02d' $((CFG_VOLUME / 100)) $((CFG_VOLUME % 100)))"
fi
DEBOUNCE_MS="${SOBERANO_SOUND_DEBOUNCE:-110}"

event="${1:-}"
case "$event" in
    theme|open|close|workspace|notify|error|volume|mute|shot|lock|boot) ;;
    *) exit 0 ;;
esac

mkdir -p "$RUNTIME_DIR" 2>/dev/null || true

# Persistent switch, then the session flag: no event of any kind gets through.
[ "$CFG_ENABLED" = "1" ] || exit 0
[ -f "$RUNTIME_DIR/muted" ] && exit 0

# Fullscreen guard. Open/close/workspace/notify are ambient — a game or a video
# should not get blips over it. Explicit actions (volume, mute, screenshot,
# lock, theme) always sound: the user pressed the key and wants the answer.
# `hyprctl -j activewindow` is ~5ms and is only paid on ambient events.
case "$event" in
    open|close|workspace|notify|error)
        if [ "${SOBERANO_SOUND_GAMING_GUARD:-1}" = "1" ] && command -v hyprctl >/dev/null 2>&1; then
            fs="$(hyprctl -j activewindow 2>/dev/null \
                | grep -o '"fullscreen":[[:space:]]*[0-9]*' \
                | grep -o '[0-9]*$' | head -1)"
            # Sem janela ativa o JSON vem vazio: ausência não é fullscreen.
            if [ -n "$fs" ] && [ "$fs" != "0" ]; then
                exit 0
            fi
        fi
        ;;
esac

theme="$(cat "$THEME_STATE" 2>/dev/null || true)"
if [ -z "$theme" ]; then
    # Sem estado ainda (checkout novo, ou update antes da primeira troca de
    # tema): deriva o slug do último bundle aplicado em vez de cair sempre no
    # primeiro. A lista espelha sound_slugs[] de soberano-theme.sh.
    fallback_slugs=(nordic-slate cyberpunk-glow catppuccin-velvet japanese-minimalist
                    everforest-mist crimson-eclipse aurora-soundstage tokyo-sakura
                    glassmorphism-frost rog-cyber-hud swiss-editorial retro-terminal
                    archipelago-float macos-dock stealth-dark blueprint-cyanotype
                    portal-c137 baphomet-sigil chronos-astrolabe radar-sonar
                    origami-paper synthwave-tape biolum-reef)
    id="$(cat "${CACHE_DIR}/soberano_active_theme.txt" 2>/dev/null || echo 1)"
    case "$id" in ''|*[!0-9]*) id=1 ;; esac
    if [ "$id" -lt 1 ] || [ "$id" -gt "${#fallback_slugs[@]}" ]; then id=1; fi
    theme="${fallback_slugs[$((id - 1))]}"
fi
[ -n "$theme" ] || theme="nordic-slate"

sound=""
ext_slug="$(cat "${CACHE_DIR}/soberano_active_ext_theme.txt" 2>/dev/null | tr -d '[:space:]' || true)"
if [[ "$ext_slug" =~ ^[a-z0-9][a-z0-9-]{0,46}[a-z0-9]$ ]]; then
    ext_dir="${XDG_DATA_HOME:-$HOME/.local/share}/soberano/themes/${ext_slug}/sounds"
    if [ -f "${ext_dir}/${event}.opus" ]; then
        sound="${ext_dir}/${event}.opus"
    elif [ "$event" = "boot" ] && [ -f "${ext_dir}/theme.opus" ]; then
        sound="${ext_dir}/theme.opus"
    fi
fi

if [ -z "$sound" ]; then
    sound="${SOUNDS_DIR}/${theme}/${event}.opus"
    # O chime de boot é a própria assinatura do bundle: um arquivo por tema já
    # existe, então não há assets extras só para o login.
    if [ ! -f "$sound" ] && [ "$event" = "boot" ]; then
        sound="${SOUNDS_DIR}/${theme}/theme.opus"
    fi
fi
[ -f "$sound" ] || sound="${SOUNDS_DIR}/nordic-slate/${event}.opus"
if [ ! -f "$sound" ] && [ "$event" = "boot" ]; then
    sound="${SOUNDS_DIR}/nordic-slate/theme.opus"
fi
[ -f "$sound" ] || exit 0

# Debounce per event: volume keys repeat, menus open/close in bursts.
stamp="${RUNTIME_DIR}/${event}.ts"
now="$(date +%s%3N)"
last="$(cat "$stamp" 2>/dev/null || echo 0)"
if [ $(( now - last )) -lt "$DEBOUNCE_MS" ]; then
    exit 0
fi
printf '%s' "$now" > "$stamp"

# Playback cascade. pw-play is the fast path; the plain retry covers a
# pw-play that rejects --volume; paplay covers PulseAudio; ffplay covers a
# libsndfile without Opus. One fork: the whole chain runs in the background.
(
    if command -v pw-play >/dev/null 2>&1; then
        pw-play --volume "$VOLUME" "$sound" >/dev/null 2>&1 && exit 0
        pw-play "$sound" >/dev/null 2>&1 && exit 0
    fi
    if command -v paplay >/dev/null 2>&1; then
        paplay --volume "$(awk -v v="$VOLUME" 'BEGIN{printf "%d", v*65536}')" "$sound" >/dev/null 2>&1 && exit 0
        paplay "$sound" >/dev/null 2>&1 && exit 0
    fi
    if command -v ffplay >/dev/null 2>&1; then
        ffplay -nodisp -autoexit -loglevel quiet \
            -volume "$(awk -v v="$VOLUME" 'BEGIN{printf "%d", v*100}')" "$sound" >/dev/null 2>&1
    fi
) >/dev/null 2>&1 &
