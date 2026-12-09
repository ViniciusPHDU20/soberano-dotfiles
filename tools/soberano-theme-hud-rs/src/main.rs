mod creative_fx;
mod hermetic;
mod store_huds;

use gtk4::cairo;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{gdk, Application, CssProvider, DrawingArea, Window};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use serde_json::Value;
use std::cell::RefCell;
use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::rc::Rc;

const APP_PREFIX: &str = "org.soberano.theme_hud";

#[derive(Clone, Copy, PartialEq, Eq)]
enum HudMode {
    Cyberpunk,
    Swiss,
    Retro,
    Crimson,
    Stealth,
    Zen,
    Aurora,
    Portal,
    Baphomet,
    Chronos,
    Sonar,
    Origami,
    Tape,
    Biolum,
    Viewfinder,
    TelemetryTower,
    LFrameRail,
    BezelPill,
    EditorialTicker,
}

impl HudMode {
    fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "cyberpunk" | "cyber" => Some(Self::Cyberpunk),
            "swiss" | "editorial" => Some(Self::Swiss),
            "retro" | "terminal" => Some(Self::Retro),
            "crimson" | "eclipse" => Some(Self::Crimson),
            "stealth" | "noir" => Some(Self::Stealth),
            "zen" | "japanese" => Some(Self::Zen),
            "aurora" | "soundstage" => Some(Self::Aurora),
            "portal" | "c137" | "rickmorty" => Some(Self::Portal),
            "baphomet" | "sigil" | "occult" | "sanctum" => Some(Self::Baphomet),
            "chronos" | "astrolabe" | "horology" => Some(Self::Chronos),
            "sonar" | "radar" => Some(Self::Sonar),
            "origami" | "paper" => Some(Self::Origami),
            "tape" | "synthwave" | "cassette" => Some(Self::Tape),
            "biolum" | "reef" | "abyssal" => Some(Self::Biolum),
            "viewfinder" | "quad-corner" => Some(Self::Viewfinder),
            "telemetry-tower" | "tower" => Some(Self::TelemetryTower),
            "lframe-rail" | "lframe" => Some(Self::LFrameRail),
            "bezel-pill" | "bezel" => Some(Self::BezelPill),
            "editorial-ticker" | "ticker" => Some(Self::EditorialTicker),
            _ => None,
        }
    }

    fn slug(&self) -> &'static str {
        match self {
            Self::Cyberpunk => "cyberpunk",
            Self::Swiss => "swiss",
            Self::Retro => "retro",
            Self::Crimson => "crimson",
            Self::Stealth => "stealth",
            Self::Zen => "zen",
            Self::Aurora => "aurora",
            Self::Portal => "portal",
            Self::Baphomet => "baphomet",
            Self::Chronos => "chronos",
            Self::Sonar => "sonar",
            Self::Origami => "origami",
            Self::Tape => "tape",
            Self::Biolum => "biolum",
            Self::Viewfinder => "viewfinder",
            Self::TelemetryTower => "telemetry_tower",
            Self::LFrameRail => "lframe_rail",
            Self::BezelPill => "bezel_pill",
            Self::EditorialTicker => "editorial_ticker",
        }
    }
}

#[derive(Clone, PartialEq)]
pub(crate) struct HudState {
    pub(crate) mon_w: f64,
    pub(crate) mon_h: f64,
    pub(crate) mon_hz: i64,
    pub(crate) active_ws: i64,
    pub(crate) has_win: bool,
    pub(crate) win_x: i64,
    pub(crate) win_y: i64,
    pub(crate) win_w: i64,
    pub(crate) win_h: i64,
    pub(crate) floating: bool,
    pub(crate) fullscreen: bool,
    pub(crate) win_class: String,
    pub(crate) cpu_pct: f64,
    pub(crate) ram_used_g: f64,
    pub(crate) ram_total_g: f64,
    pub(crate) temp_c: Option<f64>,
    pub(crate) load_1m: String,
    pub(crate) uptime: String,
    pub(crate) media_text: String,
    pub(crate) accent: (f64, f64, f64),
    pub(crate) fg: (f64, f64, f64),
    pub(crate) err: (f64, f64, f64),
    pub(crate) audio_bands: [f64; 14],
    pub(crate) audio_peak: f64,
    pub(crate) hora_hour: i32,
    pub(crate) net_rx_kbps: f64,
    pub(crate) net_tx_kbps: f64,
    pub(crate) prev_net_bytes: (u64, u64),
    pub(crate) prev_net_ts: f64,
    pub(crate) cpu_hist: [f64; 24],
    pub(crate) net_hist: [f64; 24],
    pub(crate) tick_seq: u64,
    pub(crate) font_primary: String,
}

impl Default for HudState {
    fn default() -> Self {
        Self {
            mon_w: 1920.0,
            mon_h: 1080.0,
            mon_hz: 60,
            active_ws: 1,
            has_win: false,
            win_x: 0,
            win_y: 0,
            win_w: 0,
            win_h: 0,
            floating: false,
            fullscreen: false,
            win_class: String::new(),
            cpu_pct: 0.0,
            ram_used_g: 0.0,
            ram_total_g: 16.0,
            temp_c: None,
            load_1m: "0.00".to_string(),
            uptime: "0m".to_string(),
            media_text: String::new(),
            accent: (0.655, 0.784, 1.0),
            fg: (0.89, 0.90, 0.93),
            err: (1.0, 0.35, 0.35),
            audio_bands: [0.0; 14],
            audio_peak: 0.0,
            hora_hour: -1,
            net_rx_kbps: 0.0,
            net_tx_kbps: 0.0,
            prev_net_bytes: creative_fx::read_net_totals_bytes(),
            prev_net_ts: creative_fx::unix_secs_f64(),
            cpu_hist: [0.0; 24],
            net_hist: [0.0; 24],
            tick_seq: 0,
            font_primary: load_active_font(),
        }
    }
}

thread_local! {
    static HUD_SLOT: RefCell<Option<(Rc<RefCell<HudState>>, DrawingArea)>> = const { RefCell::new(None) };
    static ACTIVE_HUD_FONT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn load_active_font() -> String {
    let cache = env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(env::var("HOME").unwrap_or_else(|_| "/tmp".to_string())).join(".cache"));
    if let Ok(raw) = fs::read_to_string(cache.join("soberano_active_font.txt")) {
        let f = raw.trim();
        if !f.is_empty() && f.len() <= 64 && f.bytes().all(|b| b.is_ascii_alphanumeric() || b == b' ' || b == b'-') {
            return f.to_string();
        }
    }
    "JetBrainsMono Nerd Font".to_string()
}

pub(crate) fn active_font_or(fallback: &str) -> String {
    ACTIVE_HUD_FONT.with(|cell| {
        let s = cell.borrow();
        if s.is_empty() {
            fallback.to_string()
        } else {
            s.clone()
        }
    })
}

fn hypr_dir() -> Option<PathBuf> {
    let runtime = env::var("XDG_RUNTIME_DIR").ok()?;
    let sig = env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;
    Some(PathBuf::from(runtime).join("hypr").join(sig))
}

fn query_hypr_json(dir: &std::path::Path, cmd: &[u8]) -> Option<Value> {
    let mut stream = UnixStream::connect(dir.join(".socket.sock")).ok()?;
    stream.write_all(cmd).ok()?;
    let mut raw = String::new();
    stream.read_to_string(&mut raw).ok()?;
    serde_json::from_str(&raw).ok()
}

fn parse_hex_rgb(hex: &str) -> Option<(f64, f64, f64)> {
    let s = hex.trim().trim_start_matches('#');
    if s.len() < 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()? as f64 / 255.0;
    let g = u8::from_str_radix(&s[2..4], 16).ok()? as f64 / 255.0;
    let b = u8::from_str_radix(&s[4..6], 16).ok()? as f64 / 255.0;
    Some((r, g, b))
}

type HudPalette = ((f64, f64, f64), (f64, f64, f64), (f64, f64, f64));

fn load_palette() -> HudPalette {
    let mut accent = (0.655, 0.784, 1.0);
    let mut fg = (0.89, 0.90, 0.93);
    let mut err = (1.0, 0.35, 0.35);
    let home = env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let gtk_colors = PathBuf::from(&home).join(".config/gtk-4.0/colors.css");
    if let Ok(txt) = fs::read_to_string(gtk_colors) {
        for line in txt.lines() {
            if let Some(rest) = line.strip_prefix("@define-color accent_color ") {
                if let Some(c) = parse_hex_rgb(rest.trim_end_matches(';')) {
                    accent = c;
                }
            } else if let Some(rest) = line.strip_prefix("@define-color window_fg_color ") {
                if let Some(c) = parse_hex_rgb(rest.trim_end_matches(';')) {
                    fg = c;
                }
            } else if let Some(rest) = line.strip_prefix("@define-color destructive_color ") {
                if let Some(c) = parse_hex_rgb(rest.trim_end_matches(';')) {
                    err = c;
                }
            }
        }
    }
    (accent, fg, err)
}

fn read_cpu_pair() -> (u64, u64) {
    if let Ok(stat) = fs::read_to_string("/proc/stat") {
        if let Some(line) = stat.lines().next() {
            let nums: Vec<u64> = line
                .split_whitespace()
                .skip(1)
                .filter_map(|s| s.parse::<u64>().ok())
                .collect();
            if nums.len() >= 4 {
                let total: u64 = nums.iter().sum();
                let idle = nums[3] + nums.get(4).copied().unwrap_or(0);
                return (total, idle);
            }
        }
    }
    (0, 0)
}

fn read_ram_gib() -> (f64, f64) {
    if let Ok(info) = fs::read_to_string("/proc/meminfo") {
        let mut total_kb = 0.0_f64;
        let mut avail_kb = 0.0_f64;
        for line in info.lines() {
            if let Some(v) = line.strip_prefix("MemTotal:") {
                total_kb = v.split_whitespace().next().and_then(|n| n.parse().ok()).unwrap_or(0.0);
            } else if let Some(v) = line.strip_prefix("MemAvailable:") {
                avail_kb = v.split_whitespace().next().and_then(|n| n.parse().ok()).unwrap_or(0.0);
            }
        }
        let used = (total_kb - avail_kb).max(0.0) / 1_048_576.0;
        let total = (total_kb / 1_048_576.0).max(1.0);
        return (used, total);
    }
    (0.0, 16.0)
}

fn read_temp_c() -> Option<f64> {
    let entries = fs::read_dir("/sys/class/hwmon").ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        let name = fs::read_to_string(p.join("name")).unwrap_or_default();
        if matches!(name.trim(), "k10temp" | "coretemp" | "zenpower" | "cpu_thermal") {
            if let Ok(raw) = fs::read_to_string(p.join("temp1_input")) {
                if let Ok(milli) = raw.trim().parse::<f64>() {
                    return Some(milli / 1000.0);
                }
            }
        }
    }
    None
}

fn read_load_and_uptime() -> (String, String) {
    let load = fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|s| s.split_whitespace().next().map(|v| v.to_string()))
        .unwrap_or_else(|| "0.00".to_string());
    let up = fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
        .map(|secs| {
            let mins = (secs / 60.0) as u64;
            let hrs = mins / 60;
            let rem = mins % 60;
            if hrs > 0 {
                format!("{hrs}h{rem:02}m")
            } else {
                format!("{mins}m")
            }
        })
        .unwrap_or_else(|| "0m".to_string());
    (load, up)
}

fn query_hypr_into(dir: &std::path::Path, st: &mut HudState) {
    let (accent, fg, err) = load_palette();
    st.accent = accent;
    st.fg = fg;
    st.err = err;

    if let Some(Value::Array(arr)) = query_hypr_json(dir, b"j/monitors") {
        let mon = arr
            .iter()
            .find(|m| m["focused"].as_bool() == Some(true))
            .or_else(|| arr.first());
        if let Some(m) = mon {
            let pw = m["width"].as_f64().unwrap_or(1920.0);
            let ph = m["height"].as_f64().unwrap_or(1080.0);
            let scale = m["scale"].as_f64().unwrap_or(1.0).max(0.25);
            let rot = m["transform"].as_i64().unwrap_or(0);
            let (lw, lh) = if rot % 2 == 1 {
                (ph / scale, pw / scale)
            } else {
                (pw / scale, ph / scale)
            };
            st.mon_w = lw;
            st.mon_h = lh;
            st.mon_hz = m["refreshRate"].as_f64().unwrap_or(60.0).round() as i64;
            st.active_ws = m["activeWorkspace"]["id"].as_i64().unwrap_or(1);
        }
    }

    st.has_win = false;
    if let Some(w) = query_hypr_json(dir, b"j/activewindow") {
        if let (Some(at), Some(size)) = (w["at"].as_array(), w["size"].as_array()) {
            if at.len() >= 2 && size.len() >= 2 {
                let sw = size[0].as_i64().unwrap_or(0);
                let sh = size[1].as_i64().unwrap_or(0);
                if sw > 0 && sh > 0 {
                    st.has_win = true;
                    st.win_x = at[0].as_i64().unwrap_or(0);
                    st.win_y = at[1].as_i64().unwrap_or(0);
                    st.win_w = sw;
                    st.win_h = sh;
                    st.floating = w["floating"].as_bool().unwrap_or(false);
                    st.fullscreen = w["fullscreen"].as_i64().unwrap_or(0) != 0;
                    st.win_class = w["class"].as_str().unwrap_or("app").to_string();
                }
            }
        }
    }
}

fn update_sys_metrics(st: &mut HudState, prev_cpu: &mut (u64, u64)) {
    let cur = read_cpu_pair();
    let dt = cur.0.saturating_sub(prev_cpu.0);
    let di = cur.1.saturating_sub(prev_cpu.1);
    if dt > 0 {
        st.cpu_pct = ((dt.saturating_sub(di)) as f64 / dt as f64) * 100.0;
    }
    *prev_cpu = cur;
    let (used, total) = read_ram_gib();
    st.ram_used_g = used;
    st.ram_total_g = total;
    st.temp_c = read_temp_c();
    let (l, u) = read_load_and_uptime();
    st.load_1m = l;
    st.uptime = u;
    st.hora_hour = glib::DateTime::now_local().map(|d| d.hour()).unwrap_or(-1);

    let now_ts = creative_fx::unix_secs_f64();
    let (rx_now, tx_now) = creative_fx::read_net_totals_bytes();
    let dt_s = (now_ts - st.prev_net_ts).max(0.25);
    if st.prev_net_ts > 0.0 && now_ts > st.prev_net_ts {
        let drx = rx_now.saturating_sub(st.prev_net_bytes.0) as f64;
        let dtx = tx_now.saturating_sub(st.prev_net_bytes.1) as f64;
        st.net_rx_kbps = (drx / 1024.0) / dt_s;
        st.net_tx_kbps = (dtx / 1024.0) / dt_s;
    }
    st.prev_net_bytes = (rx_now, tx_now);
    st.prev_net_ts = now_ts;

    st.cpu_hist.rotate_left(1);
    st.cpu_hist[23] = (st.cpu_pct / 100.0).clamp(0.0, 1.0);
    let net_norm = ((st.net_rx_kbps + st.net_tx_kbps).max(0.0).ln_1p() / 8.5).clamp(0.0, 1.0);
    st.net_hist.rotate_left(1);
    st.net_hist[23] = net_norm;
}

fn should_refresh_event(line: &str) -> bool {
    let kind = line.split(">>").next().unwrap_or("");
    matches!(
        kind,
        "activewindow"
            | "activewindowv2"
            | "openwindow"
            | "closewindow"
            | "movewindow"
            | "movewindowv2"
            | "resizewindow"
            | "workspace"
            | "workspacev2"
            | "focusedmon"
            | "focusedmonv2"
            | "fullscreen"
            | "changefloatingmode"
            | "openlayer"
            | "closelayer"
            | "configreloaded"
    )
}

pub(crate) fn kanji_ws(id: i64) -> &'static str {
    match id {
        1 => "一",
        2 => "二",
        3 => "三",
        4 => "四",
        5 => "五",
        6 => "六",
        7 => "七",
        8 => "八",
        9 => "九",
        10 => "十",
        _ => "禅",
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_text_face(
    cr: &cairo::Context,
    x: f64,
    y: f64,
    s: &str,
    r: f64,
    g: f64,
    b: f64,
    a: f64,
    size: f64,
    bold: bool,
    family: &str,
) {
    cr.select_font_face(
        family,
        cairo::FontSlant::Normal,
        if bold { cairo::FontWeight::Bold } else { cairo::FontWeight::Normal },
    );
    cr.set_font_size(size);
    cr.set_source_rgba(r, g, b, a);
    cr.move_to(x, y);
    let _ = cr.show_text(s);
    cr.new_path();
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_text(cr: &cairo::Context, x: f64, y: f64, s: &str, r: f64, g: f64, b: f64, a: f64, size: f64, bold: bool, mono: bool) {
    let fallback = if mono { "JetBrainsMono Nerd Font" } else { "Noto Sans" };
    let family = active_font_or(fallback);
    draw_text_face(cr, x, y, s, r, g, b, a, size, bold, &family);
}

fn draw_hud(mode: HudMode, cr: &cairo::Context, width: i32, height: i32, st: &HudState) {
    ACTIVE_HUD_FONT.with(|cell| {
        let mut s = cell.borrow_mut();
        s.clear();
        s.push_str(&st.font_primary);
    });
    let w = width as f64;
    let h = height as f64;
    let (ar, ag, ab) = st.accent;
    let (fr, fg_c, fb) = st.fg;
    let (er, eg, eb) = st.err;

    if st.fullscreen {
        return;
    }

    match mode {
        HudMode::Cyberpunk => {
            // Slanted Night-City bottom telemetry deck
            let ch = 10.0;
            cr.set_source_rgba(0.03, 0.03, 0.07, 0.78);
            cr.move_to(ch, 1.0);
            cr.line_to(w - ch, 1.0);
            cr.line_to(w - 1.0, h - 1.0);
            cr.line_to(1.0, h - 1.0);
            cr.close_path();
            let _ = cr.fill();

            cr.set_source_rgba(ar, ag, ab, 0.72);
            cr.set_line_width(1.2);
            cr.move_to(ch, 1.0);
            cr.line_to(w - ch, 1.0);
            cr.line_to(w - 1.0, h - 1.0);
            cr.line_to(1.0, h - 1.0);
            cr.close_path();
            let _ = cr.stroke();

            // Left hazard chevrons
            cr.set_source_rgba(ar, ag, ab, 0.85);
            for i in 0..3 {
                let x0 = 16.0 + i as f64 * 7.0;
                cr.move_to(x0, h - 4.0);
                cr.line_to(x0 + 4.0, 4.0);
                cr.line_to(x0 + 7.0, 4.0);
                cr.line_to(x0 + 3.0, h - 4.0);
                cr.close_path();
                let _ = cr.fill();
            }

            let left_tag = format!("NIGHT-CITY // SEC.{:02} · {}HZ", st.active_ws.max(1), st.mon_hz);
            draw_text(cr, 46.0, 14.5, &left_tag, ar, ag, ab, 0.95, 9.5, true, true);

            // Center active target lock tag
            let mid_tag = if st.has_win {
                format!(
                    "[ TARGET: {} · {}×{} · {} ]",
                    st.win_class.to_uppercase(),
                    st.win_w,
                    st.win_h,
                    if st.floating { "FLOAT" } else { "TILED" }
                )
            } else {
                "[ LINK ACTIVE // STANDALONE DESKTOP ]".to_string()
            };
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(9.5);
            if let Ok(ext) = cr.text_extents(&mid_tag) {
                draw_text(cr, (w - ext.width()) * 0.5, 14.5, &mid_tag, fr, fg_c, fb, 0.88, 9.5, true, true);
            }

            // Right segmented phosphor bar gauges (CPU + RAM)
            let draw_seg_bar = |bx: f64, label: &str, pct: f64| {
                draw_text(cr, bx, 14.5, label, fr, fg_c, fb, 0.72, 9.0, true, true);
                let segs = 10;
                let filled = ((pct / 100.0) * segs as f64).round().clamp(0.0, segs as f64) as i32;
                for s in 0..segs {
                    let sx = bx + 32.0 + s as f64 * 6.0;
                    if s < filled {
                        if s >= 8 {
                            cr.set_source_rgba(er, eg, eb, 0.92);
                        } else {
                            cr.set_source_rgba(ar, ag, ab, 0.92);
                        }
                    } else {
                        cr.set_source_rgba(ar, ag, ab, 0.16);
                    }
                    cr.rectangle(sx, 6.0, 4.2, 9.5);
                    let _ = cr.fill();
                }
            };
            let ram_pct = (st.ram_used_g / st.ram_total_g) * 100.0;
            draw_seg_bar(w - 220.0, "CPU", st.cpu_pct);
            draw_seg_bar(w - 110.0, "MEM", ram_pct);
        }
        HudMode::Swiss => {
            // Josef Müller-Brockmann strict top editorial folio header (transparent)
            cr.set_source_rgba(fr, fg_c, fb, 0.42);
            cr.set_line_width(0.8);
            cr.move_to(0.0, h - 1.0);
            cr.line_to(w, h - 1.0);
            let _ = cr.stroke();

            // Vermilion / accent Swiss square index block
            cr.set_source_rgba(ar, ag, ab, 0.95);
            cr.rectangle(4.0, 4.0, 10.0, 10.0);
            let _ = cr.fill();

            let left = format!(
                "FOL. {:02}   —   SOBERANO EDITORIAL GRID   ·   1:1",
                st.active_ws.max(1)
            );
            draw_text(cr, 22.0, 12.5, &left, fr, fg_c, fb, 0.88, 9.2, true, true);

            let right = if st.has_win {
                format!(
                    "{} × {} PX   /   {},{}   /   {}",
                    st.win_w,
                    st.win_h,
                    st.win_x,
                    st.win_y,
                    st.win_class.to_uppercase()
                )
            } else {
                format!("{} × {} PX   /   {} HZ", st.mon_w.round() as i64, st.mon_h.round() as i64, st.mon_hz)
            };
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Normal);
            cr.set_font_size(9.0);
            if let Ok(ext) = cr.text_extents(&right) {
                draw_text(cr, w - ext.width() - 6.0, 12.5, &right, fr, fg_c, fb, 0.72, 9.0, false, true);
            }

            // Center grid mark
            cr.set_source_rgba(ar, ag, ab, 0.65);
            cr.set_line_width(1.0);
            cr.move_to(w * 0.5, 4.0);
            cr.line_to(w * 0.5, h - 1.0);
            let _ = cr.stroke();
        }
        HudMode::Retro => {
            // Amber/Green CRT mainframe tty status strip
            cr.set_source_rgba(0.03, 0.05, 0.03, 0.86);
            cr.rectangle(0.0, 0.0, w, h);
            let _ = cr.fill();

            // Top double ASCII-feel divider
            cr.set_source_rgba(ar, ag, ab, 0.65);
            cr.set_line_width(1.0);
            cr.move_to(0.0, 1.0);
            cr.line_to(w, 1.0);
            let _ = cr.stroke();

            let win_part = if st.has_win {
                format!("PID:{} [{}x{}]", st.win_class, st.win_w, st.win_h)
            } else {
                "IDLE".to_string()
            };
            let left = format!("[tty{:02}]  cachyos@hypr  ::  {}", st.active_ws.max(1), win_part);
            draw_text(cr, 10.0, 13.5, &left, ar, ag, ab, 0.92, 9.5, true, true);

            let right = format!(
                "LOAD {}  |  MEM {:.1}/{:.0}G  |  CPU {:.0}%  |  UP {}",
                st.load_1m, st.ram_used_g, st.ram_total_g, st.cpu_pct, st.uptime
            );
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(9.2);
            if let Ok(ext) = cr.text_extents(&right) {
                draw_text(cr, w - ext.width() - 10.0, 13.5, &right, ar, ag, ab, 0.88, 9.2, true, true);
            }
        }
        HudMode::Crimson => {
            // Split solar eclipse tactical corona rails at bottom corners (center open)
            let wing_w = (w * 0.28).clamp(240.0, 420.0);
            // Left wing
            cr.set_source_rgba(0.07, 0.02, 0.03, 0.84);
            cr.move_to(0.0, h - 1.0);
            cr.line_to(0.0, 1.0);
            cr.line_to(wing_w - 14.0, 1.0);
            cr.line_to(wing_w, h - 1.0);
            cr.close_path();
            let _ = cr.fill();
            cr.set_source_rgba(ar, ag, ab, 0.78);
            cr.set_line_width(1.2);
            cr.move_to(0.0, 1.0);
            cr.line_to(wing_w - 14.0, 1.0);
            cr.line_to(wing_w, h - 1.0);
            let _ = cr.stroke();

            let ltxt = if st.has_win {
                format!("ECLIPSE // S{:02}  ·  {} [{}×{}]", st.active_ws.max(1), st.win_class.to_uppercase(), st.win_w, st.win_h)
            } else {
                format!("SOLAR CORONA // SECTOR {:02}", st.active_ws.max(1))
            };
            draw_text(cr, 12.0, 13.5, &ltxt, fr, fg_c, fb, 0.90, 9.2, true, true);

            // Right wing with thermal arc gauge + CPU/MEM
            cr.set_source_rgba(0.07, 0.02, 0.03, 0.84);
            cr.move_to(w, h - 1.0);
            cr.line_to(w, 1.0);
            cr.line_to(w - wing_w + 14.0, 1.0);
            cr.line_to(w - wing_w, h - 1.0);
            cr.close_path();
            let _ = cr.fill();
            cr.set_source_rgba(ar, ag, ab, 0.78);
            cr.set_line_width(1.2);
            cr.move_to(w, 1.0);
            cr.line_to(w - wing_w + 14.0, 1.0);
            cr.line_to(w - wing_w, h - 1.0);
            let _ = cr.stroke();

            let t_str = st.temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "—".into());
            let rtxt = format!("CPU {:02.0}%  ·  MEM {:.1}G  ·  THERM {}", st.cpu_pct, st.ram_used_g, t_str);
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(9.2);
            if let Ok(ext) = cr.text_extents(&rtxt) {
                draw_text(cr, w - ext.width() - 14.0, 13.5, &rtxt, ar, ag, ab, 0.92, 9.2, true, true);
            }
        }
        HudMode::Stealth => {
            // Ultra-minimal corner spec-ops coordinates & center crosshair (no solid bg)
            cr.set_source_rgba(fr, fg_c, fb, 0.35);
            cr.set_line_width(1.0);
            let mid = w * 0.5;
            cr.move_to(mid - 8.0, h * 0.5);
            cr.line_to(mid + 8.0, h * 0.5);
            cr.move_to(mid, h * 0.5 - 5.0);
            cr.line_to(mid, h * 0.5 + 5.0);
            let _ = cr.stroke();

            let left = format!("[WS:{:02} // {}HZ // 0-BLUR]", st.active_ws.max(1), st.mon_hz);
            draw_text(cr, 8.0, 12.5, &left, fr, fg_c, fb, 0.58, 8.8, true, true);

            let right = if st.has_win {
                format!("[{}x{} @ {},{} // CPU {:02.0}%]", st.win_w, st.win_h, st.win_x, st.win_y, st.cpu_pct)
            } else {
                format!("[MEM {:.1}/{:.0}G // UP {}]", st.ram_used_g, st.ram_total_g, st.uptime)
            };
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(8.8);
            if let Ok(ext) = cr.text_extents(&right) {
                draw_text(cr, w - ext.width() - 8.0, 12.5, &right, fr, fg_c, fb, 0.58, 8.8, true, true);
            }
        }
        HudMode::Zen => {
            // Minimal Washi Shoji footer strip with crimson Hanko seal (always visible below windows)
            cr.set_source_rgba(0.07, 0.07, 0.06, 0.72);
            cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
            let _ = cr.fill();
            cr.set_source_rgba(fr, fg_c, fb, 0.24);
            cr.set_line_width(1.0);
            cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
            let _ = cr.stroke();

            // Delicate horizontal shoji hairline rule
            cr.set_source_rgba(fr, fg_c, fb, 0.14);
            cr.move_to(148.0, h * 0.5);
            cr.line_to(w - 230.0, h * 0.5);
            let _ = cr.stroke();

            // Render CJK glyphs via Noto Sans CJK JP (Cairo toy API has no font fallback)
            draw_text_face(cr, 10.0, 14.0, "禅", fr, fg_c, fb, 0.90, 10.5, true, "Noto Sans CJK JP");
            draw_text(cr, 25.0, 13.5, "//  CHAMBER", fr, fg_c, fb, 0.85, 9.0, true, true);
            draw_text_face(cr, 100.0, 14.0, kanji_ws(st.active_ws), fr, fg_c, fb, 0.95, 10.5, true, "Noto Sans CJK JP");

            // Right miniature adaptive Hanko square seal + telemetry
            let seal_sz = h - 4.0;
            let seal_x = w - seal_sz - 6.0;
            cr.set_source_rgba(ar, ag, ab, 0.94);
            cr.rectangle(seal_x, 2.0, seal_sz, seal_sz);
            let _ = cr.fill();
            let k = kanji_ws(st.active_ws);
            cr.select_font_face("Noto Sans CJK JP", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(10.5);
            let kx = cr.text_extents(k).map(|e| seal_x + (seal_sz - e.width()) * 0.5 - e.x_bearing()).unwrap_or(seal_x + 2.5);
            draw_text_face(cr, kx, 14.0, k, 0.06, 0.06, 0.07, 0.96, 10.5, true, "Noto Sans CJK JP");

            let rtxt = if st.has_win {
                format!("{} {}×{} · {}HZ", st.win_class.to_uppercase(), st.win_w, st.win_h, st.mon_hz)
            } else {
                format!("WABI-SABI · {}HZ · UP {}", st.mon_hz, st.uptime)
            };
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Normal);
            cr.set_font_size(8.8);
            if let Ok(ext) = cr.text_extents(&rtxt) {
                draw_text(cr, seal_x - ext.width() - 10.0, 13.5, &rtxt, fr, fg_c, fb, 0.72, 8.8, false, true);
            }
        }
        HudMode::Aurora => {
            // Luminous bottom soundstage horizon with live PipeWire Goertzel stereo spectrum
            let mix = |a: f64, b: f64, t: f64| (a * (1.0 - t) + b * t).clamp(0.0, 1.0);
            let hi = (mix(ar, fr, 0.45), mix(ag, fg_c, 0.45), mix(ab, fb, 0.45));
            let comp = (mix(ab, fr, 0.25), mix(ar, fg_c, 0.25), mix(ag, fb, 0.25));
            cr.set_source_rgba(ar * 0.06, ag * 0.06, ab * 0.08, 0.72);
            cr.rectangle(0.0, 2.0, w, h - 2.0);
            let _ = cr.fill();

            let bass_glow = (0.35 + st.audio_peak * 0.65).clamp(0.35, 1.0);
            let grad = cairo::LinearGradient::new(0.0, 0.0, w, 0.0);
            grad.add_color_stop_rgba(0.0, ar, ag, ab, 0.10 * bass_glow);
            grad.add_color_stop_rgba(0.28, hi.0, hi.1, hi.2, 0.82 * bass_glow);
            grad.add_color_stop_rgba(0.50, ar, ag, ab, 0.98 * bass_glow);
            grad.add_color_stop_rgba(0.72, comp.0, comp.1, comp.2, 0.82 * bass_glow);
            grad.add_color_stop_rgba(1.0, ar, ag, ab, 0.10 * bass_glow);
            let _ = cr.set_source(&grad);
            cr.set_line_width(1.4 + st.audio_peak * 1.4);
            cr.move_to(0.0, 1.5);
            cr.line_to(w, 1.5);
            let _ = cr.stroke();

            // Live 14-band stereo frequency wings left & right (harmonized with wallpaper accent)
            let active_audio = st.audio_peak >= 0.015;
            for (i, &band_raw) in st.audio_bands.iter().enumerate() {
                let band = if active_audio { band_raw } else { 0.0 };
                let bar_h = if active_audio {
                    (2.5 + band * (h - 6.0)).clamp(2.0, h - 4.0)
                } else {
                    2.2
                };
                let alpha = if active_audio { 0.55 + band * 0.43 } else { 0.28 };
                let t = i as f64 / 13.0;

                // Left wing: accent -> highlight
                let lx = 10.0 + i as f64 * 6.5;
                cr.set_source_rgba(mix(ar, hi.0, t), mix(ag, hi.1, t), mix(ab, hi.2, t), alpha);
                cr.rectangle(lx, h - bar_h - 2.5, 3.5, bar_h);
                let _ = cr.fill();

                // Right wing mirrored: harmonic complement -> accent
                let rx = w - 13.5 - i as f64 * 6.5;
                cr.set_source_rgba(mix(comp.0, ar, t), mix(comp.1, ag, t), mix(comp.2, ab, t), alpha);
                cr.rectangle(rx, h - bar_h - 2.5, 3.5, bar_h);
                let _ = cr.fill();
            }

            let tag = if st.has_win {
                format!(
                    "AURORA SOUNDSTAGE // STAGE {:02} · {} [{}×{}] · PIPEWIRE {}",
                    st.active_ws.max(1),
                    st.win_class.to_uppercase(),
                    st.win_w,
                    st.win_h,
                    if st.audio_peak >= 0.015 { "LIVE" } else { "IDLE" }
                )
            } else {
                format!(
                    "AURORA SOUNDSTAGE // STAGE {:02} · {}HZ · PIPEWIRE {}",
                    st.active_ws.max(1),
                    st.mon_hz,
                    if st.audio_peak >= 0.015 { "LIVE" } else { "IDLE" }
                )
            };
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(9.0);
            if let Ok(ext) = cr.text_extents(&tag) {
                draw_text(cr, (w - ext.width()) * 0.5, h - 7.5, &tag, fr, fg_c, fb, 0.88, 9.0, true, true);
            }
        }
        HudMode::Portal => {
            // 3 detached Portal-Gun C-137 lab capsules along bottom edge (no trapezoid wings)
            let left_w = (w * 0.29).clamp(260.0, 390.0);
            let center_w = 176.0;
            let right_w = (w * 0.24).clamp(230.0, 315.0);
            let r = 8.5;

            let draw_capsule = |x: f64, y: f64, cw: f64, ch: f64, rad: f64| {
                let rad = rad.min(cw * 0.5).min(ch * 0.5);
                cr.new_sub_path();
                cr.arc(x + cw - rad, y + rad, rad, -std::f64::consts::FRAC_PI_2, 0.0);
                cr.arc(x + cw - rad, y + ch - rad, rad, 0.0, std::f64::consts::FRAC_PI_2);
                cr.arc(x + rad, y + ch - rad, rad, std::f64::consts::FRAC_PI_2, std::f64::consts::PI);
                cr.arc(x + rad, y + rad, rad, std::f64::consts::PI, 3.0 * std::f64::consts::FRAC_PI_2);
                cr.close_path();
            };

            let mix = |a: f64, b: f64, t: f64| (a * (1.0 - t) + b * t).clamp(0.0, 1.0);
            let hi = (mix(ar, fr, 0.44), mix(ag, fg_c, 0.44), mix(ab, fb, 0.44));
            let bg_p = (ar * 0.07, ag * 0.07, ab * 0.07);

            // 1. Left capsule: Portal-Gun emitter prongs + Dimension coordinate
            draw_capsule(0.5, 1.5, left_w, h - 3.0, r);
            cr.set_source_rgba(bg_p.0, bg_p.1, bg_p.2, 0.90);
            let _ = cr.fill_preserve();
            cr.set_source_rgba(ar, ag, ab, 0.88);
            cr.set_line_width(1.25);
            let _ = cr.stroke();

            // 3 glowing adaptive emitter prongs on far left
            for (idx, py) in [h * 0.28, h * 0.50, h * 0.72].into_iter().enumerate() {
                if idx == 1 {
                    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.94);
                } else {
                    cr.set_source_rgba(ar, ag, ab, 0.94);
                }
                cr.set_line_width(1.4);
                cr.move_to(6.0, py);
                cr.line_to(if idx == 1 { 15.0 } else { 12.5 }, py);
                let _ = cr.stroke();
            }

            let ltxt = if st.has_win {
                format!(
                    "C-137 // SETOR C{:02} · {} [{}×{}]",
                    st.active_ws.max(1),
                    st.win_class.to_uppercase(),
                    st.win_w,
                    st.win_h
                )
            } else {
                format!("PORTAL GUN // C-137 · C{:02} · {}HZ", st.active_ws.max(1), st.mon_hz)
            };
            draw_text(cr, 20.0, 14.5, &ltxt, hi.0, hi.1, hi.2, 0.95, 9.0, true, true);

            // 2. Center compact capsule: Portal Fluid vial segmented bar
            let cx = (w - center_w) * 0.5;
            draw_capsule(cx, 2.0, center_w, h - 4.0, 8.0);
            cr.set_source_rgba(bg_p.0 * 0.8, bg_p.1 * 0.8, bg_p.2 * 0.8, 0.88);
            let _ = cr.fill_preserve();
            cr.set_source_rgba(hi.0, hi.1, hi.2, 0.75);
            cr.set_line_width(1.1);
            let _ = cr.stroke();

            let fluid_pct = (100.0 - st.cpu_pct * 0.35).clamp(12.0, 100.0);
            draw_text(cr, cx + 10.0, 14.2, "FLUID", hi.0, hi.1, hi.2, 0.94, 8.6, true, true);
            let bars_x = cx + 48.0;
            let bar_n = 8;
            let bar_w = 8.0;
            let bar_gap = 2.2;
            let filled = ((fluid_pct / 100.0) * bar_n as f64).round() as usize;
            for bi in 0..bar_n {
                let bx = bars_x + bi as f64 * (bar_w + bar_gap);
                if bi < filled {
                    cr.set_source_rgba(ar, ag, ab, 0.92);
                } else {
                    cr.set_source_rgba(ar, ag, ab, 0.16);
                }
                cr.rectangle(bx, 6.0, bar_w, h - 12.0);
                let _ = cr.fill();
            }
            draw_text(
                cr,
                cx + center_w - 38.0,
                14.2,
                &format!("{fluid_pct:02.0}%"),
                hi.0,
                hi.1,
                hi.2,
                0.95,
                8.8,
                true,
                true,
            );

            // 3. Right capsule: Plasma & Thermal Reactor telemetry
            let rx = w - right_w - 0.5;
            draw_capsule(rx, 1.5, right_w, h - 3.0, r);
            cr.set_source_rgba(bg_p.0, bg_p.1, bg_p.2, 0.90);
            let _ = cr.fill_preserve();
            cr.set_source_rgba(hi.0, hi.1, hi.2, 0.80);
            cr.set_line_width(1.2);
            let _ = cr.stroke();

            let t_str = st.temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "—".into());
            let rtxt = format!("PLASMA {:.1}G  ·  CORE {}  ·  {}", st.ram_used_g, t_str, st.uptime);
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(9.0);
            if let Ok(ext) = cr.text_extents(&rtxt) {
                draw_text(
                    cr,
                    (rx + (right_w - ext.width()) * 0.5).max(rx + 8.0),
                    14.5,
                    &rtxt,
                    ar,
                    ag,
                    ab,
                    0.96,
                    9.0,
                    true,
                    true,
                );
            }
        }
        HudMode::Baphomet => {
            // 32px Hermetic Altar Spine with Elevated Center Oraculum Medallion (live Matugen adaptive palette)
            let wing_w = (w * 0.27).clamp(245.0, 368.0);
            let dial_w = 344.0_f64.min((w - wing_w * 2.0 - 28.0).max(0.0));
            let ws = st.active_ws.max(1);
            let oracle = hermetic::current_oracle(st.cpu_pct, st.temp_c);
            let mix = |a: f64, b: f64, t: f64| (a * (1.0 - t) + b * t).clamp(0.0, 1.0);
            let hi = (mix(ar, fr, 0.42), mix(ag, fg_c, 0.42), mix(ab, fb, 0.42));
            let (er_c, eg_c, eb_c) = st.err;
            let bg_b = (ar * 0.055, ag * 0.048, ab * 0.055);

            // Continuous thin ley-line along bottom + graduations
            cr.set_source_rgba(ar, ag, ab, 0.56);
            cr.set_line_width(1.1);
            cr.move_to(0.0, h - 1.5);
            cr.line_to(w, h - 1.5);
            let _ = cr.stroke();

            let mut gx = 48.0;
            cr.set_source_rgba(ar, ag, ab, 0.26);
            cr.set_line_width(0.85);
            while gx < w - 24.0 {
                cr.move_to(gx, h - 5.5);
                cr.line_to(gx, h - 1.5);
                gx += 48.0;
            }
            let _ = cr.stroke();

            // Left sharp 90-degree obsidian stele
            cr.set_source_rgba(bg_b.0, bg_b.1, bg_b.2, 0.94);
            cr.rectangle(0.5, 1.5, wing_w, h - 3.0);
            let _ = cr.fill();
            cr.set_source_rgba(ar, ag, ab, 0.88);
            cr.set_line_width(1.15);
            cr.rectangle(0.5, 1.5, wing_w, h - 3.0);
            let _ = cr.stroke();

            cr.set_source_rgba(hi.0, hi.1, hi.2, 0.72);
            cr.set_line_width(1.2);
            cr.move_to(2.0, 4.2);
            cr.line_to(wing_w - 2.0, 4.2);
            let _ = cr.stroke();

            cr.set_source_rgba(hi.0, hi.1, hi.2, 0.95);
            cr.move_to(wing_w + 0.5, h * 0.5 - 4.5);
            cr.line_to(wing_w + 6.0, h * 0.5);
            cr.line_to(wing_w + 0.5, h * 0.5 + 4.5);
            cr.close_path();
            let _ = cr.fill();

            // Inverted pentagram inside adaptive circle
            let sx = 17.0;
            let sy = h * 0.54;
            cr.set_source_rgba(ar, ag, ab, 0.92);
            cr.set_line_width(1.05);
            cr.arc(sx, sy, 6.2, 0.0, std::f64::consts::TAU);
            let _ = cr.stroke();
            let order = [0usize, 2, 4, 1, 3, 0];
            cr.set_source_rgba(hi.0, hi.1, hi.2, 0.96);
            cr.set_line_width(1.05);
            for (idx, &k) in order.iter().enumerate() {
                let a = std::f64::consts::FRAC_PI_2 + (k as f64) * (std::f64::consts::TAU / 5.0);
                let px = sx + 5.2 * a.cos();
                let py = sy + 5.2 * a.sin();
                if idx == 0 {
                    cr.move_to(px, py);
                } else {
                    cr.line_to(px, py);
                }
            }
            let _ = cr.stroke();

            let lsuffix = if st.has_win {
                format!("  ·  {} [{}×{}]", st.win_class.to_uppercase(), st.win_w, st.win_h)
            } else {
                format!("  ·  {}HZ", st.mon_hz)
            };
            hermetic::draw_tabula_cuneiform(
                cr,
                30.0,
                14.5,
                "TABULA ",
                ws,
                &lsuffix,
                hi.0,
                hi.1,
                hi.2,
                0.96,
                8.7,
            );
            let lsub = format!("OPUS: {}  ·  LOAD {}", oracle.opus_stage, st.load_1m);
            draw_text(cr, 30.0, 25.5, &lsub, ar, ag, ab, 0.84, 7.6, true, true);

            // Center Elevated Oraculum Hermeticum plaque (Moon Phase + Chaldean Planetary Hour)
            if dial_w >= 260.0 {
                let dx = (w - dial_w) * 0.5;
                let dy = 1.5;
                let dh = h - 3.0;
                let bev = 6.0;

                cr.new_path();
                cr.move_to(dx + bev, dy);
                cr.line_to(dx + dial_w - bev, dy);
                cr.line_to(dx + dial_w, dy + dh * 0.5);
                cr.line_to(dx + dial_w - bev, dy + dh);
                cr.line_to(dx + bev, dy + dh);
                cr.line_to(dx, dy + dh * 0.5);
                cr.close_path();
                cr.set_source_rgba(bg_b.0, bg_b.1, bg_b.2, 0.95);
                let _ = cr.fill_preserve();
                cr.set_source_rgba(ar, ag, ab, 0.92);
                cr.set_line_width(1.15);
                let _ = cr.stroke();

                cr.set_source_rgba(hi.0, hi.1, hi.2, 0.68);
                cr.set_line_width(1.0);
                cr.move_to(dx + bev + 4.0, dy + 3.0);
                cr.line_to(dx + dial_w - bev - 4.0, dy + 3.0);
                let _ = cr.stroke();

                // Astronomical Moon Phase Vector Disc
                hermetic::draw_moon_disc(cr, dx + 21.0, h * 0.53, 8.2, oracle.moon_phase, (ar, ag, ab), hi);
                draw_text(
                    cr,
                    dx + 35.0,
                    14.2,
                    &format!("LUNA {} {}%", oracle.moon_short, oracle.moon_illum),
                    hi.0,
                    hi.1,
                    hi.2,
                    0.96,
                    8.3,
                    true,
                    true,
                );
                draw_text(
                    cr,
                    dx + 35.0,
                    25.2,
                    oracle.moon_latin,
                    ar,
                    ag,
                    ab,
                    0.82,
                    7.4,
                    true,
                    true,
                );

                // Center diamond separator
                let mid = w * 0.5;
                cr.set_source_rgba(ar, ag, ab, 0.95);
                cr.move_to(mid, h * 0.5 - 5.5);
                cr.line_to(mid + 4.5, h * 0.5);
                cr.line_to(mid, h * 0.5 + 5.5);
                cr.line_to(mid - 4.5, h * 0.5);
                cr.close_path();
                let _ = cr.fill();

                // Chaldean Planetary Hour & Ruling Alchemical Metal (pure vector planet glyph)
                hermetic::draw_planet_symbol(cr, mid + 15.0, 11.2, 4.4, oracle.planet_genitive, hi);
                draw_text(
                    cr,
                    mid + 24.0,
                    14.2,
                    &format!("HORA {}", oracle.planet_genitive),
                    hi.0,
                    hi.1,
                    hi.2,
                    0.96,
                    8.3,
                    true,
                    true,
                );
                draw_text(
                    cr,
                    mid + 12.0,
                    25.2,
                    &format!("METALLUM {}", oracle.planet_metal),
                    ar,
                    ag,
                    ab,
                    0.86,
                    7.4,
                    true,
                    true,
                );
            }

            // Right sharp 90-degree obsidian stele
            let rx = w - wing_w - 0.5;
            cr.set_source_rgba(bg_b.0, bg_b.1, bg_b.2, 0.94);
            cr.rectangle(rx, 1.5, wing_w, h - 3.0);
            let _ = cr.fill();
            cr.set_source_rgba(ar, ag, ab, 0.88);
            cr.set_line_width(1.15);
            cr.rectangle(rx, 1.5, wing_w, h - 3.0);
            let _ = cr.stroke();

            cr.set_source_rgba(hi.0, hi.1, hi.2, 0.72);
            cr.set_line_width(1.2);
            cr.move_to(rx + 2.0, 4.2);
            cr.line_to(w - 2.5, 4.2);
            let _ = cr.stroke();

            cr.set_source_rgba(ar, ag, ab, 0.95);
            cr.move_to(rx, h * 0.5 - 4.5);
            cr.line_to(rx - 6.0, h * 0.5);
            cr.line_to(rx, h * 0.5 + 4.5);
            cr.close_path();
            let _ = cr.fill();

            let t_str = st.temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "—".into());
            let rtxt = format!(
                "SULFUR {:02.0}%  ·  AETHER {:.1}G  ·  IGNIS {}",
                st.cpu_pct, st.ram_used_g, t_str
            );
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(8.7);
            if let Ok(ext) = cr.text_extents(&rtxt) {
                draw_text(cr, w - ext.width() - 12.0, 14.5, &rtxt, hi.0, hi.1, hi.2, 0.96, 8.7, true, true);
            }

            // Three miniature elemental equilibrium slits (Ignis, Aether/RAM, Sulfur/CPU) + Uptime
            let ram_pct = (st.ram_used_g / st.ram_total_g.max(1.0)).clamp(0.0, 1.0);
            let ign_pct = st.temp_c.map(|t| ((t - 30.0) / 60.0).clamp(0.0, 1.0)).unwrap_or(0.25);
            let elems = [
                (ign_pct, (er_c, eg_c, eb_c)),
                (ram_pct, (ar, ag, ab)),
                ((st.cpu_pct / 100.0).clamp(0.0, 1.0), hi),
            ];
            let mut ex = rx + 12.0;
            for (val, (er, eg, eb)) in elems {
                cr.set_source_rgba(ar, ag, ab, 0.18);
                cr.rectangle(ex, 21.5, 38.0, 4.0);
                let _ = cr.fill();
                cr.set_source_rgba(er, eg, eb, 0.92);
                cr.rectangle(ex, 21.5, 38.0 * val, 4.0);
                let _ = cr.fill();
                ex += 44.0;
            }
            let rsub = format!("UP {}", st.uptime);
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(7.6);
            if let Ok(ext) = cr.text_extents(&rsub) {
                draw_text(cr, w - ext.width() - 12.0, 25.5, &rsub, ar, ag, ab, 0.84, 7.6, true, true);
            }
        }
        HudMode::Chronos => {
            // Theme 19 / Preset 22 — Chronos Astrolabe: Top Horology Meridian Crown & Escapement
            let ch = creative_fx::chronos_now(st.cpu_pct);
            let hi = (ar * 0.52 + fr * 0.48, ag * 0.52 + fg_c * 0.48, ab * 0.52 + fb * 0.48);

            // Obsidian observatory lintel with chamfered lower corners
            cr.set_source_rgba(0.03, 0.04, 0.07, 0.82);
            cr.move_to(0.0, 0.0);
            cr.line_to(w, 0.0);
            cr.line_to(w - 14.0, h - 1.5);
            cr.line_to(14.0, h - 1.5);
            cr.close_path();
            let _ = cr.fill();

            // Double engraved astrolabe rule along bottom
            cr.set_source_rgba(ar, ag, ab, 0.72);
            cr.set_line_width(1.1);
            cr.move_to(14.0, h - 1.5);
            cr.line_to(w - 14.0, h - 1.5);
            let _ = cr.stroke();
            cr.set_source_rgba(hi.0, hi.1, hi.2, 0.28);
            cr.set_line_width(0.7);
            cr.move_to(22.0, h - 4.2);
            cr.line_to(w - 22.0, h - 4.2);
            let _ = cr.stroke();

            // Left: Mechanical Balance Wheel & Rotating Gear Escapement
            let gx = 28.0;
            let gy = h * 0.48;
            let gr = 9.0;
            cr.set_source_rgba(ar, ag, ab, 0.88);
            cr.set_line_width(1.1);
            cr.arc(gx, gy, gr, 0.0, std::f64::consts::TAU);
            let _ = cr.stroke();
            for t in 0..8 {
                let ang = ch.gear_angle + t as f64 * (std::f64::consts::TAU / 8.0);
                cr.move_to(gx + ang.cos() * (gr - 1.8), gy + ang.sin() * (gr - 1.8));
                cr.line_to(gx + ang.cos() * (gr + 2.2), gy + ang.sin() * (gr + 2.2));
            }
            let _ = cr.stroke();
            // Oscillating balance cross-spoke
            cr.set_source_rgba(hi.0, hi.1, hi.2, 0.95);
            cr.set_line_width(1.2);
            let ba = ch.balance_angle;
            cr.move_to(gx - ba.cos() * (gr - 2.0), gy - ba.sin() * (gr - 2.0));
            cr.line_to(gx + ba.cos() * (gr - 2.0), gy + ba.sin() * (gr - 2.0));
            let _ = cr.stroke();
            cr.set_source_rgba(ar, ag, ab, 0.95);
            cr.arc(gx, gy, 2.0, 0.0, std::f64::consts::TAU);
            let _ = cr.fill();

            let ltxt = format!("@{:05.1}  ·  UTC {}:{:02}", ch.beats, ch.utc_hm, ch.utc_sec);
            draw_text(cr, 46.0, 18.0, &ltxt, hi.0, hi.1, hi.2, 0.96, 9.4, true, true);

            // Center: Engraved Celestial Meridian Ruler (0°..360° with GMST diamond index)
            let rw = (w * 0.34).clamp(180.0, 420.0);
            let rx0 = (w - rw) * 0.5;
            cr.set_source_rgba(ar, ag, ab, 0.48);
            cr.set_line_width(0.85);
            for i in 0..=36 {
                let tx = rx0 + (i as f64 / 36.0) * rw;
                let major = i % 6 == 0;
                let th = if major { 7.0 } else { 3.5 };
                cr.move_to(tx, 2.5);
                cr.line_to(tx, 2.5 + th);
            }
            let _ = cr.stroke();
            let gmst_x = rx0 + (ch.gmst_deg / 360.0) * rw;
            cr.set_source_rgba(ar, ag, ab, 0.96);
            cr.move_to(gmst_x, 2.0);
            cr.line_to(gmst_x + 4.2, 8.2);
            cr.line_to(gmst_x, 13.0);
            cr.line_to(gmst_x - 4.2, 8.2);
            cr.close_path();
            let _ = cr.fill();
            let mtxt = format!("GMST {:05.1}°", ch.gmst_deg);
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(8.2);
            if let Ok(ext) = cr.text_extents(&mtxt) {
                draw_text(cr, rx0 + (rw - ext.width()) * 0.5, 22.0, &mtxt, fr, fg_c, fb, 0.84, 8.2, true, true);
            }

            // Right: Horological Telemetry & Active Focus
            let focus = if st.has_win {
                st.win_class.to_uppercase()
            } else {
                format!("ORBIT {:02}", st.active_ws.max(1))
            };
            let rtxt = format!("{}  ·  CPU {:02.0}%  ·  MEM {:.1}G", focus, st.cpu_pct, st.ram_used_g);
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(9.0);
            if let Ok(ext) = cr.text_extents(&rtxt) {
                draw_text(cr, w - ext.width() - 22.0, 18.0, &rtxt, fr, fg_c, fb, 0.90, 9.0, true, true);
            }
        }
        HudMode::Sonar => {
            // Theme 20 / Preset 23 — Radar Sonar: Bottom Abyssal Scope & Dual Oscilloscope
            let now = creative_fx::unix_secs_f64();
            let sweep_deg = creative_fx::sonar_sweep_deg(now);
            let sweep_rad = sweep_deg.to_radians();
            let hi = (ar * 0.58 + fr * 0.42, ag * 0.58 + fg_c * 0.42, ab * 0.58 + fb * 0.42);

            // Dark abyssal submarine hull strip with chamfered upper corners
            cr.set_source_rgba(0.02, 0.05, 0.07, 0.84);
            cr.move_to(12.0, 1.0);
            cr.line_to(w - 12.0, 1.0);
            cr.line_to(w, h);
            cr.line_to(0.0, h);
            cr.close_path();
            let _ = cr.fill();

            cr.set_source_rgba(ar, ag, ab, 0.68);
            cr.set_line_width(1.1);
            cr.move_to(12.0, 1.0);
            cr.line_to(w - 12.0, 1.0);
            let _ = cr.stroke();

            // Left: Miniature Live Sweeping PPI Radar Disc
            let cx = 26.0;
            let cy = h * 0.52;
            let rr = 10.5;
            cr.set_source_rgba(ar, ag, ab, 0.16);
            cr.arc(cx, cy, rr, 0.0, std::f64::consts::TAU);
            let _ = cr.fill();
            cr.set_source_rgba(ar, ag, ab, 0.72);
            cr.set_line_width(0.9);
            cr.arc(cx, cy, rr, 0.0, std::f64::consts::TAU);
            let _ = cr.stroke();
            cr.set_source_rgba(ar, ag, ab, 0.32);
            cr.arc(cx, cy, rr * 0.52, 0.0, std::f64::consts::TAU);
            let _ = cr.stroke();
            // Trailing sonar wedge
            cr.set_source_rgba(ar, ag, ab, 0.34);
            cr.move_to(cx, cy);
            cr.arc(cx, cy, rr, sweep_rad - 0.65, sweep_rad);
            cr.close_path();
            let _ = cr.fill();
            cr.set_source_rgba(hi.0, hi.1, hi.2, 0.96);
            cr.set_line_width(1.2);
            cr.move_to(cx, cy);
            cr.line_to(cx + sweep_rad.cos() * rr, cy + sweep_rad.sin() * rr);
            let _ = cr.stroke();

            let ltxt = format!("BRG {:03.0}°  ·  SEC {:02}", sweep_deg, st.active_ws.max(1));
            draw_text(cr, 44.0, 17.5, &ltxt, hi.0, hi.1, hi.2, 0.94, 9.0, true, true);

            // Center: Dual Scrolling Oscilloscope (CPU in accent, Net in highlight)
            let ow = (w * 0.36).clamp(180.0, 460.0);
            let ox0 = (w - ow) * 0.5;
            let oy_base = h - 4.0;
            let oh = h - 8.0;
            cr.set_source_rgba(ar, ag, ab, 0.14);
            cr.rectangle(ox0, 4.0, ow, oh);
            let _ = cr.fill();
            // Rangefinder center hairline
            cr.set_source_rgba(ar, ag, ab, 0.26);
            cr.set_line_width(0.6);
            cr.move_to(ox0, 4.0 + oh * 0.5);
            cr.line_to(ox0 + ow, 4.0 + oh * 0.5);
            let _ = cr.stroke();
            // CPU trace
            cr.set_source_rgba(ar, ag, ab, 0.94);
            cr.set_line_width(1.4);
            for (i, &val) in st.cpu_hist.iter().enumerate() {
                let px = ox0 + (i as f64 / 23.0) * ow;
                let py = oy_base - val.clamp(0.03, 1.0) * (oh - 2.0);
                if i == 0 { cr.move_to(px, py); } else { cr.line_to(px, py); }
            }
            let _ = cr.stroke();
            // Net trace
            cr.set_source_rgba(hi.0, hi.1, hi.2, 0.78);
            cr.set_line_width(1.1);
            for (i, &val) in st.net_hist.iter().enumerate() {
                let px = ox0 + (i as f64 / 23.0) * ow;
                let py = oy_base - val.clamp(0.02, 1.0) * (oh - 3.0);
                if i == 0 { cr.move_to(px, py); } else { cr.line_to(px, py); }
            }
            let _ = cr.stroke();

            // Right: Live Network Rate & Thermal Depth
            let rx_s = creative_fx::format_rate_compact(st.net_rx_kbps);
            let tx_s = creative_fx::format_rate_compact(st.net_tx_kbps);
            let t_s = st.temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "—".into());
            let rtxt = format!("↓{} ↑{}  ·  CPU {:02.0}%  ·  {}", rx_s, tx_s, st.cpu_pct, t_s);
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(8.8);
            if let Ok(ext) = cr.text_extents(&rtxt) {
                draw_text(cr, w - ext.width() - 18.0, 17.5, &rtxt, fr, fg_c, fb, 0.90, 8.8, true, true);
            }
        }
        HudMode::Origami => {
            // Theme 21 / Preset 24 — Origami Paper: Right-Edge Vertical Folded-Facet Ribbon
            let (rw, rh) = if st.has_win { (st.win_w, st.win_h) } else { (st.mon_w.round() as i64, st.mon_h.round() as i64) };
            let og = creative_fx::origami_from_size(rw, rh, st.cpu_pct);
            let hi = (ar * 0.45 + fr * 0.55, ag * 0.45 + fg_c * 0.55, ab * 0.45 + fb * 0.55);

            // Base folded paper vertical ribbon
            cr.set_source_rgba(0.05, 0.05, 0.06, 0.84);
            cr.rectangle(0.0, 0.0, w, h);
            let _ = cr.fill();

            // Alternating sculpted diagonal origami crease triangles along the ribbon
            let step = 44.0;
            let mut y = 0.0;
            let mut flip = false;
            while y < h {
                cr.set_source_rgba(ar, ag, ab, if flip { 0.13 } else { 0.06 });
                if flip {
                    cr.move_to(0.0, y);
                    cr.line_to(w, y + step * 0.5);
                    cr.line_to(0.0, y + step);
                } else {
                    cr.move_to(w, y);
                    cr.line_to(0.0, y + step * 0.5);
                    cr.line_to(w, y + step);
                }
                cr.close_path();
                let _ = cr.fill();
                flip = !flip;
                y += step;
            }

            // Sharp left crease border
            cr.set_source_rgba(ar, ag, ab, 0.78);
            cr.set_line_width(1.3);
            cr.move_to(0.7, 0.0);
            cr.line_to(0.7, h);
            let _ = cr.stroke();

            // Top: Active Window Miniature Wireframe Aspect Box
            let box_w = (w - 8.0).max(12.0);
            let box_h = 26.0;
            let bx = 4.0;
            let by = 14.0;
            cr.set_source_rgba(fr, fg_c, fb, 0.18);
            cr.set_line_width(0.9);
            cr.rectangle(bx, by, box_w, box_h);
            let _ = cr.stroke();
            let scale = (box_w / rw.max(1) as f64).min(box_h / rh.max(1) as f64) * 0.85;
            let fw = (rw as f64 * scale).max(4.0);
            let fh = (rh as f64 * scale).max(4.0);
            let fx = bx + (box_w - fw) * 0.5;
            let fy = by + (box_h - fh) * 0.5;
            cr.set_source_rgba(ar, ag, ab, 0.35);
            cr.rectangle(fx, fy, fw, fh);
            let _ = cr.fill();
            cr.set_source_rgba(hi.0, hi.1, hi.2, 0.92);
            cr.rectangle(fx, fy, fw, fh);
            let _ = cr.stroke();
            // Diagonal fold crease inside active window wireframe
            cr.set_source_rgba(ar, ag, ab, 0.85);
            cr.move_to(fx, fy);
            cr.line_to(fx + fw, fy + fh);
            let _ = cr.stroke();

            // Center: Vertical Origami Diamond Sector Rail (1..9)
            let mid_y = h * 0.5;
            let pitch = 18.0;
            for i in 1..=9 {
                let dy = mid_y + (i as f64 - 5.0) * pitch;
                let active = st.active_ws == i;
                let r = if active { 6.2 } else { 3.4 };
                if active {
                    cr.set_source_rgba(ar, ag, ab, 0.95);
                } else {
                    cr.set_source_rgba(fr, fg_c, fb, 0.28);
                }
                cr.move_to(w * 0.5, dy - r);
                cr.line_to(w * 0.5 + r, dy);
                cr.line_to(w * 0.5, dy + r);
                cr.line_to(w * 0.5 - r, dy);
                cr.close_path();
                if active { let _ = cr.fill(); } else { let _ = cr.stroke(); }
            }

            // Bottom: Vertical Rotated Golden Ratio Label + Twin Vertical Bars (CPU / MEM)
            let _ = cr.save();
            cr.translate(w * 0.5 + 3.0, h - 94.0);
            cr.rotate(-std::f64::consts::FRAC_PI_2);
            let lbl = format!("{}:{} φ{}%", og.num, og.den, og.phi_pct);
            draw_text(cr, 0.0, 0.0, &lbl, hi.0, hi.1, hi.2, 0.90, 8.2, true, true);
            let _ = cr.restore();

            let bar_h = 64.0;
            let bar_y = h - 78.0;
            let cpu_f = (st.cpu_pct / 100.0).clamp(0.0, 1.0);
            let ram_f = (st.ram_used_g / st.ram_total_g.max(1.0)).clamp(0.0, 1.0);
            for (idx, frac) in [cpu_f, ram_f].iter().enumerate() {
                let gx = 6.0 + idx as f64 * 9.0;
                cr.set_source_rgba(fr, fg_c, fb, 0.14);
                cr.rectangle(gx, bar_y, 5.0, bar_h);
                let _ = cr.fill();
                let fh_bar = (bar_h * frac).max(2.0);
                cr.set_source_rgba(ar, ag, ab, if idx == 0 { 0.94 } else { 0.62 });
                cr.rectangle(gx, bar_y + (bar_h - fh_bar), 5.0, fh_bar);
                let _ = cr.fill();
            }
        }
        HudMode::Tape => {
            // Theme 22 / Preset 25 — Synthwave Tape: Top Analog Hi-Fi Dual VU & Spinning Reel Deck
            let now = creative_fx::unix_secs_f64();
            let lv = creative_fx::tape_from_bands(&st.audio_bands, st.audio_peak, now);
            let hi = (ar * 0.55 + fr * 0.45, ag * 0.55 + fg_c * 0.45, ab * 0.55 + fb * 0.45);

            // Brushed anodized aluminum faceplate
            cr.set_source_rgba(0.04, 0.03, 0.06, 0.88);
            cr.rectangle(0.0, 0.0, w, h);
            let _ = cr.fill();
            cr.set_source_rgba(ar, ag, ab, 0.72);
            cr.set_line_width(1.2);
            cr.move_to(0.0, h - 1.0);
            cr.line_to(w, h - 1.0);
            let _ = cr.stroke();

            // Helper: draw spinning 3-spoke reel-to-reel spool
            let draw_reel = |cx: f64, cy: f64, r: f64, ang: f64| {
                cr.set_source_rgba(ar, ag, ab, 0.22);
                cr.arc(cx, cy, r, 0.0, std::f64::consts::TAU);
                let _ = cr.fill();
                cr.set_source_rgba(ar, ag, ab, 0.85);
                cr.set_line_width(1.1);
                cr.arc(cx, cy, r, 0.0, std::f64::consts::TAU);
                let _ = cr.stroke();
                cr.set_source_rgba(hi.0, hi.1, hi.2, 0.90);
                for k in 0..3 {
                    let a = ang + k as f64 * (std::f64::consts::TAU / 3.0);
                    cr.move_to(cx + a.cos() * 2.5, cy + a.sin() * 2.5);
                    cr.line_to(cx + a.cos() * (r - 1.5), cy + a.sin() * (r - 1.5));
                }
                let _ = cr.stroke();
                cr.set_source_rgba(fr, fg_c, fb, 0.90);
                cr.arc(cx, cy, 2.2, 0.0, std::f64::consts::TAU);
                let _ = cr.fill();
            };

            let reel_r = 10.5;
            draw_reel(24.0, h * 0.5, reel_r, lv.reel_angle);
            draw_reel(w - 24.0, h * 0.5, reel_r, lv.reel_angle + 0.7);

            // Magnetic tape ribbon connecting reels
            cr.set_source_rgba(ar, ag, ab, 0.24);
            cr.set_line_width(0.8);
            cr.move_to(35.0, h - 4.0);
            cr.line_to(w - 35.0, h - 4.0);
            let _ = cr.stroke();

            // Dual Analog VU Meter Bays flanking center transport
            let draw_vu_bay = |bx: f64, bw: f64, label: &str, level: f64, db: f64| {
                cr.set_source_rgba(ar, ag, ab, 0.10);
                cr.rectangle(bx, 3.0, bw, h - 7.0);
                let _ = cr.fill();
                cr.set_source_rgba(ar, ag, ab, 0.42);
                cr.set_line_width(0.8);
                cr.rectangle(bx, 3.0, bw, h - 7.0);
                let _ = cr.stroke();

                draw_text(cr, bx + 5.0, 14.0, label, hi.0, hi.1, hi.2, 0.85, 7.8, true, true);
                let db_s = format!("{:+.0}dB", db);
                draw_text(cr, bx + 5.0, 22.5, &db_s, fr, fg_c, fb, 0.70, 7.2, false, true);

                // Segmented LED VU ladder + swinging needle arc
                let seg_x0 = bx + 42.0;
                let seg_w = (bw - 48.0).max(40.0);
                let segs = 16;
                let lit = (level.clamp(0.0, 1.0) * segs as f64).round() as usize;
                let sw = (seg_w - (segs - 1) as f64 * 1.8) / segs as f64;
                for s in 0..segs {
                    let sx = seg_x0 + s as f64 * (sw + 1.8);
                    if s < lit {
                        if s >= 13 {
                            cr.set_source_rgba(er, eg, eb, 0.96);
                        } else if s >= 10 {
                            cr.set_source_rgba(hi.0, hi.1, hi.2, 0.94);
                        } else {
                            cr.set_source_rgba(ar, ag, ab, 0.92);
                        }
                    } else {
                        cr.set_source_rgba(fr, fg_c, fb, 0.12);
                    }
                    cr.rectangle(sx, 8.0, sw, h - 17.0);
                    let _ = cr.fill();
                }
            };

            let vu_w = ((w - 300.0) * 0.42).clamp(130.0, 280.0);
            let mid = w * 0.5;
            draw_vu_bay(mid - 88.0 - vu_w, vu_w, "VU-L", lv.vu_left, lv.db_left);
            draw_vu_bay(mid + 88.0, vu_w, "VU-R", lv.vu_right, lv.db_right);

            // Center Transport Pill
            let mode_s = if st.audio_peak > 0.015 { "▶ PLAY" } else { "▪ DECK" };
            let ctxt = format!("{}  ·  TRK A{:02}", mode_s, st.active_ws.max(1));
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(8.8);
            if let Ok(ext) = cr.text_extents(&ctxt) {
                draw_text(cr, mid - ext.width() * 0.5, 17.5, &ctxt, hi.0, hi.1, hi.2, 0.96, 8.8, true, true);
            }
        }
        HudMode::Biolum => {
            // Theme 23 / Preset 26 — Biolum Reef: Borderless Organic Jellyfish Filaments & Cellular Nodes
            let now = creative_fx::unix_secs_f64();
            let ram_f = (st.ram_used_g / st.ram_total_g.max(1.0)).clamp(0.0, 1.0);
            let bio = creative_fx::biolum_state(st.cpu_pct, ram_f, st.temp_c, now);
            let hi = (ar * 0.48 + fr * 0.52, ag * 0.48 + fg_c * 0.52, ab * 0.48 + fb * 0.52);

            // Soft abyssal floor veil (completely borderless — zero hard box)
            let veil = cairo::LinearGradient::new(0.0, 0.0, 0.0, h);
            veil.add_color_stop_rgba(0.0, 0.0, 0.0, 0.0, 0.0);
            veil.add_color_stop_rgba(1.0, 0.01, 0.02, 0.05, 0.62);
            let _ = cr.set_source(&veil);
            cr.rectangle(0.0, 0.0, w, h);
            let _ = cr.fill();

            // 3 interwoven bioluminescent jellyfish/coral filaments confined cleanly to central open span
            let fx0 = 190.0_f64.min(w * 0.20);
            let fx1 = (w - 220.0).max(w * 0.80);
            let fspan = (fx1 - fx0).max(160.0);
            let layers = [
                (1.6, 5.4, 0.0, 2.6, 0.28, (ar, ag, ab)),
                (2.3, 4.2, 1.4, 1.4, 0.76, (ar, ag, ab)),
                (3.1, 3.0, 2.7, 1.0, 0.86, hi),
            ];
            let steps = 96;
            for (harm, amp, ph_off, lw, alpha, (lr, lg, lb)) in layers {
                cr.set_source_rgba(lr, lg, lb, alpha);
                cr.set_line_width(lw);
                for i in 0..=steps {
                    let xn = i as f64 / steps as f64;
                    let env = (xn * std::f64::consts::PI).sin().powf(0.65);
                    let px = fx0 + xn * fspan;
                    let py = h * 0.56 + creative_fx::filament_wave(xn, bio.phase + ph_off, harm, amp) * env;
                    if i == 0 { cr.move_to(px, py); } else { cr.line_to(px, py); }
                }
                let _ = cr.stroke();
            }

            // 9 pulsing bioluminescent cellular sector nodes along center reef
            let n_span = (fspan * 0.52).clamp(180.0, 420.0);
            let nx0 = (w - n_span) * 0.5;
            for i in 1..=9 {
                let xn = (i - 1) as f64 / 8.0;
                let nx = nx0 + xn * n_span;
                let fxn = ((nx - fx0) / fspan).clamp(0.0, 1.0);
                let env = (fxn * std::f64::consts::PI).sin().powf(0.65);
                let ny = h * 0.56 + creative_fx::filament_wave(fxn, bio.phase + 1.4, 2.3, 4.2) * env;
                let active = st.active_ws == i;
                let pulse = 0.5 + 0.5 * (bio.phase + i as f64 * 0.7).sin();
                let halo_r = if active { 8.5 + pulse * 2.5 } else { 4.2 + pulse * 1.2 };
                cr.set_source_rgba(ar, ag, ab, if active { 0.34 } else { 0.16 });
                cr.arc(nx, ny, halo_r, 0.0, std::f64::consts::TAU);
                let _ = cr.fill();
                cr.set_source_rgba(hi.0, hi.1, hi.2, if active { 0.98 } else { 0.58 });
                cr.arc(nx, ny, if active { 3.2 } else { 1.8 }, 0.0, std::f64::consts::TAU);
                let _ = cr.fill();
            }

            // Translucent organic membrane pill capsules for left & right telemetry labels
            let ltxt = format!("{}  ·  {}m", bio.zone, bio.depth_m);
            cr.set_source_rgba(0.02, 0.05, 0.10, 0.72);
            cr.rectangle(12.0, 5.0, 158.0, h - 9.0);
            let _ = cr.fill();
            cr.set_source_rgba(ar, ag, ab, 0.42);
            cr.set_line_width(0.9);
            cr.rectangle(12.0, 5.0, 158.0, h - 9.0);
            let _ = cr.stroke();
            draw_text(cr, 22.0, 18.0, &ltxt, hi.0, hi.1, hi.2, 0.94, 8.8, true, true);

            let t_s = st.temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "—".into());
            let rtxt = format!("{} bpm  ·  {}  ·  CPU {:02.0}%", bio.bpm, t_s, st.cpu_pct);
            cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(8.8);
            if let Ok(ext) = cr.text_extents(&rtxt) {
                let rw = ext.width() + 20.0;
                let rx = w - rw - 12.0;
                cr.set_source_rgba(0.02, 0.05, 0.10, 0.72);
                cr.rectangle(rx, 5.0, rw, h - 9.0);
                let _ = cr.fill();
                cr.set_source_rgba(ar, ag, ab, 0.42);
                cr.set_line_width(0.9);
                cr.rectangle(rx, 5.0, rw, h - 9.0);
                let _ = cr.stroke();
                draw_text(cr, rx + 10.0, 18.0, &rtxt, fr, fg_c, fb, 0.92, 8.8, true, true);
            }
        }
        HudMode::Viewfinder => store_huds::draw_viewfinder(cr, w, h, st),
        HudMode::TelemetryTower => store_huds::draw_telemetry_tower(cr, w, h, st),
        HudMode::LFrameRail => store_huds::draw_lframe_rail(cr, w, h, st),
        HudMode::BezelPill => store_huds::draw_bezel_pill(cr, w, h, st),
        HudMode::EditorialTicker => store_huds::draw_editorial_ticker(cr, w, h, st),
    }
}

fn spawn_aurora_audio_monitor() {
    const N: usize = 512;
    const RATE: f64 = 16_000.0;
    const FREQS: [f64; 14] = [
        65.0, 95.0, 140.0, 200.0, 285.0, 410.0, 585.0,
        835.0, 1190.0, 1700.0, 2420.0, 3450.0, 4900.0, 6800.0,
    ];

    let coeffs: [f64; 14] = std::array::from_fn(|i| {
        let k = (N as f64 * FREQS[i] / RATE).round().max(1.0);
        let omega = 2.0 * std::f64::consts::PI * k / N as f64;
        2.0 * omega.cos()
    });
    let hann: Vec<f64> = (0..N)
        .map(|n| 0.5 * (1.0 - (2.0 * std::f64::consts::PI * n as f64 / (N - 1) as f64).cos()))
        .collect();

    std::thread::spawn(move || {
        let mut smooth = [0.0_f64; 14];
        let mut sent_idle = true;

        loop {
            let sink = Command::new("pactl")
                .args(["get-default-sink"])
                .stderr(Stdio::null())
                .output()
                .ok()
                .and_then(|o| {
                    let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
                    if s.is_empty() { None } else { Some(format!("{s}.monitor")) }
                });

            let mut cmd = Command::new("parecord");
            cmd.args([
                "--raw",
                "--rate=16000",
                "--channels=1",
                "--format=s16le",
                "--latency-msec=25",
            ]);
            if let Some(ref dev) = sink {
                cmd.args(["-d", dev]);
            }
            cmd.stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null());

            let Ok(mut child) = cmd.spawn() else {
                std::thread::sleep(std::time::Duration::from_secs(2));
                continue;
            };

            if let Some(mut stdout) = child.stdout.take() {
                let mut raw = [0_u8; N * 2];
                let mut samples = [0.0_f64; N];

                loop {
                    if stdout.read_exact(&mut raw).is_err() {
                        break;
                    }

                    let mut mean = 0.0_f64;
                    let mut sum_sq = 0.0_f64;
                    for (idx, chunk) in raw.as_chunks::<2>().0.iter().enumerate() {
                        let s = i16::from_le_bytes([chunk[0], chunk[1]]) as f64 / 32768.0;
                        samples[idx] = s;
                        mean += s;
                        sum_sq += s * s;
                    }
                    mean /= N as f64;
                    let rms = (sum_sq / N as f64 - mean * mean).max(0.0).sqrt();

                    let mut peak = 0.0_f64;
                    if rms < 0.0012 {
                        for b in &mut smooth {
                            *b *= 0.72;
                            if *b < 0.004 {
                                *b = 0.0;
                            }
                            if *b > peak {
                                peak = *b;
                            }
                        }
                    } else {
                        for (idx, s) in samples.iter_mut().enumerate() {
                            *s = (*s - mean) * hann[idx];
                        }
                        for i in 0..14 {
                            let c = coeffs[i];
                            let mut q1 = 0.0_f64;
                            let mut q2 = 0.0_f64;
                            for &x in &samples {
                                let q0 = c * q1 - q2 + x;
                                q2 = q1;
                                q1 = q0;
                            }
                            let power = (q1 * q1 + q2 * q2 - q1 * q2 * c).max(0.0);
                            let mag = power.sqrt() / (N as f64 * 0.25);
                            let tilt = if i < 2 { 0.85 } else { 1.0 + i as f64 * 0.06 };
                            let norm = (mag.sqrt() * 1.45 * tilt).clamp(0.0, 1.0);
                            let alpha = if norm > smooth[i] { 0.62 } else { 0.22 };
                            smooth[i] += (norm - smooth[i]) * alpha;
                            if smooth[i] > peak {
                                peak = smooth[i];
                            }
                        }
                    }

                    if peak < 0.008 && sent_idle {
                        continue;
                    }
                    sent_idle = peak < 0.008;

                    let bands_copy = smooth;
                    glib::MainContext::default().invoke(move || {
                        HUD_SLOT.with(|slot| {
                            if let Some((st_ui, da_ui)) = slot.borrow().as_ref() {
                                let mut cur = st_ui.borrow_mut();
                                if cur.fullscreen {
                                    return;
                                }
                                cur.audio_bands = bands_copy;
                                cur.audio_peak = peak;
                                da_ui.queue_draw();
                            }
                        });
                    });
                }
            }

            let _ = child.kill();
            let _ = child.wait();
            std::thread::sleep(std::time::Duration::from_millis(800));
        }
    });
}

fn build_ui(app: &Application, mode: HudMode) {
    let window = Window::builder()
        .application(app)
        .title(format!("Soberano HUD ({})", mode.slug()))
        .build();

    window.init_layer_shell();
    window.set_keyboard_mode(KeyboardMode::None);
    window.set_namespace(Some("soberano-theme-hud"));

    let area = DrawingArea::new();

    match mode {
        HudMode::Cyberpunk => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Bottom, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Bottom, 6);
            window.set_margin(Edge::Left, 12);
            window.set_margin(Edge::Right, 12);
            window.auto_exclusive_zone_enable();
            area.set_content_height(22);
            area.set_hexpand(true);
        }
        HudMode::Swiss => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Top, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Top, 10);
            window.set_margin(Edge::Left, 14);
            window.set_margin(Edge::Right, 14);
            window.auto_exclusive_zone_enable();
            area.set_content_height(19);
            area.set_hexpand(true);
        }
        HudMode::Portal => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Bottom, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Bottom, 6);
            window.set_margin(Edge::Left, 12);
            window.set_margin(Edge::Right, 12);
            window.auto_exclusive_zone_enable();
            area.set_content_height(22);
            area.set_hexpand(true);
        }
        HudMode::Retro | HudMode::Crimson => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Bottom, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Bottom, 6);
            window.set_margin(Edge::Left, 10);
            window.set_margin(Edge::Right, 10);
            window.auto_exclusive_zone_enable();
            area.set_content_height(20);
            area.set_hexpand(true);
        }
        HudMode::Baphomet => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Bottom, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Bottom, 5);
            window.set_margin(Edge::Left, 10);
            window.set_margin(Edge::Right, 10);
            window.auto_exclusive_zone_enable();
            area.set_content_height(32);
            area.set_hexpand(true);
        }
        HudMode::Stealth => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Bottom, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Bottom, 4);
            window.set_margin(Edge::Left, 8);
            window.set_margin(Edge::Right, 8);
            window.auto_exclusive_zone_enable();
            area.set_content_height(18);
            area.set_hexpand(true);
        }
        HudMode::Zen => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Bottom, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Bottom, 6);
            window.set_margin(Edge::Left, 12);
            window.set_margin(Edge::Right, 14);
            window.auto_exclusive_zone_enable();
            area.set_content_height(20);
            area.set_hexpand(true);
        }
        HudMode::Aurora => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Bottom, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Bottom, 5);
            window.set_margin(Edge::Left, 24);
            window.set_margin(Edge::Right, 24);
            window.auto_exclusive_zone_enable();
            area.set_content_height(24);
            area.set_hexpand(true);
        }
        HudMode::Chronos => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Top, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Top, 4);
            window.set_margin(Edge::Left, 18);
            window.set_margin(Edge::Right, 18);
            window.auto_exclusive_zone_enable();
            area.set_content_height(30);
            area.set_hexpand(true);
        }
        HudMode::Sonar => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Bottom, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Bottom, 4);
            window.set_margin(Edge::Left, 12);
            window.set_margin(Edge::Right, 12);
            window.auto_exclusive_zone_enable();
            area.set_content_height(26);
            area.set_hexpand(true);
        }
        HudMode::Origami => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Right, true);
            window.set_anchor(Edge::Top, true);
            window.set_anchor(Edge::Bottom, true);
            window.set_margin(Edge::Right, 4);
            window.set_margin(Edge::Top, 12);
            window.set_margin(Edge::Bottom, 12);
            window.auto_exclusive_zone_enable();
            area.set_content_width(28);
            area.set_vexpand(true);
        }
        HudMode::Tape => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Top, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Top, 4);
            window.set_margin(Edge::Left, 14);
            window.set_margin(Edge::Right, 14);
            window.auto_exclusive_zone_enable();
            area.set_content_height(28);
            area.set_hexpand(true);
        }
        HudMode::Biolum => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Bottom, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Bottom, 2);
            window.set_margin(Edge::Left, 16);
            window.set_margin(Edge::Right, 16);
            window.auto_exclusive_zone_enable();
            area.set_content_height(28);
            area.set_hexpand(true);
        }
        HudMode::Viewfinder => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Bottom, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Bottom, 8);
            window.set_margin(Edge::Left, 0);
            window.set_margin(Edge::Right, 0);
            window.set_exclusive_zone(0);
            area.set_content_height(66);
            area.set_hexpand(true);
        }
        HudMode::TelemetryTower => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Right, true);
            window.set_anchor(Edge::Top, true);
            window.set_anchor(Edge::Bottom, true);
            window.set_margin(Edge::Right, 6);
            window.set_margin(Edge::Top, 10);
            window.set_margin(Edge::Bottom, 10);
            window.auto_exclusive_zone_enable();
            area.set_content_width(64);
            area.set_vexpand(true);
        }
        HudMode::LFrameRail => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Top, true);
            window.set_anchor(Edge::Bottom, true);
            window.set_margin(Edge::Left, 0);
            window.set_margin(Edge::Top, 0);
            window.set_margin(Edge::Bottom, 0);
            window.auto_exclusive_zone_enable();
            area.set_content_width(50);
            area.set_vexpand(true);
        }
        HudMode::BezelPill => {
            // Anchored ONLY to Right edge -> compositor vertically centers the floating capsule;
            // all 4 screen corners remain completely bare.
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Right, 12);
            window.set_exclusive_zone(0);
            area.set_content_width(56);
            area.set_content_height(352);
        }
        HudMode::EditorialTicker => {
            window.set_layer(Layer::Top);
            window.set_anchor(Edge::Bottom, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Bottom, 0);
            window.set_margin(Edge::Left, 0);
            window.set_margin(Edge::Right, 0);
            window.auto_exclusive_zone_enable();
            area.set_content_height(38);
            area.set_hexpand(true);
        }
    }

    let provider = CssProvider::new();
    provider.load_from_string("window { background-color: transparent; }");
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    window.connect_realize(|w| {
        if let Some(surf) = w.surface() {
            let empty = cairo::Region::create();
            surf.set_input_region(Some(&empty));
        }
    });

    let dir = hypr_dir();
    let mut initial = HudState::default();
    let mut prev_cpu = read_cpu_pair();
    if let Some(ref d) = dir {
        query_hypr_into(d, &mut initial);
    }
    update_sys_metrics(&mut initial, &mut prev_cpu);

    let state = Rc::new(RefCell::new(initial));
    {
        let st_draw = Rc::clone(&state);
        area.set_draw_func(move |_da, cr, w, h| {
            draw_hud(mode, cr, w, h, &st_draw.borrow());
        });
    }

    window.set_child(Some(&area));
    window.present();

    HUD_SLOT.with(|slot| {
        *slot.borrow_mut() = Some((Rc::clone(&state), area.clone()));
    });

    if let Some(hypr) = dir.clone() {
        let st_boot = Rc::clone(&state);
        let da_boot = area.clone();
        glib::timeout_add_local_once(std::time::Duration::from_millis(200), move || {
            let mut next = st_boot.borrow().clone();
            query_hypr_into(&hypr, &mut next);
            let mut cur = st_boot.borrow_mut();
            if *cur != next {
                *cur = next;
                da_boot.queue_draw();
            }
        });
    }

    // Periodic lightweight system metric + live Matugen palette reload ticker
    {
        let prev_ref = Rc::new(RefCell::new(prev_cpu));
        let st_tick = Rc::clone(&state);
        let da_tick = area.clone();
        let track_sys = matches!(
            mode,
            HudMode::Cyberpunk
                | HudMode::Retro
                | HudMode::Crimson
                | HudMode::Stealth
                | HudMode::Zen
                | HudMode::Portal
                | HudMode::Baphomet
                | HudMode::Chronos
                | HudMode::Sonar
                | HudMode::Origami
                | HudMode::Tape
                | HudMode::Biolum
                | HudMode::Viewfinder
                | HudMode::TelemetryTower
                | HudMode::LFrameRail
                | HudMode::BezelPill
                | HudMode::EditorialTicker
        );
        let smooth_tick = matches!(
            mode,
            HudMode::Chronos
                | HudMode::Sonar
                | HudMode::Biolum
                | HudMode::Viewfinder
                | HudMode::TelemetryTower
                | HudMode::LFrameRail
                | HudMode::BezelPill
                | HudMode::EditorialTicker
        );
        let interval_ms = if smooth_tick { 1000 } else { 2000 };
        glib::timeout_add_local(std::time::Duration::from_millis(interval_ms), move || {
            let mut cur = st_tick.borrow_mut();
            let prev_val = cur.clone();
            let (acc, fgc, errc) = load_palette();
            cur.accent = acc;
            cur.fg = fgc;
            cur.err = errc;
            cur.font_primary = load_active_font();
            if track_sys {
                let mut pc = prev_ref.borrow_mut();
                update_sys_metrics(&mut cur, &mut pc);
            }
            if smooth_tick && !cur.fullscreen {
                cur.tick_seq = cur.tick_seq.wrapping_add(1);
            }
            if *cur != prev_val {
                da_tick.queue_draw();
            }
            glib::ControlFlow::Continue
        });
    }

    // Live PipeWire audio spectrum analyzer for Aurora, Tape & Store multi-edge instruments
    if matches!(
        mode,
        HudMode::Aurora
            | HudMode::Tape
            | HudMode::Viewfinder
            | HudMode::TelemetryTower
            | HudMode::BezelPill
    ) {
        spawn_aurora_audio_monitor();
    }

    if let Some(hypr) = dir {
        std::thread::spawn(move || {
            let Ok(stream) = UnixStream::connect(hypr.join(".socket2.sock")) else {
                return;
            };
            let reader = BufReader::new(stream);
            for line in reader.lines().map_while(Result::ok) {
                if should_refresh_event(&line) {
                    let mut snapshot = HudState::default();
                    query_hypr_into(&hypr, &mut snapshot);
                    glib::MainContext::default().invoke(move || {
                        HUD_SLOT.with(|slot| {
                            if let Some((st_ui, da_ui)) = slot.borrow().as_ref() {
                                let mut cur = st_ui.borrow_mut();
                                // Preserve live sys metrics computed on main thread
                                let mut merged = cur.clone();
                                merged.mon_w = snapshot.mon_w;
                                merged.mon_h = snapshot.mon_h;
                                merged.mon_hz = snapshot.mon_hz;
                                merged.active_ws = snapshot.active_ws;
                                merged.has_win = snapshot.has_win;
                                merged.win_x = snapshot.win_x;
                                merged.win_y = snapshot.win_y;
                                merged.win_w = snapshot.win_w;
                                merged.win_h = snapshot.win_h;
                                merged.floating = snapshot.floating;
                                merged.fullscreen = snapshot.fullscreen;
                                merged.win_class = snapshot.win_class;
                                merged.accent = snapshot.accent;
                                merged.fg = snapshot.fg;
                                merged.err = snapshot.err;
                                if *cur != merged {
                                    *cur = merged;
                                    da_ui.queue_draw();
                                }
                            }
                        });
                    });
                }
            }
        });
    }
}

fn run_watch(mode_str: &str) -> i32 {
    let dir = hypr_dir();
    let mut prev = String::new();
    let mut out = io::BufWriter::new(io::stdout());
    let mut st = HudState::default();
    let mut prev_cpu = read_cpu_pair();

    let emit = |buf: &mut io::BufWriter<io::Stdout>, last: &mut String, s: &HudState| -> bool {
        let (text, tip) = match mode_str {
            "retro" => (
                format!("[tty{:02}] · L:{}", s.active_ws.max(1), s.load_1m),
                format!("Mainframe TTY {:02}\nLoad: {} · Uptime: {}\nMEM: {:.1}/{:.0} GiB", s.active_ws.max(1), s.load_1m, s.uptime, s.ram_used_g, s.ram_total_g),
            ),
            "eclipse" => {
                let t = s.temp_c.map(|v| format!("{v:.0}°C")).unwrap_or_else(|| "—".into());
                (
                    format!("CORE {}", t),
                    format!("Temperatura CPU: {}\nCarga: {:.0}% · RAM {:.1}G", t, s.cpu_pct, s.ram_used_g),
                )
            }
            "portal" => {
                let t = s.temp_c.map(|v| format!("{v:.0}°C")).unwrap_or_else(|| "—".into());
                let txt = if s.has_win && !s.fullscreen {
                    format!("C-137::{} [{}×{}]", s.win_class.to_uppercase(), s.win_w, s.win_h)
                } else {
                    format!("C-137::DIM C{:02} · {}", s.active_ws.max(1), t)
                };
                (
                    txt,
                    format!(
                        "Portal Gun C-137 · Dimensão C{:02}\nReator: {} · CPU {:.0}% · Plasma {:.1}/{:.0} GiB",
                        s.active_ws.max(1),
                        t,
                        s.cpu_pct,
                        s.ram_used_g,
                        s.ram_total_g
                    ),
                )
            }
            "baphomet" => {
                let t = s.temp_c.map(|v| format!("{v:.0}°C")).unwrap_or_else(|| "—".into());
                let cun = hermetic::cuneiform_ws(s.active_ws.max(1));
                let oracle = hermetic::current_oracle(s.cpu_pct, s.temp_c);
                let txt = if s.has_win && !s.fullscreen {
                    format!(
                        "{} · {} HORA {}",
                        s.win_class.to_uppercase(),
                        oracle.planet_glyph,
                        oracle.planet_genitive
                    )
                } else {
                    format!(
                        "{} HORA {} · LUNA {}%",
                        oracle.planet_glyph, oracle.planet_genitive, oracle.moon_illum
                    )
                };
                (
                    txt,
                    format!(
                        "Sanctum Hermeticum · Tabula {}\nOraculum: {} {}% · {} Hora {} ({})\nOpus: {} · Ignis {} · Sulfur {:.0}% · Aether {:.1}/{:.0} GiB",
                        cun,
                        oracle.moon_latin,
                        oracle.moon_illum,
                        oracle.planet_glyph,
                        oracle.planet_genitive,
                        oracle.planet_metal,
                        oracle.opus_stage,
                        t,
                        s.cpu_pct,
                        s.ram_used_g,
                        s.ram_total_g
                    ),
                )
            }
            "chronos" => {
                let ch = creative_fx::chronos_now(s.cpu_pct);
                (
                    format!("@{:05.1} · {:03.0}°", ch.beats, ch.gmst_deg),
                    format!(
                        "Chronos Astrolabe · Orbit {:02}\nSwatch Internet Time: @{:05.1} beats (BMT)\nMeridiano Sideral GMST: {:05.1}° · UTC {}:{:02}\nCPU {:.0}% · RAM {:.1}/{:.0} GiB · Up {}",
                        s.active_ws.max(1),
                        ch.beats,
                        ch.gmst_deg,
                        ch.utc_hm,
                        ch.utc_sec,
                        s.cpu_pct,
                        s.ram_used_g,
                        s.ram_total_g,
                        s.uptime
                    ),
                )
            }
            "sonar" => {
                let brg = creative_fx::sonar_sweep_deg(creative_fx::unix_secs_f64());
                let rx_s = creative_fx::format_rate_compact(s.net_rx_kbps);
                let tx_s = creative_fx::format_rate_compact(s.net_tx_kbps);
                (
                    format!("{:03.0}° · ↓{} ↑{}", brg, rx_s, tx_s),
                    format!(
                        "Radar Sonar · Setor {:02} · Azimute {:03.0}°\nTráfego de Rede: ↓{}/s · ↑{}/s\nCPU {:.0}% · RAM {:.1}/{:.0} GiB · Load {}",
                        s.active_ws.max(1),
                        brg,
                        rx_s,
                        tx_s,
                        s.cpu_pct,
                        s.ram_used_g,
                        s.ram_total_g,
                        s.load_1m
                    ),
                )
            }
            "origami" => {
                let (rw, rh) = if s.has_win { (s.win_w, s.win_h) } else { (s.mon_w.round() as i64, s.mon_h.round() as i64) };
                let og = creative_fx::origami_from_size(rw, rh, s.cpu_pct);
                (
                    format!("{}:{} · φ{}%", og.num, og.den, og.phi_pct),
                    format!(
                        "Origami Paper · Geometria {}×{} ({}:{})\nHarmonia Áurea (φ): {}% · Dobra {:.0}°\nFoco: {} · Setor {:02}",
                        rw,
                        rh,
                        og.num,
                        og.den,
                        og.phi_pct,
                        og.fold_angle,
                        if s.has_win { s.win_class.as_str() } else { "Desktop" },
                        s.active_ws.max(1)
                    ),
                )
            }
            "tape" => {
                let (vol, muted) = creative_fx::read_pipewire_volume_compact();
                let state_s = if muted { "MUTE" } else { "PLAY" };
                let txt = format!("{} {}% · A{:02}", state_s, vol, s.active_ws.max(1));
                (
                    txt,
                    format!(
                        "Synthwave Tape Mastering Deck · Faixa A{:02}\nSaída PipeWire: {}% ({})\nCPU {:.0}% · RAM {:.1}/{:.0} GiB · Up {}",
                        s.active_ws.max(1),
                        vol,
                        if muted { "Silenciado" } else { "Ativo" },
                        s.cpu_pct,
                        s.ram_used_g,
                        s.ram_total_g,
                        s.uptime
                    ),
                )
            }
            "biolum" => {
                let ram_f = (s.ram_used_g / s.ram_total_g.max(1.0)).clamp(0.0, 1.0);
                let bio = creative_fx::biolum_state(s.cpu_pct, ram_f, s.temp_c, creative_fx::unix_secs_f64());
                let t = s.temp_c.map(|v| format!("{v:.0}°C")).unwrap_or_else(|| "—".into());
                (
                    format!("{} bpm · {}", bio.bpm, t),
                    format!(
                        "Biolum Reef · Zona {} ({}m)\nPulso Metabólico: {} bpm · Vitalidade {:.0}%\nTemp {} · CPU {:.0}% · RAM {:.1}/{:.0} GiB",
                        bio.zone,
                        bio.depth_m,
                        bio.bpm,
                        bio.vitality * 100.0,
                        t,
                        s.cpu_pct,
                        s.ram_used_g,
                        s.ram_total_g
                    ),
                )
            }
            _ => {
                let t = if s.has_win && !s.fullscreen {
                    format!("// {} · {}×{}", s.win_class.to_uppercase(), s.win_w, s.win_h)
                } else {
                    format!("// SEC.{:02} · 1:1", s.active_ws.max(1))
                };
                (
                    t,
                    format!("Workspace {:02} · {}×{} @ {} Hz", s.active_ws.max(1), s.mon_w.round() as i64, s.mon_h.round() as i64, s.mon_hz),
                )
            }
        };
        let line = serde_json::json!({ "text": text, "tooltip": tip }).to_string();
        if &line != last {
            if writeln!(buf, "{line}").is_err() || buf.flush().is_err() {
                return false;
            }
            *last = line;
        }
        true
    };

    if let Some(ref d) = dir {
        query_hypr_into(d, &mut st);
    }
    update_sys_metrics(&mut st, &mut prev_cpu);
    if !emit(&mut out, &mut prev, &st) {
        return 0;
    }

    let periodic_watch = matches!(mode_str, "chronos" | "sonar" | "tape" | "biolum" | "retro" | "eclipse");
    if let Some(d) = dir {
        if let Ok(stream) = UnixStream::connect(d.join(".socket2.sock")) {
            if periodic_watch {
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
            }
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        if should_refresh_event(&line) {
                            query_hypr_into(&d, &mut st);
                            update_sys_metrics(&mut st, &mut prev_cpu);
                            if !emit(&mut out, &mut prev, &st) {
                                break;
                            }
                        }
                    }
                    Err(e)
                        if e.kind() == io::ErrorKind::WouldBlock
                            || e.kind() == io::ErrorKind::TimedOut =>
                    {
                        update_sys_metrics(&mut st, &mut prev_cpu);
                        if !emit(&mut out, &mut prev, &st) {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        }
    }
    0
}

fn main() -> glib::ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("soberano-theme-hud-rs [--hud <cyberpunk|swiss|retro|crimson|stealth|zen|aurora|portal|baphomet|chronos|sonar|origami|tape|biolum|viewfinder|telemetry-tower|lframe-rail|bezel-pill|editorial-ticker>] [--watch <cyber|retro|eclipse|portal|baphomet|chronos|sonar|origami|tape|biolum>]");
        return glib::ExitCode::SUCCESS;
    }

    if let Some(pos) = args.iter().position(|a| a == "--watch") {
        let kind = args.get(pos + 1).map(String::as_str).unwrap_or("cyber");
        std::process::exit(run_watch(kind));
    }

    let mode_str = args
        .iter()
        .position(|a| a == "--hud")
        .and_then(|p| args.get(p + 1))
        .map(String::as_str)
        .unwrap_or("cyberpunk");

    let mode = HudMode::from_str(mode_str).unwrap_or(HudMode::Cyberpunk);
    let app_id = format!("{APP_PREFIX}.{}", mode.slug());
    let app = Application::builder().application_id(app_id).build();
    app.connect_activate(move |a| build_ui(a, mode));
    app.run_with_args(&Vec::<String>::new())
}
