use gtk4::prelude::*;
use gtk4::{
    gdk, glib, graphene::Point, Application, Box as GtkBox, Button, CssProvider, EventControllerKey,
    GestureClick, Label, Orientation, ProgressBar, Window,
};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;
use std::fs;
use std::io::Write;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;

const APP_ID: &str = "org.soberano.hardwaremenu";

fn socket_path() -> PathBuf {
    let dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(dir).join("soberano_hw_menu.sock")
}

fn load_matugen_css() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/viniciusphdu".to_string());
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

    format!(
        "@define-color accent_color {accent};\n\
         @define-color accent_fg_color {bg};\n\
         @define-color window_bg_color {bg};\n\
         @define-color window_fg_color #e0e3e8;\n\
         @define-color card_bg_color #24292e;\n\
         @define-color headerbar_bg_color #1b2024;\n\
         @define-color destructive_color #ffb4ab;\n"
    )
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

fn build_css() -> String {
    let colors = load_matugen_css();
    format!(
        "{colors}
        window {{
            background-color: transparent;
        }}
        .hw-backdrop {{
            background-color: transparent;
        }}
        .hw-card {{
            background-color: alpha(@window_bg_color, 0.94);
            border: 1px solid alpha(@accent_color, 0.45);
            border-radius: 14px;
            padding: 16px;
            box-shadow: 0 16px 42px rgba(0, 0, 0, 0.52);
        }}
        .hw-header-title {{
            font-size: 13px;
            font-weight: 800;
            color: @accent_color;
            letter-spacing: 0.3px;
        }}
        .hw-header-sub {{
            font-size: 11px;
            color: alpha(@window_fg_color, 0.58);
        }}
        .hw-section {{
            background-color: alpha(@card_bg_color, 0.55);
            border: 1px solid alpha(@window_fg_color, 0.08);
            border-radius: 10px;
            padding: 10px 12px;
        }}
        .hw-label {{
            font-size: 12px;
            font-weight: 700;
            color: @window_fg_color;
        }}
        .hw-value {{
            font-size: 11.5px;
            font-weight: 600;
            color: @accent_color;
        }}
        .hw-sub {{
            font-size: 11px;
            color: alpha(@window_fg_color, 0.68);
        }}
        progressbar trough {{
            min-height: 7px;
            border-radius: 4px;
            background-color: alpha(@window_fg_color, 0.12);
        }}
        progressbar progress {{
            min-height: 7px;
            border-radius: 4px;
            background-color: @accent_color;
        }}
        .hw-proc-row {{
            padding: 3px 0px;
        }}
        .hw-proc-name {{
            font-size: 11.5px;
            font-weight: 600;
            color: alpha(@window_fg_color, 0.88);
        }}
        .hw-proc-cpu {{
            font-size: 11px;
            font-weight: 700;
            color: @accent_color;
        }}
        .hw-btn {{
            background-color: alpha(@card_bg_color, 0.85);
            border: 1px solid alpha(@accent_color, 0.35);
            border-radius: 9px;
            color: @window_fg_color;
            font-size: 12px;
            font-weight: 700;
            padding: 7px 10px;
        }}
        .hw-btn:hover {{
            background-color: @accent_color;
            color: @accent_fg_color;
            border-color: @accent_color;
        }}
        "
    )
}

#[derive(Default)]
struct CpuSample {
    total: u64,
    idle: u64,
    procs: HashMap<u32, (String, u64)>,
}

fn read_cpu_sample() -> CpuSample {
    let mut sample = CpuSample::default();

    if let Ok(stat) = fs::read_to_string("/proc/stat") {
        if let Some(first) = stat.lines().next() {
            let mut parts = first.split_whitespace();
            if parts.next() == Some("cpu") {
                let vals: Vec<u64> = parts.filter_map(|s| s.parse::<u64>().ok()).collect();
                let total: u64 = vals.iter().sum();
                let idle = vals.get(3).copied().unwrap_or(0) + vals.get(4).copied().unwrap_or(0);
                sample.total = total;
                sample.idle = idle;
            }
        }
    }

    if let Ok(entries) = fs::read_dir("/proc") {
        for entry in entries.flatten() {
            let file_name = entry.file_name();
            let Some(name_str) = file_name.to_str() else {
                continue;
            };
            let Ok(pid) = name_str.parse::<u32>() else {
                continue;
            };
            let stat_path = entry.path().join("stat");
            let Ok(content) = fs::read_to_string(&stat_path) else {
                continue;
            };
            let Some(rparen) = content.rfind(')') else {
                continue;
            };
            let lparen = content.find('(').unwrap_or(0);
            let comm = content[lparen + 1..rparen].to_string();
            let rest = &content[rparen + 1..];
            let fields: Vec<&str> = rest.split_whitespace().collect();
            // After "(comm)", index 0 is state (field 3), so utime is field 14 (idx 11), stime is field 15 (idx 12)
            if fields.len() > 12 {
                let utime: u64 = fields[11].parse().unwrap_or(0);
                let stime: u64 = fields[12].parse().unwrap_or(0);
                sample.procs.insert(pid, (comm, utime + stime));
            }
        }
    }

    sample
}

fn read_cpu_freq_ghz() -> f64 {
    if let Ok(cpuinfo) = fs::read_to_string("/proc/cpuinfo") {
        let mut sum = 0.0f64;
        let mut count = 0usize;
        for line in cpuinfo.lines() {
            if line.starts_with("cpu MHz") {
                if let Some(val_str) = line.split(':').nth(1) {
                    if let Ok(mhz) = val_str.trim().parse::<f64>() {
                        sum += mhz;
                        count += 1;
                    }
                }
            }
        }
        if count > 0 {
            return (sum / count as f64) / 1000.0;
        }
    }
    0.0
}

fn read_cpu_temp_c() -> Option<f64> {
    let preferred = ["k10temp", "coretemp", "zenpower", "amdgpu", "acpitz"];
    let mut best_priority = usize::MAX;
    let mut best_temp: Option<f64> = None;

    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        for entry in entries.flatten() {
            let dir = entry.path();
            let name = fs::read_to_string(dir.join("name"))
                .unwrap_or_default()
                .trim()
                .to_lowercase();
            let temp_raw = fs::read_to_string(dir.join("temp1_input")).ok();
            let Some(raw_str) = temp_raw else {
                continue;
            };
            let Ok(milli) = raw_str.trim().parse::<f64>() else {
                continue;
            };
            let temp_c = milli / 1000.0;
            if temp_c <= 0.0 || temp_c > 130.0 {
                continue;
            }
            let prio = preferred
                .iter()
                .position(|&p| name.contains(p))
                .unwrap_or(preferred.len());
            if prio < best_priority {
                best_priority = prio;
                best_temp = Some(temp_c);
            }
        }
    }
    best_temp
}

fn read_mem_gib() -> (f64, f64, f64) {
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
    if total_kb <= 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let used_kb = (total_kb - avail_kb).max(0.0);
    let pct = (used_kb / total_kb) * 100.0;
    let gib = 1024.0 * 1024.0;
    (used_kb / gib, total_kb / gib, pct)
}

fn read_disk_root_gib() -> (f64, f64, f64) {
    let c_path = CString::new("/").unwrap();
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statvfs(c_path.as_ptr(), &mut stat) };
    if rc != 0 || stat.f_blocks == 0 {
        return (0.0, 0.0, 0.0);
    }
    let block_size = stat.f_frsize as f64;
    let total_bytes = stat.f_blocks as f64 * block_size;
    let avail_bytes = stat.f_bavail as f64 * block_size;
    let used_bytes = (total_bytes - avail_bytes).max(0.0);
    let pct = if total_bytes > 0.0 {
        (used_bytes / total_bytes) * 100.0
    } else {
        0.0
    };
    let gib = 1024.0 * 1024.0 * 1024.0;
    (used_bytes / gib, total_bytes / gib, pct)
}

struct MetricsWidgets {
    cpu_val: Label,
    cpu_sub: Label,
    cpu_bar: ProgressBar,
    ram_val: Label,
    ram_bar: ProgressBar,
    disk_val: Label,
    disk_bar: ProgressBar,
    proc1_name: Label,
    proc1_cpu: Label,
    proc2_name: Label,
    proc2_cpu: Label,
}

fn update_metrics(widgets: &MetricsWidgets, prev_sample: &mut CpuSample, ncpus: f64) {
    let curr = read_cpu_sample();
    let d_total = curr.total.saturating_sub(prev_sample.total);
    let d_idle = curr.idle.saturating_sub(prev_sample.idle);
    let cpu_pct = if d_total > 0 {
        ((d_total.saturating_sub(d_idle)) as f64 / d_total as f64) * 100.0
    } else {
        0.0
    };

    let freq_ghz = read_cpu_freq_ghz();
    let temp_str = read_cpu_temp_c()
        .map(|t| format!("{t:.0}°C"))
        .unwrap_or_else(|| "—".to_string());

    widgets.cpu_val.set_text(&format!("{cpu_pct:.1}%"));
    widgets
        .cpu_sub
        .set_text(&format!("{freq_ghz:.2} GHz  •  {temp_str}"));
    widgets
        .cpu_bar
        .set_fraction((cpu_pct / 100.0).clamp(0.0, 1.0));

    let (ram_used, ram_total, ram_pct) = read_mem_gib();
    widgets
        .ram_val
        .set_text(&format!("{ram_used:.1} / {ram_total:.1} GiB ({ram_pct:.0}%)"));
    widgets
        .ram_bar
        .set_fraction((ram_pct / 100.0).clamp(0.0, 1.0));

    let (disk_used, disk_total, disk_pct) = read_disk_root_gib();
    widgets.disk_val.set_text(&format!(
        "{disk_used:.0} / {disk_total:.0} GiB ({disk_pct:.0}%)"
    ));
    widgets
        .disk_bar
        .set_fraction((disk_pct / 100.0).clamp(0.0, 1.0));

    if d_total > 0 {
        let my_pid = std::process::id();
        let mut proc_deltas: Vec<(&str, f64)> = curr
            .procs
            .iter()
            .filter_map(|(pid, (name, jiffies))| {
                if *pid == my_pid {
                    return None;
                }
                let prev_j = prev_sample.procs.get(pid).map(|p| p.1).unwrap_or(*jiffies);
                let dj = jiffies.saturating_sub(prev_j);
                if dj == 0 {
                    return None;
                }
                let pct = (dj as f64 / d_total as f64) * 100.0 * ncpus;
                Some((name.as_str(), pct))
            })
            .collect();

        proc_deltas.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        if let Some((name, pct)) = proc_deltas.first() {
            widgets.proc1_name.set_text(name);
            widgets.proc1_cpu.set_text(&format!("{pct:.1}%"));
        } else {
            widgets.proc1_name.set_text("Sistema em repouso");
            widgets.proc1_cpu.set_text("0.0%");
        }

        if let Some((name, pct)) = proc_deltas.get(1) {
            widgets.proc2_name.set_text(name);
            widgets.proc2_cpu.set_text(&format!("{pct:.1}%"));
        } else {
            widgets.proc2_name.set_text("—");
            widgets.proc2_cpu.set_text("");
        }
    }

    *prev_sample = curr;
}

fn spawn_detached(cmd: &str, args: &[&str]) {
    let _ = Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn build_ui(app: &Application, sock_path: PathBuf) {
    let provider = CssProvider::new();
    provider.load_from_string(&build_css());
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let window = Window::builder()
        .application(app)
        .title("Monitor de Hardware — Soberano")
        .build();
    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_keyboard_mode(KeyboardMode::OnDemand);
    window.set_exclusive_zone(-1);
    window.set_namespace(Some("soberano-hardware-menu"));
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
    backdrop.add_css_class("hw-backdrop");
    backdrop.set_hexpand(true);
    backdrop.set_vexpand(true);

    let card = GtkBox::new(Orientation::Vertical, 10);
    card.add_css_class("hw-card");
    card.set_size_request(336, -1);
    card.set_halign(gtk4::Align::End);
    card.set_valign(gtk4::Align::Start);
    card.set_margin_top(50);
    card.set_margin_end(220);

    // Header
    let hdr = GtkBox::new(Orientation::Horizontal, 8);
    let hdr_title = Label::new(Some("󰍛  Telemetria do Sistema"));
    hdr_title.add_css_class("hw-header-title");
    hdr_title.set_hexpand(true);
    hdr_title.set_halign(gtk4::Align::Start);
    let hdr_sub = Label::new(Some("1.2s"));
    hdr_sub.add_css_class("hw-header-sub");
    hdr.append(&hdr_title);
    hdr.append(&hdr_sub);
    card.append(&hdr);

    // Helper closure for metric blocks
    let make_bar = || {
        let pb = ProgressBar::new();
        pb.set_hexpand(true);
        pb
    };

    // CPU Section
    let cpu_box = GtkBox::new(Orientation::Vertical, 4);
    cpu_box.add_css_class("hw-section");
    let cpu_row = GtkBox::new(Orientation::Horizontal, 6);
    let cpu_lbl = Label::new(Some("󰻠  CPU"));
    cpu_lbl.add_css_class("hw-label");
    cpu_lbl.set_hexpand(true);
    cpu_lbl.set_halign(gtk4::Align::Start);
    let cpu_val = Label::new(Some("..."));
    cpu_val.add_css_class("hw-value");
    cpu_row.append(&cpu_lbl);
    cpu_row.append(&cpu_val);
    let cpu_sub = Label::new(Some("..."));
    cpu_sub.add_css_class("hw-sub");
    cpu_sub.set_halign(gtk4::Align::Start);
    let cpu_bar = make_bar();
    cpu_box.append(&cpu_row);
    cpu_box.append(&cpu_bar);
    cpu_box.append(&cpu_sub);
    card.append(&cpu_box);

    // RAM Section
    let ram_box = GtkBox::new(Orientation::Vertical, 4);
    ram_box.add_css_class("hw-section");
    let ram_row = GtkBox::new(Orientation::Horizontal, 6);
    let ram_lbl = Label::new(Some("󰍛  Memória RAM"));
    ram_lbl.add_css_class("hw-label");
    ram_lbl.set_hexpand(true);
    ram_lbl.set_halign(gtk4::Align::Start);
    let ram_val = Label::new(Some("..."));
    ram_val.add_css_class("hw-value");
    ram_row.append(&ram_lbl);
    ram_row.append(&ram_val);
    let ram_bar = make_bar();
    ram_box.append(&ram_row);
    ram_box.append(&ram_bar);
    card.append(&ram_box);

    // Disk Section
    let disk_box = GtkBox::new(Orientation::Vertical, 4);
    disk_box.add_css_class("hw-section");
    let disk_row = GtkBox::new(Orientation::Horizontal, 6);
    let disk_lbl = Label::new(Some("󰋊  Disco (/)"));
    disk_lbl.add_css_class("hw-label");
    disk_lbl.set_hexpand(true);
    disk_lbl.set_halign(gtk4::Align::Start);
    let disk_val = Label::new(Some("..."));
    disk_val.add_css_class("hw-value");
    disk_row.append(&disk_lbl);
    disk_row.append(&disk_val);
    let disk_bar = make_bar();
    disk_box.append(&disk_row);
    disk_box.append(&disk_bar);
    card.append(&disk_box);

    // Top 2 Processes Section
    let proc_box = GtkBox::new(Orientation::Vertical, 4);
    proc_box.add_css_class("hw-section");
    let proc_hdr = Label::new(Some("󰈸  Top Processos (CPU)"));
    proc_hdr.add_css_class("hw-label");
    proc_hdr.set_halign(gtk4::Align::Start);
    proc_box.append(&proc_hdr);

    let p1_row = GtkBox::new(Orientation::Horizontal, 6);
    p1_row.add_css_class("hw-proc-row");
    let proc1_name = Label::new(Some("..."));
    proc1_name.add_css_class("hw-proc-name");
    proc1_name.set_hexpand(true);
    proc1_name.set_halign(gtk4::Align::Start);
    let proc1_cpu = Label::new(Some(""));
    proc1_cpu.add_css_class("hw-proc-cpu");
    p1_row.append(&proc1_name);
    p1_row.append(&proc1_cpu);

    let p2_row = GtkBox::new(Orientation::Horizontal, 6);
    p2_row.add_css_class("hw-proc-row");
    let proc2_name = Label::new(Some("..."));
    proc2_name.add_css_class("hw-proc-name");
    proc2_name.set_hexpand(true);
    proc2_name.set_halign(gtk4::Align::Start);
    let proc2_cpu = Label::new(Some(""));
    proc2_cpu.add_css_class("hw-proc-cpu");
    p2_row.append(&proc2_name);
    p2_row.append(&proc2_cpu);

    proc_box.append(&p1_row);
    proc_box.append(&p2_row);
    card.append(&proc_box);

    // Footer Buttons
    let footer = GtkBox::new(Orientation::Horizontal, 8);
    footer.set_homogeneous(true);

    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/viniciusphdu".to_string());
    let btn_displays = Button::with_label("󰍹  Telas & Hz");
    btn_displays.add_css_class("hw-btn");
    {
        let cw = Rc::clone(&close_window);
        let home_c = home.clone();
        btn_displays.connect_clicked(move |_| {
            let bin = format!("{home_c}/dotfiles/scripts/display-picker-rs");
            spawn_detached(&bin, &[]);
            cw();
        });
    }

    let btn_update = Button::with_label("󰚰  Atualizar");
    btn_update.add_css_class("hw-btn");
    {
        let cw = Rc::clone(&close_window);
        let home_c = home.clone();
        btn_update.connect_clicked(move |_| {
            let sysup_bin = format!("{home_c}/dotfiles/scripts/soberano-sysup-rs");
            if Path::new(&sysup_bin).exists() {
                spawn_detached(&sysup_bin, &[]);
            } else {
                let script = format!(
                    "{home_c}/dotfiles/scripts/soberano-update.sh; echo ''; read -n1 -r -p 'Pressione qualquer tecla para fechar...'"
                );
                spawn_detached("kitty", &["--class", "float_monitor", "-e", "bash", "-lc", &script]);
            }
            cw();
        });
    }

    footer.append(&btn_displays);
    footer.append(&btn_update);
    card.append(&footer);

    // Initial sample + fast 180ms first delta + 1200ms steady timer
    let ncpus = std::thread::available_parallelism()
        .map(|n| n.get() as f64)
        .unwrap_or(1.0);
    let widgets = Rc::new(MetricsWidgets {
        cpu_val,
        cpu_sub,
        cpu_bar,
        ram_val,
        ram_bar,
        disk_val,
        disk_bar,
        proc1_name,
        proc1_cpu,
        proc2_name,
        proc2_cpu,
    });
    let prev_sample = Rc::new(RefCell::new(read_cpu_sample()));
    update_metrics(&widgets, &mut prev_sample.borrow_mut(), ncpus);

    {
        let w = Rc::clone(&widgets);
        let s = Rc::clone(&prev_sample);
        glib::timeout_add_local_once(std::time::Duration::from_millis(180), move || {
            update_metrics(&w, &mut s.borrow_mut(), ncpus);
        });
    }
    {
        let w = Rc::clone(&widgets);
        let s = Rc::clone(&prev_sample);
        glib::timeout_add_local(std::time::Duration::from_millis(1200), move || {
            update_metrics(&w, &mut s.borrow_mut(), ncpus);
            glib::ControlFlow::Continue
        });
    }

    // Esc key dismisses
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

    // Click outside card dismisses
    let click_ctrl = GestureClick::new();
    {
        let cw = Rc::clone(&close_window);
        let card_ref = card.clone();
        let backdrop_ref = backdrop.clone();
        click_ctrl.connect_pressed(move |_, _, x, y| {
            if let Some(bounds) = card_ref.compute_bounds(&backdrop_ref) {
                if !bounds.contains_point(&Point::new(x as f32, y as f32)) {
                    cw();
                }
            }
        });
    }
    backdrop.add_controller(click_ctrl);

    backdrop.append(&card);
    window.set_child(Some(&backdrop));

    // Watch toggle socket in background thread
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
        println!("soberano-hardware-menu-rs — Native GTK4 Hardware Popover for Soberano Linux");
        println!("Usage: soberano-hardware-menu-rs [--help|--version]");
        return glib::ExitCode::SUCCESS;
    }
    if std::env::args().any(|a| a == "--version" || a == "-V") {
        println!("soberano-hardware-menu-rs {}", env!("CARGO_PKG_VERSION"));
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
