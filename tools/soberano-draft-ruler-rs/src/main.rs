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
use std::rc::Rc;

thread_local! {
    static UI_SLOT: RefCell<Option<(Rc<RefCell<DraftState>>, DrawingArea)>> = const { RefCell::new(None) };
}

const APP_ID: &str = "org.soberano.draft_ruler";
const RULER_HEIGHT: i32 = 27;
const SHEET_SIDE_MARGIN: i32 = 18;
const SHEET_TOP_MARGIN: i32 = 15;

#[derive(Clone, Debug, PartialEq)]
struct DraftState {
    mon_w: f64,
    mon_h: f64,
    mon_hz: i64,
    active_ws: i64,
    has_win: bool,
    win_rel_x: f64,
    win_y: i64,
    win_w: i64,
    win_h: i64,
    floating: bool,
    fullscreen: bool,
    win_class: String,
    accent: (f64, f64, f64),
}

impl Default for DraftState {
    fn default() -> Self {
        Self {
            mon_w: 1920.0,
            mon_h: 1080.0,
            mon_hz: 60,
            active_ws: 1,
            has_win: false,
            win_rel_x: 0.0,
            win_y: 0,
            win_w: 0,
            win_h: 0,
            floating: false,
            fullscreen: false,
            win_class: String::new(),
            accent: (0.655, 0.784, 1.0), // #a7c8ff fallback
        }
    }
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

fn load_accent_rgb() -> (f64, f64, f64) {
    let home = env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let gtk_colors = PathBuf::from(&home).join(".config/gtk-4.0/colors.css");
    if let Ok(txt) = fs::read_to_string(gtk_colors) {
        for line in txt.lines() {
            if let Some(rest) = line.strip_prefix("@define-color accent_color ") {
                if let Some(rgb) = parse_hex_rgb(rest.trim_end_matches(';')) {
                    return rgb;
                }
            }
        }
    }
    (0.655, 0.784, 1.0)
}

fn query_draft_state(dir: &std::path::Path) -> DraftState {
    let mut st = DraftState {
        accent: load_accent_rgb(),
        ..DraftState::default()
    };

    let monitors = query_hypr_json(dir, b"j/monitors");
    let win = query_hypr_json(dir, b"j/activewindow");

    let mut mon_x = 0.0_f64;
    if let Some(Value::Array(arr)) = monitors {
        let mon = arr
            .iter()
            .find(|m| m["focused"].as_bool() == Some(true))
            .or_else(|| arr.first());
        if let Some(m) = mon {
            mon_x = m["x"].as_f64().unwrap_or(0.0);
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

    if let Some(w) = win {
        if let (Some(at), Some(size)) = (w["at"].as_array(), w["size"].as_array()) {
            if at.len() >= 2 && size.len() >= 2 {
                let ax = at[0].as_f64().unwrap_or(0.0);
                let ay = at[1].as_i64().unwrap_or(0);
                let sw = size[0].as_i64().unwrap_or(0);
                let sh = size[1].as_i64().unwrap_or(0);
                if sw > 0 && sh > 0 {
                    st.has_win = true;
                    st.win_rel_x = ax - mon_x;
                    st.win_y = ay;
                    st.win_w = sw;
                    st.win_h = sh;
                    st.floating = w["floating"].as_bool().unwrap_or(false);
                    st.fullscreen = w["fullscreen"].as_i64().unwrap_or(0) != 0;
                    st.win_class = w["class"]
                        .as_str()
                        .unwrap_or("window")
                        .to_string();
                }
            }
        }
    }

    st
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
            | "monitoradded"
            | "monitorremoved"
            | "openlayer"
            | "closelayer"
            | "configreloaded"
    )
}

fn format_geo_json(st: &DraftState) -> String {
    let (text, tooltip) = if st.has_win && !st.fullscreen {
        let mode = if st.floating { "FLT" } else { "TIL" };
        let cls = if st.win_class.is_empty() {
            "WINDOW".to_string()
        } else {
            st.win_class.to_uppercase()
        };
        let t = format!(
            "{}×{} · Δ{},{} · {}",
            st.win_w,
            st.win_h,
            st.win_rel_x.round() as i64,
            st.win_y,
            mode
        );
        let tip = format!(
            "Viewport CAD: {} ({})\nDimensões: {} × {} px @ ({}, {})\nFolha {:02} · {}×{} @ {} Hz\nClique esq.: Floating/Tiling · Dir.: Overview",
            cls,
            mode,
            st.win_w,
            st.win_h,
            st.win_rel_x.round() as i64,
            st.win_y,
            st.active_ws.max(1),
            st.mon_w.round() as i64,
            st.mon_h.round() as i64,
            st.mon_hz
        );
        (t, tip)
    } else if st.has_win && st.fullscreen {
        let t = format!("{}×{} · FULL", st.mon_w.round() as i64, st.mon_h.round() as i64);
        let tip = format!(
            "Viewport Fullscreen: {} ({}×{} px)\nFolha {:02} @ {} Hz",
            st.win_class,
            st.mon_w.round() as i64,
            st.mon_h.round() as i64,
            st.active_ws.max(1),
            st.mon_hz
        );
        (t, tip)
    } else {
        let t = format!(
            "FL.{:02} · {}×{} · 1:1",
            st.active_ws.max(1),
            st.mon_w.round() as i64,
            st.mon_h.round() as i64
        );
        let tip = format!(
            "Prancha SOB-016 // Folha {:02}\nResolução: {}×{} px @ {} Hz\nEscala 1:1 · Clique dir.: Overview",
            st.active_ws.max(1),
            st.mon_w.round() as i64,
            st.mon_h.round() as i64,
            st.mon_hz
        );
        (t, tip)
    };

    serde_json::json!({ "text": text, "tooltip": tooltip }).to_string()
}

fn run_watch_geo() -> i32 {
    let Some(dir) = hypr_dir() else {
        println!(
            "{}",
            serde_json::json!({ "text": "▣ PRANCHA · 1:1", "tooltip": "Hyprland IPC indisponível" })
        );
        return 0;
    };

    let mut out = io::BufWriter::new(io::stdout());
    let mut prev = String::new();

    let emit = |buf: &mut io::BufWriter<io::Stdout>, last: &mut String, st: &DraftState| -> bool {
        let line = format_geo_json(st);
        if &line != last {
            if writeln!(buf, "{line}").is_err() || buf.flush().is_err() {
                return false;
            }
            *last = line;
        }
        true
    };

    if !emit(&mut out, &mut prev, &query_draft_state(&dir)) {
        return 0;
    }

    let Ok(stream) = UnixStream::connect(dir.join(".socket2.sock")) else {
        return 1;
    };
    let reader = BufReader::new(stream);
    for line in reader.lines().map_while(Result::ok) {
        if should_refresh_event(&line) {
            let st = query_draft_state(&dir);
            if !emit(&mut out, &mut prev, &st) {
                break;
            }
        }
    }
    0
}

fn draw_arrow_left(cr: &cairo::Context, x: f64, y: f64) {
    cr.move_to(x, y);
    cr.line_to(x + 6.0, y - 2.6);
    cr.line_to(x + 6.0, y + 2.6);
    cr.close_path();
    let _ = cr.fill();
}

fn draw_arrow_right(cr: &cairo::Context, x: f64, y: f64) {
    cr.move_to(x, y);
    cr.line_to(x - 6.0, y - 2.6);
    cr.line_to(x - 6.0, y + 2.6);
    cr.close_path();
    let _ = cr.fill();
}

fn draw_ruler(cr: &cairo::Context, width: i32, height: i32, st: &DraftState) {
    let w = width as f64;
    let h = height as f64;
    if w < 40.0 || h < 8.0 {
        return;
    }

    let (ar, ag, ab) = st.accent;
    cr.set_antialias(cairo::Antialias::Default);

    // Top calibrated datum baseline
    cr.set_source_rgba(ar, ag, ab, 0.40);
    cr.set_line_width(1.0);
    cr.move_to(0.0, 1.5);
    cr.line_to(w, 1.5);
    let _ = cr.stroke();

    // Pixel graduation ticks synced to true screen X coordinates
    let offset = SHEET_SIDE_MARGIN;
    let total_px = width + offset * 2;

    cr.select_font_face(
        "JetBrainsMono Nerd Font",
        cairo::FontSlant::Normal,
        cairo::FontWeight::Normal,
    );
    cr.set_font_size(8.0);

    let mut sx = ((offset + 9) / 10) * 10;
    while sx <= total_px - offset {
        let x = (sx - offset) as f64 + 0.5;
        if x >= 2.0 && x <= w - 2.0 {
            if sx % 100 == 0 {
                cr.set_source_rgba(ar, ag, ab, 0.56);
                cr.set_line_width(1.0);
                cr.move_to(x, 1.5);
                cr.line_to(x, 8.5);
                let _ = cr.stroke();

                let label = format!("{sx:04}");
                if let Ok(ext) = cr.text_extents(&label) {
                    if x - ext.width() * 0.5 > 4.0 && x + ext.width() * 0.5 < w - 4.0 {
                        cr.set_source_rgba(ar, ag, ab, 0.58);
                        cr.move_to(x - ext.width() * 0.5, 15.5);
                        let _ = cr.show_text(&label);
                        cr.new_path();
                    }
                }
            } else if sx % 50 == 0 {
                cr.set_source_rgba(ar, ag, ab, 0.38);
                cr.set_line_width(1.0);
                cr.move_to(x, 1.5);
                cr.line_to(x, 6.0);
                let _ = cr.stroke();
            } else {
                cr.set_source_rgba(ar, ag, ab, 0.22);
                cr.set_line_width(1.0);
                cr.move_to(x, 1.5);
                cr.line_to(x, 4.0);
                let _ = cr.stroke();
            }
        }
        sx += 10;
    }

    // Active window coordinate span bracket
    if st.has_win && !st.fullscreen && st.win_w > 0 {
        let mut x1 = st.win_rel_x - offset as f64;
        let mut x2 = x1 + st.win_w as f64;
        x1 = x1.clamp(0.5, w - 0.5);
        x2 = x2.clamp(0.5, w - 0.5);

        if x2 - x1 > 12.0 {
            // Soft cyanotype highlight band over the active span
            cr.set_source_rgba(ar, ag, ab, 0.11);
            cr.rectangle(x1, 1.5, x2 - x1, h - 1.5);
            let _ = cr.fill();

            // Left & right witness lines pointing down to the active window frame
            cr.set_source_rgba(0.91, 0.96, 1.0, 0.88);
            cr.set_line_width(1.2);
            cr.move_to(x1, 1.5);
            cr.line_to(x1, h);
            cr.move_to(x2, 1.5);
            cr.line_to(x2, h);
            let _ = cr.stroke();

            // CAD dimension line sitting neatly below the station numerals
            let dim_y = 22.0;
            cr.set_source_rgba(ar, ag, ab, 0.88);
            cr.set_line_width(1.0);

            let mode = if st.floating { "FLOAT" } else { "TILE" };
            let tag = if x2 - x1 >= 210.0 {
                format!("{} × {} px · {}", st.win_w, st.win_h, mode)
            } else {
                format!("{}px", st.win_w)
            };

            let mid_x = (x1 + x2) * 0.5;
            cr.select_font_face(
                "JetBrainsMono Nerd Font",
                cairo::FontSlant::Normal,
                cairo::FontWeight::Bold,
            );
            cr.set_font_size(9.2);

            if let Ok(ext) = cr.text_extents(&tag) {
                let pad = 6.0;
                let gap_half = ext.width() * 0.5 + pad;
                if x2 - x1 > ext.width() + 28.0 {
                    // Knockout backing around label tinted by active Matugen accent
                    cr.set_source_rgba(ar * 0.12, ag * 0.12, ab * 0.14, 0.90);
                    cr.rectangle(mid_x - gap_half, 16.5, gap_half * 2.0, 10.5);
                    let _ = cr.fill();

                    cr.set_source_rgba(ar, ag, ab, 0.90);
                    cr.move_to(x1 + 2.0, dim_y);
                    cr.line_to((mid_x - gap_half).max(x1 + 2.0), dim_y);
                    cr.move_to((mid_x + gap_half).min(x2 - 2.0), dim_y);
                    cr.line_to(x2 - 2.0, dim_y);
                    let _ = cr.stroke();

                    draw_arrow_left(cr, x1 + 1.0, dim_y);
                    draw_arrow_right(cr, x2 - 1.0, dim_y);

                    cr.set_source_rgba(0.93, 0.97, 1.0, 0.96);
                    cr.move_to(mid_x - ext.width() * 0.5, dim_y + 3.0);
                    let _ = cr.show_text(&tag);
                    cr.new_path();
                } else {
                    cr.set_source_rgba(ar, ag, ab, 0.85);
                    cr.move_to(x1 + 2.0, dim_y);
                    cr.line_to(x2 - 2.0, dim_y);
                    let _ = cr.stroke();
                }
            }
        }
    } else if !st.fullscreen {
        // Empty drafting sheet indicator centered cleanly below numerals
        let tag = format!(
            "SOB-016 // FOLHA {:02} · {}×{} · ESCALA 1:1",
            st.active_ws.max(1),
            st.mon_w.round() as i64,
            st.mon_h.round() as i64
        );
        cr.select_font_face(
            "JetBrainsMono Nerd Font",
            cairo::FontSlant::Normal,
            cairo::FontWeight::Bold,
        );
        cr.set_font_size(9.2);
        if let Ok(ext) = cr.text_extents(&tag) {
            let mid_x = w * 0.5;
            let pad = 8.0;
            cr.set_source_rgba(ar * 0.12, ag * 0.12, ab * 0.14, 0.88);
            cr.rectangle(
                mid_x - ext.width() * 0.5 - pad,
                16.0,
                ext.width() + pad * 2.0,
                11.0,
            );
            let _ = cr.fill();

            cr.set_source_rgba(0.91, 0.96, 1.0, 0.92);
            cr.move_to(mid_x - ext.width() * 0.5, 24.5);
            let _ = cr.show_text(&tag);
            cr.new_path();
        }
    }
}

fn build_ui(app: &Application) {
    let window = Window::builder()
        .application(app)
        .title("Soberano Draft Ruler")
        .build();

    window.init_layer_shell();
    window.set_layer(Layer::Top);
    window.set_keyboard_mode(KeyboardMode::None);
    window.set_namespace(Some("soberano-draft-ruler"));
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Left, true);
    window.set_anchor(Edge::Right, true);
    window.set_anchor(Edge::Bottom, false);
    window.set_margin(Edge::Top, SHEET_TOP_MARGIN);
    window.set_margin(Edge::Left, SHEET_SIDE_MARGIN);
    window.set_margin(Edge::Right, SHEET_SIDE_MARGIN);
    window.auto_exclusive_zone_enable();

    let provider = CssProvider::new();
    provider.load_from_string("window { background-color: transparent; }");
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    // Pure overlay coordinate guide: do not swallow pointer clicks
    window.connect_realize(|w| {
        if let Some(surf) = w.surface() {
            let empty = cairo::Region::create();
            surf.set_input_region(Some(&empty));
        }
    });

    let dir = hypr_dir();
    let initial = dir
        .as_deref()
        .map(query_draft_state)
        .unwrap_or_default();
    let state = Rc::new(RefCell::new(initial));

    let area = DrawingArea::new();
    area.set_content_height(RULER_HEIGHT);
    area.set_hexpand(true);
    {
        let st_draw = Rc::clone(&state);
        area.set_draw_func(move |_da, cr, width, height| {
            draw_ruler(cr, width, height, &st_draw.borrow());
        });
    }

    window.set_child(Some(&area));
    window.present();

    if let Some(hypr) = dir.clone() {
        let st_boot = Rc::clone(&state);
        let da_boot = area.clone();
        glib::timeout_add_local_once(std::time::Duration::from_millis(180), move || {
            let next = query_draft_state(&hypr);
            let mut cur = st_boot.borrow_mut();
            if *cur != next {
                *cur = next;
                da_boot.queue_draw();
            }
        });
    }

    // Periodic Matugen palette refresh so live wallpaper swaps recolor the ruler immediately
    {
        let st_pal = Rc::clone(&state);
        let da_pal = area.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(2000), move || {
            let acc = load_accent_rgb();
            let mut cur = st_pal.borrow_mut();
            if cur.accent != acc {
                cur.accent = acc;
                da_pal.queue_draw();
            }
            glib::ControlFlow::Continue
        });
    }

    UI_SLOT.with(|slot| {
        *slot.borrow_mut() = Some((Rc::clone(&state), area.clone()));
    });

    if let Some(hypr) = dir {
        std::thread::spawn(move || {
            let Ok(stream) = UnixStream::connect(hypr.join(".socket2.sock")) else {
                return;
            };
            let reader = BufReader::new(stream);
            for line in reader.lines().map_while(Result::ok) {
                if should_refresh_event(&line) {
                    let next = query_draft_state(&hypr);
                    glib::MainContext::default().invoke(move || {
                        UI_SLOT.with(|slot| {
                            if let Some((st_ui, da_ui)) = slot.borrow().as_ref() {
                                let mut cur = st_ui.borrow_mut();
                                if *cur != next {
                                    *cur = next;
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

fn main() -> glib::ExitCode {
    if env::args().any(|a| a == "--help" || a == "-h") {
        println!("soberano-draft-ruler-rs [--watch-geo]");
        return glib::ExitCode::SUCCESS;
    }
    if env::args().any(|a| a == "--watch-geo") {
        let code = run_watch_geo();
        std::process::exit(code);
    }
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run_with_args(&Vec::<String>::new())
}
