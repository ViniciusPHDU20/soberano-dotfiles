use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Application, Box as GtkBox, Button, GestureClick, Image, Label, Orientation, Scale, Window};
use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::metrics::{
    home_dir, read_gamemode_active, read_player_info, read_power_profile, read_shader_state,
    read_sound_enabled, read_wpctl_mic_muted, read_wpctl_volume, spawn_detached,
};

#[derive(Clone)]
pub struct LaunchCtx {
    pub app: Application,
    pub window: Window,
    pub sock_path: PathBuf,
}

impl LaunchCtx {
    pub fn close_only(&self) {
        let _ = fs::remove_file(&self.sock_path);
        self.window.set_visible(false);
        self.window.close();
        let app = self.app.clone();
        glib::timeout_add_local_once(Duration::from_millis(30), move || {
            app.quit();
        });
    }

    /// Acquires a GApplication hold guard so closing the sole window does not exit
    /// the GLib main loop before the 120ms delayed spawn executes cleanly after overlay unmap.
    pub fn launch_and_close(&self, cmd: String, args: Vec<String>) {
        let _ = fs::remove_file(&self.sock_path);
        let hold = self.app.hold();
        self.window.set_visible(false);
        self.window.close();

        let app = self.app.clone();
        glib::timeout_add_local_once(Duration::from_millis(120), move || {
            let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
            spawn_detached(&cmd, &refs);
            glib::timeout_add_local_once(Duration::from_millis(45), move || {
                drop(hold);
                app.quit();
            });
        });
    }
}

pub struct DashControls {
    pub btn_theme: Button,
    pub emblem: Option<Image>,
    pub launchers: Vec<Button>,
    pub toggles: Vec<Button>,
    pub mute_btn: Button,
    pub mic_btn: Button,
    pub vol_scale: Scale,
    pub vol_pct_lbl: Label,
    pub media_title: Label,
    pub media_sub: Label,
    pub play_btn: Button,
    pub prev_btn: Button,
    pub next_btn: Button,
    pub stat_cpu: Label,
    pub stat_ram: Label,
    pub stat_tmp: Label,
    pub stat_up: Label,
    pub power_btns: Vec<Button>,
    pub sync_live_av: Rc<dyn Fn()>,
    pub sync_toggle_badges: Rc<dyn Fn()>,
}

fn parse_hex_rgb(hex: &str) -> (u8, u8, u8) {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() >= 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&clean[0..2], 16),
            u8::from_str_radix(&clean[2..4], 16),
            u8::from_str_radix(&clean[4..6], 16),
        ) {
            return (r, g, b);
        }
    }
    (125, 211, 252)
}

fn blend_hex(hex: &str, target: (u8, u8, u8), weight: f32) -> String {
    let (r, g, b) = parse_hex_rgb(hex);
    let mix = |a: u8, t: u8| -> u8 {
        ((a as f32) * (1.0 - weight) + (t as f32) * weight)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    format!(
        "#{:02x}{:02x}{:02x}",
        mix(r, target.0),
        mix(g, target.1),
        mix(b, target.2)
    )
}

fn extract_svg_attr(tag: &str, attr: &str) -> Option<String> {
    for quote in ['"', '\''] {
        let pat = format!("{attr}={quote}");
        if let Some(pos) = tag.find(&pat) {
            let rest = &tag[pos + pat.len()..];
            if let Some(end) = rest.find(quote) {
                return Some(rest[..end].to_string());
            }
        }
    }
    None
}

fn parse_viewbox_dims(vb: &str) -> (f64, f64) {
    let nums: Vec<f64> = vb
        .split_whitespace()
        .filter_map(|s| s.parse::<f64>().ok())
        .collect();
    if nums.len() >= 4 && nums[2] > 0.0 && nums[3] > 0.0 {
        (nums[2], nums[3])
    } else {
        (24.0, 24.0)
    }
}

fn render_theme_icon_svg(icon_file: &str, accent_hex: &str) -> Option<PathBuf> {
    let home = home_dir();
    let src = Path::new(&home)
        .join("dotfiles/config/wayle/icons")
        .join(icon_file);
    let raw = fs::read_to_string(src).ok()?;

    let svg_start = raw.find("<svg")?;
    let open_end_rel = raw[svg_start..].find('>')?;
    let open_tag = &raw[svg_start..svg_start + open_end_rel + 1];
    let after_open = &raw[svg_start + open_end_rel + 1..];
    let close_pos = after_open.rfind("</svg>")?;
    let inner = after_open[..close_pos].trim();

    let viewbox = extract_svg_attr(open_tag, "viewBox").unwrap_or_else(|| {
        let w = extract_svg_attr(open_tag, "width").unwrap_or_else(|| "24".to_string());
        let h = extract_svg_attr(open_tag, "height").unwrap_or_else(|| "24".to_string());
        format!("0 0 {w} {h}")
    });
    let (vw, vh) = parse_viewbox_dims(&viewbox);

    let hi_hex = blend_hex(accent_hex, (255, 255, 255), 0.44);
    let deep_hex = blend_hex(accent_hex, (6, 10, 18), 0.36);

    let tint = |paint: &str| {
        inner
            .replace("currentColor", paint)
            .replace("rgb(0,0,0)", paint)
    };
    let shadow_layer = tint("#03050a");
    let spec_layer = tint("url(#soberanoSpecGrad)");
    let body_layer = tint("url(#soberanoBodyGrad)");

    let dx = vw * 0.032;
    let dy = vh * 0.045;
    let bx = -(vw * 0.012);
    let by = -(vh * 0.015);

    let layered = format!(
        r##"<svg width="64" height="64" viewBox="{viewbox}" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <linearGradient id="soberanoBodyGrad" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="{vw:.2}" y2="{vh:.2}">
      <stop offset="0%" stop-color="{hi_hex}"/>
      <stop offset="46%" stop-color="{accent_hex}"/>
      <stop offset="100%" stop-color="{deep_hex}"/>
    </linearGradient>
    <linearGradient id="soberanoSpecGrad" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="0" y2="{vh:.2}">
      <stop offset="0%" stop-color="#ffffff" stop-opacity="0.72"/>
      <stop offset="55%" stop-color="{hi_hex}" stop-opacity="0.18"/>
      <stop offset="100%" stop-color="#ffffff" stop-opacity="0.0"/>
    </linearGradient>
  </defs>
  <g transform="translate({dx:.3},{dy:.3})" opacity="0.60">{shadow_layer}</g>
  <g transform="translate({bx:.3},{by:.3})" opacity="0.52">{spec_layer}</g>
  <g>{body_layer}</g>
</svg>"##
    );

    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    let dst = Path::new(&runtime).join("soberano_dashboard_icon.svg");
    fs::write(&dst, layered).ok()?;
    Some(dst)
}

fn apply_tile_content(
    btn: &Button,
    ico_class: &str,
    lbl_class: &str,
    center_row: bool,
    spacing: i32,
    ellipsize: bool,
    icon: &str,
    text: &str,
) -> (Label, Label) {
    let row = GtkBox::new(Orientation::Horizontal, spacing);
    row.set_valign(gtk4::Align::Center);
    row.set_halign(if center_row {
        gtk4::Align::Center
    } else {
        gtk4::Align::Fill
    });

    let ico = Label::new(Some(icon));
    ico.add_css_class(ico_class);
    ico.set_valign(gtk4::Align::Center);

    let lbl = Label::new(Some(text));
    lbl.add_css_class(lbl_class);
    lbl.set_valign(gtk4::Align::Center);
    if !center_row {
        lbl.set_hexpand(true);
        lbl.set_halign(gtk4::Align::Start);
    }
    if ellipsize {
        lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    }

    row.append(&ico);
    row.append(&lbl);
    btn.set_child(Some(&row));
    (ico, lbl)
}

fn make_tile_btn(
    icon: &str,
    text: &str,
    css_class: &str,
    ico_class: &str,
    lbl_class: &str,
    center_row: bool,
    spacing: i32,
    ellipsize: bool,
    cmd: String,
    args: &[&str],
    ctx: &LaunchCtx,
) -> (Button, Label, Label) {
    let btn = Button::new();
    btn.add_css_class(css_class);
    let (ico, lbl) = apply_tile_content(
        &btn, ico_class, lbl_class, center_row, spacing, ellipsize, icon, text,
    );
    let c = ctx.clone();
    let owned: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    btn.connect_clicked(move |_| {
        c.launch_and_close(cmd.clone(), owned.clone());
    });
    (btn, ico, lbl)
}

fn short_power_tag(s: &str) -> &'static str {
    match s {
        "eco" => "eco",
        "balanced" => "bal",
        "compute" => "comp",
        "game" => "game",
        _ => "auto",
    }
}

pub fn build_controls(
    icon_file: &str,
    accent_hex: &str,
    ctx: &LaunchCtx,
    retro_style: bool,
) -> DashControls {
    let home = home_dir();

    let emblem = render_theme_icon_svg(icon_file, accent_hex).map(|svg| {
        let img = Image::from_file(svg);
        img.set_pixel_size(32);
        img
    });

    let (btn_theme, _, _) = make_tile_btn(
        if retro_style { "◈" } else { "󰏘" },
        if retro_style { "TEMAS" } else { "Temas" },
        "dash-theme-pill",
        "dash-theme-ico",
        "dash-theme-lbl",
        true,
        5,
        false,
        format!("{home}/dotfiles/scripts/soberano-theme.sh"),
        &[],
        ctx,
    );

    // 6 Launchers: Wallpapers, Monitores, Atalhos, Barras, Hardware, Overview
    let launcher_specs: Vec<(&str, &str, String, Vec<&str>)> = vec![
        (
            if retro_style { ">" } else { "󰸉" },
            if retro_style { "walls" } else { "Wallpapers" },
            format!("{home}/dotfiles/scripts/WallpaperSelect.sh"),
            vec![],
        ),
        (
            if retro_style { ">" } else { "󰍹" },
            if retro_style { "disp" } else { "Monitores" },
            format!("{home}/dotfiles/scripts/display-picker-rs"),
            vec![],
        ),
        (
            if retro_style { ">" } else { "󰌌" },
            if retro_style { "keys" } else { "Atalhos" },
            format!("{home}/dotfiles/scripts/KeyBinds.sh"),
            vec![],
        ),
        (
            if retro_style { ">" } else { "󰕮" },
            if retro_style { "bars" } else { "Barras" },
            format!("{home}/dotfiles/scripts/WayleBarPresetSelect.sh"),
            vec![],
        ),
        (
            if retro_style { ">" } else { "󰍛" },
            if retro_style { "hw" } else { "Hardware" },
            format!("{home}/dotfiles/scripts/soberano-hardware-menu-rs"),
            vec![],
        ),
        (
            if retro_style { ">" } else { "󱂬" },
            if retro_style { "ovw" } else { "Overview" },
            format!("{home}/dotfiles/scripts/soberano-overview.sh"),
            vec![],
        ),
    ];

    let launchers: Vec<Button> = launcher_specs
        .into_iter()
        .map(|(ico, lbl, cmd, args)| {
            make_tile_btn(
                ico,
                lbl,
                "dash-tile",
                "dash-tile-ico",
                "dash-tile-lbl",
                false,
                5,
                true,
                cmd,
                &args,
                ctx,
            )
            .0
        })
        .collect();

    // 4 System mode / toggle buttons with separated icon badge + dynamic state indicators
    let (btn_shader, sh_ico, sh_lbl) = make_tile_btn(
        "󰃟",
        "Shaders",
        "dash-tile",
        "dash-tile-ico",
        "dash-tile-lbl",
        false,
        5,
        true,
        format!("{home}/dotfiles/config/hypr/scripts/shader-manager.sh"),
        &["menu"],
        ctx,
    );
    let (btn_power_prof, pw_ico, pw_lbl) = make_tile_btn(
        "󰓅",
        "Energia",
        "dash-tile",
        "dash-tile-ico",
        "dash-tile-lbl",
        false,
        5,
        true,
        format!("{home}/dotfiles/scripts/soberano-power-profile.sh"),
        &["menu"],
        ctx,
    );
    let (btn_gamemode, gm_ico, gm_lbl) = make_tile_btn(
        "󰊗",
        "Modo Gamer",
        "dash-tile",
        "dash-tile-ico",
        "dash-tile-lbl",
        false,
        5,
        true,
        format!("{home}/dotfiles/scripts/GameMode.sh"),
        &[],
        ctx,
    );

    let btn_sound = Button::new();
    btn_sound.add_css_class("dash-tile");
    let (sn_ico, sn_lbl) = apply_tile_content(
        &btn_sound,
        "dash-tile-ico",
        "dash-tile-lbl",
        false,
        5,
        true,
        "󰕾",
        "Sons UI",
    );

    let toggles = vec![
        btn_shader.clone(),
        btn_power_prof.clone(),
        btn_gamemode.clone(),
        btn_sound.clone(),
    ];

    let sync_toggle_badges: Rc<dyn Fn()> = {
        let bs = btn_shader.clone();
        let bp = btn_power_prof.clone();
        let bg = btn_gamemode.clone();
        let bsn = btn_sound.clone();
        let sh_i = sh_ico.clone();
        let sh_l = sh_lbl.clone();
        let pw_i = pw_ico.clone();
        let pw_l = pw_lbl.clone();
        let gm_i = gm_ico.clone();
        let gm_l = gm_lbl.clone();
        let sn_i = sn_ico.clone();
        let sn_l = sn_lbl.clone();
        Rc::new(move || {
            let sh = read_shader_state();
            if sh != "off" {
                sh_i.set_text("󰃟");
                sh_l.set_text("Shaders ON");
                bs.add_css_class("dash-tile-active");
                bs.set_tooltip_text(Some(&format!(
                    "Shader ativo: {sh}\nClique esquerdo: menu de shaders\nClique direito: desligar agora"
                )));
            } else {
                sh_i.set_text("󰃞");
                sh_l.set_text("Shaders OFF");
                bs.remove_css_class("dash-tile-active");
                bs.set_tooltip_text(Some(
                    "Shaders desativados\nClique esquerdo: escolher shader\nClique direito: reativar último shader"
                ));
            }

            let prof = read_power_profile();
            pw_i.set_text(match prof.as_str() {
                "eco" => "󰌪",
                "compute" => "󰘚",
                "game" => "󰊗",
                _ => "󰓅",
            });
            pw_l.set_text(&format!("Energia · {}", short_power_tag(&prof)));
            if prof == "compute" || prof == "game" {
                bp.add_css_class("dash-tile-active");
            } else {
                bp.remove_css_class("dash-tile-active");
            }

            if read_gamemode_active() {
                gm_i.set_text("󰊗");
                gm_l.set_text("Gamer ON");
                bg.add_css_class("dash-tile-active");
            } else {
                gm_i.set_text("󰊖");
                gm_l.set_text("Modo Gamer");
                bg.remove_css_class("dash-tile-active");
            }

            if read_sound_enabled() {
                sn_i.set_text("󰕾");
                sn_l.set_text("Sons ON");
                bsn.add_css_class("dash-tile-active");
            } else {
                sn_i.set_text("󰖁");
                sn_l.set_text("Sons OFF");
                bsn.remove_css_class("dash-tile-active");
            }
        })
    };
    sync_toggle_badges();

    {
        let h = home.clone();
        let sync = Rc::clone(&sync_toggle_badges);
        let rc = GestureClick::new();
        rc.set_button(3);
        rc.connect_pressed(move |_, _, _, _| {
            let mgr = format!("{h}/dotfiles/config/hypr/scripts/shader-manager.sh");
            let _ = Command::new("bash").args([&mgr, "toggle"]).status();
            sync();
        });
        btn_shader.add_controller(rc);
    }

    {
        let h = home.clone();
        let sync = Rc::clone(&sync_toggle_badges);
        btn_sound.connect_clicked(move |_| {
            let ctl = format!("{h}/dotfiles/scripts/soberano-sound-ctl.sh");
            let snd = format!("{h}/dotfiles/scripts/soberano-sound.sh");
            let _ = Command::new(&ctl).arg("toggle").status();
            sync();
            if read_sound_enabled() {
                spawn_detached(&snd, &["open"]);
            }
        });
    }

    // Audio & Mic controls
    let (init_vol, init_muted) = read_wpctl_volume();
    let init_mic_muted = read_wpctl_mic_muted();

    let mute_btn = Button::with_label(if init_muted { "󰝟" } else { "󰕾" });
    mute_btn.add_css_class("dash-mini-btn");

    let mic_btn = Button::with_label(if init_mic_muted { "󰍭" } else { "󰍬" });
    mic_btn.add_css_class("dash-mini-btn");
    if init_mic_muted {
        mic_btn.add_css_class("dash-tile-active");
    }

    let vol_scale = Scale::with_range(Orientation::Horizontal, 0.0, 100.0, 1.0);
    vol_scale.add_css_class("dash-slider");
    vol_scale.set_size_request(112, -1);
    vol_scale.set_hexpand(true);
    vol_scale.set_value(init_vol.clamp(0.0, 100.0));

    let vol_pct_lbl = Label::new(Some(&format!("{:.0}%", init_vol)));
    vol_pct_lbl.add_css_class("dash-stat-val");
    vol_pct_lbl.set_width_chars(4);

    let updating_vol = Rc::new(Cell::new(false));
    let pending_vol_timer: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));
    let last_drag_at = Rc::new(Cell::new(Instant::now() - Duration::from_secs(5)));

    {
        let lbl = vol_pct_lbl.clone();
        let flag = Rc::clone(&updating_vol);
        let timer = Rc::clone(&pending_vol_timer);
        let drag_at = Rc::clone(&last_drag_at);
        vol_scale.connect_value_changed(move |sc| {
            if flag.get() {
                return;
            }
            drag_at.set(Instant::now());
            let v = sc.value().round().clamp(0.0, 100.0) as i32;
            lbl.set_text(&format!("{v}%"));

            if let Some(prev_src) = timer.borrow_mut().take() {
                prev_src.remove();
            }
            let t_clear = Rc::clone(&timer);
            let src = glib::timeout_add_local_once(Duration::from_millis(35), move || {
                *t_clear.borrow_mut() = None;
                let _ = Command::new("wpctl")
                    .args(["set-volume", "-l", "1.5", "@DEFAULT_AUDIO_SINK@", &format!("{v}%")])
                    .spawn();
            });
            *timer.borrow_mut() = Some(src);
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

    {
        let mc = mic_btn.clone();
        mic_btn.connect_clicked(move |_| {
            let _ = Command::new("wpctl")
                .args(["set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"])
                .status();
            let m = read_wpctl_mic_muted();
            mc.set_label(if m { "󰍭" } else { "󰍬" });
            if m {
                mc.add_css_class("dash-tile-active");
            } else {
                mc.remove_css_class("dash-tile-active");
            }
        });
    }

    // Media transport controls
    let (m_title, m_sub, m_playing) = read_player_info();
    let media_title = Label::new(Some(&m_title));
    media_title.add_css_class("dash-media-title");
    media_title.set_halign(gtk4::Align::Start);
    media_title.set_ellipsize(gtk4::pango::EllipsizeMode::End);

    let media_sub = Label::new(Some(&m_sub));
    media_sub.add_css_class("dash-media-sub");
    media_sub.set_halign(gtk4::Align::Start);
    media_sub.set_ellipsize(gtk4::pango::EllipsizeMode::End);

    let prev_btn = Button::with_label("󰒮");
    prev_btn.add_css_class("dash-mini-btn");
    let play_btn = Button::with_label(if m_playing { "󰏤" } else { "󰐊" });
    play_btn.add_css_class("dash-mini-btn");
    let next_btn = Button::with_label("󰒭");
    next_btn.add_css_class("dash-mini-btn");

    let sync_live_av: Rc<dyn Fn()> = {
        let mb = mute_btn.clone();
        let mc = mic_btn.clone();
        let vs = vol_scale.clone();
        let vlbl = vol_pct_lbl.clone();
        let flag = Rc::clone(&updating_vol);
        let drag_at = Rc::clone(&last_drag_at);
        let mt = media_title.clone();
        let ms = media_sub.clone();
        let pb = play_btn.clone();
        Rc::new(move || {
            let (vol, muted) = read_wpctl_volume();
            mb.set_label(if muted { "󰝟" } else { "󰕾" });
            if drag_at.get().elapsed() > Duration::from_millis(800) {
                flag.set(true);
                vs.set_value(vol.clamp(0.0, 100.0));
                vlbl.set_text(&format!("{:.0}%", vol.clamp(0.0, 150.0)));
                flag.set(false);
            }

            let mm = read_wpctl_mic_muted();
            mc.set_label(if mm { "󰍭" } else { "󰍬" });
            if mm {
                mc.add_css_class("dash-tile-active");
            } else {
                mc.remove_css_class("dash-tile-active");
            }

            let (t, s, playing) = read_player_info();
            mt.set_text(&t);
            ms.set_text(&s);
            pb.set_label(if playing { "󰏤" } else { "󰐊" });
        })
    };

    for (btn, action) in [(&prev_btn, "previous"), (&play_btn, "play-pause"), (&next_btn, "next")] {
        let sync = Rc::clone(&sync_live_av);
        let act = action.to_string();
        btn.connect_clicked(move |_| {
            let _ = Command::new("playerctl").arg(&act).spawn();
            let s2 = Rc::clone(&sync);
            glib::timeout_add_local_once(Duration::from_millis(180), move || {
                s2();
            });
        });
    }

    let make_stat_lbl = || {
        let l = Label::new(Some("..."));
        l.add_css_class("dash-stat-val");
        l
    };

    // Session & Power Actions (working Lock chain, Hyprlua exit, Suspend, Reboot, Poweroff)
    let lock_cmd = format!(
        "{home}/dotfiles/scripts/soberano-sound.sh lock >/dev/null 2>&1 || true; \
         for c in hyprlock swaylock waylock gtklock; do \
           if command -v \"$c\" >/dev/null 2>&1; then \
             pidof \"$c\" >/dev/null 2>&1 || exec \"$c\"; \
             exit 0; \
           fi; \
         done; \
         loginctl lock-session >/dev/null 2>&1 || true; \
         notify-send -u normal -a 'Soberano' 'Bloqueio de Tela' 'Nenhum locker Wayland instalado (instale hyprlock).'"
    );
    let logout_cmd = "hyprctl eval 'if hl.dsp and hl.dsp.exit then hl.dispatch(hl.dsp.exit()) else os.execute(\"loginctl terminate-session \" .. (os.getenv(\"XDG_SESSION_ID\") or \"\")) end' >/dev/null 2>&1 || loginctl terminate-session \"$XDG_SESSION_ID\"";

    let pwr_specs: Vec<(&str, &str, &str, Vec<&str>, bool)> = vec![
        ("󰌾", "Bloquear", "bash", vec!["-c", &lock_cmd], false),
        ("󰒲", "Suspender", "systemctl", vec!["suspend"], false),
        ("󰍃", "Sair", "bash", vec!["-c", logout_cmd], false),
        ("󰜉", "Reiniciar", "systemctl", vec!["reboot"], true),
        ("󰐥", "Desligar", "systemctl", vec!["poweroff"], true),
    ];

    let power_btns: Vec<Button> = pwr_specs
        .into_iter()
        .map(|(ico, lbl, cmd, args, danger)| {
            let (b, _, _) = make_tile_btn(
                ico,
                lbl,
                "dash-pwr-btn",
                "dash-pwr-ico",
                "dash-pwr-lbl",
                true,
                3,
                false,
                cmd.to_string(),
                &args,
                ctx,
            );
            if danger {
                b.add_css_class("dash-pwr-danger");
            }
            b
        })
        .collect();

    DashControls {
        btn_theme,
        emblem,
        launchers,
        toggles,
        mute_btn,
        mic_btn,
        vol_scale,
        vol_pct_lbl,
        media_title,
        media_sub,
        play_btn,
        prev_btn,
        next_btn,
        stat_cpu: make_stat_lbl(),
        stat_ram: make_stat_lbl(),
        stat_tmp: make_stat_lbl(),
        stat_up: make_stat_lbl(),
        power_btns,
        sync_live_av,
        sync_toggle_badges,
    }
}

pub fn build_header_row(
    name: &str,
    subtitle: &str,
    ctrl: &DashControls,
) -> GtkBox {
    let header = GtkBox::new(Orientation::Horizontal, 10);
    header.add_css_class("dash-header");

    if let Some(ref img) = ctrl.emblem {
        let emblem_wrap = GtkBox::new(Orientation::Vertical, 0);
        emblem_wrap.add_css_class("dash-emblem-wrap");
        emblem_wrap.set_valign(gtk4::Align::Center);
        emblem_wrap.append(img);
        header.append(&emblem_wrap);
    }

    let texts = GtkBox::new(Orientation::Vertical, 2);
    texts.set_hexpand(true);
    texts.set_valign(gtk4::Align::Center);

    let title_lbl = Label::new(Some(name));
    title_lbl.add_css_class("dash-title");
    title_lbl.set_halign(gtk4::Align::Start);

    let sub_lbl = Label::new(Some(subtitle));
    sub_lbl.add_css_class("dash-subtitle");
    sub_lbl.set_halign(gtk4::Align::Start);

    texts.append(&title_lbl);
    texts.append(&sub_lbl);

    ctrl.btn_theme.set_valign(gtk4::Align::Center);
    header.append(&texts);
    header.append(&ctrl.btn_theme);
    header
}

pub fn build_av_card(ctrl: &DashControls, compact: bool) -> GtkBox {
    let card = GtkBox::new(Orientation::Vertical, if compact { 6 } else { 8 });
    card.add_css_class("dash-card");

    let vol_row = GtkBox::new(Orientation::Horizontal, 6);
    vol_row.append(&ctrl.mute_btn);
    vol_row.append(&ctrl.vol_scale);
    vol_row.append(&ctrl.vol_pct_lbl);
    vol_row.append(&ctrl.mic_btn);
    card.append(&vol_row);

    let media_row = GtkBox::new(Orientation::Horizontal, 6);
    let media_texts = GtkBox::new(Orientation::Vertical, 1);
    media_texts.set_hexpand(true);
    media_texts.append(&ctrl.media_title);
    media_texts.append(&ctrl.media_sub);

    media_row.append(&media_texts);
    media_row.append(&ctrl.prev_btn);
    media_row.append(&ctrl.play_btn);
    media_row.append(&ctrl.next_btn);
    card.append(&media_row);
    card
}

pub fn make_stat_box(val: &Label, label: &str) -> GtkBox {
    let b = GtkBox::new(Orientation::Vertical, 1);
    let l = Label::new(Some(label));
    l.add_css_class("dash-stat-lbl");
    b.append(val);
    b.append(&l);
    b
}
