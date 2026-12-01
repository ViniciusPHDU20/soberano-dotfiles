#!/usr/bin/env bash
# 0002 — cache QML do Quickshell
# QML compilado e shaders ficam em ~/.cache/quickshell. Nada mais lê esse
# diretório; é lixo puro depois da aposentadoria.
set -uo pipefail

rm -rf "${CACHE_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}}/quickshell" 2>/dev/null || true
printf 'cache do quickshell limpo\n'
exit 0
