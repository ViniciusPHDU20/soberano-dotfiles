#!/usr/bin/env bash
# ==============================================================================
# Soberano Theme — Unified Bundle Switcher
# Each bundle = Bar Preset + Matugen Scheme + Wallpaper + Shader + Animation
#               + Icon Theme + Theme Sound
# Bound to: Super + Ctrl + B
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
SOUND_STATE="${CACHE_DIR}/soberano_active_sound.txt"

# Apply GTK icon theme (gtk3 + gtk4 + nwg-look fallback)
apply_icon_theme() {
    local theme="$1"
    # gtk3
    mkdir -p "${HOME}/.config/gtk-3.0"
    if [ -f "${HOME}/.config/gtk-3.0/settings.ini" ]; then
        sed -i "s/^gtk-icon-theme-name=.*/gtk-icon-theme-name=${theme}/" \
            "${HOME}/.config/gtk-3.0/settings.ini" 2>/dev/null || true
        grep -q "^gtk-icon-theme-name=" "${HOME}/.config/gtk-3.0/settings.ini" || \
            echo "gtk-icon-theme-name=${theme}" >> "${HOME}/.config/gtk-3.0/settings.ini"
    else
        printf "[Settings]\ngtk-icon-theme-name=%s\n" "$theme" \
            > "${HOME}/.config/gtk-3.0/settings.ini"
    fi
    # gtk4
    mkdir -p "${HOME}/.config/gtk-4.0"
    if [ -f "${HOME}/.config/gtk-4.0/settings.ini" ]; then
        sed -i "s/^gtk-icon-theme-name=.*/gtk-icon-theme-name=${theme}/" \
            "${HOME}/.config/gtk-4.0/settings.ini" 2>/dev/null || true
        grep -q "^gtk-icon-theme-name=" "${HOME}/.config/gtk-4.0/settings.ini" || \
            echo "gtk-icon-theme-name=${theme}" >> "${HOME}/.config/gtk-4.0/settings.ini"
    else
        printf "[Settings]\ngtk-icon-theme-name=%s\n" "$theme" \
            > "${HOME}/.config/gtk-4.0/settings.ini"
    fi
    # gsettings (live apply)
    gsettings set org.gnome.desktop.interface icon-theme "$theme" 2>/dev/null || true
    # fuzzel launcher
    local fuzzel_cfg="${DOTFILES_DIR}/config/fuzzel/fuzzel.ini"
    if [ -f "$fuzzel_cfg" ]; then
        sed -i "s/^icon-theme=.*/icon-theme=${theme}/" "$fuzzel_cfg" 2>/dev/null || true
    fi
    # qt5ct / qt6ct
    for qtcfg in "${HOME}/.config/qt5ct/qt5ct.conf" "${HOME}/.config/qt6ct/qt6ct.conf"; do
        if [ -f "$qtcfg" ]; then
            sed -i "s/^icon_theme=.*/icon_theme=${theme}/" "$qtcfg" 2>/dev/null || true
        fi
    done
}

# Assinatura sonora do bundle. Passa pelo mesmo caminho dos eventos, então
# respeita o volume configurado, o mute e o formato do pack.
play_theme_sound() {
    "$DOTFILES_DIR/scripts/soberano-sound.sh" theme
}

current_theme=$(cat "$THEME_STATE" 2>/dev/null || echo "1")

# ==============================================================================
# BUNDLES — name • bar preset # • what bar looks like
# ==============================================================================
declare -a themes=(
    "1  — Nordic Slate        (Chips Sobrio      • Neutral       • Fast-Snappy)"
    "2  — Cyberpunk Glow      (Lâmina Blade 0px • Vibrant       • Cyberpunk)"
    "3  — Catppuccin Velvet   (Pílula Aveludada • Tonal-Spot    • Soft-Bloom)"
    "4  — Japanese Minimalist (Vertical Esquerda • Fidelity      • Smooth-Fluid)"
    "5  — Everforest Mist     (Ilhas Orgânicas   • Content       • Cozy-Cinematic)"
    "6  — Crimson Eclipse     (Blocos 0px Tático  • Expressive    • Vibrance)"
    "7  — Aurora Soundstage   (CAVA Audiofilo     • Rainbow       • Vibrance)"
    "8  — Tokyo Sakura        (Notch Central      • Expressive    • Bouncy-Spring)"
    "9  — Glassmorphism Frost (Vidro Fosco 38%   • Vibrant       • Blur Crystal)"
    "10 — ROG Cyber-HUD       (Cockpit Dual-Bar   • Expressive    • Fast-Snappy)"
    "11 — Swiss Editorial     (Rodapé Editorial   • Fidelity      • Nítido 0-Blur)"
    "12 — Retro Terminal      (Synth Mainframe    • Neutral       • CRT-Retro)"
    "13 — Archipelago Float   (Trio de Ilhas      • Tonal-Spot    • Cozy-Cinematic)"
    "14 — macOS Dock          (Dock Cápsula Base  • Vibrant       • Bouncy-Spring)"
    "15 — Stealth Dark        (Wings P&B Puro     • Neutral       • Instant-Zero)"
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
        chosen=$(printf '%s\n' "${options[@]}" | fuzzel --dmenu -p "󰏘 Tema Soberano ❯ " -w 82 -l 15 || true)
    else
        printf "Selecione o Tema Soberano:\n"
        for entry in "${themes[@]}"; do
            printf " [%s] %s\n" "${entry%% *}" "${entry#*— }"
        done
        read -rp "Opção [1-15]: " chosen
    fi
fi
[ -z "$chosen" ] && exit 0

clean=$(echo "$chosen" | sed 's/^👉 //; s/^   //')
id="${clean%% *}"

# Text name fallbacks
case "$(echo "$chosen" | tr '[:upper:]' '[:lower:]')" in
    *nordic*)                    id="1"  ;;
    *cyberpunk*)                 id="2"  ;;
    *catppuccin*|*velvet*)       id="3"  ;;
    *japan*|*zen*)               id="4"  ;;
    *everforest*|*mist*)         id="5"  ;;
    *crimson*|*eclipse*)         id="6"  ;;
    *aurora*|*soundstage*)       id="7"  ;;
    *tokyo*|*sakura*)            id="8"  ;;
    *glass*|*frost*)             id="9"  ;;
    *rog*|*cyber*hud*|*hud*)     id="10" ;;
    *swiss*|*editorial*)         id="11" ;;
    *retro*|*terminal*|*synth*)  id="12" ;;
    *archipelago*|*ilhas*)       id="13" ;;
    *macos*|*dock*)              id="14" ;;
    *stealth*|*wings*)           id="15" ;;
esac

# ==============================================================================
# BUNDLE DEFINITIONS
# Fields: THEME_NAME  WALLPAPER  WAYLE_PRESET  MATUGEN_SCHEME  MATUGEN_CONTRAST
#         ANIM_PROFILE  KITTY_OPACITY  SHADER
# ==============================================================================
case "$id" in
    1)  # Nordic Slate — Montanha Ardósia + Chips Sóbrios (Preset 2)
        THEME_NAME="Nordic Slate"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Mountain.webp"
        WAYLE_PRESET="2"
        MATUGEN_SCHEME="neutral"
        MATUGEN_CONTRAST="0.05"
        ANIM_PROFILE="1. Fast-Snappy"
        KITTY_OPACITY="0.90"
        SHADER="off"
        ICON_THEME="Tela-nord-dark"
        ;;
    2)  # Cyberpunk Glow — Chuva Neon + Lâmina Full 0px (Preset 3)
        THEME_NAME="Cyberpunk Glow"
        WALLPAPER="$DOTFILES_DIR/wallpapers/City-Rainy-Night.webp"
        WAYLE_PRESET="3"
        MATUGEN_SCHEME="vibrant"
        MATUGEN_CONTRAST="0.20"
        ANIM_PROFILE="1. Fast-Snappy"
        KITTY_OPACITY="0.82"
        SHADER="cyberpunk"
        ICON_THEME="Tela-purple-dark"
        ;;
    3)  # Catppuccin Velvet — Janela Pastel + Pílula Aveludada (Preset 1)
        THEME_NAME="Catppuccin Velvet"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Pastel-Window.webp"
        WAYLE_PRESET="1"
        MATUGEN_SCHEME="tonal-spot"
        MATUGEN_CONTRAST="0.0"
        ANIM_PROFILE="4. Cozy-Cinematic"
        KITTY_OPACITY="0.88"
        SHADER="soft-bloom"
        ICON_THEME="Tela-dracula-dark"
        ;;
    4)  # Japanese Minimalist — Bonsai Zen + Barra Vertical Esquerda (Preset 11)
        THEME_NAME="Japanese Minimalist"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Bonsai-Plant.webp"
        WAYLE_PRESET="11"
        MATUGEN_SCHEME="fidelity"
        MATUGEN_CONTRAST="0.0"
        ANIM_PROFILE="2. Smooth-Fluid"
        KITTY_OPACITY="0.94"
        SHADER="off"
        ICON_THEME="Adwaita"
        ;;
    5)  # Everforest Mist — Pinheiros na Neblina + Ilhas Orgânicas (Preset 7)
        THEME_NAME="Everforest Mist"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Fog-Forest-Everforest.webp"
        WAYLE_PRESET="7"
        MATUGEN_SCHEME="content"
        MATUGEN_CONTRAST="0.05"
        ANIM_PROFILE="4. Cozy-Cinematic"
        KITTY_OPACITY="0.86"
        SHADER="off"
        ICON_THEME="Tela-green-dark"
        ;;
    6)  # Crimson Eclipse — Eclipse Solar Carmesim + 4 Blocos Quadrados 0px (Preset 17)
        THEME_NAME="Crimson Eclipse"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Red_Eclipse.webp"
        WAYLE_PRESET="17"
        MATUGEN_SCHEME="expressive"
        MATUGEN_CONTRAST="0.25"
        ANIM_PROFILE="1. Fast-Snappy"
        KITTY_OPACITY="0.88"
        SHADER="vibrance"
        ICON_THEME="Tela-red-dark"
        ;;
    7)  # Aurora Soundstage — Aurora Boreal + Estúdio CAVA (Preset 8)
        THEME_NAME="Aurora Soundstage"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Northern Lights6.webp"
        WAYLE_PRESET="8"
        MATUGEN_SCHEME="rainbow"
        MATUGEN_CONTRAST="0.12"
        ANIM_PROFILE="2. Smooth-Fluid"
        KITTY_OPACITY="0.83"
        SHADER="vibrance"
        ICON_THEME="Fluent-teal-dark"
        ;;
    8)  # Tokyo Sakura — Cerejeiras Sakura + Dynamic Top Notch (Preset 13)
        THEME_NAME="Tokyo Sakura"
        WALLPAPER="$DOTFILES_DIR/wallpapers/River-Moutains-Cherry-Blosums.webp"
        WAYLE_PRESET="13"
        MATUGEN_SCHEME="expressive"
        MATUGEN_CONTRAST="0.05"
        ANIM_PROFILE="3. Bouncy-Spring"
        KITTY_OPACITY="0.87"
        SHADER="soft-bloom"
        ICON_THEME="candy-icons"
        ;;
    9)  # Glassmorphism Frost — Vale Glacial + Vidro Fosco 38% + Blur 10x4 (Preset 9)
        THEME_NAME="Glassmorphism Frost"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Fantasy-Snow-Valley.webp"
        WAYLE_PRESET="9"
        MATUGEN_SCHEME="vibrant"
        MATUGEN_CONTRAST="0.05"
        ANIM_PROFILE="2. Smooth-Fluid"
        KITTY_OPACITY="0.68"
        SHADER="soft-bloom"
        ICON_THEME="Fluent-dark"
        ;;
    10) # ROG Cyber-HUD — Setup Gamer + Cockpit Dual-Surface Topo & Base (Preset 18)
        THEME_NAME="ROG Cyber-HUD"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Techno-Geek.webp"
        WAYLE_PRESET="18"
        MATUGEN_SCHEME="expressive"
        MATUGEN_CONTRAST="0.22"
        ANIM_PROFILE="1. Fast-Snappy"
        KITTY_OPACITY="0.88"
        SHADER="vibrance"
        ICON_THEME="Fluent-red-dark"
        ;;
    11) # Swiss Editorial — Geometria Minimalista + Rodapé Editorial Nítido (Preset 14)
        THEME_NAME="Swiss Editorial"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Minimal_Squares.webp"
        WAYLE_PRESET="14"
        MATUGEN_SCHEME="fidelity"
        MATUGEN_CONTRAST="0.05"
        ANIM_PROFILE="2. Smooth-Fluid"
        KITTY_OPACITY="0.95"
        SHADER="off"
        ICON_THEME="Fluent-grey-dark"
        ;;
    12) # Retro Terminal — Workstation CRT + Mainframe 0px + Shader CRT (Preset 15)
        THEME_NAME="Retro Terminal"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Retro - Programmer.webp"
        WAYLE_PRESET="15"
        MATUGEN_SCHEME="neutral"
        MATUGEN_CONTRAST="0.12"
        ANIM_PROFILE="1. Fast-Snappy"
        KITTY_OPACITY="0.95"
        SHADER="crt-retro"
        ICON_THEME="breeze-dark"
        ;;
    13) # Archipelago Float — Ilhotas na Água Calma + 3 Ilhas Flutuantes (Preset 16)
        THEME_NAME="Archipelago Float"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Abstract - Nature.webp"
        WAYLE_PRESET="16"
        MATUGEN_SCHEME="tonal-spot"
        MATUGEN_CONTRAST="0.05"
        ANIM_PROFILE="4. Cozy-Cinematic"
        KITTY_OPACITY="0.85"
        SHADER="off"
        ICON_THEME="Papirus-Dark"
        ;;
    14) # macOS Dock — Sunrise Cupertino + Dock Cápsula Compacta (Preset 4)
        THEME_NAME="macOS Dock"
        WALLPAPER="$DOTFILES_DIR/wallpapers/sunrise-landscape.webp"
        WAYLE_PRESET="4"
        MATUGEN_SCHEME="vibrant"
        MATUGEN_CONTRAST="0.05"
        ANIM_PROFILE="3. Bouncy-Spring"
        KITTY_OPACITY="0.88"
        SHADER="off"
        ICON_THEME="Tela-blue-dark"
        ;;
    15) # Stealth Dark — Estrada Noir P&B + Wings HUD 0-Blur Instantâneo (Preset 5)
        THEME_NAME="Stealth Dark"
        WALLPAPER="$DOTFILES_DIR/wallpapers/Night monochrome.webp"
        WAYLE_PRESET="5"
        MATUGEN_SCHEME="neutral"
        MATUGEN_CONTRAST="0.0"
        ANIM_PROFILE="5. Instant-Zero"
        KITTY_OPACITY="0.98"
        SHADER="off"
        ICON_THEME="Tela-black-dark"
        ;;
    *)
        echo "Opção inválida: $id" >&2
        exit 1
        ;;
esac

# Slug do pack de interação: sounds/themes/<slug>/{theme,open,close,...}.opus
declare -a sound_slugs=(
    "nordic-slate" "cyberpunk-glow" "catppuccin-velvet" "japanese-minimalist"
    "everforest-mist" "crimson-eclipse" "aurora-soundstage" "tokyo-sakura"
    "glassmorphism-frost" "rog-cyber-hud" "swiss-editorial" "retro-terminal"
    "archipelago-float" "macos-dock" "stealth-dark"
)
SOUND_THEME="${sound_slugs[$((id - 1))]}"

# Ícone temático do botão Dashboard na barra Wayle (importado de config/wayle/icons/)
declare -a dash_icons=(
    "cm-theme-nordic-symbolic" "cm-theme-cyberpunk-symbolic" "cm-theme-velvet-symbolic"
    "cm-theme-zen-symbolic" "cm-theme-everforest-symbolic" "cm-theme-eclipse-symbolic"
    "cm-theme-aurora-symbolic" "cm-theme-sakura-symbolic" "cm-theme-frost-symbolic"
    "cm-theme-rog-symbolic" "cm-theme-swiss-symbolic" "cm-theme-retro-symbolic"
    "cm-theme-archipelago-symbolic" "cm-theme-macos-symbolic" "cm-theme-stealth-symbolic"
)
DASH_ICON="${dash_icons[$((id - 1))]}"

mkdir -p "$CACHE_DIR"
echo "$id"              > "$THEME_STATE"
echo "$MATUGEN_SCHEME"  > "$SCHEME_STATE"
echo "$MATUGEN_CONTRAST" > "$CONTRAST_STATE"
echo "$SOUND_THEME"     > "$SOUND_STATE"

echo ":: Aplicando Tema Soberano: $THEME_NAME"

# 0. Play theme sound immediately (non-blocking) & apply icon theme
play_theme_sound
apply_icon_theme "$ICON_THEME"

# 1. Sync Matugen scheme + Dashboard emblem icon in wayle config.toml
WAYLE_CFG="$DOTFILES_DIR/config/wayle/config.toml"
if [ -f "$WAYLE_CFG" ]; then
    sed -i "s/^matugen-scheme = .*/matugen-scheme = \"${MATUGEN_SCHEME}\"/" "$WAYLE_CFG" 2>/dev/null || true
    sed -i "s/^matugen-contrast = .*/matugen-contrast = ${MATUGEN_CONTRAST}/" "$WAYLE_CFG" 2>/dev/null || true
    sed -i "/^\[modules\.dashboard\]/,/^\[/{s/^icon-override = .*/icon-override = \"${DASH_ICON}\"/}" "$WAYLE_CFG" 2>/dev/null || true
fi
if command -v wayle >/dev/null 2>&1; then
    wayle icons sync >/dev/null 2>&1 || true
fi

# 2. Apply bar preset (layout + gaps + rounding via WayleBarPresetSelect)
"$DOTFILES_DIR/scripts/WayleBarPresetSelect.sh" "$WAYLE_PRESET" >/dev/null 2>&1 || true

# 3. Sync Hyprland animation curve profile
ANIM_SRC="$DOTFILES_DIR/config/hypr/animations/${ANIM_PROFILE}.lua"
ANIM_DST="$DOTFILES_DIR/config/hypr/config/animations.lua"
if [ -f "$ANIM_SRC" ]; then
    cp -f "$ANIM_SRC" "$ANIM_DST"
    echo "$ANIM_PROFILE" > "$ANIM_STATE"
fi

# 4. Sync Kitty opacity
KITTY_CFG="$DOTFILES_DIR/config/kitty/kitty.conf"
if [ -f "$KITTY_CFG" ]; then
    sed -i -E "s/^background_opacity[[:space:]]+.*/background_opacity          ${KITTY_OPACITY}/" "$KITTY_CFG" 2>/dev/null || true
fi

# 5. Apply wallpaper + matugen color extraction (144Hz transition)
if [ -f "$WALLPAPER" ]; then
    SOBERANO_BUNDLE_APPLY=1 "$DOTFILES_DIR/scripts/WallpaperSelect.sh" --apply "$WALLPAPER" >/dev/null 2>&1 || true
fi

# 6. Apply GLSL screen shader
SHADER_SCRIPT="$DOTFILES_DIR/config/hypr/scripts/shader-manager.sh"
if [ -f "$SHADER_SCRIPT" ] && command -v hyprctl >/dev/null 2>&1; then
    bash "$SHADER_SCRIPT" "$SHADER" >/dev/null 2>&1 || true
fi

# 7. Reload Hyprland + Kitty
if command -v hyprctl >/dev/null 2>&1 && [ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ]; then
    hyprctl reload >/dev/null 2>&1 || true
fi
killall -SIGUSR1 kitty 2>/dev/null || true

# Notification
BAR_NAMES=(
    "" "Pílula"      "Chips"          "Blade Full"   "Dock Inferior"
    "Wings HUD"      "Island Capsule" "Ilhas Float"  "CAVA Audiofilo"
    "Vidro Fosco"    "Zen Mínimo"     "Vertical"     "ROG Telemetry"
    "Notch"          "Swiss Bottom"   "Retro Synth"  "Archipelago"
    "Blocos Táticos" "Cockpit"
)
BAR_LABEL="${BAR_NAMES[$WAYLE_PRESET]:-Preset $WAYLE_PRESET}"

if command -v notify-send >/dev/null 2>&1; then
    notify-send -u normal -a "Soberano Dotfiles" "󰏘 $THEME_NAME" \
        "Barra: $BAR_LABEL • ${MATUGEN_SCHEME} (${MATUGEN_CONTRAST})\nÍcones: ${ICON_THEME} • Animação: ${ANIM_PROFILE#*. } • Shader: ${SHADER}" 2>/dev/null || true
fi

echo "✓ Tema $THEME_NAME aplicado (Bar: $BAR_LABEL • Ícones: $ICON_THEME • $MATUGEN_SCHEME • ${ANIM_PROFILE#*. })"
