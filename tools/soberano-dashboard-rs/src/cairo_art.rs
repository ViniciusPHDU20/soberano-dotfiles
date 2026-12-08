use gtk4::cairo;
use std::f64::consts::PI;

use crate::creative_fx;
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

/// Theme 19 — Chronos Astrolabe: Live Mechanical Tourbillon & Celestial Meridian Dial
pub fn draw_horology_astrolabe_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;
    let hi = (ar * 0.50 + fr * 0.50, ag * 0.50 + fg * 0.50, ab * 0.50 + fb * 0.50);
    let ch = creative_fx::chronos_now(st.cpu_pct);

    // Deep obsidian observatory plate with engraved double bezel
    cr.set_source_rgba(0.02, 0.03, 0.06, 0.78);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.fill();
    cr.set_source_rgba(ar, ag, ab, 0.65);
    cr.set_line_width(1.1);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.stroke();
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.22);
    cr.set_line_width(0.7);
    cr.rectangle(4.5, 4.5, w - 9.0, h - 9.0);
    let _ = cr.stroke();

    // Left Astrolabe Celestial Wheel
    let cx = 84.0;
    let cy = h * 0.5;
    let r_out = (h * 0.42).min(64.0);
    let r_mid = r_out * 0.74;
    let r_in = r_out * 0.42;

    // Subtle radial ambient behind armillary sphere
    let glow = cairo::RadialGradient::new(cx, cy, 4.0, cx, cy, r_out * 1.15);
    glow.add_color_stop_rgba(0.0, ar, ag, ab, 0.24);
    glow.add_color_stop_rgba(1.0, ar, ag, ab, 0.0);
    let _ = cr.set_source(&glow);
    cr.arc(cx, cy, r_out * 1.15, 0.0, 2.0 * PI);
    let _ = cr.fill();

    // Outer engraved degree ring (36 divisions)
    cr.set_source_rgba(ar, ag, ab, 0.80);
    cr.set_line_width(1.2);
    cr.arc(cx, cy, r_out, 0.0, 2.0 * PI);
    let _ = cr.stroke();
    for i in 0..36 {
        let a = i as f64 * (2.0 * PI / 36.0);
        let major = i % 3 == 0;
        let len = if major { 6.5 } else { 3.2 };
        cr.set_source_rgba(hi.0, hi.1, hi.2, if major { 0.85 } else { 0.36 });
        cr.set_line_width(if major { 1.1 } else { 0.7 });
        cr.move_to(cx + a.cos() * (r_out - len), cy + a.sin() * (r_out - len));
        cr.line_to(cx + a.cos() * r_out, cy + a.sin() * r_out);
        let _ = cr.stroke();
    }

    // Offset ecliptic orbital ring (classic astrolabe rete)
    cr.set_source_rgba(ar, ag, ab, 0.52);
    cr.set_line_width(1.0);
    cr.arc(cx + 6.0, cy - 4.0, r_mid * 0.86, 0.0, 2.0 * PI);
    let _ = cr.stroke();

    // Rotating planetary gear inside tourbillon cage
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.76);
    cr.set_line_width(1.0);
    cr.arc(cx, cy, r_in, 0.0, 2.0 * PI);
    let _ = cr.stroke();
    for t in 0..12 {
        let a = ch.gear_angle + t as f64 * (2.0 * PI / 12.0);
        cr.move_to(cx + a.cos() * (r_in - 2.0), cy + a.sin() * (r_in - 2.0));
        cr.line_to(cx + a.cos() * (r_in + 4.0), cy + a.sin() * (r_in + 4.0));
    }
    let _ = cr.stroke();

    // GMST meridian hand + oscillating balance wheel bar
    let gmst_rad = (ch.gmst_deg - 90.0).to_radians();
    cr.set_source_rgba(ar, ag, ab, 0.96);
    cr.set_line_width(1.6);
    cr.move_to(cx - gmst_rad.cos() * 10.0, cy - gmst_rad.sin() * 10.0);
    cr.line_to(cx + gmst_rad.cos() * (r_out - 4.0), cy + gmst_rad.sin() * (r_out - 4.0));
    let _ = cr.stroke();
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.98);
    cr.arc(cx, cy, 3.0, 0.0, 2.0 * PI);
    let _ = cr.fill();

    // Right Observatory Horology Registers
    let rx = 166.0;
    let rw = (w - rx - 14.0).max(120.0);
    draw_mono(cr, rx, 26.0, &format!("INTERNET TIME  @{:05.1} .BEATS", ch.beats), hi.0, hi.1, hi.2, 0.96, 9.2, true);
    draw_mono(cr, rx, 44.0, &format!("GMST {:05.1}°  ·  UTC {}:{:02}", ch.gmst_deg, ch.utc_hm, ch.utc_sec), ar, ag, ab, 0.88, 8.4, true);

    draw_mono(cr, rx, 70.0, &format!("ESCAPEMENT CPU {:02.0}%", st.cpu_pct), fr, fg, fb, 0.86, 8.0, true);
    draw_segmented_meter(cr, rx, 77.0, rw, 7.0, st.cpu_pct / 100.0, 14, ar, ag, ab, fr, fg, fb);

    let ram_f = st.ram_used_g / st.ram_total_g.max(1.0);
    draw_mono(cr, rx, 102.0, &format!("MAINSPRING RAM {:.1}/{:.0}G", st.ram_used_g, st.ram_total_g), fr, fg, fb, 0.86, 8.0, true);
    draw_segmented_meter(cr, rx, 109.0, rw, 7.0, ram_f, 14, hi.0, hi.1, hi.2, fr, fg, fb);

    let tmp_s = st.temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "—".into());
    draw_mono(cr, rx, h - 13.0, &format!("ORBIT {:02}  ·  TEMP {}  ·  UP {}", st.active_ws.max(1), tmp_s, st.uptime), fr, fg, fb, 0.72, 7.8, false);
}

/// Theme 20 — Radar Sonar: Circular Live PPI Scope with Sweep Beam & Telemetry Blips
pub fn draw_radar_ppi_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;
    let hi = (ar * 0.56 + fr * 0.44, ag * 0.56 + fg * 0.44, ab * 0.56 + fb * 0.44);
    let now = creative_fx::unix_secs_f64();
    let sweep_deg = creative_fx::sonar_sweep_deg(now);
    let sweep_rad = (sweep_deg - 90.0).to_radians();

    cr.set_source_rgba(0.01, 0.04, 0.06, 0.84);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.fill();
    cr.set_source_rgba(ar, ag, ab, 0.58);
    cr.set_line_width(1.1);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.stroke();

    // Circular PPI Scope on Left
    let cx = 84.0;
    let cy = h * 0.5;
    let rad = (h * 0.43).min(64.0);

    // Concentric range rings
    for ring in [1.0, 0.68, 0.36] {
        cr.set_source_rgba(ar, ag, ab, if ring == 1.0 { 0.62 } else { 0.26 });
        cr.set_line_width(if ring == 1.0 { 1.1 } else { 0.75 });
        cr.arc(cx, cy, rad * ring, 0.0, 2.0 * PI);
        let _ = cr.stroke();
    }
    // Crosshairs
    cr.set_source_rgba(ar, ag, ab, 0.24);
    cr.set_line_width(0.7);
    cr.move_to(cx - rad, cy);
    cr.line_to(cx + rad, cy);
    cr.move_to(cx, cy - rad);
    cr.line_to(cx, cy + rad);
    let _ = cr.stroke();

    // Sweeping phosphor fade wedge (8 layered slices for smooth afterglow)
    for k in 0..8 {
        let a0 = sweep_rad - (k as f64 + 1.0) * 0.11;
        let a1 = sweep_rad - (k as f64) * 0.11;
        let alpha = 0.28 * (1.0 - k as f64 / 8.5);
        cr.set_source_rgba(ar, ag, ab, alpha);
        cr.move_to(cx, cy);
        cr.arc(cx, cy, rad, a0, a1);
        cr.close_path();
        let _ = cr.fill();
    }
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.96);
    cr.set_line_width(1.5);
    cr.move_to(cx, cy);
    cr.line_to(cx + sweep_rad.cos() * rad, cy + sweep_rad.sin() * rad);
    let _ = cr.stroke();

    // Deterministic telemetry blips (CPU, MEM, THM, NET, SEC)
    let ram_f = st.ram_used_g / st.ram_total_g.max(1.0);
    let blips = creative_fx::sonar_blips(st.cpu_pct, ram_f, st.temp_c, 64.0, st.active_ws as i32);
    for b in blips {
        let bx = cx + b.angle_rad.cos() * (b.radius * (rad - 6.0));
        let by = cy + b.angle_rad.sin() * (b.radius * (rad - 6.0));
        cr.set_source_rgba(ar, ag, ab, 0.28 * b.strength);
        cr.arc(bx, by, 6.0, 0.0, 2.0 * PI);
        let _ = cr.fill();
        cr.set_source_rgba(hi.0, hi.1, hi.2, 0.95);
        cr.arc(bx, by, 2.3, 0.0, 2.0 * PI);
        let _ = cr.fill();
    }

    // Right Telemetry Oscilloscope & Bearing Panel
    let rx = 166.0;
    let rw = (w - rx - 14.0).max(120.0);
    draw_mono(cr, rx, 24.0, &format!("PPI AZIMUTH {:03.0}°  ·  SEC {:02}", sweep_deg, st.active_ws.max(1)), hi.0, hi.1, hi.2, 0.96, 9.0, true);

    // Live CPU History Oscilloscope Trace
    let oy = 34.0;
    let oh = 44.0;
    cr.set_source_rgba(ar, ag, ab, 0.12);
    cr.rectangle(rx, oy, rw, oh);
    let _ = cr.fill();
    cr.set_source_rgba(ar, ag, ab, 0.32);
    cr.set_line_width(0.7);
    cr.rectangle(rx, oy, rw, oh);
    let _ = cr.stroke();
    cr.set_source_rgba(ar, ag, ab, 0.94);
    cr.set_line_width(1.5);
    for (i, &v) in st.cpu_hist.iter().enumerate() {
        let px = rx + (i as f64 / (HIST_LEN - 1) as f64) * rw;
        let py = oy + oh - 3.0 - (v.clamp(0.0, 100.0) / 100.0) * (oh - 6.0);
        if i == 0 { cr.move_to(px, py); } else { cr.line_to(px, py); }
    }
    let _ = cr.stroke();

    draw_mono(cr, rx, 95.0, &format!("SONAR LOAD {:02.0}%  ·  MEM {:.1}/{:.0}G", st.cpu_pct, st.ram_used_g, st.ram_total_g), fr, fg, fb, 0.88, 8.2, true);
    draw_segmented_meter(cr, rx, 102.0, rw, 7.0, ram_f, 14, ar, ag, ab, fr, fg, fb);
    let tmp_s = st.temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "—".into());
    draw_mono(cr, rx, h - 12.0, &format!("THERMAL {}  ·  FOCUS {}  ·  UP {}", tmp_s, st.win_class.to_uppercase(), st.uptime), fr, fg, fb, 0.72, 7.6, false);
}

/// Theme 21 — Origami Paper: Sculpted Folded-Facet Tessellation & Golden Ratio Canvas
pub fn draw_origami_tessellation_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;
    let hi = (ar * 0.48 + fr * 0.52, ag * 0.48 + fg * 0.52, ab * 0.48 + fb * 0.52);
    let og = creative_fx::origami_from_size(1920, 1080, st.cpu_pct);

    // Matte architectural card stock surface
    cr.set_source_rgba(0.04, 0.04, 0.05, 0.82);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.fill();

    // Sculpted folded origami geometric facets across the canvas
    let fold_shift = (og.fold_angle - 18.0) * 0.35;
    let px = w * 0.34 + fold_shift;
    let py = h * 0.48;

    // Facet 1 (deep lit accent wing)
    cr.set_source_rgba(ar, ag, ab, 0.24);
    cr.move_to(0.0, 0.0);
    cr.line_to(px, py);
    cr.line_to(0.0, h);
    cr.close_path();
    let _ = cr.fill();

    // Facet 2 (crisp highlight ridge)
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.14);
    cr.move_to(0.0, 0.0);
    cr.line_to(w * 0.62, 0.0);
    cr.line_to(px, py);
    cr.close_path();
    let _ = cr.fill();

    // Facet 3 (diagonal shadow valley)
    cr.set_source_rgba(ar, ag, ab, 0.12);
    cr.move_to(px, py);
    cr.line_to(w, h * 0.24);
    cr.line_to(w, h);
    cr.line_to(w * 0.22, h);
    cr.close_path();
    let _ = cr.fill();

    // Razor-sharp crease lines
    cr.set_source_rgba(ar, ag, ab, 0.82);
    cr.set_line_width(1.2);
    cr.move_to(0.0, 0.0);
    cr.line_to(px, py);
    cr.line_to(w * 0.62, 0.0);
    cr.move_to(px, py);
    cr.line_to(0.0, h);
    cr.move_to(px, py);
    cr.line_to(w, h * 0.24);
    cr.move_to(px, py);
    cr.line_to(w * 0.22, h);
    let _ = cr.stroke();

    // Golden-ratio architectural frame inset on right
    let fx = w - 134.0;
    let fy = 16.0;
    let fw = 116.0;
    let fh = fw / creative_fx::PHI;
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.64);
    cr.set_line_width(1.0);
    cr.rectangle(fx, fy, fw, fh);
    let _ = cr.stroke();
    let sq = fh;
    cr.set_source_rgba(ar, ag, ab, 0.72);
    cr.move_to(fx + sq, fy);
    cr.line_to(fx + sq, fy + fh);
    let _ = cr.stroke();
    cr.set_source_rgba(ar, ag, ab, 0.88);
    cr.arc(fx + sq, fy + sq, sq, PI, 1.5 * PI);
    let _ = cr.stroke();

    // Telemetry Typography
    draw_mono(cr, 14.0, 24.0, &format!("ORIGAMI FOLD {:.0}°  ·  φ {}%", og.fold_angle, og.phi_pct), hi.0, hi.1, hi.2, 0.96, 8.8, true);
    draw_mono(cr, 14.0, h - 32.0, &format!("CPU {:02.0}%  ·  MEM {:.1}/{:.0}G", st.cpu_pct, st.ram_used_g, st.ram_total_g), fr, fg, fb, 0.90, 8.4, true);
    draw_segmented_meter(cr, 14.0, h - 22.0, w - 28.0, 6.0, st.cpu_pct / 100.0, 16, ar, ag, ab, fr, fg, fb);

    cr.set_source_rgba(ar, ag, ab, 0.68);
    cr.set_line_width(1.1);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.stroke();
}

/// Theme 22 — Synthwave Tape: Live Dual Analog VU-Meters & Spinning Mastering Reels
pub fn draw_tape_deck_vu_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;
    let hi = (ar * 0.55 + fr * 0.45, ag * 0.55 + fg * 0.45, ab * 0.55 + fb * 0.45);
    let lv = creative_fx::tape_from_bands(&st.audio_bands, st.audio_peak, creative_fx::unix_secs_f64());

    // Anodized dark mastering deck bezel
    cr.set_source_rgba(0.03, 0.02, 0.05, 0.86);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.fill();
    cr.set_source_rgba(ar, ag, ab, 0.66);
    cr.set_line_width(1.1);
    cr.rectangle(0.5, 0.5, w - 1.0, h - 1.0);
    let _ = cr.stroke();

    // Helper: Illuminated Analog VU Meter Box
    let draw_vu = |x: f64, y: f64, mw: f64, mh: f64, label: &str, level: f64, db: f64| {
        // Warm backlit analog meter window
        let bg = cairo::LinearGradient::new(x, y, x, y + mh);
        bg.add_color_stop_rgba(0.0, ar, ag, ab, 0.22);
        bg.add_color_stop_rgba(1.0, ar, ag, ab, 0.07);
        let _ = cr.set_source(&bg);
        cr.rectangle(x, y, mw, mh);
        let _ = cr.fill();
        cr.set_source_rgba(ar, ag, ab, 0.55);
        cr.set_line_width(1.0);
        cr.rectangle(x, y, mw, mh);
        let _ = cr.stroke();

        // Scale arc & calibrated ticks (-20 to +3 dB)
        let px = x + mw * 0.5;
        let py = y + mh + 12.0;
        let r = mh * 0.94;
        let a_min = -2.26;
        let a_max = -0.88;
        cr.set_source_rgba(fr, fg, fb, 0.58);
        cr.set_line_width(1.0);
        cr.arc(px, py, r, a_min, -1.16);
        let _ = cr.stroke();
        // Hot zone arc (0..+3 dB)
        cr.set_source_rgba(ar, ag, ab, 0.96);
        cr.set_line_width(2.2);
        cr.arc(px, py, r, -1.16, a_max);
        let _ = cr.stroke();

        for i in 0..=8 {
            let t = i as f64 / 8.0;
            let a = a_min + t * (a_max - a_min);
            cr.set_source_rgba(hi.0, hi.1, hi.2, if i >= 6 { 0.95 } else { 0.55 });
            cr.set_line_width(1.0);
            cr.move_to(px + a.cos() * (r - 5.0), py + a.sin() * (r - 5.0));
            cr.line_to(px + a.cos() * (r + 1.5), py + a.sin() * (r + 1.5));
            let _ = cr.stroke();
        }

        // Moving VU needle
        let ang = a_min + level.clamp(0.02, 1.0) * (a_max - a_min);
        cr.set_source_rgba(hi.0, hi.1, hi.2, 0.98);
        cr.set_line_width(1.7);
        cr.move_to(px, py);
        cr.line_to(px + ang.cos() * (r + 2.0), py + ang.sin() * (r + 2.0));
        let _ = cr.stroke();

        draw_mono(cr, x + 7.0, y + 14.0, label, hi.0, hi.1, hi.2, 0.92, 8.2, true);
        draw_mono(cr, x + mw - 42.0, y + 14.0, &format!("{:+.0}dB", db), fr, fg, fb, 0.78, 7.6, true);
    };

    let vu_w = (w - 36.0) * 0.5;
    let vu_h = 68.0;
    draw_vu(12.0, 12.0, vu_w, vu_h, "VU-L", lv.vu_left, lv.db_left);
    draw_vu(24.0 + vu_w, 12.0, vu_w, vu_h, "VU-R", lv.vu_right, lv.db_right);

    // Lower Twin Spinning Magnetic Tape Reels + Transport Status
    let ry = h - 22.0;
    for (cx, off) in [(32.0, 0.0), (w - 32.0, 0.9)] {
        cr.set_source_rgba(ar, ag, ab, 0.78);
        cr.set_line_width(1.2);
        cr.arc(cx, ry, 13.0, 0.0, 2.0 * PI);
        let _ = cr.stroke();
        cr.set_source_rgba(hi.0, hi.1, hi.2, 0.86);
        for k in 0..3 {
            let a = lv.reel_angle + off + k as f64 * (2.0 * PI / 3.0);
            cr.move_to(cx + a.cos() * 3.0, ry + a.sin() * 3.0);
            cr.line_to(cx + a.cos() * 11.5, ry + a.sin() * 11.5);
        }
        let _ = cr.stroke();
    }
    let play_lbl = if st.audio_peak > 0.015 { "▶ MASTERING LIVE" } else { "▪ DECK STANDBY" };
    draw_mono(cr, 62.0, ry + 3.5, &format!("{}  ·  TRK A{:02}  ·  CPU {:02.0}%", play_lbl, st.active_ws.max(1), st.cpu_pct), hi.0, hi.1, hi.2, 0.90, 8.3, true);
}

/// Theme 23 — Biolum Reef: Abyssal Organic Bioluminescent Coral & Cellular Pulse Graph
pub fn draw_biolum_reef_canvas(cr: &cairo::Context, w: i32, h: i32, st: &LiveTelemetry) {
    let w = w as f64;
    let h = h as f64;
    let (ar, ag, ab) = st.accent_rgb;
    let (fr, fg, fb) = st.fg_rgb;
    let hi = (ar * 0.45 + fr * 0.55, ag * 0.45 + fg * 0.55, ab * 0.45 + fb * 0.55);
    let ram_f = (st.ram_used_g / st.ram_total_g.max(1.0)).clamp(0.0, 1.0);
    let bio = creative_fx::biolum_state(st.cpu_pct, ram_f, st.temp_c, creative_fx::unix_secs_f64());

    // Deep abyssal sanctuary capsule backdrop
    let bg = cairo::RadialGradient::new(w * 0.5, h * 0.5, 10.0, w * 0.5, h * 0.5, w * 0.6);
    bg.add_color_stop_rgba(0.0, ar, ag, ab, 0.16);
    bg.add_color_stop_rgba(1.0, 0.01, 0.02, 0.05, 0.84);
    let _ = cr.set_source(&bg);
    cr.rectangle(0.0, 0.0, w, h);
    let _ = cr.fill();

    // Flowing organic bioluminescent filaments
    let steps = 72;
    for (harm, amp, off, lw, a) in [(1.5, 14.0, 0.0, 2.2, 0.30), (2.4, 10.0, 1.6, 1.3, 0.82), (3.3, 6.5, 3.1, 0.9, 0.65)] {
        cr.set_source_rgba(ar, ag, ab, a);
        cr.set_line_width(lw);
        for i in 0..=steps {
            let xn = i as f64 / steps as f64;
            let px = 14.0 + xn * (w - 28.0);
            let py = h * 0.52 + creative_fx::filament_wave(xn, bio.phase + off, harm, amp);
            if i == 0 { cr.move_to(px, py); } else { cr.line_to(px, py); }
        }
        let _ = cr.stroke();
    }

    // 7 interconnected pulsing cellular coral nodes
    let mut nodes: Vec<(f64, f64, f64)> = Vec::with_capacity(7);
    for i in 0..7 {
        let xn = (i as f64 + 0.5) / 7.0;
        let nx = 22.0 + xn * (w - 44.0);
        let ny = h * 0.50 + creative_fx::filament_wave(xn, bio.phase + 0.5, 2.0, 15.0);
        let pulse = 0.5 + 0.5 * (bio.phase + i as f64 * 0.9).sin();
        nodes.push((nx, ny, pulse));
    }
    // Delicate synaptic coral bridges
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.25);
    cr.set_line_width(0.85);
    for pair in nodes.windows(2) {
        cr.move_to(pair[0].0, pair[0].1);
        cr.line_to(pair[1].0, pair[1].1);
    }
    let _ = cr.stroke();
    for (idx, &(nx, ny, pulse)) in nodes.iter().enumerate() {
        let active = (idx as i64 + 1) == st.active_ws.clamp(1, 7);
        let r_halo = if active { 16.0 + pulse * 4.0 } else { 9.0 + pulse * 3.0 };
        let g = cairo::RadialGradient::new(nx, ny, 1.0, nx, ny, r_halo);
        g.add_color_stop_rgba(0.0, hi.0, hi.1, hi.2, if active { 0.85 } else { 0.45 });
        g.add_color_stop_rgba(0.5, ar, ag, ab, if active { 0.36 } else { 0.16 });
        g.add_color_stop_rgba(1.0, ar, ag, ab, 0.0);
        let _ = cr.set_source(&g);
        cr.arc(nx, ny, r_halo, 0.0, 2.0 * PI);
        let _ = cr.fill();
        cr.set_source_rgba(hi.0, hi.1, hi.2, 0.96);
        cr.arc(nx, ny, if active { 3.5 } else { 2.1 }, 0.0, 2.0 * PI);
        let _ = cr.fill();
    }

    draw_mono(cr, 14.0, 20.0, &format!("BIOLUM {}  ·  {}m", bio.zone, bio.depth_m), hi.0, hi.1, hi.2, 0.94, 8.6, true);
    let tmp_s = st.temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "—".into());
    draw_mono(cr, 14.0, h - 12.0, &format!("PULSE {} bpm  ·  TEMP {}  ·  CPU {:02.0}%  ·  MEM {:.1}G", bio.bpm, tmp_s, st.cpu_pct, st.ram_used_g), fr, fg, fb, 0.84, 8.0, true);
}
