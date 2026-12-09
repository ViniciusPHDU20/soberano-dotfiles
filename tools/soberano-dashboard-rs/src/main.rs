mod cairo_art;
#[path = "../../soberano-theme-hud-rs/src/creative_fx.rs"]
mod creative_fx;
#[path = "../../soberano-theme-hud-rs/src/hermetic.rs"]
mod hermetic;
mod layouts;
mod metrics;
mod widgets;

use gtk4::glib;
use gtk4::graphene::Point;
use gtk4::prelude::*;
use gtk4::{gdk, Application, Box as GtkBox, CssProvider, EventControllerKey, GestureClick, Orientation, Window};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::RefCell;
use std::fs;
use std::io::Write;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use layouts::{anchor_shell, build_css, compose_dashboard, theme_meta, DashArchetype};
use metrics::{
    load_matugen_colors, read_active_preset_id, read_active_theme_id, read_cpu_pair,
    read_ram_gib, read_temp_c, read_uptime, refresh_hypr_snapshot, socket_path,
    start_aurora_spectrum_reader, LiveTelemetry, BANDS_LEN,
};
use widgets::{build_controls, LaunchCtx};

const APP_ID: &str = "org.soberano.dashboard";

fn build_ui(app: &Application, sock_path: PathBuf) {
    let theme_id = read_active_theme_id();
    let preset_id = read_active_preset_id();
    let meta = theme_meta(theme_id);
    let (colors_css, accent_hex, accent_rgb, fg_rgb) = load_matugen_colors();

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
    window.set_keyboard_mode(KeyboardMode::Exclusive);
    window.set_exclusive_zone(-1);
    window.set_namespace(Some("soberano-dashboard"));
    for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        window.set_anchor(edge, true);
    }

    let ctx = LaunchCtx {
        app: app.clone(),
        window: window.clone(),
        sock_path: sock_path.clone(),
    };

    let ctrl = build_controls(
        meta.icon_file,
        &accent_hex,
        &ctx,
        meta.archetype == DashArchetype::RetroTui,
    );

    let mut init_tel = LiveTelemetry {
        accent_rgb,
        fg_rgb,
        ..Default::default()
    };
    let (init_used, init_total) = read_ram_gib();
    init_tel.push_sample(0.0, init_used, init_total);
    init_tel.temp_c = read_temp_c();
    init_tel.uptime = read_uptime();
    refresh_hypr_snapshot(&mut init_tel);
    let telemetry = Rc::new(RefCell::new(init_tel));

    let (shell, hit_regions, canvases) = compose_dashboard(meta, &ctrl, &telemetry);
    anchor_shell(&shell, meta, preset_id);

    let prev_cpu = Rc::new(RefCell::new(read_cpu_pair()));
    let refresh_all = {
        let sc = ctrl.stat_cpu.clone();
        let sr = ctrl.stat_ram.clone();
        let st_lbl = ctrl.stat_tmp.clone();
        let su = ctrl.stat_up.clone();
        let tel_ref = Rc::clone(&telemetry);
        let prev_ref = Rc::clone(&prev_cpu);
        let cvs = canvases.clone();
        let sync_av = Rc::clone(&ctrl.sync_live_av);
        let sync_toggles = Rc::clone(&ctrl.sync_toggle_badges);
        Rc::new(move || {
            let (t, i) = read_cpu_pair();
            let (pt, pi) = *prev_ref.borrow();
            let dt = t.saturating_sub(pt);
            let di = i.saturating_sub(pi);
            let pct = if dt > 0 {
                ((dt.saturating_sub(di)) as f64 / dt as f64) * 100.0
            } else {
                0.0
            };
            *prev_ref.borrow_mut() = (t, i);

            let (used, total) = read_ram_gib();
            let tmp = read_temp_c();
            let up = read_uptime();

            sc.set_text(&format!("{pct:.0}%"));
            sr.set_text(&format!("{used:.1}/{total:.0}G"));
            st_lbl.set_text(
                &tmp.map(|c| format!("{c:.0}°C"))
                    .unwrap_or_else(|| "—".to_string()),
            );
            su.set_text(&up);

            {
                let mut tel = tel_ref.borrow_mut();
                tel.push_sample(pct, used, total);
                tel.temp_c = tmp;
                tel.uptime = up;
                refresh_hypr_snapshot(&mut tel);
            }
            for da in &cvs {
                da.queue_draw();
            }
            sync_av();
            sync_toggles();
        })
    };
    refresh_all();
    {
        let ra = Rc::clone(&refresh_all);
        glib::timeout_add_local_once(Duration::from_millis(160), move || ra());
    }
    {
        let ra = Rc::clone(&refresh_all);
        glib::timeout_add_local(Duration::from_millis(1500), move || {
            ra();
            glib::ControlFlow::Continue
        });
    }

    // Live PipeWire audio spectrum pump while AudioConsole or TapeDeck dashboard is open
    let audio_stop = Arc::new(AtomicBool::new(false));
    if matches!(meta.archetype, DashArchetype::AudioConsole | DashArchetype::TapeDeck)
        && !canvases.is_empty()
    {
        let audio_slot = Arc::new(Mutex::new(([0.0_f64; BANDS_LEN], 0.0_f64)));
        start_aurora_spectrum_reader(Arc::clone(&audio_stop), Arc::clone(&audio_slot));
        let tel_aud = Rc::clone(&telemetry);
        let da_aud = canvases[0].clone();
        let stop_chk = Arc::clone(&audio_stop);
        glib::timeout_add_local(Duration::from_millis(33), move || {
            if stop_chk.load(Ordering::Relaxed) {
                return glib::ControlFlow::Break;
            }
            if let Ok(guard) = audio_slot.try_lock() {
                let (bands, peak) = *guard;
                let prev_peak = tel_aud.borrow().audio_peak;
                if peak > 0.012 || prev_peak > 0.012 {
                    let mut tel = tel_aud.borrow_mut();
                    tel.audio_bands = bands;
                    tel.audio_peak = peak;
                    drop(tel);
                    da_aud.queue_draw();
                }
            }
            glib::ControlFlow::Continue
        });
    }

    let backdrop = GtkBox::new(Orientation::Vertical, 0);
    backdrop.add_css_class("dash-backdrop");
    backdrop.set_hexpand(true);
    backdrop.set_vexpand(true);
    backdrop.append(&shell);
    window.set_child(Some(&backdrop));

    let key_ctrl = EventControllerKey::new();
    {
        let c = ctx.clone();
        let st = Arc::clone(&audio_stop);
        key_ctrl.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                st.store(true, Ordering::Relaxed);
                c.close_only();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
    }
    window.add_controller(key_ctrl);

    let click_ctrl = GestureClick::new();
    click_ctrl.set_propagation_phase(gtk4::PropagationPhase::Bubble);
    {
        let c = ctx.clone();
        let st = Arc::clone(&audio_stop);
        let backdrop_ref = backdrop.clone();
        let regions = hit_regions;
        click_ctrl.connect_pressed(move |_, _, x, y| {
            let pt = Point::new(x as f32, y as f32);
            let inside_any = regions.iter().any(|w| {
                w.compute_bounds(&backdrop_ref)
                    .map(|b| b.contains_point(&pt))
                    .unwrap_or(false)
            });
            if !inside_any {
                st.store(true, Ordering::Relaxed);
                c.close_only();
            }
        });
    }
    backdrop.add_controller(click_ctrl);

    let st_close = Arc::clone(&audio_stop);
    window.connect_close_request(move |_| {
        st_close.store(true, Ordering::Relaxed);
        glib::Propagation::Proceed
    });

    if let Ok(listener) = UnixListener::bind(&sock_path) {
        let sock_clone = sock_path.clone();
        let st_sock = Arc::clone(&audio_stop);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if stream.is_ok() {
                    st_sock.store(true, Ordering::Relaxed);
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
    ctrl.btn_theme.grab_focus();
}

fn main() -> glib::ExitCode {
    if std::env::args().any(|a| a == "--help" || a == "-h") {
        println!("soberano-dashboard-rs — Adaptive GTK4 Dashboard Menu for Soberano (Desktop Wayland em Rust)");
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
