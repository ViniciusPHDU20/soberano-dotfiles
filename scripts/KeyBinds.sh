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
exec python3 "${SCRIPT_DIR}/HyprKeybindsHUD.py"
