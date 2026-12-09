//! Shared 23-theme adaptive visual grammar for the Soberano GTK4 Rust suite.
//!
//! Zero external crate dependencies. Every style is 100% wallpaper-adaptive via
//! Matugen tokens (zero hardcoded theme `#rrggbb` hex colors in generated CSS).

use std::env;
use std::fs;
use std::path::PathBuf;

pub const THEME_COUNT: u8 = 23;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeUiStyle {
    pub theme_id: u8,
    pub slug: &'static str,
    pub display_name: &'static str,
    pub shell_bg_alpha: f32,
    pub shell_border_alpha: f32,
    pub neutral_shell_border: bool,
    pub shell_bw: u8,
    pub shell_radius: u16,
    pub card_radius: u16,
    pub control_radius: u16,
    pub pill_radius: u16,
    pub thumb_radius: u16,
    pub font_family: &'static str,
    pub title_transform: &'static str,
    pub letter_spacing: &'static str,
}

pub const ACTIVE_THEME_FILE: &str = "soberano_active_theme.txt";

/// Reads the active Soberano theme ID (`1..=23`) from `~/.cache/soberano_active_theme.txt`.
pub fn active_theme_id() -> u8 {
    let cache = env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(env::var("HOME").unwrap_or_default()).join(".cache"));
    fs::read_to_string(cache.join(ACTIVE_THEME_FILE))
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .filter(|&id| (1..=THEME_COUNT).contains(&id))
        .unwrap_or(1)
}

/// Loads Matugen `@define-color` lines from `~/.config/gtk-4.0/colors.css`
/// (with fallback to `gtk.css` and a dark neutral slate palette if missing).
pub fn load_matugen_gtk_css() -> String {
    let home = env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let base = PathBuf::from(home).join(".config/gtk-4.0");
    for filename in ["colors.css", "gtk.css"] {
        if let Ok(content) = fs::read_to_string(base.join(filename)) {
            let defines: Vec<&str> = content
                .lines()
                .filter(|l| l.trim_start().starts_with("@define-color"))
                .collect();
            if !defines.is_empty() {
                let mut out = defines.join("\n");
                out.push('\n');
                if !out.contains("destructive_color") {
                    out.push_str("@define-color destructive_color #ffb4ab;\n");
                }
                if !out.contains("accent_fg_color") {
                    out.push_str("@define-color accent_fg_color #0c1016;\n");
                }
                if !out.contains("headerbar_bg_color") {
                    out.push_str("@define-color headerbar_bg_color #1c2026;\n");
                }
                return out;
            }
        }
    }
    String::from(
        "@define-color accent_color #8cb4e8;\n\
         @define-color accent_fg_color #0c1016;\n\
         @define-color window_bg_color #12151a;\n\
         @define-color window_fg_color #e4e8f0;\n\
         @define-color card_bg_color #1d222b;\n\
         @define-color headerbar_bg_color #1a1f27;\n\
         @define-color destructive_color #ffb4ab;\n",
    )
}

impl ThemeUiStyle {
    /// Returns the active theme's visual grammar.
    pub fn active() -> Self {
        Self::for_theme(active_theme_id())
    }

    /// Returns the visual grammar for a specific theme ID (`1..=23`).
    pub fn for_theme(theme_id: u8) -> Self {
        match theme_id {
            1 => Self {
                theme_id: 1,
                slug: "nordic",
                display_name: "Nordic Slate",
                shell_bg_alpha: 0.95,
                shell_border_alpha: 0.44,
                neutral_shell_border: false,
                shell_bw: 1,
                shell_radius: 14,
                card_radius: 10,
                control_radius: 10,
                pill_radius: 8,
                thumb_radius: 8,
                font_family: "'Inter', 'Noto Sans', sans-serif",
                title_transform: "none",
                letter_spacing: "0.35px",
            },
            2 => Self {
                theme_id: 2,
                slug: "cyberpunk",
                display_name: "Cyberpunk Glow",
                shell_bg_alpha: 0.96,
                shell_border_alpha: 0.85,
                neutral_shell_border: false,
                shell_bw: 2,
                shell_radius: 0,
                card_radius: 0,
                control_radius: 0,
                pill_radius: 0,
                thumb_radius: 0,
                font_family: "'JetBrainsMono Nerd Font', monospace",
                title_transform: "uppercase",
                letter_spacing: "0.95px",
            },
            3 => Self {
                theme_id: 3,
                slug: "catppuccin",
                display_name: "Catppuccin Velvet",
                shell_bg_alpha: 0.95,
                shell_border_alpha: 0.50,
                neutral_shell_border: false,
                shell_bw: 1,
                shell_radius: 18,
                card_radius: 14,
                control_radius: 14,
                pill_radius: 999,
                thumb_radius: 10,
                font_family: "'Noto Sans', 'Inter', sans-serif",
                title_transform: "none",
                letter_spacing: "0.3px",
            },
            4 => Self {
                theme_id: 4,
                slug: "japanese",
                display_name: "Japanese Minimalist",
                shell_bg_alpha: 0.95,
                shell_border_alpha: 0.48,
                neutral_shell_border: false,
                shell_bw: 1,
                shell_radius: 6,
                card_radius: 4,
                control_radius: 4,
                pill_radius: 3,
                thumb_radius: 3,
                font_family: "'Noto Serif', 'Noto Sans', serif",
                title_transform: "none",
                letter_spacing: "0.6px",
            },
            5 => Self {
                theme_id: 5,
                slug: "everforest",
                display_name: "Everforest Mist",
                shell_bg_alpha: 0.95,
                shell_border_alpha: 0.48,
                neutral_shell_border: false,
                shell_bw: 1,
                shell_radius: 14,
                card_radius: 11,
                control_radius: 10,
                pill_radius: 8,
                thumb_radius: 9,
                font_family: "'Noto Sans', 'Inter', sans-serif",
                title_transform: "none",
                letter_spacing: "0.3px",
            },
            6 => Self {
                theme_id: 6,
                slug: "crimson",
                display_name: "Crimson Eclipse",
                shell_bg_alpha: 0.96,
                shell_border_alpha: 0.72,
                neutral_shell_border: false,
                shell_bw: 2,
                shell_radius: 8,
                card_radius: 6,
                control_radius: 6,
                pill_radius: 4,
                thumb_radius: 4,
                font_family: "'JetBrainsMono Nerd Font', 'Inter', sans-serif",
                title_transform: "uppercase",
                letter_spacing: "0.75px",
            },
            7 => Self {
                theme_id: 7,
                slug: "aurora",
                display_name: "Aurora Soundstage",
                shell_bg_alpha: 0.93,
                shell_border_alpha: 0.62,
                neutral_shell_border: false,
                shell_bw: 1,
                shell_radius: 20,
                card_radius: 15,
                control_radius: 999,
                pill_radius: 999,
                thumb_radius: 12,
                font_family: "'Inter', 'Noto Sans', sans-serif",
                title_transform: "none",
                letter_spacing: "0.35px",
            },
            8 => Self {
                theme_id: 8,
                slug: "sakura",
                display_name: "Tokyo Sakura",
                shell_bg_alpha: 0.94,
                shell_border_alpha: 0.56,
                neutral_shell_border: false,
                shell_bw: 1,
                shell_radius: 18,
                card_radius: 13,
                control_radius: 999,
                pill_radius: 999,
                thumb_radius: 10,
                font_family: "'Noto Sans', 'Inter', sans-serif",
                title_transform: "none",
                letter_spacing: "0.4px",
            },
            9 => Self {
                theme_id: 9,
                slug: "glass",
                display_name: "Glassmorphism Frost",
                shell_bg_alpha: 0.84,
                shell_border_alpha: 0.52,
                neutral_shell_border: false,
                shell_bw: 1,
                shell_radius: 20,
                card_radius: 14,
                control_radius: 14,
                pill_radius: 999,
                thumb_radius: 11,
                font_family: "'Inter', 'Noto Sans', sans-serif",
                title_transform: "none",
                letter_spacing: "0.35px",
            },
            10 => Self {
                theme_id: 10,
                slug: "rog",
                display_name: "ROG Cyber-HUD",
                shell_bg_alpha: 0.96,
                shell_border_alpha: 0.82,
                neutral_shell_border: false,
                shell_bw: 2,
                shell_radius: 4,
                card_radius: 3,
                control_radius: 3,
                pill_radius: 2,
                thumb_radius: 2,
                font_family: "'JetBrainsMono Nerd Font', monospace",
                title_transform: "uppercase",
                letter_spacing: "0.9px",
            },
            11 => Self {
                theme_id: 11,
                slug: "swiss",
                display_name: "Swiss Editorial",
                shell_bg_alpha: 0.97,
                shell_border_alpha: 0.72,
                neutral_shell_border: true,
                shell_bw: 2,
                shell_radius: 0,
                card_radius: 0,
                control_radius: 0,
                pill_radius: 0,
                thumb_radius: 0,
                font_family: "'Inter', 'Helvetica Neue', 'Noto Sans', sans-serif",
                title_transform: "uppercase",
                letter_spacing: "1.1px",
            },
            12 => Self {
                theme_id: 12,
                slug: "retro",
                display_name: "Retro Terminal",
                shell_bg_alpha: 0.97,
                shell_border_alpha: 0.84,
                neutral_shell_border: false,
                shell_bw: 2,
                shell_radius: 0,
                card_radius: 0,
                control_radius: 0,
                pill_radius: 0,
                thumb_radius: 0,
                font_family: "'JetBrainsMono Nerd Font', monospace",
                title_transform: "uppercase",
                letter_spacing: "1.0px",
            },
            13 => Self {
                theme_id: 13,
                slug: "archipelago",
                display_name: "Archipelago Float",
                shell_bg_alpha: 0.94,
                shell_border_alpha: 0.56,
                neutral_shell_border: false,
                shell_bw: 1,
                shell_radius: 20,
                card_radius: 14,
                control_radius: 999,
                pill_radius: 999,
                thumb_radius: 12,
                font_family: "'Inter', 'Noto Sans', sans-serif",
                title_transform: "none",
                letter_spacing: "0.3px",
            },
            14 => Self {
                theme_id: 14,
                slug: "macos",
                display_name: "macOS Dock",
                shell_bg_alpha: 0.91,
                shell_border_alpha: 0.42,
                neutral_shell_border: false,
                shell_bw: 1,
                shell_radius: 18,
                card_radius: 13,
                control_radius: 12,
                pill_radius: 999,
                thumb_radius: 10,
                font_family: "'Inter', 'Noto Sans', sans-serif",
                title_transform: "none",
                letter_spacing: "0.2px",
            },
            15 => Self {
                theme_id: 15,
                slug: "stealth",
                display_name: "Stealth Dark",
                shell_bg_alpha: 0.97,
                shell_border_alpha: 0.28,
                neutral_shell_border: true,
                shell_bw: 1,
                shell_radius: 0,
                card_radius: 0,
                control_radius: 0,
                pill_radius: 0,
                thumb_radius: 0,
                font_family: "'JetBrainsMono Nerd Font', monospace",
                title_transform: "uppercase",
                letter_spacing: "0.85px",
            },
            16 => Self {
                theme_id: 16,
                slug: "blueprint",
                display_name: "Blueprint Cyanotype",
                shell_bg_alpha: 0.96,
                shell_border_alpha: 0.80,
                neutral_shell_border: false,
                shell_bw: 2,
                shell_radius: 0,
                card_radius: 0,
                control_radius: 0,
                pill_radius: 0,
                thumb_radius: 0,
                font_family: "'JetBrainsMono Nerd Font', monospace",
                title_transform: "uppercase",
                letter_spacing: "0.9px",
            },
            17 => Self {
                theme_id: 17,
                slug: "portal",
                display_name: "Portal C-137",
                shell_bg_alpha: 0.95,
                shell_border_alpha: 0.80,
                neutral_shell_border: false,
                shell_bw: 2,
                shell_radius: 16,
                card_radius: 12,
                control_radius: 12,
                pill_radius: 999,
                thumb_radius: 9,
                font_family: "'JetBrainsMono Nerd Font', 'Inter', sans-serif",
                title_transform: "uppercase",
                letter_spacing: "0.7px",
            },
            18 => Self {
                theme_id: 18,
                slug: "baphomet",
                display_name: "Baphomet Sigil",
                shell_bg_alpha: 0.97,
                shell_border_alpha: 0.78,
                neutral_shell_border: false,
                shell_bw: 2,
                shell_radius: 4,
                card_radius: 3,
                control_radius: 3,
                pill_radius: 2,
                thumb_radius: 2,
                font_family: "'Noto Serif', 'JetBrainsMono Nerd Font', serif",
                title_transform: "uppercase",
                letter_spacing: "1.1px",
            },
            19 => Self {
                theme_id: 19,
                slug: "chronos",
                display_name: "Chronos Astrolabe",
                shell_bg_alpha: 0.96,
                shell_border_alpha: 0.74,
                neutral_shell_border: false,
                shell_bw: 2,
                shell_radius: 8,
                card_radius: 6,
                control_radius: 6,
                pill_radius: 4,
                thumb_radius: 5,
                font_family: "'Noto Serif', 'JetBrainsMono Nerd Font', serif",
                title_transform: "uppercase",
                letter_spacing: "0.85px",
            },
            20 => Self {
                theme_id: 20,
                slug: "sonar",
                display_name: "Radar Sonar",
                shell_bg_alpha: 0.96,
                shell_border_alpha: 0.76,
                neutral_shell_border: false,
                shell_bw: 2,
                shell_radius: 0,
                card_radius: 0,
                control_radius: 0,
                pill_radius: 0,
                thumb_radius: 0,
                font_family: "'JetBrainsMono Nerd Font', monospace",
                title_transform: "uppercase",
                letter_spacing: "0.95px",
            },
            21 => Self {
                theme_id: 21,
                slug: "origami",
                display_name: "Origami Paper",
                shell_bg_alpha: 0.96,
                shell_border_alpha: 0.74,
                neutral_shell_border: false,
                shell_bw: 2,
                shell_radius: 0,
                card_radius: 0,
                control_radius: 0,
                pill_radius: 0,
                thumb_radius: 0,
                font_family: "'Inter', 'Noto Sans', sans-serif",
                title_transform: "uppercase",
                letter_spacing: "0.8px",
            },
            22 => Self {
                theme_id: 22,
                slug: "tape",
                display_name: "Synthwave Tape",
                shell_bg_alpha: 0.96,
                shell_border_alpha: 0.78,
                neutral_shell_border: false,
                shell_bw: 2,
                shell_radius: 6,
                card_radius: 4,
                control_radius: 4,
                pill_radius: 3,
                thumb_radius: 3,
                font_family: "'JetBrainsMono Nerd Font', monospace",
                title_transform: "uppercase",
                letter_spacing: "0.85px",
            },
            23 => Self {
                theme_id: 23,
                slug: "biolum",
                display_name: "Biolum Reef",
                shell_bg_alpha: 0.92,
                shell_border_alpha: 0.68,
                neutral_shell_border: false,
                shell_bw: 1,
                shell_radius: 22,
                card_radius: 16,
                control_radius: 999,
                pill_radius: 999,
                thumb_radius: 12,
                font_family: "'Noto Sans', 'Inter', sans-serif",
                title_transform: "none",
                letter_spacing: "0.4px",
            },
            _ => Self::for_theme(1),
        }
    }

    pub fn shell_bg_css(&self, bg_token: &str) -> String {
        format!("alpha({bg_token}, {:.2})", self.shell_bg_alpha)
    }

    pub fn shell_border_css(&self, accent_token: &str, fg_token: &str) -> String {
        let tok = if self.neutral_shell_border {
            fg_token
        } else {
            accent_token
        };
        format!("alpha({tok}, {:.2})", self.shell_border_alpha)
    }

    /// Generates theme-specific shell & card textures, bevels, and ambient glows
    /// using standard GTK4 `@accent_color` / `@window_fg_color` named tokens.
    pub fn texture_css(&self, shell_sel: &str, card_sel: &str) -> String {
        self.texture_css_with_tokens(shell_sel, card_sel, "@accent_color", "@window_fg_color")
    }

    /// Generates theme-specific shell & card textures parameterized by arbitrary
    /// Matugen color tokens (either `@accent_color` or resolved `#rrggbb` hex).
    pub fn texture_css_with_tokens(
        &self,
        shell_sel: &str,
        card_sel: &str,
        accent: &str,
        fg: &str,
    ) -> String {
        match self.theme_id {
            1 => format!(
                "{shell_sel} {{ box-shadow: 0 22px 54px rgba(0, 0, 0, 0.58), inset 0 1px 0 alpha(white, 0.08); }}"
            ),
            2 => format!(
                "{shell_sel} {{ \
                    background-image: repeating-linear-gradient(135deg, alpha({accent}, 0.07) 0px, alpha({accent}, 0.07) 1px, transparent 1px, transparent 16px); \
                    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.74), 0 0 22px alpha({accent}, 0.24), inset 0 2px 0 alpha({accent}, 0.60); \
                }}\n\
                {card_sel} {{ border-left: 3px solid alpha({accent}, 0.80); }}"
            ),
            3 => format!(
                "{shell_sel} {{ \
                    background-image: radial-gradient(circle at 18% 8%, alpha({accent}, 0.14), transparent 52%); \
                    box-shadow: 0 22px 58px rgba(0, 0, 0, 0.56), inset 0 1px 0 alpha(white, 0.09); \
                }}"
            ),
            4 => format!(
                "{shell_sel} {{ \
                    background-image: repeating-linear-gradient(90deg, alpha({fg}, 0.025) 0px, alpha({fg}, 0.025) 1px, transparent 1px, transparent 22px); \
                    box-shadow: 0 20px 52px rgba(0, 0, 0, 0.62), inset 0 0 0 1px alpha({accent}, 0.18); \
                }}\n\
                {card_sel} {{ border-left: 2px solid alpha({accent}, 0.52); }}"
            ),
            5 => format!(
                "{shell_sel} {{ \
                    background-image: radial-gradient(circle at 14% 12%, alpha({accent}, 0.12), transparent 54%); \
                    box-shadow: 0 22px 56px rgba(0, 0, 0, 0.58), inset 0 1px 0 alpha({accent}, 0.18); \
                }}"
            ),
            6 => format!(
                "{shell_sel} {{ \
                    border-top: 3px solid alpha({accent}, 0.90); \
                    border-bottom: 2px solid alpha({accent}, 0.65); \
                    background-image: radial-gradient(circle at 50% 0%, alpha({accent}, 0.20), transparent 46%); \
                    box-shadow: 0 24px 62px rgba(0, 0, 0, 0.74), 0 0 24px alpha({accent}, 0.18); \
                }}"
            ),
            7 => format!(
                "{shell_sel} {{ \
                    background-image: radial-gradient(circle at 14% 0%, alpha({accent}, 0.20), transparent 52%), \
                                      radial-gradient(circle at 86% 100%, alpha({accent}, 0.14), transparent 48%); \
                    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.62), inset 0 1px 0 alpha({accent}, 0.30); \
                }}"
            ),
            8 => format!(
                "{shell_sel} {{ \
                    background-image: linear-gradient(148deg, alpha({accent}, 0.14), transparent 50%); \
                    box-shadow: 0 22px 58px rgba(0, 0, 0, 0.58), inset 0 1px 0 alpha(white, 0.10); \
                }}"
            ),
            9 => format!(
                "{shell_sel} {{ \
                    background-image: linear-gradient(135deg, alpha(white, 0.12), alpha({accent}, 0.08) 45%, alpha(white, 0.03)); \
                    box-shadow: 0 26px 68px rgba(0, 0, 0, 0.58), inset 0 1px 0 alpha(white, 0.24); \
                }}\n\
                {card_sel} {{ background-image: linear-gradient(145deg, alpha(white, 0.08), alpha(white, 0.02)); }}"
            ),
            10 => format!(
                "{shell_sel} {{ \
                    border-top: 3px solid {accent}; \
                    background-image: repeating-linear-gradient(135deg, alpha({accent}, 0.05) 0px, alpha({accent}, 0.05) 1px, transparent 1px, transparent 20px); \
                    box-shadow: 0 24px 62px rgba(0, 0, 0, 0.76), 0 0 18px alpha({accent}, 0.22); \
                }}\n\
                {card_sel} {{ border-left: 2px solid alpha({accent}, 0.78); }}"
            ),
            11 => format!(
                "{shell_sel} {{ \
                    border-top: 4px solid {accent}; \
                    box-shadow: 0 20px 54px rgba(0, 0, 0, 0.66); \
                }}\n\
                {card_sel} {{ border-top: 2px solid alpha({fg}, 0.28); }}"
            ),
            12 => format!(
                "{shell_sel} {{ \
                    background-image: repeating-linear-gradient(0deg, alpha({accent}, 0.05) 0px, alpha({accent}, 0.05) 1px, transparent 1px, transparent 4px); \
                    box-shadow: 0 22px 60px rgba(0, 0, 0, 0.80), 0 0 20px alpha({accent}, 0.18), inset 0 0 0 1px alpha({accent}, 0.30); \
                }}"
            ),
            13 => format!(
                "{shell_sel} {{ \
                    background-image: radial-gradient(circle at 50% 0%, alpha({accent}, 0.15), transparent 54%); \
                    box-shadow: 0 26px 64px rgba(0, 0, 0, 0.60), inset 0 1px 0 alpha(white, 0.14); \
                }}"
            ),
            14 => format!(
                "{shell_sel} {{ \
                    background-image: linear-gradient(180deg, alpha(white, 0.08), transparent 28%); \
                    box-shadow: 0 26px 66px rgba(0, 0, 0, 0.60), inset 0 1px 0 alpha(white, 0.18); \
                }}"
            ),
            15 => format!(
                "{shell_sel} {{ \
                    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.82), inset 0 1px 0 alpha({fg}, 0.08); \
                }}"
            ),
            16 => format!(
                "{shell_sel} {{ \
                    background-image: \
                        repeating-linear-gradient(90deg, alpha({accent}, 0.07) 0px, alpha({accent}, 0.07) 1px, transparent 1px, transparent 28px), \
                        repeating-linear-gradient(0deg, alpha({accent}, 0.07) 0px, alpha({accent}, 0.07) 1px, transparent 1px, transparent 28px); \
                    box-shadow: 0 22px 60px rgba(0, 0, 0, 0.72), inset 0 0 0 2px alpha({accent}, 0.20); \
                }}\n\
                {card_sel} {{ border-left: 2px solid alpha({accent}, 0.70); }}"
            ),
            17 => format!(
                "{shell_sel} {{ \
                    background-image: radial-gradient(circle at 86% 10%, alpha({accent}, 0.24), transparent 44%); \
                    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.72), 0 0 26px alpha({accent}, 0.22), inset 0 0 0 1px alpha({accent}, 0.30); \
                }}"
            ),
            18 => format!(
                "{shell_sel} {{ \
                    border-top: 3px solid alpha({accent}, 0.90); \
                    background-image: radial-gradient(circle at 50% 0%, alpha({accent}, 0.18), transparent 48%); \
                    box-shadow: 0 26px 68px rgba(0, 0, 0, 0.82), inset 0 0 0 2px rgba(0, 0, 0, 0.48), inset 0 0 0 3px alpha({accent}, 0.34); \
                }}\n\
                {card_sel} {{ border-top: 2px solid alpha({accent}, 0.56); }}"
            ),
            19 => format!(
                "{shell_sel} {{ \
                    background-image: radial-gradient(circle at 50% 6%, alpha({accent}, 0.16), transparent 50%); \
                    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.74), inset 0 0 0 2px rgba(0, 0, 0, 0.40), inset 0 0 0 3px alpha({accent}, 0.28); \
                }}\n\
                {card_sel} {{ border-top: 1px solid alpha({accent}, 0.48); }}"
            ),
            20 => format!(
                "{shell_sel} {{ \
                    background-image: \
                        repeating-linear-gradient(90deg, alpha({accent}, 0.05) 0px, alpha({accent}, 0.05) 1px, transparent 1px, transparent 36px), \
                        repeating-linear-gradient(0deg, alpha({accent}, 0.05) 0px, alpha({accent}, 0.05) 1px, transparent 1px, transparent 36px); \
                    box-shadow: 0 22px 62px rgba(0, 0, 0, 0.78), 0 0 18px alpha({accent}, 0.18), inset 0 1px 0 alpha({accent}, 0.35); \
                }}\n\
                {card_sel} {{ border-left: 2px solid alpha({accent}, 0.72); }}"
            ),
            21 => format!(
                "{shell_sel} {{ \
                    background-image: linear-gradient(128deg, alpha({accent}, 0.10) 0%, transparent 46%, alpha({fg}, 0.03) 46.1%, transparent 100%); \
                    box-shadow: 0 22px 58px rgba(0, 0, 0, 0.70), inset 0 1px 0 alpha({accent}, 0.28); \
                }}\n\
                {card_sel} {{ border-left: 3px solid alpha({accent}, 0.76); }}"
            ),
            22 => format!(
                "{shell_sel} {{ \
                    border-top: 3px solid alpha({accent}, 0.88); \
                    border-bottom: 3px solid alpha({accent}, 0.64); \
                    background-image: repeating-linear-gradient(180deg, alpha({fg}, 0.025) 0px, alpha({fg}, 0.025) 2px, transparent 2px, transparent 6px); \
                    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.76), 0 0 20px alpha({accent}, 0.20); \
                }}"
            ),
            23 => format!(
                "{shell_sel} {{ \
                    background-image: radial-gradient(circle at 82% 14%, alpha({accent}, 0.22), transparent 56%); \
                    box-shadow: 0 26px 68px rgba(0, 0, 0, 0.66), inset 0 1px 0 alpha({accent}, 0.36); \
                }}\n\
                {card_sel} {{ background-image: linear-gradient(155deg, alpha({accent}, 0.10), alpha({fg}, 0.02) 72%); }}"
            ),
            _ => String::new(),
        }
    }

    /// Standardized dark-mode resets for GTK4 entries (eliminating default Adwaita
    /// blue focus outlines) and themed scrollbar sliders.
    pub fn entry_and_scrollbar_css(&self, accent: &str, fg: &str) -> String {
        let sb_radius = self.pill_radius.min(999);
        format!(
            "entry:focus-within {{ \
                outline-style: none; \
                outline-width: 0px; \
                outline-color: transparent; \
            }}\n\
            entry > text {{ caret-color: {accent}; }}\n\
            entry > text > selection {{ background-color: alpha({accent}, 0.35); color: {fg}; }}\n\
            button:focus {{ outline-color: alpha({accent}, 0.72); }}\n\
            scrolledwindow scrollbar.vertical {{ background-color: transparent; min-width: 6px; }}\n\
            scrolledwindow scrollbar.vertical slider {{ \
                background-color: alpha({accent}, 0.38); \
                border-radius: {sb_radius}px; \
                min-width: 6px; \
            }}\n\
            scrolledwindow scrollbar.vertical slider:hover {{ background-color: alpha({accent}, 0.78); }}\n"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn covers_all_23_themes_with_unique_slugs_and_zero_hardcoded_hex() {
        let mut slugs = HashSet::new();
        for id in 1..=THEME_COUNT {
            let st = ThemeUiStyle::for_theme(id);
            assert_eq!(st.theme_id, id);
            assert!(!st.display_name.is_empty());
            assert!(slugs.insert(st.slug), "duplicate slug on theme {id}");
            assert!((0.80..=0.99).contains(&st.shell_bg_alpha));
            assert!(st.shell_bw == 1 || st.shell_bw == 2);

            let tex = st.texture_css(".shell", ".card");
            assert!(
                !tex.contains('#'),
                "theme {id} ({}) leaked hardcoded hex in texture_css: {tex}",
                st.slug
            );
            let sb = st.entry_and_scrollbar_css("@accent_color", "@window_fg_color");
            assert!(
                !sb.contains('#'),
                "theme {id} ({}) leaked hardcoded hex in entry_and_scrollbar_css: {sb}",
                st.slug
            );
        }
        assert_eq!(slugs.len(), 23);
    }

    #[test]
    fn architectural_themes_are_sharp_and_organic_themes_are_rounded() {
        for sharp_id in [2, 11, 12, 15, 16, 20, 21] {
            let st = ThemeUiStyle::for_theme(sharp_id);
            assert_eq!(st.shell_radius, 0, "theme {sharp_id} must be 0px sharp");
            assert_eq!(st.card_radius, 0, "theme {sharp_id} cards must be 0px sharp");
        }
        for organic_id in [7, 13, 23] {
            let st = ThemeUiStyle::for_theme(organic_id);
            assert!(st.shell_radius >= 20, "theme {organic_id} must be >= 20px rounded");
            assert_eq!(st.control_radius, 999, "theme {organic_id} controls must be pill");
        }
    }

    #[test]
    fn out_of_range_theme_falls_back_to_nordic() {
        assert_eq!(ACTIVE_THEME_FILE, "soberano_active_theme.txt");
        assert_eq!(ThemeUiStyle::for_theme(0), ThemeUiStyle::for_theme(1));
        assert_eq!(ThemeUiStyle::for_theme(99), ThemeUiStyle::for_theme(1));
    }
}
