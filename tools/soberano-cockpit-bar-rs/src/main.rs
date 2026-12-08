use glib::ControlFlow;
use gtk4::cairo;
use gtk4::prelude::*;
use gtk4::{
    Application, Box as GtkBox, Button, Calendar, CenterBox, DrawingArea, EventControllerScroll,
    EventControllerScrollFlags, GestureClick, Label, Orientation, ScrolledWindow, Window,
};
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const APP_ID: &str = "org.soberano.cockpit.bottombar";

#[derive(Clone)]
struct NotificationItem {
    id: u32,
    app: String,
    title: String,
    body: String,
}

fn main() -> glib::ExitCode {
    if std::env::args().any(|a| a == "--help" || a == "-h") {
        println!("soberano-cockpit-bar-rs");
        return glib::ExitCode::SUCCESS;
    }
    let app = Application::builder().application_id(APP_ID).build();

    app.connect_activate(build_ui);
    app.run_with_args(&Vec::<String>::new())
}

#[derive(Clone, Default)]
struct CockpitTelemetry {
    cpu_pct: f64,
    ram_pct: f64,
    ram_used_g: f64,
    temp_c: Option<f64>,
    accent: (f64, f64, f64),
    fg: (f64, f64, f64),
}

fn parse_rgb_hex(hex: &str) -> Option<(f64, f64, f64)> {
    let s = hex.trim().trim_start_matches('#');
    if s.len() < 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()? as f64 / 255.0;
    let g = u8::from_str_radix(&s[2..4], 16).ok()? as f64 / 255.0;
    let b = u8::from_str_radix(&s[4..6], 16).ok()? as f64 / 255.0;
    Some((r, g, b))
}

fn read_cockpit_palette() -> ((f64, f64, f64), (f64, f64, f64)) {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let p = PathBuf::from(home).join(".config/gtk-4.0/colors.css");
    let mut accent = (0.95, 0.28, 0.28);
    let mut fg = (0.91, 0.92, 0.95);
    if let Ok(txt) = fs::read_to_string(p) {
        for line in txt.lines() {
            if let Some(v) = line.strip_prefix("@define-color accent_color ") {
                if let Some(c) = parse_rgb_hex(v.trim_end_matches(';')) {
                    accent = c;
                }
            } else if let Some(v) = line.strip_prefix("@define-color window_fg_color ") {
                if let Some(c) = parse_rgb_hex(v.trim_end_matches(';')) {
                    fg = c;
                }
            }
        }
    }
    (accent, fg)
}

fn read_cpu_pair_sys() -> (u64, u64) {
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

fn read_ram_sys() -> (f64, f64) {
    if let Ok(info) = fs::read_to_string("/proc/meminfo") {
        let mut t = 0.0_f64;
        let mut a = 0.0_f64;
        for line in info.lines() {
            if let Some(v) = line.strip_prefix("MemTotal:") {
                t = v.split_whitespace().next().and_then(|n| n.parse().ok()).unwrap_or(0.0);
            } else if let Some(v) = line.strip_prefix("MemAvailable:") {
                a = v.split_whitespace().next().and_then(|n| n.parse().ok()).unwrap_or(0.0);
            }
        }
        let used = (t - a).max(0.0);
        let pct = if t > 0.0 { (used / t) * 100.0 } else { 0.0 };
        return (used / 1_048_576.0, pct);
    }
    (0.0, 0.0)
}

fn read_temp_sys() -> Option<f64> {
    for entry in fs::read_dir("/sys/class/hwmon").ok()?.flatten() {
        let p = entry.path();
        let name = fs::read_to_string(p.join("name")).unwrap_or_default();
        if matches!(name.trim(), "k10temp" | "coretemp" | "zenpower" | "cpu_thermal") {
            if let Ok(raw) = fs::read_to_string(p.join("temp1_input")) {
                if let Ok(m) = raw.trim().parse::<f64>() {
                    return Some(m / 1000.0);
                }
            }
        }
    }
    None
}

fn draw_rog_wing(cr: &cairo::Context, width: i32, height: i32, st: &CockpitTelemetry) {
    let w = width as f64;
    let h = height as f64;
    let (ar, ag, ab) = st.accent;
    let (fr, fg_c, fb) = st.fg;
    let ch = 12.0;

    // Angled ROG trapezoid cockpit chassis
    cr.set_source_rgba(0.06, 0.06, 0.09, 0.88);
    cr.move_to(ch, 1.0);
    cr.line_to(w - ch, 1.0);
    cr.line_to(w - 1.0, h - 1.0);
    cr.line_to(1.0, h - 1.0);
    cr.close_path();
    let _ = cr.fill();

    cr.set_source_rgba(ar, ag, ab, 0.85);
    cr.set_line_width(1.2);
    cr.move_to(ch, 1.0);
    cr.line_to(w - ch, 1.0);
    cr.line_to(w - 1.0, h - 1.0);
    cr.line_to(1.0, h - 1.0);
    cr.close_path();
    let _ = cr.stroke();

    // Diagonal hazard caution stripes on left & right wings
    cr.set_source_rgba(ar, ag, ab, 0.72);
    for i in 0..3 {
        let lx = 15.0 + i as f64 * 7.0;
        cr.move_to(lx, h - 4.0);
        cr.line_to(lx + 4.0, 4.0);
        cr.line_to(lx + 7.0, 4.0);
        cr.line_to(lx + 3.0, h - 4.0);
        cr.close_path();
        let _ = cr.fill();

        let rx = w - 22.0 - i as f64 * 7.0;
        cr.move_to(rx, h - 4.0);
        cr.line_to(rx - 4.0, 4.0);
        cr.line_to(rx - 7.0, 4.0);
        cr.line_to(rx - 3.0, h - 4.0);
        cr.close_path();
        let _ = cr.fill();
    }

    cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
    cr.set_font_size(9.5);

    let draw_gauge = |x: f64, lbl: &str, pct: f64, val_str: &str| {
        cr.set_source_rgba(fr, fg_c, fb, 0.72);
        cr.move_to(x, 17.5);
        let _ = cr.show_text(lbl);
        cr.new_path();

        let segs = 10;
        let lit = ((pct / 100.0) * segs as f64).round().clamp(0.0, segs as f64) as i32;
        for s in 0..segs {
            let sx = x + 28.0 + s as f64 * 6.0;
            if s < lit {
                cr.set_source_rgba(ar, ag, ab, 0.95);
            } else {
                cr.set_source_rgba(ar, ag, ab, 0.16);
            }
            cr.rectangle(sx, 9.0, 4.2, 10.0);
            let _ = cr.fill();
        }
        cr.set_source_rgba(fr, fg_c, fb, 0.92);
        cr.move_to(x + 93.0, 17.5);
        let _ = cr.show_text(val_str);
        cr.new_path();
    };

    let cpu_str = format!("{:02.0}%", st.cpu_pct);
    let ram_str = format!("{:.1}G", st.ram_used_g);
    draw_gauge(46.0, "CPU", st.cpu_pct, &cpu_str);
    draw_gauge(186.0, "MEM", st.ram_pct, &ram_str);

    let therm = st.temp_c.map(|t| format!("CORE {:02.0}°C", t)).unwrap_or_else(|| "CORE --".into());
    cr.set_source_rgba(ar, ag, ab, 0.95);
    cr.move_to(w - 116.0, 17.5);
    let _ = cr.show_text(&therm);
    cr.new_path();
}

fn get_system_volume() -> (u32, bool) {
    let output = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output();

    if let Ok(out) = output {
        let s = String::from_utf8_lossy(&out.stdout);
        let is_muted = s.contains("[MUTED]");
        let parts: Vec<&str> = s.split_whitespace().collect();
        if parts.len() >= 2 {
            if let Ok(vol_f) = parts[1].parse::<f32>() {
                return ((vol_f * 100.0).round() as u32, is_muted);
            }
        }
    }
    (100, false)
}

fn adjust_volume(step: i32) {
    let sign = if step > 0 { "+" } else { "-" };
    let abs = step.abs();
    let _ = Command::new("wpctl")
        .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{}%{}", abs, sign)])
        .spawn();
}

fn toggle_mute() {
    let _ = Command::new("wpctl")
        .args(["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"])
        .spawn();
}

fn get_network_info() -> (&'static str, String) {
    if let Ok(out) = Command::new("nmcli")
        .args(["-t", "-f", "TYPE,STATE,CONNECTION", "dev"])
        .output()
    {
        let s = String::from_utf8_lossy(&out.stdout);
        for line in s.lines() {
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() >= 3 && parts[1] == "connected" {
                if parts[0] == "ethernet" {
                    return ("󰈀", "ETH".to_string());
                } else if parts[0] == "wifi" {
                    return ("󰤨", parts[2].to_string());
                }
            }
        }
    }
    ("󰤭", "OFF".to_string())
}

fn get_notification_count() -> u32 {
    if let Ok(out) = Command::new("wayle").args(["notify", "status"]).output() {
        let s = String::from_utf8_lossy(&out.stdout);
        for line in s.lines() {
            if line.starts_with("Notifications:") {
                if let Some(cnt) = line.split(':').nth(1) {
                    if let Ok(num) = cnt.trim().parse::<u32>() {
                        return num;
                    }
                }
            }
        }
    }
    0
}

fn fetch_notifications() -> Vec<NotificationItem> {
    let mut list = Vec::new();
    if let Ok(out) = Command::new("wayle").args(["notify", "list"]).output() {
        let s = String::from_utf8_lossy(&out.stdout);
        let mut cur_id = 0u32;
        let mut cur_app = String::new();
        let mut cur_title = String::new();
        let mut cur_body = String::new();

        for line in s.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed == "Notifications:" {
                continue;
            }
            if trimmed.starts_with('[') && trimmed.contains(']') {
                if cur_id > 0 {
                    list.push(NotificationItem {
                        id: cur_id,
                        app: cur_app.clone(),
                        title: cur_title.clone(),
                        body: cur_body.trim().to_string(),
                    });
                    cur_body.clear();
                }
                if let Some(end_bracket) = trimmed.find(']') {
                    let id_str = &trimmed[1..end_bracket];
                    cur_id = id_str.parse::<u32>().unwrap_or(0);
                    let rest = trimmed[end_bracket + 1..].trim();
                    if let Some(colon) = rest.find(':') {
                        cur_app = rest[..colon].trim().to_string();
                        cur_title = rest[colon + 1..].trim().to_string();
                    } else {
                        cur_app = "App".to_string();
                        cur_title = rest.to_string();
                    }
                }
            } else if cur_id > 0 {
                if !cur_body.is_empty() {
                    cur_body.push(' ');
                }
                cur_body.push_str(trimmed);
            }
        }
        if cur_id > 0 {
            list.push(NotificationItem {
                id: cur_id,
                app: cur_app,
                title: cur_title,
                body: cur_body.trim().to_string(),
            });
        }
    }
    list
}

fn build_ui(app: &Application) {
    let window = gtk4::ApplicationWindow::builder()
        .application(app)
        .title("Soberano Cockpit Bottom Bar")
        .build();

    // Layer shell setup - identical margins to top bar
    window.init_layer_shell();
    window.set_layer(Layer::Top);
    window.set_exclusive_zone(32);
    window.set_anchor(Edge::Bottom, true);
    window.set_anchor(Edge::Left, true);
    window.set_anchor(Edge::Right, true);
    window.set_anchor(Edge::Top, false);

    window.set_margin(Edge::Bottom, 5);
    window.set_margin(Edge::Left, 9);
    window.set_margin(Edge::Right, 9);

    // Apply CSS directly from Matugen GTK4 colors (with fallback to gtk.css)
    let provider = gtk4::CssProvider::new();
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let colors_css_path = format!("{}/.config/gtk-4.0/colors.css", home);
    let gtk_css = if std::path::Path::new(&colors_css_path).exists() {
        colors_css_path.clone()
    } else {
        format!("{}/.config/gtk-4.0/gtk.css", home)
    };

    let custom_css = format!(
        "@import url(\"file://{}\");\n
        window {{
            background-color: transparent;
        }}
        .cockpit-container {{
            background-color: transparent;
            padding: 0;
        }}
        .cockpit-island {{
            background-color: alpha(@window_bg_color, 0.92);
            background-image: repeating-linear-gradient(-45deg, alpha(@accent_color, 0.05) 0px, alpha(@accent_color, 0.05) 1px, transparent 1px, transparent 7px);
            border: 1px solid alpha(@accent_color, 0.85);
            border-left: 3px solid @accent_color;
            border-radius: 0px;
            outline: 1px solid alpha(@accent_color, 0.22);
            outline-offset: 2px;
            padding: 3px 12px;
            box-shadow: none;
            font-family: 'JetBrainsMono Nerd Font', monospace;
        }}
        .cockpit-island:hover {{
            border-color: @accent_color;
        }}
        .cockpit-label {{
            font-size: 13px;
            font-weight: 700;
            color: @window_fg_color;
            letter-spacing: 0.3px;
        }}
        .cockpit-accent {{
            color: @accent_color;
            font-weight: 800;
            font-size: 13px;
        }}
        .cockpit-chip {{
            background-color: transparent;
            border-radius: 0px;
            padding: 2px 6px;
            margin: 0;
            transition: background 150ms ease;
        }}
        .cockpit-chip:hover {{
            background-color: alpha(@accent_color, 0.15);
        }}
        .cockpit-sep {{
            color: alpha(@window_fg_color, 0.22);
            font-size: 11px;
            margin: 0 2px;
        }}
        /* Popups */
        .cockpit-popup-card {{
            background-color: @card_bg_color;
            border: 1px solid @accent_color;
            border-radius: 0px;
            padding: 12px;
            box-shadow: 0 8px 24px rgba(0, 0, 0, 0.70);
        }}
        .cockpit-popup-header {{
            font-size: 12px;
            font-weight: 800;
            color: @accent_color;
            letter-spacing: 0.5px;
            margin-bottom: 8px;
            padding-bottom: 6px;
            border-bottom: 1px solid alpha(@window_fg_color, 0.15);
        }}
        .cockpit-btn-clear {{
            background-color: alpha(@accent_color, 0.12);
            color: @accent_color;
            border: 1px solid alpha(@accent_color, 0.5);
            border-radius: 0px;
            padding: 2px 8px;
            font-size: 11px;
            font-weight: 700;
        }}
        .cockpit-btn-clear:hover {{
            background-color: @accent_color;
            color: @accent_fg_color;
        }}
        .cockpit-notif-item {{
            background-color: alpha(@window_fg_color, 0.05);
            border-left: 2px solid @accent_color;
            padding: 6px 10px;
            margin-bottom: 6px;
            border-radius: 0px;
        }}
        .cockpit-notif-app {{
            font-size: 10.5px;
            font-weight: 800;
            color: @accent_color;
            text-transform: uppercase;
        }}
        .cockpit-notif-title {{
            font-size: 12px;
            font-weight: 700;
            color: @window_fg_color;
        }}
        .cockpit-notif-body {{
            font-size: 11px;
            color: alpha(@window_fg_color, 0.75);
        }}
        .cockpit-notif-close {{
            background: transparent;
            border: none;
            color: alpha(@window_fg_color, 0.5);
            font-size: 11px;
            padding: 0 4px;
        }}
        .cockpit-notif-close:hover {{
            color: @destructive_color;
        }}
        calendar {{
            background-color: transparent;
            border: none;
            color: @window_fg_color;
            font-size: 13px;
        }}
        calendar:selected {{
            background-color: @accent_color;
            color: @accent_fg_color;
            border-radius: 0px;
        }}
        calendar header {{
            color: @accent_color;
            font-weight: 800;
        }}
        ",
        gtk_css
    );
    provider.load_from_string(&custom_css);

    if let Some(display) = gtk4::gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    // -------------------------------------------------------------------------
    // POPUP 1: CALENDÁRIO TÁTICO (Bottom-Left)
    // -------------------------------------------------------------------------
    let cal_window = Window::builder().title("Calendário Tático").build();
    cal_window.init_layer_shell();
    cal_window.set_layer(Layer::Overlay);
    cal_window.set_exclusive_zone(-1);
    cal_window.set_anchor(Edge::Bottom, true);
    cal_window.set_anchor(Edge::Left, true);
    cal_window.set_anchor(Edge::Right, false);
    cal_window.set_anchor(Edge::Top, false);
    cal_window.set_margin(Edge::Bottom, 42);
    cal_window.set_margin(Edge::Left, 9);

    let cal_card = GtkBox::new(Orientation::Vertical, 6);
    cal_card.add_css_class("cockpit-popup-card");

    let cal_header = Label::new(Some("󰃰  CALENDÁRIO"));
    cal_header.add_css_class("cockpit-popup-header");
    cal_header.set_xalign(0.0);

    let calendar_widget = Calendar::new();
    calendar_widget.set_show_day_names(true);
    calendar_widget.set_show_heading(true);

    cal_card.append(&cal_header);
    cal_card.append(&calendar_widget);
    cal_window.set_child(Some(&cal_card));
    cal_window.set_visible(false);

    // -------------------------------------------------------------------------
    // POPUP 2: CENTRAL DE NOTIFICAÇÕES (Bottom-Right)
    // -------------------------------------------------------------------------
    let notif_window = Window::builder().title("Central de Notificações").build();
    notif_window.init_layer_shell();
    notif_window.set_layer(Layer::Overlay);
    notif_window.set_exclusive_zone(-1);
    notif_window.set_anchor(Edge::Bottom, true);
    notif_window.set_anchor(Edge::Right, true);
    notif_window.set_anchor(Edge::Left, false);
    notif_window.set_anchor(Edge::Top, false);
    notif_window.set_margin(Edge::Bottom, 42);
    notif_window.set_margin(Edge::Right, 9);

    let notif_card = GtkBox::new(Orientation::Vertical, 8);
    notif_card.add_css_class("cockpit-popup-card");
    notif_card.set_width_request(340);

    let notif_head_box = GtkBox::new(Orientation::Horizontal, 8);
    let notif_header = Label::new(Some("󰂚  NOTIFICAÇÕES"));
    notif_header.add_css_class("cockpit-popup-header");
    notif_header.set_hexpand(true);
    notif_header.set_xalign(0.0);

    let btn_clear = Button::with_label("󰎟 Limpar");
    btn_clear.add_css_class("cockpit-btn-clear");

    notif_head_box.append(&notif_header);
    notif_head_box.append(&btn_clear);
    notif_card.append(&notif_head_box);

    let scroll = ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vscrollbar_policy(gtk4::PolicyType::Automatic)
        .min_content_height(140)
        .max_content_height(280)
        .build();

    let notif_list_box = GtkBox::new(Orientation::Vertical, 4);
    scroll.set_child(Some(&notif_list_box));
    notif_card.append(&scroll);
    notif_window.set_child(Some(&notif_card));
    notif_window.set_visible(false);

    // Rebuild function for notification list
    let notif_list_clone = notif_list_box.clone();
    let populate_notifications = move || {
        // clear existing
        while let Some(child) = notif_list_clone.first_child() {
            notif_list_clone.remove(&child);
        }

        let items = fetch_notifications();
        if items.is_empty() {
            let empty_lbl = Label::new(Some("Nenhuma notificação no momento."));
            empty_lbl.add_css_class("cockpit-notif-body");
            empty_lbl.set_margin_top(16);
            empty_lbl.set_margin_bottom(16);
            notif_list_clone.append(&empty_lbl);
        } else {
            for item in items {
                let row = GtkBox::new(Orientation::Vertical, 2);
                row.add_css_class("cockpit-notif-item");

                let top_row = GtkBox::new(Orientation::Horizontal, 4);
                let app_lbl = Label::new(Some(&item.app));
                app_lbl.add_css_class("cockpit-notif-app");
                app_lbl.set_hexpand(true);
                app_lbl.set_xalign(0.0);

                let close_btn = Button::with_label("✕");
                close_btn.add_css_class("cockpit-notif-close");
                let item_id = item.id;
                let notif_sub_clone = notif_list_clone.clone();
                let row_clone = row.clone();
                close_btn.connect_clicked(move |_| {
                    let _ = Command::new("wayle")
                        .args(["notify", "dismiss", &item_id.to_string()])
                        .spawn();
                    notif_sub_clone.remove(&row_clone);
                });

                top_row.append(&app_lbl);
                top_row.append(&close_btn);

                let title_lbl = Label::new(Some(&item.title));
                title_lbl.add_css_class("cockpit-notif-title");
                title_lbl.set_xalign(0.0);
                title_lbl.set_wrap(true);

                row.append(&top_row);
                row.append(&title_lbl);

                if !item.body.is_empty() {
                    let body_lbl = Label::new(Some(&item.body));
                    body_lbl.add_css_class("cockpit-notif-body");
                    body_lbl.set_xalign(0.0);
                    body_lbl.set_wrap(true);
                    row.append(&body_lbl);
                }
                notif_list_clone.append(&row);
            }
        }
    };

    let notif_list_for_clear = notif_list_box.clone();
    btn_clear.connect_clicked(move |_| {
        let _ = Command::new("wayle").args(["notify", "dismiss-all"]).spawn();
        while let Some(child) = notif_list_for_clear.first_child() {
            notif_list_for_clear.remove(&child);
        }
        let empty_lbl = Label::new(Some("Todas as notificações foram limpas."));
        empty_lbl.add_css_class("cockpit-notif-body");
        empty_lbl.set_margin_top(16);
        empty_lbl.set_margin_bottom(16);
        notif_list_for_clear.append(&empty_lbl);
    });

    let root = CenterBox::new();
    root.add_css_class("cockpit-container");

    // -------------------------------------------------------------------------
    // BLOCO 3 (Ponta Inferior Esquerda): Relógio & Cronômetro Tático
    // -------------------------------------------------------------------------
    let left_island = GtkBox::new(Orientation::Horizontal, 8);
    left_island.add_css_class("cockpit-island");

    let clock_icon = Label::new(Some("󰃰"));
    clock_icon.add_css_class("cockpit-accent");

    let clock_label = Label::new(None);
    clock_label.add_css_class("cockpit-label");

    left_island.append(&clock_icon);
    left_island.append(&clock_label);

    let format_24h = Arc::new(AtomicBool::new(true));

    // CLICK CLOCK: Toggle Calendar Popup
    let cal_win_toggle = cal_window.clone();
    let notif_win_close = notif_window.clone();
    let click_clock = GestureClick::new();
    click_clock.connect_released(move |_, _, _, _| {
        notif_win_close.set_visible(false);
        let cur_vis = cal_win_toggle.is_visible();
        cal_win_toggle.set_visible(!cur_vis);
    });
    left_island.add_controller(click_clock);

    let clock_lbl_clone = clock_label.clone();
    let f24_timer = Arc::clone(&format_24h);
    let update_time = move || {
        let now = glib::DateTime::now_local()
            .or_else(|_| glib::DateTime::now_utc())
            .unwrap();
        let fmt = if f24_timer.load(Ordering::Relaxed) {
            now.format("%H:%M:%S  •  %a, %d %b")
                .unwrap_or_else(|_| "00:00:00".into())
        } else {
            now.format("%I:%M:%S %p  •  %a, %d %b")
                .unwrap_or_else(|_| "00:00:00".into())
        };
        clock_lbl_clone.set_text(&fmt);
        ControlFlow::Continue
    };
    update_time();
    glib::timeout_add_local(std::time::Duration::from_millis(1000), update_time);

    root.set_start_widget(Some(&left_island));

    // -------------------------------------------------------------------------
    // CENTRO CAIRO (Telemetria Core ROG com medidores segmentados CPU/RAM/CORE)
    // -------------------------------------------------------------------------
    let prev_cpu = Rc::new(RefCell::new(read_cpu_pair_sys()));
    let (accent0, fg0) = read_cockpit_palette();
    let (ram_g0, ram_p0) = read_ram_sys();
    let wing_state = Rc::new(RefCell::new(CockpitTelemetry {
        cpu_pct: 0.0,
        ram_pct: ram_p0,
        ram_used_g: ram_g0,
        temp_c: read_temp_sys(),
        accent: accent0,
        fg: fg0,
    }));
    let wing = DrawingArea::new();
    wing.set_content_width(430);
    wing.set_content_height(28);
    {
        let ws = Rc::clone(&wing_state);
        wing.set_draw_func(move |_da, cr, w, h| {
            draw_rog_wing(cr, w, h, &ws.borrow());
        });
    }
    {
        let ws = Rc::clone(&wing_state);
        let da = wing.clone();
        let pc = Rc::clone(&prev_cpu);
        let prov_reload = provider.clone();
        let css_tpl = custom_css.clone();
        let colors_watch = colors_css_path.clone();
        let last_mtime = Rc::new(RefCell::new(std::fs::metadata(&colors_watch).and_then(|m| m.modified()).ok()));
        glib::timeout_add_local(std::time::Duration::from_millis(1400), move || {
            let cur = read_cpu_pair_sys();
            let prev = *pc.borrow();
            let dt = cur.0.saturating_sub(prev.0);
            let di = cur.1.saturating_sub(prev.1);
            let cpu = if dt > 0 { ((dt.saturating_sub(di)) as f64 / dt as f64) * 100.0 } else { 0.0 };
            *pc.borrow_mut() = cur;
            let (rg, rp) = read_ram_sys();
            let (acc, fgc) = read_cockpit_palette();
            let cur_mtime = std::fs::metadata(&colors_watch).and_then(|m| m.modified()).ok();
            if cur_mtime != *last_mtime.borrow() {
                *last_mtime.borrow_mut() = cur_mtime;
                prov_reload.load_from_string(&css_tpl);
            }
            let mut st = ws.borrow_mut();
            st.cpu_pct = cpu;
            st.ram_used_g = rg;
            st.ram_pct = rp;
            st.temp_c = read_temp_sys();
            st.accent = acc;
            st.fg = fgc;
            drop(st);
            da.queue_draw();
            ControlFlow::Continue
        });
    }
    root.set_center_widget(Some(&wing));

    // -------------------------------------------------------------------------
    // BLOCO 4 (Ponta Inferior Direita): Status Vital (Volume + Rede + Notificações)
    // -------------------------------------------------------------------------
    let right_island = GtkBox::new(Orientation::Horizontal, 4);
    right_island.add_css_class("cockpit-island");

    // 1. Volume Widget with scroll to change and click for mute / pavucontrol
    let vol_box = GtkBox::new(Orientation::Horizontal, 5);
    vol_box.add_css_class("cockpit-chip");

    let vol_icon = Label::new(Some("󰕾"));
    vol_icon.add_css_class("cockpit-accent");
    let vol_label = Label::new(Some("100%"));
    vol_label.add_css_class("cockpit-label");

    vol_box.append(&vol_icon);
    vol_box.append(&vol_label);

    let vol_lbl_clone = vol_label.clone();
    let vol_ico_clone = vol_icon.clone();
    let update_vol_ui = move || {
        let (vol, muted) = get_system_volume();
        if muted {
            vol_ico_clone.set_text("󰝟");
            vol_lbl_clone.set_text("MUTED");
        } else {
            let ico = if vol > 65 {
                "󰕾"
            } else if vol > 25 {
                "󰖀"
            } else {
                "󰕿"
            };
            vol_ico_clone.set_text(ico);
            vol_lbl_clone.set_text(&format!("{}%", vol));
        }
        ControlFlow::Continue
    };
    update_vol_ui();

    let scroll = EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);
    let vol_timer_refresh = vol_label.clone();
    let vol_ico_refresh = vol_icon.clone();
    scroll.connect_scroll(move |_, _, dy| {
        if dy < 0.0 {
            adjust_volume(5);
        } else if dy > 0.0 {
            adjust_volume(-5);
        }
        let (v, m) = get_system_volume();
        if m {
            vol_ico_refresh.set_text("󰝟");
            vol_timer_refresh.set_text("MUTED");
        } else {
            vol_ico_refresh.set_text(if v > 65 {
                "󰕾"
            } else if v > 25 {
                "󰖀"
            } else {
                "󰕿"
            });
            vol_timer_refresh.set_text(&format!("{}%", v));
        }
        glib::Propagation::Stop
    });
    vol_box.add_controller(scroll);

    let click_vol = GestureClick::new();
    click_vol.connect_released(move |_, n_press, _, _| {
        if n_press == 1 {
            toggle_mute();
        } else if n_press >= 2 {
            let _ = Command::new("pavucontrol").spawn();
        }
    });
    vol_box.add_controller(click_vol);
    glib::timeout_add_local(std::time::Duration::from_millis(2500), update_vol_ui);

    // Separator 1
    let sep1 = Label::new(Some("│"));
    sep1.add_css_class("cockpit-sep");

    // 2. Network Widget
    let net_box = GtkBox::new(Orientation::Horizontal, 5);
    net_box.add_css_class("cockpit-chip");
    let net_icon = Label::new(Some("󰈀"));
    net_icon.add_css_class("cockpit-accent");
    let net_label = Label::new(Some("ETH"));
    net_label.add_css_class("cockpit-label");
    net_box.append(&net_icon);
    net_box.append(&net_label);

    let net_ico_clone = net_icon.clone();
    let net_lbl_clone = net_label.clone();
    let update_net_ui = move || {
        let (ico, text) = get_network_info();
        net_ico_clone.set_text(ico);
        net_lbl_clone.set_text(&text);
        ControlFlow::Continue
    };
    update_net_ui();
    glib::timeout_add_local(std::time::Duration::from_millis(5000), update_net_ui);

    // Separator 2
    let sep2 = Label::new(Some("│"));
    sep2.add_css_class("cockpit-sep");

    // 3. Notifications Button
    let notif_box = GtkBox::new(Orientation::Horizontal, 5);
    notif_box.add_css_class("cockpit-chip");
    let notif_icon = Label::new(Some("󰂚"));
    notif_icon.add_css_class("cockpit-accent");
    let notif_label = Label::new(Some("0"));
    notif_label.add_css_class("cockpit-label");
    notif_box.append(&notif_icon);
    notif_box.append(&notif_label);

    let notif_lbl_clone = notif_label.clone();
    let update_notif_ui = move || {
        let count = get_notification_count();
        notif_lbl_clone.set_text(&count.to_string());
        ControlFlow::Continue
    };
    update_notif_ui();
    glib::timeout_add_local(std::time::Duration::from_millis(3000), update_notif_ui);

    // CLICK NOTIFICATIONS: Toggle Notifications Popup & Populate
    let notif_win_toggle = notif_window.clone();
    let cal_win_close = cal_window.clone();
    let click_notif = GestureClick::new();
    click_notif.connect_released(move |_, _, _, _| {
        cal_win_close.set_visible(false);
        let cur_vis = notif_win_toggle.is_visible();
        if !cur_vis {
            populate_notifications();
            notif_win_toggle.set_visible(true);
        } else {
            notif_win_toggle.set_visible(false);
        }
    });
    notif_box.add_controller(click_notif);

    right_island.append(&vol_box);
    right_island.append(&sep1);
    right_island.append(&net_box);
    right_island.append(&sep2);
    right_island.append(&notif_box);

    root.set_end_widget(Some(&right_island));

    window.set_child(Some(&root));
    window.present();
}
