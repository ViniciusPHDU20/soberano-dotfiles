use gtk4::prelude::*;
use gtk4::{
    gdk, glib, graphene::Point, Application, Box as GtkBox, Button, CssProvider,
    EventControllerKey, GestureClick, Grid, Image, Label, Orientation, Scale, Window,
};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::{Cell, RefCell};
use std::fs;
use std::io::Write;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;

const APP_ID: &str = "org.soberano.dashboard";

#[derive(Clone, Copy, PartialEq, Eq)]
enum DashArchetype {
    CyberHud,
    AppleControl,
    GlassCrystal,
    ZenEditorial,
    RetroMainframe,
}

#[derive(Clone, Copy)]
struct ThemeMeta {
    id: u8,
    name: &'static str,
    subtitle: &'static str,
    icon_file: &'static str,
    archetype: DashArchetype,
}

fn theme_meta(id: u8) -> ThemeMeta {
    match id {
        1 => ThemeMeta {
            id: 1,
            name: "Nordic Slate",
            subtitle: "FIORDES & ARDÓSIA • MODO SÓBRIO",
            icon_file: "cm-theme-nordic-symbolic.svg",
            archetype: DashArchetype::ZenEditorial,
        },
        2 => ThemeMeta {
            id: 2,
            name: "Cyberpunk Glow",
            subtitle: "SYS // NIGHT CITY OVERRIDE",
            icon_file: "cm-theme-cyberpunk-symbolic.svg",
            archetype: DashArchetype::CyberHud,
        },
        3 => ThemeMeta {
            id: 3,
            name: "Catppuccin Velvet",
            subtitle: "Suave • Tonal Spot • Conforto",
            icon_file: "cm-theme-velvet-symbolic.svg",
            archetype: DashArchetype::AppleControl,
        },
        4 => ThemeMeta {
            id: 4,
            name: "Japanese Minimalist",
            subtitle: "和 • WABI-SABI ZEN",
            icon_file: "cm-theme-zen-symbolic.svg",
            archetype: DashArchetype::ZenEditorial,
        },
        5 => ThemeMeta {
            id: 5,
            name: "Everforest Mist",
            subtitle: "NÉVOA ORGÂNICA • REPOUSO",
            icon_file: "cm-theme-everforest-symbolic.svg",
            archetype: DashArchetype::ZenEditorial,
        },
        6 => ThemeMeta {
            id: 6,
            name: "Crimson Eclipse",
            subtitle: "OPS // ECLIPSE TÁTICO",
            icon_file: "cm-theme-eclipse-symbolic.svg",
            archetype: DashArchetype::CyberHud,
        },
        7 => ThemeMeta {
            id: 7,
            name: "Aurora Soundstage",
            subtitle: "Espectro Boreal & Áudio",
            icon_file: "cm-theme-aurora-symbolic.svg",
            archetype: DashArchetype::GlassCrystal,
        },
        8 => ThemeMeta {
            id: 8,
            name: "Tokyo Sakura",
            subtitle: "Sakura Spring • Expressivo",
            icon_file: "cm-theme-sakura-symbolic.svg",
            archetype: DashArchetype::AppleControl,
        },
        9 => ThemeMeta {
            id: 9,
            name: "Glassmorphism Frost",
            subtitle: "Cristal Glacial • Vidro Fosco",
            icon_file: "cm-theme-frost-symbolic.svg",
            archetype: DashArchetype::GlassCrystal,
        },
        10 => ThemeMeta {
            id: 10,
            name: "ROG Cyber-HUD",
            subtitle: "ARMORY // TELEMETRIA DUAL-SURFACE",
            icon_file: "cm-theme-rog-symbolic.svg",
            archetype: DashArchetype::CyberHud,
        },
        11 => ThemeMeta {
            id: 11,
            name: "Swiss Editorial",
            subtitle: "GRADE TIPOGRÁFICA • EDIÇÃO 11",
            icon_file: "cm-theme-swiss-symbolic.svg",
            archetype: DashArchetype::ZenEditorial,
        },
        12 => ThemeMeta {
            id: 12,
            name: "Retro Terminal",
            subtitle: "[ MAINFRAME // SOBERANO-TTY ]",
            icon_file: "cm-theme-retro-symbolic.svg",
            archetype: DashArchetype::RetroMainframe,
        },
        13 => ThemeMeta {
            id: 13,
            name: "Archipelago Float",
            subtitle: "Ilhas Flutuantes • Espaço Livre",
            icon_file: "cm-theme-archipelago-symbolic.svg",
            archetype: DashArchetype::GlassCrystal,
        },
        14 => ThemeMeta {
            id: 14,
            name: "macOS Dock",
            subtitle: "Central de Controle",
            icon_file: "cm-theme-macos-symbolic.svg",
            archetype: DashArchetype::AppleControl,
        },
        15 => ThemeMeta {
            id: 15,
            name: "Stealth Dark",
            subtitle: "[ NOIR // ZERO DISTRAÇÕES ]",
            icon_file: "cm-theme-stealth-symbolic.svg",
            archetype: DashArchetype::RetroMainframe,
        },
        _ => ThemeMeta {
            id: 1,
            name: "Soberano",
            subtitle: "Painel do Sistema",
            icon_file: "cm-beastie-symbolic.svg",
            archetype: DashArchetype::ZenEditorial,
        },
    }
}

fn socket_path() -> PathBuf {
    let dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(dir).join("soberano_dashboard.sock")
}

fn read_active_theme_id() -> u8 {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let cache = std::env::var("XDG_CACHE_HOME").unwrap_or_else(|_| format!("{home}/.cache"));
    fs::read_to_string(Path::new(&cache).join("soberano_active_theme.txt"))
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .filter(|&n| (1..=15).contains(&n))
        .unwrap_or(1)
}

fn read_active_preset_id() -> u8 {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let cache = std::env::var("XDG_CACHE_HOME").unwrap_or_else(|_| format!("{home}/.cache"));
    fs::read_to_string(Path::new(&cache).join("soberano_wayle_preset.txt"))
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .unwrap_or(2)
}

fn extract_rgba_hex(line: &str) -> Option<String> {
    let start = line.find("rgba(")? + 5;
    let rest = &line[start..];
    let end = rest.find(')')?;
    let hex: String = rest[..end].chars().take(6).collect();
    if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(format!("#{hex}"))
    } else {
        None
    }
}

fn load_matugen_colors() -> (String, String) {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let gtk_colors = Path::new(&home).join(".config/gtk-4.0/colors.css");
    if let Ok(content) = fs::read_to_string(&gtk_colors) {
        if !content.trim().is_empty() {
            let mut accent = "#96cdf8".to_string();
            for line in content.lines() {
                if let Some(rest) = line.strip_prefix("@define-color accent_color ") {
                    accent = rest.trim().trim_end_matches(';').to_string();
                    break;
                }
            }
            return (content, accent);
        }
    }

    let lua_colors = Path::new(&home).join("dotfiles/config/hypr/config/colors_dynamic.lua");
    let mut accent = "#96cdf8".to_string();
    let mut bg = "#101417".to_string();
    if let Ok(lua) = fs::read_to_string(lua_colors) {
        for line in lua.lines() {
            if line.contains("DYNAMIC_ACTIVE_1") {
                if let Some(hex) = extract_rgba_hex(line) {
                    accent = hex;
                }
            } else if line.contains("DYNAMIC_SURFACE") {
                if let Some(hex) = extract_rgba_hex(line) {
                    bg = hex;
                }
            }
        }
    }

    let css = format!(
        "@define-color accent_color {accent};\n\
         @define-color accent_fg_color {bg};\n\
         @define-color window_bg_color {bg};\n\
         @define-color window_fg_color #e0e3e8;\n\
         @define-color card_bg_color #24292e;\n\
         @define-color headerbar_bg_color #1b2024;\n\
         @define-color destructive_color #ffb4ab;\n"
    );
    (css, accent)
}

fn render_theme_icon_svg(icon_file: &str, accent_hex: &str) -> Option<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let src = Path::new(&home)
        .join("dotfiles/config/wayle/icons")
        .join(icon_file);
    let raw = fs::read_to_string(src).ok()?;
    let tinted = raw
        .replace("currentColor", accent_hex)
        .replace("rgb(0,0,0)", accent_hex);
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    let dst = Path::new(&runtime).join("soberano_dashboard_icon.svg");
    fs::write(&dst, tinted).ok()?;
    Some(dst)
}

fn build_css(meta: ThemeMeta, colors_css: &str) -> String {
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
        DashArchetype::CyberHud => (
            "alpha(@window_bg_color, 0.96)",
            "alpha(@accent_color, 0.78)",
            2,
            0,
            "alpha(@card_bg_color, 0.65)",
            "alpha(@accent_color, 0.28)",
            0,
            0,
            "'JetBrainsMono Nerd Font', 'MesloLGS Nerd Font', monospace",
            "uppercase",
        ),
        DashArchetype::AppleControl => (
            "alpha(@window_bg_color, 0.84)",
            "alpha(#ffffff, 0.18)",
            1,
            20,
            "alpha(@card_bg_color, 0.56)",
            "alpha(#ffffff, 0.10)",
            14,
            12,
            "'SF Pro Display', 'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            "none",
        ),
        DashArchetype::GlassCrystal => (
            "alpha(@window_bg_color, 0.82)",
            "alpha(#ffffff, 0.28)",
            1,
            18,
            "alpha(@card_bg_color, 0.52)",
            "alpha(#ffffff, 0.16)",
            14,
            12,
            "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
            "none",
        ),
        DashArchetype::ZenEditorial => {
            let r = if meta.id == 11 { 2 } else if meta.id == 5 { 14 } else { 8 };
            let cr = if meta.id == 11 { 2 } else if meta.id == 5 { 12 } else { 6 };
            (
                "alpha(@window_bg_color, 0.95)",
                "alpha(@window_fg_color, 0.16)",
                1,
                r,
                "alpha(@card_bg_color, 0.45)",
                "alpha(@window_fg_color, 0.09)",
                cr,
                cr,
                "'Noto Sans', 'JetBrainsMono Nerd Font', sans-serif",
                if meta.id == 11 { "uppercase" } else { "none" },
            )
        }
        DashArchetype::RetroMainframe => (
            "alpha(@window_bg_color, 0.97)",
            "@accent_color",
            2,
            0,
            "alpha(@card_bg_color, 0.52)",
            "alpha(@accent_color, 0.35)",
            0,
            0,
            "'JetBrainsMono Nerd Font', 'MesloLGS Nerd Font', monospace",
            "uppercase",
        ),
    };

    format!(
        "{colors_css}
        window {{
            background-color: transparent;
        }}
        .dash-backdrop {{
            background-color: transparent;
        }}
        .dash-shell {{
            background-color: {shell_bg};
            border: {shell_bw}px solid {shell_border};
            border-radius: {shell_radius}px;
            padding: 16px;
            box-shadow: 0 20px 48px rgba(0, 0, 0, 0.56);
            font-family: {font_family};
        }}
        .dash-header {{
            padding-bottom: 10px;
            border-bottom: 1px solid {card_border};
        }}
        .dash-emblem-wrap {{
            background-color: alpha(@accent_color, 0.14);
            border: 1px solid alpha(@accent_color, 0.38);
            border-radius: {btn_radius}px;
            padding: 8px;
        }}
        .dash-title {{
            font-size: 14.5px;
            font-weight: 800;
            color: @window_fg_color;
            text-transform: {title_transform};
        }}
        .dash-subtitle {{
            font-size: 10.5px;
            font-weight: 700;
            color: @accent_color;
            letter-spacing: 0.4px;
        }}
        .dash-theme-pill {{
            background-color: alpha(@accent_color, 0.16);
            border: 1px solid alpha(@accent_color, 0.45);
            color: @accent_color;
            border-radius: {btn_radius}px;
            padding: 5px 10px;
            font-size: 11px;
            font-weight: 700;
        }}
        .dash-theme-pill:hover {{
            background-color: @accent_color;
            color: @accent_fg_color;
        }}
        .dash-card {{
            background-color: {card_bg};
            border: 1px solid {card_border};
            border-radius: {card_radius}px;
            padding: 10px 12px;
        }}
        .dash-sec-label {{
            font-size: 10.5px;
            font-weight: 800;
            color: alpha(@window_fg_color, 0.62);
            letter-spacing: 0.5px;
            text-transform: uppercase;
        }}
        .dash-tile {{
            background-color: alpha(@window_fg_color, 0.05);
            border: 1px solid {card_border};
            border-radius: {btn_radius}px;
            color: @window_fg_color;
            padding: 8px 10px;
            font-size: 11.5px;
            font-weight: 700;
        }}
        .dash-tile:hover {{
            background-color: alpha(@accent_color, 0.22);
            border-color: @accent_color;
            color: @accent_color;
        }}
        .dash-slider trough {{
            min-height: 10px;
            border-radius: {btn_radius}px;
            background-color: alpha(@window_fg_color, 0.14);
        }}
        .dash-slider highlight {{
            min-height: 10px;
            border-radius: {btn_radius}px;
            background-color: @accent_color;
        }}
        .dash-slider slider {{
            min-width: 16px;
            min-height: 16px;
            border-radius: {btn_radius}px;
            background-color: @window_fg_color;
        }}
        .dash-media-title {{
            font-size: 12px;
            font-weight: 700;
            color: @window_fg_color;
        }}
        .dash-media-sub {{
            font-size: 10.5px;
            color: alpha(@window_fg_color, 0.62);
        }}
        .dash-mini-btn {{
            background-color: alpha(@window_fg_color, 0.07);
            border: 1px solid {card_border};
            border-radius: {btn_radius}px;
            color: @window_fg_color;
            padding: 4px 9px;
            font-size: 12px;
            font-weight: 700;
        }}
        .dash-mini-btn:hover {{
            background-color: @accent_color;
            color: @accent_fg_color;
        }}
        .dash-stat-val {{
            font-size: 12.5px;
            font-weight: 800;
            color: @accent_color;
        }}
        .dash-stat-lbl {{
            font-size: 10px;
            color: alpha(@window_fg_color, 0.65);
        }}
        .dash-pwr-btn {{
            background-color: alpha(@window_fg_color, 0.05);
            border: 1px solid {card_border};
            border-radius: {btn_radius}px;
            color: @window_fg_color;
            padding: 7px 8px;
            font-size: 11px;
            font-weight: 700;
        }}
        .dash-pwr-btn:hover {{
            background-color: alpha(@accent_color, 0.22);
            border-color: @accent_color;
        }}
        .dash-pwr-danger:hover {{
            background-color: alpha(@destructive_color, 0.22);
            border-color: @destructive_color;
            color: @destructive_color;
        }}
        "
    )
}

fn spawn_detached(cmd: &str, args: &[&str]) {
    let _ = Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn read_cpu_pair() -> (u64, u64) {
    if let Ok(stat) = fs::read_to_string("/proc/stat") {
        if let Some(first) = stat.lines().next() {
            let mut parts = first.split_whitespace();
            if parts.next() == Some("cpu") {
                let vals: Vec<u64> = parts.filter_map(|s| s.parse::<u64>().ok()).collect();
                let total: u64 = vals.iter().sum();
                let idle = vals.get(3).copied().unwrap_or(0) + vals.get(4).copied().unwrap_or(0);
                return (total, idle);
            }
        }
    }
    (0, 0)
}

fn read_ram_gib() -> (f64, f64) {
    let mut total_kb = 0.0f64;
    let mut avail_kb = 0.0f64;
    if let Ok(meminfo) = fs::read_to_string("/proc/meminfo") {
        for line in meminfo.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                total_kb = rest
                    .split_whitespace()
                    .next()
                    .and_then(|s| s.parse::<f64>().ok())
                    .unwrap_or(0.0);
            } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
                avail_kb = rest
                    .split_whitespace()
                    .next()
                    .and_then(|s| s.parse::<f64>().ok())
                    .unwrap_or(0.0);
            }
        }
    }
    let gib = 1024.0 * 1024.0;
    (((total_kb - avail_kb).max(0.0)) / gib, total_kb / gib)
}

fn read_temp_c() -> Option<f64> {
    let preferred = ["k10temp", "coretemp", "zenpower", "acpitz"];
    let mut best_prio = usize::MAX;
    let mut best = None;
    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        for entry in entries.flatten() {
            let dir = entry.path();
            let name = fs::read_to_string(dir.join("name"))
                .unwrap_or_default()
                .to_lowercase();
            if let Ok(raw) = fs::read_to_string(dir.join("temp1_input")) {
                if let Ok(milli) = raw.trim().parse::<f64>() {
                    let c = milli / 1000.0;
                    if c > 0.0 && c < 130.0 {
                        let prio = preferred
                            .iter()
                            .position(|&p| name.contains(p))
                            .unwrap_or(preferred.len());
                        if prio < best_prio {
                            best_prio = prio;
                            best = Some(c);
                        }
                    }
                }
            }
        }
    }
    best
}

fn read_uptime() -> String {
    if let Ok(raw) = fs::read_to_string("/proc/uptime") {
        if let Some(sec_str) = raw.split_whitespace().next() {
            if let Ok(secs) = sec_str.parse::<f64>() {
                let total_m = (secs as u64) / 60;
                let h = total_m / 60;
                let m = total_m % 60;
                return format!("{h}h {m:02}m");
            }
        }
    }
    "—".to_string()
}

fn read_wpctl_volume() -> (f64, bool) {
    let Ok(out) = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
    else {
        return (0.5, false);
    };
    let s = String::from_utf8_lossy(&out.stdout);
    let muted = s.contains("[MUTED]");
    let vol = s
        .split_whitespace()
        .find_map(|w| w.parse::<f64>().ok())
        .unwrap_or(0.5);
    ((vol * 100.0).clamp(0.0, 150.0), muted)
}

fn read_player_info() -> (String, String, bool) {
    let Ok(status_out) = Command::new("playerctl").arg("status").output() else {
        return (
            "Nenhuma mídia ativa".to_string(),
            "Player ocioso".to_string(),
            false,
        );
    };
    let status = String::from_utf8_lossy(&status_out.stdout).trim().to_string();
    if status != "Playing" && status != "Paused" {
        return (
            "Nenhuma mídia ativa".to_string(),
            "Abra um player ou Spotify".to_string(),
            false,
        );
    }
    let meta = Command::new("playerctl")
        .args(["metadata", "--format", "{{title}}\n{{artist}}"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let mut lines = meta.lines();
    let title = lines
        .next()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("Reproduzindo mídia");
    let artist = lines
        .next()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or(&status);
    (
        title.chars().take(34).collect(),
        artist.chars().take(34).collect(),
        status == "Playing",
    )
}

fn build_ui(app: &Application, sock_path: PathBuf) {
    let theme_id = read_active_theme_id();
    let preset_id = read_active_preset_id();
    let meta = theme_meta(theme_id);
    let (colors_css, accent_hex) = load_matugen_colors();

    let provider = CssProvider::new();
    provider.load_from_string(&build_css(meta, &colors_css));
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let window = Window::builder()
        .application(app)
        .title("Dashboard — Soberano")
        .build();
    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_keyboard_mode(KeyboardMode::OnDemand);
    window.set_exclusive_zone(-1);
    window.set_namespace(Some("soberano-dashboard"));
    for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        window.set_anchor(edge, true);
    }

    let close_window = {
        let app_clone = app.clone();
        let sock_clone = sock_path.clone();
        Rc::new(move || {
            let _ = fs::remove_file(&sock_clone);
            app_clone.quit();
        })
    };

    let backdrop = GtkBox::new(Orientation::Vertical, 0);
    backdrop.add_css_class("dash-backdrop");
    backdrop.set_hexpand(true);
    backdrop.set_vexpand(true);

    let shell = GtkBox::new(Orientation::Vertical, 12);
    shell.add_css_class("dash-shell");
    shell.set_size_request(392, -1);
    shell.set_hexpand(true);
    shell.set_vexpand(true);

    // Anchor smartly near the dashboard button of the active bar preset
    match preset_id {
        4 => {
            // macOS Dock bottom centered
            shell.set_halign(gtk4::Align::Center);
            shell.set_valign(gtk4::Align::End);
            shell.set_margin_bottom(68);
        }
        14 => {
            // Swiss Editorial bottom-left
            shell.set_halign(gtk4::Align::Start);
            shell.set_valign(gtk4::Align::End);
            shell.set_margin_bottom(50);
            shell.set_margin_start(14);
        }
        11 => {
            // Japanese Minimalist left vertical bar
            shell.set_halign(gtk4::Align::Start);
            shell.set_valign(gtk4::Align::Start);
            shell.set_margin_top(16);
            shell.set_margin_start(62);
        }
        6 | 10 | 13 => {
            // Centered top bars (Island / Zen / Notch)
            shell.set_halign(gtk4::Align::Center);
            shell.set_valign(gtk4::Align::Start);
            shell.set_margin_top(54);
        }
        _ => {
            // Standard top-left bars & Cockpit
            shell.set_halign(gtk4::Align::Start);
            shell.set_valign(gtk4::Align::Start);
            shell.set_margin_top(54);
            shell.set_margin_start(14);
        }
    }

    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/viniciusphdu".to_string());
    let user = std::env::var("USER").unwrap_or_else(|_| "soberano".to_string());

    // Header: Theme Emblem + Name + Quick Theme Switch button
    let header = GtkBox::new(Orientation::Horizontal, 10);
    header.add_css_class("dash-header");

    let emblem_wrap = GtkBox::new(Orientation::Vertical, 0);
    emblem_wrap.add_css_class("dash-emblem-wrap");
    emblem_wrap.set_valign(gtk4::Align::Center);
    if let Some(svg_path) = render_theme_icon_svg(meta.icon_file, &accent_hex) {
        let img = Image::from_file(svg_path);
        img.set_pixel_size(24);
        emblem_wrap.append(&img);
    }

    let hdr_texts = GtkBox::new(Orientation::Vertical, 2);
    hdr_texts.set_hexpand(true);
    hdr_texts.set_valign(gtk4::Align::Center);
    let hdr_title = Label::new(Some(meta.name));
    hdr_title.add_css_class("dash-title");
    hdr_title.set_halign(gtk4::Align::Start);
    let hdr_sub = Label::new(Some(meta.subtitle));
    hdr_sub.add_css_class("dash-subtitle");
    hdr_sub.set_halign(gtk4::Align::Start);
    hdr_texts.append(&hdr_title);
    hdr_texts.append(&hdr_sub);

    let btn_theme = Button::with_label("󰏘  Temas");
    btn_theme.add_css_class("dash-theme-pill");
    btn_theme.set_valign(gtk4::Align::Center);
    {
        let cw = Rc::clone(&close_window);
        let h = home.clone();
        btn_theme.connect_clicked(move |_| {
            let s = format!("{h}/dotfiles/scripts/soberano-theme.sh");
            spawn_detached(&s, &[]);
            cw();
        });
    }

    header.append(&emblem_wrap);
    header.append(&hdr_texts);
    header.append(&btn_theme);
    shell.append(&header);

    // Quick Apps & System Grid (2x2)
    let apps_card = GtkBox::new(Orientation::Vertical, 8);
    apps_card.add_css_class("dash-card");
    let apps_lbl = Label::new(Some(match meta.archetype {
        DashArchetype::RetroMainframe => "[ LAUNCHERS ]",
        DashArchetype::CyberHud => "// ATALHOS DO SISTEMA",
        _ => "Atalhos & Aparência",
    }));
    apps_lbl.add_css_class("dash-sec-label");
    apps_lbl.set_halign(gtk4::Align::Start);
    apps_card.append(&apps_lbl);

    let apps_grid = Grid::new();
    apps_grid.set_column_spacing(8);
    apps_grid.set_row_spacing(8);
    apps_grid.set_column_homogeneous(true);

    let quick_launchers: &[(&str, &str, &[&str])] = &[
        ("󰸉  Wallpapers", "dotfiles/scripts/WallpaperSelect.sh", &[]),
        ("󰍹  Monitores", "dotfiles/scripts/display-picker-rs", &[]),
        ("󰌌  Atalhos", "dotfiles/scripts/KeyBinds.sh", &[]),
        ("󰕮  Barras", "dotfiles/scripts/WayleBarPresetSelect.sh", &[]),
    ];

    for (idx, (lbl, rel_cmd, args)) in quick_launchers.iter().enumerate() {
        let btn = Button::with_label(lbl);
        btn.add_css_class("dash-tile");
        let cw = Rc::clone(&close_window);
        let cmd_full = format!("{home}/{rel_cmd}");
        let owned_args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        btn.connect_clicked(move |_| {
            let refs: Vec<&str> = owned_args.iter().map(|s| s.as_str()).collect();
            spawn_detached(&cmd_full, &refs);
            cw();
        });
        apps_grid.attach(&btn, (idx as i32) % 2, (idx as i32) / 2, 1, 1);
    }
    apps_card.append(&apps_grid);
    shell.append(&apps_card);

    // Quick Toggles (2x2)
    let ctl_card = GtkBox::new(Orientation::Vertical, 8);
    ctl_card.add_css_class("dash-card");
    let ctl_lbl = Label::new(Some(match meta.archetype {
        DashArchetype::RetroMainframe => "[ SUBSISTEMAS ]",
        DashArchetype::CyberHud => "// MODOS & EFEITOS",
        _ => "Controles Rápidos",
    }));
    ctl_lbl.add_css_class("dash-sec-label");
    ctl_lbl.set_halign(gtk4::Align::Start);
    ctl_card.append(&ctl_lbl);

    let ctl_grid = Grid::new();
    ctl_grid.set_column_spacing(8);
    ctl_grid.set_row_spacing(8);
    ctl_grid.set_column_homogeneous(true);

    let toggles: &[(&str, &str, &[&str])] = &[
        ("󰃟  Shaders", "dotfiles/config/hypr/scripts/shader-manager.sh", &["menu"]),
        ("󰓅  Energia", "dotfiles/scripts/soberano-power-profile.sh", &[]),
        ("󰊗  Modo Gamer", "dotfiles/scripts/GameMode.sh", &[]),
        ("󰕾  Sons UI", "dotfiles/scripts/soberano-sound-ctl.sh", &["toggle"]),
    ];

    for (idx, (lbl, rel_cmd, args)) in toggles.iter().enumerate() {
        let btn = Button::with_label(lbl);
        btn.add_css_class("dash-tile");
        let cw = Rc::clone(&close_window);
        let cmd_full = format!("{home}/{rel_cmd}");
        let owned_args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        btn.connect_clicked(move |_| {
            let refs: Vec<&str> = owned_args.iter().map(|s| s.as_str()).collect();
            spawn_detached(&cmd_full, &refs);
            cw();
        });
        ctl_grid.attach(&btn, (idx as i32) % 2, (idx as i32) / 2, 1, 1);
    }
    ctl_card.append(&ctl_grid);
    shell.append(&ctl_card);

    // Volume & Media Section (Control Center feel)
    let av_card = GtkBox::new(Orientation::Vertical, 8);
    av_card.add_css_class("dash-card");

    let (init_vol, init_muted) = read_wpctl_volume();
    let vol_row = GtkBox::new(Orientation::Horizontal, 8);
    let mute_btn = Button::with_label(if init_muted { "󰝟" } else { "󰕾" });
    mute_btn.add_css_class("dash-mini-btn");

    let vol_scale = Scale::with_range(Orientation::Horizontal, 0.0, 100.0, 1.0);
    vol_scale.add_css_class("dash-slider");
    vol_scale.set_hexpand(true);
    vol_scale.set_value(init_vol.clamp(0.0, 100.0));

    let vol_pct_lbl = Label::new(Some(&format!("{:.0}%", init_vol)));
    vol_pct_lbl.add_css_class("dash-stat-val");
    vol_pct_lbl.set_width_chars(4);

    let updating_vol = Rc::new(Cell::new(false));
    {
        let lbl = vol_pct_lbl.clone();
        let flag = Rc::clone(&updating_vol);
        vol_scale.connect_value_changed(move |sc| {
            if flag.get() {
                return;
            }
            let v = sc.value().round() as i32;
            lbl.set_text(&format!("{v}%"));
            spawn_detached("wpctl", &["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{v}%")]);
        });
    }
    {
        let mb = mute_btn.clone();
        mute_btn.connect_clicked(move |_| {
            let _ = Command::new("wpctl")
                .args(["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"])
                .status();
            let (_, m) = read_wpctl_volume();
            mb.set_label(if m { "󰝟" } else { "󰕾" });
        });
    }

    vol_row.append(&mute_btn);
    vol_row.append(&vol_scale);
    vol_row.append(&vol_pct_lbl);
    av_card.append(&vol_row);

    // Media row
    let (m_title, m_sub, m_playing) = read_player_info();
    let media_row = GtkBox::new(Orientation::Horizontal, 8);
    let media_texts = GtkBox::new(Orientation::Vertical, 1);
    media_texts.set_hexpand(true);
    let media_title = Label::new(Some(&m_title));
    media_title.add_css_class("dash-media-title");
    media_title.set_halign(gtk4::Align::Start);
    media_title.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    let media_sub = Label::new(Some(&m_sub));
    media_sub.add_css_class("dash-media-sub");
    media_sub.set_halign(gtk4::Align::Start);
    media_sub.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    media_texts.append(&media_title);
    media_texts.append(&media_sub);

    let prev_btn = Button::with_label("󰒮");
    prev_btn.add_css_class("dash-mini-btn");
    let play_btn = Button::with_label(if m_playing { "󰏤" } else { "󰐊" });
    play_btn.add_css_class("dash-mini-btn");
    let next_btn = Button::with_label("󰒭");
    next_btn.add_css_class("dash-mini-btn");

    prev_btn.connect_clicked(|_| spawn_detached("playerctl", &["previous"]));
    {
        let pb = play_btn.clone();
        let mt = media_title.clone();
        let ms = media_sub.clone();
        play_btn.connect_clicked(move |_| {
            let _ = Command::new("playerctl").arg("play-pause").status();
            let (t, s, playing) = read_player_info();
            mt.set_text(&t);
            ms.set_text(&s);
            pb.set_label(if playing { "󰏤" } else { "󰐊" });
        });
    }
    next_btn.connect_clicked(|_| spawn_detached("playerctl", &["next"]));

    media_row.append(&media_texts);
    media_row.append(&prev_btn);
    media_row.append(&play_btn);
    media_row.append(&next_btn);
    av_card.append(&media_row);
    shell.append(&av_card);

    // Compact Live Stats (/proc & /sys)
    let stats_card = GtkBox::new(Orientation::Horizontal, 8);
    stats_card.add_css_class("dash-card");
    stats_card.set_homogeneous(true);

    let make_stat = |label: &str, init: &str| -> (GtkBox, Label) {
        let b = GtkBox::new(Orientation::Vertical, 1);
        let v = Label::new(Some(init));
        v.add_css_class("dash-stat-val");
        let l = Label::new(Some(label));
        l.add_css_class("dash-stat-lbl");
        b.append(&v);
        b.append(&l);
        (b, v)
    };

    let (b_cpu, l_cpu) = make_stat("CPU", "...");
    let (b_ram, l_ram) = make_stat("RAM", "...");
    let (b_tmp, l_tmp) = make_stat("TEMP", "...");
    let (b_up, l_up) = make_stat(&user, &read_uptime());
    stats_card.append(&b_cpu);
    stats_card.append(&b_ram);
    stats_card.append(&b_tmp);
    stats_card.append(&b_up);
    shell.append(&stats_card);

    let prev_cpu = Rc::new(RefCell::new(read_cpu_pair()));
    let refresh_stats = {
        let l_cpu = l_cpu.clone();
        let l_ram = l_ram.clone();
        let l_tmp = l_tmp.clone();
        let l_up = l_up.clone();
        let prev_cpu = Rc::clone(&prev_cpu);
        Rc::new(move || {
            let (t, i) = read_cpu_pair();
            let (pt, pi) = *prev_cpu.borrow();
            let dt = t.saturating_sub(pt);
            let di = i.saturating_sub(pi);
            let pct = if dt > 0 {
                ((dt.saturating_sub(di)) as f64 / dt as f64) * 100.0
            } else {
                0.0
            };
            *prev_cpu.borrow_mut() = (t, i);
            l_cpu.set_text(&format!("{pct:.0}%"));
            let (used, total) = read_ram_gib();
            l_ram.set_text(&format!("{used:.1}/{total:.0}G"));
            let tmp = read_temp_c()
                .map(|c| format!("{c:.0}°C"))
                .unwrap_or_else(|| "—".to_string());
            l_tmp.set_text(&tmp);
            l_up.set_text(&read_uptime());
        })
    };
    refresh_stats();
    {
        let rs = Rc::clone(&refresh_stats);
        glib::timeout_add_local_once(std::time::Duration::from_millis(160), move || rs());
    }
    {
        let rs = Rc::clone(&refresh_stats);
        glib::timeout_add_local(std::time::Duration::from_millis(1500), move || {
            rs();
            glib::ControlFlow::Continue
        });
    }

    // Session & Power Footer
    let pwr_row = GtkBox::new(Orientation::Horizontal, 6);
    pwr_row.set_homogeneous(true);

    let power_actions: &[(&str, &str, &[&str], bool)] = &[
        ("󰌾  Bloquear", "loginctl", &["lock-session"], false),
        ("󰍃  Sair", "hyprctl", &["dispatch", "exit"], false),
        ("󰜉  Reiniciar", "systemctl", &["reboot"], true),
        ("󰐥  Desligar", "systemctl", &["poweroff"], true),
    ];

    for &(lbl, cmd, args, danger) in power_actions {
        let btn = Button::with_label(lbl);
        btn.add_css_class("dash-pwr-btn");
        if danger {
            btn.add_css_class("dash-pwr-danger");
        }
        let cw = Rc::clone(&close_window);
        let cmd_s = cmd.to_string();
        let owned_args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        btn.connect_clicked(move |_| {
            let refs: Vec<&str> = owned_args.iter().map(|s| s.as_str()).collect();
            spawn_detached(&cmd_s, &refs);
            cw();
        });
        pwr_row.append(&btn);
    }
    shell.append(&pwr_row);

    // Esc dismisses
    let key_ctrl = EventControllerKey::new();
    {
        let cw = Rc::clone(&close_window);
        key_ctrl.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                cw();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
    }
    window.add_controller(key_ctrl);

    // Click outside dismisses
    let click_ctrl = GestureClick::new();
    {
        let cw = Rc::clone(&close_window);
        let shell_ref = shell.clone();
        let backdrop_ref = backdrop.clone();
        click_ctrl.connect_pressed(move |_, _, x, y| {
            if let Some(bounds) = shell_ref.compute_bounds(&backdrop_ref) {
                if !bounds.contains_point(&Point::new(x as f32, y as f32)) {
                    cw();
                }
            }
        });
    }
    backdrop.add_controller(click_ctrl);

    backdrop.append(&shell);
    window.set_child(Some(&backdrop));

    if let Ok(listener) = UnixListener::bind(&sock_path) {
        let sock_clone = sock_path.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if stream.is_ok() {
                    let sock_main = sock_clone.clone();
                    glib::MainContext::default().invoke(move || {
                        let _ = fs::remove_file(&sock_main);
                        if let Some(app_main) = gtk4::gio::Application::default() {
                            app_main.quit();
                        }
                    });
                    break;
                }
            }
        });
    }

    window.present();
}

fn main() -> glib::ExitCode {
    if std::env::args().any(|a| a == "--help" || a == "-h") {
        println!("soberano-dashboard-rs — Adaptive GTK4 Dashboard Menu for Soberano Linux");
        println!("Usage: soberano-dashboard-rs [--help|--version]");
        return glib::ExitCode::SUCCESS;
    }
    if std::env::args().any(|a| a == "--version" || a == "-V") {
        println!("soberano-dashboard-rs {}", env!("CARGO_PKG_VERSION"));
        return glib::ExitCode::SUCCESS;
    }

    if std::env::var_os("GTK_A11Y").is_none() {
        std::env::set_var("GTK_A11Y", "none");
    }

    let sock_path = socket_path();
    if let Ok(mut stream) = UnixStream::connect(&sock_path) {
        let _ = stream.write_all(b"toggle\n");
        return glib::ExitCode::SUCCESS;
    }
    let _ = fs::remove_file(&sock_path);

    let app = Application::builder().application_id(APP_ID).build();
    let sock_for_ui = sock_path.clone();
    app.connect_activate(move |app| {
        build_ui(app, sock_for_ui.clone());
    });
    let code = app.run();
    let _ = fs::remove_file(&sock_path);
    code
}
