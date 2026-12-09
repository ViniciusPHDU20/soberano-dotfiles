#!/usr/bin/env bash
# ==============================================================================
# Hyprland Post-Processing GLSL Shader Manager
# ==============================================================================

SHADER_DIR="$HOME/.config/hypr/shaders"
STATE_FILE="$HOME/.config/hypr/.current_shader"
LAST_FILE="$HOME/.config/hypr/.last_shader"
RENDERED_SHADER="${XDG_CACHE_HOME:-$HOME/.cache}/soberano_active_shader.frag"

# Adapt accent/secondary border constants in themed GLSL shaders to the live Matugen palette
render_adaptive_shader() {
    local src="$1"
    local colors_css="$HOME/.config/gtk-4.0/colors.css"
    if [ ! -f "$colors_css" ] || ! grep -qE 'ALCHEMY_GOLD|PORTAL_LIME|SOBERANO_ACCENT|const vec3[[:space:]]+INK' "$src"; then
        echo "$src"
        return 0
    fi
    local acc_hex fg_hex
    acc_hex=$(awk '/^@define-color accent_color /{gsub(/[#;]/,"",$3); print $3; exit}' "$colors_css" 2>/dev/null || true)
    fg_hex=$(awk '/^@define-color window_fg_color /{gsub(/[#;]/,"",$3); print $3; exit}' "$colors_css" 2>/dev/null || true)
    if [[ ! "$acc_hex" =~ ^[0-9a-fA-F]{6}$ ]]; then
        echo "$src"
        return 0
    fi
    [[ "$fg_hex" =~ ^[0-9a-fA-F]{6}$ ]] || fg_hex="e8ecf2"

    local ar ag ab fr fg fb hr hg hb
    ar=$(awk -v h="$((16#${acc_hex:0:2}))" 'BEGIN{printf "%.4f", h/255.0}')
    ag=$(awk -v h="$((16#${acc_hex:2:2}))" 'BEGIN{printf "%.4f", h/255.0}')
    ab=$(awk -v h="$((16#${acc_hex:4:2}))" 'BEGIN{printf "%.4f", h/255.0}')
    fr=$(awk -v h="$((16#${fg_hex:0:2}))" 'BEGIN{printf "%.4f", h/255.0}')
    fg=$(awk -v h="$((16#${fg_hex:2:2}))" 'BEGIN{printf "%.4f", h/255.0}')
    fb=$(awk -v h="$((16#${fg_hex:4:2}))" 'BEGIN{printf "%.4f", h/255.0}')
    hr=$(awk -v a="$ar" -v b="$fr" 'BEGIN{printf "%.4f", a*0.58 + b*0.42}')
    hg=$(awk -v a="$ag" -v b="$fg" 'BEGIN{printf "%.4f", a*0.58 + b*0.42}')
    hb=$(awk -v a="$ab" -v b="$fb" 'BEGIN{printf "%.4f", a*0.58 + b*0.42}')

    mkdir -p "$(dirname "$RENDERED_SHADER")"
    sed -E \
        -e "s|^const vec3 ALCHEMY_GOLD = .*|const vec3 ALCHEMY_GOLD = vec3(${hr}, ${hg}, ${hb});|" \
        -e "s|^const vec3 EMBER_CRIMSON = .*|const vec3 EMBER_CRIMSON = vec3(${ar}, ${ag}, ${ab});|" \
        -e "s|^const vec3 PORTAL_LIME = .*|const vec3 PORTAL_LIME = vec3(${ar}, ${ag}, ${ab});|" \
        -e "s|^const vec3 PORTAL_CYAN = .*|const vec3 PORTAL_CYAN = vec3(${hr}, ${hg}, ${hb});|" \
        -e "s|^const vec3 SOBERANO_ACCENT = .*|const vec3 SOBERANO_ACCENT = vec3(${ar}, ${ag}, ${ab});|" \
        -e "s|^const vec3 SOBERANO_HIGHLIGHT = .*|const vec3 SOBERANO_HIGHLIGHT = vec3(${hr}, ${hg}, ${hb});|" \
        -e "s|^const vec3[[:space:]]+INK[[:space:]]+= .*|const vec3  INK          = vec3(${hr}, ${hg}, ${hb});|" \
        "$src" > "$RENDERED_SHADER"
    echo "$RENDERED_SHADER"
}

apply_shader() {
    local shader_name="$1"
    local shader_path
    if [[ "$shader_name" == /* ]]; then
        shader_path="$shader_name"
    else
        shader_path="$SHADER_DIR/$shader_name.frag"
    fi

    if [ "$shader_name" = "off" ] || [ -z "$shader_name" ]; then
        local prev
        prev=$(cat "$STATE_FILE" 2>/dev/null || echo "off")
        if [ -n "$prev" ] && [ "$prev" != "off" ]; then
            echo "$prev" > "$LAST_FILE"
        fi
        rm -f "$RENDERED_SHADER"
        hyprctl eval 'hl.config({ decoration = { screen_shader = "" } })' >/dev/null 2>&1
        echo "off" > "$STATE_FILE"
        notify-send -a "Hyprland Shaders" -i video-display "Shaders Desativados" "Pós-processamento desativado." -t 2000
        return 0
    fi

    if [ ! -f "$shader_path" ]; then
        notify-send -a "Hyprland Shaders" -u critical "Erro de Shader" "Arquivo não encontrado: $shader_name"
        return 1
    fi

    local effective_path
    effective_path=$(render_adaptive_shader "$shader_path")
    if [ "$effective_path" != "$RENDERED_SHADER" ]; then
        rm -f "$RENDERED_SHADER"
    fi
    hyprctl eval "hl.config({ decoration = { screen_shader = \"$effective_path\" } })" >/dev/null 2>&1
    echo "$shader_name" > "$STATE_FILE"
    echo "$shader_name" > "$LAST_FILE"
    
    local title=""
    case "$shader_name" in
        vibrance) title="Vibrance & Contrast Pop" ;;
        night-warm) title="Modo Noturno (Filtro Azul)" ;;
        crt-retro) title="Retro CRT Scanlines" ;;
        cyberpunk) title="Cyberpunk Neon Chroma" ;;
        monochrome) title="Cinema Monocromático" ;;
        soft-bloom) title="Soft Dream Bloom" ;;
        blueprint) title="Blueprint Prancha Técnica" ;;
        washi-zen) title="Washi Zen (Papel & Moldura Sumi)" ;;
        frost-lens) title="Frost Lens (Borda Glacial)" ;;
        eclipse-corona) title="Eclipse Corona (Retícula Carmesim)" ;;
        swiss-grid) title="Swiss Grid (Marcas de Corte)" ;;
        stealth-noir) title="Stealth Noir (Noir Tático)" ;;
        portal-c137) title="Portal C-137 (Lente Interdimensional)" ;;
        baphomet-sigil) title="Baphomet Sigil (Grimório & Ouro Alquímico)" ;;
        chronos-astrolabe) title="Chronos Astrolabe (Arcos Celestes & Meridianos)" ;;
        radar-sonar) title="Radar Sonar (Retícula & Escala Abissal)" ;;
        origami-paper) title="Origami Paper (Dobras de Canto & Fibra Washi)" ;;
        synthwave-tape) title="Synthwave Tape (Rack Analógico & Tracking)" ;;
        biolum-reef) title="Biolum Reef (Cáusticas Abissais Bioluminescentes)" ;;
        *) title="$shader_name" ;;
    esac
}

toggle_vibrance() {
    local current=$(cat "$STATE_FILE" 2>/dev/null || echo "off")
    if [ "$current" = "vibrance" ]; then
        apply_shader "off"
    else
        apply_shader "vibrance"
    fi
}

toggle_night() {
    local current=$(cat "$STATE_FILE" 2>/dev/null || echo "off")
    if [ "$current" = "night-warm" ]; then
        apply_shader "off"
    else
        apply_shader "night-warm"
    fi
}

toggle_last() {
    local current last
    current=$(cat "$STATE_FILE" 2>/dev/null || echo "off")
    if [ "$current" != "off" ] && [ -n "$current" ]; then
        apply_shader "off"
    else
        last=$(cat "$LAST_FILE" 2>/dev/null || echo "vibrance")
        if [ -z "$last" ] || [ "$last" = "off" ] || ([[ "$last" == /* ]] && [ ! -f "$last" ]) || ([[ "$last" != /* ]] && [ ! -f "$SHADER_DIR/$last.frag" ]); then
            last="vibrance"
        fi
        apply_shader "$last"
        notify-send -a "Hyprland Shaders" -i video-display "Shader Reativado" "Shader ativo: $last" -t 1800
    fi
}

show_menu() {
    local current=$(cat "$STATE_FILE" 2>/dev/null || echo "off")
    
    local options="󰌪 Desativar (Off)\n󰏘 Vibrance Pop (Cores Vivas & Contraste)\n󰖔 Modo Noturno (Filtro Luz Azul 3600K)\n󰢩 Cyberpunk Neon (Chroma & Retícula)\n󰑋 Retro CRT (Scanlines & Distorção)\n󰄄 Cinema Monocromático (Black & White)\n󰔎 Soft Dream Glow (Bloom Suave)\n󰕮 Blueprint (Moldura Técnica de Prancha)\n󱗿 Washi Zen (Fibra & Borda Sumi)\n󰜗 Frost Lens (Lente Glacial)\n󰃜 Eclipse Corona (Retícula Carmesim)\n󰗆 Swiss Grid (Marcas de Corte Editorial)\n󰯈 Stealth Noir (Noir Tático)\n🌀 Portal C-137 (Lente Interdimensional)\n⛧ Baphomet Sigil (Grimório & Ouro Alquímico)\n󰥔 Chronos Astrolabe (Arcos Celestes)\n󰐷 Radar Sonar (Retícula Abissal)\n󰈙 Origami Paper (Dobras & Washi)\n󰀥 Synthwave Tape (Rack Hi-Fi)\n󰖌 Biolum Reef (Cáusticas Abissais)"

    local choice=$(echo -e "$options" | fuzzel --dmenu -p "󰌪 Shaders GLSL [$current] ❯ " -w 58 -l 20)

    case "$choice" in
        *"Desativar"*) apply_shader "off" ;;
        *"Vibrance"*) apply_shader "vibrance" ;;
        *"Modo Noturno"*) apply_shader "night-warm" ;;
        *"Cyberpunk"*) apply_shader "cyberpunk" ;;
        *"Retro CRT"*) apply_shader "crt-retro" ;;
        *"Monocromático"*) apply_shader "monochrome" ;;
        *"Soft Dream"*) apply_shader "soft-bloom" ;;
        *"Blueprint"*) apply_shader "blueprint" ;;
        *"Washi Zen"*) apply_shader "washi-zen" ;;
        *"Frost Lens"*) apply_shader "frost-lens" ;;
        *"Eclipse Corona"*) apply_shader "eclipse-corona" ;;
        *"Swiss Grid"*) apply_shader "swiss-grid" ;;
        *"Stealth Noir"*) apply_shader "stealth-noir" ;;
        *"Portal C-137"*) apply_shader "portal-c137" ;;
        *"Baphomet Sigil"*) apply_shader "baphomet-sigil" ;;
        *"Chronos Astrolabe"*) apply_shader "chronos-astrolabe" ;;
        *"Radar Sonar"*) apply_shader "radar-sonar" ;;
        *"Origami Paper"*) apply_shader "origami-paper" ;;
        *"Synthwave Tape"*) apply_shader "synthwave-tape" ;;
        *"Biolum Reef"*) apply_shader "biolum-reef" ;;
    esac
}

case "$1" in
    vibrance|night-warm|crt-retro|cyberpunk|monochrome|soft-bloom|blueprint|washi-zen|frost-lens|eclipse-corona|swiss-grid|stealth-noir|portal-c137|baphomet-sigil|chronos-astrolabe|radar-sonar|origami-paper|synthwave-tape|biolum-reef|off)
        apply_shader "$1"
        ;;
    toggle|toggle-last)
        toggle_last
        ;;
    toggle-vibrance)
        toggle_vibrance
        ;;
    toggle-night)
        toggle_night
        ;;
    refresh)
        cur=$(cat "$STATE_FILE" 2>/dev/null || echo "off")
        if [ -n "$cur" ] && [ "$cur" != "off" ]; then
            if [[ "$cur" == /* ]] && [ -f "$cur" ]; then
                apply_shader "$cur"
            elif [ -f "$SHADER_DIR/$cur.frag" ]; then
                apply_shader "$cur"
            fi
        fi
        ;;
    menu|"")
        show_menu
        ;;
    *)
        echo "Uso: $0 [vibrance|night-warm|crt-retro|cyberpunk|monochrome|soft-bloom|blueprint|washi-zen|frost-lens|eclipse-corona|swiss-grid|stealth-noir|portal-c137|baphomet-sigil|chronos-astrolabe|radar-sonar|origami-paper|synthwave-tape|biolum-reef|off|toggle|toggle-last|toggle-vibrance|toggle-night|refresh|menu]"
        ;;
esac
