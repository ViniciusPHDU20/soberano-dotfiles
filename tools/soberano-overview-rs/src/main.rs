// ==============================================================================
// Soberano Overview (Rust)
// Overlay de workspaces em GTK4 + layer-shell, paleta vinda do cache Matugen.
//
//   soberano-overview-rs            # daemon residente (socket em $XDG_RUNTIME_DIR)
//   soberano-overview-rs --toggle   # mostra/esconde a instância em execução
//
// Esc ou Enter fecham. Clique num workspace troca para ele.
// ==============================================================================

use gtk4::gdk;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, CssProvider, EventControllerKey,
    GestureClick, Grid, Label, Orientation, STYLE_PROVIDER_PRIORITY_APPLICATION,
};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use serde_json::Value;
use std::env;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

const APP_ID: &str = "org.soberano.overview";
const COLUMNS: i64 = 5;
const ROWS: i64 = 2;
const TILE_SCALE: f64 = 0.16;

fn socket_path() -> PathBuf {
    let runtime = env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/run/user/1000".to_string());
    PathBuf::from(runtime).join("soberano-overview-rs.sock")
}

fn hypr_request(command: &str) -> Option<String> {
    let signature = env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;
    let runtime = env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/run/user/1000".to_string());
    let candidates = [
        format!("{runtime}/hypr/{signature}/.socket.sock"),
        format!("/tmp/hypr/{signature}/.socket.sock"),
    ];

    for path in candidates {
        if let Ok(mut stream) = UnixStream::connect(path) {
            if stream.write_all(command.as_bytes()).is_err() {
                continue;
            }
            let mut out = String::new();
            if stream.read_to_string(&mut out).is_ok() {
                return Some(out);
            }
        }
    }
    None
}

fn hypr_json(command: &str) -> Option<Value> {
    hypr_request(command).and_then(|raw| serde_json::from_str(&raw).ok())
}

fn dispatch(command: &str) {
    let _ = hypr_request(command);
}

struct Palette {
    background: String,
    surface_low: String,
    surface: String,
    outline: String,
    on_surface: String,
    primary: String,
}

fn load_palette() -> Palette {
    let home = env::var("HOME").unwrap_or_default();
    let path = format!("{home}/.cache/wayle/matugen-colors.json");
    let data: Value = std::fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or(Value::Null);

    let pick = |token: &str, fallback: &str| -> String {
        data["colors"][token]["default"]["color"]
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| fallback.to_string())
    };

    Palette {
        background: pick("background", "#141313"),
        surface_low: pick("surface_container_low", "#1c1c1b"),
        surface: pick("surface_container", "#212020"),
        outline: pick("outline_variant", "#444748"),
        on_surface: pick("on_surface", "#e5e2e1"),
        primary: pick("primary", "#c7c6c6"),
    }
}

fn rgba(hex: &str, alpha: f64) -> String {
    let clean = hex.trim_start_matches('#');
    if clean.len() < 6 {
        return format!("rgba(200,200,200,{alpha})");
    }
    let channel = |range: std::ops::Range<usize>| {
        u8::from_str_radix(&clean[range], 16).unwrap_or(200)
    };
    format!(
        "rgba({},{},{},{alpha})",
        channel(0..2),
        channel(2..4),
        channel(4..6)
    )
}

fn stylesheet(palette: &Palette) -> String {
    format!(
        r#"
window {{ background: transparent; }}
.panel {{
    background: {background};
    border: 1px solid {outline};
    border-radius: 24px;
}}
.tile {{
    background: {surface_low};
    border: 1px solid {outline_soft};
    border-radius: 14px;
}}
.tile.active {{
    background: {primary_soft};
    border: 2px solid {primary};
}}
.num {{
    color: {on_surface_dim};
    font-family: sans-serif;
    font-size: 42px;
    font-weight: 600;
}}
.tile.active .num {{ color: {on_surface_soft}; }}
.chip {{
    background: {surface};
    border-radius: 8px;
}}
.chip label {{
    color: {on_surface};
    font-family: sans-serif;
    font-size: 12px;
}}
"#,
        background = palette.background,
        surface_low = palette.surface_low,
        surface = palette.surface,
        outline = palette.outline,
        outline_soft = rgba(&palette.outline, 0.55),
        primary = palette.primary,
        primary_soft = rgba(&palette.primary, 0.07),
        on_surface = palette.on_surface,
        on_surface_dim = rgba(&palette.on_surface, 0.18),
        on_surface_soft = rgba(&palette.on_surface, 0.55),
    )
}

struct Snapshot {
    active: i64,
    tile_width: i32,
    tile_height: i32,
    windows: Vec<(i64, String)>,
}

fn read_snapshot() -> Snapshot {
    let monitors = hypr_json("j/monitors").unwrap_or(Value::Array(Vec::new()));
    let focused = monitors
        .as_array()
        .and_then(|list| list.iter().find(|m| m["focused"].as_bool().unwrap_or(false)))
        .cloned()
        .unwrap_or(Value::Null);

    let scale = focused["scale"].as_f64().unwrap_or(1.0).max(0.1);
    let width = focused["width"].as_f64().unwrap_or(1920.0) / scale;
    let height = focused["height"].as_f64().unwrap_or(1080.0) / scale;

    let active = focused["activeWorkspace"]["id"].as_i64().unwrap_or(1);

    let clients = hypr_json("j/clients").unwrap_or(Value::Array(Vec::new()));
    let mut windows = Vec::new();
    if let Some(list) = clients.as_array() {
        for client in list {
            let workspace = client["workspace"]["id"].as_i64().unwrap_or(0);
            if workspace < 1 || workspace > COLUMNS * ROWS {
                continue;
            }
            let class = client["class"].as_str().unwrap_or("janela");
            let title = client["title"].as_str().unwrap_or("");
            let mut label = String::from(class);
            if !title.is_empty() {
                let short: String = title.chars().take(32).collect();
                label.push_str(" · ");
                label.push_str(&short);
            }
            windows.push((workspace, label));
        }
    }

    Snapshot {
        active,
        tile_width: (width * TILE_SCALE) as i32,
        tile_height: (height * TILE_SCALE) as i32,
        windows,
    }
}

fn build_tile(workspace: i64, state: &Snapshot, window: &ApplicationWindow) -> GtkBox {
    let tile = GtkBox::new(Orientation::Vertical, 2);
    tile.add_css_class("tile");
    if workspace == state.active {
        tile.add_css_class("active");
    }
    tile.set_size_request(state.tile_width, state.tile_height);
    tile.set_hexpand(false);
    tile.set_vexpand(false);

    let number = Label::new(Some(&workspace.to_string()));
    number.add_css_class("num");
    number.set_vexpand(true);
    number.set_halign(Align::Center);
    number.set_valign(Align::Center);
    tile.append(&number);

    let chips = GtkBox::new(Orientation::Vertical, 4);
    chips.set_margin_start(10);
    chips.set_margin_end(10);
    chips.set_margin_bottom(10);
    chips.set_valign(Align::End);
    chips.set_halign(Align::Fill);

    let mut shown = 0;
    for (target, label) in &state.windows {
        if *target != workspace {
            continue;
        }
        if shown == 4 {
            let more = Label::new(Some("…"));
            more.add_css_class("chip");
            more.set_margin_start(6);
            more.set_margin_end(6);
            chips.append(&more);
            break;
        }
        let chip = GtkBox::new(Orientation::Horizontal, 0);
        chip.add_css_class("chip");
        chip.set_halign(Align::Start);
        let text = Label::new(Some(label));
        text.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        text.set_max_width_chars(30);
        text.set_margin_start(7);
        text.set_margin_end(7);
        text.set_margin_top(2);
        text.set_margin_bottom(2);
        chip.append(&text);
        chips.append(&chip);
        shown += 1;
    }

    tile.append(&chips);

    let click = GestureClick::new();
    let window = window.clone();
    click.connect_released(move |_, _, _, _| {
        dispatch(&format!("dispatch workspace {workspace}"));
        window.set_visible(false);
    });
    tile.add_controller(click);

    tile
}

fn refresh(panel: &GtkBox, window: &ApplicationWindow) {
    while let Some(child) = panel.first_child() {
        panel.remove(&child);
    }

    let state = read_snapshot();
    let grid = Grid::new();
    grid.set_column_spacing(10);
    grid.set_row_spacing(10);
    grid.set_margin_top(14);
    grid.set_margin_bottom(14);
    grid.set_margin_start(14);
    grid.set_margin_end(14);

    for row in 0..ROWS {
        for column in 0..COLUMNS {
            let workspace = row * COLUMNS + column + 1;
            let tile = build_tile(workspace, &state, window);
            grid.attach(&tile, column as i32, row as i32, 1, 1);
        }
    }

    panel.append(&grid);
}

fn listen_for_toggle(sender: mpsc::Sender<()>) {
    std::thread::spawn(move || {
        let path = socket_path();
        let _ = std::fs::remove_file(&path);
        let listener = match UnixListener::bind(&path) {
            Ok(listener) => listener,
            Err(_) => return,
        };
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut command = String::new();
            if stream.read_to_string(&mut command).is_ok() && command.trim() == "toggle" {
                if sender.send(()).is_err() {
                    break;
                }
            }
        }
    });
}

fn build_ui(app: &Application) {
    let palette = load_palette();
    let provider = CssProvider::new();
    provider.load_from_string(&stylesheet(&palette));
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Soberano Overview")
        .build();

    window.init_layer_shell();
    window.set_namespace(Some("soberano-overview-rs"));
    window.set_layer(Layer::Overlay);
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Bottom, true);
    window.set_anchor(Edge::Left, true);
    window.set_anchor(Edge::Right, true);
    window.set_exclusive_zone(-1);
    window.set_keyboard_mode(KeyboardMode::Exclusive);

    let panel = GtkBox::new(Orientation::Vertical, 0);
    panel.add_css_class("panel");
    panel.set_halign(Align::Center);
    panel.set_valign(Align::Center);
    window.set_child(Some(&panel));

    let keys = EventControllerKey::new();
    let window_for_keys = window.clone();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape || key == gdk::Key::Return {
            window_for_keys.set_visible(false);
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    window.add_controller(keys);

    let (sender, receiver) = mpsc::channel::<()>();
    listen_for_toggle(sender);

    let window_for_toggle = window.clone();
    let panel_for_toggle = panel.clone();
    glib::timeout_add_local(Duration::from_millis(120), move || {
        while receiver.try_recv().is_ok() {
            if window_for_toggle.is_visible() {
                window_for_toggle.set_visible(false);
            } else {
                refresh(&panel_for_toggle, &window_for_toggle);
                window_for_toggle.present();
            }
        }
        glib::ControlFlow::Continue
    });
}

fn main() {
    if env::args().any(|argument| argument == "--toggle") {
        match UnixStream::connect(socket_path()) {
            Ok(mut stream) => {
                let _ = stream.write_all(b"toggle");
            }
            Err(_) => std::process::exit(1),
        }
        return;
    }

    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run_with_args(&["soberano-overview-rs"]);
}
