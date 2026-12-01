#!/usr/bin/env bash
# ==============================================================================
# Soberano Boot Chime
# Plays the active theme's signature once, after the audio server answers.
# Called from autostart.lua so the login has the same identity the theme has
# on every other event. The per-event hot path is not touched by this script.
# ==============================================================================
set -uo pipefail

SCRIPT_PATH="$(readlink -f "${BASH_SOURCE[0]}")"
SCRIPT_DIR="$(cd "$(dirname "$SCRIPT_PATH")" && pwd)"
SOUND="$SCRIPT_DIR/soberano-sound.sh"

# PipeWire/Pulse may still be bringing the sink up when Hyprland starts.
# Wait for it instead of firing the chime into a dead socket.
probe=()
if command -v pactl >/dev/null 2>&1; then
    probe=(pactl info)
elif command -v pw-cli >/dev/null 2>&1; then
    probe=(pw-cli info 0)
fi

if [ ${#probe[@]} -gt 0 ]; then
    for _ in $(seq 1 60); do
        "${probe[@]}" >/dev/null 2>&1 && break
        sleep 0.25
    done
else
    # No way to ask: give the session a fixed head start.
    sleep 2
fi

# The sink can answer a beat before the default route is set.
sleep 1

"$SOUND" boot
