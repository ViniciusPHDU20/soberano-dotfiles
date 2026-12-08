//! Pure-Rust astronomical and Hermetic oracle calculations for Baphomet Sigil (Theme 18).
//! Computes real synodic lunar phase, Chaldean planetary hour, ruling alchemical metal,
//! and live elemental Opus stage without network calls or extra crate dependencies.

#![allow(dead_code)]

use gtk4::cairo;

#[derive(Clone, Debug, PartialEq)]
pub struct HermeticOracle {
    /// Synodic lunar cycle in [0.0, 1.0): 0.0 = New, 0.25 = First Quarter, 0.5 = Full.
    pub moon_phase: f64,
    /// Illuminated lunar disc percentage (0..100).
    pub moon_illum: i64,
    /// Latin lunar phase label.
    pub moon_latin: &'static str,
    /// Compact lunar phase code.
    pub moon_short: &'static str,
    /// Genitive Latin planet name ("SOLIS", "LUNAE", ...).
    pub planet_genitive: &'static str,
    /// Astronomical Unicode planet glyph.
    pub planet_glyph: &'static str,
    /// Traditional alchemical metal ("AURUM", "ARGENTUM", ...).
    pub planet_metal: &'static str,
    /// Hermetic Great Work stage derived from thermal/CPU crucible intensity.
    pub opus_stage: &'static str,
}

/// J2000 reference New Moon epoch: 2000-01-06 18:14:00 UTC.
const NEW_MOON_EPOCH_SECS: f64 = 947_182_440.0;
/// Mean synodic month (29.530588853 days in seconds).
const SYNODIC_MONTH_SECS: f64 = 2_551_442.877;

/// Chaldean descending order: Saturn -> Jupiter -> Mars -> Sun -> Venus -> Mercury -> Moon.
const CHALDEAN_PLANETS: [(&str, &str, &str); 7] = [
    ("SATURNI", "♄", "PLUMBUM"),
    ("IOVIS", "♃", "STANNUM"),
    ("MARTIS", "♂", "FERRUM"),
    ("SOLIS", "☉", "AURUM"),
    ("VENERIS", "♀", "CUPRUM"),
    ("MERCURII", "☿", "MERCURIUS"),
    ("LUNAE", "☽", "ARGENTUM"),
];

pub fn compute_moon_state(unix_secs: i64) -> (f64, i64, &'static str, &'static str) {
    let phase = ((unix_secs as f64 - NEW_MOON_EPOCH_SECS) / SYNODIC_MONTH_SECS).rem_euclid(1.0);
    let illum = ((1.0 - (std::f64::consts::TAU * phase).cos()) * 50.0)
        .round()
        .clamp(0.0, 100.0) as i64;
    let (latin, short) = if !(0.0625..0.9375).contains(&phase) {
        ("NOVILUNIUM", "NOVA")
    } else if phase < 0.1875 {
        ("CRESCENS", "CRESC")
    } else if phase < 0.3125 {
        ("QUADRANS I", "QUAD I")
    } else if phase < 0.4375 {
        ("GIBBOSA", "GIBB")
    } else if phase < 0.5625 {
        ("PLENILUNIUM", "PLENA")
    } else if phase < 0.6875 {
        ("DISSEMINANS", "DISSEM")
    } else if phase < 0.8125 {
        ("QUADRANS III", "QUAD III")
    } else {
        ("BALSAMICA", "BALSAM")
    };
    (phase, illum, latin, short)
}

/// Compute Chaldean planetary hour from GLib weekday (1 = Mon .. 7 = Sun) and local hour (0..23).
/// Uses traditional 06:00 sunrise boundary where hour 0 of the planetary day matches the day ruler.
pub fn compute_planetary_hour(day_of_week_mon1: i32, hour_0_23: i32) -> (&'static str, &'static str, &'static str) {
    let day_ruler_idx = match day_of_week_mon1 {
        1 => 6, // Dies Lunae (Monday -> Luna)
        2 => 2, // Dies Martis (Tuesday -> Mars)
        3 => 5, // Dies Mercurii (Wednesday -> Mercurius)
        4 => 1, // Dies Iovis (Thursday -> Iupiter)
        5 => 4, // Dies Veneris (Friday -> Venus)
        6 => 0, // Dies Saturni (Saturday -> Saturnus)
        _ => 3, // Dies Solis (Sunday -> Sol)
    };
    let shift = (hour_0_23 - 6).rem_euclid(24) as usize;
    CHALDEAN_PLANETS[(day_ruler_idx + shift) % 7]
}

pub fn compute_opus_stage(cpu_pct: f64, temp_c: Option<f64>) -> &'static str {
    let thermal = temp_c.map(|t| (t - 35.0).max(0.0) * 1.45).unwrap_or(0.0);
    let crucible = cpu_pct.max(thermal);
    if crucible < 18.0 {
        "NIGREDO"
    } else if crucible < 44.0 {
        "ALBEDO"
    } else if crucible < 70.0 {
        "CITRINITAS"
    } else {
        "RUBEDO"
    }
}

pub fn current_oracle(cpu_pct: f64, temp_c: Option<f64>) -> HermeticOracle {
    let now = gtk4::glib::DateTime::now_local().ok();
    let unix_secs = now.as_ref().map(|d| d.to_unix()).unwrap_or(0);
    let dow = now.as_ref().map(|d| d.day_of_week()).unwrap_or(7);
    let hour = now.as_ref().map(|d| d.hour()).unwrap_or(12);
    let (moon_phase, moon_illum, moon_latin, moon_short) = compute_moon_state(unix_secs);
    let (planet_genitive, planet_glyph, planet_metal) = compute_planetary_hour(dow, hour);
    let opus_stage = compute_opus_stage(cpu_pct, temp_c);
    HermeticOracle {
        moon_phase,
        moon_illum,
        moon_latin,
        moon_short,
        planet_genitive,
        planet_glyph,
        planet_metal,
        opus_stage,
    }
}

/// Ancient Sumerian/Babylonian Cuneiform numerals (c. 3200 BCE) for workspaces 1..=10+.
pub fn cuneiform_ws(id: i64) -> &'static str {
    match id {
        1 => "𒁹",
        2 => "𒐖",
        3 => "𒐗",
        4 => "𒐘",
        5 => "𒐙",
        6 => "𒐚",
        7 => "𒐛",
        8 => "𒐜",
        9 => "𒐝",
        10 => "𒌋",
        _ => "𒌋𒐜",
    }
}

/// Draw `<prefix><cuneiform><suffix>` in Cairo switching cleanly to Noto Sans Cuneiform for wedges.
#[allow(clippy::too_many_arguments)]
pub fn draw_tabula_cuneiform(
    cr: &cairo::Context,
    x: f64,
    y: f64,
    prefix: &str,
    ws_id: i64,
    suffix: &str,
    r: f64,
    g: f64,
    b: f64,
    a: f64,
    size: f64,
) {
    let cuneus = cuneiform_ws(ws_id.max(1));
    let mut cur_x = x;

    cr.set_source_rgba(r, g, b, a);
    cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
    cr.set_font_size(size);
    if !prefix.is_empty() {
        cr.move_to(cur_x, y);
        let _ = cr.show_text(prefix);
        if let Ok(ext) = cr.text_extents(prefix) {
            cur_x += ext.x_advance();
        }
    }

    cr.select_font_face("Noto Sans Cuneiform", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
    cr.set_font_size(size + 1.5);
    cr.move_to(cur_x, y + 0.5);
    let _ = cr.show_text(cuneus);
    if let Ok(ext) = cr.text_extents(cuneus) {
        cur_x += ext.x_advance() + 1.5;
    }

    if !suffix.is_empty() {
        cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
        cr.set_font_size(size);
        cr.move_to(cur_x, y);
        let _ = cr.show_text(suffix);
    }
}

/// Render a crisp pure-Cairo astronomical planetary glyph (0 font fallback dependency).
pub fn draw_planet_symbol(
    cr: &cairo::Context,
    cx: f64,
    cy: f64,
    r: f64,
    planet_genitive: &str,
    color: (f64, f64, f64),
) {
    let _ = cr.save();
    cr.set_line_width((r * 0.28).max(1.0));
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_join(cairo::LineJoin::Round);
    cr.set_source_rgba(color.0, color.1, color.2, 0.96);

    match planet_genitive {
        "SOLIS" => {
            cr.arc(cx, cy, r * 0.78, 0.0, std::f64::consts::TAU);
            let _ = cr.stroke();
            cr.arc(cx, cy, (r * 0.24).max(1.1), 0.0, std::f64::consts::TAU);
            let _ = cr.fill();
        }
        "LUNAE" => {
            cr.arc(cx + r * 0.12, cy, r * 0.78, 0.65, std::f64::consts::TAU - 0.65);
            let _ = cr.stroke();
        }
        "MARTIS" => {
            let off = r * 0.16;
            cr.arc(cx - off, cy + off, r * 0.54, 0.0, std::f64::consts::TAU);
            let _ = cr.stroke();
            cr.move_to(cx + off * 0.8, cy - off * 0.8);
            cr.line_to(cx + r * 0.85, cy - r * 0.85);
            cr.move_to(cx + r * 0.35, cy - r * 0.85);
            cr.line_to(cx + r * 0.85, cy - r * 0.85);
            cr.line_to(cx + r * 0.85, cy - r * 0.35);
            let _ = cr.stroke();
        }
        "VENERIS" => {
            cr.arc(cx, cy - r * 0.24, r * 0.48, 0.0, std::f64::consts::TAU);
            cr.move_to(cx, cy + r * 0.24);
            cr.line_to(cx, cy + r * 0.88);
            cr.move_to(cx - r * 0.38, cy + r * 0.56);
            cr.line_to(cx + r * 0.38, cy + r * 0.56);
            let _ = cr.stroke();
        }
        "MERCURII" => {
            cr.arc(cx, cy - r * 0.06, r * 0.40, 0.0, std::f64::consts::TAU);
            let _ = cr.stroke();
            cr.arc(cx, cy - r * 0.58, r * 0.34, 0.2, std::f64::consts::PI - 0.2);
            let _ = cr.stroke();
            cr.move_to(cx, cy + r * 0.34);
            cr.line_to(cx, cy + r * 0.88);
            cr.move_to(cx - r * 0.32, cy + r * 0.60);
            cr.line_to(cx + r * 0.32, cy + r * 0.60);
            let _ = cr.stroke();
        }
        "IOVIS" => {
            cr.move_to(cx - r * 0.55, cy - r * 0.45);
            cr.curve_to(cx + r * 0.15, cy - r * 0.85, cx + r * 0.15, cy + r * 0.10, cx - r * 0.55, cy + r * 0.25);
            cr.line_to(cx + r * 0.62, cy + r * 0.25);
            cr.move_to(cx + r * 0.22, cy - r * 0.55);
            cr.line_to(cx + r * 0.22, cy + r * 0.78);
            let _ = cr.stroke();
        }
        _ => {
            // SATURNI: cross + scythe curve
            cr.move_to(cx - r * 0.35, cy - r * 0.78);
            cr.line_to(cx - r * 0.35, cy + r * 0.72);
            cr.move_to(cx - r * 0.68, cy - r * 0.44);
            cr.line_to(cx + r * 0.04, cy - r * 0.44);
            cr.move_to(cx - r * 0.35, cy + r * 0.05);
            cr.curve_to(cx + r * 0.48, cy - r * 0.25, cx + r * 0.62, cy + r * 0.55, cx + r * 0.10, cy + r * 0.82);
            let _ = cr.stroke();
        }
    }
    let _ = cr.restore();
}

/// Render an exact astronomical Moon phase disc in Cairo at `(cx, cy)` with radius `r`.
pub fn draw_moon_disc(
    cr: &cairo::Context,
    cx: f64,
    cy: f64,
    r: f64,
    phase: f64,
    accent: (f64, f64, f64),
    lit: (f64, f64, f64),
) {
    // Deep shadow unlit sphere subtly tinted by active accent
    cr.set_source_rgba(accent.0 * 0.08, accent.1 * 0.08, accent.2 * 0.08, 0.96);
    cr.arc(cx, cy, r, 0.0, std::f64::consts::TAU);
    let _ = cr.fill();

    // Lit limb + analytic curved terminator
    let p = phase.rem_euclid(1.0);
    let k = (p * std::f64::consts::TAU).cos();
    let r_in = (r - 0.6).max(1.0);
    let steps = 20usize;

    cr.new_path();
    if p < 0.5 {
        for i in 0..=steps {
            let a = -std::f64::consts::FRAC_PI_2 + (i as f64 / steps as f64) * std::f64::consts::PI;
            let px = cx + r_in * a.cos();
            let py = cy + r_in * a.sin();
            if i == 0 {
                cr.move_to(px, py);
            } else {
                cr.line_to(px, py);
            }
        }
        for i in (0..=steps).rev() {
            let a = -std::f64::consts::FRAC_PI_2 + (i as f64 / steps as f64) * std::f64::consts::PI;
            let px = cx + k * r_in * a.cos();
            let py = cy + r_in * a.sin();
            cr.line_to(px, py);
        }
    } else {
        for i in 0..=steps {
            let a = -std::f64::consts::FRAC_PI_2 + (i as f64 / steps as f64) * std::f64::consts::PI;
            let px = cx - r_in * a.cos();
            let py = cy + r_in * a.sin();
            if i == 0 {
                cr.move_to(px, py);
            } else {
                cr.line_to(px, py);
            }
        }
        for i in (0..=steps).rev() {
            let a = -std::f64::consts::FRAC_PI_2 + (i as f64 / steps as f64) * std::f64::consts::PI;
            let px = cx - k * r_in * a.cos();
            let py = cy + r_in * a.sin();
            cr.line_to(px, py);
        }
    }
    cr.close_path();
    cr.set_source_rgba(lit.0, lit.1, lit.2, 0.96);
    let _ = cr.fill();

    // Adaptive metallic rim matching live Matugen accent
    cr.set_source_rgba(accent.0, accent.1, accent.2, 0.85);
    cr.set_line_width(0.95);
    cr.arc(cx, cy, r, 0.0, std::f64::consts::TAU);
    let _ = cr.stroke();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synodic_moon_reference_points() {
        let (_, illum_new, lat_new, _) = compute_moon_state(947_182_440);
        assert_eq!(illum_new, 0);
        assert_eq!(lat_new, "NOVILUNIUM");

        let full_secs = 947_182_440 + (SYNODIC_MONTH_SECS * 0.5).round() as i64;
        let (_, illum_full, lat_full, _) = compute_moon_state(full_secs);
        assert_eq!(illum_full, 100);
        assert_eq!(lat_full, "PLENILUNIUM");
    }

    #[test]
    fn chaldean_planetary_hour_sequence() {
        // Sunday 06:00 -> Sol -> 07:00 Venus -> 08:00 Mercury -> 09:00 Moon -> 10:00 Saturn
        assert_eq!(compute_planetary_hour(7, 6).0, "SOLIS");
        assert_eq!(compute_planetary_hour(7, 7).0, "VENERIS");
        assert_eq!(compute_planetary_hour(7, 8).0, "MERCURII");
        assert_eq!(compute_planetary_hour(7, 9).0, "LUNAE");
        assert_eq!(compute_planetary_hour(7, 10).0, "SATURNI");
        // Saturday 06:00 -> Saturnus / Plumbum
        assert_eq!(compute_planetary_hour(6, 6), ("SATURNI", "♄", "PLUMBUM"));
    }

    #[test]
    fn opus_stage_thresholds() {
        assert_eq!(compute_opus_stage(5.0, Some(40.0)), "NIGREDO");
        assert_eq!(compute_opus_stage(28.0, Some(52.0)), "ALBEDO");
        assert_eq!(compute_opus_stage(55.0, Some(62.0)), "CITRINITAS");
        assert_eq!(compute_opus_stage(82.0, Some(88.0)), "RUBEDO");
    }

    #[test]
    fn cuneiform_workspace_mapping() {
        assert_eq!(cuneiform_ws(1), "𒁹");
        assert_eq!(cuneiform_ws(5), "𒐙");
        assert_eq!(cuneiform_ws(9), "𒐝");
        assert_eq!(cuneiform_ws(10), "𒌋");
    }
}
