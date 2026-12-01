#!/usr/bin/env bash
# ==============================================================================
# Soberano Overview Toggle
# Sobe o daemon nativo (GTK4 + layer-shell) se preciso e alterna o overlay.
#
# Uso: soberano-overview  (ou Super + A depois que o bind migrar)
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")" && pwd)"
BIN="$SCRIPT_DIR/soberano-overview-rs"
[ -x "$BIN" ] || BIN="$SCRIPT_DIR/../tools/soberano-overview-rs/target/release/soberano-overview-rs"
SOCK="${XDG_RUNTIME_DIR:-/run/user/$UID}/soberano-overview-rs.sock"

if [ ! -x "$BIN" ]; then
    notify-send -u low -a "Soberano" "Overview" "binário ausente: rode tools/build.sh --only soberano-overview-rs" 2>/dev/null || true
    exit 1
fi

# Se o daemon responde, só alterna. Se não, limpa socket órfão e sobe.
if ! "$BIN" --toggle 2>/dev/null; then
    rm -f "$SOCK"
    setsid "$BIN" </dev/null >/dev/null 2>&1 &
    for _ in $(seq 1 60); do
        [ -S "$SOCK" ] && break
        sleep 0.05
    done
    "$BIN" --toggle 2>/dev/null || true
fi
