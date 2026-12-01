#!/usr/bin/env bash
# ==============================================================================
# Soberano — migrações de versão
#
# Cada migrations/NNNN-*.sh roda uma única vez, em ordem. O marcador só é
# gravado depois de a migração sair com 0; falha interrompe a fila e volta a
# ser tentada na próxima execução. Contrato: toda migração é idempotente e
# silenciosa, sem perguntas — o que exige resposta continua no updater.
#
# Estado: ${XDG_STATE_HOME:-~/.local/state}/soberano/migrations/<id>.done
# Logs:   ${XDG_STATE_HOME:-~/.local/state}/soberano/logs/<id>.log
#
# Uso:
#   soberano-migrate             aplica as pendentes
#   soberano-migrate --list      mostra aplicadas e pendentes
#   soberano-migrate --dry-run   mostra o que seria aplicado
#   soberano-migrate --retry ID  esquece o marcador de ID (não executa)
# ==============================================================================
set -uo pipefail

SCRIPT_PATH="$(readlink -f "${BASH_SOURCE[0]}")"
SCRIPT_DIR="$(cd "$(dirname "$SCRIPT_PATH")" && pwd)"
DOTFILES_DIR="${DOTFILES_DIR:-$(cd "$SCRIPT_DIR/.." && pwd)}"
CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}"
CACHE_DIR="${XDG_CACHE_HOME:-$HOME/.cache}"
STATE_DIR="${XDG_STATE_HOME:-$HOME/.local/state}/soberano"
MIGRATIONS_DIR="$DOTFILES_DIR/migrations"
DONE_DIR="$STATE_DIR/migrations"
LOG_DIR="$STATE_DIR/logs"

MODE="apply"
RETRY_ID=""
POSITIONAL=""
for arg in "$@"; do
    case "$arg" in
        --list|-l) MODE="list" ;;
        --dry-run|-n) MODE="dry-run" ;;
        --retry) MODE="retry" ;;
        --retry=*) MODE="retry"; RETRY_ID="${arg#--retry=}" ;;
        -*) ;;
        *) POSITIONAL="$arg" ;;
    esac
done
[ "$MODE" = "retry" ] && [ -z "$RETRY_ID" ] && RETRY_ID="$POSITIONAL"
if [ "$MODE" = "retry" ] && [ -z "$RETRY_ID" ]; then
    printf 'uso: soberano-migrate --retry <id>\n' >&2
    exit 2
fi

say() { printf '%s\n' "$*" >&2; }

if [ "$MODE" = "retry" ]; then
    rm -f "$DONE_DIR/$RETRY_ID.done"
    say "marcador removido: $RETRY_ID (será tentada na próxima execução)"
    exit 0
fi

if [ ! -d "$MIGRATIONS_DIR" ]; then
    [ "$MODE" = "list" ] && say "nenhuma migração neste checkout."
    exit 0
fi

mkdir -p "$DONE_DIR" "$LOG_DIR" 2>/dev/null || {
    say "não foi possível criar $STATE_DIR"
    exit 1
}

# Uma migração por vez. O updater já tem o lock dele; este é para o comando
# manual ou o install.sh não atropelarem uma execução em andamento.
if [ "$MODE" != "list" ] && command -v flock >/dev/null 2>&1; then
    exec 8>"$STATE_DIR/migrations.lock"
    if ! flock -w 30 8; then
        say "outra execução de migrações está em andamento; nada feito."
        exit 0
    fi
fi

CURRENT_REV="$(git -C "$DOTFILES_DIR" rev-parse --short HEAD 2>/dev/null || echo 'desconhecida')"
applied=0
pending=0

for migration in "$MIGRATIONS_DIR"/[0-9][0-9][0-9][0-9]-*.sh; do
    [ -e "$migration" ] || continue
    id="$(basename "$migration" .sh)"
    summary="$(sed -n '3,4{s/^# *//;p;}' "$migration" | head -1 | cut -c1-64)"
    marker="$DONE_DIR/$id.done"

    if [ -e "$marker" ]; then
        case "$MODE" in
            list) printf '✓ %-32s %s\n' "$id" "$summary" ;;
        esac
        continue
    fi

    pending=$((pending + 1))
    case "$MODE" in
        list) printf '• %-32s %s\n' "$id" "$summary"; continue ;;
        dry-run) printf '→ aplicaria %-32s %s\n' "$id" "$summary"; continue ;;
    esac

    log="$LOG_DIR/$id.log"
    printf '→ aplicando %s\n' "$id"
    if ( cd "$DOTFILES_DIR" \
        && DOTFILES_DIR="$DOTFILES_DIR" CONFIG_DIR="$CONFIG_DIR" \
           CACHE_DIR="$CACHE_DIR" STATE_DIR="$STATE_DIR" \
           SOBERANO_MIGRATION_ID="$id" \
           bash "$migration" ) >"$log" 2>&1; then
        {
            printf 'applied=%s\n' "$(date -Is)"
            printf 'rev=%s\n' "$CURRENT_REV"
        } > "$marker.tmp" && mv -f "$marker.tmp" "$marker"
        applied=$((applied + 1))
        printf '✓ %s\n' "$id"
        # Migração silenciosa por padrão; o log guarda o detalhe.
        if [ -s "$log" ]; then
            sed 's/^/  /' "$log"
        fi
    else
        rc=$?
        printf '✗ %s falhou (rc=%s)\n' "$id" "$rc" >&2
        tail -n 20 "$log" | sed 's/^/  /' >&2
        say "log completo: $log"
        exit "$rc"
    fi
done

case "$MODE" in
    list|dry-run) ;;
    *) [ "$applied" -gt 0 ] && say "$applied migração(ões) aplicada(s)." || true ;;
esac
exit 0
