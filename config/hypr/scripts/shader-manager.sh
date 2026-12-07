#!/usr/bin/env bash
# ==============================================================================
# Hyprland Post-Processing GLSL Shader Manager
# ==============================================================================

SHADER_DIR="$HOME/.config/hypr/shaders"
STATE_FILE="$HOME/.config/hypr/.current_shader"
LAST_FILE="$HOME/.config/hypr/.last_shader"

apply_shader() {
    local shader_name="$1"
    local shader_path="$SHADER_DIR/$shader_name.frag"

    if [ "$shader_name" = "off" ] || [ -z "$shader_name" ]; then
        local prev
        prev=$(cat "$STATE_FILE" 2>/dev/null || echo "off")
        if [ -n "$prev" ] && [ "$prev" != "off" ]; then
            echo "$prev" > "$LAST_FILE"
        fi
        hyprctl eval 'hl.config({ decoration = { screen_shader = "" } })' >/dev/null 2>&1
        echo "off" > "$STATE_FILE"
        notify-send -a "Hyprland Shaders" -i video-display "Shaders Desativados" "Pós-processamento desativado." -t 2000
        return 0
    fi

    if [ ! -f "$shader_path" ]; then
        notify-send -a "Hyprland Shaders" -u critical "Erro de Shader" "Arquivo não encontrado: $shader_name.frag"
        return 1
    fi

    hyprctl eval "hl.config({ decoration = { screen_shader = \"$shader_path\" } })" >/dev/null 2>&1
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
        if [ -z "$last" ] || [ "$last" = "off" ] || [ ! -f "$SHADER_DIR/$last.frag" ]; then
            last="vibrance"
        fi
        apply_shader "$last"
        notify-send -a "Hyprland Shaders" -i video-display "Shader Reativado" "Shader ativo: $last" -t 1800
    fi
}

show_menu() {
    local current=$(cat "$STATE_FILE" 2>/dev/null || echo "off")
    
    local options="󰌪 Desativar (Off)\n󰏘 Vibrance Pop (Cores Vivas & Contraste)\n󰖔 Modo Noturno (Filtro Luz Azul 3600K)\n󰢩 Cyberpunk Neon (Chroma & Retícula)\n󰑋 Retro CRT (Scanlines & Distorção)\n󰄄 Cinema Monocromático (Black & White)\n󰔎 Soft Dream Glow (Bloom Suave)\n󰕮 Blueprint (Moldura Técnica de Prancha)\n󱗿 Washi Zen (Fibra & Borda Sumi)\n󰜗 Frost Lens (Lente Glacial)\n󰃜 Eclipse Corona (Retícula Carmesim)\n󰗆 Swiss Grid (Marcas de Corte Editorial)\n󰯈 Stealth Noir (Noir Tático)\n🌀 Portal C-137 (Lente Interdimensional)\n⛧ Baphomet Sigil (Grimório & Ouro Alquímico)"

    local choice=$(echo -e "$options" | fuzzel --dmenu -p "󰌪 Shaders GLSL [$current] ❯ " -w 58 -l 16)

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
    esac
}

case "$1" in
    vibrance|night-warm|crt-retro|cyberpunk|monochrome|soft-bloom|blueprint|washi-zen|frost-lens|eclipse-corona|swiss-grid|stealth-noir|portal-c137|baphomet-sigil|off)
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
    menu|"")
        show_menu
        ;;
    *)
        echo "Uso: $0 [vibrance|night-warm|crt-retro|cyberpunk|monochrome|soft-bloom|blueprint|washi-zen|frost-lens|eclipse-corona|swiss-grid|stealth-noir|portal-c137|baphomet-sigil|off|toggle|toggle-vibrance|toggle-night|menu]"
        ;;
esac
