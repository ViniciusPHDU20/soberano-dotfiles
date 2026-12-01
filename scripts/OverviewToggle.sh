#!/usr/bin/env bash
# ==============================================================================
# Ponte para o bind antigo (Super + A -> OverviewToggle.sh).
# Máquinas que puxaram a migração mas ainda não recarregaram o Hyprland
# continuam abrindo o overview nativo. Pode sair em uma release futura.
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")" && pwd)"
exec "$SCRIPT_DIR/soberano-overview.sh" "$@"
