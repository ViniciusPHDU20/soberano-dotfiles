#!/usr/bin/env bash
# ==============================================================================
# Soberano Dotfiles - Auto-Updater & Zero-Breakage Upgrade Engine
# Synchronizes local dotfiles with remote repository, preserves machine/runtime
# state, syncs symlinks & systemd units, rebuilds changed Rust tools, and
# reloads active desktop services selectively.
# ==============================================================================
set -euo pipefail

SCRIPT_PATH="$(readlink -f "${BASH_SOURCE[0]}")"
SCRIPT_DIR="$(cd "$(dirname "$SCRIPT_PATH")" && pwd)"
DOTFILES_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}"
STATE_DIR="${XDG_STATE_HOME:-$HOME/.local/state}/soberano"

BACKGROUND=false
RESUME=false
RESUME_FROM=""
RESUME_CONFLICT=false
for arg in "$@"; do
    case "$arg" in
        --background|--auto|--silent|--quiet|-q)
            BACKGROUND=true
            ;;
        --resume)
            RESUME=true
            ;;
        --resume=*)
            RESUME=true
            RESUME_FROM="${arg#--resume=}"
            ;;
        --stash-conflict)
            RESUME_CONFLICT=true
            ;;
    esac
done

IS_TTY=false
if [ -t 1 ]; then
    IS_TTY=true
fi

notify() {
    local title="$1"
    local msg="$2"
    local urgency="${3:-normal}"
    if [ "$IS_TTY" = true ]; then
        printf ":: [%s] %s\n" "$title" "$msg"
    fi
    # In background timer mode, suppress noisy "checking / up to date" popups
    if [ "$BACKGROUND" = true ] && [ "$urgency" = "low" ]; then
        return 0
    fi
    if command -v notify-send >/dev/null 2>&1; then
        notify-send -u "$urgency" -a "Soberano Dotfiles" "$title" "$msg" 2>/dev/null || true
    fi
}

# Quickshell aposentado: oferece a remoção uma vez. Com TTY pergunta no
# terminal; vindo do botão da barra (sem TTY) abre uma janela para a pergunta;
# no timer (--background) fica só o aviso do launcher.
offer_quickshell_retirement() {
    local marker="${XDG_CACHE_HOME:-$HOME/.cache}/soberano-quickshell-offered"
    [ -e "$marker" ] && return 0
    [ -d "$DOTFILES_DIR/config/quickshell" ] && return 0
    [ -x "$DOTFILES_DIR/scripts/soberano-cleanup-quickshell.sh" ] || return 0
    command -v pacman >/dev/null 2>&1 || return 0
    pacman -Qq quickshell >/dev/null 2>&1 || return 0

    if [ "$IS_TTY" = true ]; then
        bash "$DOTFILES_DIR/scripts/soberano-cleanup-quickshell.sh" || true
    elif [ "$BACKGROUND" != true ] && [ -n "${WAYLAND_DISPLAY:-}${DISPLAY:-}" ] \
        && command -v kitty >/dev/null 2>&1; then
        setsid kitty --title "Soberano — Quickshell" sh -c '
            "$1"
            printf "\nPressione Enter para fechar.\n"
            read -r _
        ' sh "$DOTFILES_DIR/scripts/soberano-cleanup-quickshell.sh" >/dev/null 2>&1 &
    fi
}

# ------------------------------------------------------------------------------
# Migrações versionadas: migrations/NNNN-*.sh rodam uma vez por máquina, mesmo
# quando não há commit novo (BEHIND=0). O executor fica no repo, então a lógica
# nova já vale na primeira execução em que este updater roda — inclusive vinda
# de builds antigas, que só precisam de um ciclo do timer/click para pegar.
# ------------------------------------------------------------------------------
run_migrations() {
    local migrate="$DOTFILES_DIR/scripts/soberano-migrate.sh"
    [ -x "$migrate" ] || return 0
    local out rc=0
    out=$(DOTFILES_DIR="$DOTFILES_DIR" CONFIG_DIR="$CONFIG_DIR" \
        bash "$migrate" 2>&1) || rc=$?
    if [ "$IS_TTY" = true ] && [ -n "$out" ]; then
        printf '%s\n' "$out"
    fi
    if [ "$rc" -ne 0 ]; then
        notify "Migração pendente" "Uma migração falhou; o restante da atualização foi mantido. O sistema tenta de novo na próxima execução. Log: ${STATE_DIR}/logs" "critical"
    fi
    return 0
}

# Guarda cópia + patch de tudo que o cliente editou em arquivo rastreado (e dos
# untracked, como user_binds.lua) antes de qualquer stash/reset. É o seguro
# contra o reset --hard do conflito.
EDIT_BACKUP_DIR=""
prune_edit_backups() {
    local old
    ls -1dt "$STATE_DIR"/backups/*/ 2>/dev/null | tail -n +11 | while IFS= read -r old; do
        rm -rf "$old"
    done || true
}

backup_tracked_edits() {
    local files=() rel ts dir
    mapfile -t files < <(
        git diff --name-only HEAD 2>/dev/null || true
        git ls-files --others --exclude-standard 2>/dev/null || true
    )
    # Os overrides do cliente são ignorados pelo git; entram sempre na cópia.
    for rel in "$DOTFILES_DIR"/config/hypr/config/user_*.lua; do
        [ -f "$rel" ] || continue
        files+=("${rel#"$DOTFILES_DIR/"}")
    done
    [ ${#files[@]} -gt 0 ] || return 0

    ts="$(date +%Y%m%d-%H%M%S)"
    dir="$STATE_DIR/backups/$ts"
    mkdir -p "$dir/files" 2>/dev/null || return 0

    for rel in "${files[@]}"; do
        case " ${RUNTIME_FILES[*]-} ${LOCAL_BINARIES[*]-} " in
            *" $rel "*) continue ;;
        esac
        [ -f "$DOTFILES_DIR/$rel" ] || continue
        mkdir -p "$dir/files/$(dirname "$rel")"
        cp -a "$DOTFILES_DIR/$rel" "$dir/files/$rel" 2>/dev/null || true
    done
    git diff --binary HEAD > "$dir/tracked.patch" 2>/dev/null || true
    printf '%s\n' "${files[@]}" > "$dir/ARQUIVOS.txt"
    EDIT_BACKUP_DIR="$dir"
    mkdir -p "$STATE_DIR"
    printf '%s\n' "$dir" > "$STATE_DIR/last-edit-backup"
    prune_edit_backups
}

# Gate pós-reload: se o Hyprland recusar a config nova, avisa com o commit
# anterior e o backup à mão em vez de deixar o desktop silenciosamente torto.
check_hypr_config() {
    local old_rev="${1:-}"
    command -v hyprctl >/dev/null 2>&1 || return 0
    [ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ] || return 0

    local errors
    errors="$(hyprctl configerrors 2>/dev/null || true)"
    case "$errors" in
        ""|"no errors"*)
            mkdir -p "$STATE_DIR" 2>/dev/null || true
            git rev-parse HEAD > "$STATE_DIR/last-good-rev" 2>/dev/null || true
            return 0
            ;;
    esac

    local detail backup_note=""
    detail="$(printf '%s' "$errors" | head -3 | tr '\n' ' ')"
    [ -n "${EDIT_BACKUP_DIR:-}" ] && backup_note=" Edições: ${EDIT_BACKUP_DIR}."
    notify "Hyprland recusou a configuração" \
        "Erro depois do commit ${old_rev:-anterior}. Para voltar: git reset --hard ${old_rev:-HEAD^} && hyprctl reload.${backup_note} ${detail}" \
        "critical"
}

# Updaters anteriores ao backup de runtime podiam deixar o índice não
# resolvido (`git stash pop` falhou e ninguém olhou). Sem isso, todo pull
# seguinte falha e a máquina fica presa numa versão antiga para sempre.
recover_unmerged_tree() {
    git ls-files -u 2>/dev/null | grep -q . || return 0

    local ts dir rel
    ts="$(date +%Y%m%d-%H%M%S)"
    dir="$STATE_DIR/backups/${ts}-conflito"
    mkdir -p "$dir/files" 2>/dev/null || return 0

    while IFS= read -r rel; do
        [ -n "$rel" ] || continue
        [ -f "$DOTFILES_DIR/$rel" ] || continue
        mkdir -p "$dir/files/$(dirname "$rel")"
        cp -a "$DOTFILES_DIR/$rel" "$dir/files/$rel" 2>/dev/null || true
    done < <(
        git diff --name-only HEAD 2>/dev/null || true
        git diff --name-only --diff-filter=U 2>/dev/null || true
    )
    git diff HEAD --binary > "$dir/working-tree.patch" 2>/dev/null || true
    git stash show -p --binary "stash@{0}" > "$dir/stash-0.patch" 2>/dev/null || true
    git stash list > "$dir/stashes.txt" 2>/dev/null || true
    printf 'recuperado em %s, HEAD %s\n' "$(date -Is)" "$(git rev-parse --short HEAD 2>/dev/null || echo '?')" \
        > "$dir/LEIA-ME.txt"

    git reset --hard HEAD --quiet 2>/dev/null || true
    EDIT_BACKUP_DIR="$dir"
    mkdir -p "$STATE_DIR" 2>/dev/null || true
    printf '%s\n' "$dir" > "$STATE_DIR/last-edit-backup"
    prune_edit_backups
    notify "Conflitos antigos recuperados" \
        "Restos de uma atualização anterior foram limpos. Suas edições estão em ${dir} e no git stash. O desktop volta a receber atualizações." \
        "normal"
}

# O updater mudou no pull? Re-executa o arquivo recém-chegado e deixa a lógica
# nova terminar o serviço na mesma execução, sem esperar o próximo ciclo.
reexec_if_updater_changed() {
    local old_head="$1" new_head="$2"
    [ "$RESUME" = true ] && return 0
    git diff --quiet "$old_head" "$new_head" -- scripts/soberano-update.sh 2>/dev/null && return 0

    local args=("--resume=$old_head")
    [ "$BACKGROUND" = true ] && args+=("--background")
    [ "${STASH_CONFLICT:-false}" = true ] && args+=("--stash-conflict")
    [ "$IS_TTY" = true ] && printf ':: Novo atualizador recebido; retomando com a lógica nova...\n'
    # O exec não dispara o trap EXIT; a cauda já restaurou tudo o que precisava.
    [ -n "${BACKUP_DIR:-}" ] && rm -rf "$BACKUP_DIR"
    exec bash "$SCRIPT_PATH" "${args[@]}"
}

# Single-instance lock (prevents systemd timer / Wayle click / CLI collisions)
LOCK_FILE="${XDG_RUNTIME_DIR:-/tmp}/soberano-update.lock"
exec 9>"$LOCK_FILE"
if ! flock -n 9; then
    [ "$IS_TTY" = true ] && printf ":: Outra atualização do Soberano Dotfiles já está em andamento.\n"
    exit 0
fi

export GIT_TERMINAL_PROMPT=0

# 1. Verify Git Repository & Connectivity
if [ ! -d "$DOTFILES_DIR/.git" ]; then
    notify "Soberano Dotfiles" "Erro: Diretório $DOTFILES_DIR não é um repositório git." "critical"
    exit 1
fi

if [ "$RESUME" = false ]; then
    notify "Soberano Dotfiles" "Verificando atualizações no GitHub..." "low"

    if ! curl -fsS --head --request GET https://github.com --max-time 4 >/dev/null 2>&1; then
        notify "Soberano Dotfiles" "Sem conexão ou GitHub inacessível no momento." "low"
        exit 0
    fi
fi

cd "$DOTFILES_DIR"

# Recover from any aborted prior rebase/merge state
if [ -d ".git/rebase-merge" ] || [ -d ".git/rebase-apply" ]; then
    git rebase --abort 2>/dev/null || true
fi
if [ -f ".git/MERGE_HEAD" ]; then
    git merge --abort 2>/dev/null || true
fi

recover_unmerged_tree

BRANCH=$(git symbolic-ref --short HEAD 2>/dev/null || echo "")
if [ -z "$BRANCH" ]; then
    notify "Soberano Dotfiles" "Repositório em detached HEAD; atualização automática ignorada." "normal"
    exit 0
fi

# 2. Fetch Remote Changes
if [ "$RESUME" = false ]; then
    git -c gc.auto=0 fetch origin "$BRANCH" --quiet 2>/dev/null || exit 0
    REMOTE=$(git rev-parse "origin/$BRANCH" 2>/dev/null || true)

    if [ -z "$REMOTE" ]; then
        notify "Soberano Dotfiles" "Não foi possível contactar origin/$BRANCH." "low"
        exit 0
    fi

    BEHIND=$(git rev-list --count "HEAD..origin/$BRANCH" 2>/dev/null || echo "0")

    if [ "$BEHIND" -eq 0 ]; then
        SHORT_LOCAL=$(git rev-parse --short HEAD 2>/dev/null || echo "ok")
        notify "Soberano Dotfiles" "✓ Seu sistema já está na versão mais recente (${SHORT_LOCAL})." "low"
        run_migrations
        offer_quickshell_retirement
        exit 0
    fi
fi

# 3. Backup Runtime / Machine-Specific State Before Pulling
if [ "$RESUME" = false ]; then
    notify "Atualização Detectada" "Aplicando ${BEHIND} atualização(ões) do Soberano Dotfiles..." "normal"
fi

BACKUP_DIR=$(mktemp -d)
trap 'rm -rf "$BACKUP_DIR"' EXIT

RUNTIME_FILES=(
    "config/btop/themes/matugen.theme"
    "config/fish/fish_variables"
    "config/fuzzel/colors.ini"
    "config/fuzzel/fuzzel.ini"
    "config/hypr/config/animations.lua"
    "config/hypr/config/colors_dynamic.lua"
    "config/hypr/config/gaps_dynamic.lua"
    "config/hypr/config/monitors.lua"
    "config/hypr/config/hardware.lua"
    "config/kitty/kitty.conf"
    "config/kitty/themes/matugen.conf"
    "config/wayle/config.toml"
    "config/wayle/styles/index.scss"
)
LOCAL_BINARIES=(
    "scripts/display-picker-rs"
    "scripts/wallpaper-picker-rs"
    "scripts/soberano-cockpit-bar-rs"
    "scripts/soberano-draft-ruler-rs"
    "scripts/soberano-theme-hud-rs"
    "scripts/soberano-theme-rs"
    "scripts/soberano-overview-rs"
    "scripts/soberano-soundd-rs"
    "scripts/soberano-keybinds-rs"
    "scripts/soberano-hardware-menu-rs"
    "scripts/soberano-wallpaper-watcher-rs"
    "scripts/soberano-dashboard-rs"
    "scripts/soberano-cursors-gen-rs"
    "scripts/soberano-sysup-rs"
)

BACKED_UP_RUNTIME=()
STASHED=false
STASH_CONFLICT=false
if [ "$RESUME" = false ]; then
    # Cópia durável das edições do cliente antes de qualquer checkout/stash.
    backup_tracked_edits

    for rel in "${RUNTIME_FILES[@]}" "${LOCAL_BINARIES[@]}"; do
        if git ls-files --error-unmatch "$rel" >/dev/null 2>&1; then
            if [ -f "$DOTFILES_DIR/$rel" ] && ! git diff --quiet HEAD -- "$rel" 2>/dev/null; then
                mkdir -p "$BACKUP_DIR/$(dirname "$rel")"
                cp -a "$DOTFILES_DIR/$rel" "$BACKUP_DIR/$rel"
                BACKED_UP_RUNTIME+=("$rel")
                git checkout -- "$rel" 2>/dev/null || true
            fi
        fi
    done

    # Stash only remaining non-runtime local modifications (if any)
    BEFORE_STASH=$(git rev-parse -q --verify refs/stash 2>/dev/null || echo "")
    if ! git diff-index --quiet HEAD -- 2>/dev/null; then
        git stash push -m "soberano-auto-update" --quiet 2>/dev/null || true
        AFTER_STASH=$(git rev-parse -q --verify refs/stash 2>/dev/null || echo "")
        if [ "$BEFORE_STASH" != "$AFTER_STASH" ]; then
            STASHED=true
        fi
    fi
fi

restore_runtime_backups() {
    local changed_files="${1:-}"
    local wayle_upstream_changed=false
    if printf '%s\n' "$changed_files" | grep -qx "config/wayle/config.toml"; then
        wayle_upstream_changed=true
    fi

    for rel in "${BACKED_UP_RUNTIME[@]}"; do
        [ -f "$BACKUP_DIR/$rel" ] || continue

        # Skip restoring precompiled binaries if their Rust crate source changed upstream
        case "$rel" in
            scripts/wallpaper-picker-rs)
                if printf '%s\n' "$changed_files" | grep -q "^tools/wallpaper-picker-rs/"; then
                    continue
                fi
                ;;
            scripts/display-picker-rs)
                if printf '%s\n' "$changed_files" | grep -q "^tools/display-picker-rs/"; then
                    continue
                fi
                ;;
            scripts/soberano-cockpit-bar-rs)
                if printf '%s\n' "$changed_files" | grep -q "^tools/soberano-cockpit-bar-rs/"; then
                    continue
                fi
                ;;
            scripts/soberano-draft-ruler-rs)
                if printf '%s\n' "$changed_files" | grep -q "^tools/soberano-draft-ruler-rs/"; then
                    continue
                fi
                ;;
            scripts/soberano-theme-hud-rs)
                if printf '%s\n' "$changed_files" | grep -q "^tools/soberano-theme-hud-rs/"; then
                    continue
                fi
                ;;
            scripts/soberano-theme-rs)
                if printf '%s\n' "$changed_files" | grep -q "^tools/soberano-theme-rs/"; then
                    continue
                fi
                ;;
            scripts/soberano-overview-rs)
                if printf '%s\n' "$changed_files" | grep -q "^tools/soberano-overview-rs/"; then
                    continue
                fi
                ;;
            scripts/soberano-soundd-rs)
                if printf '%s\n' "$changed_files" | grep -q "^tools/soberano-soundd-rs/"; then
                    continue
                fi
                ;;
            scripts/soberano-keybinds-rs)
                if printf '%s\n' "$changed_files" | grep -q "^tools/soberano-keybinds-rs/"; then
                    continue
                fi
                ;;
            scripts/soberano-hardware-menu-rs)
                if printf '%s\n' "$changed_files" | grep -q "^tools/soberano-hardware-menu-rs/"; then
                    continue
                fi
                ;;
            scripts/soberano-wallpaper-watcher-rs)
                if printf '%s\n' "$changed_files" | grep -q "^tools/soberano-wallpaper-watcher-rs/"; then
                    continue
                fi
                ;;
            scripts/soberano-dashboard-rs)
                if printf '%s\n' "$changed_files" | grep -q "^tools/soberano-dashboard-rs/"; then
                    continue
                fi
                ;;
            scripts/soberano-cursors-gen-rs)
                if printf '%s\n' "$changed_files" | grep -q "^tools/soberano-cursors-gen-rs/"; then
                    continue
                fi
                ;;
            scripts/soberano-sysup-rs)
                if printf '%s\n' "$changed_files" | grep -q "^tools/soberano-sysup-rs/"; then
                    continue
                fi
                ;;
        esac

        if [ "$rel" = "config/wayle/config.toml" ] && [ "$wayle_upstream_changed" = true ] && [ -f "$DOTFILES_DIR/config/wayle/config.toml" ]; then
            # Keep new upstream Wayle schema/modules while preserving client wallpaper, theme & location
            python3 - "$BACKUP_DIR/config/wayle/config.toml" "$DOTFILES_DIR/config/wayle/config.toml" "$DOTFILES_DIR" <<'PY' || true
import re, sys

old_path, new_path, dotfiles_dir = sys.argv[1], sys.argv[2], sys.argv[3]
with open(old_path, "r", encoding="utf-8", errors="ignore") as f:
    old_txt = f.read()
with open(new_path, "r", encoding="utf-8", errors="ignore") as f:
    new_txt = f.read()

for key in ("wallpaper", "cycling-directory", "matugen-scheme", "theming-monitor", "location", "icon-override"):
    m = re.search(rf'^({re.escape(key)}\s*=\s*"[^"]*")', old_txt, flags=re.MULTILINE)
    if m:
        new_txt = re.sub(rf'^{re.escape(key)}\s*=\s*"[^"]*"', lambda _: m.group(1), new_txt, count=1, flags=re.MULTILINE)

m_contrast = re.search(r'^(matugen-contrast\s*=\s*-?[0-9.]+)', old_txt, flags=re.MULTILINE)
if m_contrast:
    new_txt = re.sub(r'^matugen-contrast\s*=\s*-?[0-9.]+', lambda _: m_contrast.group(1), new_txt, count=1, flags=re.MULTILINE)

new_txt = re.sub(r"/home/[^/\"]*/dotfiles", dotfiles_dir, new_txt)

with open(new_path, "w", encoding="utf-8") as f:
    f.write(new_txt)
PY
            continue
        fi

        if [ "$rel" = "config/fuzzel/fuzzel.ini" ] && printf '%s\n' "$changed_files" | grep -qx "config/fuzzel/fuzzel.ini" && [ -f "$DOTFILES_DIR/config/fuzzel/fuzzel.ini" ]; then
            _old_ico=$(sed -n 's/^icon-theme=\(.*\)$/\1/p' "$BACKUP_DIR/config/fuzzel/fuzzel.ini" | head -1)
            if [ -n "$_old_ico" ]; then
                sed -i "s/^icon-theme=.*/icon-theme=${_old_ico}/" "$DOTFILES_DIR/config/fuzzel/fuzzel.ini" 2>/dev/null || true
            fi
            continue
        fi

        if [ "$rel" = "config/wayle/styles/index.scss" ] && printf '%s\n' "$changed_files" | grep -qE "^(config/wayle/|scripts/WayleBarPresetSelect\.sh$|scripts/soberano-theme-rs$|tools/soberano-theme-rs/)"; then
            continue
        fi

        mkdir -p "$DOTFILES_DIR/$(dirname "$rel")"
        cp -a "$BACKUP_DIR/$rel" "$DOTFILES_DIR/$rel"
    done
}

sync_symlinks_and_units() {
    mkdir -p "$CONFIG_DIR" "$CONFIG_DIR/systemd/user" "$HOME/.local/bin"

    # Ensure all config subdirectories are linked into ~/.config
    local configs=(hypr wayle matugen fuzzel kitty btop fastfetch fish swappy)
    for dir in "${configs[@]}"; do
        [ -d "$DOTFILES_DIR/config/$dir" ] || continue
        local target="${CONFIG_DIR}/${dir}"
        if [ -L "$target" ]; then
            if [ "$(readlink -f "$target" 2>/dev/null || true)" != "$(readlink -f "$DOTFILES_DIR/config/$dir")" ]; then
                ln -sfnT "$DOTFILES_DIR/config/$dir" "$target"
            fi
        elif [ ! -e "$target" ]; then
            ln -sfnT "$DOTFILES_DIR/config/$dir" "$target"
        fi
    done

    # Solta links que apontavam para diretórios ou scripts removidos do repo
    # (ex.: ~/.config/quickshell ou scripts antigos em ~/.local/bin).
    for dir in "$CONFIG_DIR" "$HOME/.local/bin"; do
        [ -d "$dir" ] || continue
        for link in "$dir"/*; do
            [ -L "$link" ] || continue
            [ -e "$link" ] && continue
            case "$(readlink "$link" 2>/dev/null || true)" in
                "$DOTFILES_DIR"/*) rm -f "$link" ;;
            esac
        done
    done

    # Ensure CLI & binary symlinks in ~/.local/bin stay current
    ln -sfn "$DOTFILES_DIR/scripts/soberano-update.sh" "$HOME/.local/bin/soberano-update"
    ln -sfn "$DOTFILES_DIR/scripts/soberano-theme.sh" "$HOME/.local/bin/soberano-theme"
    ln -sfn "$DOTFILES_DIR/scripts/soberano-sound-ctl.sh" "$HOME/.local/bin/soberano-sounds" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-power-profile.sh" "$HOME/.local/bin/soberano-power-profile"
    ln -sfn "$DOTFILES_DIR/scripts/display-picker-rs" "$HOME/.local/bin/display-picker-rs" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/display-picker-rs" "$HOME/.local/bin/soberano-monitors" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/display-picker-rs" "$HOME/.local/bin/monitor-select" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/wallpaper-picker-rs" "$HOME/.local/bin/wallpaper-picker-rs" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-cockpit-bar-rs" "$HOME/.local/bin/soberano-cockpit-bar-rs" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-draft-ruler-rs" "$HOME/.local/bin/soberano-draft-ruler-rs" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-theme-hud-rs" "$HOME/.local/bin/soberano-theme-hud-rs" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-theme-rs" "$HOME/.local/bin/soberano-theme-rs" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-keybinds-rs" "$HOME/.local/bin/soberano-keybinds-rs" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-hardware-menu-rs" "$HOME/.local/bin/soberano-hardware-menu-rs" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-wallpaper-watcher-rs" "$HOME/.local/bin/soberano-wallpaper-watcher-rs" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-dashboard-rs" "$HOME/.local/bin/soberano-dashboard-rs" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-dashboard-rs" "$HOME/.local/bin/soberano-dashboard" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-cursors-gen-rs" "$HOME/.local/bin/soberano-cursors-gen-rs" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-sysup-rs" "$HOME/.local/bin/soberano-sysup-rs" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-sysup-rs" "$HOME/.local/bin/soberano-sysup" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-sysup-run.sh" "$HOME/.local/bin/soberano-sysup-run" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-overview.sh" "$HOME/.local/bin/soberano-overview" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-cleanup-quickshell.sh" "$HOME/.local/bin/soberano-cleanup-quickshell" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-migrate.sh" "$HOME/.local/bin/soberano-migrate" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-livewallpaper.sh" "$HOME/.local/bin/soberano-livewallpaper" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-livewallpaper.sh" "$HOME/.local/bin/livewallpaper" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/soberano-hardware-menu-rs" "$HOME/.local/bin/soberano-hardware-menu" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/ScreenShot.sh" "$HOME/.local/bin/soberano-screenshot" 2>/dev/null || true
    ln -sfn "$DOTFILES_DIR/scripts/ScreenShot.sh" "$HOME/.local/bin/screenshot" 2>/dev/null || true

    # Sync updated systemd user units (including drop-ins like wayle.service.d/*.conf)
    local unit_updated=false
    if [ -d "$DOTFILES_DIR/config/systemd/user" ]; then
        while IFS= read -r -d '' unit; do
            local rel_unit="${unit#"$DOTFILES_DIR/config/systemd/user/"}"
            local dst="$CONFIG_DIR/systemd/user/$rel_unit"
            local tmp_unit="$BACKUP_DIR/unit_$(echo "$rel_unit" | tr '/' '_')"
            sed "s|%h/dotfiles|${DOTFILES_DIR}|g" "$unit" > "$tmp_unit"
            mkdir -p "$(dirname "$dst")"
            if [ ! -f "$dst" ] || ! cmp -s "$tmp_unit" "$dst"; then
                cp -f "$tmp_unit" "$dst"
                unit_updated=true
            fi
        done < <(find "$DOTFILES_DIR/config/systemd/user" -type f -print0)
    fi

    if [ "$unit_updated" = true ] && command -v systemctl >/dev/null 2>&1; then
        systemctl --user daemon-reload 2>/dev/null || true
    fi
}

# 4. Pull Upstream Updates
# A cauda pós-pull vive em post_pull(), definida abaixo: o caminho de re-exec
# (updater novo chegou no pull) e o caminho normal chamam a mesma sequência.

post_pull() {
    # Fix permissions
    chmod +x "$DOTFILES_DIR"/scripts/*.sh "$DOTFILES_DIR"/scripts/*.py "$DOTFILES_DIR"/scripts/*-rs "$DOTFILES_DIR/tools/build.sh" 2>/dev/null || true

    # 1. Selectively compile changed/missing/broken Rust crates FIRST so newly linked
    # tools and preset HUD daemons already run native code before restarting desktop UI.
    CRATES_TO_BUILD=()
    for crate in wallpaper-picker-rs display-picker-rs soberano-cockpit-bar-rs soberano-draft-ruler-rs soberano-theme-hud-rs soberano-theme-rs soberano-overview-rs soberano-soundd-rs soberano-keybinds-rs soberano-hardware-menu-rs soberano-wallpaper-watcher-rs soberano-dashboard-rs soberano-cursors-gen-rs soberano-sysup-rs; do
        bin_path="$DOTFILES_DIR/scripts/$crate"
        rc=0
        if [ -x "$bin_path" ]; then
            WAYLAND_DISPLAY="" DISPLAY="" timeout 1 "$bin_path" --help >/dev/null 2>&1 || rc=$?
        else
            rc=127
        fi
        if printf '%s\n' "$CHANGED_FILES" | grep -q "^tools/$crate/" || [ "$rc" -eq 127 ] || [ "$rc" -eq 132 ] || [ "$rc" -eq 139 ]; then
            CRATES_TO_BUILD+=("$crate")
        fi
    done

    if [ ${#CRATES_TO_BUILD[@]} -gt 0 ] && [ -f "$DOTFILES_DIR/tools/build.sh" ]; then
        ONLY_ARG=$(IFS=','; echo "${CRATES_TO_BUILD[*]}")
        bash "$DOTFILES_DIR/tools/build.sh" --only "$ONLY_ARG" --no-sudo >/dev/null 2>&1 || true
    fi

    # 2. Sync config symlinks, ~/.local/bin links, and systemd user units
    sync_symlinks_and_units

    # 3. Re-import Wayle SVG icons BEFORE restarting Wayle or applying a bar preset
    if printf '%s\n' "$CHANGED_FILES" | grep -qE "^config/wayle/" && command -v wayle >/dev/null 2>&1; then
        wayle icons setup >/dev/null 2>&1 || true
        [ -d "$DOTFILES_DIR/config/wayle/icons" ] && wayle icons import "$DOTFILES_DIR/config/wayle/icons" >/dev/null 2>&1 || true
        wayle icons sync >/dev/null 2>&1 || true
        mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}" 2>/dev/null || true
        touch "${XDG_CACHE_HOME:-$HOME/.cache}/soberano_wayle_icons.stamp" 2>/dev/null || true
    fi

    # 4. Re-apply user's saved Wayle bar preset if Wayle config/styles or preset script changed
    PRESET_STATE="${XDG_CACHE_HOME:-$HOME/.cache}/soberano_wayle_preset.txt"
    WAYLE_RELOADED=false
    if printf '%s\n' "$CHANGED_FILES" | grep -qE "^(config/wayle/config\.toml|config/wayle/styles/|scripts/WayleBarPresetSelect\.sh|scripts/soberano-theme-rs|tools/soberano-theme-rs/)"; then
        if [ -f "$PRESET_STATE" ]; then
            SAVED_PRESET=$(tr -d '[:space:]' < "$PRESET_STATE" 2>/dev/null || true)
            if [[ "$SAVED_PRESET" =~ ^[0-9]+$ ]] && [ -x "$DOTFILES_DIR/scripts/WayleBarPresetSelect.sh" ]; then
                "$DOTFILES_DIR/scripts/WayleBarPresetSelect.sh" "$SAVED_PRESET" >/dev/null 2>&1 || true
                WAYLE_RELOADED=true
            fi
        fi
    fi

    # O daemon do overview segura o inode antigo depois de o binário ser
    # trocado no disco; derruba para o próximo Super + A abrir o build novo.
    if printf '%s\n' "$CHANGED_FILES" | grep -qE "^(scripts/soberano-overview-rs|tools/soberano-overview-rs/)"; then
        pkill -f '^/.*soberano-overview-rs$' 2>/dev/null || true
    fi

    # Targeted reload of desktop services
    if printf '%s\n' "$CHANGED_FILES" | grep -q "^config/hypr/"; then
        if command -v hyprctl >/dev/null 2>&1 && [ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ]; then
            hyprctl reload >/dev/null 2>&1 || true
            sleep 0.5
            check_hypr_config "$OLD_HEAD"
        fi
    fi

    # A carcaça Quickshell não tem mais config no repo; encerra se ainda roda.
    if printf '%s\n' "$CHANGED_FILES" | grep -q "^config/quickshell/"; then
        pkill -x qs 2>/dev/null || true
    fi

    if [ "$WAYLE_RELOADED" = false ] && printf '%s\n' "$CHANGED_FILES" | grep -qE "^(config/wayle/|config/systemd/user/wayle\.service\.d/)"; then
        if command -v systemctl >/dev/null 2>&1 && systemctl --user is-active --quiet wayle.service 2>/dev/null; then
            systemctl --user restart wayle.service >/dev/null 2>&1 || true
        fi
    fi

    # Sound daemon (Rust native). Restart on code change, start when absent,
    # and clean up any lingering legacy Python daemon if present.
    SOUND_DAEMON_RS="$DOTFILES_DIR/scripts/soberano-soundd-rs"
    SOUND_SOCK_GLOB="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"/hypr/*/.socket.sock
    if compgen -G "$SOUND_SOCK_GLOB" >/dev/null; then
        if printf '%s\n' "$CHANGED_FILES" | grep -qE "^(scripts/soberano-sound|tools/soberano-soundd-rs/|sounds/)"; then
            pkill -x "soberano-soundd-rs" 2>/dev/null || true
            pkill -f "soberano-soundd\.py" 2>/dev/null || true
            for _ in $(seq 1 20); do
                pgrep -x "soberano-soundd-rs" >/dev/null 2>&1 || break
                sleep 0.1
            done
            pkill -9 -x "soberano-soundd-rs" 2>/dev/null || true
            pkill -9 -f "soberano-soundd\.py" 2>/dev/null || true
        fi
        if ! pgrep -x "soberano-soundd-rs" >/dev/null 2>&1; then
            if [ -x "$SOUND_DAEMON_RS" ]; then
                setsid -f "$SOUND_DAEMON_RS" >/dev/null 2>&1 || true
            fi
        fi
    fi

    if printf '%s\n' "$CHANGED_FILES" | grep -q "^tools/soberano-cockpit-bar-rs/"; then
        if command -v systemctl >/dev/null 2>&1 && systemctl --user is-active --quiet soberano-cockpit-bar 2>/dev/null; then
            systemctl --user stop soberano-cockpit-bar 2>/dev/null || true
            systemctl --user reset-failed soberano-cockpit-bar 2>/dev/null || true
            systemd-run --user --unit=soberano-cockpit-bar "$HOME/.local/bin/soberano-cockpit-bar-rs" >/dev/null 2>&1 || true
        fi
    fi

    if printf '%s\n' "$CHANGED_FILES" | grep -q "^tools/soberano-draft-ruler-rs/"; then
        if command -v systemctl >/dev/null 2>&1 && systemctl --user is-active --quiet soberano-draft-ruler 2>/dev/null; then
            systemctl --user stop soberano-draft-ruler 2>/dev/null || true
            systemctl --user reset-failed soberano-draft-ruler 2>/dev/null || true
            systemd-run --user --collect --unit=soberano-draft-ruler "$DOTFILES_DIR/scripts/soberano-draft-ruler-rs" >/dev/null 2>&1 || true
        fi
    fi

    if printf '%s\n' "$CHANGED_FILES" | grep -q "^tools/soberano-theme-hud-rs/"; then
        if command -v systemctl >/dev/null 2>&1 && systemctl --user is-active --quiet soberano-theme-hud 2>/dev/null; then
            if [ -x "$DOTFILES_DIR/scripts/WayleBarPresetSelect.sh" ]; then
                SAVED_P=$(tr -d '[:space:]' < "${XDG_CACHE_HOME:-$HOME/.cache}/soberano_wayle_preset.txt" 2>/dev/null || true)
                [ -n "$SAVED_P" ] && "$DOTFILES_DIR/scripts/WayleBarPresetSelect.sh" "$SAVED_P" >/dev/null 2>&1 || true
            fi
        fi
    fi

    if printf '%s\n' "$CHANGED_FILES" | grep -qE "^(tools/soberano-cursors-gen-rs/|scripts/soberano-cursors-gen-rs$)" && [ -x "$DOTFILES_DIR/scripts/soberano-cursors-gen-rs" ]; then
        "$DOTFILES_DIR/scripts/soberano-cursors-gen-rs" --all --force --restore --quiet >/dev/null 2>&1 || true
    fi

    run_migrations
    offer_quickshell_retirement

    NEW_REV=$(git rev-parse --short HEAD 2>/dev/null || echo "revisão recente")
    if [ "$STASH_CONFLICT" = true ]; then
        local where=""
        [ -n "${EDIT_BACKUP_DIR:-}" ] && where=" Cópia das edições: ${EDIT_BACKUP_DIR}."
        notify "Atualizado com Aviso ($NEW_REV)" "Sistema atualizado; suas edições manuais em arquivos rastreados foram salvas no git stash.${where} Use config/hypr/config/user_binds.lua para o futuro." "normal"
    else
        notify "Soberano Dotfiles Atualizado" "Upgrade concluído para (${NEW_REV})!" "normal"
    fi
}

OLD_HEAD=$(git rev-parse HEAD)

# Re-execução: um pull já trouxe o updater novo e o trabalho de rede terminou.
if [ "$RESUME" = true ]; then
    OLD_HEAD="${RESUME_FROM:-$OLD_HEAD}"
    NEW_HEAD=$(git rev-parse HEAD)
    CHANGED_FILES=$(git diff --name-only "$OLD_HEAD" "$NEW_HEAD" 2>/dev/null || true)
    STASH_CONFLICT="$RESUME_CONFLICT"
    [ -n "${EDIT_BACKUP_DIR:-}" ] || EDIT_BACKUP_DIR=$(cat "$STATE_DIR/last-edit-backup" 2>/dev/null || true)
    post_pull
    exit 0
fi

if git -c gc.auto=0 pull --rebase origin "$BRANCH" --quiet 2>/dev/null; then
    NEW_HEAD=$(git rev-parse HEAD)
    CHANGED_FILES=$(git diff --name-only "$OLD_HEAD" "$NEW_HEAD" 2>/dev/null || true)

    restore_runtime_backups "$CHANGED_FILES"

    # Safely pop non-runtime user changes; never leave conflict markers in live configs
    if [ "$STASHED" = true ]; then
        if ! git stash pop --quiet 2>/dev/null; then
            STASH_CONFLICT=true
            git reset --hard HEAD --quiet 2>/dev/null || true
            restore_runtime_backups "$CHANGED_FILES"
        fi
    fi

    reexec_if_updater_changed "$OLD_HEAD" "$NEW_HEAD"
    post_pull
else
    git rebase --abort 2>/dev/null || true
    restore_runtime_backups ""
    if [ "$STASHED" = true ]; then
        git stash pop --quiet 2>/dev/null || true
    fi
    notify "Falha na Sincronização" "Não foi possível aplicar o rebase automático em $DOTFILES_DIR. Verifique git status." "critical"
    exit 1
fi
