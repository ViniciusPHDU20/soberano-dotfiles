#!/usr/bin/env bash
# ==============================================================================
# Soberano Native Wayle Bar Preset Selector & Dynamic Hyprland Gaps Engine
# Synchronizes bar geometry with Hyprland window gaps, borders, and rounding
# Bound to: Super + Ctrl + B
# ==============================================================================
set -euo pipefail

SCRIPT_PATH="$(readlink -f "${BASH_SOURCE[0]}")"
SCRIPT_DIR="$(cd "$(dirname "$SCRIPT_PATH")" && pwd)"
DOTFILES_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

WAYLE_CFG="${DOTFILES_DIR}/config/wayle/config.toml"
WAYLE_RUNTIME="${DOTFILES_DIR}/config/wayle/runtime.toml"
PRESET_STATE="${XDG_CACHE_HOME:-$HOME/.cache}/soberano_wayle_preset.txt"

current_preset=$(cat "$PRESET_STATE" 2>/dev/null || echo "2")

declare -a presets=(
    "1   — Floating Pill Top (Pílula Flutuante Suave • Gaps 10/8 • Rounding 12px)"
    "2   — Block-Prefix Chips (Padrão Nativo Wayle • Gaps 8/8 • Rounding 10px)"
    "3   — Full-Width Top Blade (Lâmina Cyberpunk • Gaps 2px • Rounding 0px)"
    "4   — Floating macOS Dock (Dock Inferior Flutuante • Gaps Bottom 14px • Rounding 14px)"
    "5   — Split Dual-Wings HUD (Asas nos Cantos • Centro 100% Livre • Gaps 12px)"
    "6   — Dynamic Island Capsule (Cápsula Central • Gaps Top 14px • Rounding 14px)"
    "7   — Island Floating Clusters (Ilhas Transparentes • Gaps 10px • Rounding 16px)"
    "8   — Audiophile Soundstage (Foco CAVA & Player Musical • Gaps 10px • Rounding 12px)"
    "9   — Glassmorphism Frost (Vidro Fosco 50% • Gaps 8px • Rounding 10px)"
    "10  — Stealth Zen Minimalist (Workspaces • App Ativo • Bandeja • Relógio • Gaps 2px)"
    "11  — Lateral Vertical Blade (Barra Vertical Esquerda • Espaço 100% Livre • Gaps 8px)"
    "12  — ROG Telemetry Cyber-HUD (Aero Cyber-Militar • Telemetria Viva • Gaps 4px • 0px Sharp)"
    "13  — Dynamic Top Notch (Cápsula Flutuante no Topo • Rounding 14px • Gaps 10px)"
    "14  — Swiss Editorial Typographic (Design Editorial Suíço Inferior • Gaps 6px • Rounding 6px)"
    "15  — Retro-Terminal Synth (Mainframe Monospace • Blocos Retro • Gaps 6px • Rounding 2px)"
    "16  — Floating Archipelago (Trio de Ilhas Flutuantes • 3 Barras Independentes • Gaps 10px)"
    "17  — Tactical Cyber-Blocks (4 Ilhas Quadradas • 0px Sharp • Apps & Systray • Gaps 10px)"
    "18  — Cockpit Split Dual-Surface (Topo: WS+Apps • Base: Relógio+Status • 4 Blocos)"
)

options=()
for entry in "${presets[@]}"; do
    key="${entry%% *}"
    if [[ "$key" == "$current_preset" ]]; then
        options+=("👉 $entry")
    else
        options+=("   $entry")
    fi
done

if [[ $# -ge 1 && -n "$1" ]]; then
    chosen="$1"
else
    chosen=$(printf '%s\n' "${options[@]}" | fuzzel --dmenu -p "󰕮 Wayle & Hyprland Layout ❯ " -w 90 -l 18 || true)
fi
[ -z "$chosen" ] && exit 0

clean=$(echo "$chosen" | sed 's/^👉 //; s/^   //')
id="${clean%% *}"

mkdir -p "$(dirname "$PRESET_STATE")"
echo "$id" > "$PRESET_STATE"

# Clear any stale runtime overrides so config.toml changes are applied directly
echo "" > "$WAYLE_RUNTIME"

python3 - "$WAYLE_CFG" "$id" "$DOTFILES_DIR" <<'PY'
import sys, re, os, subprocess

cfg_path, preset_id = sys.argv[1], sys.argv[2]
with open(cfg_path, "r") as f:
    cfg_text = f.read()

# Layout definitions
L_STANDARD = """[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "hyprland-workspaces", "window-title"]
center = ["clock", "media", "cava"]
right = [
    { name = "hardware", modules = ["cpu", "ram", "storage"] },
    "weather",
    "volume",
    "microphone",
    "network",
    "custom-updates",
    "systray",
    "notifications"
]"""

L_DOCK = """[[bar.layout]]
monitor = "*"
show = true
left = []
center = [{ name = "dock-capsule", modules = ["dashboard", "hyprland-workspaces", "volume", "network", "systray", "clock", "notifications"] }]
right = []"""

L_WINGS = """[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "hyprland-workspaces", "window-title"]
center = []
right = [
    { name = "hardware", modules = ["cpu", "ram", "storage"] },
    "weather",
    "volume",
    "custom-updates",
    "systray",
    "clock",
    "notifications"
]"""

L_ISLAND = """[[bar.layout]]
monitor = "*"
show = true
left = []
center = ["dashboard", "hyprland-workspaces", "clock", "media", "custom-updates", "volume", "systray"]
right = []"""

L_AUDIOPHILE = """[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "hyprland-workspaces"]
center = ["media", "cava"]
right = ["volume", "custom-updates", "systray", "clock", "notifications"]"""

L_ZEN = """[[bar.layout]]
monitor = "*"
show = true
left = []
center = ["hyprland-workspaces", "window-title", "custom-updates", "systray", "clock"]
right = []"""

L_VERTICAL_LEFT = """[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "hyprland-workspaces"]
center = ["clock"]
right = ["systray", "volume", "custom-updates", "notifications"]"""

L_TELEMETRY = """[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "hyprland-workspaces", { name = "telemetry", modules = ["cpu", "ram", "storage"] }]
center = ["window-title"]
right = ["cava", "volume", "microphone", "network", "systray", "clock", "notifications"]"""

L_NOTCH = """[[bar.layout]]
monitor = "*"
show = true
left = []
center = [{ name = "notch-capsule", modules = ["dashboard", "hyprland-workspaces", "clock", "media", "volume", "systray", "notifications"] }]
right = []"""

L_SWISS = """[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "window-title"]
center = ["hyprland-workspaces"]
right = ["weather", "volume", "custom-updates", "systray", "clock", "notifications"]"""

L_RETRO = """[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "hyprland-workspaces", "window-title"]
center = ["clock", "cava"]
right = [{ name = "sys", modules = ["cpu", "ram"] }, "volume", "network", "custom-updates", "systray", "notifications"]"""

L_ARCHIPELAGO = """[[bar.layout]]
monitor = "*"
show = true
left = [{ name = "nav-island", modules = ["dashboard", "hyprland-workspaces"] }]
center = [{ name = "focus-island", modules = ["clock"] }]
right = [{ name = "status-island", modules = ["systray", "volume", "network", "notifications"] }]"""

L_TACTICAL_BLOCKS = """[[bar.layout]]
monitor = "*"
show = true
left = [
    { name = "block-ws", modules = ["dashboard", "hyprland-workspaces"] },
    { name = "block-apps", modules = ["window-title", "systray"] }
]
center = [
    { name = "block-clock", modules = ["clock"] }
]
right = [
    { name = "block-status", modules = ["volume", "network", "custom-updates", "notifications"] }
]"""

L_COCKPIT_TOP = """[[bar.layout]]
monitor = "*"
show = true
left = [
    { name = "block-ws", modules = ["dashboard", "hyprland-workspaces"] }
]
center = []
right = [
    { name = "block-apps", modules = ["window-title", "systray"] }
]"""

M_STANDARD = {
    "hyprland-workspaces": {"app-icons-show": "true"},
    "clock": {"format": '"%H:%M  •  %a %d %b"', "icon-show": "true", "label-show": "true"},
    "volume": {"label-show": "true"},
    "network": {"label-show": "true"},
    "notifications": {"label-show": "true"},
}

M_SLIM_VERTICAL = {
    "hyprland-workspaces": {"app-icons-show": "false"},
    "clock": {"format": '"%H:%M"', "icon-show": "false", "label-show": "true"},
    "volume": {"label-show": "false"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "false"},
}

M_ARCHIPELAGO = {
    "hyprland-workspaces": {"app-icons-show": "false"},
    "clock": {"format": '"%H:%M  •  %a %d"', "icon-show": "true", "label-show": "true"},
    "volume": {"label-show": "true"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "true"},
}

M_TACTICAL_BLOCKS = {
    "hyprland-workspaces": {"app-icons-show": "true"},
    "clock": {"format": '"%H:%M:%S  •  %d/%m"', "icon-show": "true", "label-show": "true"},
    "volume": {"label-show": "true"},
    "network": {"label-show": "true"},
    "notifications": {"label-show": "true"},
}

M_DOCK = {
    "hyprland-workspaces": {"app-icons-show": "true"},
    "clock": {"format": '"%H:%M"', "icon-show": "false", "label-show": "true"},
    "volume": {"label-show": "false"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "false"},
}

def update_toml_table(toml_text, table_name, key_values):
    pattern = rf"(?s)(\[{re.escape(table_name)}\]\n)(.*?)((?=\n\[)|\Z)"
    match = re.search(pattern, toml_text)
    if not match:
        return toml_text
    header = match.group(1)
    body = match.group(2)
    lines = body.splitlines()
    new_lines = []
    found_keys = set()
    for l in lines:
        matched = False
        for k, v in key_values.items():
            if l.strip().startswith(f"{k} ") or l.strip().startswith(f"{k}="):
                new_lines.append(f"{k} = {v}")
                found_keys.add(k)
                matched = True
                break
        if not matched:
            new_lines.append(l)
    for k, v in key_values.items():
        if k not in found_keys:
            new_lines.append(f"{k} = {v}")
    new_body = "\n".join(new_lines)
    return toml_text[:match.start()] + header + new_body + toml_text[match.end():]

def update_module_table(toml_text, module_name, key_values):
    return update_toml_table(toml_text, f"modules.{module_name}", key_values)

presets = {
    # 1. Floating Pill Top (Pílula Flutuante)
    "1": {
        "bar": {
            "location": '"top"',
            "scale": "0.96",
            "inset-edge": "0.45",
            "inset-ends": "1.6",
            "padding": "0.32",
            "padding-ends": "0.65",
            "module-gap": "0.45",
            "bg": '"bg-surface"',
            "background-opacity": "88",
            "rounding": '"full"',
            "border-location": '"all"',
            "border-width": "1",
            "border-color": '"border-accent"',
            "shadow": '"floating"',
            "button-variant": '"basic"',
            "button-rounding": '"full"',
            "button-border-location": '"all"',
            "button-border-width": "1",
            "button-group-border-location": '"none"',
            "button-group-rounding": '"full"',
        },
        "layout": L_STANDARD,
        "hypr": {
            "gaps_in": 6,
            "gaps_out": "{ top = 14, right = 12, bottom = 12, left = 12 }",
            "rounding": 18,
            "border_size": 2,
            "border_angle": 45,
            "inactive_opacity": 0.92,
            "blur_enabled": True,
            "blur_size": 6,
            "blur_passes": 3,
            "blur_xray": False,
        },
    },
    # 2. Block-Prefix Chips (Padrão Wayle)
    "2": {
        "bar": {
            "location": '"top"',
            "scale": "0.94",
            "inset-edge": "0.3",
            "inset-ends": "0.45",
            "padding": "0.26",
            "padding-ends": "0.45",
            "module-gap": "0.35",
            "bg": '"bg-surface"',
            "background-opacity": "92",
            "rounding": '"sm"',
            "border-location": '"all"',
            "border-width": "1",
            "border-color": '"border-subtle"',
            "shadow": '"none"',
            "button-variant": '"block-prefix"',
            "button-rounding": '"sm"',
            "button-border-location": '"all"',
            "button-border-width": "1",
            "button-group-border-location": '"none"',
            "button-group-rounding": '"sm"',
        },
        "layout": L_STANDARD,
        "hypr": {
            "gaps_in": 3,
            "gaps_out": "{ top = 8, right = 8, bottom = 8, left = 8 }",
            "rounding": 6,
            "border_size": 2,
            "border_angle": 45,
            "inactive_opacity": 0.94,
            "blur_enabled": True,
            "blur_size": 3,
            "blur_passes": 1,
            "blur_xray": False,
        },
    },
    # 3. Full-Width Top Blade (Cyberpunk)
    "3": {
        "bar": {
            "location": '"top"',
            "scale": "0.96",
            "inset-edge": "0.0",
            "inset-ends": "0.0",
            "padding": "0.26",
            "padding-ends": "0.45",
            "module-gap": "0.35",
            "bg": '"bg-surface"',
            "background-opacity": "96",
            "rounding": '"none"',
            "border-location": '"bottom"',
            "border-width": "2",
            "border-color": '"border-accent"',
            "shadow": '"none"',
            "button-variant": '"icon-square"',
            "button-rounding": '"none"',
            "button-border-location": '"all"',
            "button-border-width": "1",
            "button-group-border-location": '"none"',
            "button-group-rounding": '"none"',
        },
        "layout": L_STANDARD,
        "hypr": {
            "gaps_in": 2,
            "gaps_out": "{ top = 2, right = 2, bottom = 2, left = 2 }",
            "rounding": 0,
            "border_size": 3,
            "border_angle": 90,
            "inactive_opacity": 0.88,
            "blur_enabled": True,
            "blur_size": 6,
            "blur_passes": 2,
            "blur_xray": False,
        },
    },
    # 4. Floating macOS Dock (Dock Inferior em Cápsula Compacta Estilo Apple)
    "4": {
        "bar": {
            "location": '"bottom"',
            "scale": "0.96",
            "inset-edge": "0.45",
            "inset-ends": "0.6",
            "padding": "0.14",
            "padding-ends": "0.3",
            "module-gap": "0.4",
            "bg": '"transparent"',
            "background-opacity": "0",
            "rounding": '"none"',
            "border-location": '"none"',
            "border-width": "0",
            "shadow": '"floating"',
            "button-variant": '"basic"',
            "button-rounding": '"md"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-background": '"bg-surface"',
            "button-group-opacity": "82",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-border-color": '"border-subtle"',
            "button-group-rounding": '"lg"',
            "button-group-padding": "0.28",
            "button-group-module-gap": "0.45",
            "button-icon-size": "1.18",
            "button-icon-padding": "0.55",
        },
        "layout": L_DOCK,
        "modules": M_DOCK,
        "hypr": {
            "gaps_in": 6,
            "gaps_out": "{ top = 10, right = 12, bottom = 16, left = 12 }",
            "rounding": 10,
            "border_size": 1,
            "border_angle": 45,
            "inactive_opacity": 0.94,
            "blur_enabled": True,
            "blur_size": 9,
            "blur_passes": 3,
            "blur_xray": False,
        },
    },
    # 5. Split Dual-Wings HUD (Asas nos Cantos • Centro 100% Livre)
    "5": {
        "bar": {
            "location": '"top"',
            "scale": "0.92",
            "inset-edge": "0.25",
            "inset-ends": "0.4",
            "padding": "0.15",
            "padding-ends": "0.3",
            "module-gap": "0.4",
            "bg": '"transparent"',
            "background-opacity": "0",
            "rounding": '"none"',
            "border-location": '"none"',
            "border-width": "0",
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"none"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-background": '"bg-surface"',
            "button-group-opacity": "96",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-border-color": '"border-subtle"',
            "button-group-rounding": '"none"',
        },
        "layout": L_WINGS,
        "hypr": {
            "gaps_in": 2,
            "gaps_out": "{ top = 4, right = 4, bottom = 4, left = 4 }",
            "rounding": 0,
            "border_size": 1,
            "border_angle": 0,
            "inactive_opacity": 1.0,
            "blur_enabled": False,
            "blur_size": 2,
            "blur_passes": 1,
            "blur_xray": False,
        },
    },
    # 6. Dynamic Island Capsule (Cápsula Flutuante Central)
    "6": {
        "bar": {
            "location": '"top"',
            "scale": "1.0",
            "inset-edge": "0.5",
            "inset-ends": "0.6",
            "padding": "0.18",
            "padding-ends": "0.3",
            "module-gap": "0.35",
            "bg": '"transparent"',
            "background-opacity": "0",
            "rounding": '"none"',
            "border-location": '"none"',
            "border-width": "0",
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"full"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-background": '"bg-surface"',
            "button-group-opacity": "94",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-border-color": '"border-accent"',
            "button-group-rounding": '"full"',
        },
        "layout": L_ISLAND,
        "hypr": {
            "gaps_in": 4,
            "gaps_out": "{ top = 14, right = 8, bottom = 8, left = 8 }",
            "rounding": 14,
            "border_size": 2,
            "border_angle": 45,
            "inactive_opacity": 0.92,
            "blur_enabled": True,
            "blur_size": 4,
            "blur_passes": 2,
            "blur_xray": False,
        },
    },
    # 7. Island Floating Clusters (Ilhas Orgânicas Arredondadas)
    "7": {
        "bar": {
            "location": '"top"',
            "scale": "0.95",
            "inset-edge": "0.4",
            "inset-ends": "0.5",
            "padding": "0.2",
            "padding-ends": "0.3",
            "module-gap": "0.65",
            "bg": '"transparent"',
            "background-opacity": "0",
            "rounding": '"none"',
            "border-location": '"none"',
            "border-width": "0",
            "shadow": '"none"',
            "button-variant": '"block-prefix"',
            "button-rounding": '"full"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-background": '"bg-elevated"',
            "button-group-opacity": "90",
            "button-group-border-location": '"all"',
            "button-group-border-color": '"border-subtle"',
            "button-group-rounding": '"full"',
        },
        "layout": L_STANDARD,
        "hypr": {
            "gaps_in": 5,
            "gaps_out": "{ top = 12, right = 12, bottom = 12, left = 12 }",
            "rounding": 14,
            "border_size": 2,
            "border_angle": 45,
            "inactive_opacity": 0.90,
            "blur_enabled": True,
            "blur_size": 7,
            "blur_passes": 3,
            "blur_xray": False,
        },
    },
    # 8. Audiophile Soundstage (Foco CAVA & Player Musical)
    "8": {
        "bar": {
            "location": '"top"',
            "scale": "0.96",
            "inset-edge": "0.35",
            "inset-ends": "0.6",
            "padding": "0.3",
            "padding-ends": "0.5",
            "module-gap": "0.4",
            "bg": '"bg-surface"',
            "background-opacity": "90",
            "rounding": '"lg"',
            "border-location": '"all"',
            "border-width": "1",
            "border-color": '"border-accent"',
            "shadow": '"drop"',
            "button-variant": '"basic"',
            "button-rounding": '"lg"',
            "button-border-location": '"all"',
            "button-border-width": "1",
            "button-group-border-location": '"none"',
            "button-group-rounding": '"lg"',
        },
        "layout": L_AUDIOPHILE,
        "hypr": {
            "gaps_in": 4,
            "gaps_out": "{ top = 10, right = 8, bottom = 8, left = 8 }",
            "rounding": 12,
            "border_size": 2,
            "border_angle": 135,
            "inactive_opacity": 0.89,
            "blur_enabled": True,
            "blur_size": 6,
            "blur_passes": 2,
            "blur_xray": False,
        },
    },
    # 9. Glassmorphism Frost (Vidro Fosco Translúcido Real)
    "9": {
        "bar": {
            "location": '"top"',
            "scale": "0.95",
            "inset-edge": "0.38",
            "inset-ends": "0.45",
            "padding": "0.3",
            "padding-ends": "0.5",
            "module-gap": "0.4",
            "bg": '"bg-surface"',
            "background-opacity": "38",
            "dropdown-opacity": "74",
            "button-opacity": "78",
            "button-bg-opacity": "45",
            "rounding": '"lg"',
            "border-location": '"all"',
            "border-width": "1",
            "border-color": '"border-accent"',
            "shadow": '"floating"',
            "button-variant": '"basic"',
            "button-rounding": '"md"',
            "button-border-location": '"all"',
            "button-border-width": "1",
            "button-group-border-location": '"none"',
            "button-group-rounding": '"md"',
        },
        "layout": L_STANDARD,
        "hypr": {
            "gaps_in": 5,
            "gaps_out": "{ top = 10, right = 10, bottom = 10, left = 10 }",
            "rounding": 14,
            "border_size": 1,
            "border_angle": 45,
            "inactive_opacity": 0.80,
            "blur_enabled": True,
            "blur_size": 10,
            "blur_passes": 4,
            "blur_xray": True,
        },
    },
    # 10. Stealth Zen Minimalist (Workspaces + App em Uso + Relógio)
    "10": {
        "bar": {
            "location": '"top"',
            "scale": "0.88",
            "inset-edge": "0.2",
            "inset-ends": "0.8",
            "padding": "0.22",
            "padding-ends": "0.45",
            "module-gap": "0.35",
            "bg": '"bg-surface"',
            "background-opacity": "92",
            "rounding": '"full"',
            "border-location": '"all"',
            "border-width": "1",
            "border-color": '"border-subtle"',
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"full"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-border-location": '"none"',
            "button-group-rounding": '"full"',
        },
        "layout": L_ZEN,
        "hypr": {
            "gaps_in": 1,
            "gaps_out": "{ top = 2, right = 2, bottom = 2, left = 2 }",
            "rounding": 4,
            "border_size": 1,
        },
    },
    # 11. Lateral Vertical Blade (Barra Vertical Esquerda • Zen Wabi-Sabi)
    "11": {
        "bar": {
            "location": '"left"',
            "scale": "0.78",
            "inset-edge": "0.2",
            "inset-ends": "0.45",
            "padding": "0.14",
            "padding-ends": "0.35",
            "module-gap": "0.25",
            "bg": '"bg-surface"',
            "background-opacity": "92",
            "rounding": '"md"',
            "border-location": '"all"',
            "border-width": "1",
            "border-color": '"border-subtle"',
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"sm"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-border-location": '"none"',
            "button-group-rounding": '"sm"',
            "button-icon-size": "1.05",
            "button-icon-padding": "0.4",
            "button-label-size": "0.75",
        },
        "layout": L_VERTICAL_LEFT,
        "modules": M_SLIM_VERTICAL,
        "hypr": {
            "gaps_in": 7,
            "gaps_out": "{ top = 12, right = 14, bottom = 12, left = 12 }",
            "rounding": 6,
            "border_size": 1,
            "border_angle": 0,
            "inactive_opacity": 0.96,
            "blur_enabled": False,
            "blur_size": 2,
            "blur_passes": 1,
            "blur_xray": False,
        },
    },
    # 12. ROG Telemetry Cyber-HUD (Aero Cyber-Militar • Telemetria Viva • 0px Sharp)
    "12": {
        "bar": {
            "location": '"top"',
            "scale": "0.98",
            "inset-edge": "0.0",
            "inset-ends": "0.0",
            "padding": "0.22",
            "padding-ends": "0.5",
            "module-gap": "0.3",
            "bg": '"bg-surface"',
            "background-opacity": "98",
            "rounding": '"none"',
            "border-location": '"bottom"',
            "border-width": "2",
            "border-color": '"border-accent"',
            "shadow": '"none"',
            "button-variant": '"icon-square"',
            "button-rounding": '"none"',
            "button-border-location": '"all"',
            "button-border-width": "1",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-rounding": '"none"',
        },
        "layout": L_TELEMETRY,
        "hypr": {
            "gaps_in": 2,
            "gaps_out": "{ top = 4, right = 4, bottom = 4, left = 4 }",
            "rounding": 0,
            "border_size": 2,
        },
    },
    # 13. Dynamic Top Notch (Notch Central Flutuante no Topo)
    "13": {
        "bar": {
            "location": '"top"',
            "scale": "0.96",
            "inset-edge": "0.0",
            "inset-ends": "0.5",
            "padding": "0.15",
            "padding-ends": "0.3",
            "module-gap": "0.35",
            "bg": '"transparent"',
            "background-opacity": "0",
            "rounding": '"none"',
            "border-location": '"none"',
            "border-width": "0",
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"full"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-background": '"bg-surface"',
            "button-group-opacity": "94",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-border-color": '"border-accent"',
            "button-group-rounding": '"lg"',
            "button-group-padding": "0.22",
            "button-group-module-gap": "0.35",
        },
        "layout": L_NOTCH,
        "hypr": {
            "gaps_in": 5,
            "gaps_out": "{ top = 12, right = 10, bottom = 10, left = 10 }",
            "rounding": 16,
            "border_size": 2,
            "border_angle": 45,
            "inactive_opacity": 0.90,
            "blur_enabled": True,
            "blur_size": 5,
            "blur_passes": 2,
            "blur_xray": False,
        },
    },
    # 14. Swiss Editorial Typographic (Design Editorial Suíço Inferior)
    "14": {
        "bar": {
            "location": '"bottom"',
            "scale": "0.90",
            "inset-edge": "0.0",
            "inset-ends": "0.0",
            "padding": "0.18",
            "padding-ends": "0.8",
            "module-gap": "0.6",
            "bg": '"bg-surface"',
            "background-opacity": "98",
            "rounding": '"none"',
            "border-location": '"top"',
            "border-width": "1",
            "border-color": '"border-subtle"',
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"none"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-border-location": '"none"',
            "button-group-rounding": '"none"',
        },
        "layout": L_SWISS,
        "hypr": {
            "gaps_in": 6,
            "gaps_out": "{ top = 10, right = 10, bottom = 8, left = 10 }",
            "rounding": 2,
            "border_size": 1,
            "border_angle": 0,
            "inactive_opacity": 0.98,
            "blur_enabled": False,
            "blur_size": 2,
            "blur_passes": 1,
            "blur_xray": False,
        },
    },
    # 15. Retro-Terminal Synth (Mainframe Monospace • Blocos Retro 0px)
    "15": {
        "bar": {
            "location": '"top"',
            "scale": "0.94",
            "inset-edge": "0.25",
            "inset-ends": "0.35",
            "padding": "0.25",
            "padding-ends": "0.5",
            "module-gap": "0.5",
            "bg": '"bg-surface"',
            "background-opacity": "98",
            "rounding": '"none"',
            "border-location": '"all"',
            "border-width": "2",
            "border-color": '"border-accent"',
            "shadow": '"none"',
            "button-variant": '"block-prefix"',
            "button-rounding": '"none"',
            "button-border-location": '"all"',
            "button-border-width": "1",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-rounding": '"none"',
        },
        "layout": L_RETRO,
        "hypr": {
            "gaps_in": 2,
            "gaps_out": "{ top = 6, right = 6, bottom = 6, left = 6 }",
            "rounding": 0,
            "border_size": 2,
            "border_angle": 0,
            "inactive_opacity": 0.97,
            "blur_enabled": False,
            "blur_size": 2,
            "blur_passes": 1,
            "blur_xray": False,
        },
    },
    # 16. Floating Archipelago (Trio de Ilhas Flutuantes • Gaps Amplos)
    "16": {
        "bar": {
            "location": '"top"',
            "scale": "0.94",
            "inset-edge": "0.38",
            "inset-ends": "0.5",
            "padding": "0.15",
            "padding-ends": "0.3",
            "module-gap": "0.5",
            "bg": '"transparent"',
            "background-opacity": "0",
            "rounding": '"none"',
            "border-location": '"none"',
            "border-width": "0",
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"full"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-background": '"bg-surface"',
            "button-group-opacity": "94",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-border-color": '"border-accent"',
            "button-group-rounding": '"full"',
            "button-group-padding": "0.22",
            "button-group-module-gap": "0.35",
            "button-icon-size": "1.0",
            "button-icon-padding": "0.6",
            "button-label-size": "0.95",
            "button-label-padding": "0.8",
        },
        "layout": L_ARCHIPELAGO,
        "modules": M_ARCHIPELAGO,
        "hypr": {
            "gaps_in": 8,
            "gaps_out": "{ top = 14, right = 14, bottom = 14, left = 14 }",
            "rounding": 16,
            "border_size": 2,
            "border_angle": 45,
            "inactive_opacity": 0.90,
            "blur_enabled": True,
            "blur_size": 5,
            "blur_passes": 2,
            "blur_xray": False,
        },
    },
    # 17. Tactical Cyber-Blocks (4 Ilhas Quadradas • 0px Sharp)
    "17": {
        "bar": {
            "location": '"top"',
            "scale": "0.94",
            "inset-edge": "0.3",
            "inset-ends": "0.4",
            "padding": "0.15",
            "padding-ends": "0.3",
            "module-gap": "0.45",
            "bg": '"transparent"',
            "background-opacity": "0",
            "rounding": '"none"',
            "border-location": '"none"',
            "border-width": "0",
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"none"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-background": '"bg-surface"',
            "button-group-opacity": "98",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-border-color": '"border-accent"',
            "button-group-rounding": '"none"',
            "button-group-padding": "0.18",
            "button-group-module-gap": "0.3",
            "button-icon-size": "1.0",
            "button-icon-padding": "0.5",
            "button-label-size": "0.95",
            "button-label-padding": "0.7",
        },
        "layout": L_TACTICAL_BLOCKS,
        "modules": M_TACTICAL_BLOCKS,
        "hypr": {
            "gaps_in": 3,
            "gaps_out": "{ top = 8, right = 8, bottom = 8, left = 8 }",
            "rounding": 0,
            "border_size": 2,
            "border_angle": 0,
            "inactive_opacity": 0.95,
            "blur_enabled": True,
            "blur_size": 2,
            "blur_passes": 1,
            "blur_xray": False,
        },
    },
    # 18. Cockpit Split Dual-Surface (Bloco 1 & 2 no Topo • Bloco 3 & 4 na Base)
    "18": {
        "bar": {
            "location": '"top"',
            "scale": "0.94",
            "inset-edge": "0.22",
            "inset-ends": "0.35",
            "padding": "0.12",
            "padding-ends": "0.25",
            "module-gap": "0.4",
            "bg": '"transparent"',
            "background-opacity": "0",
            "rounding": '"none"',
            "border-location": '"none"',
            "border-width": "0",
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"none"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-background": '"bg-surface"',
            "button-group-opacity": "98",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-border-color": '"border-accent"',
            "button-group-rounding": '"none"',
            "button-group-padding": "0.15",
            "button-group-module-gap": "0.25",
            "button-icon-size": "0.95",
            "button-icon-padding": "0.45",
            "button-label-size": "0.9",
            "button-label-padding": "0.6",
        },
        "layout": L_COCKPIT_TOP,
        "modules": M_TACTICAL_BLOCKS,
        "hypr": {
            "gaps_in": 3,
            "gaps_out": "{ top = 6, right = 6, bottom = 6, left = 6 }",
            "rounding": 0,
            "border_size": 3,
            "border_angle": 45,
            "inactive_opacity": 0.95,
            "blur_enabled": True,
            "blur_size": 3,
            "blur_passes": 1,
            "blur_xray": False,
        },
    },
}

BAR_DEFAULTS = {
    "button-opacity": "100",
    "button-bg-opacity": "90",
    "button-icon-size": "1.0",
    "button-icon-padding": "0.55",
    "button-label-size": "0.95",
    "button-label-padding": "0.75",
    "button-group-padding": "0.2",
    "button-group-module-gap": "0.3",
    "button-group-background": '"bg-surface"',
    "button-group-opacity": "94",
    "button-group-border-width": "1",
    "button-group-border-color": '"border-subtle"',
    "dropdown-opacity": "96",
    "dropdown-shadow": "true",
}

p = presets.get(preset_id, presets["2"])
p_bar = {**BAR_DEFAULTS, **p["bar"]}
p_layout = p["layout"]
p_hypr = p["hypr"]

lines = cfg_text.splitlines()
in_bar = False
found_keys = set()
new_lines = []

for line in lines:
    if line.strip() == "[bar]":
        in_bar = True
        new_lines.append(line)
        continue
    if in_bar and (line.strip().startswith("[") or line.strip().startswith("[[")):
        for k, v in p_bar.items():
            if k not in found_keys:
                new_lines.append(f"{k} = {v}")
        in_bar = False
    if in_bar:
        matched = False
        for k, v in p_bar.items():
            if line.strip().startswith(f"{k} ") or line.strip().startswith(f"{k}="):
                new_lines.append(f"{k} = {v}")
                found_keys.add(k)
                matched = True
                break
        if not matched:
            new_lines.append(line)
    else:
        new_lines.append(line)

new_cfg = "\n".join(new_lines)

# Replace the [[bar.layout]] block
pattern = r"(?s)\[\[bar\.layout\]\].*?(?=\n\[styling\])"
new_cfg = re.sub(pattern, p_layout.strip(), new_cfg)

# Update per-preset module overrides (e.g. icon-only for vertical blade)
p_modules = p.get("modules", M_STANDARD)
for mod_name, mod_kv in p_modules.items():
    new_cfg = update_module_table(new_cfg, mod_name, mod_kv)

# Ensure dashboard module invokes adaptive native Rust menu on left-click & keeps Wayle dropdown on right-click
new_cfg = update_module_table(new_cfg, "dashboard", {
    "left-click": "\"bash -c '$HOME/dotfiles/scripts/soberano-dashboard-rs'\"",
    "right-click": '"dropdown:dashboard"',
})

# Sync Wayle internal dropdown/popover corner rounding with theme geometry
# Never set "full" on dropdown/popover styling (9999px clips tall menus in GTK4)
rnd = p_hypr["rounding"]
if rnd == 0:
    st_rnd = '"none"'
elif rnd <= 4:
    st_rnd = '"sm"'
elif rnd <= 10:
    st_rnd = '"md"'
else:
    st_rnd = '"lg"'
new_cfg = update_toml_table(new_cfg, "styling", {"rounding": st_rnd})

with open(cfg_path, "w") as f:
    f.write(new_cfg + "\n")

# Dynamic Hyprland Gaps, Rounding & Glass/Blur sync
b_enabled = p_hypr.get('blur_enabled', True)
b_size = p_hypr.get('blur_size', 4)
b_passes = p_hypr.get('blur_passes', 2)
b_xray = p_hypr.get('blur_xray', False)
b_angle = p_hypr.get('border_angle', 45)
in_op = p_hypr.get('inactive_opacity', 0.92)

gaps_lua_path = os.path.join(sys.argv[3], "config/hypr/config/gaps_dynamic.lua")
gaps_content = f"""-- Dynamic Hyprland Visuals (Auto-adapted to Wayle Preset {preset_id})
DYNAMIC_GAPS_IN = {p_hypr['gaps_in']}
DYNAMIC_GAPS_OUT = {p_hypr['gaps_out']}
DYNAMIC_ROUNDING = {p_hypr['rounding']}
DYNAMIC_BORDER_SIZE = {p_hypr['border_size']}
DYNAMIC_BORDER_ANGLE = {b_angle}
DYNAMIC_INACTIVE_OPACITY = {in_op}
DYNAMIC_BLUR_ENABLED = {'true' if b_enabled else 'false'}
DYNAMIC_BLUR_SIZE = {b_size}
DYNAMIC_BLUR_PASSES = {b_passes}
DYNAMIC_BLUR_XRAY = {'true' if b_xray else 'false'}
"""
with open(gaps_lua_path, "w") as f:
    f.write(gaps_content)

# Live apply to Hyprland compositor
gin = p_hypr['gaps_in']
gout = p_hypr['gaps_out']
bsz = p_hypr['border_size']
rnd = p_hypr['rounding']
eval_str = (
    f"hl.config({{ general = {{ gaps_in = {gin}, gaps_out = {gout}, border_size = {bsz} }}, "
    f"decoration = {{ rounding = {rnd}, inactive_opacity = {in_op}, "
    f"blur = {{ enabled = {'true' if b_enabled else 'false'}, size = {b_size}, passes = {b_passes}, xray = {'true' if b_xray else 'false'} }} }} }})"
)
subprocess.run(["hyprctl", "eval", eval_str], capture_output=True)
PY

# Manage secondary bottom cockpit bar (Preset 18)
systemctl --user stop soberano-cockpit-bar 2>/dev/null || true
systemctl --user reset-failed soberano-cockpit-bar 2>/dev/null || true
pkill -x soberano-cockpit-bar-rs 2>/dev/null || true

if [[ "$id" == "18" ]] && [ -n "${WAYLAND_DISPLAY:-}" ]; then
    systemd-run --user --unit=soberano-cockpit-bar "$HOME/.local/bin/soberano-cockpit-bar-rs" >/dev/null 2>&1 || true
fi

# Instant reload of Wayle service when active or inside an active Wayland session
if systemctl --user is-active --quiet wayle.service 2>/dev/null || [ -n "${WAYLAND_DISPLAY:-}" ]; then
    systemctl --user restart wayle.service >/dev/null 2>&1 || true
fi

notify-send -u low -a "Soberano" "󰕮 Wayle & Hyprland" "Layout ${clean} sincronizado" 2>/dev/null || true
