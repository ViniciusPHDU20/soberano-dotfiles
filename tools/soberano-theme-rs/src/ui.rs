//! Native GTK4 + gtk4-layer-shell Visual Theme & Wayle Bar Studio for Soberano (Desktop Wayland em Rust).
//! Features:
//! - Live Matugen CSS adaptation (~/.config/gtk-4.0/colors.css)
//! - Instant startup (<40ms) with background cached 260x132 WebP wallpaper thumbnails
//! - Dual-tab switcher: 23 Unified Theme Bundles & 26 Wayle Bar Presets
//! - Live search filter, Esc / click-outside close, single-instance Unix socket toggle
//! - Cgroup-isolated apply via `systemd-run --user --scope`

use gtk4::gdk_pixbuf::Pixbuf;
use gtk4::glib;
use gtk4::graphene::Point;
use gtk4::prelude::*;
use gtk4::{
    gdk, Application, Box as GtkBox, Button, ContentFit, CssProvider, EventControllerKey, FlowBox,
    GestureClick, Image, Label, Orientation, Picture, ScrolledWindow, SearchEntry, Stack, Window,
};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::engine::{
    cache_dir, dotfiles_dir, home_dir, read_active_preset_id, read_active_theme_id, runtime_dir,
    spawn_self_detached,
};
use crate::specs::{resolve_preset, PRESETS, THEMES};
use crate::store::{
    download_store_preview, fetch_registry, format_size_mb, install_store_theme,
    list_installed_external_themes, remove_external_theme, resolve_registry_url, StoreEntry,
    StoreRegistry,
};

const APP_ID: &str = "org.soberano.theme_studio";
const THUMB_W: i32 = 264;
const THUMB_H: i32 = 132;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PickerTab {
    Themes,
    Presets,
    Store,
}

pub fn socket_path() -> PathBuf {
    runtime_dir().join("soberano_theme_picker.sock")
}

fn load_matugen_css() -> String {
    let path = home_dir().join(".config/gtk-4.0/colors.css");
    fs::read_to_string(&path).unwrap_or_else(|_| {
        "@define-color window_bg_color #11131a;\n\
         @define-color card_bg_color #1a1e29;\n\
         @define-color window_fg_color #e6ebf5;\n\
         @define-color accent_color #88c0d0;\n\
         @define-color accent_fg_color #0b0e14;\n"
            .to_string()
    })
}

struct StudioThemeStyle {
    studio_title: &'static str,
    shell_bg: &'static str,
    shell_border: &'static str,
    shell_bw: u8,
    shell_radius: u8,
    card_radius: u8,
    thumb_radius: u8,
    tab_radius: u16,
    chip_radius: u8,
    font_family: &'static str,
    title_transform: &'static str,
    extra_css: &'static str,
}

fn studio_style(theme_id: u8) -> StudioThemeStyle {
    match theme_id {
        1 => StudioThemeStyle {
            studio_title: "NORDIC STUDIO // TEMAS",
            shell_bg: "alpha(@window_bg_color, 0.95)",
            shell_border: "alpha(@accent_color, 0.48)",
            shell_bw: 1,
            shell_radius: 10,
            card_radius: 8,
            thumb_radius: 5,
            tab_radius: 7,
            chip_radius: 5,
            font_family: "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            title_transform: "none",
            extra_css: ".ts-shell { border-top: 2px solid @accent_color; }",
        },
        2 => StudioThemeStyle {
            studio_title: "SYS // NIGHT-CITY THEME DECK",
            shell_bg: "alpha(@window_bg_color, 0.96)",
            shell_border: "alpha(@accent_color, 0.82)",
            shell_bw: 2,
            shell_radius: 0,
            card_radius: 0,
            thumb_radius: 0,
            tab_radius: 0,
            chip_radius: 0,
            font_family: "'JetBrainsMono Nerd Font', monospace",
            title_transform: "uppercase",
            extra_css: "
                .ts-shell {
                    background-image: repeating-linear-gradient(-45deg, alpha(@accent_color, 0.045) 0px, alpha(@accent_color, 0.045) 4px, transparent 4px, transparent 10px);
                    border-top: 3px solid @accent_color;
                    outline: 1px solid alpha(@accent_color, 0.30);
                    outline-offset: 2px;
                }
                button.ts-card, button.ts-preset-card { border-left: 3px solid alpha(@accent_color, 0.85); }
            ",
        },
        3 => StudioThemeStyle {
            studio_title: "Velvet Studio • Temas",
            shell_bg: "alpha(@window_bg_color, 0.93)",
            shell_border: "alpha(@accent_color, 0.44)",
            shell_bw: 1,
            shell_radius: 22,
            card_radius: 16,
            thumb_radius: 11,
            tab_radius: 999,
            chip_radius: 8,
            font_family: "'Noto Sans', sans-serif",
            title_transform: "none",
            extra_css: "
                .ts-shell {
                    background-image: linear-gradient(180deg, alpha(white, 0.07) 0%, transparent 32%);
                    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.62), inset 0 1px 0 alpha(white, 0.22);
                }
            ",
        },
        4 => StudioThemeStyle {
            studio_title: "和 · SHOJI STUDIO",
            shell_bg: "alpha(@window_bg_color, 0.96)",
            shell_border: "alpha(@window_fg_color, 0.22)",
            shell_bw: 1,
            shell_radius: 4,
            card_radius: 3,
            thumb_radius: 2,
            tab_radius: 3,
            chip_radius: 2,
            font_family: "'Noto Sans', 'Noto Sans CJK JP', sans-serif",
            title_transform: "none",
            extra_css: "
                .ts-shell {
                    border-left: 4px solid @accent_color;
                    outline: 1px solid alpha(@window_fg_color, 0.12);
                    outline-offset: -6px;
                }
            ",
        },
        5 => StudioThemeStyle {
            studio_title: "Everforest Grove • Temas",
            shell_bg: "alpha(@window_bg_color, 0.94)",
            shell_border: "alpha(@accent_color, 0.42)",
            shell_bw: 1,
            shell_radius: 16,
            card_radius: 12,
            thumb_radius: 8,
            tab_radius: 10,
            chip_radius: 7,
            font_family: "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            title_transform: "none",
            extra_css: ".ts-shell { background-image: radial-gradient(circle at 12% 10%, alpha(@accent_color, 0.12), transparent 52%); }",
        },
        6 => StudioThemeStyle {
            studio_title: "OPS // ECLIPSE CORONA STUDIO",
            shell_bg: "alpha(@window_bg_color, 0.96)",
            shell_border: "alpha(@accent_color, 0.78)",
            shell_bw: 2,
            shell_radius: 0,
            card_radius: 0,
            thumb_radius: 0,
            tab_radius: 0,
            chip_radius: 0,
            font_family: "'JetBrainsMono Nerd Font', monospace",
            title_transform: "uppercase",
            extra_css: "
                .ts-shell {
                    background-image: linear-gradient(180deg, alpha(@accent_color, 0.14) 0%, transparent 36%);
                    border-top: 3px solid @accent_color;
                    outline: 1px solid alpha(@accent_color, 0.34);
                    outline-offset: -5px;
                }
            ",
        },
        7 => StudioThemeStyle {
            studio_title: "Aurora Soundstage • Studio",
            shell_bg: "alpha(@window_bg_color, 0.91)",
            shell_border: "alpha(@accent_color, 0.58)",
            shell_bw: 1,
            shell_radius: 18,
            card_radius: 12,
            thumb_radius: 8,
            tab_radius: 12,
            chip_radius: 8,
            font_family: "'JetBrainsMono Nerd Font', 'Noto Sans', sans-serif",
            title_transform: "none",
            extra_css: "
                .ts-shell {
                    background-image: linear-gradient(125deg, alpha(@accent_color, 0.14) 0%, transparent 48%, alpha(@accent_color, 0.09) 100%);
                    border-top: 2px solid @accent_color;
                }
            ",
        },
        8 => StudioThemeStyle {
            studio_title: "Tokyo Sakura • Pavilion",
            shell_bg: "alpha(@window_bg_color, 0.91)",
            shell_border: "alpha(@accent_color, 0.48)",
            shell_bw: 1,
            shell_radius: 18,
            card_radius: 14,
            thumb_radius: 10,
            tab_radius: 999,
            chip_radius: 8,
            font_family: "'Noto Sans', 'Noto Sans CJK JP', sans-serif",
            title_transform: "none",
            extra_css: ".ts-shell { background-image: radial-gradient(circle at 86% 12%, alpha(@accent_color, 0.16), transparent 52%); }",
        },
        9 => StudioThemeStyle {
            studio_title: "Arctic Frost • Crystal Studio",
            shell_bg: "alpha(@window_bg_color, 0.80)",
            shell_border: "alpha(white, 0.34)",
            shell_bw: 1,
            shell_radius: 20,
            card_radius: 14,
            thumb_radius: 10,
            tab_radius: 12,
            chip_radius: 8,
            font_family: "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            title_transform: "none",
            extra_css: "
                .ts-shell {
                    background-image: linear-gradient(180deg, alpha(@accent_color, 0.16) 0%, transparent 36%);
                    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.50), inset 0 1px 0 alpha(white, 0.42);
                }
            ",
        },
        10 => StudioThemeStyle {
            studio_title: "ARMORY // ROG THEME HUD",
            shell_bg: "alpha(@window_bg_color, 0.96)",
            shell_border: "alpha(@accent_color, 0.88)",
            shell_bw: 2,
            shell_radius: 0,
            card_radius: 0,
            thumb_radius: 0,
            tab_radius: 0,
            chip_radius: 0,
            font_family: "'JetBrainsMono Nerd Font', monospace",
            title_transform: "uppercase",
            extra_css: "
                .ts-shell {
                    background-image: repeating-linear-gradient(-55deg, alpha(@accent_color, 0.055) 0px, alpha(@accent_color, 0.055) 6px, transparent 6px, transparent 14px);
                    border-top: 3px solid @accent_color;
                    border-bottom: 2px solid alpha(@accent_color, 0.78);
                }
                button.ts-card, button.ts-preset-card { border-left: 3px solid @accent_color; }
            ",
        },
        11 => StudioThemeStyle {
            studio_title: "SWISS EDITORIAL // CATÁLOGO 23",
            shell_bg: "alpha(@window_bg_color, 0.97)",
            shell_border: "alpha(@window_fg_color, 0.34)",
            shell_bw: 1,
            shell_radius: 0,
            card_radius: 0,
            thumb_radius: 0,
            tab_radius: 0,
            chip_radius: 0,
            font_family: "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            title_transform: "uppercase",
            extra_css: "
                .ts-shell { border-left: 6px solid @accent_color; }
                button.ts-card, button.ts-preset-card { border-left: 3px solid @accent_color; }
            ",
        },
        12 => StudioThemeStyle {
            studio_title: "[ MAINFRAME // THEME-TTY ]",
            shell_bg: "alpha(@window_bg_color, 0.97)",
            shell_border: "@accent_color",
            shell_bw: 2,
            shell_radius: 0,
            card_radius: 0,
            thumb_radius: 0,
            tab_radius: 0,
            chip_radius: 0,
            font_family: "'JetBrainsMono Nerd Font', monospace",
            title_transform: "uppercase",
            extra_css: "
                .ts-shell {
                    background-image: repeating-linear-gradient(180deg, rgba(0, 0, 0, 0.22) 0px, rgba(0, 0, 0, 0.22) 1px, transparent 1px, transparent 3px);
                    outline: 1px solid alpha(@accent_color, 0.42);
                    outline-offset: -5px;
                }
                button.ts-card, button.ts-preset-card { border-style: dashed; }
            ",
        },
        13 | 14 => StudioThemeStyle {
            studio_title: if theme_id == 14 { "Central de Temas" } else { "Archipelago Studio" },
            shell_bg: "alpha(@window_bg_color, 0.88)",
            shell_border: "alpha(white, 0.22)",
            shell_bw: 1,
            shell_radius: 20,
            card_radius: 14,
            thumb_radius: 10,
            tab_radius: 12,
            chip_radius: 8,
            font_family: "'SF Pro Display', 'Noto Sans', sans-serif",
            title_transform: "none",
            extra_css: "
                .ts-shell {
                    background-image: linear-gradient(180deg, alpha(white, 0.08) 0%, transparent 28%);
                    box-shadow: 0 24px 58px rgba(0, 0, 0, 0.58), inset 0 1px 0 alpha(white, 0.24);
                }
            ",
        },
        15 => StudioThemeStyle {
            studio_title: "[ NOIR // STEALTH STUDIO ]",
            shell_bg: "alpha(@window_bg_color, 0.97)",
            shell_border: "alpha(@accent_color, 0.36)",
            shell_bw: 1,
            shell_radius: 0,
            card_radius: 0,
            thumb_radius: 0,
            tab_radius: 0,
            chip_radius: 0,
            font_family: "'JetBrainsMono Nerd Font', monospace",
            title_transform: "uppercase",
            extra_css: ".ts-shell { border-top: 2px solid alpha(@accent_color, 0.70); }",
        },
        16 => StudioThemeStyle {
            studio_title: "PRANCHA CAD // CATÁLOGO SOB-016",
            shell_bg: "alpha(@window_bg_color, 0.95)",
            shell_border: "alpha(@accent_color, 0.85)",
            shell_bw: 2,
            shell_radius: 0,
            card_radius: 0,
            thumb_radius: 0,
            tab_radius: 0,
            chip_radius: 0,
            font_family: "'JetBrainsMono Nerd Font', monospace",
            title_transform: "uppercase",
            extra_css: "
                .ts-shell {
                    background-image:
                        repeating-linear-gradient(0deg, alpha(@accent_color, 0.05) 0px, alpha(@accent_color, 0.05) 1px, transparent 1px, transparent 28px),
                        repeating-linear-gradient(90deg, alpha(@accent_color, 0.05) 0px, alpha(@accent_color, 0.05) 1px, transparent 1px, transparent 28px);
                    outline: 1px solid alpha(@accent_color, 0.38);
                    outline-offset: -6px;
                }
                .ts-header { border-bottom-style: dashed; }
            ",
        },
        17 => StudioThemeStyle {
            studio_title: "BANCADA C-137 // MULTIVERSO",
            shell_bg: "alpha(@window_bg_color, 0.94)",
            shell_border: "alpha(@accent_color, 0.80)",
            shell_bw: 2,
            shell_radius: 12,
            card_radius: 9,
            thumb_radius: 6,
            tab_radius: 8,
            chip_radius: 6,
            font_family: "'JetBrainsMono Nerd Font', monospace",
            title_transform: "uppercase",
            extra_css: "
                .ts-shell {
                    background-image: radial-gradient(circle at 12% 14%, alpha(@accent_color, 0.18), transparent 52%);
                    border-bottom: 3px solid @accent_color;
                    outline: 1px solid alpha(@accent_color, 0.36);
                    outline-offset: 2px;
                }
                button.ts-card, button.ts-preset-card { border-left: 2px solid alpha(@accent_color, 0.76); }
            ",
        },
        18 => StudioThemeStyle {
            studio_title: "GRIMÓRIO // SANCTUM TEMAS",
            shell_bg: "alpha(@window_bg_color, 0.96)",
            shell_border: "alpha(@accent_color, 0.82)",
            shell_bw: 2,
            shell_radius: 3,
            card_radius: 2,
            thumb_radius: 2,
            tab_radius: 2,
            chip_radius: 2,
            font_family: "'JetBrainsMono Nerd Font', monospace",
            title_transform: "uppercase",
            extra_css: "
                .ts-shell {
                    background-image: radial-gradient(circle at 50% 0%, alpha(@accent_color, 0.18), transparent 58%);
                    border-bottom: 3px solid @accent_color;
                    outline: 1px solid alpha(@accent_color, 0.42);
                    outline-offset: -6px;
                }
                button.ts-card, button.ts-preset-card { border-left: 2px solid alpha(@accent_color, 0.65); }
            ",
        },
        19 => StudioThemeStyle {
            studio_title: "CHRONOS OBSERVATORY // ASTROLABE",
            shell_bg: "alpha(@window_bg_color, 0.95)",
            shell_border: "alpha(@accent_color, 0.78)",
            shell_bw: 2,
            shell_radius: 14,
            card_radius: 10,
            thumb_radius: 7,
            tab_radius: 999,
            chip_radius: 6,
            font_family: "'JetBrainsMono Nerd Font', 'Noto Sans', serif",
            title_transform: "uppercase",
            extra_css: "
                .ts-shell {
                    background-image: radial-gradient(circle at 50% 0%, alpha(@accent_color, 0.18), transparent 56%);
                    border-top: 3px solid @accent_color;
                    outline: 1px solid alpha(@accent_color, 0.38);
                    outline-offset: -6px;
                }
                button.ts-card, button.ts-preset-card { border-top: 2px solid alpha(@accent_color, 0.48); }
            ",
        },
        20 => StudioThemeStyle {
            studio_title: "RADAR SONAR // ESCOPO ABISSAL",
            shell_bg: "alpha(@window_bg_color, 0.96)",
            shell_border: "alpha(@accent_color, 0.84)",
            shell_bw: 2,
            shell_radius: 2,
            card_radius: 2,
            thumb_radius: 1,
            tab_radius: 2,
            chip_radius: 2,
            font_family: "'JetBrainsMono Nerd Font', monospace",
            title_transform: "uppercase",
            extra_css: "
                .ts-shell {
                    background-image: repeating-linear-gradient(0deg, alpha(@accent_color, 0.045) 0px, alpha(@accent_color, 0.045) 1px, transparent 1px, transparent 8px);
                    border-top: 3px solid @accent_color;
                    outline: 1px solid alpha(@accent_color, 0.34);
                    outline-offset: 2px;
                }
                button.ts-card, button.ts-preset-card { border-left: 3px solid alpha(@accent_color, 0.82); }
            ",
        },
        21 => StudioThemeStyle {
            studio_title: "ORIGAMI STUDIO // DOBRAS & φ",
            shell_bg: "alpha(@window_bg_color, 0.96)",
            shell_border: "alpha(@accent_color, 0.74)",
            shell_bw: 2,
            shell_radius: 0,
            card_radius: 0,
            thumb_radius: 0,
            tab_radius: 0,
            chip_radius: 0,
            font_family: "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            title_transform: "uppercase",
            extra_css: "
                .ts-shell {
                    background-image: linear-gradient(135deg, alpha(@accent_color, 0.16) 0%, transparent 42%);
                    border-left: 4px solid @accent_color;
                    outline: 1px solid alpha(@window_fg_color, 0.16);
                    outline-offset: -6px;
                }
                button.ts-card, button.ts-preset-card { border-bottom: 2px solid alpha(@accent_color, 0.56); }
            ",
        },
        22 => StudioThemeStyle {
            studio_title: "MASTERING DECK // SYNTHWAVE TAPE",
            shell_bg: "alpha(@window_bg_color, 0.95)",
            shell_border: "alpha(@accent_color, 0.80)",
            shell_bw: 2,
            shell_radius: 6,
            card_radius: 5,
            thumb_radius: 3,
            tab_radius: 4,
            chip_radius: 3,
            font_family: "'JetBrainsMono Nerd Font', monospace",
            title_transform: "uppercase",
            extra_css: "
                .ts-shell {
                    background-image: linear-gradient(180deg, alpha(@accent_color, 0.15) 0%, transparent 28%, alpha(@accent_color, 0.08) 100%);
                    border-top: 3px solid @accent_color;
                    border-bottom: 2px solid alpha(@accent_color, 0.72);
                }
                button.ts-card, button.ts-preset-card { border-top: 1px solid alpha(@window_fg_color, 0.20); }
            ",
        },
        23 => StudioThemeStyle {
            studio_title: "Biolum Sanctuary • Recife",
            shell_bg: "alpha(@window_bg_color, 0.89)",
            shell_border: "alpha(@accent_color, 0.62)",
            shell_bw: 1,
            shell_radius: 22,
            card_radius: 16,
            thumb_radius: 12,
            tab_radius: 999,
            chip_radius: 9,
            font_family: "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            title_transform: "none",
            extra_css: "
                .ts-shell {
                    background-image: radial-gradient(circle at 82% 14%, alpha(@accent_color, 0.24), transparent 56%);
                    box-shadow: 0 26px 68px rgba(0, 0, 0, 0.66), inset 0 1px 0 alpha(@accent_color, 0.36);
                }
                button.ts-card, button.ts-preset-card {
                    background-image: linear-gradient(155deg, alpha(@accent_color, 0.12), alpha(@window_fg_color, 0.02) 72%);
                }
            ",
        },
        _ => studio_style(1),
    }
}

fn build_css(theme_id: u8) -> String {
    let colors = load_matugen_css();
    let ext_ui = if soberano_theme_style::active_external_slug().is_some() {
        Some(soberano_theme_style::ThemeUiStyle::active())
    } else {
        None
    };
    let st = studio_style(ext_ui.map(|u| u.theme_id).unwrap_or(theme_id));
    format!(
        "{colors}
        window {{ background-color: transparent; }}
        .ts-backdrop {{ background-color: rgba(0, 0, 0, 0.42); }}
        .ts-shell {{
            background-color: {shell_bg};
            border: {shell_bw}px solid {shell_border};
            border-radius: {shell_radius}px;
            padding: 16px 18px;
            box-shadow: 0 24px 64px rgba(0, 0, 0, 0.68);
            font-family: {font_family};
        }}
        .ts-header {{
            padding-bottom: 10px;
            border-bottom: 1px solid alpha(@accent_color, 0.24);
        }}
        .ts-hero-emblem {{
            background-image: linear-gradient(155deg, alpha(@accent_color, 0.26), alpha(@accent_color, 0.08));
            border: 1px solid alpha(@accent_color, 0.54);
            border-radius: {card_radius}px;
            padding: 7px;
            color: @accent_color;
        }}
        .ts-title {{
            font-size: 15.5px;
            font-weight: 800;
            color: @window_fg_color;
            letter-spacing: 0.45px;
            text-transform: {title_transform};
        }}
        .ts-sub {{
            font-size: 11px;
            font-weight: 700;
            color: alpha(@accent_color, 0.90);
        }}
        button.ts-tab-btn {{
            background-image: linear-gradient(180deg, alpha(@window_fg_color, 0.09), alpha(@window_fg_color, 0.04));
            background-color: transparent;
            border: 1px solid alpha(@window_fg_color, 0.16);
            border-radius: {tab_radius}px;
            padding: 6px 14px;
            font-size: 12px;
            font-weight: 700;
            color: alpha(@window_fg_color, 0.86);
            box-shadow: none;
            outline-color: alpha(@accent_color, 0.72);
        }}
        button.ts-tab-btn:hover {{
            background-image: linear-gradient(180deg, alpha(@accent_color, 0.24), alpha(@accent_color, 0.12));
            border-color: alpha(@accent_color, 0.72);
            color: @window_fg_color;
        }}
        button.ts-tab-btn.ts-tab-active {{
            background-image: none;
            background-color: @accent_color;
            border-color: @accent_color;
            color: @accent_fg_color;
        }}
        button.ts-close {{
            background-image: linear-gradient(180deg, alpha(@window_fg_color, 0.09), alpha(@window_fg_color, 0.04));
            background-color: transparent;
            border: 1px solid alpha(@window_fg_color, 0.16);
            border-radius: {tab_radius}px;
            padding: 5px 11px;
            font-weight: 800;
            color: @window_fg_color;
            box-shadow: none;
            outline-color: alpha(@accent_color, 0.72);
        }}
        button.ts-close:hover {{
            background-image: none;
            background-color: alpha(@accent_color, 0.28);
            border-color: @accent_color;
        }}
        entry.ts-search, .ts-search {{
            background-image: none;
            background-color: alpha(@card_bg_color, 0.84);
            border: 1px solid alpha(@accent_color, 0.42);
            border-radius: {card_radius}px;
            padding: 6px 12px;
            color: @window_fg_color;
            caret-color: @accent_color;
            font-size: 12.5px;
            box-shadow: none;
            outline-style: none;
            outline-width: 0px;
            outline-color: transparent;
        }}
        entry.ts-search:focus-within, .ts-search:focus-within {{
            border: 1px solid @accent_color;
            box-shadow: inset 0 0 0 1px alpha(@accent_color, 0.32);
            outline-style: none;
            outline-width: 0px;
            outline-color: transparent;
        }}
        entry.ts-search > text, .ts-search > text {{
            caret-color: @accent_color;
        }}
        entry.ts-search > text > selection, .ts-search > text > selection {{
            background-color: alpha(@accent_color, 0.35);
            color: @window_fg_color;
        }}
        button.ts-card {{
            background-image: linear-gradient(180deg, alpha(@window_fg_color, 0.07), alpha(@window_fg_color, 0.02));
            background-color: alpha(@card_bg_color, 0.76);
            border: 1px solid alpha(@window_fg_color, 0.14);
            border-radius: {card_radius}px;
            padding: 8px;
            box-shadow: inset 0 1px 0 alpha(white, 0.06), 0 4px 12px rgba(0, 0, 0, 0.28);
            outline-color: alpha(@accent_color, 0.72);
            transition: border-color 140ms ease, background-color 140ms ease;
        }}
        button.ts-card:hover {{
            background-image: linear-gradient(180deg, alpha(@accent_color, 0.22), alpha(@accent_color, 0.09));
            background-color: alpha(@card_bg_color, 0.88);
            border-color: alpha(@accent_color, 0.86);
        }}
        button.ts-card.ts-card-active {{
            background-image: linear-gradient(180deg, alpha(@accent_color, 0.26), alpha(@accent_color, 0.12));
            background-color: alpha(@card_bg_color, 0.90);
            border: 2px solid @accent_color;
        }}
        .ts-thumb-wrap {{
            background-color: alpha(@window_bg_color, 0.94);
            border-radius: {thumb_radius}px;
            border: 1px solid alpha(@window_fg_color, 0.12);
            min-width: 264px;
            min-height: 132px;
        }}
        .ts-card-name {{
            font-size: 13px;
            font-weight: 800;
            color: @window_fg_color;
        }}
        .ts-card-sub {{
            font-size: 10.5px;
            color: alpha(@window_fg_color, 0.72);
        }}
        .ts-chip {{
            background-color: alpha(@window_fg_color, 0.10);
            border: 1px solid alpha(@window_fg_color, 0.14);
            border-radius: {chip_radius}px;
            padding: 2px 6px;
            font-family: 'JetBrainsMono Nerd Font', monospace;
            font-size: 9.5px;
            font-weight: 700;
            color: alpha(@window_fg_color, 0.86);
        }}
        .ts-chip-accent {{
            background-color: alpha(@accent_color, 0.24);
            border: 1px solid alpha(@accent_color, 0.62);
            color: @accent_color;
        }}
        .ts-emblem {{
            color: @accent_color;
        }}
        button.ts-preset-card {{
            background-image: linear-gradient(180deg, alpha(@window_fg_color, 0.07), alpha(@window_fg_color, 0.02));
            background-color: alpha(@card_bg_color, 0.76);
            border: 1px solid alpha(@window_fg_color, 0.14);
            border-radius: {card_radius}px;
            padding: 10px 12px;
            box-shadow: inset 0 1px 0 alpha(white, 0.05), 0 3px 10px rgba(0, 0, 0, 0.24);
            outline-color: alpha(@accent_color, 0.72);
        }}
        button.ts-preset-card:hover {{
            background-image: linear-gradient(180deg, alpha(@accent_color, 0.22), alpha(@accent_color, 0.10));
            background-color: alpha(@card_bg_color, 0.88);
            border-color: alpha(@accent_color, 0.84);
        }}
        button.ts-preset-card.ts-preset-active {{
            background-image: linear-gradient(180deg, alpha(@accent_color, 0.26), alpha(@accent_color, 0.12));
            background-color: alpha(@card_bg_color, 0.90);
            border: 2px solid @accent_color;
        }}
        .ts-store-bar {{
            background-color: alpha(@card_bg_color, 0.72);
            border: 1px solid alpha(@accent_color, 0.26);
            border-radius: {card_radius}px;
            padding: 8px 12px;
        }}
        .ts-store-status {{
            font-size: 11.5px;
            font-weight: 700;
            color: alpha(@window_fg_color, 0.84);
        }}
        .ts-store-card {{
            background-image: linear-gradient(180deg, alpha(@window_fg_color, 0.06), alpha(@window_fg_color, 0.02));
            background-color: alpha(@card_bg_color, 0.80);
            border: 1px solid alpha(@window_fg_color, 0.16);
            border-radius: {card_radius}px;
            padding: 10px;
            box-shadow: inset 0 1px 0 alpha(white, 0.05), 0 4px 14px rgba(0, 0, 0, 0.30);
        }}
        .ts-store-card.ts-store-installed {{
            border-color: alpha(@accent_color, 0.65);
        }}
        button.ts-action-primary {{
            background-image: none;
            background-color: @accent_color;
            border: 1px solid @accent_color;
            border-radius: {tab_radius}px;
            padding: 5px 12px;
            font-size: 11.5px;
            font-weight: 800;
            color: @accent_fg_color;
            box-shadow: none;
            outline-color: alpha(@accent_color, 0.72);
        }}
        button.ts-action-primary:hover {{
            background-image: none;
            opacity: 0.92;
        }}
        button.ts-action-secondary {{
            background-image: none;
            background-color: alpha(@window_fg_color, 0.08);
            border: 1px solid alpha(@accent_color, 0.42);
            border-radius: {tab_radius}px;
            padding: 5px 11px;
            font-size: 11.5px;
            font-weight: 700;
            color: @window_fg_color;
            box-shadow: none;
            outline-color: alpha(@accent_color, 0.72);
        }}
        button.ts-action-secondary:hover {{
            background-image: none;
            background-color: alpha(@accent_color, 0.22);
            border-color: @accent_color;
        }}
        button.ts-action-danger {{
            background-image: none;
            background-color: alpha(@window_fg_color, 0.06);
            border: 1px solid alpha(@window_fg_color, 0.24);
            border-radius: {tab_radius}px;
            padding: 5px 10px;
            font-size: 11px;
            font-weight: 700;
            color: alpha(@window_fg_color, 0.80);
            box-shadow: none;
        }}
        button.ts-action-danger:hover {{
            background-image: none;
            background-color: alpha(@accent_color, 0.22);
            border-color: @accent_color;
            color: @window_fg_color;
        }}
        .ts-store-empty {{
            background-color: alpha(@card_bg_color, 0.64);
            border: 1px dashed alpha(@accent_color, 0.36);
            border-radius: {card_radius}px;
            padding: 24px 20px;
            color: alpha(@window_fg_color, 0.82);
            font-size: 12.5px;
        }}
        scrollbar slider {{
            background-color: alpha(@accent_color, 0.36);
            border-radius: {chip_radius}px;
            min-width: 6px;
        }}
        scrollbar slider:hover {{
            background-color: alpha(@accent_color, 0.72);
        }}
        {extra_css}
        ",
        shell_bg = st.shell_bg,
        shell_bw = ext_ui.map(|u| u.shell_bw).unwrap_or(st.shell_bw),
        shell_border = st.shell_border,
        shell_radius = ext_ui.map(|u| u.shell_radius as u8).unwrap_or(st.shell_radius),
        font_family = ext_ui.map(|u| u.font_family).unwrap_or(st.font_family),
        card_radius = ext_ui.map(|u| u.card_radius as u8).unwrap_or(st.card_radius),
        title_transform = ext_ui.map(|u| u.title_transform).unwrap_or(st.title_transform),
        tab_radius = ext_ui.map(|u| u.control_radius).unwrap_or(st.tab_radius),
        thumb_radius = ext_ui.map(|u| u.thumb_radius as u8).unwrap_or(st.thumb_radius),
        chip_radius = ext_ui.map(|u| u.pill_radius.min(12) as u8).unwrap_or(st.chip_radius),
        extra_css = st.extra_css,
    )
}

fn ensure_thumb_named(wp_path: &Path, thumb_dir: &Path, key: &str) -> Option<PathBuf> {
    let dst = thumb_dir.join(format!("{key}.png"));
    let fresh = fs::metadata(&dst)
        .and_then(|dm| {
            let sm = fs::metadata(wp_path)?;
            Ok(dm.modified()? >= sm.modified()?)
        })
        .unwrap_or(false);
    if fresh {
        return Some(dst);
    }
    let pb = Pixbuf::from_file_at_scale(wp_path, THUMB_W, THUMB_H, false).ok()?;
    let _ = fs::create_dir_all(thumb_dir);
    pb.savev(&dst, "png", &[]).ok()?;
    Some(dst)
}

fn make_chip(text: &str, accent: bool) -> Label {
    let lbl = Label::new(Some(text));
    lbl.add_css_class("ts-chip");
    if accent {
        lbl.add_css_class("ts-chip-accent");
    }
    lbl
}

fn load_emblem_image(dotfiles: &Path, icon_name: &str) -> Image {
    let svg_path = dotfiles
        .join("config/wayle/icons")
        .join(format!("{icon_name}.svg"));
    let img = if svg_path.is_file() {
        Image::from_file(&svg_path)
    } else {
        Image::from_icon_name("preferences-desktop-theme-symbolic")
    };
    img.set_pixel_size(18);
    img.add_css_class("ts-emblem");
    img
}

pub fn launch_picker(initial_tab: PickerTab) -> glib::ExitCode {
    if std::env::var_os("GTK_A11Y").is_none() {
        std::env::set_var("GTK_A11Y", "none");
    }

    let sock = socket_path();
    if let Ok(mut stream) = UnixStream::connect(&sock) {
        let _ = stream.write_all(b"toggle\n");
        return glib::ExitCode::SUCCESS;
    }
    let _ = fs::remove_file(&sock);

    let app = Application::builder().application_id(APP_ID).build();
    let sock_ui = sock.clone();
    app.connect_activate(move |app| {
        build_picker_ui(app, initial_tab, sock_ui.clone());
    });
    let code = app.run_with_args(&Vec::<String>::new());
    let _ = fs::remove_file(&sock);
    code
}

fn build_picker_ui(app: &Application, initial_tab: PickerTab, sock_path: PathBuf) {
    if let Some(settings) = gtk4::Settings::default() {
        settings.set_gtk_application_prefer_dark_theme(true);
    }

    let dotfiles = dotfiles_dir();
    let active_theme = read_active_theme_id();
    let active_preset = read_active_preset_id();
    let active_ext_slug = soberano_theme_style::active_external_slug();
    let installed_ext = list_installed_external_themes();
    let active_ext = active_ext_slug
        .as_deref()
        .and_then(|slug| installed_ext.iter().find(|e| e.slug == slug));
    let theme_style = studio_style(active_theme);

    let provider = CssProvider::new();
    provider.load_from_string(&build_css(active_theme));
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_USER,
        );
    }

    let window = Window::builder()
        .application(app)
        .title("Soberano Theme Studio")
        .build();
    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_keyboard_mode(KeyboardMode::Exclusive);
    window.set_exclusive_zone(-1);
    window.set_namespace(Some("soberano-theme-studio"));
    for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        window.set_anchor(edge, true);
    }

    let shell = GtkBox::new(Orientation::Vertical, 12);
    shell.add_css_class("ts-shell");
    shell.set_halign(gtk4::Align::Center);
    shell.set_valign(gtk4::Align::Center);
    shell.set_size_request(960, 636);

    // Header row with active theme SVG emblem & adaptive themed studio identity
    let hdr = GtkBox::new(Orientation::Horizontal, 10);
    hdr.add_css_class("ts-header");
    let cur_spec = THEMES.iter().find(|t| t.id == active_theme).unwrap_or(&THEMES[0]);
    let hero_emblem = GtkBox::new(Orientation::Horizontal, 0);
    hero_emblem.add_css_class("ts-hero-emblem");
    hero_emblem.set_valign(gtk4::Align::Center);
    let hero_icon_name = active_ext
        .map(|e| e.dash_icon.as_str())
        .unwrap_or(cur_spec.dash_icon);
    let hero_img = load_emblem_image(&dotfiles, hero_icon_name);
    hero_img.set_pixel_size(24);
    hero_emblem.append(&hero_img);

    let title_col = GtkBox::new(Orientation::Vertical, 2);
    let header_title_text = active_ext
        .and_then(|e| e.studio_title.as_deref().or(Some(e.name.as_str())))
        .unwrap_or(theme_style.studio_title);
    let title = Label::new(Some(header_title_text));
    title.add_css_class("ts-title");
    title.set_halign(gtk4::Align::Start);
    let sub_text = if let Some(ext) = active_ext {
        format!(
            "Ativo: Loja • {} ({})  •  Preset #{:02}  •  100% Adaptável via Matugen",
            ext.name, ext.slug, active_preset
        )
    } else {
        format!(
            "Ativo: #{:02} {}  •  Preset #{:02}  •  100% Adaptável via Matugen",
            active_theme, cur_spec.name, active_preset
        )
    };
    let sub = Label::new(Some(&sub_text));
    sub.add_css_class("ts-sub");
    sub.set_halign(gtk4::Align::Start);
    title_col.append(&title);
    title_col.append(&sub);
    title_col.set_hexpand(true);

    let total_local_themes = THEMES.len() + installed_ext.len();
    let tab_themes = Button::with_label(&format!("Temas · {total_local_themes}"));
    tab_themes.add_css_class("ts-tab-btn");
    let tab_presets = Button::with_label("Barras · 26");
    tab_presets.add_css_class("ts-tab-btn");
    let tab_store = Button::with_label("Loja · GitHub");
    tab_store.add_css_class("ts-tab-btn");

    let btn_close = Button::with_label("✕");
    btn_close.add_css_class("ts-close");

    hdr.append(&hero_emblem);
    hdr.append(&title_col);
    hdr.append(&tab_themes);
    hdr.append(&tab_presets);
    hdr.append(&tab_store);
    hdr.append(&btn_close);
    shell.append(&hdr);

    // Live Search Bar
    let search = SearchEntry::new();
    search.add_css_class("ts-search");
    search.set_placeholder_text(Some(
        "Buscar tema, barra, shader, loja ou estilo (ex: dual-edge, chronos, sonar, vertical, hud)...",
    ));
    shell.append(&search);

    // Stack with Themes Grid + Presets Grid + Store Tab
    let stack = Stack::new();
    stack.set_vexpand(true);
    stack.set_hexpand(true);

    // --- Tab 1: 23 Built-in Themes + Installed Store Themes Visual Grid ---
    let theme_flow = FlowBox::new();
    theme_flow.set_valign(gtk4::Align::Start);
    theme_flow.set_max_children_per_line(3);
    theme_flow.set_min_children_per_line(3);
    theme_flow.set_homogeneous(true);
    theme_flow.set_column_spacing(10);
    theme_flow.set_row_spacing(10);
    theme_flow.set_selection_mode(gtk4::SelectionMode::None);

    let mut thumb_slots: Vec<(String, PathBuf, Picture)> =
        Vec::with_capacity(THEMES.len() + installed_ext.len());
    let mut theme_cards: Vec<(String, gtk4::FlowBoxChild)> =
        Vec::with_capacity(THEMES.len() + installed_ext.len());

    let app_for_close = app.clone();
    let sock_for_close = sock_path.clone();
    let close_window = Rc::new(move || {
        let _ = fs::remove_file(&sock_for_close);
        app_for_close.quit();
    });

    // Installed Store themes appear first with a crisp `LOJA` badge
    for ext in &installed_ext {
        let is_active = active_ext_slug.as_deref() == Some(ext.slug.as_str());
        let btn = Button::new();
        btn.add_css_class("ts-card");
        if is_active {
            btn.add_css_class("ts-card-active");
        }

        let card = GtkBox::new(Orientation::Vertical, 6);
        let pic = Picture::new();
        pic.set_content_fit(ContentFit::Cover);
        pic.set_size_request(THUMB_W, THUMB_H);
        pic.add_css_class("ts-thumb-wrap");
        pic.set_can_shrink(true);
        card.append(&pic);

        let top_meta = GtkBox::new(Orientation::Horizontal, 6);
        top_meta.append(&load_emblem_image(&dotfiles, &ext.dash_icon));
        let name_lbl = Label::new(Some(&ext.name));
        name_lbl.add_css_class("ts-card-name");
        name_lbl.set_halign(gtk4::Align::Start);
        name_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        name_lbl.set_hexpand(true);
        top_meta.append(&name_lbl);
        if is_active {
            top_meta.append(&make_chip("ATIVO", true));
        } else {
            top_meta.append(&make_chip("LOJA", true));
        }
        card.append(&top_meta);

        let chips = GtkBox::new(Orientation::Horizontal, 4);
        let base_p = resolve_preset(&ext.base_preset.to_string()).unwrap_or(&PRESETS[1]);
        chips.append(&make_chip(
            ext.wayle_location.as_deref().unwrap_or(base_p.location.label_pt()),
            false,
        ));
        chips.append(&make_chip(&format!("v{}", ext.version), false));
        if let Some(first_tag) = ext.tags.first() {
            chips.append(&make_chip(first_tag, false));
        }
        card.append(&chips);

        btn.set_child(Some(&card));

        let arg = format!("ext:{}", ext.slug);
        let closer = Rc::clone(&close_window);
        btn.connect_clicked(move |_| {
            closer();
            spawn_self_detached(&[arg.clone()]);
        });

        let child = gtk4::FlowBoxChild::new();
        child.set_child(Some(&btn));
        theme_flow.insert(&child, -1);

        let hay = format!(
            "loja ext {} {} {} {} {}",
            ext.slug,
            ext.name,
            ext.tagline,
            ext.author,
            ext.tags.join(" ")
        )
        .to_ascii_lowercase();
        theme_cards.push((hay, child));
        thumb_slots.push((format!("ext-{}", ext.slug), ext.preview_path(), pic));
    }

    for t in THEMES {
        let preset = resolve_preset(&t.wayle_preset.to_string()).unwrap_or(&PRESETS[1]);
        let is_active = active_ext_slug.is_none() && t.id == active_theme;
        let btn = Button::new();
        btn.add_css_class("ts-card");
        if is_active {
            btn.add_css_class("ts-card-active");
        }

        let card = GtkBox::new(Orientation::Vertical, 6);
        let pic = Picture::new();
        pic.set_content_fit(ContentFit::Cover);
        pic.set_size_request(THUMB_W, THUMB_H);
        pic.add_css_class("ts-thumb-wrap");
        pic.set_can_shrink(true);
        card.append(&pic);

        let top_meta = GtkBox::new(Orientation::Horizontal, 6);
        top_meta.append(&load_emblem_image(&dotfiles, t.dash_icon));
        let name_lbl = Label::new(Some(&format!("{:02} · {}", t.id, t.name)));
        name_lbl.add_css_class("ts-card-name");
        name_lbl.set_halign(gtk4::Align::Start);
        name_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        name_lbl.set_hexpand(true);
        top_meta.append(&name_lbl);
        if is_active {
            top_meta.append(&make_chip("ATIVO", true));
        }
        card.append(&top_meta);

        let chips = GtkBox::new(Orientation::Horizontal, 4);
        chips.append(&make_chip(preset.location.label_pt(), false));
        chips.append(&make_chip(preset.hud_companion.badge(), false));
        if t.shader != "off" {
            chips.append(&make_chip(t.shader, false));
        }
        card.append(&chips);

        btn.set_child(Some(&card));

        let tid = t.id;
        let closer = Rc::clone(&close_window);
        btn.connect_clicked(move |_| {
            closer();
            spawn_self_detached(&[tid.to_string()]);
        });

        let child = gtk4::FlowBoxChild::new();
        child.set_child(Some(&btn));
        theme_flow.insert(&child, -1);

        let hay = format!(
            "{:02} {} {} {} {} {} {}",
            t.id,
            t.name,
            t.tagline,
            t.shader,
            preset.location.label_pt(),
            preset.title,
            t.aliases.join(" ")
        )
        .to_ascii_lowercase();
        theme_cards.push((hay, child));
        thumb_slots.push((
            format!("theme-{:02}", t.id),
            dotfiles.join("wallpapers").join(t.wallpaper_file),
            pic,
        ));
    }

    let theme_scroll = ScrolledWindow::new();
    theme_scroll.set_vexpand(true);
    theme_scroll.set_hexpand(true);
    theme_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    theme_scroll.set_child(Some(&theme_flow));
    stack.add_named(&theme_scroll, Some("themes"));

    // --- Tab 2: 26 Wayle Bar Presets Grid ---
    let preset_flow = FlowBox::new();
    preset_flow.set_valign(gtk4::Align::Start);
    preset_flow.set_max_children_per_line(2);
    preset_flow.set_min_children_per_line(2);
    preset_flow.set_homogeneous(true);
    preset_flow.set_column_spacing(10);
    preset_flow.set_row_spacing(8);
    preset_flow.set_selection_mode(gtk4::SelectionMode::None);

    let mut preset_cards: Vec<(String, gtk4::FlowBoxChild)> = Vec::with_capacity(PRESETS.len());
    for p in PRESETS {
        let btn = Button::new();
        btn.add_css_class("ts-preset-card");
        if p.id == active_preset {
            btn.add_css_class("ts-preset-active");
        }

        let col = GtkBox::new(Orientation::Vertical, 5);
        let row1 = GtkBox::new(Orientation::Horizontal, 6);
        let lbl = Label::new(Some(&format!("#{:02} · {}", p.id, p.title)));
        lbl.add_css_class("ts-card-name");
        lbl.set_halign(gtk4::Align::Start);
        lbl.set_hexpand(true);
        row1.append(&lbl);
        if p.id == active_preset {
            row1.append(&make_chip("ATIVO", true));
        }
        col.append(&row1);

        let desc = Label::new(Some(p.summary));
        desc.add_css_class("ts-card-sub");
        desc.set_halign(gtk4::Align::Start);
        desc.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        col.append(&desc);

        let chips = GtkBox::new(Orientation::Horizontal, 4);
        chips.append(&make_chip(p.location.label_pt(), true));
        chips.append(&make_chip(p.hud_companion.badge(), false));
        chips.append(&make_chip(&format!("R:{}px", p.hypr.rounding), false));
        chips.append(&make_chip(&format!("G:{}px", p.hypr.gaps_in), false));
        col.append(&chips);

        btn.set_child(Some(&col));
        let pid = p.id;
        let closer = Rc::clone(&close_window);
        btn.connect_clicked(move |_| {
            closer();
            spawn_self_detached(&["preset".to_string(), pid.to_string()]);
        });

        let child = gtk4::FlowBoxChild::new();
        child.set_child(Some(&btn));
        preset_flow.insert(&child, -1);

        let hay = format!(
            "{:02} {} {} {} {} {}",
            p.id,
            p.title,
            p.short_name,
            p.summary,
            p.location.label_pt(),
            p.scss_partial
        )
        .to_ascii_lowercase();
        preset_cards.push((hay, child));
    }

    let preset_scroll = ScrolledWindow::new();
    preset_scroll.set_vexpand(true);
    preset_scroll.set_hexpand(true);
    preset_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    preset_scroll.set_child(Some(&preset_flow));
    stack.add_named(&preset_scroll, Some("presets"));

    // --- Tab 3: GitHub Theme Store (Sob demanda, SHA-256 verificado) ---
    enum StoreMsg {
        Registry(Result<(StoreRegistry, bool), String>),
        Preview(String, PathBuf),
        Installed {
            slug: String,
            apply: bool,
            res: Result<String, String>,
        },
        Removed {
            slug: String,
            res: Result<bool, String>,
        },
    }

    let (store_tx, store_rx) = mpsc::channel::<StoreMsg>();
    let store_page = GtkBox::new(Orientation::Vertical, 10);
    store_page.set_vexpand(true);
    store_page.set_hexpand(true);

    let store_bar = GtkBox::new(Orientation::Horizontal, 8);
    store_bar.add_css_class("ts-store-bar");
    let (reg_url_display, _) = resolve_registry_url();
    let store_status_lbl = Label::new(Some("Clique na aba Loja para consultar o catálogo GitHub (SHA-256 verificado)."));
    store_status_lbl.add_css_class("ts-store-status");
    store_status_lbl.set_halign(gtk4::Align::Start);
    store_status_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    store_status_lbl.set_hexpand(true);
    let btn_refresh_store = Button::with_label("↻ Atualizar");
    btn_refresh_store.add_css_class("ts-action-secondary");
    store_bar.append(&store_status_lbl);
    store_bar.append(&btn_refresh_store);
    store_page.append(&store_bar);

    let store_flow = FlowBox::new();
    store_flow.set_valign(gtk4::Align::Start);
    store_flow.set_max_children_per_line(2);
    store_flow.set_min_children_per_line(2);
    store_flow.set_homogeneous(true);
    store_flow.set_column_spacing(10);
    store_flow.set_row_spacing(10);
    store_flow.set_selection_mode(gtk4::SelectionMode::None);

    let store_scroll = ScrolledWindow::new();
    store_scroll.set_vexpand(true);
    store_scroll.set_hexpand(true);
    store_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    store_scroll.set_child(Some(&store_flow));
    store_page.append(&store_scroll);
    stack.add_named(&store_page, Some("store"));

    let store_cards_rc: Rc<RefCell<Vec<(String, gtk4::FlowBoxChild)>>> =
        Rc::new(RefCell::new(Vec::new()));
    let store_pics_rc: Rc<RefCell<HashMap<String, Picture>>> =
        Rc::new(RefCell::new(HashMap::new()));
    let store_loaded = Rc::new(Cell::new(false));
    let store_entries_rc: Rc<RefCell<(Vec<StoreEntry>, bool)>> =
        Rc::new(RefCell::new((Vec::new(), false)));

    let trigger_store_fetch = {
        let tx = store_tx.clone();
        let lbl = store_status_lbl.clone();
        let loaded_flag = Rc::clone(&store_loaded);
        Rc::new(move |force: bool| {
            loaded_flag.set(true);
            lbl.set_text("Consultando catálogo remoto de temas (GitHub)...");
            let tx_bg = tx.clone();
            thread::spawn(move || {
                let res = fetch_registry(force);
                let _ = tx_bg.send(StoreMsg::Registry(res));
            });
        })
    };

    {
        let f = Rc::clone(&trigger_store_fetch);
        btn_refresh_store.connect_clicked(move |_| f(true));
    }

    let rebuild_store_grid: Rc<dyn Fn()> = {
        let flow = store_flow.clone();
        let cards_ref = Rc::clone(&store_cards_rc);
        let pics_ref = Rc::clone(&store_pics_rc);
        let entries_ref = Rc::clone(&store_entries_rc);
        let status_lbl = store_status_lbl.clone();
        let search_for_store = search.clone();
        let tx_actions = store_tx.clone();
        let closer_store = Rc::clone(&close_window);
        let reg_url_str = reg_url_display.clone();

        Rc::new(move || {
            while let Some(child) = flow.first_child() {
                flow.remove(&child);
            }
            cards_ref.borrow_mut().clear();
            pics_ref.borrow_mut().clear();

            let (entries, is_custom) = entries_ref.borrow().clone();
            let installed_now = list_installed_external_themes();
            let active_now = soberano_theme_style::active_external_slug();
            let q = search_for_store.text().trim().to_ascii_lowercase();

            if entries.is_empty() {
                let empty = Label::new(Some(&format!(
                    "Nenhum tema remoto carregado ainda.\n\n\
                     Catálogo configurado: {reg_url_str}\n\
                     Empacote temas com tools/pack-theme.sh ou defina SOBERANO_STORE_URL."
                )));
                empty.add_css_class("ts-store-empty");
                empty.set_wrap(true);
                empty.set_halign(gtk4::Align::Fill);
                let child = gtk4::FlowBoxChild::new();
                child.set_child(Some(&empty));
                flow.insert(&child, -1);
                return;
            }

            for entry in entries {
                let is_installed = installed_now.iter().any(|i| i.slug == entry.slug);
                let is_active = active_now.as_deref() == Some(entry.slug.as_str());

                let card = GtkBox::new(Orientation::Vertical, 7);
                card.add_css_class("ts-store-card");
                if is_installed {
                    card.add_css_class("ts-store-installed");
                }

                let pic = Picture::new();
                pic.set_content_fit(ContentFit::Cover);
                pic.set_size_request(380, 168);
                pic.set_vexpand(false);
                pic.set_valign(gtk4::Align::Start);
                pic.add_css_class("ts-thumb-wrap");
                pic.set_can_shrink(true);
                card.append(&pic);

                let row1 = GtkBox::new(Orientation::Horizontal, 6);
                let name_lbl = Label::new(Some(&entry.name));
                name_lbl.add_css_class("ts-card-name");
                name_lbl.set_halign(gtk4::Align::Start);
                name_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                name_lbl.set_hexpand(true);
                row1.append(&name_lbl);
                if is_active {
                    row1.append(&make_chip("ATIVO", true));
                } else if is_installed {
                    row1.append(&make_chip("INSTALADO", true));
                }
                row1.append(&make_chip(&format_size_mb(entry.size_bytes), false));
                card.append(&row1);

                let sub_lbl = Label::new(Some(&format!(
                    "{}  •  v{} por {}",
                    if entry.tagline.is_empty() {
                        "Pacote declarativo Soberano"
                    } else {
                        entry.tagline.as_str()
                    },
                    entry.version,
                    if entry.author.is_empty() {
                        "Soberano"
                    } else {
                        entry.author.as_str()
                    }
                )));
                sub_lbl.add_css_class("ts-card-sub");
                sub_lbl.set_halign(gtk4::Align::Start);
                sub_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                card.append(&sub_lbl);

                let chips = GtkBox::new(Orientation::Horizontal, 4);
                for tag in entry.tags.iter().take(4) {
                    chips.append(&make_chip(tag, false));
                }
                chips.append(&make_chip("SHA-256", false));
                card.append(&chips);

                let actions = GtkBox::new(Orientation::Horizontal, 6);
                if is_installed {
                    let btn_apply = Button::with_label("✓ Aplicar");
                    btn_apply.add_css_class("ts-action-primary");
                    btn_apply.set_hexpand(true);
                    let slug_a = entry.slug.clone();
                    let cl = Rc::clone(&closer_store);
                    btn_apply.connect_clicked(move |_| {
                        cl();
                        spawn_self_detached(&[format!("ext:{slug_a}")]);
                    });

                    let btn_rm = Button::with_label("✕ Remover");
                    btn_rm.add_css_class("ts-action-danger");
                    let slug_r = entry.slug.clone();
                    let tx_r = tx_actions.clone();
                    let st_r = status_lbl.clone();
                    btn_rm.connect_clicked(move |b| {
                        b.set_sensitive(false);
                        st_r.set_text(&format!("Removendo '{}'...", slug_r));
                        let s = slug_r.clone();
                        let tx = tx_r.clone();
                        thread::spawn(move || {
                            let res = remove_external_theme(&s);
                            let _ = tx.send(StoreMsg::Removed { slug: s, res });
                        });
                    });
                    actions.append(&btn_apply);
                    actions.append(&btn_rm);
                } else {
                    let btn_inst_apply = Button::with_label("⬇ Instalar & Aplicar");
                    btn_inst_apply.add_css_class("ts-action-primary");
                    btn_inst_apply.set_hexpand(true);
                    let e1 = entry.clone();
                    let tx1 = tx_actions.clone();
                    let st1 = status_lbl.clone();
                    btn_inst_apply.connect_clicked(move |b| {
                        b.set_sensitive(false);
                        st1.set_text(&format!(
                            "Baixando '{}' e validando SHA-256...",
                            e1.name
                        ));
                        let ec = e1.clone();
                        let tx = tx1.clone();
                        thread::spawn(move || {
                            let res = install_store_theme(&ec, is_custom).map(|t| t.name);
                            let _ = tx.send(StoreMsg::Installed {
                                slug: ec.slug,
                                apply: true,
                                res,
                            });
                        });
                    });

                    let btn_inst_only = Button::with_label("⬇ Baixar");
                    btn_inst_only.add_css_class("ts-action-secondary");
                    let e2 = entry.clone();
                    let tx2 = tx_actions.clone();
                    let st2 = status_lbl.clone();
                    btn_inst_only.connect_clicked(move |b| {
                        b.set_sensitive(false);
                        st2.set_text(&format!("Baixando '{}'...", e2.name));
                        let ec = e2.clone();
                        let tx = tx2.clone();
                        thread::spawn(move || {
                            let res = install_store_theme(&ec, is_custom).map(|t| t.name);
                            let _ = tx.send(StoreMsg::Installed {
                                slug: ec.slug,
                                apply: false,
                                res,
                            });
                        });
                    });
                    actions.append(&btn_inst_apply);
                    actions.append(&btn_inst_only);
                }
                card.append(&actions);

                let child = gtk4::FlowBoxChild::new();
                child.set_child(Some(&card));
                let hay = format!(
                    "{} {} {} {} {}",
                    entry.slug,
                    entry.name,
                    entry.tagline,
                    entry.author,
                    entry.tags.join(" ")
                )
                .to_ascii_lowercase();
                child.set_visible(q.is_empty() || hay.contains(&q));
                flow.insert(&child, -1);

                cards_ref.borrow_mut().push((hay, child));
                pics_ref.borrow_mut().insert(entry.slug.clone(), pic);

                // Kick off async preview fetch (cached on disk)
                if !entry.preview_url.is_empty() {
                    let e_prev = entry.clone();
                    let tx_prev = tx_actions.clone();
                    thread::spawn(move || {
                        if let Some(p) = download_store_preview(&e_prev, is_custom) {
                            let _ = tx_prev.send(StoreMsg::Preview(e_prev.slug, p));
                        }
                    });
                }
            }
        })
    };

    // Poll Store worker messages on GTK4 main loop (thread-safe, 80ms)
    {
        let status_lbl = store_status_lbl.clone();
        let entries_ref = Rc::clone(&store_entries_rc);
        let pics_ref = Rc::clone(&store_pics_rc);
        let rebuild = Rc::clone(&rebuild_store_grid);
        let closer_rx = Rc::clone(&close_window);
        glib::timeout_add_local(Duration::from_millis(80), move || {
            while let Ok(msg) = store_rx.try_recv() {
                match msg {
                    StoreMsg::Registry(Ok((reg, is_custom))) => {
                        let n = reg.themes.len();
                        let updated = if reg.updated_at.is_empty() {
                            String::new()
                        } else {
                            format!(" • atualizado {}", reg.updated_at)
                        };
                        status_lbl.set_text(&format!(
                            "Loja Soberano: {n} tema(s) verificado(s) com SHA-256{updated}"
                        ));
                        *entries_ref.borrow_mut() = (reg.themes, is_custom);
                        rebuild();
                    }
                    StoreMsg::Registry(Err(err)) => {
                        status_lbl.set_text(&format!("Catálogo offline/indisponível: {err}"));
                        *entries_ref.borrow_mut() = (Vec::new(), false);
                        rebuild();
                    }
                    StoreMsg::Preview(slug, path) => {
                        if let Some(pic) = pics_ref.borrow().get(&slug) {
                            if let Ok(pb) = Pixbuf::from_file_at_scale(&path, 420, 168, false) {
                                #[allow(deprecated)]
                                let tex = gdk::Texture::for_pixbuf(&pb);
                                pic.set_paintable(Some(&tex));
                            } else {
                                pic.set_filename(Some(&path));
                            }
                        }
                    }
                    StoreMsg::Installed { slug, apply, res } => match res {
                        Ok(name) => {
                            status_lbl.set_text(&format!("✓ '{name}' instalado e validado (SHA-256 OK)."));
                            if apply {
                                closer_rx();
                                spawn_self_detached(&[format!("ext:{slug}")]);
                                return glib::ControlFlow::Break;
                            }
                            rebuild();
                        }
                        Err(err) => {
                            status_lbl.set_text(&format!("✗ Erro ao instalar '{slug}': {err}"));
                            rebuild();
                        }
                    },
                    StoreMsg::Removed { slug, res } => match res {
                        Ok(was_active) => {
                            status_lbl.set_text(&format!("✓ Tema '{slug}' removido."));
                            if was_active {
                                spawn_self_detached(&["1".to_string()]);
                            }
                            rebuild();
                        }
                        Err(err) => {
                            status_lbl.set_text(&format!("✗ Erro ao remover '{slug}': {err}"));
                            rebuild();
                        }
                    },
                }
            }
            glib::ControlFlow::Continue
        });
    }

    shell.append(&stack);

    // Tab switching state (3 tabs: Temas / Barras / Loja)
    let set_tab = {
        let st = stack.clone();
        let b1 = tab_themes.clone();
        let b2 = tab_presets.clone();
        let b3 = tab_store.clone();
        let loaded_flag = Rc::clone(&store_loaded);
        let fetcher = Rc::clone(&trigger_store_fetch);
        Rc::new(move |tab: PickerTab| {
            b1.remove_css_class("ts-tab-active");
            b2.remove_css_class("ts-tab-active");
            b3.remove_css_class("ts-tab-active");
            match tab {
                PickerTab::Themes => {
                    st.set_visible_child_name("themes");
                    b1.add_css_class("ts-tab-active");
                }
                PickerTab::Presets => {
                    st.set_visible_child_name("presets");
                    b2.add_css_class("ts-tab-active");
                }
                PickerTab::Store => {
                    st.set_visible_child_name("store");
                    b3.add_css_class("ts-tab-active");
                    if !loaded_flag.get() {
                        fetcher(false);
                    }
                }
            }
        })
    };
    set_tab(initial_tab);
    {
        let f = Rc::clone(&set_tab);
        tab_themes.connect_clicked(move |_| f(PickerTab::Themes));
    }
    {
        let f = Rc::clone(&set_tab);
        tab_presets.connect_clicked(move |_| f(PickerTab::Presets));
    }
    {
        let f = Rc::clone(&set_tab);
        tab_store.connect_clicked(move |_| f(PickerTab::Store));
    }
    {
        let closer = Rc::clone(&close_window);
        btn_close.connect_clicked(move |_| closer());
    }

    // Live Search Filter (covers Temas + Barras + Loja simultaneously)
    {
        let tc = Rc::new(theme_cards);
        let pc = Rc::new(preset_cards);
        let sc = Rc::clone(&store_cards_rc);
        search.connect_search_changed(move |entry| {
            let q = entry.text().trim().to_ascii_lowercase();
            for (hay, child) in tc.iter() {
                child.set_visible(q.is_empty() || hay.contains(&q));
            }
            for (hay, child) in pc.iter() {
                child.set_visible(q.is_empty() || hay.contains(&q));
            }
            for (hay, child) in sc.borrow().iter() {
                child.set_visible(q.is_empty() || hay.contains(&q));
            }
        });
    }

    // Async Thumbnail Loader (background thread -> glib MainContext)
    let thumb_dir = cache_dir().join("soberano-theme-thumbs");
    let slots_map: Rc<RefCell<Vec<(String, Picture)>>> = Rc::new(RefCell::new(
        thumb_slots
            .iter()
            .map(|(key, _, pic)| (key.clone(), pic.clone()))
            .collect(),
    ));
    let jobs: Vec<(String, PathBuf)> = thumb_slots
        .into_iter()
        .map(|(key, p, _)| (key, p))
        .collect();
    thread_local! {
        static THUMB_SLOTS: RefCell<Option<Rc<RefCell<Vec<(String, Picture)>>>>> = const { RefCell::new(None) };
    }
    THUMB_SLOTS.with(|cell| *cell.borrow_mut() = Some(Rc::clone(&slots_map)));

    thread::spawn(move || {
        for (key, wp_path) in jobs {
            if let Some(thumb_path) = ensure_thumb_named(&wp_path, &thumb_dir, &key) {
                let k_ui = key.clone();
                glib::MainContext::default().invoke(move || {
                    THUMB_SLOTS.with(|cell| {
                        if let Some(list) = cell.borrow().as_ref() {
                            if let Some((_, pic)) = list.borrow().iter().find(|(k, _)| k == &k_ui) {
                                pic.set_filename(Some(&thumb_path));
                            }
                        }
                    });
                });
            }
        }
    });

    // Backdrop + Click-outside close + Esc close
    let backdrop = GtkBox::new(Orientation::Vertical, 0);
    backdrop.add_css_class("ts-backdrop");
    backdrop.set_hexpand(true);
    backdrop.set_vexpand(true);
    backdrop.set_valign(gtk4::Align::Fill);
    backdrop.set_halign(gtk4::Align::Fill);
    shell.set_vexpand(true);
    shell.set_hexpand(true);
    backdrop.append(&shell);
    window.set_child(Some(&backdrop));

    let key_ctrl = EventControllerKey::new();
    {
        let closer = Rc::clone(&close_window);
        key_ctrl.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                closer();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
    }
    window.add_controller(key_ctrl);

    let click_ctrl = GestureClick::new();
    click_ctrl.set_propagation_phase(gtk4::PropagationPhase::Bubble);
    {
        let closer = Rc::clone(&close_window);
        let bd = backdrop.clone();
        let sh = shell.clone();
        click_ctrl.connect_pressed(move |_, _, x, y| {
            let pt = Point::new(x as f32, y as f32);
            let inside = sh
                .compute_bounds(&bd)
                .map(|b| b.contains_point(&pt))
                .unwrap_or(false);
            if !inside {
                closer();
            }
        });
    }
    backdrop.add_controller(click_ctrl);

    // Single-instance Unix toggle socket
    if let Ok(listener) = UnixListener::bind(&sock_path) {
        let sock_clone = sock_path.clone();
        thread::spawn(move || {
            if listener.incoming().next().is_some() {
                glib::MainContext::default().invoke(move || {
                    let _ = fs::remove_file(&sock_clone);
                    if let Some(a) = gtk4::gio::Application::default() {
                        a.quit();
                    }
                });
            }
        });
    }

    window.present();
    search.grab_focus();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_style_covers_all_23_themes_with_zero_hardcoded_hex_in_extra_css() {
        for id in 1..=23 {
            let st = studio_style(id);
            assert!(!st.studio_title.is_empty());
            assert!(
                !st.extra_css.contains('#'),
                "Theme {id} studio extra_css must not hardcode hex colors"
            );
            let css = build_css(id);
            assert!(css.contains("@accent_color"));
        }
        assert_eq!(studio_style(21).shell_radius, 0);
        assert_eq!(studio_style(23).shell_radius, 22);
    }
}
