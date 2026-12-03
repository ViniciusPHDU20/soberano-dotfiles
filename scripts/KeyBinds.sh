#!/usr/bin/env bash
# ==============================================================================
# Soberano Keybindings HUD
# Bound to: Super + K | Super + H | Super + Shift + K
# ==============================================================================
set -euo pipefail

SCRIPT_PATH="$(readlink -f "${BASH_SOURCE[0]}")"
SCRIPT_DIR="$(cd "$(dirname "$SCRIPT_PATH")" && pwd)"
if [ -x "${SCRIPT_DIR}/soberano-keybinds-rs" ]; then
    exec "${SCRIPT_DIR}/soberano-keybinds-rs"
fi
if [ -x "${SCRIPT_DIR}/../tools/build.sh" ]; then
    bash "${SCRIPT_DIR}/../tools/build.sh" --only soberano-keybinds-rs --no-sudo >/dev/null 2>&1 || true
    [ -x "${SCRIPT_DIR}/soberano-keybinds-rs" ] && exec "${SCRIPT_DIR}/soberano-keybinds-rs"
fi
notify-send -u critical -a "Soberano Keybinds" "Binário ausente" "Execute tools/build.sh --only soberano-keybinds-rs" 2>/dev/null || true
exit 1
