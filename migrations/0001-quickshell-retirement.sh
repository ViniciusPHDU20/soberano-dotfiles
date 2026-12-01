#!/usr/bin/env bash
# 0001 — aposentadoria do Quickshell: processo e link de configuração
# O overview QML saiu do repo; um qs remanescente segura a config e o socket
# antigos, e ~/.config/quickshell fica pendurado depois do pull.
set -uo pipefail

say() { printf '%s\n' "$*"; }

if pgrep -x qs >/dev/null 2>&1; then
    pkill -x qs 2>/dev/null || true
    for _ in $(seq 1 20); do
        pgrep -x qs >/dev/null 2>&1 || break
        sleep 0.1
    done
    pkill -9 -x qs 2>/dev/null || true
    say "qs encerrado"
fi

link="$CONFIG_DIR/quickshell"
if [ -L "$link" ] && [ ! -e "$link" ]; then
    rm -f "$link"
    say "link órfão removido: $link"
fi

# Bind antigo continua coberto pela ponte scripts/OverviewToggle.sh.
exit 0
