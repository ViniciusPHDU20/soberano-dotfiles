use gtk4::prelude::*;
use gtk4::{
    gdk, glib, graphene::Point, Application, Box as GtkBox, Button, CheckButton, CssProvider,
    EventControllerKey, GestureClick, Label, Orientation, Window,
};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::RefCell;
use std::fs;
use std::io::Write;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::mpsc;

const APP_ID: &str = "org.soberano.sysup";

#[derive(Clone, Copy, PartialEq, Eq)]
enum UpdateMode {
    Fast,
    Aur,
    Source,
}

impl UpdateMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Fast => "fast",
            Self::Aur => "aur",
            Self::Source => "source",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RebuildScope {
    Desktop,
    All,
}

impl RebuildScope {
    fn as_str(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::All => "all",
        }
    }
}

struct PendingStats {
    repo_count: usize,
    aur_count: usize,
    dot_count: usize,
}

fn socket_path() -> PathBuf {
    let dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(dir).join("soberano_sysup.sock")
}

fn load_system_conf() -> (UpdateMode, RebuildScope, String) {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let cfg_dir = std::env::var("XDG_CONFIG_HOME").unwrap_or_else(|_| format!("{home}/.config"));
    let path = Path::new(&cfg_dir).join("soberano/system.conf");
    let mut mode = UpdateMode::Fast;
    let mut scope = RebuildScope::Desktop;
    let mut cpu_info = format!("{} • {} threads", std::env::consts::ARCH, num_cpus_fallback());

    if let Ok(raw) = fs::read_to_string(path) {
        let mut cpu_arch = String::new();
        let mut safe_jobs = String::new();
        let mut profile = String::new();
        for line in raw.lines() {
            let clean = line.trim();
            if clean.starts_with('#') || clean.is_empty() {
                continue;
            }
            if let Some((k, v)) = clean.split_once('=') {
                let val = v.trim().trim_matches('"');
                match k.trim() {
                    "SYSUP_DEFAULT_MODE" => {
                        mode = match val {
                            "aur" => UpdateMode::Aur,
                            "source" => UpdateMode::Source,
                            _ => UpdateMode::Fast,
                        };
                    }
                    "SYSUP_REBUILD_SCOPE" => {
                        scope = if val == "all" {
                            RebuildScope::All
                        } else {
                            RebuildScope::Desktop
                        };
                    }
                    "CPU_ARCH" => cpu_arch = val.to_string(),
                    "SAFE_JOBS" => safe_jobs = val.to_string(),
                    "INSTALL_PROFILE" => profile = val.to_uppercase(),
                    _ => {}
                }
            }
        }
        if !cpu_arch.is_empty() {
            let jobs_part = if safe_jobs.is_empty() {
                String::new()
            } else {
                format!(" • -j{safe_jobs}")
            };
            let prof_part = if profile.is_empty() {
                String::new()
            } else {
                format!(" • Perfil {profile}")
            };
            cpu_info = format!("{}{jobs_part}{prof_part}", cpu_arch);
        }
    }
    (mode, scope, cpu_info)
}

fn num_cpus_fallback() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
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

fn load_matugen_css() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let gtk_colors = Path::new(&home).join(".config/gtk-4.0/colors.css");
    if let Ok(content) = fs::read_to_string(&gtk_colors) {
        if !content.trim().is_empty() {
            return content;
        }
    }
    let lua_colors = Path::new(&home).join("dotfiles/config/hypr/config/colors_dynamic.lua");
    let mut accent = "#96cdf8".to_string();
    let mut bg = "#101417".to_string();
    if let Ok(lua) = fs::read_to_string(lua_colors) {
        for line in lua.lines() {
            if line.contains("DYNAMIC_ACTIVE_1") {
                if let Some(h) = extract_rgba_hex(line) {
                    accent = h;
                }
            } else if line.contains("DYNAMIC_SURFACE") {
                if let Some(h) = extract_rgba_hex(line) {
                    bg = h;
                }
            }
        }
    }
    format!(
        "@define-color accent_color {accent};\n\
         @define-color accent_fg_color {bg};\n\
         @define-color window_bg_color {bg};\n\
         @define-color window_fg_color #e0e3e8;\n\
         @define-color card_bg_color #24292e;\n\
         @define-color destructive_color #ffb4ab;\n"
    )
}

fn build_css() -> String {
    let colors = load_matugen_css();
    let st = soberano_theme_style::ThemeUiStyle::active();
    let shell_bg = st.shell_bg_css("@window_bg_color");
    let shell_border = st.shell_border_css("@accent_color", "@window_fg_color");
    let texture = st.texture_css(".sysup-shell", ".sysup-stats, button.mode-btn");
    let entry_sb = st.entry_and_scrollbar_css("@accent_color", "@window_fg_color");
    format!(
        "{colors}
        window {{
            background-color: transparent;
        }}
        .sysup-backdrop {{
            background-color: rgba(6, 8, 12, 0.44);
        }}
        .sysup-shell {{
            background-color: {shell_bg};
            border: {shell_bw}px solid {shell_border};
            border-radius: {shell_radius}px;
            padding: 20px;
            box-shadow: 0 22px 52px rgba(0, 0, 0, 0.58);
            font-family: {font_family};
        }}
        .sysup-title {{
            font-size: 16px;
            font-weight: 800;
            color: @accent_color;
            text-transform: {title_transform};
            letter-spacing: {letter_spacing};
        }}
        .sysup-sub {{
            font-size: 11.5px;
            color: alpha(@window_fg_color, 0.68);
        }}
        .sysup-stats {{
            background-color: alpha(@card_bg_color, 0.55);
            border: 1px solid alpha(@window_fg_color, 0.10);
            border-radius: {card_radius}px;
            padding: 10px 12px;
        }}
        .sysup-stat-val {{
            font-size: 14px;
            font-weight: 800;
            color: @accent_color;
        }}
        .sysup-stat-lbl {{
            font-size: 10.5px;
            color: alpha(@window_fg_color, 0.65);
        }}
        button.mode-btn, .mode-btn {{
            background-image: none;
            background-color: alpha(@card_bg_color, 0.52);
            border: 1px solid alpha(@window_fg_color, 0.12);
            border-radius: {card_radius}px;
            padding: 10px 12px;
            box-shadow: none;
        }}
        button.mode-btn:hover, .mode-btn:hover {{
            border-color: alpha(@accent_color, 0.65);
        }}
        button.mode-btn.selected, .mode-btn.selected {{
            background-image: none;
            background-color: alpha(@accent_color, 0.16);
            border: 1px solid @accent_color;
        }}
        .mode-title {{
            font-size: 13px;
            font-weight: 800;
            color: @window_fg_color;
        }}
        .mode-time {{
            font-size: 11px;
            font-weight: 700;
            color: @accent_color;
        }}
        .mode-desc {{
            font-size: 11px;
            color: alpha(@window_fg_color, 0.72);
        }}
        button.scope-btn, .scope-btn {{
            background-image: none;
            background-color: alpha(@card_bg_color, 0.65);
            border: 1px solid alpha(@window_fg_color, 0.14);
            border-radius: {control_radius}px;
            padding: 6px 12px;
            font-size: 11.5px;
            font-weight: 700;
            color: alpha(@window_fg_color, 0.78);
            box-shadow: none;
        }}
        button.scope-btn.selected, .scope-btn.selected {{
            background-image: none;
            background-color: @accent_color;
            color: @accent_fg_color;
            border-color: @accent_color;
        }}
        button.action-cancel, .action-cancel {{
            background-image: none;
            background-color: alpha(@card_bg_color, 0.7);
            border: 1px solid alpha(@window_fg_color, 0.14);
            border-radius: {control_radius}px;
            padding: 8px 14px;
            font-weight: 700;
            color: @window_fg_color;
            box-shadow: none;
        }}
        button.action-start, .action-start {{
            background-image: none;
            background-color: @accent_color;
            border: 1px solid @accent_color;
            border-radius: {control_radius}px;
            padding: 8px 16px;
            font-weight: 800;
            color: @accent_fg_color;
            box-shadow: none;
        }}
        {texture}
        {entry_sb}
        ",
        shell_bw = st.shell_bw,
        shell_radius = st.shell_radius,
        font_family = st.font_family,
        title_transform = st.title_transform,
        letter_spacing = st.letter_spacing,
        card_radius = st.card_radius,
        control_radius = st.control_radius,
    )
}

fn fetch_pending_counts() -> PendingStats {
    let repo_count = Command::new("checkupdates")
        .output()
        .or_else(|_| Command::new("pacman").arg("-Qu").output())
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter(|l| !l.trim().is_empty())
                .count()
        })
        .unwrap_or(0);

    let aur_count = Command::new("yay")
        .arg("-Qua")
        .output()
        .or_else(|_| Command::new("paru").arg("-Qua").output())
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter(|l| !l.trim().is_empty())
                .count()
        })
        .unwrap_or(0);

    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let dot_dir = format!("{home}/dotfiles");
    let dot_count = Command::new("git")
        .args(["-C", &dot_dir, "rev-list", "--count", "HEAD..@{u}"])
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .trim()
                .parse::<usize>()
                .unwrap_or(0)
        })
        .unwrap_or(0);

    PendingStats {
        repo_count,
        aur_count,
        dot_count,
    }
}

fn launch_update_terminal(mode: UpdateMode, scope: RebuildScope, save_default: bool) {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let save_flag = if save_default { "--save-default" } else { "" };
    let cmd = format!(
        "\"{home}/dotfiles/scripts/soberano-sysup-run.sh\" --mode {} --scope {} {}; echo ''; read -n1 -r -p 'Pressione qualquer tecla para fechar...'",
        mode.as_str(),
        scope.as_str(),
        save_flag
    );
    let _ = Command::new("kitty")
        .args(["--class", "float_monitor", "--title", "Soberano SysUp", "-e", "bash", "-lc", &cmd])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn run_cli() -> glib::ExitCode {
    let (def_mode, def_scope, cpu_info) = load_system_conf();
    let stats = fetch_pending_counts();
    println!("=== Soberano Central de Atualização & Compilação ===");
    println!("Hardware: {cpu_info}");
    println!(
        "Pendentes: {} oficiais | {} AUR | {} dotfiles\n",
        stats.repo_count, stats.aur_count, stats.dot_count
    );
    println!("Escolha o modo:");
    println!("  [1] Rápido (pacman -Syu binário + AUR + dotfiles)");
    println!("  [2] Híbrido Nativo (AUR + 10 tools Rust compilados para sua CPU)");
    println!("  [3] Compilação Máxima (Source ABS/PKGBUILD + AUR + Rust -march=native)");
    print!("Opção [padrão {}]: ", def_mode.as_str());
    let _ = std::io::stdout().flush();

    let mut input = String::new();
    let _ = std::io::stdin().read_line(&mut input);
    let mode = match input.trim() {
        "1" | "fast" => UpdateMode::Fast,
        "2" | "aur" => UpdateMode::Aur,
        "3" | "source" => UpdateMode::Source,
        _ => def_mode,
    };

    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let script = format!("{home}/dotfiles/scripts/soberano-sysup-run.sh");
    let status = Command::new(&script)
        .args(["--mode", mode.as_str(), "--scope", def_scope.as_str()])
        .status();
    match status {
        Ok(s) if s.success() => glib::ExitCode::SUCCESS,
        _ => glib::ExitCode::FAILURE,
    }
}

fn build_ui(app: &Application, sock_path: PathBuf) {
    if let Some(settings) = gtk4::Settings::default() {
        settings.set_gtk_application_prefer_dark_theme(true);
    }
    let (init_mode, init_scope, cpu_info) = load_system_conf();

    let provider = CssProvider::new();
    provider.load_from_string(&build_css());
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_USER,
        );
    }

    let window = Window::builder()
        .application(app)
        .title("Soberano SysUp — Atualização & Compilação")
        .build();
    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_keyboard_mode(KeyboardMode::OnDemand);
    window.set_exclusive_zone(-1);
    window.set_namespace(Some("soberano-sysup"));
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
    backdrop.add_css_class("sysup-backdrop");
    backdrop.set_hexpand(true);
    backdrop.set_vexpand(true);

    let shell = GtkBox::new(Orientation::Vertical, 12);
    shell.add_css_class("sysup-shell");
    shell.set_size_request(520, -1);
    shell.set_halign(gtk4::Align::Center);
    shell.set_valign(gtk4::Align::Center);
    shell.set_hexpand(true);
    shell.set_vexpand(true);

    // Header
    let hdr_box = GtkBox::new(Orientation::Vertical, 3);
    let title = Label::new(Some("󰚰  Atualização & Compilação do Sistema"));
    title.add_css_class("sysup-title");
    title.set_halign(gtk4::Align::Start);
    let sub = Label::new(Some(&format!("Alvo nativo: {cpu_info}")));
    sub.add_css_class("sysup-sub");
    sub.set_halign(gtk4::Align::Start);
    hdr_box.append(&title);
    hdr_box.append(&sub);
    shell.append(&hdr_box);

    // Pending Updates Summary Row
    let stats_row = GtkBox::new(Orientation::Horizontal, 8);
    stats_row.add_css_class("sysup-stats");
    stats_row.set_homogeneous(true);

    let make_stat = |label: &str| -> (GtkBox, Label) {
        let b = GtkBox::new(Orientation::Vertical, 1);
        let val = Label::new(Some("..."));
        val.add_css_class("sysup-stat-val");
        let lbl = Label::new(Some(label));
        lbl.add_css_class("sysup-stat-lbl");
        b.append(&val);
        b.append(&lbl);
        (b, val)
    };

    let (b_repo, l_repo) = make_stat("Pacotes Oficiais");
    let (b_aur, l_aur) = make_stat("Pacotes AUR");
    let (b_dot, l_dot) = make_stat("Dotfiles Git");
    stats_row.append(&b_repo);
    stats_row.append(&b_aur);
    stats_row.append(&b_dot);
    shell.append(&stats_row);

    // Fetch pending stats asynchronously on background thread
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(fetch_pending_counts());
    });
    {
        let l_repo = l_repo.clone();
        let l_aur = l_aur.clone();
        let l_dot = l_dot.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(80), move || {
            if let Ok(st) = rx.try_recv() {
                l_repo.set_text(&st.repo_count.to_string());
                l_aur.set_text(&st.aur_count.to_string());
                l_dot.set_text(&st.dot_count.to_string());
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        });
    }

    // Mode Selection Cards
    let selected_mode = Rc::new(RefCell::new(init_mode));
    let selected_scope = Rc::new(RefCell::new(init_scope));
    let mode_buttons: Rc<RefCell<Vec<(Button, UpdateMode)>>> = Rc::new(RefCell::new(Vec::new()));

    let mode_specs: &[(UpdateMode, &str, &str, &str)] = &[
        (
            UpdateMode::Fast,
            "⚡  Rápido (Binários + Dotfiles)",
            "1–2 min",
            "pacman -Syu + AUR padrão + sync do repositório e crates modificadas.",
        ),
        (
            UpdateMode::Aur,
            "󱘗  Híbrido Nativo (AUR + Tools Rust)",
            "5–15 min",
            "pacman -Syu + recompila Wayle, Matugen, AUR e todas as 14 tools Rust na sua CPU.",
        ),
        (
            UpdateMode::Source,
            "󰣇  Compilação Máxima (Gentoo-Style Source)",
            "15–45+ min",
            "Baixa PKGBUILDs oficiais (pkgctl) e compila atualizações via makepkg -march=native.",
        ),
    ];

    let scope_row = GtkBox::new(Orientation::Horizontal, 8);
    let scope_lbl = Label::new(Some("Escopo Source:"));
    scope_lbl.add_css_class("sysup-sub");
    scope_lbl.set_hexpand(true);
    scope_lbl.set_halign(gtk4::Align::Start);

    let btn_scope_desk = Button::with_label("Stack Desktop");
    btn_scope_desk.add_css_class("scope-btn");
    let btn_scope_all = Button::with_label("Todo o Sistema");
    btn_scope_all.add_css_class("scope-btn");
    scope_row.append(&scope_lbl);
    scope_row.append(&btn_scope_desk);
    scope_row.append(&btn_scope_all);

    let sync_ui_selection = {
        let selected_mode = Rc::clone(&selected_mode);
        let selected_scope = Rc::clone(&selected_scope);
        let mode_buttons = Rc::clone(&mode_buttons);
        let scope_row = scope_row.clone();
        let b_desk = btn_scope_desk.clone();
        let b_all = btn_scope_all.clone();
        Rc::new(move || {
            let cur_m = *selected_mode.borrow();
            for (btn, m) in mode_buttons.borrow().iter() {
                if *m == cur_m {
                    btn.add_css_class("selected");
                } else {
                    btn.remove_css_class("selected");
                }
            }
            scope_row.set_visible(cur_m == UpdateMode::Source);
            let cur_s = *selected_scope.borrow();
            if cur_s == RebuildScope::Desktop {
                b_desk.add_css_class("selected");
                b_all.remove_css_class("selected");
            } else {
                b_desk.remove_css_class("selected");
                b_all.add_css_class("selected");
            }
        })
    };

    for &(mode, title_txt, time_txt, desc_txt) in mode_specs {
        let btn = Button::new();
        btn.add_css_class("mode-btn");

        let box_in = GtkBox::new(Orientation::Vertical, 4);
        let top = GtkBox::new(Orientation::Horizontal, 8);
        let lbl_t = Label::new(Some(title_txt));
        lbl_t.add_css_class("mode-title");
        lbl_t.set_hexpand(true);
        lbl_t.set_halign(gtk4::Align::Start);
        let lbl_tm = Label::new(Some(time_txt));
        lbl_tm.add_css_class("mode-time");
        top.append(&lbl_t);
        top.append(&lbl_tm);

        let lbl_d = Label::new(Some(desc_txt));
        lbl_d.add_css_class("mode-desc");
        lbl_d.set_halign(gtk4::Align::Start);
        lbl_d.set_wrap(true);

        box_in.append(&top);
        box_in.append(&lbl_d);
        btn.set_child(Some(&box_in));

        {
            let sm = Rc::clone(&selected_mode);
            let sync = Rc::clone(&sync_ui_selection);
            btn.connect_clicked(move |_| {
                *sm.borrow_mut() = mode;
                sync();
            });
        }

        mode_buttons.borrow_mut().push((btn.clone(), mode));
        shell.append(&btn);
    }

    {
        let ss = Rc::clone(&selected_scope);
        let sync = Rc::clone(&sync_ui_selection);
        btn_scope_desk.connect_clicked(move |_| {
            *ss.borrow_mut() = RebuildScope::Desktop;
            sync();
        });
    }
    {
        let ss = Rc::clone(&selected_scope);
        let sync = Rc::clone(&sync_ui_selection);
        btn_scope_all.connect_clicked(move |_| {
            *ss.borrow_mut() = RebuildScope::All;
            sync();
        });
    }

    shell.append(&scope_row);
    sync_ui_selection();

    let save_chk = CheckButton::with_label("Salvar este modo como minha preferência padrão");
    save_chk.add_css_class("sysup-sub");
    shell.append(&save_chk);

    // Bottom Actions
    let actions = GtkBox::new(Orientation::Horizontal, 10);
    let spacer = GtkBox::new(Orientation::Horizontal, 0);
    spacer.set_hexpand(true);

    let btn_cancel = Button::with_label("Cancelar");
    btn_cancel.add_css_class("action-cancel");
    {
        let cw = Rc::clone(&close_window);
        btn_cancel.connect_clicked(move |_| cw());
    }

    let btn_start = Button::with_label("󰐊  Iniciar Atualização");
    btn_start.add_css_class("action-start");
    {
        let cw = Rc::clone(&close_window);
        let sm = Rc::clone(&selected_mode);
        let ss = Rc::clone(&selected_scope);
        let sc = save_chk.clone();
        btn_start.connect_clicked(move |_| {
            launch_update_terminal(*sm.borrow(), *ss.borrow(), sc.is_active());
            cw();
        });
    }

    actions.append(&spacer);
    actions.append(&btn_cancel);
    actions.append(&btn_start);
    shell.append(&actions);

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
        println!("soberano-sysup-rs — Native Update & Source Compilation Selector for Soberano (Desktop Wayland em Rust)");
        println!("Usage: soberano-sysup-rs [--cli|--help|--version]");
        return glib::ExitCode::SUCCESS;
    }
    if std::env::args().any(|a| a == "--version" || a == "-V") {
        println!("soberano-sysup-rs {}", env!("CARGO_PKG_VERSION"));
        return glib::ExitCode::SUCCESS;
    }
    if std::env::args().any(|a| a == "--cli") || std::env::var_os("WAYLAND_DISPLAY").is_none() {
        return run_cli();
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
