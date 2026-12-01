#!/usr/bin/env bash
# ==============================================================================
# Soberano Overview Toggle
# Sobe o daemon nativo (GTK4 + layer-shell) se preciso e alterna o overlay.
#
# Compatibilidade com instalações antigas: o binário novo chega pelo git pull,
# mas o daemon antigo continua em memória e o artefato publicado pode ter sido
# compilado para outra CPU. Este launcher derruba o daemon obsoleto e, se o
# binário não executa (SIGILL/loader), recompila localmente.
#
# Uso: soberano-overview  (Super + A)
# ==============================================================================
set -uo pipefail

SCRIPT_DIR="$(cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")" && pwd)"
BIN="$SCRIPT_DIR/soberano-overview-rs"
[ -x "$BIN" ] || BIN="$SCRIPT_DIR/../tools/soberano-overview-rs/target/release/soberano-overview-rs"
SOCK="${XDG_RUNTIME_DIR:-/run/user/$UID}/soberano-overview-rs.sock"
CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}"

notify() {
    notify-send -u "$1" -a "Soberano" "Overview" "$2" 2>/dev/null || true
}

# Link órfão da era Quickshell: o diretório saiu do repo, o symlink ficou.
if [ -L "$CONFIG_DIR/quickshell" ] && [ ! -e "$CONFIG_DIR/quickshell" ]; then
    rm -f "$CONFIG_DIR/quickshell"
fi

# O Quickshell saiu do projeto: expõe a limpeza e avisa uma única vez que o
# pacote virou opcional. Roda em qualquer updater, inclusive nos antigos.
CLEANUP="$SCRIPT_DIR/soberano-cleanup-quickshell.sh"
PURGE_MARKER="${XDG_CACHE_HOME:-$HOME/.cache}/soberano-quickshell-hinted"
if [ -x "$CLEANUP" ] && [ ! -e "$PURGE_MARKER" ] && command -v pacman >/dev/null 2>&1 && pacman -Qq quickshell >/dev/null 2>&1; then
    mkdir -p "$HOME/.local/bin" 2>/dev/null || true
    ln -sfn "$CLEANUP" "$HOME/.local/bin/soberano-cleanup-quickshell" 2>/dev/null || true
    notify low "Quickshell não é mais usado. Remova com: soberano-cleanup-quickshell"
    mkdir -p "$(dirname "$PURGE_MARKER")" 2>/dev/null && : > "$PURGE_MARKER"
fi

if [ ! -x "$BIN" ]; then
    notify low "binário ausente: rode tools/build.sh --only soberano-overview-rs"
    exit 1
fi

daemon_pid() {
    pgrep -f '^/.*soberano-overview-rs$' 2>/dev/null | head -1
}

# Daemon vivo, mas nascido antes do binário atual: código velho em memória.
daemon_stale() {
    local pid start btime hz born built
    pid=$(daemon_pid) || return 1
    [ -n "$pid" ] || return 1
    start=$(awk '{print $22}' "/proc/$pid/stat" 2>/dev/null) || return 1
    btime=$(awk '/^btime/{print $2}' /proc/stat 2>/dev/null) || return 1
    hz=$(getconf CLK_TCK 2>/dev/null) || return 1
    [ -n "$start" ] && [ -n "$btime" ] && [ -n "$hz" ] || return 1
    born=$(( btime + start / hz ))
    built=$(stat -c %Y "$BIN" 2>/dev/null) || return 1
    [ "$built" -gt "$born" ]
}

rebuild() {
    local build="$SCRIPT_DIR/../tools/build.sh"
    [ -x "$build" ] || return 1
    notify low "preparando o overview para esta CPU..."
    bash "$build" --only soberano-overview-rs --no-sudo >/dev/null 2>&1
}

rc=0
timeout 3 "$BIN" --toggle >/dev/null 2>&1 || rc=$?

if [ "$rc" -eq 0 ]; then
    if daemon_stale; then
        # Overlay pode estar aberto: derruba e reabre no código novo.
        pkill -f '^/.*soberano-overview-rs$' 2>/dev/null || true
        sleep 0.15
    else
        exit 0
    fi
elif [ "$rc" -eq 124 ]; then
    # Daemon travado: recomeça.
    pkill -f '^/.*soberano-overview-rs$' 2>/dev/null || true
    sleep 0.15
elif [ "$rc" -ge 126 ]; then
    # SIGILL/SIGSEGV ou loader: artefato de outra máquina. Recompila uma vez.
    rebuild
fi

rm -f "$SOCK"
setsid "$BIN" </dev/null >/dev/null 2>&1 &

for _ in $(seq 1 120); do
    [ -S "$SOCK" ] && break
    sleep 0.05
done

if ! timeout 3 "$BIN" --toggle >/dev/null 2>&1; then
    notify critical "não abriu. Rode tools/build.sh --only soberano-overview-rs"
    exit 1
fi
