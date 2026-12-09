//! Pure-Rust theme bundle, Wayle bar preset, Hyprland gap/blur, HUD companion,
//! icon theme, and adaptive GLSL shader execution engine.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use crate::specs::{
    resolve_preset, HudCompanion, PresetSpec, ThemeSpec, BAR_DEFAULTS, PRESETS,
};
use crate::store::ExternalTheme;
use crate::toml_edit::{replace_bar_layout, update_kitty_opacity, update_toml_table, upsert_ini_key};

pub fn home_dir() -> PathBuf {
    env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/tmp"))
}

pub fn cache_dir() -> PathBuf {
    env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home_dir().join(".cache"))
}

pub fn runtime_dir() -> PathBuf {
    env::var("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/tmp"))
}

pub fn data_dir() -> PathBuf {
    env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home_dir().join(".local/share"))
}

pub fn config_dir() -> PathBuf {
    env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home_dir().join(".config"))
}

pub fn dotfiles_dir() -> PathBuf {
    if let Ok(exe) = env::current_exe().and_then(fs::canonicalize) {
        if let Some(root) = exe.parent().and_then(|d| d.parent()) {
            if root.join("config/wayle/config.toml").is_file() {
                return root.to_path_buf();
            }
        }
    }
    home_dir().join("dotfiles")
}

pub fn read_active_theme_id() -> u8 {
    fs::read_to_string(cache_dir().join("soberano_active_theme.txt"))
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .filter(|&id| (1..=23).contains(&id))
        .unwrap_or(1)
}

pub fn read_active_preset_id() -> u8 {
    fs::read_to_string(cache_dir().join("soberano_wayle_preset.txt"))
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .filter(|&id| (1..=26).contains(&id))
        .unwrap_or(2)
}

fn has_wayland() -> bool {
    env::var("WAYLAND_DISPLAY")
        .map(|v| !v.is_empty())
        .unwrap_or(false)
}

fn has_hyprland() -> bool {
    env::var("HYPRLAND_INSTANCE_SIGNATURE")
        .map(|v| !v.is_empty())
        .unwrap_or(false)
}

fn run_quiet(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn write_file_ensuring_dir(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Falha ao criar diretório {}: {e}", parent.display()))?;
    }
    fs::write(path, content).map_err(|e| format!("Falha ao gravar {}: {e}", path.display()))
}

// ============================================================================
// Adaptive GLSL Shader Engine (pure Rust replacement for awk/sed in shader-manager.sh)
// ============================================================================

pub fn parse_matugen_hex_colors(colors_css: &str) -> Option<([f64; 3], [f64; 3])> {
    let mut acc_hex: Option<&str> = None;
    let mut fg_hex: Option<&str> = None;
    for line in colors_css.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("@define-color accent_color ") {
            acc_hex = Some(rest.trim_end_matches(';').trim().trim_start_matches('#'));
        } else if let Some(rest) = t.strip_prefix("@define-color window_fg_color ") {
            fg_hex = Some(rest.trim_end_matches(';').trim().trim_start_matches('#'));
        }
    }
    let acc = parse_rgb_hex(acc_hex?)?;
    let fg = fg_hex.and_then(parse_rgb_hex).unwrap_or([0.910, 0.925, 0.949]);
    Some((acc, fg))
}

fn parse_rgb_hex(hex: &str) -> Option<[f64; 3]> {
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()? as f64 / 255.0;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()? as f64 / 255.0;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()? as f64 / 255.0;
    Some([r, g, b])
}

pub fn render_adaptive_shader_source(src: &str, acc: [f64; 3], fg: [f64; 3]) -> Option<String> {
    let adaptive = src.contains("ALCHEMY_GOLD")
        || src.contains("PORTAL_LIME")
        || src.contains("SOBERANO_ACCENT")
        || src.contains("const vec3  INK")
        || src.contains("const vec3 INK");
    if !adaptive {
        return None;
    }
    let hi = [
        acc[0] * 0.58 + fg[0] * 0.42,
        acc[1] * 0.58 + fg[1] * 0.42,
        acc[2] * 0.58 + fg[2] * 0.42,
    ];
    let acc_vec = format!("vec3({:.4}, {:.4}, {:.4})", acc[0], acc[1], acc[2]);
    let hi_vec = format!("vec3({:.4}, {:.4}, {:.4})", hi[0], hi[1], hi[2]);

    let mut out: Vec<String> = Vec::new();
    for line in src.lines() {
        let t = line.trim_start();
        if t.starts_with("const vec3 ALCHEMY_GOLD = ") {
            out.push(format!("const vec3 ALCHEMY_GOLD = {hi_vec};"));
        } else if t.starts_with("const vec3 EMBER_CRIMSON = ") {
            out.push(format!("const vec3 EMBER_CRIMSON = {acc_vec};"));
        } else if t.starts_with("const vec3 PORTAL_LIME = ") {
            out.push(format!("const vec3 PORTAL_LIME = {acc_vec};"));
        } else if t.starts_with("const vec3 PORTAL_CYAN = ") {
            out.push(format!("const vec3 PORTAL_CYAN = {hi_vec};"));
        } else if t.starts_with("const vec3 SOBERANO_ACCENT = ") {
            out.push(format!("const vec3 SOBERANO_ACCENT = {acc_vec};"));
        } else if t.starts_with("const vec3 SOBERANO_HIGHLIGHT = ") {
            out.push(format!("const vec3 SOBERANO_HIGHLIGHT = {hi_vec};"));
        } else if t.starts_with("const vec3") && t.contains("INK") && t.contains('=') {
            out.push(format!("const vec3  INK          = {hi_vec};"));
        } else {
            out.push(line.to_string());
        }
    }
    let mut joined = out.join("\n");
    joined.push('\n');
    Some(joined)
}

pub fn apply_shader(shader_name: &str, dotfiles: &Path) -> Result<(), String> {
    let hypr_cfg = home_dir().join(".config/hypr");
    let state_file = hypr_cfg.join(".current_shader");
    let last_file = hypr_cfg.join(".last_shader");
    let shader_name = shader_name.trim();

    if shader_name.is_empty() || shader_name == "off" {
        if let Ok(prev) = fs::read_to_string(&state_file) {
            let p = prev.trim();
            if !p.is_empty() && p != "off" {
                let _ = write_file_ensuring_dir(&last_file, &format!("{p}\n"));
            }
        }
        let _ = fs::remove_file(cache_dir().join("soberano_active_shader.frag"));
        if has_hyprland() {
            run_quiet("hyprctl", &["eval", r#"hl.config({ decoration = { screen_shader = "" } })"#]);
        }
        let _ = write_file_ensuring_dir(&state_file, "off\n");
        return Ok(());
    }

    if shader_name == "refresh" {
        let cur = fs::read_to_string(&state_file).unwrap_or_default();
        let cur = cur.trim();
        if !cur.is_empty() && cur != "off" {
            return apply_shader(cur, dotfiles);
        }
        return Ok(());
    }

    let src_path = if Path::new(shader_name).is_absolute() && Path::new(shader_name).is_file() {
        PathBuf::from(shader_name)
    } else {
        let candidate_user = hypr_cfg.join("shaders").join(format!("{shader_name}.frag"));
        let candidate_repo = dotfiles.join("config/hypr/shaders").join(format!("{shader_name}.frag"));
        if candidate_user.is_file() {
            candidate_user
        } else if candidate_repo.is_file() {
            candidate_repo
        } else {
            return Err(format!("Shader não encontrado: {shader_name}.frag"));
        }
    };

    let mut effective_path = src_path.clone();
    let rendered_dst = cache_dir().join("soberano_active_shader.frag");
    let mut wrote_adaptive = false;
    let colors_css_path = home_dir().join(".config/gtk-4.0/colors.css");
    if let (Ok(frag_src), Ok(css_src)) = (fs::read_to_string(&src_path), fs::read_to_string(&colors_css_path)) {
        if let Some((acc, fg)) = parse_matugen_hex_colors(&css_src) {
            if let Some(rendered) = render_adaptive_shader_source(&frag_src, acc, fg) {
                if write_file_ensuring_dir(&rendered_dst, &rendered).is_ok() {
                    effective_path = rendered_dst.clone();
                    wrote_adaptive = true;
                }
            }
        }
    }
    if !wrote_adaptive {
        let _ = fs::remove_file(&rendered_dst);
    }

    if has_hyprland() {
        let eval_lua = format!(
            r#"hl.config({{ decoration = {{ screen_shader = "{}" }} }})"#,
            effective_path.display()
        );
        run_quiet("hyprctl", &["eval", &eval_lua]);
    }
    let _ = write_file_ensuring_dir(&state_file, &format!("{shader_name}\n"));
    let _ = write_file_ensuring_dir(&last_file, &format!("{shader_name}\n"));
    Ok(())
}

// ============================================================================
// Icon Theme Synchronization
// ============================================================================

fn apply_icon_theme(requested: &str, dotfiles: &Path) {
    let mut theme = requested.to_string();
    let exists = |name: &str| {
        Path::new("/usr/share/icons").join(name).is_dir()
            || home_dir().join(".local/share/icons").join(name).is_dir()
    };
    if !exists(&theme) {
        for cand in ["Papirus-Dark", "Papirus", "breeze-dark", "Adwaita", "hicolor"] {
            if exists(cand) {
                theme = cand.to_string();
                break;
            }
        }
    }

    for gtk_dir in [".config/gtk-3.0/settings.ini", ".config/gtk-4.0/settings.ini"] {
        let p = home_dir().join(gtk_dir);
        let cur = fs::read_to_string(&p).unwrap_or_default();
        let next = upsert_ini_key(&cur, "gtk-icon-theme-name", &theme, "=", Some("[Settings]"));
        let _ = write_file_ensuring_dir(&p, &next);
    }

    run_quiet("gsettings", &["set", "org.gnome.desktop.interface", "icon-theme", &theme]);

    let fuzzel_cfg = dotfiles.join("config/fuzzel/fuzzel.ini");
    if let Ok(cur) = fs::read_to_string(&fuzzel_cfg) {
        let next = upsert_ini_key(&cur, "icon-theme", &theme, "=", None);
        let _ = fs::write(&fuzzel_cfg, next);
    }

    for qt_rel in [".config/qt5ct/qt5ct.conf", ".config/qt6ct/qt6ct.conf"] {
        let p = home_dir().join(qt_rel);
        if let Ok(cur) = fs::read_to_string(&p) {
            let next = upsert_ini_key(&cur, "icon_theme", &theme, "=", None);
            let _ = fs::write(&p, next);
        }
    }
}

// ============================================================================
// Wayle Bar Preset Engine (replaces 1,880-line WayleBarPresetSelect.sh + Python)
// ============================================================================

fn stop_hud_companions() {
    let units = ["soberano-cockpit-bar", "soberano-draft-ruler", "soberano-theme-hud"];
    let mut args = vec!["--user", "stop"];
    args.extend_from_slice(&units);
    run_quiet("systemctl", &args);

    // Kill any stray non-watch HUD processes directly via /proc
    if let Ok(entries) = fs::read_dir("/proc") {
        for entry in entries.flatten() {
            let Ok(pid) = entry.file_name().to_string_lossy().parse::<i32>() else {
                continue;
            };
            let cmd_path = entry.path().join("cmdline");
            let Ok(bytes) = fs::read(&cmd_path) else {
                continue;
            };
            let cmdline = String::from_utf8_lossy(&bytes).replace('\0', " ");
            let is_target = cmdline.contains("soberano-cockpit-bar")
                || (cmdline.contains("soberano-draft-ruler") && !cmdline.contains("--watch"))
                || (cmdline.contains("soberano-theme-hud") && cmdline.contains("--hud"));
            if is_target {
                run_quiet("kill", &[&pid.to_string()]);
            }
        }
    }

    // Wait up to 1.5s for transient systemd units to unload cleanly
    for _ in 0..30 {
        let mut busy = false;
        for u in units {
            let active = Command::new("systemctl")
                .args(["--user", "show", "-p", "ActiveState", "--value", u])
                .output()
                .ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_else(|| "inactive".into());
            let loaded = Command::new("systemctl")
                .args(["--user", "show", "-p", "LoadState", "--value", u])
                .output()
                .ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_else(|| "not-found".into());
            if (active != "inactive" && active != "failed") || loaded != "not-found" {
                busy = true;
                break;
            }
        }
        if !busy {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }

    let mut rf_args = vec!["--user", "reset-failed"];
    rf_args.extend_from_slice(&units);
    run_quiet("systemctl", &rf_args);
}

fn start_hud_companion(companion: HudCompanion, dotfiles: &Path) {
    if !has_wayland() {
        return;
    }
    match companion {
        HudCompanion::None => {}
        HudCompanion::CockpitBar => {
            let bin = dotfiles.join("scripts/soberano-cockpit-bar-rs");
            if bin.is_file() {
                let b = bin.to_string_lossy().to_string();
                run_quiet(
                    "systemd-run",
                    &[
                        "--user",
                        "--collect",
                        "--property=StartLimitIntervalSec=0",
                        "--unit=soberano-cockpit-bar",
                        &b,
                    ],
                );
            }
        }
        HudCompanion::DraftRuler => {
            let bin = dotfiles.join("scripts/soberano-draft-ruler-rs");
            if bin.is_file() {
                let b = bin.to_string_lossy().to_string();
                run_quiet(
                    "systemd-run",
                    &[
                        "--user",
                        "--collect",
                        "--property=StartLimitIntervalSec=0",
                        "--unit=soberano-draft-ruler",
                        &b,
                    ],
                );
            }
        }
        HudCompanion::ThemeHud(mode) => start_theme_hud_by_slug(mode, dotfiles),
    }
}

fn start_theme_hud_by_slug(mode: &str, dotfiles: &Path) {
    if !has_wayland() {
        return;
    }
    let bin = dotfiles.join("scripts/soberano-theme-hud-rs");
    if bin.is_file() {
        let b = bin.to_string_lossy().to_string();
        run_quiet(
            "systemd-run",
            &[
                "--user",
                "--collect",
                "--property=StartLimitIntervalSec=0",
                "--unit=soberano-theme-hud",
                &b,
                "--hud",
                mode,
            ],
        );
    }
}

pub fn apply_preset(preset: &PresetSpec, notify: bool) -> Result<(), String> {
    let dotfiles = dotfiles_dir();
    let wayle_cfg = dotfiles.join("config/wayle/config.toml");
    let wayle_runtime = dotfiles.join("config/wayle/runtime.toml");

    write_file_ensuring_dir(
        &cache_dir().join("soberano_wayle_preset.txt"),
        &format!("{}\n", preset.id),
    )?;

    // Clear stale runtime overrides so config.toml is authoritative
    let _ = fs::write(&wayle_runtime, "\n");

    let cfg_src = fs::read_to_string(&wayle_cfg)
        .map_err(|e| format!("Falha ao ler {}: {e}", wayle_cfg.display()))?;

    // Merge BAR_DEFAULTS + typed enum fields + preset overrides
    let mut bar_kvs: Vec<(&str, &str)> = Vec::with_capacity(BAR_DEFAULTS.len() + preset.bar_overrides.len() + 4);
    for &(k, v) in BAR_DEFAULTS {
        bar_kvs.push((k, v));
    }
    let mut upsert_bar = |k: &'static str, v: &'static str| {
        if let Some(slot) = bar_kvs.iter_mut().find(|(ek, _)| *ek == k) {
            slot.1 = v;
        } else {
            bar_kvs.push((k, v));
        }
    };
    upsert_bar("location", preset.location.as_toml());
    upsert_bar("rounding", preset.rounding.as_toml());
    upsert_bar("button-rounding", preset.button_rounding.as_toml());
    upsert_bar("button-group-rounding", preset.button_group_rounding.as_toml());
    for &(k, v) in preset.bar_overrides {
        upsert_bar(k, v);
    }

    let mut cfg = update_toml_table(&cfg_src, "bar", &bar_kvs);
    cfg = replace_bar_layout(&cfg, preset.layout);

    for &(mod_name, kvs) in preset.modules {
        let tbl = format!("modules.{mod_name}");
        cfg = update_toml_table(&cfg, &tbl, kvs);
    }

    // Bind native Rust dashboard to both primary & secondary clicks on dashboard module
    cfg = update_toml_table(
        &cfg,
        "modules.dashboard",
        &[
            ("left-click", "\"bash -c '$HOME/dotfiles/scripts/soberano-dashboard-rs'\""),
            ("right-click", "\"bash -c '$HOME/dotfiles/scripts/soberano-dashboard-rs'\""),
            ("middle-click", "\"bash -c '$HOME/dotfiles/scripts/soberano-overview.sh'\""),
        ],
    );

    // Sync Wayle popover rounding (never "full" which clips tall menus in GTK4)
    cfg = update_toml_table(
        &cfg,
        "styling",
        &[("rounding", preset.hypr.styling_rounding().as_toml())],
    );

    if !cfg.ends_with('\n') {
        cfg.push('\n');
    }
    fs::write(&wayle_cfg, cfg)
        .map_err(|e| format!("Falha ao gravar {}: {e}", wayle_cfg.display()))?;

    // Sync Hyprland gaps, rounding, border, and blur
    let h = preset.hypr;
    let gaps_lua = format!(
        "-- Dynamic Hyprland Visuals (Auto-adapted to Wayle Preset {})\n\
         DYNAMIC_GAPS_IN = {}\n\
         DYNAMIC_GAPS_OUT = {}\n\
         DYNAMIC_ROUNDING = {}\n\
         DYNAMIC_BORDER_SIZE = {}\n\
         DYNAMIC_BORDER_ANGLE = {}\n\
         DYNAMIC_INACTIVE_OPACITY = {}\n\
         DYNAMIC_BLUR_ENABLED = {}\n\
         DYNAMIC_BLUR_SIZE = {}\n\
         DYNAMIC_BLUR_PASSES = {}\n\
         DYNAMIC_BLUR_XRAY = {}\n",
        preset.id,
        h.gaps_in,
        h.gaps_out,
        h.rounding,
        h.border_size,
        h.border_angle,
        h.inactive_opacity,
        if h.blur_enabled { "true" } else { "false" },
        h.blur_size,
        h.blur_passes,
        if h.blur_xray { "true" } else { "false" },
    );
    write_file_ensuring_dir(&dotfiles.join("config/hypr/config/gaps_dynamic.lua"), &gaps_lua)?;

    if has_hyprland() {
        let eval_str = format!(
            "hl.config({{ general = {{ gaps_in = {}, gaps_out = {}, border_size = {} }}, decoration = {{ rounding = {}, inactive_opacity = {}, blur = {{ enabled = {}, size = {}, passes = {}, xray = {} }} }} }})",
            h.gaps_in,
            h.gaps_out,
            h.border_size,
            h.rounding,
            h.inactive_opacity,
            if h.blur_enabled { "true" } else { "false" },
            h.blur_size,
            h.blur_passes,
            if h.blur_xray { "true" } else { "false" },
        );
        run_quiet("hyprctl", &["eval", &eval_str]);
    }

    // Sync Wayle custom SCSS partial (+ per-theme typography override when present)
    let styles_dir = dotfiles.join("config/wayle/styles");
    let partial_file = styles_dir.join(format!("_{}.scss", preset.scss_partial));
    let has_font_partial = styles_dir.join("_theme_font.scss").is_file();
    let mut index_scss = String::from(
        "// Custom Wayle styles. Anything here overrides the built-in styling.\n\
         @import \"icons_depth\";\n",
    );
    if !preset.scss_partial.is_empty() && partial_file.is_file() {
        index_scss.push_str(&format!("@import \"{}\";\n", preset.scss_partial));
    }
    if has_font_partial {
        index_scss.push_str("@import \"theme_font\";\n");
    }
    let _ = write_file_ensuring_dir(&styles_dir.join("index.scss"), &index_scss);

    // Manage secondary Cairo/GTK4 HUD companions
    stop_hud_companions();
    start_hud_companion(preset.hud_companion, &dotfiles);

    // Restart Wayle ONLY inside an active Wayland session or when already active (never headless SSH zombie)
    let wayle_active = run_quiet("systemctl", &["--user", "is-active", "--quiet", "wayle.service"]);
    if wayle_active || has_wayland() {
        run_quiet("systemctl", &["--user", "reset-failed", "wayle.service"]);
        run_quiet("systemctl", &["--user", "restart", "wayle.service"]);
    }

    if notify {
        let msg = format!("Layout {} — {} sincronizado", preset.id, preset.title);
        run_quiet(
            "notify-send",
            &["-u", "low", "-a", "Soberano", "󰕮 Wayle & Hyprland", &msg],
        );
    }

    Ok(())
}

// ============================================================================
// Unified Soberano Theme Bundle Apply (replaces soberano-theme.sh)
// ============================================================================

fn sync_wayle_icons(dotfiles: &Path, dash_icon: &str) {
    let icons_src = dotfiles.join("config/wayle/icons");
    if !icons_src.is_dir() {
        return;
    }
    let wayle_icon_dir = data_dir().join("wayle/icons/hicolor/scalable/actions");
    let stamp = cache_dir().join("soberano_wayle_icons.stamp");
    let mut needs_import = !wayle_icon_dir.join(format!("{dash_icon}.svg")).is_file()
        || !wayle_icon_dir.join("cm-mod-cpu-symbolic.svg").is_file()
        || !stamp.is_file();

    if !needs_import {
        if let Ok(stamp_mtime) = fs::metadata(&stamp).and_then(|m| m.modified()) {
            if let Ok(entries) = fs::read_dir(&icons_src) {
                for e in entries.flatten() {
                    if e.path().extension().and_then(|s| s.to_str()) == Some("svg") {
                        if let Ok(m) = e.metadata().and_then(|m| m.modified()) {
                            if m > stamp_mtime {
                                needs_import = true;
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    if needs_import {
        let src_s = icons_src.to_string_lossy().to_string();
        run_quiet("wayle", &["icons", "import", &src_s]);
        let _ = write_file_ensuring_dir(&stamp, "");
    }
    run_quiet("wayle", &["icons", "sync"]);
}

/// Synchronizes the active theme's unique typography across Cairo HUDs, Wayle SCSS,
/// Fuzzel launcher, and Kitty (keeping Kitty strictly monospace).
fn sync_theme_typography(font_stack: &str, dotfiles: &Path) {
    let primary = soberano_theme_style::primary_font_name(font_stack);
    let _ = write_file_ensuring_dir(
        &cache_dir().join(soberano_theme_style::ACTIVE_FONT_FILE),
        &format!("{primary}\n"),
    );

    // Wayle SCSS typography partial (zero hardcoded hex colors, preserves Nerd icon fallback)
    let font_scss = format!(
        "// Managed automatically by soberano-theme-rs — per-theme typography\n\
         :root {{\n\
           --font-sans: {font_stack};\n\
           --font-mono: {font_stack};\n\
         }}\n\
         .bar, .bar .module, .bar label, .bar button {{\n\
           font-family: {font_stack};\n\
         }}\n"
    );
    let _ = write_file_ensuring_dir(
        &dotfiles.join("config/wayle/styles/_theme_font.scss"),
        &font_scss,
    );

    // Fuzzel launcher font
    let fuzzel_cfg = dotfiles.join("config/fuzzel/fuzzel.ini");
    if let Ok(cur) = fs::read_to_string(&fuzzel_cfg) {
        let fuzzel_font = format!("{primary}:size=11:weight=medium");
        let next = upsert_ini_key(&cur, "font", &fuzzel_font, "=", None);
        let _ = fs::write(&fuzzel_cfg, next);
    }

    // Kitty terminal font (monospace-only so terminal grid stays razor-sharp)
    let is_mono = font_stack.contains("monospace");
    let kitty_font = if is_mono {
        primary
    } else {
        "JetBrainsMono Nerd Font"
    };
    let kitty_cfg = dotfiles.join("config/kitty/kitty.conf");
    if let Ok(cur) = fs::read_to_string(&kitty_cfg) {
        let mut replaced = false;
        let mut out: Vec<String> = Vec::new();
        for line in cur.lines() {
            if !replaced && line.trim_start().starts_with("font_family") {
                out.push(format!("font_family                 {kitty_font}"));
                replaced = true;
            } else {
                out.push(line.to_string());
            }
        }
        let mut joined = out.join("\n");
        joined.push('\n');
        let _ = fs::write(&kitty_cfg, joined);
    }
}

fn import_store_svg_emblem(slug: &str, svg_path: &Path) -> Option<String> {
    let body = fs::read_to_string(svg_path).ok()?;
    let low = body.to_ascii_lowercase();
    if !low.contains("<svg") || low.contains("<script") || body.len() > 65_536 {
        return None;
    }
    let icon_name = format!("cm-store-{slug}-symbolic");
    let dst = data_dir()
        .join("wayle/icons/hicolor/scalable/actions")
        .join(format!("{icon_name}.svg"));
    write_file_ensuring_dir(&dst, &body).ok()?;
    run_quiet("wayle", &["icons", "sync"]);
    Some(icon_name)
}

pub fn apply_theme(theme: &ThemeSpec) -> Result<(), String> {
    let dotfiles = dotfiles_dir();
    let cache = cache_dir();

    // Clear any previously active external Store theme overrides
    let _ = fs::remove_file(cache.join(soberano_theme_style::ACTIVE_EXT_SLUG_FILE));
    let _ = fs::remove_file(cache.join(soberano_theme_style::ACTIVE_UI_OVERRIDE_FILE));
    let _ = fs::remove_file(dotfiles.join("config/wayle/styles/_external_theme.scss"));

    write_file_ensuring_dir(&cache.join("soberano_active_theme.txt"), &format!("{}\n", theme.id))?;
    write_file_ensuring_dir(&cache.join("soberano_matugen_scheme.txt"), &format!("{}\n", theme.matugen_scheme))?;
    write_file_ensuring_dir(&cache.join("soberano_matugen_contrast.txt"), &format!("{}\n", theme.matugen_contrast))?;
    write_file_ensuring_dir(&cache.join("soberano_active_sound.txt"), &format!("{}\n", theme.sound_slug))?;

    let ui_style = soberano_theme_style::ThemeUiStyle::for_theme(theme.id);
    sync_theme_typography(ui_style.font_family, &dotfiles);

    println!(":: Aplicando Tema Soberano: {}", theme.name);

    // 0. Sound chime + icon theme + dual Hyprcursor/Xcursor pack
    let sound_sh = dotfiles.join("scripts/soberano-sound.sh");
    if sound_sh.is_file() {
        let _ = Command::new(&sound_sh)
            .arg("theme")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    apply_icon_theme(theme.icon_theme, &dotfiles);

    let cursor_bin = dotfiles.join("scripts/soberano-cursors-gen-rs");
    if cursor_bin.is_file() {
        let id_str = theme.id.to_string();
        run_quiet(
            &cursor_bin.to_string_lossy(),
            &["--theme", &id_str, "--apply", "--quiet"],
        );
    }

    // 1. Sync Matugen scheme/contrast + Dashboard SVG emblem in Wayle config.toml
    let wayle_cfg = dotfiles.join("config/wayle/config.toml");
    if let Ok(cur) = fs::read_to_string(&wayle_cfg) {
        let scheme_val = format!("\"{}\"", theme.matugen_scheme);
        let icon_val = format!("\"{}\"", theme.dash_icon);
        let mut next = update_toml_table(
            &cur,
            "styling",
            &[
                ("matugen-scheme", &scheme_val),
                ("matugen-contrast", theme.matugen_contrast),
            ],
        );
        next = update_toml_table(&next, "modules.dashboard", &[("icon-override", &icon_val)]);
        let _ = fs::write(&wayle_cfg, next);
    }
    sync_wayle_icons(&dotfiles, theme.dash_icon);

    // 2. Apply Wayle Bar Preset + Hyprland gaps/blur + SCSS + HUD companion in-process (zero Python!)
    let preset = resolve_preset(&theme.wayle_preset.to_string())
        .or_else(|| PRESETS.get(1))
        .ok_or_else(|| format!("Preset {} não encontrado", theme.wayle_preset))?;
    apply_preset(preset, false)?;

    // 3. Sync Hyprland animation curve profile
    let anim_src = dotfiles
        .join("config/hypr/animations")
        .join(format!("{}.lua", theme.anim_profile));
    let anim_dst = dotfiles.join("config/hypr/config/animations.lua");
    if anim_src.is_file() {
        let _ = fs::copy(&anim_src, &anim_dst);
        let _ = write_file_ensuring_dir(&cache.join("soberano_animation.txt"), &format!("{}\n", theme.anim_profile));
    }

    // 4. Sync Kitty opacity
    let kitty_cfg = dotfiles.join("config/kitty/kitty.conf");
    if let Ok(cur) = fs::read_to_string(&kitty_cfg) {
        let next = update_kitty_opacity(&cur, theme.kitty_opacity);
        let _ = fs::write(&kitty_cfg, next);
    }

    // 5. Apply wallpaper + Matugen color extraction
    let wp_path = dotfiles.join("wallpapers").join(theme.wallpaper_file);
    let wp_script = dotfiles.join("scripts/WallpaperSelect.sh");
    if wp_path.is_file() && wp_script.is_file() {
        let _ = Command::new(&wp_script)
            .args(["--apply", &wp_path.to_string_lossy()])
            .env("SOBERANO_BUNDLE_APPLY", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    // 6. Apply adaptive GLSL screen shader (reads fresh Matugen gtk-4.0/colors.css)
    let _ = apply_shader(theme.shader, &dotfiles);

    // 7. Reload Hyprland + Kitty
    if has_hyprland() {
        run_quiet("hyprctl", &["reload"]);
    }
    run_quiet("killall", &["-SIGUSR1", "kitty"]);

    // 8. Notification & summary line
    let anim_short = theme
        .anim_profile
        .split_once(". ")
        .map(|(_, s)| s)
        .unwrap_or(theme.anim_profile);
    let title = format!("󰏘 {}", theme.name);
    let body = format!(
        "Barra: {} • {} ({})\nÍcones: {} • Cursor: {}\nAnimação: {} • Shader: {}",
        preset.short_name,
        theme.matugen_scheme,
        theme.matugen_contrast,
        theme.icon_theme,
        theme.cursor_theme,
        anim_short,
        theme.shader
    );
    run_quiet("notify-send", &["-u", "normal", "-a", "Soberano", &title, &body]);

    println!(
        "✓ Tema {} aplicado (Bar: {} • Ícones: {} • Cursor: {} • {} • {})",
        theme.name,
        preset.short_name,
        theme.icon_theme,
        theme.cursor_theme,
        theme.matugen_scheme,
        anim_short
    );
    Ok(())
}

/// Applies an installed external Store theme (`~/.local/share/soberano/themes/<slug>/`)
/// using the exact same Wayle/Matugen/Hyprland/Shader/GTK4 pipeline with zero Rust recompile.
pub fn apply_external_theme(ext: &ExternalTheme) -> Result<(), String> {
    let dotfiles = dotfiles_dir();
    let cache = cache_dir();

    write_file_ensuring_dir(
        &cache.join(soberano_theme_style::ACTIVE_THEME_FILE),
        &format!("{}\n", ext.base_theme_id),
    )?;
    write_file_ensuring_dir(
        &cache.join(soberano_theme_style::ACTIVE_EXT_SLUG_FILE),
        &format!("{}\n", ext.slug),
    )?;
    let ui_override_path = cache.join(soberano_theme_style::ACTIVE_UI_OVERRIDE_FILE);
    if ext.ui_toml.trim().is_empty() {
        let _ = fs::remove_file(&ui_override_path);
    } else {
        write_file_ensuring_dir(&ui_override_path, &ext.ui_toml)?;
    }

    write_file_ensuring_dir(
        &cache.join("soberano_matugen_scheme.txt"),
        &format!("{}\n", ext.matugen_scheme),
    )?;
    write_file_ensuring_dir(
        &cache.join("soberano_matugen_contrast.txt"),
        &format!("{}\n", ext.matugen_contrast),
    )?;
    write_file_ensuring_dir(
        &cache.join("soberano_active_sound.txt"),
        &format!("{}\n", ext.sound_slug),
    )?;

    println!(":: Aplicando Tema da Loja: {} ({})", ext.name, ext.slug);

    // Sync unique Store typography (Cairo HUD, Wayle SCSS, Fuzzel, Kitty)
    let active_ui = soberano_theme_style::ThemeUiStyle::active();
    sync_theme_typography(active_ui.font_family, &dotfiles);

    // 0. Sound chime + icon theme + dual Hyprcursor/Xcursor pack (custom Store cursor or base fallback)
    let sound_sh = dotfiles.join("scripts/soberano-sound.sh");
    if sound_sh.is_file() {
        let _ = Command::new(&sound_sh)
            .arg("theme")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    apply_icon_theme(&ext.icon_theme, &dotfiles);

    let cursor_bin = dotfiles.join("scripts/soberano-cursors-gen-rs");
    if cursor_bin.is_file() {
        let bin_s = cursor_bin.to_string_lossy().to_string();
        let custom_ok = !ext.cursor_theme.is_empty()
            && run_quiet(&bin_s, &["--theme", &ext.cursor_theme, "--apply", "--quiet"]);
        if !custom_ok {
            let id_str = ext.base_theme_id.to_string();
            run_quiet(&bin_s, &["--theme", &id_str, "--apply", "--quiet"]);
        }
    }

    // 1. Sync Matugen scheme/contrast + Dashboard SVG emblem (supports bundled .svg in Store archive!)
    let effective_dash_icon = if ext.dash_icon.ends_with(".svg") {
        let svg_src = ext.dir.join(&ext.dash_icon);
        import_store_svg_emblem(&ext.slug, &svg_src)
            .unwrap_or_else(|| "soberano-beastie-symbolic".to_string())
    } else {
        sync_wayle_icons(&dotfiles, &ext.dash_icon);
        ext.dash_icon.clone()
    };

    let wayle_cfg = dotfiles.join("config/wayle/config.toml");
    if let Ok(cur) = fs::read_to_string(&wayle_cfg) {
        let scheme_val = format!("\"{}\"", ext.matugen_scheme);
        let icon_val = format!("\"{effective_dash_icon}\"");
        let mut next = update_toml_table(
            &cur,
            "styling",
            &[
                ("matugen-scheme", &scheme_val),
                ("matugen-contrast", &ext.matugen_contrast),
            ],
        );
        next = update_toml_table(&next, "modules.dashboard", &[("icon-override", &icon_val)]);
        let _ = fs::write(&wayle_cfg, next);
    }

    // 2. Apply base Wayle preset + optional external Wayle/Hyprland/SCSS overrides
    let preset = resolve_preset(&ext.base_preset.to_string())
        .or_else(|| PRESETS.get(1))
        .ok_or_else(|| format!("Preset base {} não encontrado", ext.base_preset))?;
    apply_preset(preset, false)?;

    let mut needs_wayle_restart = false;
    if ext.wayle_location.is_some()
        || ext.wayle_layout.is_some()
        || !ext.wayle_bar_overrides.is_empty()
        || !ext.wayle_module_overrides.is_empty()
    {
        if let Ok(mut cfg) = fs::read_to_string(&wayle_cfg) {
            if let Some(ref loc) = ext.wayle_location {
                let loc_val = format!("\"{loc}\"");
                cfg = update_toml_table(&cfg, "bar", &[("location", &loc_val)]);
                needs_wayle_restart = true;
            }
            if !ext.wayle_bar_overrides.is_empty() {
                let pairs: Vec<(&str, &str)> = ext
                    .wayle_bar_overrides
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect();
                cfg = update_toml_table(&cfg, "bar", &pairs);
                needs_wayle_restart = true;
            }
            if let Some(ref layout) = ext.wayle_layout {
                cfg = replace_bar_layout(&cfg, layout);
                needs_wayle_restart = true;
            }
            for (mod_name, kvs) in &ext.wayle_module_overrides {
                let tbl = format!("modules.{mod_name}");
                let pairs: Vec<(&str, &str)> = kvs
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect();
                cfg = update_toml_table(&cfg, &tbl, &pairs);
                needs_wayle_restart = true;
            }
            // Always preserve native Rust dashboard click handlers
            cfg = update_toml_table(
                &cfg,
                "modules.dashboard",
                &[
                    ("left-click", "\"bash -c '$HOME/dotfiles/scripts/soberano-dashboard-rs'\""),
                    ("right-click", "\"bash -c '$HOME/dotfiles/scripts/soberano-dashboard-rs'\""),
                    ("middle-click", "\"bash -c '$HOME/dotfiles/scripts/soberano-overview.sh'\""),
                ],
            );
            let _ = fs::write(&wayle_cfg, cfg);
        }
    }

    // Override HUD companion when external theme specifies a dedicated `hud_mode`
    if let Some(ref hud_req) = ext.hud_mode {
        stop_hud_companions();
        match hud_req.as_str() {
            "none" | "off" => {}
            "cockpit" => start_hud_companion(HudCompanion::CockpitBar, &dotfiles),
            "ruler" => start_hud_companion(HudCompanion::DraftRuler, &dotfiles),
            slug => start_theme_hud_by_slug(slug, &dotfiles),
        }
    }

    let styles_dir = dotfiles.join("config/wayle/styles");
    let ext_scss_dst = styles_dir.join("_external_theme.scss");
    if let Some(ref scss_rel) = ext.bar_scss_rel {
        let scss_src = ext.dir.join(scss_rel);
        if let Ok(scss_body) = fs::read_to_string(&scss_src) {
            let _ = write_file_ensuring_dir(&ext_scss_dst, &scss_body);
            if ext.replace_base_scss {
                let standalone = format!(
                    "// Custom Wayle styles (Standalone Store Theme: {}).\n\
                     @import \"icons_depth\";\n\
                     @import \"external_theme\";\n\
                     @import \"theme_font\";\n",
                    ext.slug
                );
                let _ = fs::write(styles_dir.join("index.scss"), standalone);
            } else if let Ok(mut idx) = fs::read_to_string(styles_dir.join("index.scss")) {
                if !idx.contains("@import \"external_theme\";") {
                    idx.push_str("@import \"external_theme\";\n");
                }
                if !idx.contains("@import \"theme_font\";") {
                    idx.push_str("@import \"theme_font\";\n");
                }
                let _ = fs::write(styles_dir.join("index.scss"), idx);
            }
            needs_wayle_restart = true;
        }
    } else {
        let _ = fs::remove_file(&ext_scss_dst);
    }

    if ext.gaps_in.is_some()
        || ext.gaps_out.is_some()
        || ext.rounding.is_some()
        || ext.border_size.is_some()
        || ext.blur.is_some()
    {
        let h = preset.hypr;
        let gaps_in = ext.gaps_in.map(u32::from).unwrap_or(h.gaps_in);
        let gaps_out = ext
            .gaps_out
            .map(|v| v.to_string())
            .unwrap_or_else(|| h.gaps_out.to_string());
        let rounding = ext.rounding.map(u32::from).unwrap_or(h.rounding);
        let border_size = ext.border_size.map(u32::from).unwrap_or(h.border_size);
        let blur_enabled = ext.blur.unwrap_or(h.blur_enabled);
        let gaps_lua = format!(
            "-- Dynamic Hyprland Visuals (External Store Theme: {})\n\
             DYNAMIC_GAPS_IN = {gaps_in}\n\
             DYNAMIC_GAPS_OUT = {gaps_out}\n\
             DYNAMIC_ROUNDING = {rounding}\n\
             DYNAMIC_BORDER_SIZE = {border_size}\n\
             DYNAMIC_BORDER_ANGLE = {}\n\
             DYNAMIC_INACTIVE_OPACITY = {}\n\
             DYNAMIC_BLUR_ENABLED = {}\n\
             DYNAMIC_BLUR_SIZE = {}\n\
             DYNAMIC_BLUR_PASSES = {}\n\
             DYNAMIC_BLUR_XRAY = {}\n",
            ext.slug,
            h.border_angle,
            h.inactive_opacity,
            if blur_enabled { "true" } else { "false" },
            h.blur_size,
            h.blur_passes,
            if h.blur_xray { "true" } else { "false" },
        );
        let _ = write_file_ensuring_dir(&dotfiles.join("config/hypr/config/gaps_dynamic.lua"), &gaps_lua);
        if has_hyprland() {
            let eval_str = format!(
                "hl.config({{ general = {{ gaps_in = {gaps_in}, gaps_out = {gaps_out}, border_size = {border_size} }}, decoration = {{ rounding = {rounding}, blur = {{ enabled = {} }} }} }})",
                if blur_enabled { "true" } else { "false" },
            );
            run_quiet("hyprctl", &["eval", &eval_str]);
        }
    }

    if needs_wayle_restart {
        let wayle_active = run_quiet("systemctl", &["--user", "is-active", "--quiet", "wayle.service"]);
        if wayle_active || has_wayland() {
            run_quiet("systemctl", &["--user", "reset-failed", "wayle.service"]);
            run_quiet("systemctl", &["--user", "restart", "wayle.service"]);
        }
    }

    // 3. Animation profile (declarative [animation] table OR built-in profile) + Kitty opacity
    if let Some([x1, y1, x2, y2]) = ext.anim_bezier {
        let sp = ext.anim_speed.unwrap_or(3.2);
        let sp_out = (sp * 0.85).max(1.0);
        let sp_ws = (sp * 1.15).min(12.0);
        let sp_fade = (sp * 0.65).max(1.0);
        let win_st = ext.anim_win_style.as_deref().unwrap_or("popin 84%");
        let ws_st = ext.anim_ws_style.as_deref().unwrap_or("slide");
        let anim_lua = format!(
            "-- Declarative Store Animation Curve ({})\n\
             hl.curve(\"storeMain\", {{ type = \"bezier\", points = {{ {{{x1:.3}, {y1:.3}}}, {{{x2:.3}, {y2:.3}}} }} }})\n\
             hl.animation({{ leaf = \"global\",              enabled = true, speed = {sp:.2}, bezier = \"storeMain\" }})\n\
             hl.animation({{ leaf = \"windows\",             enabled = true, speed = {sp:.2}, bezier = \"storeMain\", style = \"{win_st}\" }})\n\
             hl.animation({{ leaf = \"windowsOut\",          enabled = true, speed = {sp_out:.2}, bezier = \"storeMain\", style = \"{win_st}\" }})\n\
             hl.animation({{ leaf = \"workspaces\",          enabled = true, speed = {sp_ws:.2}, bezier = \"storeMain\", style = \"{ws_st}\" }})\n\
             hl.animation({{ leaf = \"specialWorkspaceIn\",  enabled = true, speed = {sp:.2}, bezier = \"storeMain\", style = \"slide top\" }})\n\
             hl.animation({{ leaf = \"specialWorkspaceOut\", enabled = true, speed = {sp_out:.2}, bezier = \"storeMain\", style = \"slide bottom\" }})\n\
             hl.animation({{ leaf = \"fadeIn\",              enabled = true, speed = {sp_fade:.2}, bezier = \"storeMain\" }})\n\
             hl.animation({{ leaf = \"fadeOut\",             enabled = true, speed = {sp_fade:.2}, bezier = \"storeMain\" }})\n",
            ext.slug
        );
        let _ = write_file_ensuring_dir(&dotfiles.join("config/hypr/config/animations.lua"), &anim_lua);
        let _ = write_file_ensuring_dir(&cache.join("soberano_animation.txt"), &format!("Store:{}\n", ext.slug));
    } else {
        let anim_src = dotfiles
            .join("config/hypr/animations")
            .join(format!("{}.lua", ext.anim_profile));
        if anim_src.is_file() {
            let _ = fs::copy(&anim_src, dotfiles.join("config/hypr/config/animations.lua"));
            let _ = write_file_ensuring_dir(
                &cache.join("soberano_animation.txt"),
                &format!("{}\n", ext.anim_profile),
            );
        }
    }
    let kitty_cfg = dotfiles.join("config/kitty/kitty.conf");
    if let Ok(cur) = fs::read_to_string(&kitty_cfg) {
        let next = update_kitty_opacity(&cur, &ext.kitty_opacity);
        let _ = fs::write(&kitty_cfg, next);
    }

    // 4. Wallpaper + Matugen color extraction
    let wp_path = ext.wallpaper_path();
    let wp_script = dotfiles.join("scripts/WallpaperSelect.sh");
    if wp_path.is_file() && wp_script.is_file() {
        let _ = Command::new(&wp_script)
            .args(["--apply", &wp_path.to_string_lossy()])
            .env("SOBERANO_BUNDLE_APPLY", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    // 5. Adaptive GLSL screen shader (supports external .glsl inside theme dir OR built-in shader name)
    if ext.shader.ends_with(".glsl") {
        let sh_abs = ext.dir.join(&ext.shader);
        if sh_abs.is_file() {
            let _ = apply_shader(&sh_abs.to_string_lossy(), &dotfiles);
        }
    } else {
        let _ = apply_shader(&ext.shader, &dotfiles);
    }

    // 6. Reload Hyprland + Kitty + Notification
    if has_hyprland() {
        run_quiet("hyprctl", &["reload"]);
    }
    run_quiet("killall", &["-SIGUSR1", "kitty"]);

    let title = format!("󰏘 {} (Loja)", ext.name);
    let body = format!(
        "Autor: {} • v{}\nBase: Preset #{} • Cursor: {} • {}",
        ext.author, ext.version, ext.base_preset, ext.cursor_theme, ext.matugen_scheme
    );
    run_quiet("notify-send", &["-u", "normal", "-a", "Soberano Store", &title, &body]);

    println!(
        "✓ Tema externo '{}' ({}) aplicado com sucesso",
        ext.name, ext.slug
    );
    Ok(())
}

/// Spawn `soberano-theme-rs` detached inside its own systemd user scope so `wayle.service`
/// restarts can never terminate an in-flight theme or preset switch launched from the UI.
pub fn spawn_self_detached(args: &[String]) {
    let exe = env::current_exe()
        .ok()
        .and_then(|p| fs::canonicalize(p).ok())
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| dotfiles_dir().join("scripts/soberano-theme-rs").to_string_lossy().to_string());

    let mut cmd = Command::new("systemd-run");
    cmd.args(["--user", "--scope", "--quiet", "--", &exe]);
    cmd.args(args);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    if cmd.spawn().is_err() {
        let mut fallback = Command::new("setsid");
        fallback.arg("-f").arg(&exe).args(args);
        let _ = fallback
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adaptive_shader_substitutes_soberano_and_legacy_constants() {
        let css = "@define-color accent_color #38bdf8;\n@define-color window_fg_color #ffffff;\n";
        let (acc, fg) = parse_matugen_hex_colors(css).expect("valid hex");
        assert!((acc[0] - 56.0 / 255.0).abs() < 1e-4);

        let frag = "#version 300 es\nconst vec3 SOBERANO_ACCENT = vec3(0.1, 0.2, 0.3);\nconst vec3 SOBERANO_HIGHLIGHT = vec3(0.4, 0.5, 0.6);\nvoid main(){}\n";
        let out = render_adaptive_shader_source(frag, acc, fg).expect("should adapt");
        assert!(out.contains("const vec3 SOBERANO_ACCENT = vec3(0.2196, 0.7412, 0.9725);"));
        assert!(!out.contains("vec3(0.1, 0.2, 0.3)"));
    }

    #[test]
    fn non_adaptive_shader_returns_none() {
        let plain = "#version 300 es\nvoid main(){}\n";
        assert!(render_adaptive_shader_source(plain, [1.0, 0.0, 0.0], [1.0, 1.0, 1.0]).is_none());
    }
}
