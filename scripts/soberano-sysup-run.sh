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

NONINTERACTIVE_GIT_ENV=(
    GIT_TERMINAL_PROMPT=0
    GIT_ASKPASS=/bin/true
    GIT_CONFIG_COUNT=1
    GIT_CONFIG_KEY_0=credential.helper
    GIT_CONFIG_VALUE_0=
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

# Query pacman sync DB via expac when available: prints "repo|pkgbase" for Arch official repos,
# or "NON_ARCH|<first_repo>" if the package only exists in distro/third-party repos (cachyos, chaotic-aur, etc.).
resolve_arch_origin() {
    local pkg="$1"
    if command -v expac >/dev/null 2>&1; then
        local lines arch_base="" first_repo=""
        lines=$(LC_ALL=C expac -S '%r|%e' "$pkg" 2>/dev/null || true)
        if [ -n "$lines" ]; then
            while IFS='|' read -r repo base; do
                [ -z "$first_repo" ] && first_repo="$repo"
                case "$repo" in
                    core|extra|multilib|core-testing|extra-testing|multilib-testing)
                        if [ -z "$base" ] || [ "$base" = "(null)" ]; then
                            base="$pkg"
                        fi
                        arch_base="$base"
                        break
                        ;;
                esac
            done <<< "$lines"
            if [ -n "$arch_base" ]; then
                printf 'ARCH|%s\n' "$arch_base"
                return 0
            elif [ -n "$first_repo" ]; then
                printf 'NON_ARCH|%s\n' "$first_repo"
                return 0
            fi
        fi
    fi
    printf 'ARCH|%s\n' "$(resolve_pkgbase "$pkg")"
}

resolve_pkgbase() {
    if command -v expac >/dev/null 2>&1; then
        local expac_base
        expac_base=$(LC_ALL=C expac -S '%e' "$1" 2>/dev/null | head -n1 || true)
        if [ -n "$expac_base" ] && [ "$expac_base" != "(null)" ]; then
            echo "$expac_base"
            return 0
        fi
    fi
    case "$1" in
        pipewire|pipewire-*|libpipewire|gst-plugin-pipewire|alsa-card-profiles) echo "pipewire" ;;
        kitty|kitty-*)                   echo "kitty" ;;
        wireplumber|libwireplumber)      echo "wireplumber" ;;
        *)                               echo "$1" ;;
    esac
}

is_heavy_source_excluded() {
    local name="$1"
    case "$name" in
        *-bin|gcc|gcc-*|libgcc|libstdc++|libasan|libhwasan|liblsan|libtsan|libubsan|libatomic|libgfortran|libgomp|libobjc|libquadmath|lib32-gcc-libs|llvm|llvm-*|clang|lld|lldb|rust|rust-src|rustc-*|cef|chromium|firefox|thunderbird|qt6-webengine|webkit*|libreoffice*|wine|wine-*|proton*|electron*|linux|linux-*)
            return 0 ;;
    esac
    return 1
}

is_in_desktop_scope() {
    local pkg="$1"
    for p in "${DESKTOP_SOURCE_CORE[@]}"; do
        [ "$pkg" = "$p" ] && return 0
    done
    case "$pkg" in
        hypr*|aquamarine|xdg-desktop-portal-hyprland|mesa|pipewire*|wireplumber*|kitty*|gst-plugin-pipewire|alsa-card-profiles|libpipewire)
            return 0 ;;
    esac
    return 1
}

build_official_pkg_from_source() {
    local pkg="$1"
    if is_heavy_source_excluded "$pkg"; then
        info "Pulando compilação de '$pkg' (pré-compilado ou toolchain/browser pesado); mantendo binário pacman."
        return 1
    fi

    local origin_kind origin_val
    IFS='|' read -r origin_kind origin_val < <(resolve_arch_origin "$pkg")
    if [ "$origin_kind" = "NON_ARCH" ]; then
        warn "Pacote '$pkg' pertence ao repo '$origin_val' (sem PKGBUILD no GitLab oficial Arch); mantendo binário do repositório."
        return 1
    fi
    local pkgbase="${origin_val:-$pkg}"
    if is_heavy_source_excluded "$pkgbase"; then
        info "Pulando compilação de '$pkg' (base '$pkgbase' pesada/excluída); mantendo binário pacman."
        return 1
    fi

    local build_root="${XDG_CACHE_HOME:-$HOME/.cache}/soberano/src-build"
    mkdir -p "$build_root"
    local pkg_dir="$build_root/$pkgbase"
    rm -rf "$pkg_dir"

    info "Baixando PKGBUILD oficial de '$pkgbase' (anônimo, sem login)..."
    local cloned=false
    if command -v pkgctl >/dev/null 2>&1; then
        if (cd "$build_root" && env "${NONINTERACTIVE_GIT_ENV[@]}" pkgctl repo clone --protocol=https "$pkgbase" </dev/null >/dev/null 2>&1); then
            cloned=true
        fi
    fi
    if [ "$cloned" = false ]; then
        local git_pkg="${pkgbase//+/%2B}"
        if env "${NONINTERACTIVE_GIT_ENV[@]}" git -c credential.helper= clone --depth 1 "https://gitlab.archlinux.org/archlinux/packaging/packages/${git_pkg}.git" "$pkg_dir" </dev/null >/dev/null 2>&1; then
            cloned=true
        fi
    fi

    if [ "$cloned" = false ] || [ ! -f "$pkg_dir/PKGBUILD" ]; then
        rm -rf "$pkg_dir"
        warn "PKGBUILD oficial indisponível para '$pkgbase'; mantendo pacote do repositório."
        return 1
    fi

    # Align pkgrel with distro repo rebuild suffix (e.g. CachyOS 2.1 vs Arch 2) when pkgver matches,
    # and skip source build when upstream pkgver differs (e.g. Manjaro/delayed repos) to preserve ABI.
    local repo_ver repo_no_epoch repo_pkgver repo_pkgrel pb_pkgver pb_pkgrel
    repo_ver=$(LC_ALL=C pacman -Si "$pkg" 2>/dev/null | awk -F': ' '/^Version/{print $2; exit}' || true)
    if [ -n "$repo_ver" ]; then
        repo_no_epoch="${repo_ver#*:}"
        repo_pkgver="${repo_no_epoch%-*}"
        repo_pkgrel="${repo_no_epoch##*-}"
        IFS='|' read -r pb_pkgver pb_pkgrel < <(bash -c 'source "$1" >/dev/null 2>&1 && printf "%s|%s\n" "${pkgver:-}" "${pkgrel:-}"' _ "$pkg_dir/PKGBUILD" 2>/dev/null || true)
        if [ -n "$pb_pkgver" ] && [ -n "$repo_pkgver" ] && [ "$pb_pkgver" != "$repo_pkgver" ]; then
            warn "Versão do PKGBUILD Arch ($pb_pkgver) difere do repo $DISTRO_NAME ($repo_pkgver) para '$pkgbase'; mantendo binário do repositório para preservar ABI."
            rm -rf "$pkg_dir"
            return 1
        fi
        if [ -n "$pb_pkgver" ] && [ -n "$pb_pkgrel" ] && [ "$pb_pkgver" = "$repo_pkgver" ] && [ "$pb_pkgrel" != "$repo_pkgrel" ]; then
            if command -v vercmp >/dev/null 2>&1 && [ "$(vercmp "$repo_pkgrel" "$pb_pkgrel" 2>/dev/null || echo 0)" -gt 0 ]; then
                sed -i -E "s|^pkgrel=.*|pkgrel=${repo_pkgrel}|" "$pkg_dir/PKGBUILD"
                info "Alinhando pkgrel de '$pkgbase' ($pb_pkgrel -> $repo_pkgrel) para compatibilidade com $DISTRO_NAME."
            fi
        fi
    fi

    info "Compilando '$pkgbase' nativamente para $CPU_ARCH (-j$SAFE_JOBS)..."
    if (cd "$pkg_dir" && env "${NONINTERACTIVE_GIT_ENV[@]}" CFLAGS="$OPTIMIZED_CFLAGS" CXXFLAGS="$OPTIMIZED_CXXFLAGS" MAKEFLAGS="-j$SAFE_JOBS" RUSTFLAGS="$OPTIMIZED_RUSTFLAGS" makepkg -srf --skippgpcheck --nocheck --noconfirm); then
        local pkg_files=() to_install=() f subname
        shopt -s nullglob
        pkg_files=("$pkg_dir"/*.pkg.tar.*)
        shopt -u nullglob
        for f in "${pkg_files[@]}"; do
            case "$f" in *.sig) continue ;; esac
            subname=$(pacman -Qqp "$f" 2>/dev/null || true)
            [ -n "$subname" ] || continue
            if [ "$subname" = "$pkg" ] || pacman -Qq "$subname" >/dev/null 2>&1; then
                to_install+=("$f")
            fi
        done
        if [ ${#to_install[@]} -gt 0 ] && sudo pacman -U --noconfirm "${to_install[@]}"; then
            rm -rf "$pkg_dir"
            success "'$pkgbase' compilado e instalado nativamente (${#to_install[@]} pacote(s))!"
            return 0
        fi
    fi

    warn "Compilação de '$pkgbase' falhou; usando pacote oficial como fallback seguro."
    rm -rf "$pkg_dir"
    return 1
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
                if is_heavy_source_excluded "$pkg"; then
                    printf "    - %s (binário pacman: excluído/pesado)\n" "$pkg"
                    continue
                fi
                IFS='|' read -r origin_kind origin_val < <(resolve_arch_origin "$pkg")
                if [ "$origin_kind" = "NON_ARCH" ]; then
                    printf "    - %s (binário pacman: repo %s)\n" "$pkg" "$origin_val"
                elif is_heavy_source_excluded "$origin_val"; then
                    printf "    - %s (binário pacman: base %s excluída/pesada)\n" "$pkg" "$origin_val"
                elif [ "$origin_val" != "$pkg" ]; then
                    printf "    - %s (compilar do fonte -> base: %s)\n" "$pkg" "$origin_val"
                else
                    printf "    - %s (compilar do fonte)\n" "$pkg"
                fi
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
            env "${NONINTERACTIVE_GIT_ENV[@]}" "$AUR_CMD" -Sua --noconfirm || true
        fi
        info "[3/3] Sincronizando dotfiles Soberano..."
        bash "$DOTFILES_DIR/scripts/soberano-update.sh" || true
        ;;
    aur)
        info "[1/4] Atualizando pacotes oficiais (pacman -Syu)..."
        sudo pacman -Syu --noconfirm
        if [ -n "$AUR_CMD" ] && [ ${#PENDING_AUR[@]} -gt 0 ]; then
            info "[2/4] Recompilando atualizações AUR nativamente para $CPU_ARCH..."
            env "${NONINTERACTIVE_GIT_ENV[@]}" "$AUR_CMD" -Sua --rebuild --noconfirm || env "${NONINTERACTIVE_GIT_ENV[@]}" "$AUR_CMD" -Sua --noconfirm || true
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
        info "[1/4] Sincronizando sistema e bibliotecas base (pacman -Syu) antes de compilar..."
        sudo pacman -Sy --noconfirm
        mapfile -t PENDING_REPO < <(pacman -Quq 2>/dev/null || true)
        sudo pacman -Su --noconfirm

        BUILT_BASES=""
        if [ ${#PENDING_REPO[@]} -gt 0 ]; then
            info "[2/4] Recompilando pacotes selecionados do código-fonte para $CPU_ARCH (escopo: $SCOPE)..."
            for pkg in "${PENDING_REPO[@]}"; do
                if [ "$SCOPE" = "all" ] || is_in_desktop_scope "$pkg"; then
                    if is_heavy_source_excluded "$pkg"; then
                        continue
                    fi
                    IFS='|' read -r origin_kind origin_val < <(resolve_arch_origin "$pkg")
                    if [ "$origin_kind" = "NON_ARCH" ]; then
                        info "Pulando compilação de '$pkg' (repo '$origin_val' sem GitLab Arch); já atualizado via pacman."
                        continue
                    fi
                    base_pkg="${origin_val:-$pkg}"
                    if is_heavy_source_excluded "$base_pkg"; then
                        continue
                    fi
                    case " $BUILT_BASES " in
                        *" $base_pkg "*) continue ;;
                    esac
                    BUILT_BASES="$BUILT_BASES $base_pkg"
                    build_official_pkg_from_source "$pkg" || true
                fi
            done
        else
            info "[2/4] Pacotes oficiais já estão na última versão."
        fi

        if [ -n "$AUR_CMD" ] && [ ${#PENDING_AUR[@]} -gt 0 ]; then
            info "[3/4] Compilando atualizações AUR para $CPU_ARCH..."
            env "${NONINTERACTIVE_GIT_ENV[@]}" "$AUR_CMD" -Sua --rebuild --noconfirm || env "${NONINTERACTIVE_GIT_ENV[@]}" "$AUR_CMD" -Sua --noconfirm || true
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
