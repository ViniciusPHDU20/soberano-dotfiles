#!/usr/bin/env bash
# ==============================================================================
# Soberano Interaction Sound
# Plays one themed interaction sound for the active bundle.
#
# Usage:  soberano-sound.sh <event>
# Events: theme open close workspace notify error volume mute shot lock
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

VOLUME="${SOBERANO_SOUND_VOLUME:-0.55}"
DEBOUNCE_MS="${SOBERANO_SOUND_DEBOUNCE:-110}"

event="${1:-}"
case "$event" in
    theme|open|close|workspace|notify|error|volume|mute|shot|lock) ;;
    *) exit 0 ;;
esac

mkdir -p "$RUNTIME_DIR" 2>/dev/null || true

# Global mute switch: no event of any kind gets through.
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
            [ "${fs:-0}" != "0" ] && exit 0
        fi
        ;;
esac

theme="$(cat "$THEME_STATE" 2>/dev/null || true)"
[ -n "$theme" ] || theme="nordic-slate"

sound="${SOUNDS_DIR}/${theme}/${event}.opus"
[ -f "$sound" ] || sound="${SOUNDS_DIR}/nordic-slate/${event}.opus"
[ -f "$sound" ] || exit 0

# Debounce per event: volume keys repeat, menus open/close in bursts.
stamp="${RUNTIME_DIR}/${event}.ts"
now="$(date +%s%3N)"
last="$(cat "$stamp" 2>/dev/null || echo 0)"
if [ $(( now - last )) -lt "$DEBOUNCE_MS" ]; then
    exit 0
fi
printf '%s' "$now" > "$stamp"

if command -v pw-play >/dev/null 2>&1; then
    (pw-play --volume "$VOLUME" "$sound" >/dev/null 2>&1 &)
elif command -v paplay >/dev/null 2>&1; then
    (paplay --volume "$(awk -v v="$VOLUME" 'BEGIN{printf "%d", v*65536}')" "$sound" >/dev/null 2>&1 &)
else
    exit 0
fi
