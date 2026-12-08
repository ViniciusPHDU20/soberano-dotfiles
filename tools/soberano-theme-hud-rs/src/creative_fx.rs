#![allow(dead_code)]

use std::f64::consts::PI;
use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub const PHI: f64 = 1.618_033_988_749_895;

pub fn unix_secs_f64() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

// ============================================================================
// 19. Chronos Astrolabe — Swatch .beats, GMST Sidereal Meridian & Escapement
// ============================================================================

#[derive(Clone, Debug)]
pub struct ChronosTelemetry {
    pub beats: f64,
    pub gmst_deg: f64,
    pub utc_hm: String,
    pub utc_sec: u32,
    pub balance_angle: f64,
    pub gear_angle: f64,
}

pub fn chronos_from_unix(unix_secs: f64, cpu_pct: f64) -> ChronosTelemetry {
    let secs = if unix_secs.is_finite() && unix_secs >= 0.0 {
        unix_secs
    } else {
        0.0
    };
    let day_sec_utc = secs.rem_euclid(86_400.0);
    let h = ((day_sec_utc / 3600.0).floor() as u32) % 24;
    let m = (((day_sec_utc % 3600.0) / 60.0).floor() as u32) % 60;
    let s = (day_sec_utc % 60.0).floor() as u32;

    // Swatch Internet Time (.beats) uses Biel Mean Time = UTC+1, 1000 beats per 86400s
    let bmt_sec = (secs + 3600.0).rem_euclid(86_400.0);
    let beats = (bmt_sec / 86.4).clamp(0.0, 999.99);

    // Greenwich Mean Sidereal Time (degrees, J2000.0 epoch)
    let jd = secs / 86_400.0 + 2_440_587.5;
    let d_j2000 = jd - 2_451_545.0;
    let gmst_deg = (280.460_618_37 + 360.985_647_366_29 * d_j2000).rem_euclid(360.0);

    // Escapement balance wheel oscillation (2 Hz harmonic) & planetary gear phase
    let balance_angle = (secs * 2.0 * PI).sin() * 0.42;
    let speed = 0.25 + (cpu_pct.clamp(0.0, 100.0) / 100.0) * 1.15;
    let gear_angle = (secs * speed).rem_euclid(2.0 * PI);

    ChronosTelemetry {
        beats,
        gmst_deg,
        utc_hm: format!("{h:02}:{m:02}"),
        utc_sec: s,
        balance_angle,
        gear_angle,
    }
}

pub fn chronos_now(cpu_pct: f64) -> ChronosTelemetry {
    chronos_from_unix(unix_secs_f64(), cpu_pct)
}

// ============================================================================
// 20. Radar Sonar — /proc/net/dev Telemetry & PPI Azimuth Scope
// ============================================================================

#[derive(Clone, Copy, Debug)]
pub struct RadarBlip {
    pub angle_rad: f64,
    pub radius: f64,
    pub strength: f64,
    pub label: &'static str,
}

pub fn parse_proc_net_dev(content: &str) -> (u64, u64) {
    let mut rx_total: u64 = 0;
    let mut tx_total: u64 = 0;
    for line in content.lines().skip(2) {
        let Some((iface, rest)) = line.split_once(':') else {
            continue;
        };
        let iface = iface.trim();
        if iface.is_empty() || iface == "lo" {
            continue;
        }
        let mut cols = rest.split_whitespace();
        let rx = cols.next().and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
        // tx bytes is column index 8 (0-based) after ':'
        let tx = cols.nth(7).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
        rx_total = rx_total.saturating_add(rx);
        tx_total = tx_total.saturating_add(tx);
    }
    (rx_total, tx_total)
}

pub fn read_net_totals_bytes() -> (u64, u64) {
    fs::read_to_string("/proc/net/dev")
        .map(|c| parse_proc_net_dev(&c))
        .unwrap_or((0, 0))
}

pub fn format_rate_compact(kbps: f64) -> String {
    let v = if kbps.is_finite() && kbps > 0.0 {
        kbps
    } else {
        0.0
    };
    if v >= 1024.0 {
        format!("{:.1}M", v / 1024.0)
    } else if v >= 100.0 {
        format!("{:.0}K", v)
    } else if v >= 1.0 {
        format!("{:.0}K", v)
    } else {
        "0K".to_string()
    }
}

pub fn sonar_sweep_deg(unix_secs: f64) -> f64 {
    if !unix_secs.is_finite() {
        return 0.0;
    }
    (unix_secs * 36.0).rem_euclid(360.0)
}

pub fn sonar_blips(
    cpu_pct: f64,
    ram_frac: f64,
    temp_c: Option<f64>,
    net_kbps: f64,
    active_ws: i32,
) -> [RadarBlip; 5] {
    let cpu_n = (cpu_pct / 100.0).clamp(0.0, 1.0);
    let ram_n = ram_frac.clamp(0.0, 1.0);
    let tmp_n = temp_c
        .map(|t| ((t - 25.0) / 65.0).clamp(0.0, 1.0))
        .unwrap_or(0.35);
    let net_n = (net_kbps.max(0.0).ln_1p() / 10.0).clamp(0.08, 0.96);
    let ws_ang = (((active_ws.max(1) - 1) as f64) * 40.0).to_radians();

    [
        RadarBlip {
            angle_rad: (28.0 + cpu_n * 42.0).to_radians(),
            radius: 0.24 + cpu_n * 0.68,
            strength: 0.45 + cpu_n * 0.55,
            label: "CPU",
        },
        RadarBlip {
            angle_rad: (118.0 + ram_n * 35.0).to_radians(),
            radius: 0.28 + ram_n * 0.62,
            strength: 0.42 + ram_n * 0.52,
            label: "MEM",
        },
        RadarBlip {
            angle_rad: (206.0 + tmp_n * 30.0).to_radians(),
            radius: 0.26 + tmp_n * 0.64,
            strength: 0.38 + tmp_n * 0.60,
            label: "THM",
        },
        RadarBlip {
            angle_rad: (292.0 + net_n * 40.0).to_radians(),
            radius: 0.22 + net_n * 0.68,
            strength: 0.40 + net_n * 0.58,
            label: "NET",
        },
        RadarBlip {
            angle_rad: ws_ang,
            radius: 0.78,
            strength: 0.85,
            label: "SEC",
        },
    ]
}

// ============================================================================
// 21. Origami Paper — Window Aspect Geometry & Golden Ratio (Phi) Fold Math
// ============================================================================

#[derive(Clone, Copy, Debug)]
pub struct OrigamiRatio {
    pub num: u32,
    pub den: u32,
    pub ratio: f64,
    pub phi_pct: u32,
    pub fold_angle: f64,
}

fn gcd_u32(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a.max(1)
}

pub fn origami_from_size(w: i64, h: i64, cpu_pct: f64) -> OrigamiRatio {
    let wu = w.clamp(1, 16384) as u32;
    let hu = h.clamp(1, 16384) as u32;
    let raw = wu as f64 / hu as f64;
    let major = raw.max(1.0 / raw);

    // Closest architectural ratio or clean GCD
    let presets: &[(u32, u32)] = &[
        (1, 1),
        (4, 3),
        (3, 2),
        (16, 10),
        (16, 9),
        (21, 9),
        (3, 4),
        (2, 3),
        (9, 16),
    ];
    let mut best = None;
    let mut best_err = 0.045_f64;
    for &(pn, pd) in presets {
        let err = (raw - pn as f64 / pd as f64).abs();
        if err < best_err {
            best_err = err;
            best = Some((pn, pd));
        }
    }
    let (num, den) = if let Some(pair) = best {
        pair
    } else {
        let g = gcd_u32(wu, hu);
        let (rn, rd) = (wu / g, hu / g);
        if rn <= 32 && rd <= 32 {
            (rn, rd)
        } else {
            ((raw * 10.0).round().max(1.0) as u32, 10)
        }
    };

    let delta = ((major - PHI).abs() / PHI).clamp(0.0, 1.0);
    let phi_pct = ((1.0 - delta) * 100.0).round() as u32;
    let fold_angle = 18.0 + (cpu_pct.clamp(0.0, 100.0) / 100.0) * 54.0;

    OrigamiRatio {
        num,
        den,
        ratio: raw,
        phi_pct,
        fold_angle,
    }
}

// ============================================================================
// 22. Synthwave Tape — Analog VU Ballistics, dBFS & PipeWire Transport
// ============================================================================

#[derive(Clone, Copy, Debug)]
pub struct TapeLevels {
    pub vu_left: f64,
    pub vu_right: f64,
    pub db_left: f64,
    pub db_right: f64,
    pub reel_angle: f64,
}

pub fn linear_to_dbfs(level: f64) -> f64 {
    let v = if level.is_finite() && level > 1e-4 {
        level
    } else {
        1e-4
    };
    (20.0 * v.log10()).clamp(-48.0, 3.0)
}

pub fn tape_from_bands(bands: &[f64], peak: f64, unix_secs: f64) -> TapeLevels {
    let half = bands.len() / 2;
    let mut left_acc = 0.0;
    let mut right_acc = 0.0;
    if half > 0 {
        for &b in &bands[..half] {
            left_acc += b.clamp(0.0, 1.5);
        }
        for &b in &bands[half..] {
            right_acc += b.clamp(0.0, 1.5);
        }
        left_acc /= half as f64;
        right_acc /= (bands.len() - half).max(1) as f64;
    }
    let pk = peak.clamp(0.0, 1.2);
    let vu_left = (left_acc * 0.72 + pk * 0.45).clamp(0.0, 1.0);
    let vu_right = (right_acc * 0.78 + pk * 0.40).clamp(0.0, 1.0);

    let speed = if pk > 0.015 {
        1.6 + pk * 3.8
    } else {
        0.18
    };
    let reel_angle = (unix_secs * speed).rem_euclid(2.0 * PI);

    TapeLevels {
        vu_left,
        vu_right,
        db_left: linear_to_dbfs(vu_left),
        db_right: linear_to_dbfs(vu_right),
        reel_angle,
    }
}

pub fn parse_wpctl_volume(output: &str) -> (u32, bool) {
    let muted = output.contains("MUTED");
    let vol = output
        .split_whitespace()
        .find_map(|tok| tok.parse::<f64>().ok())
        .map(|v| (v * 100.0).round().clamp(0.0, 150.0) as u32)
        .unwrap_or(50);
    (vol, muted)
}

pub fn read_pipewire_volume_compact() -> (u32, bool) {
    Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| parse_wpctl_volume(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or((50, false))
}

// ============================================================================
// 23. Biolum Reef — Abyssal Metabolic Pulse & Jellyfish Filament Harmonics
// ============================================================================

#[derive(Clone, Copy, Debug)]
pub struct BiolumState {
    pub bpm: u32,
    pub depth_m: u32,
    pub phase: f64,
    pub vitality: f64,
    pub zone: &'static str,
}

pub fn biolum_state(
    cpu_pct: f64,
    ram_frac: f64,
    temp_c: Option<f64>,
    unix_secs: f64,
) -> BiolumState {
    let c = (cpu_pct / 100.0).clamp(0.0, 1.0);
    let r = ram_frac.clamp(0.0, 1.0);
    let t = temp_c
        .map(|v| ((v - 30.0) / 55.0).clamp(0.0, 1.0))
        .unwrap_or(0.28);
    let vitality = (c * 0.50 + r * 0.25 + t * 0.25).clamp(0.0, 1.0);
    let bpm = (46.0 + vitality * 74.0).round() as u32;
    let depth_m = (3800.0 - vitality * 3200.0).round() as u32;
    let zone = if depth_m >= 2600 {
        "ABYSSAL"
    } else if depth_m >= 1200 {
        "BATHYAL"
    } else {
        "TWILIGHT"
    };
    let freq_hz = (bpm as f64 / 60.0) * 0.5;
    let phase = (unix_secs * freq_hz * 2.0 * PI).rem_euclid(2.0 * PI);
    BiolumState {
        bpm,
        depth_m,
        phase,
        vitality,
        zone,
    }
}

pub fn filament_wave(x_norm: f64, phase: f64, harmonic: f64, amp: f64) -> f64 {
    let w1 = (x_norm * harmonic * 2.0 * PI + phase).sin();
    let w2 = (x_norm * harmonic * 3.7 * PI - phase * 0.65).cos() * 0.35;
    (w1 + w2) * amp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chronos_beats_and_gmst_in_range() {
        // 1970-01-01 00:00:00 UTC -> BMT 01:00:00 -> 3600 / 86.4 = 41.666... beats
        let c = chronos_from_unix(0.0, 25.0);
        assert!((c.beats - 41.6666).abs() < 0.05);
        assert!(c.gmst_deg >= 0.0 && c.gmst_deg < 360.0);
        assert_eq!(c.utc_hm, "00:00");
    }

    #[test]
    fn parse_proc_net_dev_skips_loopback() {
        let sample = "\
Inter-|   Receive                                                |  Transmit
 face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed
    lo: 9999999   100    0    0    0     0          0         0  8888888   100    0    0    0     0       0          0
  eth0:    1024    10    0    0    0     0          0         0     2048    20    0    0    0     0       0          0
 wlan0:     512     5    0    0    0     0          0         0      256     4    0    0    0     0       0          0
";
        assert_eq!(parse_proc_net_dev(sample), (1536, 2304));
    }

    #[test]
    fn origami_golden_ratio_and_aspect() {
        let hd = origami_from_size(1920, 1080, 10.0);
        assert_eq!((hd.num, hd.den), (16, 9));
        assert!(hd.phi_pct >= 88 && hd.phi_pct <= 95);

        let golden = origami_from_size(1618, 1000, 50.0);
        assert_eq!(golden.phi_pct, 100);
    }

    #[test]
    fn tape_dbfs_and_wpctl_parse() {
        assert!(linear_to_dbfs(0.0) <= -48.0);
        assert!((linear_to_dbfs(1.0) - 0.0).abs() < 1e-6);
        assert_eq!(parse_wpctl_volume("Volume: 0.72"), (72, false));
        assert_eq!(parse_wpctl_volume("Volume: 0.45 [MUTED]"), (45, true));
    }

    #[test]
    fn biolum_zones_scale_with_load() {
        let calm = biolum_state(5.0, 0.2, Some(34.0), 10.0);
        let hot = biolum_state(92.0, 0.85, Some(78.0), 10.0);
        assert_eq!(calm.zone, "ABYSSAL");
        assert_eq!(hot.zone, "TWILIGHT");
        assert!(hot.bpm > calm.bpm);
    }
}
