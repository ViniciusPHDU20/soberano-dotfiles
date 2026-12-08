use gtk4::prelude::*;
use gtk4::{Box as GtkBox, DrawingArea, Grid, Label, Orientation, Widget};
use std::cell::RefCell;
use std::rc::Rc;

use crate::cairo_art::{
    draw_aurora_spectrum_canvas, draw_baphomet_altar_canvas, draw_biolum_reef_canvas,
    draw_blueprint_cad_canvas, draw_contour_canvas, draw_corona_orbital_canvas,
    draw_cyber_deck_canvas, draw_horology_astrolabe_canvas, draw_origami_tessellation_canvas,
    draw_portal_fluid_tube_canvas, draw_radar_ppi_canvas, draw_retro_sparkline_canvas,
    draw_rings_trio_canvas, draw_sakura_canopy_canvas, draw_swiss_poster_pillar,
    draw_tape_deck_vu_canvas, draw_zen_hanko_canvas,
};
use crate::metrics::LiveTelemetry;
use crate::widgets::{build_av_card, build_header_row, make_stat_box, DashControls};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DashArchetype {
    NordicFjord,
    CyberDeck,
    VelvetLounge,
    ZenShoji,
    EverforestGrove,
    CoronaOrbital,
    AudioConsole,
    SakuraPavilion,
    FrostCluster,
    RogArmory,
    SwissPoster,
    RetroTui,
    ArchipelagoCluster,
    MacosControlCenter,
    StealthRibbon,
    BlueprintCAD,
    PortalLab,
    OccultSanctum,
    HorologyBench,
    RadarConsole,
    OrigamiStudio,
    TapeDeck,
    BioSanctuary,
}

#[derive(Clone, Copy)]
pub struct ThemeMeta {
    pub id: u8,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub icon_file: &'static str,
    pub archetype: DashArchetype,
}

pub fn theme_meta(id: u8) -> ThemeMeta {
    match id {
        1 => ThemeMeta {
            id: 1,
            name: "Nordic Slate",
            subtitle: "FIORDES & ARDÓSIA • MODO SÓBRIO",
            icon_file: "cm-theme-nordic-symbolic.svg",
            archetype: DashArchetype::NordicFjord,
        },
        2 => ThemeMeta {
            id: 2,
            name: "Cyberpunk Glow",
            subtitle: "SYS // NIGHT CITY OVERRIDE",
            icon_file: "cm-theme-cyberpunk-symbolic.svg",
            archetype: DashArchetype::CyberDeck,
        },
        3 => ThemeMeta {
            id: 3,
            name: "Catppuccin Velvet",
            subtitle: "Suave • Tonal Spot • Conforto",
            icon_file: "cm-theme-velvet-symbolic.svg",
            archetype: DashArchetype::VelvetLounge,
        },
        4 => ThemeMeta {
            id: 4,
            name: "Japanese Minimalist",
            subtitle: "和 • WABI-SABI ZEN",
            icon_file: "cm-theme-zen-symbolic.svg",
            archetype: DashArchetype::ZenShoji,
        },
        5 => ThemeMeta {
            id: 5,
            name: "Everforest Mist",
            subtitle: "NÉVOA ORGÂNICA • REPOUSO",
            icon_file: "cm-theme-everforest-symbolic.svg",
            archetype: DashArchetype::EverforestGrove,
        },
        6 => ThemeMeta {
            id: 6,
            name: "Crimson Eclipse",
            subtitle: "OPS // ECLIPSE TÁTICO",
            icon_file: "cm-theme-eclipse-symbolic.svg",
            archetype: DashArchetype::CoronaOrbital,
        },
        7 => ThemeMeta {
            id: 7,
            name: "Aurora Soundstage",
            subtitle: "Espectro Boreal & Áudio",
            icon_file: "cm-theme-aurora-symbolic.svg",
            archetype: DashArchetype::AudioConsole,
        },
        8 => ThemeMeta {
            id: 8,
            name: "Tokyo Sakura",
            subtitle: "Sakura Spring • Expressivo",
            icon_file: "cm-theme-sakura-symbolic.svg",
            archetype: DashArchetype::SakuraPavilion,
        },
        9 => ThemeMeta {
            id: 9,
            name: "Glassmorphism Frost",
            subtitle: "Cristal Glacial • Vidro Fosco",
            icon_file: "cm-theme-frost-symbolic.svg",
            archetype: DashArchetype::FrostCluster,
        },
        10 => ThemeMeta {
            id: 10,
            name: "ROG Cyber-HUD",
            subtitle: "ARMORY // TELEMETRIA DUAL-WING",
            icon_file: "cm-theme-rog-symbolic.svg",
            archetype: DashArchetype::RogArmory,
        },
        11 => ThemeMeta {
            id: 11,
            name: "Swiss Editorial",
            subtitle: "GRADE TIPOGRÁFICA • EDIÇÃO 11",
            icon_file: "cm-theme-swiss-symbolic.svg",
            archetype: DashArchetype::SwissPoster,
        },
        12 => ThemeMeta {
            id: 12,
            name: "Retro Terminal",
            subtitle: "[ MAINFRAME // SOBERANO-TTY ]",
            icon_file: "cm-theme-retro-symbolic.svg",
            archetype: DashArchetype::RetroTui,
        },
        13 => ThemeMeta {
            id: 13,
            name: "Archipelago Float",
            subtitle: "Ilhas Flutuantes • Espaço Livre",
            icon_file: "cm-theme-archipelago-symbolic.svg",
            archetype: DashArchetype::ArchipelagoCluster,
        },
        14 => ThemeMeta {
            id: 14,
            name: "macOS Dock",
            subtitle: "Central de Controle",
            icon_file: "cm-theme-macos-symbolic.svg",
            archetype: DashArchetype::MacosControlCenter,
        },
        15 => ThemeMeta {
            id: 15,
            name: "Stealth Dark",
            subtitle: "[ NOIR // ZERO DISTRAÇÕES ]",
            icon_file: "cm-theme-stealth-symbolic.svg",
            archetype: DashArchetype::StealthRibbon,
        },
        16 => ThemeMeta {
            id: 16,
            name: "Blueprint Cyanotype",
            subtitle: "FOLHA SOB-016 // ESCALA 1:1",
            icon_file: "cm-theme-blueprint-symbolic.svg",
            archetype: DashArchetype::BlueprintCAD,
        },
        17 => ThemeMeta {
            id: 17,
            name: "Portal C-137",
            subtitle: "BANCADA GARAGEM // FLUIDO PORTAL GUN",
            icon_file: "cm-theme-portal-symbolic.svg",
            archetype: DashArchetype::PortalLab,
        },
        18 => ThemeMeta {
            id: 18,
            name: "Baphomet Sigil",
            subtitle: "SOLVE ET COAGULA // ORACULUM HERMETICUM",
            icon_file: "cm-theme-baphomet-symbolic.svg",
            archetype: DashArchetype::OccultSanctum,
        },
        19 => ThemeMeta {
            id: 19,
            name: "Chronos Astrolabe",
            subtitle: "OBSERVATÓRIO HOROLÓGICO // MERIDIANO SIDERAL",
            icon_file: "cm-theme-chronos-symbolic.svg",
            archetype: DashArchetype::HorologyBench,
        },
        20 => ThemeMeta {
            id: 20,
            name: "Radar Sonar",
            subtitle: "SONAR ABISSAL // TELEMETRIA PPI",
            icon_file: "cm-theme-sonar-symbolic.svg",
            archetype: DashArchetype::RadarConsole,
        },
        21 => ThemeMeta {
            id: 21,
            name: "Origami Paper",
            subtitle: "ARQUITETURA DOBRADA // PROPORÇÃO ÁUREA",
            icon_file: "cm-theme-origami-symbolic.svg",
            archetype: DashArchetype::OrigamiStudio,
        },
        22 => ThemeMeta {
            id: 22,
            name: "Synthwave Tape",
            subtitle: "MASTERING DECK // VU ANALÓGICO HI-FI",
            icon_file: "cm-theme-tape-symbolic.svg",
            archetype: DashArchetype::TapeDeck,
        },
        23 => ThemeMeta {
            id: 23,
            name: "Biolum Reef",
            subtitle: "SANTUÁRIO ABISSAL // PULSO BIOLUMINESCENTE",
            icon_file: "cm-theme-biolum-symbolic.svg",
            archetype: DashArchetype::BioSanctuary,
        },
        _ => ThemeMeta {
            id: 1,
            name: "Soberano",
            subtitle: "Painel do Sistema",
            icon_file: "cm-beastie-symbolic.svg",
            archetype: DashArchetype::NordicFjord,
        },
    }
}

pub fn build_css(meta: ThemeMeta, colors_css: &str) -> String {
    let (
        shell_bg,
        shell_border,
        shell_bw,
        shell_radius,
        card_bg,
        card_border,
        card_radius,
        btn_radius,
        font_family,
        title_transform,
    ) = match meta.archetype {
        DashArchetype::NordicFjord => (
            "alpha(@window_bg_color, 0.95)",
            "alpha(@accent_color, 0.42)",
            1,
            8,
            "alpha(@card_bg_color, 0.46)",
            "alpha(@window_fg_color, 0.12)",
            6,
            6,
            "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            "none",
        ),
        DashArchetype::CyberDeck => (
            "alpha(@window_bg_color, 0.96)",
            "alpha(@accent_color, 0.78)",
            2,
            0,
            "alpha(@card_bg_color, 0.62)",
            "alpha(@accent_color, 0.28)",
            0,
            0,
            "'JetBrainsMono Nerd Font', monospace",
            "uppercase",
        ),
        DashArchetype::RogArmory => (
            "alpha(@window_bg_color, 0.96)",
            "alpha(@accent_color, 0.85)",
            2,
            0,
            "alpha(@card_bg_color, 0.66)",
            "alpha(@accent_color, 0.34)",
            0,
            0,
            "'JetBrainsMono Nerd Font', monospace",
            "uppercase",
        ),
        DashArchetype::CoronaOrbital => (
            "alpha(@window_bg_color, 0.95)",
            "alpha(@accent_color, 0.72)",
            2,
            0,
            "alpha(@card_bg_color, 0.56)",
            "alpha(@accent_color, 0.30)",
            0,
            0,
            "'JetBrainsMono Nerd Font', monospace",
            "uppercase",
        ),
        DashArchetype::StealthRibbon => (
            "alpha(@window_bg_color, 0.96)",
            "alpha(@accent_color, 0.36)",
            1,
            0,
            "alpha(@card_bg_color, 0.80)",
            "alpha(@accent_color, 0.22)",
            0,
            0,
            "'JetBrainsMono Nerd Font', monospace",
            "uppercase",
        ),
        DashArchetype::RetroTui => (
            "alpha(@window_bg_color, 0.97)",
            "@accent_color",
            2,
            0,
            "alpha(@card_bg_color, 0.50)",
            "alpha(@accent_color, 0.36)",
            0,
            0,
            "'JetBrainsMono Nerd Font', monospace",
            "uppercase",
        ),
        DashArchetype::AudioConsole => (
            "alpha(@window_bg_color, 0.91)",
            "alpha(@accent_color, 0.55)",
            1,
            14,
            "alpha(@card_bg_color, 0.58)",
            "alpha(@accent_color, 0.22)",
            10,
            10,
            "'JetBrainsMono Nerd Font', 'Noto Sans', sans-serif",
            "none",
        ),
        DashArchetype::FrostCluster => (
            "alpha(@window_bg_color, 0.82)",
            "alpha(#ffffff, 0.34)",
            1,
            18,
            "alpha(@card_bg_color, 0.48)",
            "alpha(#ffffff, 0.20)",
            14,
            12,
            "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            "none",
        ),
        DashArchetype::ArchipelagoCluster => (
            "alpha(@window_bg_color, 0.88)",
            "alpha(@accent_color, 0.38)",
            1,
            18,
            "alpha(@card_bg_color, 0.52)",
            "alpha(#ffffff, 0.14)",
            14,
            12,
            "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            "none",
        ),
        DashArchetype::VelvetLounge => (
            "alpha(@window_bg_color, 0.92)",
            "alpha(@accent_color, 0.38)",
            1,
            20,
            "alpha(@card_bg_color, 0.62)",
            "alpha(@accent_color, 0.18)",
            14,
            12,
            "'Noto Sans', sans-serif",
            "none",
        ),
        DashArchetype::SakuraPavilion => (
            "alpha(@window_bg_color, 0.90)",
            "alpha(@accent_color, 0.42)",
            1,
            16,
            "alpha(@card_bg_color, 0.54)",
            "alpha(#ffffff, 0.14)",
            12,
            10,
            "'Noto Sans', 'Noto Sans CJK JP', sans-serif",
            "none",
        ),
        DashArchetype::MacosControlCenter => (
            "alpha(@window_bg_color, 0.86)",
            "alpha(#ffffff, 0.20)",
            1,
            20,
            "alpha(@card_bg_color, 0.58)",
            "alpha(#ffffff, 0.13)",
            14,
            12,
            "'SF Pro Display', 'Noto Sans', sans-serif",
            "none",
        ),
        DashArchetype::SwissPoster => (
            "alpha(@window_bg_color, 0.96)",
            "alpha(@window_fg_color, 0.32)",
            1,
            0,
            "alpha(@card_bg_color, 0.44)",
            "alpha(@window_fg_color, 0.16)",
            0,
            0,
            "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            "uppercase",
        ),
        DashArchetype::ZenShoji => (
            "alpha(@window_bg_color, 0.95)",
            "alpha(@window_fg_color, 0.18)",
            1,
            4,
            "alpha(@card_bg_color, 0.46)",
            "alpha(@window_fg_color, 0.10)",
            3,
            3,
            "'Noto Sans', 'Noto Sans CJK JP', sans-serif",
            "none",
        ),
        DashArchetype::EverforestGrove => (
            "alpha(@window_bg_color, 0.94)",
            "alpha(@accent_color, 0.34)",
            1,
            14,
            "alpha(@card_bg_color, 0.48)",
            "alpha(@window_fg_color, 0.10)",
            12,
            10,
            "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            "none",
        ),
        DashArchetype::BlueprintCAD => (
            "alpha(@window_bg_color, 0.95)",
            "alpha(@accent_color, 0.85)",
            2,
            0,
            "alpha(@card_bg_color, 0.50)",
            "alpha(@accent_color, 0.38)",
            0,
            0,
            "'JetBrainsMono Nerd Font', monospace",
            "uppercase",
        ),
        DashArchetype::PortalLab => (
            "alpha(@window_bg_color, 0.94)",
            "alpha(@accent_color, 0.78)",
            2,
            10,
            "alpha(@card_bg_color, 0.66)",
            "alpha(@accent_color, 0.34)",
            8,
            7,
            "'JetBrainsMono Nerd Font', monospace",
            "uppercase",
        ),
        DashArchetype::OccultSanctum => (
            "alpha(@window_bg_color, 0.96)",
            "alpha(@accent_color, 0.80)",
            2,
            2,
            "alpha(@card_bg_color, 0.72)",
            "alpha(@accent_color, 0.34)",
            2,
            2,
            "'JetBrainsMono Nerd Font', monospace",
            "uppercase",
        ),
        DashArchetype::HorologyBench => (
            "alpha(@window_bg_color, 0.95)",
            "alpha(@accent_color, 0.76)",
            2,
            12,
            "alpha(@card_bg_color, 0.60)",
            "alpha(@accent_color, 0.34)",
            8,
            8,
            "'JetBrainsMono Nerd Font', 'Noto Sans', serif",
            "uppercase",
        ),
        DashArchetype::RadarConsole => (
            "alpha(@window_bg_color, 0.96)",
            "alpha(@accent_color, 0.82)",
            2,
            2,
            "alpha(@card_bg_color, 0.64)",
            "alpha(@accent_color, 0.34)",
            2,
            2,
            "'JetBrainsMono Nerd Font', monospace",
            "uppercase",
        ),
        DashArchetype::OrigamiStudio => (
            "alpha(@window_bg_color, 0.95)",
            "alpha(@accent_color, 0.72)",
            2,
            0,
            "alpha(@card_bg_color, 0.56)",
            "alpha(@accent_color, 0.30)",
            0,
            0,
            "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            "uppercase",
        ),
        DashArchetype::TapeDeck => (
            "alpha(@window_bg_color, 0.94)",
            "alpha(@accent_color, 0.78)",
            2,
            6,
            "alpha(@card_bg_color, 0.66)",
            "alpha(@accent_color, 0.36)",
            4,
            4,
            "'JetBrainsMono Nerd Font', monospace",
            "uppercase",
        ),
        DashArchetype::BioSanctuary => (
            "alpha(@window_bg_color, 0.88)",
            "alpha(@accent_color, 0.58)",
            1,
            22,
            "alpha(@card_bg_color, 0.50)",
            "alpha(@accent_color, 0.26)",
            16,
            14,
            "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            "none",
        ),
    };

    let extra_css = match meta.id {
        2 => "
        .dash-shell {
            background-image: repeating-linear-gradient(-45deg, alpha(@accent_color, 0.045) 0px, alpha(@accent_color, 0.045) 4px, transparent 4px, transparent 10px);
            border-top: 3px solid @accent_color;
            outline: 1px solid alpha(@accent_color, 0.28);
            outline-offset: 2px;
        }
        .dash-card { border-left: 3px solid alpha(@accent_color, 0.85); }
        ",
        4 => "
        .dash-shell {
            border-left: 3px solid alpha(@accent_color, 0.85);
            outline: 1px solid alpha(@window_fg_color, 0.12);
            outline-offset: -5px;
        }
        .dash-theme-pill {
            background-color: alpha(@accent_color, 0.92);
            border-color: @accent_color;
            color: @accent_fg_color;
        }
        ",
        6 => "
        .dash-shell {
            background-image: linear-gradient(180deg, alpha(@accent_color, 0.14) 0%, transparent 40%);
            border-top: 3px solid @accent_color;
            outline: 1px solid alpha(@accent_color, 0.32);
            outline-offset: -5px;
        }
        .dash-theme-pill {
            background-color: @accent_color;
            color: @accent_fg_color;
        }
        ",
        7 => "
        .dash-shell {
            background-image: linear-gradient(120deg, alpha(@accent_color, 0.12) 0%, transparent 50%, alpha(@accent_color, 0.08) 100%);
            border-top: 2px solid @accent_color;
            box-shadow: 0 22px 54px rgba(0, 0, 0, 0.60), inset 0 1px 0 rgba(255, 255, 255, 0.20);
        }
        ",
        8 => "
        .dash-shell {
            border-top: none;
            border-top-left-radius: 0px;
            border-top-right-radius: 0px;
            border-bottom-left-radius: 18px;
            border-bottom-right-radius: 18px;
            box-shadow: 0 20px 48px rgba(0, 0, 0, 0.58);
        }
        ",
        9 => "
        .dash-island {
            background-image: linear-gradient(180deg, alpha(@accent_color, 0.14) 0%, transparent 38%);
            box-shadow: 0 18px 42px rgba(0, 0, 0, 0.45), inset 0 1px 0 rgba(255, 255, 255, 0.45);
        }
        ",
        10 => "
        .dash-shell {
            background-image: repeating-linear-gradient(-55deg, alpha(@accent_color, 0.05) 0px, alpha(@accent_color, 0.05) 6px, transparent 6px, transparent 14px);
            border-top: 3px solid @accent_color;
            border-bottom: 2px solid alpha(@accent_color, 0.78);
        }
        .dash-card { border-left: 3px solid @accent_color; }
        ",
        11 => "
        .dash-shell { padding: 0px; }
        .dash-card { border-left: 3px solid @accent_color; }
        .dash-theme-pill {
            background-color: @accent_color;
            color: @accent_fg_color;
            border-radius: 0px;
        }
        ",
        12 => "
        .dash-shell {
            background-image: repeating-linear-gradient(180deg, rgba(0, 0, 0, 0.18) 0px, rgba(0, 0, 0, 0.18) 1px, transparent 1px, transparent 3px);
            outline: 1px solid alpha(@accent_color, 0.36);
            outline-offset: -4px;
        }
        .dash-card { border-style: dashed; }
        ",
        13 => "
        .dash-island {
            box-shadow: 0 16px 38px rgba(0, 0, 0, 0.52), inset 0 1px 0 rgba(255, 255, 255, 0.18);
        }
        ",
        14 | 3 => "
        .dash-shell {
            background-image: linear-gradient(180deg, rgba(255, 255, 255, 0.08) 0%, transparent 30%);
            box-shadow: 0 22px 52px rgba(0, 0, 0, 0.58), inset 0 1px 0 rgba(255, 255, 255, 0.26);
        }
        ",
        15 => "
        .dash-shell { border-top: 2px solid alpha(@accent_color, 0.62); }
        ",
        16 => "
        .dash-shell {
            outline: 1px solid alpha(@accent_color, 0.34);
            outline-offset: -6px;
        }
        .dash-header { border-bottom-style: dashed; }
        ",
        17 => "
        .dash-shell {
            background-image: radial-gradient(circle at 14% 18%, alpha(@accent_color, 0.16), transparent 54%);
            border-bottom: 3px solid @accent_color;
            outline: 1px solid alpha(@accent_color, 0.34);
            outline-offset: 2px;
        }
        .dash-card { border-left: 2px solid alpha(@accent_color, 0.72); }
        ",
        18 => "
        .dash-shell {
            background-image: radial-gradient(circle at 15% 18%, alpha(@accent_color, 0.18), transparent 56%);
            border-bottom: 3px solid @accent_color;
            outline: 1px solid alpha(@accent_color, 0.40);
            outline-offset: -5px;
        }
        .dash-subtitle { color: @accent_color; }
        .dash-theme-pill {
            border-color: alpha(@accent_color, 0.68);
            color: @accent_color;
        }
        .dash-card { border-left: 2px solid alpha(@accent_color, 0.65); }
        ",
        19 => "
        .dash-shell {
            background-image: radial-gradient(circle at 18% 22%, alpha(@accent_color, 0.16), transparent 58%);
            border-top: 3px solid @accent_color;
            outline: 1px solid alpha(@accent_color, 0.38);
            outline-offset: -5px;
        }
        .dash-card { border-top: 2px solid alpha(@accent_color, 0.45); }
        ",
        20 => "
        .dash-shell {
            background-image: repeating-linear-gradient(0deg, alpha(@accent_color, 0.04) 0px, alpha(@accent_color, 0.04) 1px, transparent 1px, transparent 6px);
            border-top: 3px solid @accent_color;
            outline: 1px solid alpha(@accent_color, 0.32);
            outline-offset: 2px;
        }
        .dash-card { border-left: 3px solid alpha(@accent_color, 0.80); }
        ",
        21 => "
        .dash-shell {
            background-image: linear-gradient(135deg, alpha(@accent_color, 0.14) 0%, transparent 44%);
            border-left: 4px solid @accent_color;
            outline: 1px solid alpha(@window_fg_color, 0.16);
            outline-offset: -5px;
        }
        .dash-card { border-bottom: 2px solid alpha(@accent_color, 0.52); }
        ",
        22 => "
        .dash-shell {
            background-image: linear-gradient(180deg, alpha(@accent_color, 0.14) 0%, transparent 32%, alpha(@accent_color, 0.08) 100%);
            border-top: 3px solid @accent_color;
            border-bottom: 2px solid alpha(@accent_color, 0.68);
        }
        .dash-card { border-top: 1px solid alpha(@window_fg_color, 0.18); }
        ",
        23 => "
        .dash-shell {
            background-image: radial-gradient(circle at 80% 18%, alpha(@accent_color, 0.22), transparent 58%);
            box-shadow: 0 22px 54px rgba(0, 0, 0, 0.62), inset 0 1px 0 alpha(@accent_color, 0.32);
        }
        .dash-card {
            background-image: linear-gradient(155deg, alpha(@accent_color, 0.10), transparent 72%);
        }
        ",
        _ => "",
    };

    let ico_radius: i32 = if btn_radius <= 0 { 0 } else { (btn_radius - 3).max(2) };

    format!(
        "{colors_css}
        window {{ background-color: transparent; }}
        .dash-backdrop {{ background-color: transparent; }}
        .dash-shell, .dash-island {{
            background-color: {shell_bg};
            border: {shell_bw}px solid {shell_border};
            border-radius: {shell_radius}px;
            padding: 14px;
            box-shadow: 0 20px 48px rgba(0, 0, 0, 0.56);
            font-family: {font_family};
        }}
        .dash-shell-transparent {{
            background-color: transparent;
            border: none;
            box-shadow: none;
            padding: 0px;
            font-family: {font_family};
        }}
        .dash-header {{
            padding-bottom: 8px;
            border-bottom: 1px solid {card_border};
        }}
        .dash-emblem-wrap {{
            background-image: linear-gradient(155deg, alpha(@accent_color, 0.28), alpha(@accent_color, 0.08));
            background-color: transparent;
            border: 1px solid alpha(@accent_color, 0.50);
            border-top-color: alpha(@window_fg_color, 0.24);
            border-radius: {btn_radius}px;
            padding: 7px;
            box-shadow: inset 0 1px 0 alpha(white, 0.16), 0 4px 12px rgba(0, 0, 0, 0.34);
        }}
        .dash-title {{
            font-size: 14px;
            font-weight: 800;
            color: @window_fg_color;
            text-transform: {title_transform};
        }}
        .dash-subtitle {{
            font-size: 10px;
            font-weight: 700;
            color: @accent_color;
            letter-spacing: 0.4px;
        }}
        .dash-theme-pill {{
            background-image: linear-gradient(180deg, alpha(@accent_color, 0.24), alpha(@accent_color, 0.12));
            background-color: alpha(@accent_color, 0.06);
            border: 1px solid alpha(@accent_color, 0.48);
            border-top-color: alpha(@window_fg_color, 0.22);
            color: @accent_color;
            border-radius: {btn_radius}px;
            padding: 5px 10px;
            font-size: 11px;
            font-weight: 700;
            box-shadow: inset 0 1px 0 alpha(white, 0.14), 0 2px 6px rgba(0, 0, 0, 0.22);
        }}
        .dash-theme-ico {{
            color: inherit;
            font-size: 12px;
        }}
        .dash-theme-lbl {{
            color: inherit;
            font-weight: 700;
        }}
        .dash-theme-pill:hover {{
            background-image: none;
            background-color: @accent_color;
            color: @accent_fg_color;
        }}
        .dash-card {{
            background-color: {card_bg};
            border: 1px solid {card_border};
            border-radius: {card_radius}px;
            padding: 9px 11px;
        }}
        .dash-sec-label {{
            font-size: 10px;
            font-weight: 800;
            color: alpha(@window_fg_color, 0.62);
            letter-spacing: 0.5px;
            text-transform: uppercase;
        }}
        .dash-tile {{
            background-image: linear-gradient(180deg, alpha(@window_fg_color, 0.08), alpha(@window_fg_color, 0.03));
            background-color: transparent;
            border: 1px solid {card_border};
            border-top-color: alpha(@window_fg_color, 0.14);
            border-radius: {btn_radius}px;
            color: @window_fg_color;
            padding: 5px 8px;
            font-size: 11px;
            font-weight: 700;
            box-shadow: inset 0 1px 0 alpha(white, 0.06), 0 2px 5px rgba(0, 0, 0, 0.22);
        }}
        .dash-tile-ico {{
            background-image: linear-gradient(160deg, alpha(@accent_color, 0.24), alpha(@accent_color, 0.10));
            border: 1px solid alpha(@accent_color, 0.34);
            border-radius: {ico_radius}px;
            padding: 2px 5px;
            color: @accent_color;
            font-size: 11.5px;
        }}
        .dash-tile-lbl {{
            color: inherit;
            font-size: 11px;
            font-weight: 700;
        }}
        .dash-tile:hover {{
            background-image: linear-gradient(180deg, alpha(@accent_color, 0.28), alpha(@accent_color, 0.16));
            border-color: @accent_color;
            color: @accent_color;
        }}
        .dash-tile-active {{
            background-image: linear-gradient(180deg, alpha(@accent_color, 0.26), alpha(@accent_color, 0.14));
            border-color: @accent_color;
            color: @accent_color;
        }}
        .dash-tile:hover .dash-tile-ico,
        .dash-tile-active .dash-tile-ico {{
            background-image: none;
            background-color: @accent_color;
            border-color: @accent_color;
            color: @accent_fg_color;
        }}
        .dash-slider {{
            min-width: 108px;
        }}
        .dash-slider trough {{
            min-height: 9px;
            border-radius: {btn_radius}px;
            background-color: alpha(@window_fg_color, 0.14);
        }}
        .dash-slider highlight {{
            min-height: 9px;
            border-radius: {btn_radius}px;
            background-color: @accent_color;
        }}
        .dash-slider slider {{
            min-width: 14px;
            min-height: 14px;
            margin: -3px 0px;
            border-radius: {btn_radius}px;
            background-color: @window_fg_color;
        }}
        .dash-media-title {{
            font-size: 11.5px;
            font-weight: 700;
            color: @window_fg_color;
        }}
        .dash-media-sub {{
            font-size: 10px;
            color: alpha(@window_fg_color, 0.62);
        }}
        .dash-mini-btn {{
            background-image: linear-gradient(180deg, alpha(@window_fg_color, 0.11), alpha(@window_fg_color, 0.04));
            background-color: transparent;
            border: 1px solid {card_border};
            border-top-color: alpha(@window_fg_color, 0.15);
            border-radius: {btn_radius}px;
            color: @window_fg_color;
            padding: 4px 8px;
            font-size: 11.5px;
            font-weight: 700;
            box-shadow: inset 0 1px 0 alpha(white, 0.08);
        }}
        .dash-mini-btn:hover {{
            background-image: none;
            background-color: @accent_color;
            color: @accent_fg_color;
        }}
        .dash-stat-val {{
            font-size: 12px;
            font-weight: 800;
            color: @accent_color;
        }}
        .dash-stat-lbl {{
            font-size: 9.5px;
            color: alpha(@window_fg_color, 0.65);
        }}
        .dash-pwr-btn {{
            background-image: linear-gradient(180deg, alpha(@window_fg_color, 0.08), alpha(@window_fg_color, 0.03));
            background-color: transparent;
            border: 1px solid {card_border};
            border-top-color: alpha(@window_fg_color, 0.14);
            border-radius: {btn_radius}px;
            color: @window_fg_color;
            padding: 5px 5px;
            font-size: 10.5px;
            font-weight: 700;
            box-shadow: inset 0 1px 0 alpha(white, 0.06), 0 2px 4px rgba(0, 0, 0, 0.20);
        }}
        .dash-pwr-ico {{
            background-color: alpha(@window_fg_color, 0.09);
            border: 1px solid alpha(@window_fg_color, 0.14);
            border-radius: {ico_radius}px;
            padding: 2px 4px;
            font-size: 10.5px;
            color: @accent_color;
        }}
        .dash-pwr-lbl {{
            color: inherit;
            font-size: 10.5px;
            font-weight: 700;
        }}
        .dash-pwr-btn:hover {{
            background-image: linear-gradient(180deg, alpha(@accent_color, 0.26), alpha(@accent_color, 0.14));
            border-color: @accent_color;
        }}
        .dash-pwr-btn:hover .dash-pwr-ico {{
            background-color: @accent_color;
            border-color: @accent_color;
            color: @accent_fg_color;
        }}
        .dash-pwr-danger:hover {{
            background-image: linear-gradient(180deg, alpha(@destructive_color, 0.26), alpha(@destructive_color, 0.14));
            border-color: @destructive_color;
            color: @destructive_color;
        }}
        .dash-pwr-danger:hover .dash-pwr-ico {{
            background-color: @destructive_color;
            border-color: @destructive_color;
            color: #ffffff;
        }}
        {extra_css}
        "
    )
}

fn attach_grid(btns: &[gtk4::Button], cols: i32) -> Grid {
    let g = Grid::new();
    g.set_column_spacing(6);
    g.set_row_spacing(6);
    g.set_column_homogeneous(true);
    for (idx, b) in btns.iter().enumerate() {
        g.attach(b, (idx as i32) % cols, (idx as i32) / cols, 1, 1);
    }
    g
}

fn attach_power_row(btns: &[gtk4::Button]) -> GtkBox {
    let row = GtkBox::new(Orientation::Horizontal, 6);
    row.set_homogeneous(true);
    for b in btns {
        row.append(b);
    }
    row
}

fn make_section(title: &str, child: &impl IsA<Widget>) -> GtkBox {
    let card = GtkBox::new(Orientation::Vertical, 6);
    card.add_css_class("dash-card");
    let lbl = Label::new(Some(title));
    lbl.add_css_class("dash-sec-label");
    lbl.set_halign(gtk4::Align::Start);
    card.append(&lbl);
    card.append(child);
    card
}

fn make_canvas(
    width: i32,
    height: i32,
    telemetry: &Rc<RefCell<LiveTelemetry>>,
    draw_fn: impl Fn(&gtk4::cairo::Context, i32, i32, &LiveTelemetry) + 'static,
) -> DrawingArea {
    let da = DrawingArea::new();
    da.set_content_width(width);
    da.set_content_height(height);
    let tel = Rc::clone(telemetry);
    da.set_draw_func(move |_, cr, w, h| {
        draw_fn(cr, w, h, &tel.borrow());
    });
    da
}

pub fn anchor_shell(shell: &GtkBox, meta: ThemeMeta, preset_id: u8) {
    shell.set_hexpand(true);
    shell.set_vexpand(true);
    match preset_id {
        4 => {
            shell.set_halign(gtk4::Align::Center);
            shell.set_valign(gtk4::Align::End);
            shell.set_margin_bottom(68);
        }
        14 => {
            shell.set_halign(gtk4::Align::Start);
            shell.set_valign(gtk4::Align::End);
            shell.set_margin_bottom(50);
            shell.set_margin_start(14);
        }
        19 => {
            shell.set_halign(gtk4::Align::Start);
            shell.set_valign(gtk4::Align::End);
            shell.set_margin_bottom(74);
            shell.set_margin_start(20);
        }
        11 => {
            shell.set_halign(gtk4::Align::Start);
            shell.set_valign(gtk4::Align::Start);
            shell.set_margin_top(16);
            shell.set_margin_start(62);
        }
        6 | 10 | 13 => {
            shell.set_halign(gtk4::Align::Center);
            shell.set_valign(gtk4::Align::Start);
            shell.set_margin_top(if meta.id == 8 { 44 } else { 54 });
        }
        21 => {
            // Centered vertically in the open left sanctum band beside the Baphomet monument
            shell.set_halign(gtk4::Align::Start);
            shell.set_valign(gtk4::Align::Center);
            shell.set_margin_top(38);
            shell.set_margin_start(16);
        }
        22 | 25 => {
            // Bottom floating observatory / mastering deck bars: anchor bottom-left over clean dark space
            shell.set_halign(gtk4::Align::Start);
            shell.set_valign(gtk4::Align::End);
            shell.set_margin_bottom(64);
            shell.set_margin_start(18);
        }
        24 => {
            // Origami Paper left vertical rail: open beside the rail
            shell.set_halign(gtk4::Align::Start);
            shell.set_valign(gtk4::Align::Center);
            shell.set_margin_start(64);
        }
        23 | 26 => {
            // Top Sonar / Biolum bars: open top-left over dark abyssal space
            shell.set_halign(gtk4::Align::Start);
            shell.set_valign(gtk4::Align::Start);
            shell.set_margin_top(54);
            shell.set_margin_start(18);
        }
        _ => {
            shell.set_halign(gtk4::Align::Start);
            shell.set_valign(gtk4::Align::Start);
            shell.set_margin_top(54);
            shell.set_margin_start(14);
        }
    }
}

/// Returns `(shell, hit_regions_for_click_outside, canvases_to_redraw)`
pub fn compose_dashboard(
    meta: ThemeMeta,
    ctrl: &DashControls,
    telemetry: &Rc<RefCell<LiveTelemetry>>,
) -> (GtkBox, Vec<Widget>, Vec<DrawingArea>) {
    let mut canvases = Vec::new();
    let mut hit_regions: Vec<Widget> = Vec::new();

    match meta.archetype {
        DashArchetype::NordicFjord => {
            // Left vertical telemetry sidebar + right main workspace controls
            let shell = GtkBox::new(Orientation::Horizontal, 10);
            shell.add_css_class("dash-shell");
            shell.set_size_request(584, -1);

            let sidebar = GtkBox::new(Orientation::Vertical, 8);
            sidebar.add_css_class("dash-card");
            sidebar.set_size_request(150, -1);
            let s_grid = Grid::new();
            s_grid.set_row_spacing(8);
            s_grid.set_column_spacing(8);
            s_grid.set_column_homogeneous(true);
            s_grid.attach(&make_stat_box(&ctrl.stat_cpu, "CPU"), 0, 0, 1, 1);
            s_grid.attach(&make_stat_box(&ctrl.stat_ram, "MEM"), 1, 0, 1, 1);
            s_grid.attach(&make_stat_box(&ctrl.stat_tmp, "TEMP"), 0, 1, 1, 1);
            s_grid.attach(&make_stat_box(&ctrl.stat_up, "UP"), 1, 1, 1, 1);
            sidebar.append(&s_grid);

            let pwr_v = GtkBox::new(Orientation::Vertical, 4);
            pwr_v.set_vexpand(true);
            pwr_v.set_valign(gtk4::Align::End);
            for b in &ctrl.power_btns {
                pwr_v.append(b);
            }
            sidebar.append(&pwr_v);

            let main_col = GtkBox::new(Orientation::Vertical, 8);
            main_col.set_hexpand(true);
            main_col.append(&build_header_row(meta.name, meta.subtitle, ctrl));
            let da = make_canvas(406, 46, telemetry, |cr, w, h, st| {
                draw_contour_canvas(cr, w, h, st, false);
            });
            canvases.push(da.clone());
            main_col.append(&da);
            main_col.append(&make_section("Atalhos", &attach_grid(&ctrl.launchers, 3)));
            main_col.append(&make_section("Modos", &attach_grid(&ctrl.toggles, 4)));
            main_col.append(&build_av_card(ctrl, true));

            shell.append(&sidebar);
            shell.append(&main_col);
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::CyberDeck => {
            let shell = GtkBox::new(Orientation::Vertical, 10);
            shell.add_css_class("dash-shell");
            shell.set_size_request(588, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let body = GtkBox::new(Orientation::Horizontal, 10);
            let left = GtkBox::new(Orientation::Vertical, 8);
            left.set_size_request(264, -1);

            let da = make_canvas(264, 106, telemetry, move |cr, w, h, st| {
                draw_cyber_deck_canvas(cr, w, h, st, false);
            });
            canvases.push(da.clone());
            left.append(&da);
            left.append(&build_av_card(ctrl, true));

            let right = GtkBox::new(Orientation::Vertical, 8);
            right.set_hexpand(true);
            right.append(&make_section("// ATALHOS & SISTEMAS", &attach_grid(&ctrl.launchers, 2)));
            right.append(&make_section("// MODOS & EFEITOS", &attach_grid(&ctrl.toggles, 2)));

            body.append(&left);
            body.append(&right);
            shell.append(&body);
            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::RogArmory => {
            // Wide Dual-Wing ROG Armory: inline header telemetry -> full-width radar bar -> 3 parallel columns
            let shell = GtkBox::new(Orientation::Vertical, 10);
            shell.add_css_class("dash-shell");
            shell.set_size_request(654, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let da = make_canvas(626, 104, telemetry, move |cr, w, h, st| {
                draw_cyber_deck_canvas(cr, w, h, st, true);
            });
            canvases.push(da.clone());
            shell.append(&da);

            let wings = GtkBox::new(Orientation::Horizontal, 8);
            let col_l = make_section("// ATALHOS", &attach_grid(&ctrl.launchers, 2));
            let col_m = GtkBox::new(Orientation::Vertical, 8);
            col_m.set_hexpand(true);
            col_m.append(&build_av_card(ctrl, true));
            col_m.append(&make_section("// MODOS", &attach_grid(&ctrl.toggles, 2)));
            let col_p = GtkBox::new(Orientation::Vertical, 4);
            col_p.add_css_class("dash-card");
            for b in &ctrl.power_btns {
                col_p.append(b);
            }

            wings.append(&col_l);
            wings.append(&col_m);
            wings.append(&col_p);
            shell.append(&wings);
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::CoronaOrbital => {
            let shell = GtkBox::new(Orientation::Vertical, 10);
            shell.add_css_class("dash-shell");
            shell.set_size_request(532, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let da = make_canvas(502, 112, telemetry, draw_corona_orbital_canvas);
            canvases.push(da.clone());
            shell.append(&da);

            let mid = GtkBox::new(Orientation::Horizontal, 10);
            let lcol = GtkBox::new(Orientation::Vertical, 8);
            lcol.set_hexpand(true);
            lcol.append(&make_section("// LANÇADORES", &attach_grid(&ctrl.launchers, 2)));
            let rcol = GtkBox::new(Orientation::Vertical, 8);
            rcol.set_hexpand(true);
            rcol.append(&make_section("// MODOS TÁTICOS", &attach_grid(&ctrl.toggles, 2)));
            rcol.append(&build_av_card(ctrl, true));
            mid.append(&lcol);
            mid.append(&rcol);

            shell.append(&mid);
            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::StealthRibbon => {
            // Wide shallow black-ops ribbon (minimal height, 3-zone strip)
            let shell = GtkBox::new(Orientation::Vertical, 8);
            shell.add_css_class("dash-shell");
            shell.set_size_request(680, -1);

            let top = GtkBox::new(Orientation::Horizontal, 12);
            top.add_css_class("dash-header");
            let hdr_l = build_header_row(meta.name, meta.subtitle, ctrl);
            hdr_l.set_hexpand(true);
            top.append(&hdr_l);

            let inline_stats = GtkBox::new(Orientation::Horizontal, 12);
            inline_stats.set_valign(gtk4::Align::Center);
            inline_stats.append(&make_stat_box(&ctrl.stat_cpu, "CPU"));
            inline_stats.append(&make_stat_box(&ctrl.stat_ram, "RAM"));
            inline_stats.append(&make_stat_box(&ctrl.stat_tmp, "TEMP"));
            inline_stats.append(&make_stat_box(&ctrl.stat_up, "UP"));
            top.append(&inline_stats);
            shell.append(&top);

            let strip = GtkBox::new(Orientation::Horizontal, 8);
            let z1 = make_section("[ LAUNCH ]", &attach_grid(&ctrl.launchers, 2));
            let z2 = make_section("[ OPS ]", &attach_grid(&ctrl.toggles, 2));
            let z3 = build_av_card(ctrl, true);
            z3.set_hexpand(true);

            let pwr_col = GtkBox::new(Orientation::Vertical, 4);
            pwr_col.add_css_class("dash-card");
            for b in &ctrl.power_btns {
                pwr_col.append(b);
            }

            strip.append(&z1);
            strip.append(&z2);
            strip.append(&z3);
            strip.append(&pwr_col);
            shell.append(&strip);
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::RetroTui => {
            let shell = GtkBox::new(Orientation::Vertical, 10);
            shell.add_css_class("dash-shell");
            shell.set_size_request(548, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let da = make_canvas(518, 88, telemetry, draw_retro_sparkline_canvas);
            canvases.push(da.clone());
            shell.append(&da);

            let cols = GtkBox::new(Orientation::Horizontal, 8);
            let left = make_section("$ ./launchers", &attach_grid(&ctrl.launchers, 2));
            left.set_hexpand(true);
            let right = make_section("$ ./subsystems", &attach_grid(&ctrl.toggles, 2));
            right.set_hexpand(true);
            cols.append(&left);
            cols.append(&right);

            shell.append(&cols);
            shell.append(&build_av_card(ctrl, true));
            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::AudioConsole => {
            let shell = GtkBox::new(Orientation::Vertical, 10);
            shell.add_css_class("dash-shell");
            shell.set_size_request(576, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let da = make_canvas(546, 90, telemetry, draw_aurora_spectrum_canvas);
            canvases.push(da.clone());
            shell.append(&da);

            shell.append(&build_av_card(ctrl, false));

            let rack = GtkBox::new(Orientation::Horizontal, 8);
            let c1 = make_section("Atalhos de Estúdio", &attach_grid(&ctrl.launchers, 2));
            c1.set_hexpand(true);
            let c2 = make_section("Modos & Áudio", &attach_grid(&ctrl.toggles, 2));
            c2.set_hexpand(true);
            rack.append(&c1);
            rack.append(&c2);
            shell.append(&rack);

            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::FrostCluster => {
            // Four separated frosted glass islands stacked vertically over open wallpaper
            let shell = GtkBox::new(Orientation::Vertical, 10);
            shell.add_css_class("dash-shell-transparent");
            shell.set_size_request(504, -1);

            let isle_top = GtkBox::new(Orientation::Vertical, 8);
            isle_top.add_css_class("dash-island");
            isle_top.append(&build_header_row(meta.name, meta.subtitle, ctrl));
            let da = make_canvas(474, 46, telemetry, draw_rings_trio_canvas);
            canvases.push(da.clone());
            isle_top.append(&da);
            hit_regions.push(isle_top.clone().upcast());
            shell.append(&isle_top);

            let mid_row = GtkBox::new(Orientation::Horizontal, 10);
            let isle_left = GtkBox::new(Orientation::Vertical, 8);
            isle_left.add_css_class("dash-island");
            isle_left.set_hexpand(true);
            isle_left.append(&make_section("Ações", &attach_grid(&ctrl.launchers, 2)));
            let up_box = GtkBox::new(Orientation::Horizontal, 8);
            up_box.add_css_class("dash-card");
            up_box.set_homogeneous(true);
            up_box.append(&make_stat_box(&ctrl.stat_up, "UPTIME"));
            isle_left.append(&up_box);
            hit_regions.push(isle_left.clone().upcast());

            let isle_right = GtkBox::new(Orientation::Vertical, 8);
            isle_right.add_css_class("dash-island");
            isle_right.set_size_request(238, -1);
            isle_right.append(&build_av_card(ctrl, true));
            isle_right.append(&make_section("Controles", &attach_grid(&ctrl.toggles, 2)));
            hit_regions.push(isle_right.clone().upcast());

            mid_row.append(&isle_left);
            mid_row.append(&isle_right);
            shell.append(&mid_row);

            let isle_pwr = GtkBox::new(Orientation::Vertical, 0);
            isle_pwr.add_css_class("dash-island");
            isle_pwr.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(isle_pwr.clone().upcast());
            shell.append(&isle_pwr);

            (shell, hit_regions, canvases)
        }
        DashArchetype::ArchipelagoCluster => {
            // Side-by-side 2-archipelago split: tall Launch island left + 2 stacked Sea-Glass islands right
            let shell = GtkBox::new(Orientation::Horizontal, 12);
            shell.add_css_class("dash-shell-transparent");
            shell.set_size_request(624, -1);

            let isle_nav = GtkBox::new(Orientation::Vertical, 10);
            isle_nav.add_css_class("dash-island");
            isle_nav.set_size_request(286, -1);
            isle_nav.append(&build_header_row(meta.name, meta.subtitle, ctrl));
            isle_nav.append(&make_section("Navegação", &attach_grid(&ctrl.launchers, 2)));
            isle_nav.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(isle_nav.clone().upcast());

            let right_arch = GtkBox::new(Orientation::Vertical, 10);
            right_arch.set_hexpand(true);

            let isle_tel = GtkBox::new(Orientation::Vertical, 8);
            isle_tel.add_css_class("dash-island");
            let da = make_canvas(300, 46, telemetry, draw_rings_trio_canvas);
            canvases.push(da.clone());
            isle_tel.append(&da);
            let s_up = GtkBox::new(Orientation::Horizontal, 8);
            s_up.set_homogeneous(true);
            s_up.append(&make_stat_box(&ctrl.stat_tmp, "TEMP"));
            s_up.append(&make_stat_box(&ctrl.stat_up, "UPTIME"));
            isle_tel.append(&s_up);
            hit_regions.push(isle_tel.clone().upcast());

            let isle_ops = GtkBox::new(Orientation::Vertical, 8);
            isle_ops.add_css_class("dash-island");
            isle_ops.set_vexpand(true);
            isle_ops.append(&build_av_card(ctrl, true));
            isle_ops.append(&make_section("Controles", &attach_grid(&ctrl.toggles, 2)));
            hit_regions.push(isle_ops.clone().upcast());

            right_arch.append(&isle_tel);
            right_arch.append(&isle_ops);

            shell.append(&isle_nav);
            shell.append(&right_arch);
            (shell, hit_regions, canvases)
        }
        DashArchetype::VelvetLounge => {
            // Catppuccin Velvet: wide soft lounge with AV left + Rings/Toggles right + 6-col shortcut dock bar below
            let shell = GtkBox::new(Orientation::Vertical, 10);
            shell.add_css_class("dash-shell");
            shell.set_size_request(600, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let mid = GtkBox::new(Orientation::Horizontal, 10);
            let l_av = GtkBox::new(Orientation::Vertical, 8);
            l_av.set_size_request(254, -1);
            l_av.append(&build_av_card(ctrl, false));
            let s_row = GtkBox::new(Orientation::Horizontal, 8);
            s_row.add_css_class("dash-card");
            s_row.set_homogeneous(true);
            s_row.append(&make_stat_box(&ctrl.stat_cpu, "CPU"));
            s_row.append(&make_stat_box(&ctrl.stat_ram, "RAM"));
            s_row.append(&make_stat_box(&ctrl.stat_up, "UP"));
            l_av.append(&s_row);

            let r_mod = GtkBox::new(Orientation::Vertical, 8);
            r_mod.set_hexpand(true);
            let da = make_canvas(306, 46, telemetry, draw_rings_trio_canvas);
            canvases.push(da.clone());
            r_mod.append(&da);
            r_mod.append(&make_section("Modos Suaves", &attach_grid(&ctrl.toggles, 2)));

            mid.append(&l_av);
            mid.append(&r_mod);
            shell.append(&mid);

            shell.append(&make_section("Atalhos Rápidos", &attach_grid(&ctrl.launchers, 3)));
            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::SakuraPavilion => {
            // Tokyo Sakura: centered top notch pavilion with wide canopy wave -> Toggles+AV -> 3x2 grid
            let shell = GtkBox::new(Orientation::Vertical, 10);
            shell.add_css_class("dash-shell");
            shell.set_size_request(536, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let da = make_canvas(508, 52, telemetry, draw_sakura_canopy_canvas);
            canvases.push(da.clone());
            shell.append(&da);

            let mid = GtkBox::new(Orientation::Horizontal, 8);
            let mod_box = make_section("Expressão", &attach_grid(&ctrl.toggles, 2));
            let av_box = build_av_card(ctrl, true);
            av_box.set_hexpand(true);
            mid.append(&mod_box);
            mid.append(&av_box);
            shell.append(&mid);

            shell.append(&make_section("Jardim // Atalhos", &attach_grid(&ctrl.launchers, 3)));
            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::MacosControlCenter => {
            // Authentic Apple Control Center bento over bottom Dock: Toggles quad + AV + Rings + compact 3x2 + power
            let shell = GtkBox::new(Orientation::Vertical, 10);
            shell.add_css_class("dash-shell");
            shell.set_size_request(446, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let top_bento = GtkBox::new(Orientation::Horizontal, 8);
            let toggles_card = make_section("Controles", &attach_grid(&ctrl.toggles, 2));
            let stats_col = GtkBox::new(Orientation::Vertical, 6);
            stats_col.set_hexpand(true);
            stats_col.append(&build_av_card(ctrl, true));
            let st_row = GtkBox::new(Orientation::Horizontal, 6);
            st_row.add_css_class("dash-card");
            st_row.set_homogeneous(true);
            st_row.append(&make_stat_box(&ctrl.stat_cpu, "CPU"));
            st_row.append(&make_stat_box(&ctrl.stat_ram, "RAM"));
            st_row.append(&make_stat_box(&ctrl.stat_tmp, "TMP"));
            stats_col.append(&st_row);
            top_bento.append(&toggles_card);
            top_bento.append(&stats_col);
            shell.append(&top_bento);

            shell.append(&make_section("Acesso Rápido", &attach_grid(&ctrl.launchers, 3)));
            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::SwissPoster => {
            // Bold asymmetric Swiss poster: solid accent left folio pillar + crisp editorial grid right
            let shell = GtkBox::new(Orientation::Horizontal, 0);
            shell.add_css_class("dash-shell");
            shell.set_size_request(548, -1);

            let pillar_box = GtkBox::new(Orientation::Vertical, 8);
            pillar_box.set_size_request(132, -1);
            let da = make_canvas(132, 168, telemetry, draw_swiss_poster_pillar);
            canvases.push(da.clone());
            pillar_box.append(&da);

            let v_pwr = GtkBox::new(Orientation::Vertical, 4);
            v_pwr.set_margin_start(6);
            v_pwr.set_margin_end(6);
            v_pwr.set_margin_bottom(8);
            for b in &ctrl.power_btns {
                v_pwr.append(b);
            }
            pillar_box.append(&v_pwr);

            let right = GtkBox::new(Orientation::Vertical, 10);
            right.set_hexpand(true);
            right.set_margin_top(12);
            right.set_margin_bottom(12);
            right.set_margin_start(12);
            right.set_margin_end(12);
            right.append(&build_header_row(meta.name, meta.subtitle, ctrl));
            right.append(&make_section("ÍNDICE DE SISTEMAS", &attach_grid(&ctrl.launchers, 2)));
            right.append(&make_section("CONTROLES EDITORIAIS", &attach_grid(&ctrl.toggles, 2)));
            right.append(&build_av_card(ctrl, true));

            shell.append(&pillar_box);
            shell.append(&right);
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::ZenShoji => {
            // Narrow vertical Shoji panel anchored beside the left Kanji bar
            let shell = GtkBox::new(Orientation::Vertical, 10);
            shell.add_css_class("dash-shell");
            shell.set_size_request(388, -1);

            let top = GtkBox::new(Orientation::Horizontal, 10);
            top.add_css_class("dash-header");
            let da = make_canvas(48, 48, telemetry, draw_zen_hanko_canvas);
            canvases.push(da.clone());
            top.append(&da);

            let hdr = build_header_row(meta.name, meta.subtitle, ctrl);
            hdr.set_hexpand(true);
            top.append(&hdr);
            shell.append(&top);

            let stats_row = GtkBox::new(Orientation::Horizontal, 8);
            stats_row.add_css_class("dash-card");
            stats_row.set_homogeneous(true);
            stats_row.append(&make_stat_box(&ctrl.stat_cpu, "CPU"));
            stats_row.append(&make_stat_box(&ctrl.stat_ram, "MEM"));
            stats_row.append(&make_stat_box(&ctrl.stat_tmp, "TEMP"));
            stats_row.append(&make_stat_box(&ctrl.stat_up, "ZEN"));
            shell.append(&stats_row);

            shell.append(&make_section("Shoji // Atalhos", &attach_grid(&ctrl.launchers, 2)));
            shell.append(&make_section("Equilíbrio", &attach_grid(&ctrl.toggles, 2)));
            shell.append(&build_av_card(ctrl, true));
            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::EverforestGrove => {
            let shell = GtkBox::new(Orientation::Vertical, 10);
            shell.add_css_class("dash-shell");
            shell.set_size_request(512, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let da = make_canvas(482, 50, telemetry, move |cr, w, h, st| {
                draw_contour_canvas(cr, w, h, st, true);
            });
            canvases.push(da.clone());
            shell.append(&da);

            let cols = GtkBox::new(Orientation::Horizontal, 8);
            let l = GtkBox::new(Orientation::Vertical, 8);
            l.set_hexpand(true);
            l.append(&make_section("Atalhos", &attach_grid(&ctrl.launchers, 2)));
            let s = GtkBox::new(Orientation::Horizontal, 8);
            s.add_css_class("dash-card");
            s.set_homogeneous(true);
            s.append(&make_stat_box(&ctrl.stat_tmp, "TEMP"));
            s.append(&make_stat_box(&ctrl.stat_up, "UPTIME"));
            l.append(&s);

            let r = GtkBox::new(Orientation::Vertical, 8);
            r.set_size_request(238, -1);
            r.append(&build_av_card(ctrl, true));
            r.append(&make_section("Modos", &attach_grid(&ctrl.toggles, 2)));

            cols.append(&l);
            cols.append(&r);
            shell.append(&cols);
            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::BlueprintCAD => {
            let shell = GtkBox::new(Orientation::Vertical, 10);
            shell.add_css_class("dash-shell");
            shell.set_size_request(568, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let da = make_canvas(538, 92, telemetry, draw_blueprint_cad_canvas);
            canvases.push(da.clone());
            shell.append(&da);

            let split = GtkBox::new(Orientation::Horizontal, 8);
            let l = make_section("[ CAMADAS // LANÇADORES ]", &attach_grid(&ctrl.launchers, 2));
            l.set_hexpand(true);
            let r = make_section("[ INSTRUMENTOS // MODO ]", &attach_grid(&ctrl.toggles, 2));
            r.set_hexpand(true);
            split.append(&l);
            split.append(&r);
            shell.append(&split);

            shell.append(&build_av_card(ctrl, true));
            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::PortalLab => {
            // Asymmetric 2-body workbench: vertical glowing Portal Fluid vial left + Lab console right
            let shell = GtkBox::new(Orientation::Horizontal, 10);
            shell.add_css_class("dash-shell");
            shell.set_size_request(636, -1);

            let left_vial = GtkBox::new(Orientation::Vertical, 8);
            left_vial.set_size_request(146, -1);
            let da = make_canvas(142, 232, telemetry, draw_portal_fluid_tube_canvas);
            canvases.push(da.clone());
            left_vial.append(&da);
            let pwr_col = GtkBox::new(Orientation::Vertical, 4);
            pwr_col.set_vexpand(true);
            pwr_col.set_valign(gtk4::Align::End);
            for b in &ctrl.power_btns {
                pwr_col.append(b);
            }
            left_vial.append(&pwr_col);

            let right_bench = GtkBox::new(Orientation::Vertical, 9);
            right_bench.set_hexpand(true);
            right_bench.append(&build_header_row(meta.name, meta.subtitle, ctrl));
            right_bench.append(&build_av_card(ctrl, false));
            right_bench.append(&make_section("[ BANCADA // PORTAIS C-137 ]", &attach_grid(&ctrl.launchers, 3)));
            right_bench.append(&make_section("[ REATORES // MODOS ]", &attach_grid(&ctrl.toggles, 4)));

            shell.append(&left_vial);
            shell.append(&right_bench);
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::OccultSanctum => {
            // Narrow tall Vertical Grimoire Altar centered left: Hero Seal Medallion -> Title -> AV -> 3x2 -> 4x1 -> Power
            let shell = GtkBox::new(Orientation::Vertical, 9);
            shell.add_css_class("dash-shell");
            shell.set_size_request(436, -1);

            let da = make_canvas(408, 172, telemetry, draw_baphomet_altar_canvas);
            canvases.push(da.clone());
            shell.append(&da);

            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));
            shell.append(&build_av_card(ctrl, true));
            shell.append(&make_section("[ GRIMÓRIO // PORTAIS ]", &attach_grid(&ctrl.launchers, 3)));
            shell.append(&make_section("[ ALTAR // ARCANOS ]", &attach_grid(&ctrl.toggles, 4)));
            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::HorologyBench => {
            // Theme 19 — Chronos Astrolabe: Watchmaker Observatory Bench with live Astrolabe Dial hero
            let shell = GtkBox::new(Orientation::Vertical, 9);
            shell.add_css_class("dash-shell");
            shell.set_size_request(540, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let da = make_canvas(512, 146, telemetry, draw_horology_astrolabe_canvas);
            canvases.push(da.clone());
            shell.append(&da);

            let mid = GtkBox::new(Orientation::Horizontal, 8);
            let l = make_section("INSTRUMENTOS // LANÇADORES", &attach_grid(&ctrl.launchers, 2));
            l.set_hexpand(true);
            let r = GtkBox::new(Orientation::Vertical, 8);
            r.set_size_request(240, -1);
            r.append(&build_av_card(ctrl, true));
            r.append(&make_section("CALIBRAÇÃO", &attach_grid(&ctrl.toggles, 2)));
            mid.append(&l);
            mid.append(&r);
            shell.append(&mid);

            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::RadarConsole => {
            // Theme 20 — Radar Sonar: Tactical Submarine PPI Scope Console
            let shell = GtkBox::new(Orientation::Vertical, 9);
            shell.add_css_class("dash-shell");
            shell.set_size_request(552, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let da = make_canvas(524, 148, telemetry, draw_radar_ppi_canvas);
            canvases.push(da.clone());
            shell.append(&da);

            let mid = GtkBox::new(Orientation::Horizontal, 8);
            let l = make_section("[ COMANDO // ATALHOS ]", &attach_grid(&ctrl.launchers, 3));
            l.set_hexpand(true);
            let r = make_section("[ SENSORES ]", &attach_grid(&ctrl.toggles, 2));
            mid.append(&l);
            mid.append(&r);
            shell.append(&mid);

            shell.append(&build_av_card(ctrl, true));
            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::OrigamiStudio => {
            // Theme 21 — Origami Paper: Sculpted Folded Mosaic beside the Left Vertical Rail
            let shell = GtkBox::new(Orientation::Vertical, 9);
            shell.add_css_class("dash-shell");
            shell.set_size_request(472, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let da = make_canvas(444, 118, telemetry, draw_origami_tessellation_canvas);
            canvases.push(da.clone());
            shell.append(&da);

            shell.append(&make_section("DOBRAS // ATALHOS", &attach_grid(&ctrl.launchers, 3)));
            let row = GtkBox::new(Orientation::Horizontal, 8);
            let tg = make_section("FACETAS", &attach_grid(&ctrl.toggles, 2));
            let av = build_av_card(ctrl, true);
            av.set_hexpand(true);
            row.append(&tg);
            row.append(&av);
            shell.append(&row);

            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::TapeDeck => {
            // Theme 22 — Synthwave Tape: Mastering Studio Rack with Live PipeWire Analog VU Meters
            let shell = GtkBox::new(Orientation::Vertical, 9);
            shell.add_css_class("dash-shell");
            shell.set_size_request(548, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let da = make_canvas(520, 122, telemetry, draw_tape_deck_vu_canvas);
            canvases.push(da.clone());
            shell.append(&da);

            shell.append(&build_av_card(ctrl, false));
            let rack = GtkBox::new(Orientation::Horizontal, 8);
            let l = make_section("[ FITAS // APPS ]", &attach_grid(&ctrl.launchers, 3));
            l.set_hexpand(true);
            let r = make_section("[ EQ // MODOS ]", &attach_grid(&ctrl.toggles, 2));
            rack.append(&l);
            rack.append(&r);
            shell.append(&rack);

            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
        DashArchetype::BioSanctuary => {
            // Theme 23 — Biolum Reef: Organic Abyssal Sanctuary with Live Bioluminescent Coral Graph
            let shell = GtkBox::new(Orientation::Vertical, 10);
            shell.add_css_class("dash-shell");
            shell.set_size_request(520, -1);
            shell.append(&build_header_row(meta.name, meta.subtitle, ctrl));

            let da = make_canvas(492, 128, telemetry, draw_biolum_reef_canvas);
            canvases.push(da.clone());
            shell.append(&da);

            let cols = GtkBox::new(Orientation::Horizontal, 8);
            let l = GtkBox::new(Orientation::Vertical, 8);
            l.set_hexpand(true);
            l.append(&make_section("Correntes // Atalhos", &attach_grid(&ctrl.launchers, 2)));
            let stats = GtkBox::new(Orientation::Horizontal, 6);
            stats.add_css_class("dash-card");
            stats.set_homogeneous(true);
            stats.append(&make_stat_box(&ctrl.stat_cpu, "CPU"));
            stats.append(&make_stat_box(&ctrl.stat_ram, "RAM"));
            stats.append(&make_stat_box(&ctrl.stat_tmp, "TMP"));
            l.append(&stats);

            let r = GtkBox::new(Orientation::Vertical, 8);
            r.set_size_request(234, -1);
            r.append(&build_av_card(ctrl, true));
            r.append(&make_section("Bioluminescência", &attach_grid(&ctrl.toggles, 2)));
            cols.append(&l);
            cols.append(&r);
            shell.append(&cols);

            shell.append(&attach_power_row(&ctrl.power_btns));
            hit_regions.push(shell.clone().upcast());
            (shell, hit_regions, canvases)
        }
    }
}
