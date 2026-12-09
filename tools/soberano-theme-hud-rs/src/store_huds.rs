//! Original multi-edge Cairo/Rust HUD instruments for Soberano Store themes.
//! Each mode implements a genuinely distinct screen architecture (zero reskins):
//!   1. `viewfinder`      — Detached Bottom-Left & Bottom-Right floating corner sparkline pods (Quad-Corner)
//!   2. `telemetry-tower` — Right 64px vertical instrument tower (CPU/RAM radial gauges, PipeWire spectrum, waterfall)
//!   3. `lframe-rail`     — Flush Left 50px architectural spine miter-joined to a Top bar (Top+Left L-Frame)
//!   4. `bezel-pill`      — Vertically centered Right floating watch-bezel capsule (4 corners 100% open)
//!   5. `editorial-ticker`— Full-bleed Bottom 38px broadsheet telemetry & dual-sparkline ticker

use gtk4::cairo;
use gtk4::glib;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::creative_fx;
use crate::{active_font_or, draw_text, kanji_ws, HudState};

fn rounded_rect(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    if r <= 0.01 {
        cr.rectangle(x, y, w, h);
        return;
    }
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -FRAC_PI_2, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, FRAC_PI_2);
    cr.arc(x + r, y + h - r, r, FRAC_PI_2, PI);
    cr.arc(x + r, y + r, r, PI, 3.0 * FRAC_PI_2);
    cr.close_path();
}

fn draw_text_centered(
    cr: &cairo::Context,
    cx: f64,
    baseline_y: f64,
    text: &str,
    r: f64,
    g: f64,
    b: f64,
    a: f64,
    size: f64,
    bold: bool,
    mono: bool,
) {
    let fallback = if mono {
        "JetBrainsMono Nerd Font"
    } else {
        "Noto Serif"
    };
    let family = active_font_or(fallback);
    let weight = if bold {
        cairo::FontWeight::Bold
    } else {
        cairo::FontWeight::Normal
    };
    cr.select_font_face(&family, cairo::FontSlant::Normal, weight);
    cr.set_font_size(size);
    let tx = cr
        .text_extents(text)
        .map(|e| cx - (e.width() * 0.5 + e.x_bearing()))
        .unwrap_or(cx);
    cr.set_source_rgba(r, g, b, a);
    cr.move_to(tx, baseline_y);
    let _ = cr.show_text(text);
    cr.new_path();
}

#[allow(clippy::too_many_arguments)]
fn draw_text_centered_face(
    cr: &cairo::Context,
    cx: f64,
    baseline_y: f64,
    text: &str,
    r: f64,
    g: f64,
    b: f64,
    a: f64,
    size: f64,
    bold: bool,
    family: &str,
) {
    let weight = if bold {
        cairo::FontWeight::Bold
    } else {
        cairo::FontWeight::Normal
    };
    cr.select_font_face(family, cairo::FontSlant::Normal, weight);
    cr.set_font_size(size);
    let tx = cr
        .text_extents(text)
        .map(|e| cx - (e.width() * 0.5 + e.x_bearing()))
        .unwrap_or(cx);
    cr.set_source_rgba(r, g, b, a);
    cr.move_to(tx, baseline_y);
    let _ = cr.show_text(text);
    cr.new_path();
}

fn draw_text_right(
    cr: &cairo::Context,
    right_x: f64,
    baseline_y: f64,
    text: &str,
    r: f64,
    g: f64,
    b: f64,
    a: f64,
    size: f64,
    bold: bool,
    mono: bool,
) {
    let fallback = if mono {
        "JetBrainsMono Nerd Font"
    } else {
        "Noto Serif"
    };
    let family = active_font_or(fallback);
    let weight = if bold {
        cairo::FontWeight::Bold
    } else {
        cairo::FontWeight::Normal
    };
    cr.select_font_face(&family, cairo::FontSlant::Normal, weight);
    cr.set_font_size(size);
    let tx = cr
        .text_extents(text)
        .map(|e| right_x - (e.width() + e.x_bearing()))
        .unwrap_or(right_x);
    cr.set_source_rgba(r, g, b, a);
    cr.move_to(tx, baseline_y);
    let _ = cr.show_text(text);
    cr.new_path();
}

fn draw_sparkline(
    cr: &cairo::Context,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    samples: &[f64; 24],
    accent: (f64, f64, f64),
    hi: (f64, f64, f64),
) {
    let (ar, ag, ab) = accent;
    // Subtle 50% dashed reference line + baseline
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.14);
    cr.set_line_width(0.7);
    cr.move_to(x, y + h * 0.5);
    cr.line_to(x + w, y + h * 0.5);
    cr.move_to(x, y + h);
    cr.line_to(x + w, y + h);
    let _ = cr.stroke();

    // Filled area under sparkline
    cr.new_path();
    for (i, &raw) in samples.iter().enumerate() {
        let v = raw.clamp(0.03, 1.0);
        let px = x + (i as f64 / 23.0) * w;
        let py = y + h - v * (h - 2.0);
        if i == 0 {
            cr.move_to(px, y + h);
            cr.line_to(px, py);
        } else {
            cr.line_to(px, py);
        }
    }
    cr.line_to(x + w, y + h);
    cr.close_path();
    cr.set_source_rgba(ar, ag, ab, 0.22);
    let _ = cr.fill();

    // Crisp signal stroke
    cr.new_path();
    let mut last_y = y + h;
    for (i, &raw) in samples.iter().enumerate() {
        let v = raw.clamp(0.03, 1.0);
        let px = x + (i as f64 / 23.0) * w;
        let py = y + h - v * (h - 2.0);
        last_y = py;
        if i == 0 {
            cr.move_to(px, py);
        } else {
            cr.line_to(px, py);
        }
    }
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.92);
    cr.set_line_width(1.35);
    let _ = cr.stroke();

    // Glowing live head sample marker
    cr.set_source_rgba(ar, ag, ab, 0.40);
    cr.arc(x + w, last_y, 4.2, 0.0, TAU);
    let _ = cr.fill();
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.98);
    cr.arc(x + w, last_y, 2.0, 0.0, TAU);
    let _ = cr.fill();
}

fn draw_radial_gauge(
    cr: &cairo::Context,
    cx: f64,
    cy: f64,
    radius: f64,
    frac: f64,
    value_text: &str,
    sub_label: &str,
    accent: (f64, f64, f64),
    fg: (f64, f64, f64),
) {
    let (ar, ag, ab) = accent;
    let (fr, fg_c, fb) = fg;
    let start = PI * 0.75; // 135°
    let sweep = PI * 1.50; // 270° open-bottom cockpit arc

    // Track ring
    cr.new_path();
    cr.set_source_rgba(fr, fg_c, fb, 0.16);
    cr.set_line_width(3.0);
    cr.set_line_cap(cairo::LineCap::Round);
    cr.arc(cx, cy, radius, start, start + sweep);
    let _ = cr.stroke();

    // Active progress arc
    let clamped = frac.clamp(0.02, 1.0);
    cr.new_path();
    cr.set_source_rgba(ar, ag, ab, 0.96);
    cr.set_line_width(3.2);
    cr.arc(cx, cy, radius, start, start + sweep * clamped);
    let _ = cr.stroke();

    // Outer subtle tick dots at 0%, 50%, 100%
    for &t in &[0.0_f64, 0.5, 1.0] {
        let ang = start + sweep * t;
        let tx = cx + (radius + 4.5) * ang.cos();
        let ty = cy + (radius + 4.5) * ang.sin();
        cr.new_path();
        cr.set_source_rgba(fr, fg_c, fb, 0.35);
        cr.arc(tx, ty, 0.9, 0.0, TAU);
        let _ = cr.fill();
    }

    draw_text_centered(cr, cx, cy + 2.8, value_text, fr, fg_c, fb, 0.95, 9.2, true, true);
    draw_text_centered(cr, cx, cy + radius + 3.0, sub_label, ar, ag, ab, 0.85, 6.8, true, true);
}

// ============================================================================
// 1. Quad-Corner Optical Viewfinder (Aero Cockpit)
// ============================================================================
pub fn draw_viewfinder(cr: &cairo::Context, w: f64, h: f64, st: &HudState) {
    let (ar, ag, ab) = st.accent;
    let (fr, fg_c, fb) = st.fg;
    let hi = (ar * 0.55 + fr * 0.45, ag * 0.55 + fg_c * 0.45, ab * 0.55 + fb * 0.45);

    let pod_w = 316.0_f64.min((w - 60.0) * 0.32);
    let pod_h = (h - 10.0).max(46.0);
    let pod_y = 4.0;
    let lx = 12.0;
    let rx = w - pod_w - 12.0;

    let draw_bracket_pod = |px: f64| {
        rounded_rect(cr, px, pod_y, pod_w, pod_h, 3.0);
        cr.set_source_rgba(0.035, 0.045, 0.075, 0.80);
        let _ = cr.fill();

        rounded_rect(cr, px, pod_y, pod_w, pod_h, 3.0);
        cr.set_source_rgba(ar, ag, ab, 0.30);
        cr.set_line_width(0.9);
        let _ = cr.stroke();

        // Precision optical corner L-brackets (top-left, top-right, bottom-left, bottom-right)
        let bl = 9.0;
        cr.set_source_rgba(hi.0, hi.1, hi.2, 0.92);
        cr.set_line_width(1.6);
        // TL
        cr.move_to(px, pod_y + bl);
        cr.line_to(px, pod_y);
        cr.line_to(px + bl, pod_y);
        // TR
        cr.move_to(px + pod_w - bl, pod_y);
        cr.line_to(px + pod_w, pod_y);
        cr.line_to(px + pod_w, pod_y + bl);
        // BL
        cr.move_to(px, pod_y + pod_h - bl);
        cr.line_to(px, pod_y + pod_h);
        cr.line_to(px + bl, pod_y + pod_h);
        // BR
        cr.move_to(px + pod_w - bl, pod_y + pod_h);
        cr.line_to(px + pod_w, pod_y + pod_h);
        cr.line_to(px + pod_w, pod_y + pod_h - bl);
        let _ = cr.stroke();
    };

    // --- BOTTOM-LEFT POD: Live CPU Sparkline + Segmented RAM Bar ---
    draw_bracket_pod(lx);
    let temp_s = st.temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "NOMINAL".into());
    draw_text(
        cr,
        lx + 11.0,
        pod_y + 14.5,
        &format!("CPU {:02.0}%", st.cpu_pct),
        hi.0,
        hi.1,
        hi.2,
        0.96,
        8.6,
        true,
        true,
    );
    draw_text_right(
        cr,
        lx + pod_w - 11.0,
        pod_y + 14.5,
        &format!("THERM {} · L {}", temp_s, st.load_1m),
        fr,
        fg_c,
        fb,
        0.72,
        7.6,
        false,
        true,
    );
    draw_sparkline(cr, lx + 11.0, pod_y + 18.0, pod_w - 22.0, 20.0, &st.cpu_hist, st.accent, hi);

    // 16-segment RAM bar along pod footer
    let ram_frac = (st.ram_used_g / st.ram_total_g.max(1.0)).clamp(0.0, 1.0);
    draw_text(
        cr,
        lx + 11.0,
        pod_y + pod_h - 6.0,
        &format!("MEM {:.1}/{:.0}G", st.ram_used_g, st.ram_total_g),
        fr,
        fg_c,
        fb,
        0.84,
        7.5,
        true,
        true,
    );
    let seg_x0 = lx + 94.0;
    let seg_w_total = (pod_w - 105.0).max(80.0);
    let segs = 16;
    let seg_step = seg_w_total / segs as f64;
    let filled = (ram_frac * segs as f64).ceil() as usize;
    for i in 0..segs {
        let sx = seg_x0 + i as f64 * seg_step;
        let active = i < filled;
        if active {
            cr.set_source_rgba(ar, ag, ab, 0.90);
        } else {
            cr.set_source_rgba(fr, fg_c, fb, 0.14);
        }
        cr.rectangle(sx, pod_y + pod_h - 12.0, (seg_step - 2.2).max(2.0), 6.0);
        let _ = cr.fill();
    }

    // --- BOTTOM-RIGHT POD: Live Network Sparkline + PipeWire Micro-EQ + Frame Counter ---
    draw_bracket_pod(rx);
    let rx_s = creative_fx::format_rate_compact(st.net_rx_kbps);
    let tx_s = creative_fx::format_rate_compact(st.net_tx_kbps);
    draw_text(
        cr,
        rx + 11.0,
        pod_y + 14.5,
        &format!("NET ↓{} ↑{}", rx_s, tx_s),
        hi.0,
        hi.1,
        hi.2,
        0.96,
        8.6,
        true,
        true,
    );
    draw_text_right(
        cr,
        rx + pod_w - 11.0,
        pod_y + 14.5,
        &format!("SEC {:02} · {}Hz", st.active_ws.max(1), st.mon_hz),
        fr,
        fg_c,
        fb,
        0.74,
        7.6,
        false,
        true,
    );
    draw_sparkline(cr, rx + 11.0, pod_y + 18.0, pod_w - 22.0, 20.0, &st.net_hist, st.accent, hi);

    // 14-band live audio micro-spectrum on left + focus tag on right
    let eq_x0 = rx + 11.0;
    let eq_y_base = pod_y + pod_h - 5.5;
    for (i, &band) in st.audio_bands.iter().enumerate() {
        let bh = (2.0 + band.clamp(0.0, 1.0) * 9.0).min(10.0);
        cr.set_source_rgba(ar, ag, ab, if band > 0.04 { 0.92 } else { 0.34 });
        cr.rectangle(eq_x0 + i as f64 * 5.0, eq_y_base - bh, 3.2, bh);
        let _ = cr.fill();
    }
    let focus_label = if st.has_win {
        st.win_class.to_uppercase()
    } else {
        format!("{}×{} ORBIT", st.mon_w.round() as i64, st.mon_h.round() as i64)
    };
    let focus_short: String = focus_label.chars().take(18).collect();
    draw_text_right(
        cr,
        rx + pod_w - 11.0,
        pod_y + pod_h - 6.0,
        &focus_short,
        fr,
        fg_c,
        fb,
        0.82,
        7.5,
        true,
        true,
    );
}

// ============================================================================
// 2. Right Vertical Live Telemetry & PipeWire Spectrum Tower (Obsidian Pillars)
// ============================================================================
pub fn draw_telemetry_tower(cr: &cairo::Context, w: f64, h: f64, st: &HudState) {
    let (ar, ag, ab) = st.accent;
    let (fr, fg_c, fb) = st.fg;
    let hi = (ar * 0.55 + fr * 0.45, ag * 0.55 + fg_c * 0.45, ab * 0.55 + fb * 0.45);

    // Monolith basalt container
    rounded_rect(cr, 1.0, 0.5, w - 2.0, h - 1.0, 3.0);
    cr.set_source_rgba(0.032, 0.035, 0.045, 0.88);
    let _ = cr.fill();

    // Sharp Matugen accent left spine
    cr.set_source_rgba(ar, ag, ab, 0.88);
    cr.set_line_width(2.0);
    cr.move_to(1.5, 4.0);
    cr.line_to(1.5, h - 4.0);
    let _ = cr.stroke();

    rounded_rect(cr, 1.0, 0.5, w - 2.0, h - 1.0, 3.0);
    cr.set_source_rgba(fr, fg_c, fb, 0.14);
    cr.set_line_width(0.8);
    let _ = cr.stroke();

    let cx = w * 0.5 + 1.0;

    // 1) Top Circular CPU Radial Gauge
    draw_radial_gauge(
        cr,
        cx,
        42.0,
        20.0,
        st.cpu_pct / 100.0,
        &format!("{:02.0}%", st.cpu_pct),
        "CPU",
        st.accent,
        st.fg,
    );

    // 2) Upper-Mid Circular RAM Radial Gauge
    let ram_frac = (st.ram_used_g / st.ram_total_g.max(1.0)).clamp(0.0, 1.0);
    draw_radial_gauge(
        cr,
        cx,
        112.0,
        20.0,
        ram_frac,
        &format!("{:.1}G", st.ram_used_g),
        "MEM",
        hi,
        st.fg,
    );

    // Divider
    cr.set_source_rgba(ar, ag, ab, 0.35);
    cr.set_line_width(0.8);
    cr.move_to(10.0, 152.0);
    cr.line_to(w - 10.0, 152.0);
    let _ = cr.stroke();

    // 3) Live 14-band Vertical PipeWire Audio Spectrum (horizontal bars stacked top-to-bottom)
    draw_text_centered(cr, cx, 168.0, "AUDIO", ar, ag, ab, 0.82, 6.8, true, true);
    let spec_y0 = 178.0;
    let bar_h = 5.5;
    let bar_gap = 4.2;
    let max_bar_w = (w - 18.0).max(20.0);
    for (i, &band) in st.audio_bands.iter().enumerate() {
        let by = spec_y0 + i as f64 * (bar_h + bar_gap);
        // Subtle baseline track
        cr.set_source_rgba(fr, fg_c, fb, 0.10);
        cr.rectangle(9.0, by, max_bar_w, bar_h);
        let _ = cr.fill();

        let idle_floor = 0.08 + 0.05 * ((i as f64 * 0.65).sin().abs());
        let level = band.clamp(0.0, 1.0).max(idle_floor);
        let bw = (level * max_bar_w).clamp(3.0, max_bar_w);
        // Right-aligned bars growing inward toward the desktop
        let bx = w - 9.0 - bw;
        cr.set_source_rgba(ar, ag, ab, if band > 0.03 { 0.90 } else { 0.42 });
        cr.rectangle(bx, by, bw, bar_h);
        let _ = cr.fill();
        // Bright peak tip
        cr.set_source_rgba(hi.0, hi.1, hi.2, 0.95);
        cr.rectangle(bx, by, 2.0, bar_h);
        let _ = cr.fill();
    }

    // 4) Vertical 24-Sample CPU Waterfall Sparkline (Middle-Lower)
    let wf_y0 = 330.0;
    let wf_h = (h - 520.0).clamp(140.0, 260.0);
    cr.set_source_rgba(ar, ag, ab, 0.35);
    cr.set_line_width(0.8);
    cr.move_to(10.0, wf_y0 - 18.0);
    cr.line_to(w - 10.0, wf_y0 - 18.0);
    let _ = cr.stroke();
    draw_text_centered(cr, cx, wf_y0 - 5.0, "LOAD WAVE", ar, ag, ab, 0.82, 6.6, true, true);

    let wf_x_right = w - 9.0;
    let wf_max_w = (w - 18.0).max(20.0);
    // Reference vertical 50% dashed axis
    cr.set_source_rgba(fr, fg_c, fb, 0.14);
    cr.set_line_width(0.7);
    cr.move_to(wf_x_right - wf_max_w * 0.5, wf_y0);
    cr.line_to(wf_x_right - wf_max_w * 0.5, wf_y0 + wf_h);
    let _ = cr.stroke();

    // Area fill
    cr.new_path();
    for (i, &raw) in st.cpu_hist.iter().enumerate() {
        let v = raw.clamp(0.05, 1.0);
        let py = wf_y0 + (i as f64 / 23.0) * wf_h;
        let px = wf_x_right - v * wf_max_w;
        if i == 0 {
            cr.move_to(wf_x_right, py);
            cr.line_to(px, py);
        } else {
            cr.line_to(px, py);
        }
    }
    cr.line_to(wf_x_right, wf_y0 + wf_h);
    cr.close_path();
    cr.set_source_rgba(ar, ag, ab, 0.24);
    let _ = cr.fill();

    // Signal curve
    cr.new_path();
    let mut head_x = wf_x_right;
    for (i, &raw) in st.cpu_hist.iter().enumerate() {
        let v = raw.clamp(0.05, 1.0);
        let py = wf_y0 + (i as f64 / 23.0) * wf_h;
        let px = wf_x_right - v * wf_max_w;
        head_x = px;
        if i == 0 {
            cr.move_to(px, py);
        } else {
            cr.line_to(px, py);
        }
    }
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.94);
    cr.set_line_width(1.5);
    let _ = cr.stroke();
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.98);
    cr.arc(head_x, wf_y0 + wf_h, 2.3, 0.0, TAU);
    let _ = cr.fill();

    // 5) Bottom Workspace Pillar + Compact Thermal/Uptime Readout
    let ws_y0 = h - 165.0;
    for i in 1..=9 {
        let wy = ws_y0 + (i - 1) as f64 * 10.5;
        let active = st.active_ws == i;
        let bar_len = if active { w - 20.0 } else { 14.0 };
        let bx = (w - bar_len) * 0.5 + 1.0;
        if active {
            cr.set_source_rgba(ar, ag, ab, 0.96);
        } else {
            cr.set_source_rgba(fr, fg_c, fb, 0.20);
        }
        rounded_rect(cr, bx, wy, bar_len, if active { 5.0 } else { 3.0 }, 1.5);
        let _ = cr.fill();
    }

    let t_s = st.temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "—".into());
    draw_text_centered(cr, cx, h - 42.0, &t_s, hi.0, hi.1, hi.2, 0.90, 8.2, true, true);
    draw_text_centered(cr, cx, h - 27.0, &format!("L {}", st.load_1m), fr, fg_c, fb, 0.72, 7.2, false, true);
    draw_text_centered(cr, cx, h - 12.0, &st.uptime, ar, ag, ab, 0.85, 7.2, true, true);
}

// ============================================================================
// 3. Flush Left Architectural Spine — Seamless Top+Left L-Frame (Neon Gridline)
// ============================================================================
pub fn draw_lframe_rail(cr: &cairo::Context, w: f64, h: f64, st: &HudState) {
    let (ar, ag, ab) = st.accent;
    let (fr, fg_c, fb) = st.fg;
    let hi = (ar * 0.55 + fr * 0.45, ag * 0.55 + fg_c * 0.45, ab * 0.55 + fb * 0.45);

    // Flush structural dark panel joining seamlessly with the Top Wayle bar
    cr.set_source_rgba(0.032, 0.038, 0.062, 0.92);
    cr.rectangle(0.0, 0.0, w, h);
    let _ = cr.fill();

    // Right precision structural neon hairline
    cr.set_source_rgba(ar, ag, ab, 0.86);
    cr.set_line_width(1.6);
    cr.move_to(w - 0.8, 0.0);
    cr.line_to(w - 0.8, h);
    let _ = cr.stroke();

    // 45° corner miter weld accent at top-right connecting to top bar border
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.90);
    cr.set_line_width(1.5);
    cr.move_to(0.0, 14.0);
    cr.line_to(14.0, 0.0);
    let _ = cr.stroke();

    let cx = w * 0.5 - 0.5;

    // 1) Vertical 9-Station CAD Workspace Ladder
    draw_text_centered(cr, cx, 28.0, "GRID", ar, ag, ab, 0.84, 6.8, true, true);
    let lad_y0 = 40.0;
    let step = 30.0;
    for i in 1..=9 {
        let y = lad_y0 + (i - 1) as f64 * step;
        let active = st.active_ws == i;
        if active {
            cr.set_source_rgba(ar, ag, ab, 0.24);
            cr.rectangle(4.0, y, w - 9.0, 22.0);
            let _ = cr.fill();
            cr.set_source_rgba(hi.0, hi.1, hi.2, 0.96);
            cr.rectangle(0.0, y, 3.0, 22.0);
            let _ = cr.fill();
            cr.set_source_rgba(ar, ag, ab, 0.88);
            cr.set_line_width(0.9);
            cr.rectangle(4.0, y, w - 9.0, 22.0);
            let _ = cr.stroke();
        } else {
            // Subtle graduation tick on right border
            cr.set_source_rgba(fr, fg_c, fb, 0.22);
            cr.set_line_width(0.8);
            cr.move_to(w - 7.0, y + 11.0);
            cr.line_to(w - 1.0, y + 11.0);
            let _ = cr.stroke();
        }
        draw_text_centered(
            cr,
            cx,
            y + 14.5,
            &format!("{:02}", i),
            if active { hi.0 } else { fr },
            if active { hi.1 } else { fg_c },
            if active { hi.2 } else { fb },
            if active { 0.98 } else { 0.48 },
            9.2,
            active,
            true,
        );
    }

    // Divider
    let met_y0 = 334.0;
    cr.set_source_rgba(ar, ag, ab, 0.40);
    cr.set_line_width(0.8);
    cr.move_to(6.0, met_y0 - 12.0);
    cr.line_to(w - 6.0, met_y0 - 12.0);
    let _ = cr.stroke();

    // 2) Twin Vertical Precision Meters (CPU & RAM side-by-side)
    let col_h = 156.0;
    let cpu_x = 11.0;
    let ram_x = w - 21.0;
    let col_w = 9.0;
    let ram_frac = (st.ram_used_g / st.ram_total_g.max(1.0)).clamp(0.0, 1.0);
    let cpu_frac = (st.cpu_pct / 100.0).clamp(0.0, 1.0);

    for &(bx, frac, lbl, use_hi) in &[
        (cpu_x, cpu_frac, "C", false),
        (ram_x, ram_frac, "M", true),
    ] {
        // Track + 12 crisp horizontal segments
        let segs = 12;
        let seg_step = col_h / segs as f64;
        let active_segs = (frac * segs as f64).ceil().max(1.0) as usize;
        for s in 0..segs {
            let sy = met_y0 + col_h - (s + 1) as f64 * seg_step + 1.5;
            let on = s < active_segs;
            if on {
                let (cr_c, cg_c, cb_c) = if use_hi { hi } else { st.accent };
                cr.set_source_rgba(cr_c, cg_c, cb_c, 0.92);
            } else {
                cr.set_source_rgba(fr, fg_c, fb, 0.14);
            }
            cr.rectangle(bx, sy, col_w, (seg_step - 3.0).max(4.0));
            let _ = cr.fill();
        }
        draw_text_centered(cr, bx + col_w * 0.5, met_y0 + col_h + 14.0, lbl, ar, ag, ab, 0.88, 7.8, true, true);
    }

    draw_text_centered(
        cr,
        cx,
        met_y0 + col_h + 30.0,
        &format!("{:02.0}%", st.cpu_pct),
        fr,
        fg_c,
        fb,
        0.86,
        7.8,
        true,
        true,
    );

    // 3) Rotated 90° Active Window Class Blueprint Stamp
    let rot_y = (h * 0.72).max(met_y0 + col_h + 84.0);
    let label = if st.has_win {
        format!("// {}", st.win_class.to_uppercase())
    } else {
        "// STANDBY".to_string()
    };
    let short_lbl: String = label.chars().take(16).collect();
    let _ = cr.save();
    cr.translate(cx + 3.0, rot_y);
    cr.rotate(-FRAC_PI_2);
    draw_text_centered(cr, 0.0, 0.0, &short_lbl, hi.0, hi.1, hi.2, 0.80, 8.0, true, true);
    let _ = cr.restore();

    // 4) Bottom Corner Frequency & Uptime Block
    cr.set_source_rgba(ar, ag, ab, 0.38);
    cr.set_line_width(0.8);
    cr.move_to(6.0, h - 46.0);
    cr.line_to(w - 6.0, h - 46.0);
    let _ = cr.stroke();
    draw_text_centered(cr, cx, h - 29.0, &format!("{}Hz", st.mon_hz), hi.0, hi.1, hi.2, 0.92, 8.0, true, true);
    draw_text_centered(cr, cx, h - 13.0, &st.uptime, fr, fg_c, fb, 0.72, 7.2, false, true);
}

// ============================================================================
// 4. Right-Center Floating Watch-Bezel Capsule (Kyoto Mirror)
//    Anchored ONLY to Edge::Right -> Wayland centers vertically; 4 corners 100% open!
// ============================================================================
pub fn draw_bezel_pill(cr: &cairo::Context, w: f64, h: f64, st: &HudState) {
    let (ar, ag, ab) = st.accent;
    let (fr, fg_c, fb) = st.fg;
    let hi = (ar * 0.55 + fr * 0.45, ag * 0.55 + fg_c * 0.45, ab * 0.55 + fb * 0.45);

    let r = (w * 0.5 - 1.5).max(16.0);
    // Urushi dark translucent pill capsule
    rounded_rect(cr, 1.5, 1.5, w - 3.0, h - 3.0, r);
    cr.set_source_rgba(0.036, 0.045, 0.062, 0.84);
    let _ = cr.fill();

    // Outer Matugen bezel ring + delicate inner hairline
    rounded_rect(cr, 1.5, 1.5, w - 3.0, h - 3.0, r);
    cr.set_source_rgba(ar, ag, ab, 0.74);
    cr.set_line_width(1.3);
    let _ = cr.stroke();

    rounded_rect(cr, 4.5, 4.5, w - 9.0, h - 9.0, (r - 3.0).max(10.0));
    cr.set_source_rgba(fr, fg_c, fb, 0.14);
    cr.set_line_width(0.7);
    let _ = cr.stroke();

    let cx = w * 0.5;

    // 1) Top Horological Local-Time Dial with Sweeping Seconds Arc
    let dial_y = 48.0;
    let dial_r = 20.0;
    let (hh, mm, ss) = glib::DateTime::now_local()
        .map(|dt| (dt.hour(), dt.minute(), dt.second()))
        .unwrap_or((0, 0, 0));

    // 12 minute index ticks around bezel
    for i in 0..12 {
        let ang = (i as f64 / 12.0) * TAU - FRAC_PI_2;
        let inner = if i % 3 == 0 { dial_r - 3.2 } else { dial_r - 1.8 };
        cr.set_source_rgba(fr, fg_c, fb, if i % 3 == 0 { 0.58 } else { 0.25 });
        cr.set_line_width(if i % 3 == 0 { 1.1 } else { 0.7 });
        cr.move_to(cx + inner * ang.cos(), dial_y + inner * ang.sin());
        cr.line_to(cx + dial_r * ang.cos(), dial_y + dial_r * ang.sin());
        let _ = cr.stroke();
    }

    // Sweeping seconds progress arc
    let sec_frac = (ss as f64 / 60.0).max(0.015);
    cr.new_path();
    cr.set_source_rgba(ar, ag, ab, 0.92);
    cr.set_line_width(2.0);
    cr.arc(cx, dial_y, dial_r + 1.5, -FRAC_PI_2, -FRAC_PI_2 + sec_frac * TAU);
    let _ = cr.stroke();

    draw_text_centered(cr, cx, dial_y - 1.5, &format!("{:02}", hh), hi.0, hi.1, hi.2, 0.98, 10.0, true, true);
    draw_text_centered(cr, cx, dial_y + 9.5, &format!("{:02}", mm), fr, fg_c, fb, 0.86, 9.2, false, true);

    // Subtle divider dot
    cr.new_path();
    cr.set_source_rgba(ar, ag, ab, 0.45);
    cr.arc(cx, 84.0, 1.5, 0.0, TAU);
    let _ = cr.fill();

    // 2) Concentric 3-Ring Vitals Complication (Outer=CPU, Middle=RAM, Core=Pulse)
    let vit_y = 124.0;
    let cpu_f = (st.cpu_pct / 100.0).clamp(0.04, 1.0);
    let ram_f = (st.ram_used_g / st.ram_total_g.max(1.0)).clamp(0.04, 1.0);

    // Outer CPU track + arc
    cr.set_line_cap(cairo::LineCap::Round);
    cr.new_path();
    cr.set_source_rgba(fr, fg_c, fb, 0.14);
    cr.set_line_width(2.8);
    cr.arc(cx, vit_y, 19.5, 0.0, TAU);
    let _ = cr.stroke();
    cr.new_path();
    cr.set_source_rgba(ar, ag, ab, 0.95);
    cr.set_line_width(3.0);
    cr.arc(cx, vit_y, 19.5, -FRAC_PI_2, -FRAC_PI_2 + cpu_f * TAU);
    let _ = cr.stroke();

    // Middle RAM track + arc
    cr.new_path();
    cr.set_source_rgba(fr, fg_c, fb, 0.12);
    cr.set_line_width(2.4);
    cr.arc(cx, vit_y, 13.0, 0.0, TAU);
    let _ = cr.stroke();
    cr.new_path();
    cr.set_source_rgba(hi.0, hi.1, hi.2, 0.88);
    cr.set_line_width(2.5);
    cr.arc(cx, vit_y, 13.0, -FRAC_PI_2, -FRAC_PI_2 + ram_f * TAU);
    let _ = cr.stroke();

    // Core dot
    cr.new_path();
    cr.set_source_rgba(ar, ag, ab, 0.72);
    cr.arc(cx, vit_y, 4.2, 0.0, TAU);
    let _ = cr.fill();

    draw_text_centered(
        cr,
        cx,
        vit_y + 34.0,
        &format!("{:02.0}%", st.cpu_pct),
        fr,
        fg_c,
        fb,
        0.88,
        8.2,
        true,
        true,
    );
    draw_text_centered(
        cr,
        cx,
        vit_y + 45.0,
        &format!("{:.1}G", st.ram_used_g),
        ar,
        ag,
        ab,
        0.78,
        7.4,
        false,
        true,
    );

    // 3) Symmetrical 7-Bar Mirrored Audio / Breath Pulse
    let eq_y0 = 192.0;
    for i in 0..7 {
        let band = st.audio_bands[i * 2].max(st.audio_bands[i * 2 + 1]);
        let ambient = 0.14 + 0.10 * ((i as f64 * 0.85 + st.tick_seq as f64 * 0.35).sin().abs());
        let lvl = band.clamp(0.0, 1.0).max(ambient);
        let half_w = (lvl * (w * 0.34)).clamp(3.0, w * 0.34);
        let by = eq_y0 + i as f64 * 9.5;
        cr.set_source_rgba(ar, ag, ab, if band > 0.03 { 0.90 } else { 0.44 });
        rounded_rect(cr, cx - half_w, by, half_w * 2.0, 4.0, 2.0);
        let _ = cr.fill();
    }

    // 4) Bottom Kanji Hanko Workspace Stamp inside Bezel
    let stamp_y = h - 46.0;
    rounded_rect(cr, cx - 15.0, stamp_y - 15.0, 30.0, 30.0, 9.0);
    cr.set_source_rgba(ar, ag, ab, 0.22);
    let _ = cr.fill();
    rounded_rect(cr, cx - 15.0, stamp_y - 15.0, 30.0, 30.0, 9.0);
    cr.set_source_rgba(ar, ag, ab, 0.88);
    cr.set_line_width(1.2);
    let _ = cr.stroke();
    // Render CJK Kanji via Noto Sans CJK JP (Cairo toy API has no font fallback)
    draw_text_centered_face(
        cr,
        cx,
        stamp_y + 5.0,
        kanji_ws(st.active_ws.max(1)),
        hi.0,
        hi.1,
        hi.2,
        0.98,
        14.0,
        true,
        "Noto Sans CJK JP",
    );
}

// ============================================================================
// 5. Bottom Broadsheet Editorial & Dual-Sparkline Ticker (Solaris Frame)
// ============================================================================
pub fn draw_editorial_ticker(cr: &cairo::Context, w: f64, h: f64, st: &HudState) {
    let (ar, ag, ab) = st.accent;
    let (fr, fg_c, fb) = st.fg;
    let hi = (ar * 0.55 + fr * 0.45, ag * 0.55 + fg_c * 0.45, ab * 0.55 + fb * 0.45);

    // Matte editorial broadsheet footer
    cr.set_source_rgba(0.030, 0.033, 0.042, 0.90);
    cr.rectangle(0.0, 0.0, w, h);
    let _ = cr.fill();

    // Double broadsheet top rules (1.6px Matugen accent + 0.6px subtle hairline below)
    cr.set_source_rgba(ar, ag, ab, 0.84);
    cr.set_line_width(1.6);
    cr.move_to(0.0, 0.8);
    cr.line_to(w, 0.8);
    let _ = cr.stroke();

    cr.set_source_rgba(fr, fg_c, fb, 0.16);
    cr.set_line_width(0.6);
    cr.move_to(0.0, 4.0);
    cr.line_to(w, 4.0);
    let _ = cr.stroke();

    let mid_y = h * 0.62;

    // Far-Left: Editorial Masthead Edition + Active Focus
    draw_text(
        cr,
        18.0,
        mid_y,
        &format!("SOLARIS  //  ED.{:02}", st.active_ws.max(1)),
        hi.0,
        hi.1,
        hi.2,
        0.96,
        10.2,
        true,
        false,
    );
    cr.set_source_rgba(ar, ag, ab, 0.45);
    cr.set_line_width(1.0);
    cr.move_to(164.0, 9.0);
    cr.line_to(164.0, h - 7.0);
    let _ = cr.stroke();

    let focus = if st.has_win {
        st.win_class.to_uppercase()
    } else {
        "ECLIPSE DESKTOP".to_string()
    };
    let focus_short: String = focus.chars().take(20).collect();
    draw_text(cr, 178.0, mid_y, &focus_short, fr, fg_c, fb, 0.78, 8.6, false, true);

    // Center-Left: Live Wide CPU Sparkline Chart
    let sp_w = (w * 0.11).clamp(130.0, 210.0);
    let c1_x = (w * 0.30).max(330.0);
    draw_text(
        cr,
        c1_x,
        mid_y,
        &format!("CPU {:02.0}%", st.cpu_pct),
        ar,
        ag,
        ab,
        0.94,
        8.4,
        true,
        true,
    );
    draw_sparkline(cr, c1_x + 68.0, 8.0, sp_w, h - 15.0, &st.cpu_hist, st.accent, hi);

    // Center-Right: Live Wide Network Sparkline Chart
    let c2_x = c1_x + 88.0 + sp_w;
    let rx_s = creative_fx::format_rate_compact(st.net_rx_kbps);
    let tx_s = creative_fx::format_rate_compact(st.net_tx_kbps);
    draw_text(
        cr,
        c2_x,
        mid_y,
        &format!("NET ↓{} ↑{}", rx_s, tx_s),
        hi.0,
        hi.1,
        hi.2,
        0.92,
        8.4,
        true,
        true,
    );
    draw_sparkline(cr, c2_x + 114.0, 8.0, sp_w, h - 15.0, &st.net_hist, st.accent, hi);

    // Far-Right: RAM progress pill + Load + Colophon
    let ram_frac = (st.ram_used_g / st.ram_total_g.max(1.0)).clamp(0.0, 1.0);
    let colophon = format!(
        "MEM {:.1}/{:.0}G  ·  L {}  ·  UP {}  ·  {}×{}@{}Hz",
        st.ram_used_g,
        st.ram_total_g,
        st.load_1m,
        st.uptime,
        st.mon_w.round() as i64,
        st.mon_h.round() as i64,
        st.mon_hz
    );
    draw_text_right(cr, w - 18.0, mid_y, &colophon, fr, fg_c, fb, 0.84, 8.2, false, true);

    // Mini RAM gauge bar right under right edge of ticker
    let rb_w = 110.0;
    let rb_x = w - 18.0 - rb_w;
    cr.set_source_rgba(fr, fg_c, fb, 0.14);
    cr.rectangle(rb_x, h - 4.5, rb_w, 2.2);
    let _ = cr.fill();
    cr.set_source_rgba(ar, ag, ab, 0.90);
    cr.rectangle(rb_x, h - 4.5, (rb_w * ram_frac).max(3.0), 2.2);
    let _ = cr.fill();
}
