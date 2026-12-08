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
    "19  — Drafting Title-Block (Régua Cairo + Carimbo CAD • Gaps 10px • Wireframe)"
    "20  — Portal C-137 Lab Capsules (Cápsulas Multiverso C1..C9 + Portal Gun HUD)"
    "21  — Occult Sanctum Arch (Ilhas Góticas + Cuneiforme Sumério 𒁹..𒐝)"
    "22  — Chronos Astrolabe Base (Observatório Inferior + Romanos I..IX + Meridiano)"
    "23  — Radar Sonar Scope (Topo Abissal Tático + Azimute 01°..09° + Osciloscópio)"
    "24  — Origami Paper Rail (Trilho Vertical Esquerdo + Fita Dobrada Direita ①..⑨)"
    "25  — Synthwave Tape Deck (Deck Hi-Fi Inferior + VU Analógico Vivo + A1..A9)"
    "26  — Biolum Reef Membrane (Bolhas Orgânicas Topo + Filamentos Abissais α..ι)"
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
    chosen=$(printf '%s\n' "${options[@]}" | fuzzel --dmenu -p "󰕮 Wayle & Hyprland Layout ❯ " -w 90 -l 26 || true)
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
center = [{ name = "dock-capsule", modules = ["dashboard", "hyprland-workspaces", "volume", "network", "clock", "notifications"] }, "systray"]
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
left = ["dashboard", "hyprland-workspaces", "window-title"]
center = [{ name = "aurora-stage", modules = ["media", "cava"] }]
right = ["volume", "network", "custom-updates", "systray", "clock", "notifications"]"""

L_CYBER = """[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "hyprland-workspaces", { module = "window-title", class = "bp-title" }]
center = [{ module = "custom-cyber", class = "cyber-tag" }, "clock"]
right = [
    { name = "hardware", modules = ["cpu", "ram", "netstat"] },
    "volume",
    "network",
    "custom-updates",
    "systray",
    "notifications"
]"""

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
center = [{ name = "notch-capsule", modules = ["dashboard", "hyprland-workspaces", "clock", "media", "volume", "notifications"] }, "systray"]
right = []"""

L_SWISS = """[[bar.layout]]
monitor = "*"
show = true
left = [{ module = "dashboard", class = "swiss-mark" }, "hyprland-workspaces", "window-title"]
center = []
right = ["cpu", "ram", "weather", "volume", "custom-updates", "systray", "clock", "notifications"]"""

L_RETRO = """[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "hyprland-workspaces", "window-title"]
center = [{ module = "custom-retro", class = "retro-tty" }, "cava"]
right = [{ name = "sys", modules = ["cpu", "ram"] }, "volume", "network", "custom-updates", "systray", "clock", "notifications"]"""

L_ARCHIPELAGO = """[[bar.layout]]
monitor = "*"
show = true
left = [{ name = "nav-island", modules = ["dashboard", "hyprland-workspaces"] }]
center = [{ name = "focus-island", modules = ["clock"] }]
right = ["systray", { name = "status-island", modules = ["volume", "network", "notifications"] }]"""

L_TACTICAL_BLOCKS = """[[bar.layout]]
monitor = "*"
show = true
left = [
    { name = "block-ws", modules = ["dashboard", "hyprland-workspaces"] },
    { name = "block-apps", modules = ["window-title"] },
    "systray"
]
center = [
    { name = "block-clock", modules = ["clock"] }
]
right = [
    { name = "block-status", modules = ["volume", { module = "custom-eclipse", class = "eclipse-core" }, "network", "custom-updates", "notifications"] }
]"""

L_COCKPIT_TOP = """[[bar.layout]]
monitor = "*"
show = true
left = [
    { name = "block-ws", modules = ["dashboard", "hyprland-workspaces"] }
]
center = []
right = [
    "systray",
    { name = "block-apps", modules = ["window-title"] }
]"""

L_TITLE_BLOCK = """[[bar.layout]]
monitor = "*"
show = true
left = [
    { name = "bp-index", modules = [{ module = "dashboard", class = "bp-compass" }, "hyprland-workspaces"] },
    { name = "bp-viewport", modules = [{ module = "custom-cadgeo", class = "bp-cadgeo" }, { module = "window-title", class = "bp-title" }] }
]
center = [
    { name = "bp-scope", modules = ["cava"] }
]
right = [
    "systray",
    { name = "bp-carimbo", modules = ["cpu", "ram", "netstat", "volume", "network", "custom-updates"] },
    { name = "bp-stamp", modules = [{ module = "clock", class = "bp-clock" }, "notifications"] }
]"""

L_PORTAL = """[[bar.layout]]
monitor = "*"
show = true
left = [
    { name = "portal-gun-rig", modules = [{ module = "dashboard", class = "portal-emblem" }, "hyprland-workspaces", { module = "custom-portal", class = "portal-probe" }, "cava"] },
    "window-title"
]
center = []
right = [
    "systray",
    { name = "portal-telemetry", modules = ["cpu", "ram", "volume", "clock", "notifications"] }
]"""

L_BAPHOMET = """[[bar.layout]]
monitor = "*"
show = true
left = [
    { name = "sanctum-chapters", modules = ["hyprland-workspaces"] },
    "window-title"
]
center = [
    { name = "sanctum-seal", modules = [{ module = "dashboard", class = "baphomet-emblem" }, { module = "custom-baphomet", class = "baphomet-sigil" }, "clock"] }
]
right = [
    "systray",
    { name = "sanctum-athanor", modules = ["cpu", "ram", "volume", "network", "custom-updates", "notifications"] }
]"""

L_CHRONOS = """[[bar.layout]]
monitor = "*"
show = true
left = [
    { name = "chronos-orbits", modules = [{ module = "dashboard", class = "chronos-emblem" }, "hyprland-workspaces"] },
    "window-title"
]
center = [
    { name = "chronos-meridian", modules = [{ module = "custom-chronos", class = "chronos-dial" }, "clock"] }
]
right = [
    "systray",
    { name = "chronos-telemetry", modules = ["cpu", "ram", "volume", "network", "custom-updates", "notifications"] }
]"""

L_SONAR = """[[bar.layout]]
monitor = "*"
show = true
left = [
    { name = "sonar-sectors", modules = ["dashboard", "hyprland-workspaces"] },
    "window-title"
]
center = [
    { name = "sonar-azimuth", modules = [{ module = "custom-sonar", class = "sonar-scope" }, "clock"] }
]
right = [
    "systray",
    { name = "sonar-rig", modules = ["cpu", "ram", "netstat", "volume", "network", "notifications"] }
]"""

L_ORIGAMI = """[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "hyprland-workspaces"]
center = ["clock"]
right = ["systray", "volume", "network", "custom-updates", "notifications"]"""

L_TAPE = """[[bar.layout]]
monitor = "*"
show = true
left = [
    { name = "tape-tracks", modules = ["dashboard", "hyprland-workspaces"] },
    "window-title"
]
center = [
    { name = "tape-deck", modules = [{ module = "custom-tape", class = "tape-transport" }, "cava", "media"] }
]
right = [
    "systray",
    { name = "tape-rack", modules = ["volume", "cpu", "ram", "clock", "notifications"] }
]"""

L_BIOLUM = """[[bar.layout]]
monitor = "*"
show = true
left = [
    { name = "biolum-nodes", modules = ["dashboard", "hyprland-workspaces"] },
    "window-title"
]
center = [
    { name = "biolum-core", modules = [{ module = "custom-biolum", class = "biolum-pulse" }, "clock"] }
]
right = [
    "systray",
    { name = "biolum-veil", modules = ["volume", "network", "custom-updates", "notifications"] }
]"""

WS_KANJI = '{ 1 = { label = "一" }, 2 = { label = "二" }, 3 = { label = "三" }, 4 = { label = "四" }, 5 = { label = "五" }, 6 = { label = "六" }, 7 = { label = "七" }, 8 = { label = "八" }, 9 = { label = "九" } }'
WS_ZERO_PAD = '{ 1 = { label = "01" }, 2 = { label = "02" }, 3 = { label = "03" }, 4 = { label = "04" }, 5 = { label = "05" }, 6 = { label = "06" }, 7 = { label = "07" }, 8 = { label = "08" }, 9 = { label = "09" } }'
WS_C137 = '{ 1 = { label = "C1" }, 2 = { label = "C2" }, 3 = { label = "C3" }, 4 = { label = "C4" }, 5 = { label = "C5" }, 6 = { label = "C6" }, 7 = { label = "C7" }, 8 = { label = "C8" }, 9 = { label = "C9" } }'
WS_CUNEIFORM = '{ 1 = { label = "𒁹" }, 2 = { label = "𒐖" }, 3 = { label = "𒐗" }, 4 = { label = "𒐘" }, 5 = { label = "𒐙" }, 6 = { label = "𒐚" }, 7 = { label = "𒐛" }, 8 = { label = "𒐜" }, 9 = { label = "𒐝" } }'
WS_ROMAN = '{ 1 = { label = "I" }, 2 = { label = "II" }, 3 = { label = "III" }, 4 = { label = "IV" }, 5 = { label = "V" }, 6 = { label = "VI" }, 7 = { label = "VII" }, 8 = { label = "VIII" }, 9 = { label = "IX" } }'
WS_AZIMUTH = '{ 1 = { label = "01°" }, 2 = { label = "02°" }, 3 = { label = "03°" }, 4 = { label = "04°" }, 5 = { label = "05°" }, 6 = { label = "06°" }, 7 = { label = "07°" }, 8 = { label = "08°" }, 9 = { label = "09°" } }'
WS_ORIGAMI = '{ 1 = { label = "①" }, 2 = { label = "②" }, 3 = { label = "③" }, 4 = { label = "④" }, 5 = { label = "⑤" }, 6 = { label = "⑥" }, 7 = { label = "⑦" }, 8 = { label = "⑧" }, 9 = { label = "⑨" } }'
WS_TAPE = '{ 1 = { label = "A1" }, 2 = { label = "A2" }, 3 = { label = "A3" }, 4 = { label = "A4" }, 5 = { label = "A5" }, 6 = { label = "A6" }, 7 = { label = "A7" }, 8 = { label = "A8" }, 9 = { label = "A9" } }'
WS_GREEK = '{ 1 = { label = "α" }, 2 = { label = "β" }, 3 = { label = "γ" }, 4 = { label = "δ" }, 5 = { label = "ε" }, 6 = { label = "ζ" }, 7 = { label = "η" }, 8 = { label = "θ" }, 9 = { label = "ι" } }'

M_STANDARD = {
    "hyprland-workspaces": {"app-icons-show": "true", "active-indicator": '"background"', "workspace-map": "{}"},
    "clock": {"format": '"%H:%M  •  %a %d %b"', "icon-show": "true", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "cava": {"bars": "12", "style": '"bars"', "bar-width": "3", "bar-gap": "2"},
    "volume": {"label-show": "true"},
    "network": {"label-show": "true"},
    "notifications": {"label-show": "true"},
}

M_SLIM_VERTICAL = {
    "hyprland-workspaces": {"app-icons-show": "false", "active-indicator": '"underline"', "workspace-map": WS_KANJI},
    "clock": {"format": '"%H:%M"', "icon-show": "false", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "volume": {"label-show": "false"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "false"},
}

M_ARCHIPELAGO = {
    "hyprland-workspaces": {"app-icons-show": "false", "active-indicator": '"background"', "workspace-map": "{}"},
    "clock": {"format": '"%H:%M  •  %a %d"', "icon-show": "true", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "volume": {"label-show": "true"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "true"},
}

M_TACTICAL_BLOCKS = {
    "hyprland-workspaces": {"app-icons-show": "true", "active-indicator": '"underline"', "workspace-map": "{}"},
    "clock": {"format": '"%H:%M:%S  •  %d/%m"', "icon-show": "true", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "volume": {"label-show": "true"},
    "network": {"label-show": "true"},
    "notifications": {"label-show": "true"},
}

M_DOCK = {
    "hyprland-workspaces": {"app-icons-show": "true", "active-indicator": '"background"', "workspace-map": "{}"},
    "clock": {"format": '"%H:%M"', "icon-show": "false", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "volume": {"label-show": "false"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "false"},
}

M_CYBER = {
    "hyprland-workspaces": {"app-icons-show": "true", "active-indicator": '"underline"', "workspace-map": WS_ZERO_PAD},
    "clock": {"format": '"%H:%M:%S  //  %d.%m"', "icon-show": "true", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "volume": {"label-show": "true"},
    "network": {"label-show": "true"},
    "notifications": {"label-show": "true"},
}

M_AURORA = {
    "hyprland-workspaces": {"app-icons-show": "false", "active-indicator": '"underline"', "workspace-map": "{}"},
    "clock": {"format": '"%H:%M  •  %a %d"', "icon-show": "true", "label-show": "true"},
    "media": {"icon-type": '"spinning-disc"'},
    "cava": {"bars": "22", "style": '"bars"', "bar-width": "3", "bar-gap": "2"},
    "volume": {"label-show": "true"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "true"},
}

M_SWISS = {
    "hyprland-workspaces": {"app-icons-show": "false", "active-indicator": '"background"', "workspace-map": WS_ZERO_PAD},
    "clock": {"format": '"%H:%M:%S · %a %d.%m"', "icon-show": "true", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "volume": {"label-show": "true"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "true"},
}

M_RETRO = {
    "hyprland-workspaces": {"app-icons-show": "false", "active-indicator": '"background"', "workspace-map": WS_ZERO_PAD},
    "clock": {"format": '"%H:%M:%S :: %Y-%m-%d"', "icon-show": "true", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "cava": {"bars": "14", "style": '"peaks"', "bar-width": "3", "bar-gap": "2"},
    "volume": {"label-show": "true"},
    "network": {"label-show": "true"},
    "notifications": {"label-show": "true"},
}

M_TITLE_BLOCK = {
    "hyprland-workspaces": {"app-icons-show": "false", "active-indicator": '"underline"', "workspace-map": "{}"},
    "clock": {"format": '"%H:%M:%S · %d.%m"', "icon-show": "true", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "cava": {"bars": "16", "style": '"bars"', "bar-width": "2", "bar-gap": "2"},
    "volume": {"label-show": "true"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "true"},
}

M_PORTAL = {
    "hyprland-workspaces": {"app-icons-show": "false", "active-indicator": '"background"', "workspace-map": WS_C137},
    "clock": {"format": '"%H:%M · C-137"', "icon-show": "true", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "cava": {"bars": "10", "style": '"bars"', "bar-width": "3", "bar-gap": "2"},
    "volume": {"label-show": "true"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "true"},
}

M_BAPHOMET = {
    "hyprland-workspaces": {"app-icons-show": "false", "active-indicator": '"background"', "workspace-map": WS_CUNEIFORM},
    "clock": {"format": '"%H:%M  ·  SOLVE ET COAGULA"', "icon-show": "true", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "cava": {"bars": "12", "style": '"bars"', "bar-width": "2", "bar-gap": "2"},
    "volume": {"label-show": "true"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "true"},
}

M_CHRONOS = {
    "hyprland-workspaces": {"app-icons-show": "false", "active-indicator": '"background"', "workspace-map": WS_ROMAN},
    "clock": {"format": '"%H:%M:%S · %d.%m"', "icon-show": "true", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "volume": {"label-show": "true"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "true"},
}

M_SONAR = {
    "hyprland-workspaces": {"app-icons-show": "false", "active-indicator": '"underline"', "workspace-map": WS_AZIMUTH},
    "clock": {"format": '"%H:%M:%S UTC"', "icon-show": "true", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "volume": {"label-show": "true"},
    "network": {"label-show": "true"},
    "notifications": {"label-show": "true"},
}

M_ORIGAMI = {
    "hyprland-workspaces": {"app-icons-show": "false", "active-indicator": '"underline"', "workspace-map": WS_ORIGAMI},
    "clock": {"format": '"%H:%M"', "icon-show": "false", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "volume": {"label-show": "false"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "false"},
}

M_TAPE = {
    "hyprland-workspaces": {"app-icons-show": "false", "active-indicator": '"underline"', "workspace-map": WS_TAPE},
    "clock": {"format": '"%H:%M · %a"', "icon-show": "true", "label-show": "true"},
    "media": {"icon-type": '"spinning-disc"'},
    "cava": {"bars": "16", "style": '"bars"', "bar-width": "3", "bar-gap": "2"},
    "volume": {"label-show": "true"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "true"},
}

M_BIOLUM = {
    "hyprland-workspaces": {"app-icons-show": "false", "active-indicator": '"background"', "workspace-map": WS_GREEK},
    "clock": {"format": '"%H:%M  •  %a %d"', "icon-show": "true", "label-show": "true"},
    "media": {"icon-type": '"application-mapped"'},
    "volume": {"label-show": "true"},
    "network": {"label-show": "false"},
    "notifications": {"label-show": "true"},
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
            "button-variant": '"basic"',
            "button-rounding": '"none"',
            "button-border-location": '"all"',
            "button-border-width": "1",
            "button-group-border-location": '"none"',
            "button-group-rounding": '"none"',
        },
        "layout": L_CYBER,
        "modules": M_CYBER,
        "hypr": {
            "gaps_in": 3,
            "gaps_out": "{ top = 8, right = 12, bottom = 10, left = 12 }",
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
        "modules": M_AURORA,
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
            "scale": "0.88",
            "inset-edge": "0.38",
            "inset-ends": "0.45",
            "padding": "0.24",
            "padding-ends": "0.35",
            "module-gap": "0.28",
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
        "modules": M_SWISS,
        "hypr": {
            "gaps_in": 6,
            "gaps_out": "{ top = 12, right = 14, bottom = 10, left = 14 }",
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
            "button-variant": '"basic"',
            "button-rounding": '"none"',
            "button-border-location": '"all"',
            "button-border-width": "1",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-rounding": '"none"',
        },
        "layout": L_RETRO,
        "modules": M_RETRO,
        "hypr": {
            "gaps_in": 3,
            "gaps_out": "{ top = 8, right = 10, bottom = 10, left = 10 }",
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
    # 19. Drafting Title-Block (Régua Cairo no Topo + Carimbo Técnico CAD Wireframe na Base)
    "19": {
        "bar": {
            "location": '"bottom"',
            "scale": "0.90",
            "inset-edge": "0.80",
            "inset-ends": "1.15",
            "padding": "0.22",
            "padding-ends": "0.28",
            "module-gap": "0.45",
            "bg": '"bg-surface"',
            "background-opacity": "64",
            "rounding": '"none"',
            "border-location": '"all"',
            "border-width": "1",
            "border-color": '"border-accent"',
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"none"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-bg-opacity": "0",
            "button-group-background": '"transparent"',
            "button-group-opacity": "0",
            "button-group-border-location": '"none"',
            "button-group-border-width": "0",
            "button-group-border-color": '"border-subtle"',
            "button-group-rounding": '"none"',
            "button-group-padding": "0.0",
            "button-group-module-gap": "0.0",
            "button-icon-size": "0.95",
            "button-icon-padding": "0.35",
            "button-label-size": "0.88",
            "button-label-padding": "0.38",
        },
        "layout": L_TITLE_BLOCK,
        "modules": M_TITLE_BLOCK,
        "hypr": {
            "gaps_in": 4,
            "gaps_out": "{ top = 10, right = 18, bottom = 10, left = 18 }",
            "rounding": 0,
            "border_size": 1,
            "border_angle": 0,
            "inactive_opacity": 0.96,
            "blur_enabled": True,
            "blur_size": 5,
            "blur_passes": 2,
            "blur_xray": False,
        },
    },
    # 20. Portal C-137 Asymmetric Garage Rig (Bancada assimétrica à esquerda + Telemetria flutuante à direita)
    "20": {
        "bar": {
            "location": '"top"',
            "scale": "0.94",
            "inset-edge": "0.38",
            "inset-ends": "0.52",
            "padding": "0.14",
            "padding-ends": "0.24",
            "module-gap": "0.55",
            "bg": '"transparent"',
            "background-opacity": "0",
            "rounding": '"none"',
            "border-location": '"none"',
            "border-width": "0",
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"lg"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-background": '"bg-surface"',
            "button-group-opacity": "93",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-border-color": '"border-accent"',
            "button-group-rounding": '"lg"',
            "button-group-padding": "0.22",
            "button-group-module-gap": "0.32",
            "button-icon-size": "0.96",
            "button-icon-padding": "0.46",
            "button-label-size": "0.90",
            "button-label-padding": "0.52",
        },
        "layout": L_PORTAL,
        "modules": M_PORTAL,
        "hypr": {
            "gaps_in": 6,
            "gaps_out": "{ top = 12, right = 12, bottom = 10, left = 12 }",
            "rounding": 12,
            "border_size": 2,
            "border_angle": 135,
            "inactive_opacity": 0.93,
            "blur_enabled": True,
            "blur_size": 6,
            "blur_passes": 2,
            "blur_xray": False,
        },
    },
    # 21. Occult Sanctum Arch (Ilhas Góticas Flutuantes em Obsidiana & Ouro + Selos Cuneiformes)
    "21": {
        "bar": {
            "location": '"top"',
            "scale": "0.94",
            "inset-edge": "0.45",
            "inset-ends": "1.2",
            "padding": "0.14",
            "padding-ends": "0.25",
            "module-gap": "0.55",
            "bg": '"transparent"',
            "background-opacity": "0",
            "rounding": '"lg"',
            "border-location": '"none"',
            "border-width": "0",
            "border-color": '"border-accent"',
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"lg"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-background": '"bg-surface"',
            "button-group-opacity": "94",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-border-color": '"border-accent"',
            "button-group-rounding": '"lg"',
            "button-group-padding": "0.24",
            "button-group-module-gap": "0.30",
            "button-icon-size": "0.95",
            "button-icon-padding": "0.44",
            "button-label-size": "0.88",
            "button-label-padding": "0.50",
        },
        "layout": L_BAPHOMET,
        "modules": M_BAPHOMET,
        "hypr": {
            "gaps_in": 5,
            "gaps_out": "{ top = 12, right = 14, bottom = 10, left = 14 }",
            "rounding": 8,
            "border_size": 2,
            "border_angle": 90,
            "inactive_opacity": 0.94,
            "blur_enabled": True,
            "blur_size": 5,
            "blur_passes": 2,
            "blur_xray": False,
        },
    },
    # 22. Chronos Astrolabe Observatory (Barra Inferior Flutuante + Romanos I..IX + Meridiano Topo)
    "22": {
        "bar": {
            "location": '"bottom"',
            "scale": "0.94",
            "inset-edge": "0.45",
            "inset-ends": "1.2",
            "padding": "0.14",
            "padding-ends": "0.24",
            "module-gap": "0.55",
            "bg": '"transparent"',
            "background-opacity": "0",
            "rounding": '"lg"',
            "border-location": '"none"',
            "border-width": "0",
            "border-color": '"border-accent"',
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"lg"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-background": '"bg-surface"',
            "button-group-opacity": "94",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-border-color": '"border-accent"',
            "button-group-rounding": '"lg"',
            "button-group-padding": "0.24",
            "button-group-module-gap": "0.30",
            "button-icon-size": "0.95",
            "button-icon-padding": "0.44",
            "button-label-size": "0.88",
            "button-label-padding": "0.50",
        },
        "layout": L_CHRONOS,
        "modules": M_CHRONOS,
        "hypr": {
            "gaps_in": 5,
            "gaps_out": "{ top = 10, right = 14, bottom = 12, left = 14 }",
            "rounding": 10,
            "border_size": 2,
            "border_angle": 45,
            "inactive_opacity": 0.94,
            "blur_enabled": True,
            "blur_size": 5,
            "blur_passes": 2,
            "blur_xray": False,
        },
    },
    # 23. Radar Sonar Tactical Scope (Barra Topo Tática + Azimute 01°..09° + Osciloscópio Base)
    "23": {
        "bar": {
            "location": '"top"',
            "scale": "0.94",
            "inset-edge": "0.0",
            "inset-ends": "0.0",
            "padding": "0.20",
            "padding-ends": "0.42",
            "module-gap": "0.42",
            "bg": '"bg-surface"',
            "background-opacity": "95",
            "rounding": '"none"',
            "border-location": '"bottom"',
            "border-width": "2",
            "border-color": '"border-accent"',
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"sm"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-background": '"bg-surface"',
            "button-group-opacity": "88",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-border-color": '"border-accent"',
            "button-group-rounding": '"sm"',
            "button-group-padding": "0.18",
            "button-group-module-gap": "0.28",
            "button-icon-size": "0.95",
            "button-icon-padding": "0.40",
            "button-label-size": "0.88",
            "button-label-padding": "0.46",
        },
        "layout": L_SONAR,
        "modules": M_SONAR,
        "hypr": {
            "gaps_in": 4,
            "gaps_out": "{ top = 8, right = 10, bottom = 10, left = 10 }",
            "rounding": 2,
            "border_size": 2,
            "border_angle": 0,
            "inactive_opacity": 0.92,
            "blur_enabled": True,
            "blur_size": 4,
            "blur_passes": 2,
            "blur_xray": False,
        },
    },
    # 24. Origami Paper Vertical Folded Rail (Trilho Vertical Esquerdo + Fita Dobrada Direita)
    "24": {
        "bar": {
            "location": '"left"',
            "scale": "0.80",
            "inset-edge": "0.2",
            "inset-ends": "0.45",
            "padding": "0.14",
            "padding-ends": "0.35",
            "module-gap": "0.26",
            "bg": '"bg-surface"',
            "background-opacity": "94",
            "rounding": '"none"',
            "border-location": '"all"',
            "border-width": "1",
            "border-color": '"border-accent"',
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"none"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-border-location": '"none"',
            "button-group-rounding": '"none"',
            "button-icon-size": "1.05",
            "button-icon-padding": "0.40",
            "button-label-size": "0.76",
        },
        "layout": L_ORIGAMI,
        "modules": M_ORIGAMI,
        "hypr": {
            "gaps_in": 6,
            "gaps_out": "{ top = 12, right = 10, bottom = 12, left = 10 }",
            "rounding": 0,
            "border_size": 2,
            "border_angle": 135,
            "inactive_opacity": 0.95,
            "blur_enabled": False,
            "blur_size": 3,
            "blur_passes": 1,
            "blur_xray": False,
        },
    },
    # 25. Synthwave Tape Mastering Deck (Barra Inferior Hi-Fi + VU-Meters Analógicos Topo)
    "25": {
        "bar": {
            "location": '"bottom"',
            "scale": "0.94",
            "inset-edge": "0.42",
            "inset-ends": "1.0",
            "padding": "0.14",
            "padding-ends": "0.22",
            "module-gap": "0.52",
            "bg": '"transparent"',
            "background-opacity": "0",
            "rounding": '"sm"',
            "border-location": '"none"',
            "border-width": "0",
            "border-color": '"border-accent"',
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"sm"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-background": '"bg-surface"',
            "button-group-opacity": "95",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-border-color": '"border-accent"',
            "button-group-rounding": '"sm"',
            "button-group-padding": "0.22",
            "button-group-module-gap": "0.30",
            "button-icon-size": "0.95",
            "button-icon-padding": "0.42",
            "button-label-size": "0.88",
            "button-label-padding": "0.48",
        },
        "layout": L_TAPE,
        "modules": M_TAPE,
        "hypr": {
            "gaps_in": 5,
            "gaps_out": "{ top = 10, right = 12, bottom = 12, left = 12 }",
            "rounding": 6,
            "border_size": 2,
            "border_angle": 90,
            "inactive_opacity": 0.92,
            "blur_enabled": True,
            "blur_size": 6,
            "blur_passes": 2,
            "blur_xray": False,
        },
    },
    # 26. Biolum Reef Membrane (Bolhas Orgânicas Flutuantes Topo + Filamentos Biolum Base)
    "26": {
        "bar": {
            "location": '"top"',
            "scale": "0.94",
            "inset-edge": "0.46",
            "inset-ends": "1.3",
            "padding": "0.14",
            "padding-ends": "0.26",
            "module-gap": "0.58",
            "bg": '"transparent"',
            "background-opacity": "0",
            "rounding": '"full"',
            "border-location": '"none"',
            "border-width": "0",
            "border-color": '"border-accent"',
            "shadow": '"none"',
            "button-variant": '"basic"',
            "button-rounding": '"full"',
            "button-border-location": '"none"',
            "button-border-width": "0",
            "button-group-background": '"bg-surface"',
            "button-group-opacity": "86",
            "button-group-border-location": '"all"',
            "button-group-border-width": "1",
            "button-group-border-color": '"border-accent"',
            "button-group-rounding": '"lg"',
            "button-group-padding": "0.24",
            "button-group-module-gap": "0.32",
            "button-icon-size": "0.96",
            "button-icon-padding": "0.44",
            "button-label-size": "0.90",
            "button-label-padding": "0.50",
        },
        "layout": L_BIOLUM,
        "modules": M_BIOLUM,
        "hypr": {
            "gaps_in": 7,
            "gaps_out": "{ top = 12, right = 14, bottom = 10, left = 14 }",
            "rounding": 16,
            "border_size": 2,
            "border_angle": 45,
            "inactive_opacity": 0.90,
            "blur_enabled": True,
            "blur_size": 7,
            "blur_passes": 3,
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

# Replace the built-in Wayle dashboard menu completely with the adaptive native Rust dashboard on both primary and secondary clicks
new_cfg = update_module_table(new_cfg, "dashboard", {
    "left-click": "\"bash -c '$HOME/dotfiles/scripts/soberano-dashboard-rs'\"",
    "right-click": "\"bash -c '$HOME/dotfiles/scripts/soberano-dashboard-rs'\"",
    "middle-click": "\"bash -c '$HOME/dotfiles/scripts/soberano-overview.sh'\"",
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

# Sync Wayle custom SCSS partial per preset
WAYLE_INDEX_SCSS="$DOTFILES_DIR/config/wayle/styles/index.scss"
SCSS_PARTIAL=""
case "$id" in
    1)  SCSS_PARTIAL="velvet" ;;
    2)  SCSS_PARTIAL="nordic" ;;
    3)  SCSS_PARTIAL="cyberpunk" ;;
    4)  SCSS_PARTIAL="macos" ;;
    5)  SCSS_PARTIAL="stealth" ;;
    6)  SCSS_PARTIAL="velvet" ;;
    7)  SCSS_PARTIAL="everforest" ;;
    8)  SCSS_PARTIAL="aurora" ;;
    9)  SCSS_PARTIAL="frost" ;;
    10) SCSS_PARTIAL="stealth" ;;
    11) SCSS_PARTIAL="zen" ;;
    12) SCSS_PARTIAL="rog" ;;
    13) SCSS_PARTIAL="sakura" ;;
    14) SCSS_PARTIAL="swiss" ;;
    15) SCSS_PARTIAL="retro" ;;
    16) SCSS_PARTIAL="archipelago" ;;
    17) SCSS_PARTIAL="crimson" ;;
    18) SCSS_PARTIAL="rog" ;;
    19) SCSS_PARTIAL="blueprint" ;;
    20) SCSS_PARTIAL="portal" ;;
    21) SCSS_PARTIAL="baphomet" ;;
    22) SCSS_PARTIAL="chronos" ;;
    23) SCSS_PARTIAL="sonar" ;;
    24) SCSS_PARTIAL="origami" ;;
    25) SCSS_PARTIAL="tape" ;;
    26) SCSS_PARTIAL="biolum" ;;
esac
if [ -d "$(dirname "$WAYLE_INDEX_SCSS")" ]; then
    if [ -n "$SCSS_PARTIAL" ] && [ -f "$DOTFILES_DIR/config/wayle/styles/_${SCSS_PARTIAL}.scss" ]; then
        cat > "$WAYLE_INDEX_SCSS" <<SCSS
// Custom Wayle styles. Anything here overrides the built-in styling.
// Managed automatically by WayleBarPresetSelect.sh for Preset ${id}.
@import "icons_depth";
@import "${SCSS_PARTIAL}";
SCSS
    else
        cat > "$WAYLE_INDEX_SCSS" <<'SCSS'
// Custom Wayle styles. Anything here overrides the built-in styling.
// Use @import "name" to bring in _name.scss from this folder.
@import "icons_depth";
SCSS
    fi
fi

# Manage secondary Cairo/GTK4 edge HUD companions per preset
systemctl --user stop soberano-cockpit-bar soberano-draft-ruler soberano-theme-hud 2>/dev/null || true
for _p in $(ps -eo pid,comm,args | awk '($2 ~ /^soberano-draft-/ && $0 !~ /--watch/) || ($2 ~ /^soberano-theme-/ && $0 ~ /--hud/) || $2 ~ /^soberano-cockpi/ {print $1}'); do
    kill "$_p" 2>/dev/null || true
done
for _i in $(seq 1 30); do
    _busy=0
    for _u in soberano-cockpit-bar soberano-draft-ruler soberano-theme-hud; do
        _st=$(systemctl --user show -p ActiveState --value "$_u" 2>/dev/null || echo "inactive")
        _ld=$(systemctl --user show -p LoadState --value "$_u" 2>/dev/null || echo "not-found")
        if [ "$_st" != "inactive" ] && [ "$_st" != "failed" ]; then
            _busy=1
        elif [ "$_ld" != "not-found" ]; then
            _busy=1
        fi
    done
    [ "$_busy" -eq 0 ] && break
    sleep 0.05
done
systemctl --user reset-failed soberano-cockpit-bar soberano-draft-ruler soberano-theme-hud 2>/dev/null || true

HUD_MODE=""
case "$id" in
    3)  HUD_MODE="cyberpunk" ;;
    5)  HUD_MODE="stealth" ;;
    8)  HUD_MODE="aurora" ;;
    11) HUD_MODE="zen" ;;
    14) HUD_MODE="swiss" ;;
    15) HUD_MODE="retro" ;;
    17) HUD_MODE="crimson" ;;
    20) HUD_MODE="portal" ;;
    21) HUD_MODE="baphomet" ;;
    22) HUD_MODE="chronos" ;;
    23) HUD_MODE="sonar" ;;
    24) HUD_MODE="origami" ;;
    25) HUD_MODE="tape" ;;
    26) HUD_MODE="biolum" ;;
esac

if [[ "$id" == "18" ]] && [ -n "${WAYLAND_DISPLAY:-}" ]; then
    systemd-run --user --collect --property=StartLimitIntervalSec=0 --unit=soberano-cockpit-bar "$DOTFILES_DIR/scripts/soberano-cockpit-bar-rs" >/dev/null 2>&1 || true
elif [[ "$id" == "19" ]] && [ -n "${WAYLAND_DISPLAY:-}" ]; then
    systemd-run --user --collect --property=StartLimitIntervalSec=0 --unit=soberano-draft-ruler "$DOTFILES_DIR/scripts/soberano-draft-ruler-rs" >/dev/null 2>&1 || true
elif [ -n "$HUD_MODE" ] && [ -n "${WAYLAND_DISPLAY:-}" ] && [ -x "$DOTFILES_DIR/scripts/soberano-theme-hud-rs" ]; then
    systemd-run --user --collect --property=StartLimitIntervalSec=0 --unit=soberano-theme-hud "$DOTFILES_DIR/scripts/soberano-theme-hud-rs" --hud "$HUD_MODE" >/dev/null 2>&1 || true
fi

# Instant reload of Wayle service when active or inside an active Wayland session
if systemctl --user is-active --quiet wayle.service 2>/dev/null || [ -n "${WAYLAND_DISPLAY:-}" ]; then
    systemctl --user reset-failed wayle.service >/dev/null 2>&1 || true
    systemctl --user restart wayle.service >/dev/null 2>&1 || true
fi

notify-send -u low -a "Soberano" "󰕮 Wayle & Hyprland" "Layout ${clean} sincronizado" 2>/dev/null || true
