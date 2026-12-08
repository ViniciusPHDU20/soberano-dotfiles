use gtk4::cairo;
use std::f64::consts::PI;

use crate::hermetic::{current_oracle, draw_moon_disc, draw_planet_symbol, draw_tabula_cuneiform};
use crate::metrics::{kanji_ws, LiveTelemetry, BANDS_LEN, HIST_LEN};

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
        if bold {
            cairo::FontWeight::Bold
        } else {
            cairo::FontWeight::Normal
        },
    );
    cr.set_font_size(size);
    cr.set_source_rgba(r, g, b, a);
    cr.move_to(x, y);
    let _ = cr.show_text(s);
    cr.new_path();
}

#[allow(clippy::too_many_arguments)]
fn draw_mono(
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
) {
    draw_text_face(cr, x, y, s, r, g, b, a, size, bold, "JetBrainsMono Nerd Font");
}

#[allow(clippy::too_many_arguments)]
fn draw_segmented_meter(
    cr: &cairo::Context,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    frac: f64,
    segs: usize,
    ar: f64,
    ag: f64,
    ab: f64,
    fr: f64,
    fg: f64,
    fb: f64,
) {
    let gap = 2.0;
    let sw = (w - gap * (segs as f64 - 1.0)) / segs as f64;
    let lit = ((frac.clamp(0.0, 1.0)) * segs as f64).round() as usize;
    for i in 0..segs {
        let sx = x + i as f64 * (sw + gap);
        if i < lit {
            cr.set_source_rgba(ar, ag, ab, 0.92);
        } else {
            cr.set_source_rgba(fr, fg, fb, 0.14);
        }
        cr.rectangle(sx, y, sw, h);
        let _ = cr.fill();
    }
}

/// Cyber / ROG Widescreen Tactical Telemetry Wing (Themes 2 & 10)
pub fn draw_cyber_deck_canvas(
    cr: &cairo::Context,
    w: i32,
    h: i32,
    st: &LiveTelemetry,
    is_rog: bool,
) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;

    cr.set_source_rgba(0.02, 0.03, 0.05, 0.72);
    cr.move_to(0.5, 0.5);
    cr.line_to(w - 14.0, 0.5);
    cr.line_to(w - 0.5, 14.0);
    cr.line_to(w - 0.5, h - 0.5);
    cr.line_to(14.0, h - 0.5);
    cr.line_to(0.5, h - 14.0);
    cr.close_path();
    let _ = cr.fill();

    cr.set_source_rgba(ar, ag, ab, 0.72);
    cr.set_line_width(1.2);
    cr.move_to(0.5, 0.5);
    cr.line_to(w - 14.0, 0.5);
    cr.line_to(w - 0.5, 14.0);
    cr.line_to(w - 0.5, h - 0.5);
    cr.line_to(14.0, h - 0.5);
    cr.line_to(0.5, h - 14.0);
    cr.close_path();
    let _ = cr.stroke();

    // Subtle tactical diagonal stripes at top-right chamfer
    cr.set_source_rgba(ar, ag, ab, 0.22);
    for i in 0..4 {
        let sx = w - 62.0 + i as f64 * 8.0;
        cr.move_to(sx, 4.0);
        cr.line_to(sx + 5.0, 4.0);
        cr.line_to(sx + 1.0, 12.0);
        cr.line_to(sx - 4.0, 12.0);
        cr.close_path();
        let _ = cr.fill();
    }

    let hdr = if is_rog {
        format!("ARMORY // SEC.{:02} · {}HZ", st.active_ws, st.mon_hz)
    } else {
        format!("NETWATCH // SEC.{:02} · {}HZ", st.active_ws, st.mon_hz)
    };
    draw_mono(cr, 10.0, 16.0, &hdr, ar, ag, ab, 0.95, 9.5, true);

    let cpu_f = st.cpu_pct / 100.0;
    let ram_f = st.ram_used_g / st.ram_total_g.max(1.0);
    let temp_val = st.temp_c.unwrap_or(45.0);
    let temp_f = ((temp_val - 25.0) / 70.0).clamp(0.05, 1.0);

    draw_mono(cr, 10.0, 36.0, &format!("CPU {:02.0}%", st.cpu_pct), fr, fg, fb, 0.88, 9.5, true);
    draw_segmented_meter(cr, 78.0, 27.0, w - 90.0, 9.0, cpu_f, 16, ar, ag, ab, fr, fg, fb);

    draw_mono(
        cr,
        10.0,
        58.0,
        &format!("MEM {:.1}G", st.ram_used_g),
        fr,
        fg,
        fb,
        0.88,
        9.5,
        true,
    );
    draw_segmented_meter(cr, 78.0, 49.0, w - 90.0, 9.0, ram_f, 16, ar, ag, ab, fr, fg, fb);

    draw_mono(
        cr,
        10.0,
        80.0,
        &format!("TMP {:.0}°C", temp_val),
        fr,
        fg,
        fb,
        0.88,
        9.5,
        true,
    );
    draw_segmented_meter(cr, 78.0, 71.0, w - 90.0, 9.0, temp_f, 16, ar, ag, ab, fr, fg, fb);

    let target = if st.has_win {
        format!("LOCK: {} [{}x{}]", st.win_class.to_uppercase(), st.win_w, st.win_h)
    } else {
        format!("UPTIME: {} // IDLE", st.uptime)
    };
    draw_mono(cr, 14.0, h - 8.0, &target, fr, fg, fb, 0.62, 8.8, false);
}

/// Crimson Eclipse Orbital Solar Arc Canvas (Theme 6)
pub fn draw_corona_orbital_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;

    cr.set_source_rgba(0.05, 0.02, 0.03, 0.72);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.fill();
    cr.set_source_rgba(ar, ag, ab, 0.40);
    cr.set_line_width(1.0);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.stroke();

    // Radial orbital helper
    let draw_arc_gauge = |cx: f64, cy: f64, rad: f64, frac: f64, val: &str, lbl: &str| {
        cr.set_source_rgba(fr, fg, fb, 0.14);
        cr.set_line_width(5.0);
        cr.arc(cx, cy, rad, 0.75 * PI, 2.25 * PI);
        let _ = cr.stroke();

        cr.set_source_rgba(ar, ag, ab, 0.95);
        cr.set_line_width(5.0);
        let end = 0.75 * PI + frac.clamp(0.02, 1.0) * 1.5 * PI;
        cr.arc(cx, cy, rad, 0.75 * PI, end);
        let _ = cr.stroke();

        cr.set_source_rgba(ar, ag, ab, 0.25);
        cr.set_line_width(1.0);
        cr.arc(cx, cy, rad + 6.0, 0.0, 2.0 * PI);
        let _ = cr.stroke();

        draw_mono(cr, cx - 15.0, cy + 4.0, val, fr, fg, fb, 0.95, 11.5, true);
        draw_mono(cr, cx - 14.0, cy + 20.0, lbl, ar, ag, ab, 0.88, 8.8, true);
    };

    let cy = h * 0.50;
    draw_arc_gauge(
        68.0,
        cy,
        32.0,
        st.cpu_pct / 100.0,
        &format!("{:02.0}%", st.cpu_pct),
        "CPU",
    );

    let temp_val = st.temp_c.unwrap_or(45.0);
    draw_arc_gauge(
        w - 68.0,
        cy,
        32.0,
        (temp_val - 25.0) / 70.0,
        &format!("{:.0}°", temp_val),
        "THERM",
    );

    // Center Eclipse Corona Disc + RAM readout
    let cx = w * 0.5;
    let disc_r = 28.0;
    let glow = cairo::RadialGradient::new(cx, cy, disc_r * 0.7, cx, cy, disc_r + 16.0);
    glow.add_color_stop_rgba(0.0, ar, ag, ab, 0.85);
    glow.add_color_stop_rgba(0.55, ar, ag, ab, 0.22);
    glow.add_color_stop_rgba(1.0, ar, ag, ab, 0.0);
    let _ = cr.set_source(&glow);
    cr.arc(cx, cy, disc_r + 16.0, 0.0, 2.0 * PI);
    let _ = cr.fill();

    cr.set_source_rgba(0.04, 0.02, 0.02, 0.96);
    cr.arc(cx, cy, disc_r, 0.0, 2.0 * PI);
    let _ = cr.fill();
    cr.set_source_rgba(ar, ag, ab, 0.92);
    cr.set_line_width(1.6);
    cr.arc(cx, cy, disc_r, 0.0, 2.0 * PI);
    let _ = cr.stroke();

    draw_mono(cr, cx - 22.0, cy + 3.0, &format!("{:.1}G", st.ram_used_g), fr, fg, fb, 0.96, 11.0, true);
    draw_mono(cr, cx - 18.0, cy + 16.0, &format!("WS:{:02}", st.active_ws), ar, ag, ab, 0.86, 8.5, true);
    draw_mono(cr, cx - 34.0, h - 8.0, &format!("UP {}", st.uptime), fr, fg, fb, 0.62, 8.5, false);
}

/// Retro Mainframe CRT Sparkline Canvas (Theme 12)
pub fn draw_retro_sparkline_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;

    cr.set_source_rgba(0.02, 0.03, 0.02, 0.90);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.fill();

    // Scanlines
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.25);
    let mut y = 2.0;
    while y < h {
        cr.rectangle(1.0, y, w - 2.0, 1.0);
        y += 3.0;
    }
    let _ = cr.fill();

    cr.set_source_rgba(ar, ag, ab, 0.55);
    cr.set_line_width(1.0);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.stroke();

    // Plot CPU history waveform
    let gx = 10.0;
    let gw = w - 20.0;
    let gy_bot = h - 22.0;
    let gh = h - 38.0;

    cr.set_source_rgba(ar, ag, ab, 0.16);
    cr.move_to(gx, gy_bot);
    for (i, &val) in st.cpu_hist.iter().enumerate() {
        let px = gx + (i as f64 / (HIST_LEN - 1) as f64) * gw;
        let py = gy_bot - (val / 100.0).clamp(0.02, 1.0) * gh;
        cr.line_to(px, py);
    }
    cr.line_to(gx + gw, gy_bot);
    cr.close_path();
    let _ = cr.fill();

    cr.set_source_rgba(ar, ag, ab, 0.95);
    cr.set_line_width(1.5);
    for (i, &val) in st.cpu_hist.iter().enumerate() {
        let px = gx + (i as f64 / (HIST_LEN - 1) as f64) * gw;
        let py = gy_bot - (val / 100.0).clamp(0.02, 1.0) * gh;
        if i == 0 {
            cr.move_to(px, py);
        } else {
            cr.line_to(px, py);
        }
    }
    let _ = cr.stroke();

    draw_mono(
        cr,
        10.0,
        14.0,
        &format!("TTY-{:02} :: CPU_HIST [{:02.0}%]", st.active_ws, st.cpu_pct),
        ar,
        ag,
        ab,
        0.92,
        9.0,
        true,
    );
    let tmp = st
        .temp_c
        .map(|c| format!("{c:.0}C"))
        .unwrap_or_else(|| "—".into());
    draw_mono(
        cr,
        10.0,
        h - 7.0,
        &format!("MEM {:.1}/{:.0}G | THERM {} | UP {}", st.ram_used_g, st.ram_total_g, tmp, st.uptime),
        fr,
        fg,
        fb,
        0.82,
        8.8,
        false,
    );
}

/// Aurora Soundstage Live Spectrum Console Canvas (Theme 7)
pub fn draw_aurora_spectrum_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;

    cr.set_source_rgba(0.03, 0.05, 0.09, 0.72);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.fill();

    let grad = cairo::LinearGradient::new(0.0, 0.0, w, 0.0);
    grad.add_color_stop_rgba(0.0, ar, ag, ab, 0.25);
    grad.add_color_stop_rgba(0.35, 0.22, 0.88, 0.68, 0.90);
    grad.add_color_stop_rgba(0.65, 0.56, 0.48, 0.98, 0.90);
    grad.add_color_stop_rgba(1.0, ar, ag, ab, 0.25);
    let _ = cr.set_source(&grad);
    cr.set_line_width(1.6);
    cr.move_to(0.5, 1.0);
    cr.line_to(w - 0.5, 1.0);
    let _ = cr.stroke();

    // 32 mirrored harmonic columns driven by real audio_bands when audio plays
    let active = st.audio_peak >= 0.012;
    let bars = BANDS_LEN * 2;
    let margin = 12.0;
    let usable_w = w - margin * 2.0;
    let gap = 4.0;
    let bw = (usable_w - gap * (bars as f64 - 1.0)) / bars as f64;
    let base_y = h - 18.0;
    let max_bh = h - 38.0;

    for i in 0..bars {
        let band_idx = if i < BANDS_LEN {
            BANDS_LEN - 1 - i
        } else {
            i - BANDS_LEN
        };
        let amp = if active {
            st.audio_bands[band_idx]
        } else {
            ((i as f64 * 0.45 + st.active_ws as f64 * 0.7).sin().abs()) * 0.14 + 0.06
        };
        let bh = (3.0 + amp * max_bh).clamp(3.0, max_bh);
        let t = i as f64 / (bars - 1) as f64;
        let bx = margin + i as f64 * (bw + gap);
        cr.set_source_rgba(
            0.18 + t * 0.42,
            0.88 - t * 0.36,
            0.66 + t * 0.30,
            if active { 0.88 } else { 0.42 },
        );
        cr.rectangle(bx, base_y - bh, bw, bh);
        let _ = cr.fill();
    }

    let mode_lbl = if active { "PIPEWIRE LIVE FFT" } else { "SOUNDSTAGE STANDBY" };
    draw_mono(cr, 12.0, 15.0, &format!("AURORA // {mode_lbl}"), ar, ag, ab, 0.92, 9.0, true);
    draw_mono(
        cr,
        w - 154.0,
        15.0,
        &format!("CPU {:02.0}%  RAM {:.1}G", st.cpu_pct, st.ram_used_g),
        fr,
        fg,
        fb,
        0.72,
        8.6,
        false,
    );
    draw_mono(
        cr,
        12.0,
        h - 5.0,
        "60Hz            250Hz            1kHz            4kHz            7.2kHz",
        fr,
        fg,
        fb,
        0.46,
        8.0,
        false,
    );
}

/// Control Center / Glassmorphism / Archipelago Triple Rings Canvas (Themes 3, 9, 13, 14)
pub fn draw_rings_trio_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;

    let metrics = [
        ("CPU", st.cpu_pct / 100.0, format!("{:.0}%", st.cpu_pct)),
        ("RAM", st.ram_used_g / st.ram_total_g.max(1.0), format!("{:.1}G", st.ram_used_g)),
        (
            "TMP",
            (st.temp_c.unwrap_or(45.0) - 25.0) / 70.0,
            st.temp_c.map(|c| format!("{c:.0}°")).unwrap_or_else(|| "—".into()),
        ),
    ];

    let step = w / 3.0;
    let cy = h * 0.48;
    let rad = (h * 0.34).min(18.0);
    for (idx, (lbl, frac, val)) in metrics.iter().enumerate() {
        let cx = step * (idx as f64 + 0.5);
        cr.set_source_rgba(fr, fg, fb, 0.14);
        cr.set_line_width(3.5);
        cr.arc(cx - 18.0, cy, rad, 0.0, 2.0 * PI);
        let _ = cr.stroke();

        cr.set_source_rgba(ar, ag, ab, 0.92);
        cr.set_line_width(3.5);
        cr.arc(cx - 18.0, cy, rad, -0.5 * PI, -0.5 * PI + frac.clamp(0.04, 1.0) * 2.0 * PI);
        let _ = cr.stroke();

        draw_mono(cr, cx + 4.0, cy - 1.0, val, fr, fg, fb, 0.92, 10.5, true);
        draw_mono(cr, cx + 4.0, cy + 11.0, lbl, fr, fg, fb, 0.58, 8.2, false);
    }
}

/// Tokyo Sakura Canopy Blossom Wave Canvas (Theme 8)
pub fn draw_sakura_canopy_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;

    let grad = cairo::LinearGradient::new(0.0, 0.0, w, h);
    grad.add_color_stop_rgba(0.0, ar, ag, ab, 0.18);
    grad.add_color_stop_rgba(0.6, ar, ag, ab, 0.06);
    grad.add_color_stop_rgba(1.0, ar, ag, ab, 0.14);
    let _ = cr.set_source(&grad);
    cr.rectangle(0.0, 0.0, w, h);
    let _ = cr.fill();

    // Gentle ridge curve across canopy
    cr.set_source_rgba(ar, ag, ab, 0.55);
    cr.set_line_width(1.4);
    for px in 0..=40 {
        let t = px as f64 / 40.0;
        let x = t * w;
        let y = h * 0.72 - (t * PI * 2.2).sin() * 6.5 - (t * 4.5).cos() * 3.0;
        if px == 0 {
            cr.move_to(x, y);
        } else {
            cr.line_to(x, y);
        }
    }
    let _ = cr.stroke();

    // Five floating blossom dots
    let petals = [(0.16, 0.28), (0.31, 0.52), (0.58, 0.26), (0.76, 0.44), (0.91, 0.24)];
    for &(px, py) in &petals {
        cr.set_source_rgba(ar, ag, ab, 0.78);
        cr.arc(w * px, h * py, 2.5, 0.0, 2.0 * PI);
        let _ = cr.fill();
    }

    let tmp = st.temp_c.map(|c| format!("{c:.0}°C")).unwrap_or_else(|| "—".into());
    draw_mono(
        cr,
        12.0,
        21.0,
        &format!("SPRING TELEMETRY  •  CPU {:02.0}%  •  RAM {:.1}G  •  {}", st.cpu_pct, st.ram_used_g, tmp),
        fr,
        fg,
        fb,
        0.90,
        9.4,
        true,
    );
}

/// Swiss Editorial Left Pillar Canvas (Theme 11)
pub fn draw_swiss_poster_pillar(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;

    cr.set_source_rgba(ar, ag, ab, 0.96);
    cr.rectangle(0.0, 0.0, w, h);
    let _ = cr.fill();

    // Ink text on accent background
    draw_mono(cr, 12.0, 22.0, "FOL.", 0.06, 0.06, 0.06, 0.85, 10.0, true);
    draw_mono(
        cr,
        10.0,
        74.0,
        &format!("{:02}", st.active_ws),
        0.05,
        0.05,
        0.05,
        0.95,
        52.0,
        true,
    );

    cr.set_source_rgba(0.05, 0.05, 0.05, 0.55);
    cr.set_line_width(1.2);
    cr.move_to(10.0, 88.0);
    cr.line_to(w - 10.0, 88.0);
    let _ = cr.stroke();

    draw_mono(cr, 12.0, 106.0, "GRID // 1:1", 0.05, 0.05, 0.05, 0.82, 8.8, true);
    draw_mono(cr, 12.0, 122.0, &format!("CPU {:02.0}%", st.cpu_pct), 0.05, 0.05, 0.05, 0.90, 9.2, true);
    draw_mono(cr, 12.0, 138.0, &format!("MEM {:.1}G", st.ram_used_g), 0.05, 0.05, 0.05, 0.90, 9.2, true);
    if let Some(c) = st.temp_c {
        draw_mono(cr, 12.0, 154.0, &format!("TMP {:.0}°C", c), 0.05, 0.05, 0.05, 0.90, 9.2, true);
    }
}

/// Japanese Minimalist Hanko Seal Canvas (Theme 4)
pub fn draw_zen_hanko_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let sz = w.min(h) - 2.0;
    let (ar, ag, ab) = st.accent_rgb;

    cr.set_source_rgba(ar, ag, ab, 0.94);
    cr.rectangle(1.0, 1.0, sz, sz);
    let _ = cr.fill();

    cr.set_source_rgba(0.98, 0.96, 0.92, 0.35);
    cr.set_line_width(1.0);
    cr.rectangle(3.5, 3.5, sz - 5.0, sz - 5.0);
    let _ = cr.stroke();

    let k = kanji_ws(st.active_ws);
    cr.select_font_face("Noto Sans CJK JP", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
    cr.set_font_size(22.0);
    let tx = cr
        .text_extents(k)
        .map(|e| (sz + 2.0 - e.width()) * 0.5 - e.x_bearing())
        .unwrap_or(11.0);
    let ty = cr
        .text_extents(k)
        .map(|e| (sz + 2.0 + e.height()) * 0.5)
        .unwrap_or(sz * 0.7);
    draw_text_face(cr, tx, ty, k, 0.98, 0.96, 0.92, 0.98, 22.0, true, "Noto Sans CJK JP");
}

/// Nordic / Everforest Topographic Ridge Canvas (Themes 1 & 5)
pub fn draw_contour_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry, botanical: bool) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;

    cr.set_source_rgba(ar, ag, ab, if botanical { 0.08 } else { 0.05 });
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.fill();

    // Smooth mountain / CPU curve
    cr.set_source_rgba(ar, ag, ab, 0.22);
    cr.move_to(0.0, h);
    for (i, &val) in st.cpu_hist.iter().enumerate() {
        let px = (i as f64 / (HIST_LEN - 1) as f64) * w;
        let base_wave = ((i as f64) * 0.35).sin().abs() * 6.0;
        let py = h - 6.0 - ((val / 100.0) * (h - 18.0)) - base_wave;
        cr.line_to(px, py.max(4.0));
    }
    cr.line_to(w, h);
    cr.close_path();
    let _ = cr.fill();

    cr.set_source_rgba(ar, ag, ab, 0.85);
    cr.set_line_width(1.4);
    for (i, &val) in st.cpu_hist.iter().enumerate() {
        let px = (i as f64 / (HIST_LEN - 1) as f64) * w;
        let base_wave = ((i as f64) * 0.35).sin().abs() * 6.0;
        let py = (h - 6.0 - ((val / 100.0) * (h - 18.0)) - base_wave).max(4.0);
        if i == 0 {
            cr.move_to(px, py);
        } else {
            cr.line_to(px, py);
        }
    }
    let _ = cr.stroke();

    let lbl = if botanical {
        format!("MIST CONTOUR  •  CPU {:02.0}%  •  RAM {:.1}G", st.cpu_pct, st.ram_used_g)
    } else {
        format!("FJORD TELEMETRY  •  CPU {:02.0}%  •  RAM {:.1}G", st.cpu_pct, st.ram_used_g)
    };
    draw_mono(cr, 10.0, 15.0, &lbl, fr, fg, fb, 0.88, 9.0, true);
}

/// Blueprint Cyanotype Technical CAD Sheet Widget (Theme 16)
pub fn draw_blueprint_cad_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;

    cr.set_source_rgba(0.03, 0.08, 0.16, 0.72);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.fill();

    // Fine millimeter orthographic grid
    cr.set_source_rgba(ar, ag, ab, 0.10);
    cr.set_line_width(0.8);
    let mut gx = 16.0;
    while gx < w {
        cr.move_to(gx, 1.0);
        cr.line_to(gx, h - 1.0);
        gx += 16.0;
    }
    let mut gy = 16.0;
    while gy < h {
        cr.move_to(1.0, gy);
        cr.line_to(w - 1.0, gy);
        gy += 16.0;
    }
    let _ = cr.stroke();

    // Outer technical frame & corner crop marks
    cr.set_source_rgba(ar, ag, ab, 0.78);
    cr.set_line_width(1.1);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.stroke();

    // Left CAD Compass Reticle
    let rx = 46.0;
    let ry = h * 0.50;
    cr.set_source_rgba(ar, ag, ab, 0.75);
    cr.set_line_width(1.0);
    cr.arc(rx, ry, 24.0, 0.0, 2.0 * PI);
    let _ = cr.stroke();
    cr.set_source_rgba(ar, ag, ab, 0.35);
    cr.arc(rx, ry, 14.0, 0.0, 2.0 * PI);
    let _ = cr.stroke();
    cr.move_to(rx - 30.0, ry);
    cr.line_to(rx + 30.0, ry);
    cr.move_to(rx, ry - 30.0);
    cr.line_to(rx, ry + 30.0);
    let _ = cr.stroke();

    // Vertical divider
    cr.set_source_rgba(ar, ag, ab, 0.45);
    cr.move_to(92.0, 4.0);
    cr.line_to(92.0, h - 4.0);
    let _ = cr.stroke();

    // Right dimensional specifications + scaled meters
    let dim_txt = if st.has_win {
        format!(
            "VIEWPORT {}x{}  •  TARGET: {} [{}x{}]  •  WS {:02}",
            st.mon_w,
            st.mon_h,
            st.win_class.to_uppercase(),
            st.win_w,
            st.win_h,
            st.active_ws
        )
    } else {
        format!("VIEWPORT {}x{} @ {}HZ  •  PRANCHA SOB-016  •  WS {:02}", st.mon_w, st.mon_h, st.mon_hz, st.active_ws)
    };
    draw_mono(cr, 104.0, 17.0, &dim_txt, ar, ag, ab, 0.94, 8.8, true);

    draw_mono(cr, 104.0, 38.0, &format!("CPU {:02.0}%", st.cpu_pct), fr, fg, fb, 0.88, 9.0, true);
    draw_segmented_meter(cr, 168.0, 29.0, w - 182.0, 8.0, st.cpu_pct / 100.0, 18, ar, ag, ab, fr, fg, fb);

    draw_mono(cr, 104.0, 56.0, &format!("MEM {:.1}G", st.ram_used_g), fr, fg, fb, 0.88, 9.0, true);
    draw_segmented_meter(
        cr,
        168.0,
        47.0,
        w - 182.0,
        8.0,
        st.ram_used_g / st.ram_total_g.max(1.0),
        18,
        ar,
        ag,
        ab,
        fr,
        fg,
        fb,
    );

    let tmp_txt = st.temp_c.map(|c| format!("{c:.0}°C")).unwrap_or_else(|| "—".into());
    draw_mono(
        cr,
        104.0,
        h - 10.0,
        &format!("ESCALA 1:1  //  THERM {}  //  UPTIME {}", tmp_txt, st.uptime),
        fr,
        fg,
        fb,
        0.72,
        8.6,
        false,
    );
}

/// Portal C-137 Vertical Portal-Gun Glass Tube & Plasma Reactor Widget (Theme 17)
pub fn draw_portal_fluid_tube_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;
    let mix = |a: f64, b: f64, t: f64| (a * (1.0 - t) + b * t).clamp(0.0, 1.0);
    let (hr, hg, hb) = (mix(ar, fr, 0.48), mix(ag, fg, 0.48), mix(ab, fb, 0.48));
    let (dr, dg, db) = (ar * 0.52, ag * 0.52, ab * 0.52);

    // Metal chassis backing tinted by live wallpaper accent
    cr.set_source_rgba(ar * 0.08, ag * 0.08, ab * 0.08, 0.90);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.fill();
    cr.set_source_rgba(ar, ag, ab, 0.68);
    cr.set_line_width(1.2);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.stroke();

    // Top dome of the Portal Gun fluid vial
    let cx = w * 0.5;
    let tube_w = 54.0;
    let tube_x = cx - tube_w * 0.5;
    let dome_cy = 34.0;
    let dome_r = tube_w * 0.5;
    let tube_bot = h - 78.0;

    // Metal cap rings & emitter prongs at bottom of glass tube
    cr.set_source_rgba(mix(0.54, ar, 0.22), mix(0.58, ag, 0.22), mix(0.58, ab, 0.22), 0.85);
    cr.rectangle(tube_x - 4.0, dome_cy + (tube_bot - dome_cy) - 4.0, tube_w + 8.0, 9.0);
    let _ = cr.fill();
    cr.set_source_rgba(ar, ag, ab, 0.92);
    cr.rectangle(cx - 18.0, dome_cy + (tube_bot - dome_cy) + 5.0, 6.0, 4.0);
    cr.rectangle(cx - 3.0, dome_cy + (tube_bot - dome_cy) + 5.0, 6.0, 5.0);
    cr.rectangle(cx + 12.0, dome_cy + (tube_bot - dome_cy) + 5.0, 6.0, 4.0);
    let _ = cr.fill();

    // Inner glass chamber clipping silhouette (arched dome + cylinder)
    cr.save().ok();
    cr.arc(cx, dome_cy, dome_r, PI, 2.0 * PI);
    cr.line_to(tube_x + tube_w, tube_bot - 4.0);
    cr.line_to(tube_x, tube_bot - 4.0);
    cr.close_path();
    cr.clip();

    cr.set_source_rgba(ar * 0.05, ag * 0.05, ab * 0.05, 0.94);
    cr.paint().ok();

    // Dynamic fluid fill driven by RAM + Matugen accent
    let fluid_frac = (0.35 + (st.ram_used_g / st.ram_total_g.max(1.0)) * 0.52).clamp(0.28, 0.92);
    let full_h = (tube_bot - 4.0) - (dome_cy - dome_r);
    let level_y = (tube_bot - 4.0) - full_h * fluid_frac;

    let fgrad = cairo::LinearGradient::new(tube_x, level_y, tube_x, tube_bot);
    fgrad.add_color_stop_rgba(0.0, hr, hg, hb, 0.96);
    fgrad.add_color_stop_rgba(0.35, ar, ag, ab, 0.92);
    fgrad.add_color_stop_rgba(1.0, dr, dg, db, 0.95);
    let _ = cr.set_source(&fgrad);
    cr.rectangle(tube_x, level_y, tube_w, tube_bot - level_y);
    let _ = cr.fill();

    // Meniscus highlight + swirling portal bubbles inside fluid
    cr.set_source_rgba(hr, hg, hb, 0.94);
    cr.set_line_width(1.6);
    cr.move_to(tube_x, level_y);
    cr.line_to(tube_x + tube_w, level_y);
    let _ = cr.stroke();

    let phase = (st.cpu_pct * 0.05) + (st.active_ws as f64 * 0.7);
    for (i, &(bx, by_off, br)) in [
        (0.32, 0.22, 3.6),
        (0.68, 0.44, 4.4),
        (0.45, 0.65, 2.8),
        (0.72, 0.82, 3.2),
        (0.28, 0.86, 2.3),
    ]
    .iter()
    .enumerate()
    {
        let px = tube_x + bx * tube_w + (phase + i as f64).sin() * 2.5;
        let py = level_y + 10.0 + by_off * (tube_bot - level_y - 18.0).max(16.0);
        cr.set_source_rgba(mix(ar, 1.0, 0.70), mix(ag, 1.0, 0.70), mix(ab, 1.0, 0.70), 0.75);
        cr.arc(px, py, br, 0.0, 2.0 * PI);
        let _ = cr.fill();
    }

    // Specular vertical glass streak
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.22);
    cr.set_line_width(2.2);
    cr.move_to(tube_x + 7.0, dome_cy - 10.0);
    cr.line_to(tube_x + 7.0, tube_bot - 12.0);
    let _ = cr.stroke();
    cr.restore().ok();

    // Glass dome outline + graduation ticks
    cr.set_source_rgba(hr, hg, hb, 0.85);
    cr.set_line_width(1.4);
    cr.arc(cx, dome_cy, dome_r, PI, 2.0 * PI);
    cr.line_to(tube_x + tube_w, tube_bot - 4.0);
    cr.line_to(tube_x, tube_bot - 4.0);
    cr.close_path();
    let _ = cr.stroke();

    cr.set_source_rgba(fr, fg, fb, 0.55);
    cr.set_line_width(0.9);
    for t in 1..6 {
        let ty = dome_cy + (t as f64 / 6.0) * (tube_bot - dome_cy - 6.0);
        cr.move_to(tube_x + tube_w - 7.0, ty);
        cr.line_to(tube_x + tube_w, ty);
    }
    let _ = cr.stroke();

    // Compact readout beneath tube
    let tmp_txt = st.temp_c.map(|c| format!("{c:.0}°C")).unwrap_or_else(|| "—".into());
    draw_mono(cr, 12.0, h - 54.0, &format!("DIM  C-{:02} · C137", st.active_ws.max(1)), hr, hg, hb, 0.96, 8.8, true);
    draw_mono(cr, 12.0, h - 38.0, &format!("FLUID  {:02.0}%", st.cpu_pct), ar, ag, ab, 0.94, 8.8, true);
    draw_mono(cr, 12.0, h - 23.0, &format!("PLASMA {:.1}G", st.ram_used_g), hr, hg, hb, 0.92, 8.8, true);
    draw_mono(cr, 12.0, h - 8.0, &format!("CORE   {}", tmp_txt), fr, fg, fb, 0.78, 8.4, false);
}

/// Baphomet Sigil Tall Centered Altar Medallion, Moon Phase & Chaldean Oracle (Theme 18)
pub fn draw_baphomet_altar_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let oracle = current_oracle(st.cpu_pct, st.temp_c);
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;
    let mix = |a: f64, b: f64, t: f64| (a * (1.0 - t) + b * t).clamp(0.0, 1.0);
    let hi = (mix(ar, fr, 0.42), mix(ag, fg, 0.42), mix(ab, fb, 0.42));
    let deep = (ar * 0.72, ag * 0.58, ab * 0.78);

    // Deep obsidian altar slab subtly tinted by active wallpaper
    cr.set_source_rgba(ar * 0.06, ag * 0.05, ab * 0.06, 0.94);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.fill();

    // Double grimoire rule in live Matugen accent
    cr.set_source_rgba(ar, ag, ab, 0.86);
    cr.set_line_width(1.2);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.stroke();
    cr.set_source_rgba(deep.0, deep.1, deep.2, 0.62);
    cr.set_line_width(0.9);
    cr.rectangle(3.5, 3.5, w - 7.0, h - 7.0);
    let _ = cr.stroke();

    // Centered Hermetic Pentagram Medallion
    let cx = w * 0.5;
    let cy = 81.0;
    let r_outer = 47.0;
    let r_inner = 40.0;

    let glow = cairo::RadialGradient::new(cx, cy, 4.0, cx, cy, 56.0);
    glow.add_color_stop_rgba(0.0, ar, ag, ab, 0.42);
    glow.add_color_stop_rgba(0.55, hi.0, hi.1, hi.2, 0.18);
    glow.add_color_stop_rgba(1.0, ar * 0.05, ag * 0.05, ab * 0.05, 0.0);
    let _ = cr.set_source(&glow);
    cr.arc(cx, cy, 56.0, 0.0, 2.0 * PI);
    let _ = cr.fill();

    // Flame crown atop the medallion
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.94);
    cr.move_to(cx, 10.0);
    cr.curve_to(cx + 6.5, 17.5, cx + 4.2, 23.5, cx, 25.5);
    cr.curve_to(cx - 4.2, 23.5, cx - 6.5, 17.5, cx, 10.0);
    let _ = cr.fill();
    cr.set_source_rgba(ar, ag, ab, 0.92);
    cr.arc(cx, 20.5, 2.4, 0.0, 2.0 * PI);
    let _ = cr.fill();

    // Concentric zodiac rings
    cr.set_source_rgba(ar, ag, ab, 0.90);
    cr.set_line_width(1.25);
    cr.arc(cx, cy, r_outer, 0.0, 2.0 * PI);
    let _ = cr.stroke();
    cr.set_source_rgba(ar, ag, ab, 0.50);
    cr.arc(cx, cy, r_inner, 0.0, 2.0 * PI);
    let _ = cr.stroke();
    for i in 0..12 {
        let a = (i as f64) * (PI / 6.0);
        cr.move_to(cx + r_inner * a.cos(), cy + r_inner * a.sin());
        cr.line_to(cx + r_outer * a.cos(), cy + r_outer * a.sin());
    }
    let _ = cr.stroke();

    // Inverted pentagram star + highlight vertex nodes
    let pts: Vec<(f64, f64)> = (0..5)
        .map(|k| {
            let a = (PI * 0.5) + (k as f64) * (2.0 * PI / 5.0);
            (cx + (r_inner - 2.0) * a.cos(), cy + (r_inner - 2.0) * a.sin())
        })
        .collect();
    let order = [0usize, 2, 4, 1, 3, 0];
    cr.set_source_rgba(ar, ag, ab, 0.96);
    cr.set_line_width(1.85);
    for (idx, &vi) in order.iter().enumerate() {
        let (px, py) = pts[vi];
        if idx == 0 {
            cr.move_to(px, py);
        } else {
            cr.line_to(px, py);
        }
    }
    let _ = cr.stroke();

    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.96);
    for &(px, py) in &pts {
        cr.arc(px, py, 2.0, 0.0, 2.0 * PI);
        let _ = cr.fill();
    }

    // Left column: Tabula Cuneiform, Live Moon Phase Orb, Sulfur (CPU), Opus Stage
    let ws = st.active_ws.max(1);
    let tmp_txt = st.temp_c.map(|c| format!("{c:.0}°C")).unwrap_or_else(|| "—".into());

    draw_tabula_cuneiform(cr, 12.0, 21.0, "TABULA ", ws, &format!(" · {}HZ", st.mon_hz), hi.0, hi.1, hi.2, 0.96, 8.8);
    draw_moon_disc(cr, 23.0, 48.0, 10.0, oracle.moon_phase, (ar, ag, ab), hi);
    draw_mono(cr, 39.0, 45.0, &format!("LUNA {}%", oracle.moon_illum), hi.0, hi.1, hi.2, 0.96, 8.6, true);
    draw_mono(cr, 39.0, 57.5, oracle.moon_short, ar, ag, ab, 0.84, 7.6, true);
    draw_mono(cr, 12.0, 86.0, &format!("SULFUR {:02.0}%", st.cpu_pct), fr, fg, fb, 0.92, 8.4, true);
    draw_segmented_meter(cr, 12.0, 93.0, 124.0, 7.0, st.cpu_pct / 100.0, 10, ar, ag, ab, fr, fg, fb);
    draw_mono(cr, 12.0, 123.0, &format!("OPUS // {}", oracle.opus_stage), hi.0, hi.1, hi.2, 0.90, 8.0, true);

    // Right column anchored to right margin so it stays symmetric at any container width
    let rx = w - 140.0;
    draw_mono(cr, rx, 21.0, &format!("IGNIS {tmp_txt}"), hi.0, hi.1, hi.2, 0.96, 8.8, true);
    draw_planet_symbol(cr, rx + 5.5, 42.2, 4.8, oracle.planet_genitive, hi);
    draw_mono(cr, rx + 14.5, 45.0, &format!("HORA {}", oracle.planet_genitive), hi.0, hi.1, hi.2, 0.96, 8.6, true);
    draw_mono(cr, rx, 57.5, &format!("METALLUM {}", oracle.planet_metal), ar, ag, ab, 0.82, 7.6, true);
    draw_mono(cr, rx, 86.0, &format!("AETHER {:.1}G", st.ram_used_g), fr, fg, fb, 0.92, 8.4, true);
    draw_segmented_meter(
        cr,
        rx,
        93.0,
        126.0,
        7.0,
        st.ram_used_g / st.ram_total_g.max(1.0),
        10,
        hi.0,
        hi.1,
        hi.2,
        fr,
        fg,
        fb,
    );
    draw_mono(cr, rx, 123.0, &format!("UP {}", st.uptime), fr, fg, fb, 0.78, 8.0, false);

    // Bottom Hermetic Motto & Full Lunar Phase Strip
    cr.set_source_rgba(ar, ag, ab, 0.36);
    cr.set_line_width(0.85);
    cr.move_to(10.0, h - 28.0);
    cr.line_to(w - 10.0, h - 28.0);
    let _ = cr.stroke();

    draw_mono(cr, 12.0, h - 11.0, "SOLVE", ar, ag, ab, 0.86, 8.1, true);
    cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
    cr.set_font_size(8.0);
    if let Ok(ext) = cr.text_extents(oracle.moon_latin) {
        draw_mono(
            cr,
            (w - ext.width()) * 0.5,
            h - 11.0,
            oracle.moon_latin,
            hi.0,
            hi.1,
            hi.2,
            0.88,
            8.0,
            true,
        );
    }
    draw_mono(cr, w - 78.0, h - 11.0, "ET COAGULA", ar, ag, ab, 0.86, 8.1, true);
}
