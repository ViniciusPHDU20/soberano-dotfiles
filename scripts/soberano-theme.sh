#!/usr/bin/env bash
# ==============================================================================
# Soberano Theme & Master Aesthetic Preset Switcher
# Synchronizes: Wallpaper + Wayle Bar + Matugen Scheme/Contrast + Animations +
#               Kitty Opacity + GLSL Screen Shaders
# Bound to: Super + Shift + T | Terminal command: soberano-theme
# ==============================================================================
set -euo pipefail

SCRIPT_PATH="$(readlink -f "${BASH_SOURCE[0]}")"
SCRIPT_DIR="$(cd "$(dirname "$SCRIPT_PATH")" && pwd)"
DOTFILES_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

CACHE_DIR="${XDG_CACHE_HOME:-$HOME/.cache}"
THEME_STATE="${CACHE_DIR}/soberano_active_theme.txt"
SCHEME_STATE="${CACHE_DIR}/soberano_matugen_scheme.txt"
CONTRAST_STATE="${CACHE_DIR}/soberano_matugen_contrast.txt"
ANIM_STATE="${CACHE_DIR}/soberano_animation.txt"

current_theme=$(cat "$THEME_STATE" 2>/dev/null || echo "1")

declare -a themes=(
    "1 — Nordic Slate        (Foco & Código • Preset 2 Chips • Neutral • Fast-Snappy)"
    "2 — Cyberpunk Glow      (Neon Arcade • Preset 3 Blade • Vibrant • Shader Cyberpunk)"
    "3 — Catppuccin Velvet   (Lo-Fi Cozy • Preset 1 Pílula • Tonal-Spot • Soft-Bloom)"
    "4 — Japanese Minimalist (Zen Clean • Preset 10 Minimal • Fidelity • Smooth-Fluid)"
    "5 — Everforest Mist     (Floresta Calma • Preset 7 Ilhas • Content • Cozy-Cinematic)"
    "6 — Crimson Eclipse     (Tático OLED • Preset 17 Blocos • Expressive • Vibrance)"
    "7 — Aurora Soundstage   (Cósmico & Áudio • Preset 8 CAVA • Rainbow • Smooth-Fluid)"
    "8 — Tokyo Sakura        (Editorial Neon • Preset 13 Notch • Expressive • Bouncy)"
)

options=()
for entry in "${themes[@]}"; do
    key="${entry%% *}"
    if [[ "$key" == "$current_theme" ]]; then
        options+=("👉 $entry")
    else
        options+=("   $entry")
    fi
done

if [[ $# -ge 1 && -n "$1" ]]; then
    chosen="$1"
else
    if command -v fuzzel >/dev/null 2>&1 && [ -n "${WAYLAND_DISPLAY:-}" ]; then
        chosen=$(printf '%s\n' "${options[@]}" | fuzzel --dmenu -p "󰏘 Tema Soberano ❯ " -w 82 -l 8 || true)
    else
        printf "Selecione o Tema Soberano:\n"
        for entry in "${themes[@]}"; do
            printf " [%s] %s\n" "${entry%% *}" "${entry#*— }"
        done
        read -rp "Opção [1-8]: " chosen
    fi
fi
[ -z "$chosen" ] && exit 0

clean=$(echo "$chosen" | sed 's/^👉 //; s/^   //')
id="${clean%% *}"

# Match text names as fallback (ex: soberano-theme everforest)
case "$(echo "$chosen" | tr '[:upper:]' '[:lower:]')" in
    *nordic*)               id="1" ;;
    *cyberpunk*)            id="2" ;;
    *catppuccin*|*velvet*)  id="3" ;;
    *japan*|*zen*)          id="4" ;;
    *everforest*|*forest*)  id="5" ;;
    *crimson*|*eclipse*)    id="6" ;;
    *aurora*|*soundstage*)  id="7" ;;
    *tokyo*|*sakura*)       id="8" ;;
esac

case "$id" in
    1)
        THEME_NAME="Nordic Slate"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Mountain_dark.dynamic.png"
        WAYLE_PRESET="2"
        MATUGEN_SCHEME="neutral"
        MATUGEN_CONTRAST="0.05"
        ANIM_PROFILE="1. Fast-Snappy"
        KITTY_OPACITY="0.90"
        SHADER="off"
        ;;
    2)
        THEME_NAME="Cyberpunk Glow"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Anime-City-Night.png"
        WAYLE_PRESET="3"
        MATUGEN_SCHEME="vibrant"
        MATUGEN_CONTRAST="0.15"
        ANIM_PROFILE="1. Fast-Snappy"
        KITTY_OPACITY="0.84"
        SHADER="cyberpunk"
        ;;
    3)
        THEME_NAME="Catppuccin Velvet"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Lofi - Chill Room.png"
        WAYLE_PRESET="1"
        MATUGEN_SCHEME="tonal-spot"
        MATUGEN_CONTRAST="0.0"
        ANIM_PROFILE="4. Cozy-Cinematic"
        KITTY_OPACITY="0.88"
        SHADER="soft-bloom"
        ;;
    4)
        THEME_NAME="Japanese Minimalist"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Concept-Japanese house.png"
        WAYLE_PRESET="10"
        MATUGEN_SCHEME="fidelity"
        MATUGEN_CONTRAST="0.0"
        ANIM_PROFILE="2. Smooth-Fluid"
        KITTY_OPACITY="0.92"
        SHADER="off"
        ;;
    5)
        THEME_NAME="Everforest Mist"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Fog-Forest-Everforest.png"
        WAYLE_PRESET="7"
        MATUGEN_SCHEME="content"
        MATUGEN_CONTRAST="0.05"
        ANIM_PROFILE="4. Cozy-Cinematic"
        KITTY_OPACITY="0.88"
        SHADER="off"
        ;;
    6)
        THEME_NAME="Crimson Eclipse"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Red_Eclipse.png"
        WAYLE_PRESET="17"
        MATUGEN_SCHEME="expressive"
        MATUGEN_CONTRAST="0.20"
        ANIM_PROFILE="1. Fast-Snappy"
        KITTY_OPACITY="0.86"
        SHADER="vibrance"
        ;;
    7)
        THEME_NAME="Aurora Soundstage"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Northern Lights1.jpg"
        WAYLE_PRESET="8"
        MATUGEN_SCHEME="rainbow"
        MATUGEN_CONTRAST="0.10"
        ANIM_PROFILE="2. Smooth-Fluid"
        KITTY_OPACITY="0.84"
        SHADER="off"
        ;;
    8)
        THEME_NAME="Tokyo Sakura"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Tokyo_Pink.png"
        WAYLE_PRESET="13"
        MATUGEN_SCHEME="expressive"
        MATUGEN_CONTRAST="0.05"
        ANIM_PROFILE="3. Bouncy-Spring"
        KITTY_OPACITY="0.87"
        SHADER="soft-bloom"
        ;;
    *)
        echo "Opção inválida: $id" >&2
        exit 1
        ;;
esac

mkdir -p "$CACHE_DIR"
echo "$id" > "$THEME_STATE"
echo "$MATUGEN_SCHEME" > "$SCHEME_STATE"
echo "$MATUGEN_CONTRAST" > "$CONTRAST_STATE"

echo ":: Aplicando Tema Soberano: $THEME_NAME"

# 1. Sync Wayle bar layout geometry & Matugen styling
WAYLE_CFG="$DOTFILES_DIR/config/wayle/config.toml"
if [ -f "$WAYLE_CFG" ]; then
    sed -i "s/^matugen-scheme = .*/matugen-scheme = \"${MATUGEN_SCHEME}\"/" "$WAYLE_CFG" 2>/dev/null || true
    sed -i "s/^matugen-contrast = .*/matugen-contrast = ${MATUGEN_CONTRAST}/" "$WAYLE_CFG" 2>/dev/null || true
fi
"$DOTFILES_DIR/scripts/WayleBarPresetSelect.sh" "$WAYLE_PRESET" >/dev/null 2>&1 || true

# 2. Sync Hyprland animation curve profile
ANIM_SRC="$DOTFILES_DIR/config/hypr/animations/${ANIM_PROFILE}.lua"
ANIM_DST="$DOTFILES_DIR/config/hypr/config/animations.lua"
if [ -f "$ANIM_SRC" ]; then
    cp -f "$ANIM_SRC" "$ANIM_DST"
    echo "$ANIM_PROFILE" > "$ANIM_STATE"
fi

# 3. Sync Kitty opacity cleanly
KITTY_CFG="$DOTFILES_DIR/config/kitty/kitty.conf"
if [ -f "$KITTY_CFG" ]; then
    sed -i -E "s/^background_opacity[[:space:]]+.*/background_opacity          ${KITTY_OPACITY}/" "$KITTY_CFG" 2>/dev/null || true
fi

# 4. Apply Wallpaper, awww 144Hz Transition & Synchronous Matugen Extraction
if [ -f "$WALLPAPER" ]; then
    "$DOTFILES_DIR/scripts/WallpaperSelect.sh" --apply "$WALLPAPER" >/dev/null 2>&1 || true
fi

# 5. Apply GLSL Screen Shader & reload Hyprland cleanly
SHADER_SCRIPT="$DOTFILES_DIR/config/hypr/scripts/shader-manager.sh"
if [ -f "$SHADER_SCRIPT" ] && command -v hyprctl >/dev/null 2>&1; then
    bash "$SHADER_SCRIPT" "$SHADER" >/dev/null 2>&1 || true
fi
if command -v hyprctl >/dev/null 2>&1 && [ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ]; then
    hyprctl reload >/dev/null 2>&1 || true
fi
killall -SIGUSR1 kitty 2>/dev/null || true

if command -v notify-send >/dev/null 2>&1; then
    notify-send -u normal -a "Soberano Dotfiles" "󰏘 Tema Ativado: $THEME_NAME" \
        "Barra: Preset ${WAYLE_PRESET} • Matugen: ${MATUGEN_SCHEME} (${MATUGEN_CONTRAST})\nAnimação: ${ANIM_PROFILE#*. } • Shader: ${SHADER}" 2>/dev/null || true
fi

echo "✓ Tema $THEME_NAME aplicado com sucesso!"
