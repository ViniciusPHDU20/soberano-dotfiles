//! Typed definitions for all 23 Soberano Theme Bundles and all 26 Wayle Bar Presets.
//! Compile-time enums + unit tests guarantee Wayle 0.7.1 schema safety:
//! - rounding values are strictly limited to none|sm|md|lg|full (never invalid "xl")
//! - "systray" is never placed inside a `{ name = ..., modules = [...] }` bar group

#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    None,
    Sm,
    Md,
    Lg,
    Full,
}

impl Rounding {
    pub const fn as_toml(self) -> &'static str {
        match self {
            Self::None => "\"none\"",
            Self::Sm => "\"sm\"",
            Self::Md => "\"md\"",
            Self::Lg => "\"lg\"",
            Self::Full => "\"full\"",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarLocation {
    Top,
    Bottom,
    Left,
}

impl BarLocation {
    pub const fn as_toml(self) -> &'static str {
        match self {
            Self::Top => "\"top\"",
            Self::Bottom => "\"bottom\"",
            Self::Left => "\"left\"",
        }
    }

    pub const fn label_pt(self) -> &'static str {
        match self {
            Self::Top => "Topo",
            Self::Bottom => "Base",
            Self::Left => "Vertical",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct HyprPreset {
    pub gaps_in: u32,
    pub gaps_out: &'static str,
    pub rounding: u32,
    pub border_size: u32,
    pub border_angle: u32,
    pub inactive_opacity: f64,
    pub blur_enabled: bool,
    pub blur_size: u32,
    pub blur_passes: u32,
    pub blur_xray: bool,
}

impl HyprPreset {
    pub const fn styling_rounding(self) -> Rounding {
        if self.rounding == 0 {
            Rounding::None
        } else if self.rounding <= 4 {
            Rounding::Sm
        } else if self.rounding <= 10 {
            Rounding::Md
        } else {
            Rounding::Lg
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PresetSpec {
    pub id: u8,
    pub short_name: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub location: BarLocation,
    pub rounding: Rounding,
    pub button_rounding: Rounding,
    pub button_group_rounding: Rounding,
    pub bar_overrides: &'static [(&'static str, &'static str)],
    pub layout: &'static str,
    pub modules: &'static [(&'static str, &'static [(&'static str, &'static str)])],
    pub hypr: HyprPreset,
    pub scss_partial: &'static str,
    pub hud_companion: HudCompanion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudCompanion {
    None,
    CockpitBar,
    DraftRuler,
    ThemeHud(&'static str),
}

impl HudCompanion {
    pub const fn badge(self) -> &'static str {
        match self {
            Self::None => "Barra Pura",
            Self::CockpitBar => "Cockpit Dual",
            Self::DraftRuler => "Régua CAD",
            Self::ThemeHud(_) => "HUD Cairo",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ThemeSpec {
    pub id: u8,
    pub name: &'static str,
    pub tagline: &'static str,
    pub wallpaper_file: &'static str,
    pub wayle_preset: u8,
    pub matugen_scheme: &'static str,
    pub matugen_contrast: &'static str,
    pub anim_profile: &'static str,
    pub kitty_opacity: &'static str,
    pub shader: &'static str,
    pub icon_theme: &'static str,
    pub sound_slug: &'static str,
    pub dash_icon: &'static str,
    pub cursor_theme: &'static str,
    pub aliases: &'static [&'static str],
}

pub const BAR_DEFAULTS: &[(&str, &str)] = &[
    ("button-opacity", "100"),
    ("button-bg-opacity", "90"),
    ("button-icon-size", "1.0"),
    ("button-icon-padding", "0.55"),
    ("button-label-size", "0.95"),
    ("button-label-padding", "0.75"),
    ("button-group-padding", "0.2"),
    ("button-group-module-gap", "0.3"),
    ("button-group-background", "\"bg-surface\""),
    ("button-group-opacity", "94"),
    ("button-group-border-width", "1"),
    ("button-group-border-color", "\"border-subtle\""),
    ("dropdown-opacity", "96"),
    ("dropdown-shadow", "true"),
];

// ============================================================================
// Wayle [[bar.layout]] Definitions (100% invariant: systray NEVER inside groups)
// ============================================================================

const L_STANDARD: &str = r#"[[bar.layout]]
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
]"#;

const L_DOCK: &str = r#"[[bar.layout]]
monitor = "*"
show = true
left = []
center = [{ name = "dock-capsule", modules = ["dashboard", "hyprland-workspaces", "volume", "network", "clock", "notifications"] }, "systray"]
right = []"#;

const L_WINGS: &str = r#"[[bar.layout]]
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
]"#;

const L_ISLAND: &str = r#"[[bar.layout]]
monitor = "*"
show = true
left = []
center = ["dashboard", "hyprland-workspaces", "clock", "media", "custom-updates", "volume", "systray"]
right = []"#;

const L_AUDIOPHILE: &str = r#"[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "hyprland-workspaces", "window-title"]
center = [{ name = "aurora-stage", modules = ["media", "cava"] }]
right = ["volume", "network", "custom-updates", "systray", "clock", "notifications"]"#;

const L_CYBER: &str = r#"[[bar.layout]]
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
]"#;

const L_ZEN: &str = r#"[[bar.layout]]
monitor = "*"
show = true
left = []
center = ["hyprland-workspaces", "window-title", "custom-updates", "systray", "clock"]
right = []"#;

const L_VERTICAL_LEFT: &str = r#"[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "hyprland-workspaces"]
center = ["clock"]
right = ["systray", "volume", "custom-updates", "notifications"]"#;

const L_TELEMETRY: &str = r#"[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "hyprland-workspaces", { name = "telemetry", modules = ["cpu", "ram", "storage"] }]
center = ["window-title"]
right = ["cava", "volume", "microphone", "network", "systray", "clock", "notifications"]"#;

const L_NOTCH: &str = r#"[[bar.layout]]
monitor = "*"
show = true
left = []
center = [{ name = "notch-capsule", modules = ["dashboard", "hyprland-workspaces", "clock", "media", "volume", "notifications"] }, "systray"]
right = []"#;

const L_SWISS: &str = r#"[[bar.layout]]
monitor = "*"
show = true
left = [{ module = "dashboard", class = "swiss-mark" }, "hyprland-workspaces", "window-title"]
center = []
right = ["cpu", "ram", "weather", "volume", "custom-updates", "systray", "clock", "notifications"]"#;

const L_RETRO: &str = r#"[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "hyprland-workspaces", "window-title"]
center = [{ module = "custom-retro", class = "retro-tty" }, "cava"]
right = [{ name = "sys", modules = ["cpu", "ram"] }, "volume", "network", "custom-updates", "systray", "clock", "notifications"]"#;

const L_ARCHIPELAGO: &str = r#"[[bar.layout]]
monitor = "*"
show = true
left = [{ name = "nav-island", modules = ["dashboard", "hyprland-workspaces"] }]
center = [{ name = "focus-island", modules = ["clock"] }]
right = ["systray", { name = "status-island", modules = ["volume", "network", "notifications"] }]"#;

const L_TACTICAL_BLOCKS: &str = r#"[[bar.layout]]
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
]"#;

const L_COCKPIT_TOP: &str = r#"[[bar.layout]]
monitor = "*"
show = true
left = [
    { name = "block-ws", modules = ["dashboard", "hyprland-workspaces"] }
]
center = []
right = [
    "systray",
    { name = "block-apps", modules = ["window-title"] }
]"#;

const L_TITLE_BLOCK: &str = r#"[[bar.layout]]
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
]"#;

const L_PORTAL: &str = r#"[[bar.layout]]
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
]"#;

const L_BAPHOMET: &str = r#"[[bar.layout]]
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
]"#;

const L_CHRONOS: &str = r#"[[bar.layout]]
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
]"#;

const L_SONAR: &str = r#"[[bar.layout]]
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
]"#;

const L_ORIGAMI: &str = r#"[[bar.layout]]
monitor = "*"
show = true
left = ["dashboard", "hyprland-workspaces"]
center = ["clock"]
right = ["systray", "volume", "network", "custom-updates", "notifications"]"#;

const L_TAPE: &str = r#"[[bar.layout]]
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
]"#;

const L_BIOLUM: &str = r#"[[bar.layout]]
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
]"#;

// ============================================================================
// Workspace Label Maps & Module Override Tables
// ============================================================================

const WS_KANJI: &str = r#"{ 1 = { label = "一" }, 2 = { label = "二" }, 3 = { label = "三" }, 4 = { label = "四" }, 5 = { label = "五" }, 6 = { label = "六" }, 7 = { label = "七" }, 8 = { label = "八" }, 9 = { label = "九" } }"#;
const WS_ZERO_PAD: &str = r#"{ 1 = { label = "01" }, 2 = { label = "02" }, 3 = { label = "03" }, 4 = { label = "04" }, 5 = { label = "05" }, 6 = { label = "06" }, 7 = { label = "07" }, 8 = { label = "08" }, 9 = { label = "09" } }"#;
const WS_C137: &str = r#"{ 1 = { label = "C1" }, 2 = { label = "C2" }, 3 = { label = "C3" }, 4 = { label = "C4" }, 5 = { label = "C5" }, 6 = { label = "C6" }, 7 = { label = "C7" }, 8 = { label = "C8" }, 9 = { label = "C9" } }"#;
const WS_CUNEIFORM: &str = r#"{ 1 = { label = "𒁹" }, 2 = { label = "𒐖" }, 3 = { label = "𒐗" }, 4 = { label = "𒐘" }, 5 = { label = "𒐙" }, 6 = { label = "𒐚" }, 7 = { label = "𒐛" }, 8 = { label = "𒐜" }, 9 = { label = "𒐝" } }"#;
const WS_ROMAN: &str = r#"{ 1 = { label = "I" }, 2 = { label = "II" }, 3 = { label = "III" }, 4 = { label = "IV" }, 5 = { label = "V" }, 6 = { label = "VI" }, 7 = { label = "VII" }, 8 = { label = "VIII" }, 9 = { label = "IX" } }"#;
const WS_AZIMUTH: &str = r#"{ 1 = { label = "01°" }, 2 = { label = "02°" }, 3 = { label = "03°" }, 4 = { label = "04°" }, 5 = { label = "05°" }, 6 = { label = "06°" }, 7 = { label = "07°" }, 8 = { label = "08°" }, 9 = { label = "09°" } }"#;
const WS_ORIGAMI: &str = r#"{ 1 = { label = "①" }, 2 = { label = "②" }, 3 = { label = "③" }, 4 = { label = "④" }, 5 = { label = "⑤" }, 6 = { label = "⑥" }, 7 = { label = "⑦" }, 8 = { label = "⑧" }, 9 = { label = "⑨" } }"#;
const WS_TAPE: &str = r#"{ 1 = { label = "A1" }, 2 = { label = "A2" }, 3 = { label = "A3" }, 4 = { label = "A4" }, 5 = { label = "A5" }, 6 = { label = "A6" }, 7 = { label = "A7" }, 8 = { label = "A8" }, 9 = { label = "A9" } }"#;
const WS_GREEK: &str = r#"{ 1 = { label = "α" }, 2 = { label = "β" }, 3 = { label = "γ" }, 4 = { label = "δ" }, 5 = { label = "ε" }, 6 = { label = "ζ" }, 7 = { label = "η" }, 8 = { label = "θ" }, 9 = { label = "ι" } }"#;

type ModTable = &'static [(&'static str, &'static [(&'static str, &'static str)])];

const M_STANDARD: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "true"), ("active-indicator", "\"background\""), ("workspace-map", "{}")]),
    ("clock", &[("format", "\"%H:%M  •  %a %d %b\""), ("icon-show", "true"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("cava", &[("bars", "12"), ("style", "\"bars\""), ("bar-width", "3"), ("bar-gap", "2")]),
    ("volume", &[("label-show", "true")]),
    ("network", &[("label-show", "true")]),
    ("notifications", &[("label-show", "true")]),
];

const M_SLIM_VERTICAL: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "false"), ("active-indicator", "\"underline\""), ("workspace-map", WS_KANJI)]),
    ("clock", &[("format", "\"%H:%M\""), ("icon-show", "false"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("volume", &[("label-show", "false")]),
    ("network", &[("label-show", "false")]),
    ("notifications", &[("label-show", "false")]),
];

const M_ARCHIPELAGO: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "false"), ("active-indicator", "\"background\""), ("workspace-map", "{}")]),
    ("clock", &[("format", "\"%H:%M  •  %a %d\""), ("icon-show", "true"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("volume", &[("label-show", "true")]),
    ("network", &[("label-show", "false")]),
    ("notifications", &[("label-show", "true")]),
];

const M_TACTICAL_BLOCKS: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "true"), ("active-indicator", "\"underline\""), ("workspace-map", "{}")]),
    ("clock", &[("format", "\"%H:%M:%S  •  %d/%m\""), ("icon-show", "true"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("volume", &[("label-show", "true")]),
    ("network", &[("label-show", "true")]),
    ("notifications", &[("label-show", "true")]),
];

const M_DOCK: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "true"), ("active-indicator", "\"background\""), ("workspace-map", "{}")]),
    ("clock", &[("format", "\"%H:%M\""), ("icon-show", "false"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("volume", &[("label-show", "false")]),
    ("network", &[("label-show", "false")]),
    ("notifications", &[("label-show", "false")]),
];

const M_CYBER: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "true"), ("active-indicator", "\"underline\""), ("workspace-map", WS_ZERO_PAD)]),
    ("clock", &[("format", "\"%H:%M:%S  //  %d.%m\""), ("icon-show", "true"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("volume", &[("label-show", "true")]),
    ("network", &[("label-show", "true")]),
    ("notifications", &[("label-show", "true")]),
];

const M_AURORA: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "false"), ("active-indicator", "\"underline\""), ("workspace-map", "{}")]),
    ("clock", &[("format", "\"%H:%M  •  %a %d\""), ("icon-show", "true"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"spinning-disc\"")]),
    ("cava", &[("bars", "22"), ("style", "\"bars\""), ("bar-width", "3"), ("bar-gap", "2")]),
    ("volume", &[("label-show", "true")]),
    ("network", &[("label-show", "false")]),
    ("notifications", &[("label-show", "true")]),
];

const M_SWISS: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "false"), ("active-indicator", "\"background\""), ("workspace-map", WS_ZERO_PAD)]),
    ("clock", &[("format", "\"%H:%M:%S · %a %d.%m\""), ("icon-show", "true"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("volume", &[("label-show", "true")]),
    ("network", &[("label-show", "false")]),
    ("notifications", &[("label-show", "true")]),
];

const M_RETRO: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "false"), ("active-indicator", "\"background\""), ("workspace-map", WS_ZERO_PAD)]),
    ("clock", &[("format", "\"%H:%M:%S :: %Y-%m-%d\""), ("icon-show", "true"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("cava", &[("bars", "14"), ("style", "\"peaks\""), ("bar-width", "3"), ("bar-gap", "2")]),
    ("volume", &[("label-show", "true")]),
    ("network", &[("label-show", "true")]),
    ("notifications", &[("label-show", "true")]),
];

const M_TITLE_BLOCK: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "false"), ("active-indicator", "\"underline\""), ("workspace-map", "{}")]),
    ("clock", &[("format", "\"%H:%M:%S · %d.%m\""), ("icon-show", "true"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("cava", &[("bars", "16"), ("style", "\"bars\""), ("bar-width", "2"), ("bar-gap", "2")]),
    ("volume", &[("label-show", "true")]),
    ("network", &[("label-show", "false")]),
    ("notifications", &[("label-show", "true")]),
];

const M_PORTAL: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "false"), ("active-indicator", "\"background\""), ("workspace-map", WS_C137)]),
    ("clock", &[("format", "\"%H:%M · C-137\""), ("icon-show", "true"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("cava", &[("bars", "10"), ("style", "\"bars\""), ("bar-width", "3"), ("bar-gap", "2")]),
    ("volume", &[("label-show", "true")]),
    ("network", &[("label-show", "false")]),
    ("notifications", &[("label-show", "true")]),
];

const M_BAPHOMET: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "false"), ("active-indicator", "\"background\""), ("workspace-map", WS_CUNEIFORM)]),
    ("clock", &[("format", "\"%H:%M  ·  SOLVE ET COAGULA\""), ("icon-show", "true"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("cava", &[("bars", "12"), ("style", "\"bars\""), ("bar-width", "2"), ("bar-gap", "2")]),
    ("volume", &[("label-show", "true")]),
    ("network", &[("label-show", "false")]),
    ("notifications", &[("label-show", "true")]),
];

const M_CHRONOS: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "false"), ("active-indicator", "\"background\""), ("workspace-map", WS_ROMAN)]),
    ("clock", &[("format", "\"%H:%M:%S · %d.%m\""), ("icon-show", "true"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("volume", &[("label-show", "true")]),
    ("network", &[("label-show", "false")]),
    ("notifications", &[("label-show", "true")]),
];

const M_SONAR: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "false"), ("active-indicator", "\"underline\""), ("workspace-map", WS_AZIMUTH)]),
    ("clock", &[("format", "\"%H:%M:%S UTC\""), ("icon-show", "true"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("volume", &[("label-show", "true")]),
    ("network", &[("label-show", "true")]),
    ("notifications", &[("label-show", "true")]),
];

const M_ORIGAMI: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "false"), ("active-indicator", "\"underline\""), ("workspace-map", WS_ORIGAMI)]),
    ("clock", &[("format", "\"%H:%M\""), ("icon-show", "false"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("volume", &[("label-show", "false")]),
    ("network", &[("label-show", "false")]),
    ("notifications", &[("label-show", "false")]),
];

const M_TAPE: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "false"), ("active-indicator", "\"underline\""), ("workspace-map", WS_TAPE)]),
    ("clock", &[("format", "\"%H:%M · %a\""), ("icon-show", "true"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"spinning-disc\"")]),
    ("cava", &[("bars", "16"), ("style", "\"bars\""), ("bar-width", "3"), ("bar-gap", "2")]),
    ("volume", &[("label-show", "true")]),
    ("network", &[("label-show", "false")]),
    ("notifications", &[("label-show", "true")]),
];

const M_BIOLUM: ModTable = &[
    ("hyprland-workspaces", &[("app-icons-show", "false"), ("active-indicator", "\"background\""), ("workspace-map", WS_GREEK)]),
    ("clock", &[("format", "\"%H:%M  •  %a %d\""), ("icon-show", "true"), ("label-show", "true")]),
    ("media", &[("icon-type", "\"application-mapped\"")]),
    ("volume", &[("label-show", "true")]),
    ("network", &[("label-show", "false")]),
    ("notifications", &[("label-show", "true")]),
];

// ============================================================================
// All 26 Wayle Bar Presets
// ============================================================================

pub const PRESETS: &[PresetSpec] = &[
    PresetSpec {
        id: 1,
        short_name: "Pílula",
        title: "Floating Pill Top",
        summary: "Pílula flutuante suave • Gaps 14/12 • Rounding 18px",
        location: BarLocation::Top,
        rounding: Rounding::Full,
        button_rounding: Rounding::Full,
        button_group_rounding: Rounding::Full,
        bar_overrides: &[
            ("scale", "0.96"), ("inset-edge", "0.45"), ("inset-ends", "1.6"),
            ("padding", "0.32"), ("padding-ends", "0.65"), ("module-gap", "0.45"),
            ("bg", "\"bg-surface\""), ("background-opacity", "88"),
            ("border-location", "\"all\""), ("border-width", "1"), ("border-color", "\"border-accent\""),
            ("shadow", "\"floating\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"all\""), ("button-border-width", "1"),
            ("button-group-border-location", "\"none\""),
        ],
        layout: L_STANDARD,
        modules: M_STANDARD,
        hypr: HyprPreset { gaps_in: 6, gaps_out: "{ top = 14, right = 12, bottom = 12, left = 12 }", rounding: 18, border_size: 2, border_angle: 45, inactive_opacity: 0.92, blur_enabled: true, blur_size: 6, blur_passes: 3, blur_xray: false },
        scss_partial: "velvet",
        hud_companion: HudCompanion::None,
    },
    PresetSpec {
        id: 2,
        short_name: "Chips",
        title: "Block-Prefix Chips",
        summary: "Padrão sóbrio Wayle • Gaps 8/8 • Rounding 6px",
        location: BarLocation::Top,
        rounding: Rounding::Sm,
        button_rounding: Rounding::Sm,
        button_group_rounding: Rounding::Sm,
        bar_overrides: &[
            ("scale", "0.94"), ("inset-edge", "0.3"), ("inset-ends", "0.45"),
            ("padding", "0.26"), ("padding-ends", "0.45"), ("module-gap", "0.35"),
            ("bg", "\"bg-surface\""), ("background-opacity", "92"),
            ("border-location", "\"all\""), ("border-width", "1"), ("border-color", "\"border-subtle\""),
            ("shadow", "\"none\""), ("button-variant", "\"block-prefix\""),
            ("button-border-location", "\"all\""), ("button-border-width", "1"),
            ("button-group-border-location", "\"none\""),
        ],
        layout: L_STANDARD,
        modules: M_STANDARD,
        hypr: HyprPreset { gaps_in: 3, gaps_out: "{ top = 8, right = 8, bottom = 8, left = 8 }", rounding: 6, border_size: 2, border_angle: 45, inactive_opacity: 0.94, blur_enabled: true, blur_size: 3, blur_passes: 1, blur_xray: false },
        scss_partial: "nordic",
        hud_companion: HudCompanion::None,
    },
    PresetSpec {
        id: 3,
        short_name: "Blade Full",
        title: "Full-Width Top Blade",
        summary: "Lâmina Cyberpunk 0px + HUD inferior • Gaps 3px",
        location: BarLocation::Top,
        rounding: Rounding::None,
        button_rounding: Rounding::None,
        button_group_rounding: Rounding::None,
        bar_overrides: &[
            ("scale", "0.96"), ("inset-edge", "0.0"), ("inset-ends", "0.0"),
            ("padding", "0.26"), ("padding-ends", "0.45"), ("module-gap", "0.35"),
            ("bg", "\"bg-surface\""), ("background-opacity", "96"),
            ("border-location", "\"bottom\""), ("border-width", "2"), ("border-color", "\"border-accent\""),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"all\""), ("button-border-width", "1"),
            ("button-group-border-location", "\"none\""),
        ],
        layout: L_CYBER,
        modules: M_CYBER,
        hypr: HyprPreset { gaps_in: 3, gaps_out: "{ top = 8, right = 12, bottom = 10, left = 12 }", rounding: 0, border_size: 3, border_angle: 90, inactive_opacity: 0.88, blur_enabled: true, blur_size: 6, blur_passes: 2, blur_xray: false },
        scss_partial: "cyberpunk",
        hud_companion: HudCompanion::ThemeHud("cyberpunk"),
    },
    PresetSpec {
        id: 4,
        short_name: "Dock Inferior",
        title: "Floating macOS Dock",
        summary: "Dock inferior flutuante em cápsula compacta • Rounding 10px",
        location: BarLocation::Bottom,
        rounding: Rounding::None,
        button_rounding: Rounding::Md,
        button_group_rounding: Rounding::Lg,
        bar_overrides: &[
            ("scale", "0.96"), ("inset-edge", "0.45"), ("inset-ends", "0.6"),
            ("padding", "0.14"), ("padding-ends", "0.3"), ("module-gap", "0.4"),
            ("bg", "\"transparent\""), ("background-opacity", "0"),
            ("border-location", "\"none\""), ("border-width", "0"),
            ("shadow", "\"floating\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-background", "\"bg-surface\""), ("button-group-opacity", "82"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
            ("button-group-border-color", "\"border-subtle\""),
            ("button-group-padding", "0.28"), ("button-group-module-gap", "0.45"),
            ("button-icon-size", "1.18"), ("button-icon-padding", "0.55"),
        ],
        layout: L_DOCK,
        modules: M_DOCK,
        hypr: HyprPreset { gaps_in: 6, gaps_out: "{ top = 10, right = 12, bottom = 16, left = 12 }", rounding: 10, border_size: 1, border_angle: 45, inactive_opacity: 0.94, blur_enabled: true, blur_size: 9, blur_passes: 3, blur_xray: false },
        scss_partial: "macos",
        hud_companion: HudCompanion::None,
    },
    PresetSpec {
        id: 5,
        short_name: "Wings HUD",
        title: "Split Dual-Wings HUD",
        summary: "Asas nos cantos • Centro 100% livre • 0px Stealth",
        location: BarLocation::Top,
        rounding: Rounding::None,
        button_rounding: Rounding::None,
        button_group_rounding: Rounding::None,
        bar_overrides: &[
            ("scale", "0.92"), ("inset-edge", "0.25"), ("inset-ends", "0.4"),
            ("padding", "0.15"), ("padding-ends", "0.3"), ("module-gap", "0.4"),
            ("bg", "\"transparent\""), ("background-opacity", "0"),
            ("border-location", "\"none\""), ("border-width", "0"),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-background", "\"bg-surface\""), ("button-group-opacity", "96"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
            ("button-group-border-color", "\"border-subtle\""),
        ],
        layout: L_WINGS,
        modules: M_STANDARD,
        hypr: HyprPreset { gaps_in: 2, gaps_out: "{ top = 4, right = 4, bottom = 4, left = 4 }", rounding: 0, border_size: 1, border_angle: 0, inactive_opacity: 1.0, blur_enabled: false, blur_size: 2, blur_passes: 1, blur_xray: false },
        scss_partial: "stealth",
        hud_companion: HudCompanion::ThemeHud("stealth"),
    },
    PresetSpec {
        id: 6,
        short_name: "Island Capsule",
        title: "Dynamic Island Capsule",
        summary: "Cápsula flutuante central • Gaps Top 14px • Rounding 14px",
        location: BarLocation::Top,
        rounding: Rounding::None,
        button_rounding: Rounding::Full,
        button_group_rounding: Rounding::Full,
        bar_overrides: &[
            ("scale", "1.0"), ("inset-edge", "0.5"), ("inset-ends", "0.6"),
            ("padding", "0.18"), ("padding-ends", "0.3"), ("module-gap", "0.35"),
            ("bg", "\"transparent\""), ("background-opacity", "0"),
            ("border-location", "\"none\""), ("border-width", "0"),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-background", "\"bg-surface\""), ("button-group-opacity", "94"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
            ("button-group-border-color", "\"border-accent\""),
        ],
        layout: L_ISLAND,
        modules: M_STANDARD,
        hypr: HyprPreset { gaps_in: 4, gaps_out: "{ top = 14, right = 8, bottom = 8, left = 8 }", rounding: 14, border_size: 2, border_angle: 45, inactive_opacity: 0.92, blur_enabled: true, blur_size: 4, blur_passes: 2, blur_xray: false },
        scss_partial: "velvet",
        hud_companion: HudCompanion::None,
    },
    PresetSpec {
        id: 7,
        short_name: "Ilhas Float",
        title: "Island Floating Clusters",
        summary: "Ilhas orgânicas arredondadas • Gaps 12px • Rounding 14px",
        location: BarLocation::Top,
        rounding: Rounding::None,
        button_rounding: Rounding::Full,
        button_group_rounding: Rounding::Full,
        bar_overrides: &[
            ("scale", "0.95"), ("inset-edge", "0.4"), ("inset-ends", "0.5"),
            ("padding", "0.2"), ("padding-ends", "0.3"), ("module-gap", "0.65"),
            ("bg", "\"transparent\""), ("background-opacity", "0"),
            ("border-location", "\"none\""), ("border-width", "0"),
            ("shadow", "\"none\""), ("button-variant", "\"block-prefix\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-background", "\"bg-elevated\""), ("button-group-opacity", "90"),
            ("button-group-border-location", "\"all\""), ("button-group-border-color", "\"border-subtle\""),
        ],
        layout: L_STANDARD,
        modules: M_STANDARD,
        hypr: HyprPreset { gaps_in: 5, gaps_out: "{ top = 12, right = 12, bottom = 12, left = 12 }", rounding: 14, border_size: 2, border_angle: 45, inactive_opacity: 0.90, blur_enabled: true, blur_size: 7, blur_passes: 3, blur_xray: false },
        scss_partial: "everforest",
        hud_companion: HudCompanion::None,
    },
    PresetSpec {
        id: 8,
        short_name: "CAVA Audiofilo",
        title: "Audiophile Soundstage",
        summary: "Foco CAVA & player musical + espectro PipeWire na base",
        location: BarLocation::Top,
        rounding: Rounding::Lg,
        button_rounding: Rounding::Lg,
        button_group_rounding: Rounding::Lg,
        bar_overrides: &[
            ("scale", "0.96"), ("inset-edge", "0.35"), ("inset-ends", "0.6"),
            ("padding", "0.3"), ("padding-ends", "0.5"), ("module-gap", "0.4"),
            ("bg", "\"bg-surface\""), ("background-opacity", "90"),
            ("border-location", "\"all\""), ("border-width", "1"), ("border-color", "\"border-accent\""),
            ("shadow", "\"drop\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"all\""), ("button-border-width", "1"),
            ("button-group-border-location", "\"none\""),
        ],
        layout: L_AUDIOPHILE,
        modules: M_AURORA,
        hypr: HyprPreset { gaps_in: 4, gaps_out: "{ top = 10, right = 8, bottom = 8, left = 8 }", rounding: 12, border_size: 2, border_angle: 135, inactive_opacity: 0.89, blur_enabled: true, blur_size: 6, blur_passes: 2, blur_xray: false },
        scss_partial: "aurora",
        hud_companion: HudCompanion::ThemeHud("aurora"),
    },
    PresetSpec {
        id: 9,
        short_name: "Vidro Fosco",
        title: "Glassmorphism Frost",
        summary: "Vidro fosco translúcido 38% • Blur 4 passes xray",
        location: BarLocation::Top,
        rounding: Rounding::Lg,
        button_rounding: Rounding::Md,
        button_group_rounding: Rounding::Md,
        bar_overrides: &[
            ("scale", "0.88"), ("inset-edge", "0.38"), ("inset-ends", "0.45"),
            ("padding", "0.24"), ("padding-ends", "0.35"), ("module-gap", "0.28"),
            ("bg", "\"bg-surface\""), ("background-opacity", "38"),
            ("dropdown-opacity", "74"), ("button-opacity", "78"), ("button-bg-opacity", "45"),
            ("border-location", "\"all\""), ("border-width", "1"), ("border-color", "\"border-accent\""),
            ("shadow", "\"floating\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"all\""), ("button-border-width", "1"),
            ("button-group-border-location", "\"none\""),
        ],
        layout: L_STANDARD,
        modules: M_STANDARD,
        hypr: HyprPreset { gaps_in: 5, gaps_out: "{ top = 10, right = 10, bottom = 10, left = 10 }", rounding: 14, border_size: 1, border_angle: 45, inactive_opacity: 0.80, blur_enabled: true, blur_size: 10, blur_passes: 4, blur_xray: true },
        scss_partial: "frost",
        hud_companion: HudCompanion::None,
    },
    PresetSpec {
        id: 10,
        short_name: "Zen Mínimo",
        title: "Stealth Zen Minimalist",
        summary: "Workspaces, app ativo, bandeja e relógio • Gaps 2px",
        location: BarLocation::Top,
        rounding: Rounding::Full,
        button_rounding: Rounding::Full,
        button_group_rounding: Rounding::Full,
        bar_overrides: &[
            ("scale", "0.88"), ("inset-edge", "0.2"), ("inset-ends", "0.8"),
            ("padding", "0.22"), ("padding-ends", "0.45"), ("module-gap", "0.35"),
            ("bg", "\"bg-surface\""), ("background-opacity", "92"),
            ("border-location", "\"all\""), ("border-width", "1"), ("border-color", "\"border-subtle\""),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-border-location", "\"none\""),
        ],
        layout: L_ZEN,
        modules: M_STANDARD,
        hypr: HyprPreset { gaps_in: 1, gaps_out: "{ top = 2, right = 2, bottom = 2, left = 2 }", rounding: 4, border_size: 1, border_angle: 45, inactive_opacity: 0.92, blur_enabled: true, blur_size: 4, blur_passes: 2, blur_xray: false },
        scss_partial: "stealth",
        hud_companion: HudCompanion::None,
    },
    PresetSpec {
        id: 11,
        short_name: "Vertical",
        title: "Lateral Vertical Blade",
        summary: "Barra vertical esquerda Shoji (Kanji 一..九) + Hanko HUD",
        location: BarLocation::Left,
        rounding: Rounding::Md,
        button_rounding: Rounding::Sm,
        button_group_rounding: Rounding::Sm,
        bar_overrides: &[
            ("scale", "0.78"), ("inset-edge", "0.2"), ("inset-ends", "0.45"),
            ("padding", "0.14"), ("padding-ends", "0.35"), ("module-gap", "0.25"),
            ("bg", "\"bg-surface\""), ("background-opacity", "92"),
            ("border-location", "\"all\""), ("border-width", "1"), ("border-color", "\"border-subtle\""),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-border-location", "\"none\""),
            ("button-icon-size", "1.05"), ("button-icon-padding", "0.4"), ("button-label-size", "0.75"),
        ],
        layout: L_VERTICAL_LEFT,
        modules: M_SLIM_VERTICAL,
        hypr: HyprPreset { gaps_in: 7, gaps_out: "{ top = 12, right = 14, bottom = 12, left = 12 }", rounding: 6, border_size: 1, border_angle: 0, inactive_opacity: 0.96, blur_enabled: false, blur_size: 2, blur_passes: 1, blur_xray: false },
        scss_partial: "zen",
        hud_companion: HudCompanion::ThemeHud("zen"),
    },
    PresetSpec {
        id: 12,
        short_name: "ROG Telemetry",
        title: "ROG Telemetry Cyber-HUD",
        summary: "Aero cyber-militar • Telemetria viva • 0px Sharp",
        location: BarLocation::Top,
        rounding: Rounding::None,
        button_rounding: Rounding::None,
        button_group_rounding: Rounding::None,
        bar_overrides: &[
            ("scale", "0.98"), ("inset-edge", "0.0"), ("inset-ends", "0.0"),
            ("padding", "0.22"), ("padding-ends", "0.5"), ("module-gap", "0.3"),
            ("bg", "\"bg-surface\""), ("background-opacity", "98"),
            ("border-location", "\"bottom\""), ("border-width", "2"), ("border-color", "\"border-accent\""),
            ("shadow", "\"none\""), ("button-variant", "\"icon-square\""),
            ("button-border-location", "\"all\""), ("button-border-width", "1"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
        ],
        layout: L_TELEMETRY,
        modules: M_STANDARD,
        hypr: HyprPreset { gaps_in: 2, gaps_out: "{ top = 4, right = 4, bottom = 4, left = 4 }", rounding: 0, border_size: 2, border_angle: 45, inactive_opacity: 0.92, blur_enabled: true, blur_size: 4, blur_passes: 2, blur_xray: false },
        scss_partial: "rog",
        hud_companion: HudCompanion::None,
    },
    PresetSpec {
        id: 13,
        short_name: "Notch",
        title: "Dynamic Top Notch",
        summary: "Notch central flutuante no topo • Rounding 16px",
        location: BarLocation::Top,
        rounding: Rounding::None,
        button_rounding: Rounding::Full,
        button_group_rounding: Rounding::Lg,
        bar_overrides: &[
            ("scale", "0.96"), ("inset-edge", "0.0"), ("inset-ends", "0.5"),
            ("padding", "0.15"), ("padding-ends", "0.3"), ("module-gap", "0.35"),
            ("bg", "\"transparent\""), ("background-opacity", "0"),
            ("border-location", "\"none\""), ("border-width", "0"),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-background", "\"bg-surface\""), ("button-group-opacity", "94"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
            ("button-group-border-color", "\"border-accent\""),
            ("button-group-padding", "0.22"), ("button-group-module-gap", "0.35"),
        ],
        layout: L_NOTCH,
        modules: M_STANDARD,
        hypr: HyprPreset { gaps_in: 5, gaps_out: "{ top = 12, right = 10, bottom = 10, left = 10 }", rounding: 16, border_size: 2, border_angle: 45, inactive_opacity: 0.90, blur_enabled: true, blur_size: 5, blur_passes: 2, blur_xray: false },
        scss_partial: "sakura",
        hud_companion: HudCompanion::None,
    },
    PresetSpec {
        id: 14,
        short_name: "Swiss Bottom",
        title: "Swiss Editorial Typographic",
        summary: "Rodapé editorial suíço + fólio tipográfico no topo",
        location: BarLocation::Bottom,
        rounding: Rounding::None,
        button_rounding: Rounding::None,
        button_group_rounding: Rounding::None,
        bar_overrides: &[
            ("scale", "0.90"), ("inset-edge", "0.0"), ("inset-ends", "0.0"),
            ("padding", "0.18"), ("padding-ends", "0.8"), ("module-gap", "0.6"),
            ("bg", "\"bg-surface\""), ("background-opacity", "98"),
            ("border-location", "\"top\""), ("border-width", "1"), ("border-color", "\"border-subtle\""),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-border-location", "\"none\""),
        ],
        layout: L_SWISS,
        modules: M_SWISS,
        hypr: HyprPreset { gaps_in: 6, gaps_out: "{ top = 12, right = 14, bottom = 10, left = 14 }", rounding: 2, border_size: 1, border_angle: 0, inactive_opacity: 0.98, blur_enabled: false, blur_size: 2, blur_passes: 1, blur_xray: false },
        scss_partial: "swiss",
        hud_companion: HudCompanion::ThemeHud("swiss"),
    },
    PresetSpec {
        id: 15,
        short_name: "Retro Synth",
        title: "Retro-Terminal Synth",
        summary: "Mainframe monospace 0px + faixa TTY inferior",
        location: BarLocation::Top,
        rounding: Rounding::None,
        button_rounding: Rounding::None,
        button_group_rounding: Rounding::None,
        bar_overrides: &[
            ("scale", "0.94"), ("inset-edge", "0.25"), ("inset-ends", "0.35"),
            ("padding", "0.25"), ("padding-ends", "0.5"), ("module-gap", "0.5"),
            ("bg", "\"bg-surface\""), ("background-opacity", "98"),
            ("border-location", "\"all\""), ("border-width", "2"), ("border-color", "\"border-accent\""),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"all\""), ("button-border-width", "1"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
        ],
        layout: L_RETRO,
        modules: M_RETRO,
        hypr: HyprPreset { gaps_in: 3, gaps_out: "{ top = 8, right = 10, bottom = 10, left = 10 }", rounding: 0, border_size: 2, border_angle: 0, inactive_opacity: 0.97, blur_enabled: false, blur_size: 2, blur_passes: 1, blur_xray: false },
        scss_partial: "retro",
        hud_companion: HudCompanion::ThemeHud("retro"),
    },
    PresetSpec {
        id: 16,
        short_name: "Archipelago",
        title: "Floating Archipelago",
        summary: "Trio de ilhas flutuantes independentes • Gaps 14px",
        location: BarLocation::Top,
        rounding: Rounding::None,
        button_rounding: Rounding::Full,
        button_group_rounding: Rounding::Full,
        bar_overrides: &[
            ("scale", "0.94"), ("inset-edge", "0.38"), ("inset-ends", "0.5"),
            ("padding", "0.15"), ("padding-ends", "0.3"), ("module-gap", "0.5"),
            ("bg", "\"transparent\""), ("background-opacity", "0"),
            ("border-location", "\"none\""), ("border-width", "0"),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-background", "\"bg-surface\""), ("button-group-opacity", "94"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
            ("button-group-border-color", "\"border-accent\""),
            ("button-group-padding", "0.22"), ("button-group-module-gap", "0.35"),
            ("button-icon-size", "1.0"), ("button-icon-padding", "0.6"),
            ("button-label-size", "0.95"), ("button-label-padding", "0.8"),
        ],
        layout: L_ARCHIPELAGO,
        modules: M_ARCHIPELAGO,
        hypr: HyprPreset { gaps_in: 8, gaps_out: "{ top = 14, right = 14, bottom = 14, left = 14 }", rounding: 16, border_size: 2, border_angle: 45, inactive_opacity: 0.90, blur_enabled: true, blur_size: 5, blur_passes: 2, blur_xray: false },
        scss_partial: "archipelago",
        hud_companion: HudCompanion::None,
    },
    PresetSpec {
        id: 17,
        short_name: "Blocos Táticos",
        title: "Tactical Cyber-Blocks",
        summary: "4 ilhas quadradas 0px Sharp + Corona HUD inferior",
        location: BarLocation::Top,
        rounding: Rounding::None,
        button_rounding: Rounding::None,
        button_group_rounding: Rounding::None,
        bar_overrides: &[
            ("scale", "0.94"), ("inset-edge", "0.3"), ("inset-ends", "0.4"),
            ("padding", "0.15"), ("padding-ends", "0.3"), ("module-gap", "0.45"),
            ("bg", "\"transparent\""), ("background-opacity", "0"),
            ("border-location", "\"none\""), ("border-width", "0"),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-background", "\"bg-surface\""), ("button-group-opacity", "98"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
            ("button-group-border-color", "\"border-accent\""),
            ("button-group-padding", "0.18"), ("button-group-module-gap", "0.3"),
            ("button-icon-size", "1.0"), ("button-icon-padding", "0.5"),
            ("button-label-size", "0.95"), ("button-label-padding", "0.7"),
        ],
        layout: L_TACTICAL_BLOCKS,
        modules: M_TACTICAL_BLOCKS,
        hypr: HyprPreset { gaps_in: 3, gaps_out: "{ top = 8, right = 8, bottom = 8, left = 8 }", rounding: 0, border_size: 2, border_angle: 0, inactive_opacity: 0.95, blur_enabled: true, blur_size: 2, blur_passes: 1, blur_xray: false },
        scss_partial: "crimson",
        hud_companion: HudCompanion::ThemeHud("crimson"),
    },
    PresetSpec {
        id: 18,
        short_name: "Cockpit",
        title: "Cockpit Split Dual-Surface",
        summary: "Topo WS+Apps + barra inferior nativa soberano-cockpit-bar-rs",
        location: BarLocation::Top,
        rounding: Rounding::None,
        button_rounding: Rounding::None,
        button_group_rounding: Rounding::None,
        bar_overrides: &[
            ("scale", "0.94"), ("inset-edge", "0.22"), ("inset-ends", "0.35"),
            ("padding", "0.12"), ("padding-ends", "0.25"), ("module-gap", "0.4"),
            ("bg", "\"transparent\""), ("background-opacity", "0"),
            ("border-location", "\"none\""), ("border-width", "0"),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-background", "\"bg-surface\""), ("button-group-opacity", "98"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
            ("button-group-border-color", "\"border-accent\""),
            ("button-group-padding", "0.15"), ("button-group-module-gap", "0.25"),
            ("button-icon-size", "0.95"), ("button-icon-padding", "0.45"),
            ("button-label-size", "0.9"), ("button-label-padding", "0.6"),
        ],
        layout: L_COCKPIT_TOP,
        modules: M_TACTICAL_BLOCKS,
        hypr: HyprPreset { gaps_in: 3, gaps_out: "{ top = 6, right = 6, bottom = 6, left = 6 }", rounding: 0, border_size: 3, border_angle: 45, inactive_opacity: 0.95, blur_enabled: true, blur_size: 3, blur_passes: 1, blur_xray: false },
        scss_partial: "rog",
        hud_companion: HudCompanion::CockpitBar,
    },
    PresetSpec {
        id: 19,
        short_name: "Drafting Title-Block",
        title: "Drafting Title-Block",
        summary: "Carimbo técnico CAD na base + régua soberano-draft-ruler-rs no topo",
        location: BarLocation::Bottom,
        rounding: Rounding::None,
        button_rounding: Rounding::None,
        button_group_rounding: Rounding::None,
        bar_overrides: &[
            ("scale", "0.90"), ("inset-edge", "0.80"), ("inset-ends", "1.15"),
            ("padding", "0.22"), ("padding-ends", "0.28"), ("module-gap", "0.45"),
            ("bg", "\"bg-surface\""), ("background-opacity", "64"),
            ("border-location", "\"all\""), ("border-width", "1"), ("border-color", "\"border-accent\""),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-bg-opacity", "0"), ("button-group-background", "\"transparent\""),
            ("button-group-opacity", "0"), ("button-group-border-location", "\"none\""),
            ("button-group-border-width", "0"), ("button-group-border-color", "\"border-subtle\""),
            ("button-group-padding", "0.0"), ("button-group-module-gap", "0.0"),
            ("button-icon-size", "0.95"), ("button-icon-padding", "0.35"),
            ("button-label-size", "0.88"), ("button-label-padding", "0.38"),
        ],
        layout: L_TITLE_BLOCK,
        modules: M_TITLE_BLOCK,
        hypr: HyprPreset { gaps_in: 4, gaps_out: "{ top = 10, right = 18, bottom = 10, left = 18 }", rounding: 0, border_size: 1, border_angle: 0, inactive_opacity: 0.96, blur_enabled: true, blur_size: 5, blur_passes: 2, blur_xray: false },
        scss_partial: "blueprint",
        hud_companion: HudCompanion::DraftRuler,
    },
    PresetSpec {
        id: 20,
        short_name: "Portal C-137",
        title: "Portal C-137 Lab Capsules",
        summary: "Cápsulas assimétricas C1..C9 + Portal Gun HUD inferior",
        location: BarLocation::Top,
        rounding: Rounding::None,
        button_rounding: Rounding::Lg,
        button_group_rounding: Rounding::Lg,
        bar_overrides: &[
            ("scale", "0.94"), ("inset-edge", "0.38"), ("inset-ends", "0.52"),
            ("padding", "0.14"), ("padding-ends", "0.24"), ("module-gap", "0.55"),
            ("bg", "\"transparent\""), ("background-opacity", "0"),
            ("border-location", "\"none\""), ("border-width", "0"),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-background", "\"bg-surface\""), ("button-group-opacity", "93"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
            ("button-group-border-color", "\"border-accent\""),
            ("button-group-padding", "0.22"), ("button-group-module-gap", "0.32"),
            ("button-icon-size", "0.96"), ("button-icon-padding", "0.46"),
            ("button-label-size", "0.90"), ("button-label-padding", "0.52"),
        ],
        layout: L_PORTAL,
        modules: M_PORTAL,
        hypr: HyprPreset { gaps_in: 6, gaps_out: "{ top = 12, right = 12, bottom = 10, left = 12 }", rounding: 12, border_size: 2, border_angle: 135, inactive_opacity: 0.93, blur_enabled: true, blur_size: 6, blur_passes: 2, blur_xray: false },
        scss_partial: "portal",
        hud_companion: HudCompanion::ThemeHud("portal"),
    },
    PresetSpec {
        id: 21,
        short_name: "Altar Hermético",
        title: "Occult Sanctum Arch",
        summary: "Ilhas góticas + Cuneiforme Sumério 𒁹..𒐝 + Oraculum HUD",
        location: BarLocation::Top,
        rounding: Rounding::Lg,
        button_rounding: Rounding::Lg,
        button_group_rounding: Rounding::Lg,
        bar_overrides: &[
            ("scale", "0.94"), ("inset-edge", "0.45"), ("inset-ends", "1.2"),
            ("padding", "0.14"), ("padding-ends", "0.25"), ("module-gap", "0.55"),
            ("bg", "\"transparent\""), ("background-opacity", "0"),
            ("border-location", "\"none\""), ("border-width", "0"), ("border-color", "\"border-accent\""),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-background", "\"bg-surface\""), ("button-group-opacity", "94"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
            ("button-group-border-color", "\"border-accent\""),
            ("button-group-padding", "0.24"), ("button-group-module-gap", "0.30"),
            ("button-icon-size", "0.95"), ("button-icon-padding", "0.44"),
            ("button-label-size", "0.88"), ("button-label-padding", "0.50"),
        ],
        layout: L_BAPHOMET,
        modules: M_BAPHOMET,
        hypr: HyprPreset { gaps_in: 5, gaps_out: "{ top = 12, right = 14, bottom = 10, left = 14 }", rounding: 8, border_size: 2, border_angle: 90, inactive_opacity: 0.94, blur_enabled: true, blur_size: 5, blur_passes: 2, blur_xray: false },
        scss_partial: "baphomet",
        hud_companion: HudCompanion::ThemeHud("baphomet"),
    },
    PresetSpec {
        id: 22,
        short_name: "Observatório Chronos",
        title: "Chronos Astrolabe Base",
        summary: "Observatório inferior + Romanos I..IX + Meridiano GMST no topo",
        location: BarLocation::Bottom,
        rounding: Rounding::Lg,
        button_rounding: Rounding::Lg,
        button_group_rounding: Rounding::Lg,
        bar_overrides: &[
            ("scale", "0.94"), ("inset-edge", "0.45"), ("inset-ends", "1.2"),
            ("padding", "0.14"), ("padding-ends", "0.24"), ("module-gap", "0.55"),
            ("bg", "\"transparent\""), ("background-opacity", "0"),
            ("border-location", "\"none\""), ("border-width", "0"), ("border-color", "\"border-accent\""),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-background", "\"bg-surface\""), ("button-group-opacity", "94"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
            ("button-group-border-color", "\"border-accent\""),
            ("button-group-padding", "0.24"), ("button-group-module-gap", "0.30"),
            ("button-icon-size", "0.95"), ("button-icon-padding", "0.44"),
            ("button-label-size", "0.88"), ("button-label-padding", "0.50"),
        ],
        layout: L_CHRONOS,
        modules: M_CHRONOS,
        hypr: HyprPreset { gaps_in: 5, gaps_out: "{ top = 10, right = 14, bottom = 12, left = 14 }", rounding: 10, border_size: 2, border_angle: 45, inactive_opacity: 0.94, blur_enabled: true, blur_size: 5, blur_passes: 2, blur_xray: false },
        scss_partial: "chronos",
        hud_companion: HudCompanion::ThemeHud("chronos"),
    },
    PresetSpec {
        id: 23,
        short_name: "Escopo Radar Sonar",
        title: "Radar Sonar Scope",
        summary: "Topo abissal tático + Azimutes 01°..09° + Osciloscópio base",
        location: BarLocation::Top,
        rounding: Rounding::None,
        button_rounding: Rounding::Sm,
        button_group_rounding: Rounding::Sm,
        bar_overrides: &[
            ("scale", "0.94"), ("inset-edge", "0.0"), ("inset-ends", "0.0"),
            ("padding", "0.20"), ("padding-ends", "0.42"), ("module-gap", "0.42"),
            ("bg", "\"bg-surface\""), ("background-opacity", "95"),
            ("border-location", "\"bottom\""), ("border-width", "2"), ("border-color", "\"border-accent\""),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-background", "\"bg-surface\""), ("button-group-opacity", "88"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
            ("button-group-border-color", "\"border-accent\""),
            ("button-group-padding", "0.18"), ("button-group-module-gap", "0.28"),
            ("button-icon-size", "0.95"), ("button-icon-padding", "0.40"),
            ("button-label-size", "0.88"), ("button-label-padding", "0.46"),
        ],
        layout: L_SONAR,
        modules: M_SONAR,
        hypr: HyprPreset { gaps_in: 4, gaps_out: "{ top = 8, right = 10, bottom = 10, left = 10 }", rounding: 2, border_size: 2, border_angle: 0, inactive_opacity: 0.92, blur_enabled: true, blur_size: 4, blur_passes: 2, blur_xray: false },
        scss_partial: "sonar",
        hud_companion: HudCompanion::ThemeHud("sonar"),
    },
    PresetSpec {
        id: 24,
        short_name: "Trilho Origami",
        title: "Origami Paper Rail",
        summary: "Trilho vertical esquerdo ①..⑨ + fita dobrada na borda direita",
        location: BarLocation::Left,
        rounding: Rounding::None,
        button_rounding: Rounding::None,
        button_group_rounding: Rounding::None,
        bar_overrides: &[
            ("scale", "0.80"), ("inset-edge", "0.2"), ("inset-ends", "0.45"),
            ("padding", "0.14"), ("padding-ends", "0.35"), ("module-gap", "0.26"),
            ("bg", "\"bg-surface\""), ("background-opacity", "94"),
            ("border-location", "\"all\""), ("border-width", "1"), ("border-color", "\"border-accent\""),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-border-location", "\"none\""),
            ("button-icon-size", "1.05"), ("button-icon-padding", "0.40"), ("button-label-size", "0.76"),
        ],
        layout: L_ORIGAMI,
        modules: M_ORIGAMI,
        hypr: HyprPreset { gaps_in: 6, gaps_out: "{ top = 12, right = 10, bottom = 12, left = 10 }", rounding: 0, border_size: 2, border_angle: 135, inactive_opacity: 0.95, blur_enabled: false, blur_size: 3, blur_passes: 1, blur_xray: false },
        scss_partial: "origami",
        hud_companion: HudCompanion::ThemeHud("origami"),
    },
    PresetSpec {
        id: 25,
        short_name: "Deck Synthwave Tape",
        title: "Synthwave Tape Deck",
        summary: "Deck Hi-Fi inferior A1..A9 + VU-meters PipeWire no topo",
        location: BarLocation::Bottom,
        rounding: Rounding::Sm,
        button_rounding: Rounding::Sm,
        button_group_rounding: Rounding::Sm,
        bar_overrides: &[
            ("scale", "0.94"), ("inset-edge", "0.42"), ("inset-ends", "1.0"),
            ("padding", "0.14"), ("padding-ends", "0.22"), ("module-gap", "0.52"),
            ("bg", "\"transparent\""), ("background-opacity", "0"),
            ("border-location", "\"none\""), ("border-width", "0"), ("border-color", "\"border-accent\""),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-background", "\"bg-surface\""), ("button-group-opacity", "95"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
            ("button-group-border-color", "\"border-accent\""),
            ("button-group-padding", "0.22"), ("button-group-module-gap", "0.30"),
            ("button-icon-size", "0.95"), ("button-icon-padding", "0.42"),
            ("button-label-size", "0.88"), ("button-label-padding", "0.48"),
        ],
        layout: L_TAPE,
        modules: M_TAPE,
        hypr: HyprPreset { gaps_in: 5, gaps_out: "{ top = 10, right = 12, bottom = 12, left = 12 }", rounding: 6, border_size: 2, border_angle: 90, inactive_opacity: 0.92, blur_enabled: true, blur_size: 6, blur_passes: 2, blur_xray: false },
        scss_partial: "tape",
        hud_companion: HudCompanion::ThemeHud("tape"),
    },
    PresetSpec {
        id: 26,
        short_name: "Santuário Biolum",
        title: "Biolum Reef Membrane",
        summary: "Bolhas orgânicas no topo α..ι + filamentos abissais na base",
        location: BarLocation::Top,
        rounding: Rounding::Full,
        button_rounding: Rounding::Full,
        button_group_rounding: Rounding::Lg,
        bar_overrides: &[
            ("scale", "0.94"), ("inset-edge", "0.46"), ("inset-ends", "1.3"),
            ("padding", "0.14"), ("padding-ends", "0.26"), ("module-gap", "0.58"),
            ("bg", "\"transparent\""), ("background-opacity", "0"),
            ("border-location", "\"none\""), ("border-width", "0"), ("border-color", "\"border-accent\""),
            ("shadow", "\"none\""), ("button-variant", "\"basic\""),
            ("button-border-location", "\"none\""), ("button-border-width", "0"),
            ("button-group-background", "\"bg-surface\""), ("button-group-opacity", "86"),
            ("button-group-border-location", "\"all\""), ("button-group-border-width", "1"),
            ("button-group-border-color", "\"border-accent\""),
            ("button-group-padding", "0.24"), ("button-group-module-gap", "0.32"),
            ("button-icon-size", "0.96"), ("button-icon-padding", "0.44"),
            ("button-label-size", "0.90"), ("button-label-padding", "0.50"),
        ],
        layout: L_BIOLUM,
        modules: M_BIOLUM,
        hypr: HyprPreset { gaps_in: 7, gaps_out: "{ top = 12, right = 14, bottom = 10, left = 14 }", rounding: 16, border_size: 2, border_angle: 45, inactive_opacity: 0.90, blur_enabled: true, blur_size: 7, blur_passes: 3, blur_xray: false },
        scss_partial: "biolum",
        hud_companion: HudCompanion::ThemeHud("biolum"),
    },
];

// ============================================================================
// All 23 Unified Soberano Theme Bundles
// ============================================================================

pub const THEMES: &[ThemeSpec] = &[
    ThemeSpec { id: 1, name: "Nordic Slate", tagline: "Chips Sóbrio • Neutral • Fast-Snappy", wallpaper_file: "Mountain.webp", wayle_preset: 2, matugen_scheme: "neutral", matugen_contrast: "0.05", anim_profile: "1. Fast-Snappy", kitty_opacity: "0.90", shader: "off", icon_theme: "Tela-nord-dark", sound_slug: "nordic-slate", dash_icon: "cm-theme-nordic-symbolic", cursor_theme: "Soberano-Nordic", aliases: &["nordic", "slate"] },
    ThemeSpec { id: 2, name: "Cyberpunk Glow", tagline: "Cyber-Deck + HUD • Vibrant • Cyberpunk", wallpaper_file: "City-Rainy-Night.webp", wayle_preset: 3, matugen_scheme: "vibrant", matugen_contrast: "0.20", anim_profile: "1. Fast-Snappy", kitty_opacity: "0.82", shader: "cyberpunk", icon_theme: "Tela-purple-dark", sound_slug: "cyberpunk-glow", dash_icon: "cm-theme-cyberpunk-symbolic", cursor_theme: "Soberano-Cyberpunk", aliases: &["cyberpunk", "cyber"] },
    ThemeSpec { id: 3, name: "Catppuccin Velvet", tagline: "Pílula Aveludada • Tonal-Spot • Soft-Bloom", wallpaper_file: "Pastel-Window.webp", wayle_preset: 1, matugen_scheme: "tonal-spot", matugen_contrast: "0.0", anim_profile: "4. Cozy-Cinematic", kitty_opacity: "0.88", shader: "soft-bloom", icon_theme: "Tela-dracula-dark", sound_slug: "catppuccin-velvet", dash_icon: "cm-theme-velvet-symbolic", cursor_theme: "Soberano-Velvet", aliases: &["catppuccin", "velvet"] },
    ThemeSpec { id: 4, name: "Japanese Minimalist", tagline: "Shoji + Hanko HUD • Fidelity • Washi-Zen", wallpaper_file: "Bonsai-Plant.webp", wayle_preset: 11, matugen_scheme: "fidelity", matugen_contrast: "0.0", anim_profile: "2. Smooth-Fluid", kitty_opacity: "0.94", shader: "washi-zen", icon_theme: "Adwaita", sound_slug: "japanese-minimalist", dash_icon: "cm-theme-zen-symbolic", cursor_theme: "Soberano-Zen", aliases: &["japan", "japanese", "zen"] },
    ThemeSpec { id: 5, name: "Everforest Mist", tagline: "Ilhas Orgânicas • Content • Cozy-Cinematic", wallpaper_file: "Fog-Forest-Everforest.webp", wayle_preset: 7, matugen_scheme: "content", matugen_contrast: "0.05", anim_profile: "4. Cozy-Cinematic", kitty_opacity: "0.86", shader: "off", icon_theme: "Tela-green-dark", sound_slug: "everforest-mist", dash_icon: "cm-theme-everforest-symbolic", cursor_theme: "Soberano-Everforest", aliases: &["everforest", "mist"] },
    ThemeSpec { id: 6, name: "Crimson Eclipse", tagline: "Corona HUD 0px • Expressive • Eclipse-Corona", wallpaper_file: "Red_Eclipse.webp", wayle_preset: 17, matugen_scheme: "expressive", matugen_contrast: "0.25", anim_profile: "1. Fast-Snappy", kitty_opacity: "0.88", shader: "eclipse-corona", icon_theme: "Tela-red-dark", sound_slug: "crimson-eclipse", dash_icon: "cm-theme-eclipse-symbolic", cursor_theme: "Soberano-Eclipse", aliases: &["crimson", "eclipse"] },
    ThemeSpec { id: 7, name: "Aurora Soundstage", tagline: "CAVA + Spectrum • Rainbow • Vibrance", wallpaper_file: "Northern Lights6.webp", wayle_preset: 8, matugen_scheme: "rainbow", matugen_contrast: "0.12", anim_profile: "2. Smooth-Fluid", kitty_opacity: "0.83", shader: "vibrance", icon_theme: "Fluent-teal-dark", sound_slug: "aurora-soundstage", dash_icon: "cm-theme-aurora-symbolic", cursor_theme: "Soberano-Aurora", aliases: &["aurora", "soundstage"] },
    ThemeSpec { id: 8, name: "Tokyo Sakura", tagline: "Top-Notch Flush • Expressive • Bouncy-Spring", wallpaper_file: "River-Moutains-Cherry-Blosums.webp", wayle_preset: 13, matugen_scheme: "expressive", matugen_contrast: "0.05", anim_profile: "3. Bouncy-Spring", kitty_opacity: "0.87", shader: "soft-bloom", icon_theme: "candy-icons", sound_slug: "tokyo-sakura", dash_icon: "cm-theme-sakura-symbolic", cursor_theme: "Soberano-Sakura", aliases: &["tokyo", "sakura"] },
    ThemeSpec { id: 9, name: "Glassmorphism Frost", tagline: "Cristal Glacial • Vibrant • Frost-Lens", wallpaper_file: "Fantasy-Snow-Valley.webp", wayle_preset: 9, matugen_scheme: "vibrant", matugen_contrast: "0.05", anim_profile: "2. Smooth-Fluid", kitty_opacity: "0.68", shader: "frost-lens", icon_theme: "Fluent-dark", sound_slug: "glassmorphism-frost", dash_icon: "cm-theme-frost-symbolic", cursor_theme: "Soberano-Frost", aliases: &["glass", "frost"] },
    ThemeSpec { id: 10, name: "ROG Cyber-HUD", tagline: "Cockpit ROG Wing • Expressive • Fast-Snappy", wallpaper_file: "Techno-Geek.webp", wayle_preset: 18, matugen_scheme: "expressive", matugen_contrast: "0.22", anim_profile: "1. Fast-Snappy", kitty_opacity: "0.88", shader: "vibrance", icon_theme: "Fluent-red-dark", sound_slug: "rog-cyber-hud", dash_icon: "cm-theme-rog-symbolic", cursor_theme: "Soberano-ROG", aliases: &["rog", "cyber-hud", "armory"] },
    ThemeSpec { id: 11, name: "Swiss Editorial", tagline: "Editorial + Grid • Fidelity • Swiss-Grid", wallpaper_file: "Minimal_Squares.webp", wayle_preset: 14, matugen_scheme: "fidelity", matugen_contrast: "0.05", anim_profile: "2. Smooth-Fluid", kitty_opacity: "0.95", shader: "swiss-grid", icon_theme: "Fluent-grey-dark", sound_slug: "swiss-editorial", dash_icon: "cm-theme-swiss-symbolic", cursor_theme: "Soberano-Swiss", aliases: &["swiss", "editorial"] },
    ThemeSpec { id: 12, name: "Retro Terminal", tagline: "TTY + Scanlines • Neutral • CRT-Retro", wallpaper_file: "Retro - Programmer.webp", wayle_preset: 15, matugen_scheme: "neutral", matugen_contrast: "0.12", anim_profile: "1. Fast-Snappy", kitty_opacity: "0.95", shader: "crt-retro", icon_theme: "breeze-dark", sound_slug: "retro-terminal", dash_icon: "cm-theme-retro-symbolic", cursor_theme: "Soberano-Retro", aliases: &["retro", "terminal", "synth"] },
    ThemeSpec { id: 13, name: "Archipelago Float", tagline: "Trio de Ilhas • Tonal-Spot • Cozy-Cinematic", wallpaper_file: "Abstract - Nature.webp", wayle_preset: 16, matugen_scheme: "tonal-spot", matugen_contrast: "0.05", anim_profile: "4. Cozy-Cinematic", kitty_opacity: "0.85", shader: "off", icon_theme: "Papirus-Dark", sound_slug: "archipelago-float", dash_icon: "cm-theme-archipelago-symbolic", cursor_theme: "Soberano-Archipelago", aliases: &["archipelago", "ilhas"] },
    ThemeSpec { id: 14, name: "macOS Dock", tagline: "Dock Cápsula Base • Vibrant • Bouncy-Spring", wallpaper_file: "sunrise-landscape.webp", wayle_preset: 4, matugen_scheme: "vibrant", matugen_contrast: "0.05", anim_profile: "3. Bouncy-Spring", kitty_opacity: "0.88", shader: "off", icon_theme: "Tela-blue-dark", sound_slug: "macos-dock", dash_icon: "cm-theme-macos-symbolic", cursor_theme: "Soberano-macOS", aliases: &["macos", "dock"] },
    ThemeSpec { id: 15, name: "Stealth Dark", tagline: "Wings P&B + HUD • Neutral • Stealth-Noir", wallpaper_file: "Night monochrome.webp", wayle_preset: 5, matugen_scheme: "neutral", matugen_contrast: "0.0", anim_profile: "5. Instant-Zero", kitty_opacity: "0.98", shader: "stealth-noir", icon_theme: "Tela-black-dark", sound_slug: "stealth-dark", dash_icon: "cm-theme-stealth-symbolic", cursor_theme: "Soberano-Stealth", aliases: &["stealth", "wings", "noir"] },
    ThemeSpec { id: 16, name: "Blueprint Cyanotype", tagline: "Carimbo Prancha • Vibrant • Plotter-Draft", wallpaper_file: "Blueprint-Cyanotype.webp", wayle_preset: 19, matugen_scheme: "vibrant", matugen_contrast: "0.15", anim_profile: "6. Plotter-Draft", kitty_opacity: "0.93", shader: "blueprint", icon_theme: "Tela-blue-dark", sound_slug: "blueprint-cyanotype", dash_icon: "cm-theme-blueprint-symbolic", cursor_theme: "Soberano-Blueprint", aliases: &["blueprint", "cyanotype", "prancha"] },
    ThemeSpec { id: 17, name: "Portal C-137", tagline: "Cápsulas Lab C137 • Vibrant • Portal-Warp", wallpaper_file: "Portal-C137-Lab.webp", wayle_preset: 20, matugen_scheme: "vibrant", matugen_contrast: "0.18", anim_profile: "7. Portal-Warp", kitty_opacity: "0.86", shader: "portal-c137", icon_theme: "Tela-green-dark", sound_slug: "portal-c137", dash_icon: "cm-theme-portal-symbolic", cursor_theme: "Soberano-Portal", aliases: &["portal", "rick", "morty", "c137", "c-137"] },
    ThemeSpec { id: 18, name: "Baphomet Sigil", tagline: "Altar Hermético • Fidelity • Ritual-Flame", wallpaper_file: "Baphomet-Sanctum.webp", wayle_preset: 21, matugen_scheme: "fidelity", matugen_contrast: "0.18", anim_profile: "8. Ritual-Flame", kitty_opacity: "0.90", shader: "baphomet-sigil", icon_theme: "Tela-red-dark", sound_slug: "baphomet-sigil", dash_icon: "cm-theme-baphomet-symbolic", cursor_theme: "Soberano-Baphomet", aliases: &["baphomet", "sigil", "occult", "sanctum", "altar"] },
    ThemeSpec { id: 19, name: "Chronos Astrolabe", tagline: "Observatório Base • Fidelity • Horology-Tick", wallpaper_file: "Chronos-Astrolabe.webp", wayle_preset: 22, matugen_scheme: "fidelity", matugen_contrast: "0.14", anim_profile: "9. Horology-Tick", kitty_opacity: "0.90", shader: "chronos-astrolabe", icon_theme: "Tela-yellow-dark", sound_slug: "chronos-astrolabe", dash_icon: "cm-theme-chronos-symbolic", cursor_theme: "Soberano-Chronos", aliases: &["chronos", "astrolabe", "horology"] },
    ThemeSpec { id: 20, name: "Radar Sonar", tagline: "Escopo Abissal • Vibrant • Sonar-Sweep", wallpaper_file: "Radar-Sonar.webp", wayle_preset: 23, matugen_scheme: "vibrant", matugen_contrast: "0.18", anim_profile: "10. Sonar-Sweep", kitty_opacity: "0.88", shader: "radar-sonar", icon_theme: "Fluent-teal-dark", sound_slug: "radar-sonar", dash_icon: "cm-theme-sonar-symbolic", cursor_theme: "Soberano-Sonar", aliases: &["radar", "sonar", "ppi"] },
    ThemeSpec { id: 21, name: "Origami Paper", tagline: "Trilho Dobrado • Fidelity • Origami-Fold", wallpaper_file: "Origami-Paper.webp", wayle_preset: 24, matugen_scheme: "fidelity", matugen_contrast: "0.10", anim_profile: "11. Origami-Fold", kitty_opacity: "0.93", shader: "origami-paper", icon_theme: "Tela-orange-dark", sound_slug: "origami-paper", dash_icon: "cm-theme-origami-symbolic", cursor_theme: "Soberano-Origami", aliases: &["origami", "paper", "dobrado"] },
    ThemeSpec { id: 22, name: "Synthwave Tape", tagline: "Deck Hi-Fi VU • Expressive • Analog-Glide", wallpaper_file: "Synthwave-Tape.webp", wayle_preset: 25, matugen_scheme: "expressive", matugen_contrast: "0.18", anim_profile: "12. Analog-Glide", kitty_opacity: "0.86", shader: "synthwave-tape", icon_theme: "Tela-purple-dark", sound_slug: "synthwave-tape", dash_icon: "cm-theme-tape-symbolic", cursor_theme: "Soberano-Tape", aliases: &["synthwave", "tape", "cassette", "vu"] },
    ThemeSpec { id: 23, name: "Biolum Reef", tagline: "Santuário Abissal • Rainbow • Bio-Drift", wallpaper_file: "Biolum-Reef.webp", wayle_preset: 26, matugen_scheme: "rainbow", matugen_contrast: "0.14", anim_profile: "13. Bio-Drift", kitty_opacity: "0.84", shader: "biolum-reef", icon_theme: "Tela-blue-dark", sound_slug: "biolum-reef", dash_icon: "cm-theme-biolum-symbolic", cursor_theme: "Soberano-Biolum", aliases: &["biolum", "reef", "abyss"] },
];

pub fn resolve_theme(selector: &str) -> Option<&'static ThemeSpec> {
    let clean = selector
        .trim()
        .trim_start_matches("👉")
        .trim();
    let first = clean.split_whitespace().next().unwrap_or("");
    if let Ok(id) = first.parse::<u8>() {
        if let Some(t) = THEMES.iter().find(|t| t.id == id) {
            return Some(t);
        }
    }
    let low = clean.to_ascii_lowercase();
    THEMES.iter().find(|t| {
        t.name.to_ascii_lowercase().contains(&low)
            || t.sound_slug == low
            || t.aliases.iter().any(|a| low.contains(a))
    })
}

pub fn resolve_preset(selector: &str) -> Option<&'static PresetSpec> {
    let clean = selector
        .trim()
        .trim_start_matches("👉")
        .trim();
    let first = clean.split_whitespace().next().unwrap_or("");
    if let Ok(id) = first.parse::<u8>() {
        if let Some(p) = PRESETS.iter().find(|p| p.id == id) {
            return Some(p);
        }
    }
    let low = clean.to_ascii_lowercase();
    PRESETS.iter().find(|p| {
        p.title.to_ascii_lowercase().contains(&low)
            || p.short_name.to_ascii_lowercase().contains(&low)
            || p.scss_partial == low
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_23_themes_and_26_presets_are_contiguous_and_linked() {
        assert_eq!(THEMES.len(), 23);
        assert_eq!(PRESETS.len(), 26);
        for (idx, t) in THEMES.iter().enumerate() {
            assert_eq!(t.id as usize, idx + 1);
            assert!(
                PRESETS.iter().any(|p| p.id == t.wayle_preset),
                "Theme {} references missing preset {}",
                t.id,
                t.wayle_preset
            );
        }
        for (idx, p) in PRESETS.iter().enumerate() {
            assert_eq!(p.id as usize, idx + 1);
        }
    }

    #[test]
    fn wayle_071_invariant_no_systray_inside_bar_groups() {
        // Wayle 0.7.1 collapses any `{ name = "...", modules = [...] }` group to 0px
        // when systray is inside its `modules = [...]` array and zero tray icons exist.
        for p in PRESETS {
            let mut rest = p.layout;
            while let Some(pos) = rest.find("modules = [") {
                let after = &rest[pos + "modules = [".len()..];
                let mut depth = 1usize;
                let mut end = after.len();
                for (i, ch) in after.char_indices() {
                    match ch {
                        '[' => depth += 1,
                        ']' => {
                            depth -= 1;
                            if depth == 0 {
                                end = i;
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                let inner = &after[..end];
                assert!(
                    !inner.contains("\"systray\""),
                    "Preset {} ({}) places systray inside a bar group modules array: [{}]",
                    p.id,
                    p.title,
                    inner
                );
                rest = &after[end..];
            }
        }
    }

    #[test]
    fn resolve_theme_handles_ids_names_and_aliases() {
        assert_eq!(resolve_theme("19").unwrap().name, "Chronos Astrolabe");
        assert_eq!(resolve_theme("23").unwrap().name, "Biolum Reef");
        assert_eq!(resolve_theme("origami").unwrap().id, 21);
        assert_eq!(resolve_theme("👉 18 — Baphomet Sigil").unwrap().id, 18);
        assert!(resolve_theme("999").is_none());
    }
}
