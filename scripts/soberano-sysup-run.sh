#!/usr/bin/env bash
# ==============================================================================
# Soberano System Updater & Multi-CPU Native Source Compiler
# Supports choosing per-update between:
#   - fast   : binary pacman -Syu + AUR + dotfiles
#   - aur    : pacman -Syu + rebuild AUR packages & all 10 Rust tools for host CPU
#   - source : Gentoo-style makepkg native source compilation via pkgctl/ABS + AUR + Rust
# ==============================================================================
set -euo pipefail

SCRIPT_PATH="$(readlink -f "${BASH_SOURCE[0]}")"
SCRIPT_DIR="$(cd "$(dirname "$SCRIPT_PATH")" && pwd)"
DOTFILES_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}"
SYS_CONF="${CONFIG_DIR}/soberano/system.conf"

C_RESET="\033[0m"
C_BOLD="\033[1m"
C_BLUE="\033[1;34m"
C_GREEN="\033[1;32m"
C_YELLOW="\033[1;33m"
C_RED="\033[1;31m"

info()    { printf "${C_BLUE}::${C_RESET} ${C_BOLD}%s${C_RESET}\n" "$*"; }
success() { printf "${C_GREEN}✓${C_RESET} ${C_BOLD}%s${C_RESET}\n" "$*"; }
warn()    { printf "${C_YELLOW}⚠${C_RESET} %s\n" "$*"; }

# Load CPU/Multi-arch/Anti-OOM helper
if [ -f "$DOTFILES_DIR/scripts/soberano-cpu-env.sh" ]; then
    # shellcheck disable=SC1091
    source "$DOTFILES_DIR/scripts/soberano-cpu-env.sh"
    soberano_detect_env
else
    HOST_ARCH="$(uname -m)"
    CPU_ARCH="native"
    CPU_CORES="$(nproc 2>/dev/null || echo 4)"
    SAFE_JOBS="$CPU_CORES"
    OPTIMIZED_CFLAGS="-march=native -O3"
    OPTIMIZED_RUSTFLAGS="-C target-cpu=native"
fi

# Defaults (may be overridden by system.conf or CLI)
INSTALL_PROFILE="full"
BUILD_MODE="binary"
SYSUP_DEFAULT_MODE="fast"
SYSUP_REBUILD_SCOPE="desktop"
if [ -f "$SYS_CONF" ]; then
    # shellcheck disable=SC1090
    source "$SYS_CONF" 2>/dev/null || true
fi

MODE="$SYSUP_DEFAULT_MODE"
SCOPE="$SYSUP_REBUILD_SCOPE"
DRY_RUN=false
SAVE_DEFAULT=false
BOOTSTRAP_PROFILE=""

while [ $# -gt 0 ]; do
    case "$1" in
        -h|--help)
            cat <<EOF
soberano-sysup-run — Atualizador Soberano com compilação nativa opcional
Uso:
  soberano-sysup-run.sh [--mode fast|aur|source] [--scope desktop|all] [--save-default] [--dry-run]
  soberano-sysup-run.sh --bootstrap-source [minimal|full]
EOF
            exit 0
            ;;
        --mode)
            shift; MODE="${1:-fast}" ;;
        --mode=*)
            MODE="${1#--mode=}" ;;
        --scope)
            shift; SCOPE="${1:-desktop}" ;;
        --scope=*)
            SCOPE="${1#--scope=}" ;;
        --save-default)
            SAVE_DEFAULT=true ;;
        --dry-run)
            DRY_RUN=true ;;
        --bootstrap-source)
            shift; BOOTSTRAP_PROFILE="${1:-full}" ;;
    esac
    shift
done

DESKTOP_SOURCE_CORE=(
    awww
    fuzzel
    matugen
    kitty
    hyprland
    btop
    fastfetch
)

detect_aur_helper() {
    if command -v yay >/dev/null 2>&1; then
        echo "yay"
    elif command -v paru >/dev/null 2>&1; then
        echo "paru"
    else
        echo ""
    fi
}

resolve_pkgbase() {
    case "$1" in
        pipewire|pipewire-*|libpipewire) echo "pipewire" ;;
        kitty|kitty-*)                   echo "kitty" ;;
        wireplumber|libwireplumber)      echo "wireplumber" ;;
        *)                               echo "$1" ;;
    esac
}

is_in_desktop_scope() {
    local pkg="$1"
    for p in "${DESKTOP_SOURCE_CORE[@]}"; do
        [ "$pkg" = "$p" ] && return 0
    done
    case "$pkg" in
        hypr*|aquamarine|xdg-desktop-portal-hyprland|mesa|pipewire*|wireplumber*|kitty*)
            return 0 ;;
    esac
    return 1
}

build_official_pkg_from_source() {
    local pkg="$1"
    local build_root="${XDG_CACHE_HOME:-$HOME/.cache}/soberano/src-build"
    mkdir -p "$build_root"
    local pkg_dir="$build_root/$pkg"
    rm -rf "$pkg_dir"

    info "Baixando PKGBUILD oficial de '$pkg'..."
    local cloned=false
    if command -v pkgctl >/dev/null 2>&1; then
        if (cd "$build_root" && pkgctl repo clone --protocol=https "$pkg" >/dev/null 2>&1); then
            cloned=true
        fi
    fi
    if [ "$cloned" = false ]; then
        local git_pkg="${pkg//+/%2B}"
        if git clone --depth 1 "https://gitlab.archlinux.org/archlinux/packaging/packages/${git_pkg}.git" "$pkg_dir" >/dev/null 2>&1; then
            cloned=true
        fi
    fi

    if [ "$cloned" = false ] || [ ! -f "$pkg_dir/PKGBUILD" ]; then
        warn "PKGBUILD oficial indisponível para '$pkg'; mantendo pacote do repositório."
        return 1
    fi

    info "Compilando '$pkg' nativamente para $CPU_ARCH (-j$SAFE_JOBS)..."
    if (cd "$pkg_dir" && env CFLAGS="$OPTIMIZED_CFLAGS" CXXFLAGS="$OPTIMIZED_CXXFLAGS" MAKEFLAGS="-j$SAFE_JOBS" RUSTFLAGS="$OPTIMIZED_RUSTFLAGS" makepkg -sri --needed --noconfirm); then
        rm -rf "$pkg_dir"
        success "'$pkg' compilado e instalado nativamente!"
        return 0
    else
        warn "Compilação de '$pkg' falhou; usando pacote oficial como fallback seguro."
        rm -rf "$pkg_dir"
        return 1
    fi
}

if [ -n "$BOOTSTRAP_PROFILE" ]; then
    if [ "$DRY_RUN" = true ]; then
        info "[DRY-RUN] Bootstrap source ($BOOTSTRAP_PROFILE): ${DESKTOP_SOURCE_CORE[*]}"
        exit 0
    fi
    for p in awww fuzzel matugen hyprland; do
        if [ "$BOOTSTRAP_PROFILE" = "minimal" ] && { [ "$p" = "btop" ] || [ "$p" = "fastfetch" ]; }; then
            continue
        fi
        build_official_pkg_from_source "$p" || sudo pacman -S --needed --noconfirm "$p" || true
    done
    exit 0
fi

save_system_conf() {
    mkdir -p "$(dirname "$SYS_CONF")"
    cat > "$SYS_CONF" << EOF
# Soberano System Profile & Build Configuration
INSTALL_PROFILE="$INSTALL_PROFILE"
BUILD_MODE="$BUILD_MODE"
SYSUP_DEFAULT_MODE="$MODE"
SYSUP_REBUILD_SCOPE="$SCOPE"
CPU_ARCH="$CPU_ARCH"
HOST_ARCH="$HOST_ARCH"
SAFE_JOBS="$SAFE_JOBS"
EOF
    success "Preferência salva em $SYS_CONF (padrão: $MODE / $SCOPE)"
}

if [ "$SAVE_DEFAULT" = true ] && [ "$DRY_RUN" != true ]; then
    save_system_conf
fi

AUR_CMD=$(detect_aur_helper)

info "Soberano SysUp — Modo: ${MODE^^} | Escopo: ${SCOPE} | CPU: ${CPU_ARCH} (-j${SAFE_JOBS}) | Distro: ${DISTRO_NAME}"

# Gather pending repo updates safely
PENDING_REPO=()
if command -v checkupdates >/dev/null 2>&1; then
    mapfile -t PENDING_REPO < <(checkupdates 2>/dev/null | awk '{print $1}' || true)
elif command -v pacman >/dev/null 2>&1; then
    mapfile -t PENDING_REPO < <(pacman -Quq 2>/dev/null || true)
fi

PENDING_AUR=()
if [ -n "$AUR_CMD" ]; then
    mapfile -t PENDING_AUR < <($AUR_CMD -Quaq 2>/dev/null || true)
fi

if [ "$DRY_RUN" = true ]; then
    printf " • Modo selecionado:    %s (escopo: %s)\n" "$MODE" "$SCOPE"
    printf " • Flags nativas:       %s | %s (-j%s)\n" "$OPTIMIZED_CFLAGS" "$OPTIMIZED_RUSTFLAGS" "$SAFE_JOBS"
    printf " • Updates oficiais:    %d pacote(s) [%s]\n" "${#PENDING_REPO[@]}" "${PENDING_REPO[*]:-nenhum}"
    printf " • Updates AUR:         %d pacote(s) [%s]\n" "${#PENDING_AUR[@]}" "${PENDING_AUR[*]:-nenhum}"
    if [ "$MODE" = "source" ] && [ ${#PENDING_REPO[@]} -gt 0 ]; then
        printf " • Alvos PKGBUILD:\n"
        for pkg in "${PENDING_REPO[@]}"; do
            if [ "$SCOPE" = "all" ] || is_in_desktop_scope "$pkg"; then
                printf "    - %s (compilar do fonte)\n" "$pkg"
            else
                printf "    - %s (binário pacman)\n" "$pkg"
            fi
        done
    fi
    exit 0
fi

# Require sudo interactively
sudo -v

# Ensure /etc/makepkg.conf.d/10-soberano-native.conf stays calibrated before builds
if [ "$MODE" != "fast" ] && declare -F soberano_write_makepkg_native >/dev/null 2>&1; then
    soberano_write_makepkg_native
fi

case "$MODE" in
    fast)
        info "[1/3] Atualizando pacotes oficiais (pacman -Syu)..."
        sudo pacman -Syu --noconfirm
        if [ -n "$AUR_CMD" ]; then
            info "[2/3] Atualizando pacotes AUR ($AUR_CMD)..."
            $AUR_CMD -Sua --noconfirm || true
        fi
        info "[3/3] Sincronizando dotfiles Soberano..."
        bash "$DOTFILES_DIR/scripts/soberano-update.sh" || true
        ;;
    aur)
        info "[1/4] Atualizando pacotes oficiais (pacman -Syu)..."
        sudo pacman -Syu --noconfirm
        if [ -n "$AUR_CMD" ] && [ ${#PENDING_AUR[@]} -gt 0 ]; then
            info "[2/4] Recompilando atualizações AUR nativamente para $CPU_ARCH..."
            $AUR_CMD -Sua --rebuild --noconfirm || $AUR_CMD -Sua --noconfirm || true
        else
            info "[2/4] Nenhuma atualização AUR pendente."
        fi
        info "[3/4] Compilando todas as ferramentas Rust locais para $CPU_ARCH..."
        if [ -f "$DOTFILES_DIR/tools/build.sh" ]; then
            bash "$DOTFILES_DIR/tools/build.sh" --force --clean || true
        fi
        info "[4/4] Sincronizando dotfiles Soberano..."
        bash "$DOTFILES_DIR/scripts/soberano-update.sh" || true
        ;;
    source)
        info "[1/4] Sincronizando base de pacotes (pacman -Sy)..."
        sudo pacman -Sy --noconfirm
        # Refresh list after -Sy
        mapfile -t PENDING_REPO < <(pacman -Quq 2>/dev/null || true)

        FALLBACK_BIN_PKGS=()
        BUILT_BASES=""
        if [ ${#PENDING_REPO[@]} -gt 0 ]; then
            info "[2/4] Compilando atualizações selecionadas do código-fonte (escopo: $SCOPE)..."
            for pkg in "${PENDING_REPO[@]}"; do
                if [ "$SCOPE" = "all" ] || is_in_desktop_scope "$pkg"; then
                    base_pkg=$(resolve_pkgbase "$pkg")
                    case " $BUILT_BASES " in
                        *" $base_pkg "*) continue ;;
                    esac
                    BUILT_BASES="$BUILT_BASES $base_pkg"
                    if ! build_official_pkg_from_source "$base_pkg"; then
                        FALLBACK_BIN_PKGS+=("$pkg")
                    fi
                else
                    FALLBACK_BIN_PKGS+=("$pkg")
                fi
            done
        else
            info "[2/4] Pacotes oficiais já estão na última versão."
        fi

        if [ ${#FALLBACK_BIN_PKGS[@]} -gt 0 ]; then
            info "Aplicando demais pacotes oficiais via pacman -Syu..."
            sudo pacman -Syu --noconfirm
        else
            # Finish full sync cleanly so partial upgrades never occur
            sudo pacman -Su --noconfirm
        fi

        if [ -n "$AUR_CMD" ] && [ ${#PENDING_AUR[@]} -gt 0 ]; then
            info "[3/4] Compilando atualizações AUR para $CPU_ARCH..."
            $AUR_CMD -Sua --rebuild --noconfirm || $AUR_CMD -Sua --noconfirm || true
        fi

        info "[4/4] Compilando suíte Rust Soberano e sincronizando dotfiles..."
        if [ -f "$DOTFILES_DIR/tools/build.sh" ]; then
            bash "$DOTFILES_DIR/tools/build.sh" --force --clean || true
        fi
        bash "$DOTFILES_DIR/scripts/soberano-update.sh" || true
        ;;
    *)
        echo "Modo inválido: $MODE (use fast, aur ou source)" >&2
        exit 1
        ;;
esac

success "Atualização Soberano ($MODE) concluída com sucesso!"
