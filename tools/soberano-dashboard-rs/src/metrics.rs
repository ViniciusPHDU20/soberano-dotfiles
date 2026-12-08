use std::env;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub const HIST_LEN: usize = 32;
pub const BANDS_LEN: usize = 16;

#[derive(Clone)]
pub struct LiveTelemetry {
    pub cpu_pct: f64,
    pub ram_used_g: f64,
    pub ram_total_g: f64,
    pub temp_c: Option<f64>,
    pub uptime: String,
    pub cpu_hist: [f64; HIST_LEN],
    pub ram_hist: [f64; HIST_LEN],
    pub active_ws: i64,
    pub mon_w: i64,
    pub mon_h: i64,
    pub mon_hz: i64,
    pub win_class: String,
    pub win_w: i64,
    pub win_h: i64,
    pub has_win: bool,
    pub audio_bands: [f64; BANDS_LEN],
    pub audio_peak: f64,
    pub accent_rgb: (f64, f64, f64),
    pub fg_rgb: (f64, f64, f64),
}

impl Default for LiveTelemetry {
    fn default() -> Self {
        Self {
            cpu_pct: 0.0,
            ram_used_g: 0.0,
            ram_total_g: 16.0,
            temp_c: None,
            uptime: "0m".to_string(),
            cpu_hist: [0.0; HIST_LEN],
            ram_hist: [0.0; HIST_LEN],
            active_ws: 1,
            mon_w: 1920,
            mon_h: 1080,
            mon_hz: 60,
            win_class: "desktop".to_string(),
            win_w: 0,
            win_h: 0,
            has_win: false,
            audio_bands: [0.0; BANDS_LEN],
            audio_peak: 0.0,
            accent_rgb: (0.588, 0.804, 0.973),
            fg_rgb: (0.89, 0.90, 0.93),
        }
    }
}

impl LiveTelemetry {
    pub fn push_sample(&mut self, cpu_pct: f64, ram_used: f64, ram_total: f64) {
        self.cpu_pct = cpu_pct;
        self.ram_used_g = ram_used;
        self.ram_total_g = ram_total.max(1.0);
        let ram_pct = ((ram_used / self.ram_total_g) * 100.0).clamp(0.0, 100.0);
        self.cpu_hist.rotate_left(1);
        self.cpu_hist[HIST_LEN - 1] = cpu_pct.clamp(0.0, 100.0);
        self.ram_hist.rotate_left(1);
        self.ram_hist[HIST_LEN - 1] = ram_pct;
    }
}

pub fn home_dir() -> String {
    env::var("HOME").unwrap_or_else(|_| "/tmp".to_string())
}

pub fn cache_dir() -> PathBuf {
    env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| Path::new(&home_dir()).join(".cache"))
}

pub fn runtime_dir() -> PathBuf {
    env::var("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/tmp"))
}

pub fn socket_path() -> PathBuf {
    runtime_dir().join("soberano_dashboard.sock")
}

pub fn read_active_theme_id() -> u8 {
    fs::read_to_string(cache_dir().join("soberano_active_theme.txt"))
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .filter(|&n| (1..=23).contains(&n))
        .unwrap_or(1)
}

pub fn read_active_preset_id() -> u8 {
    fs::read_to_string(cache_dir().join("soberano_wayle_preset.txt"))
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .unwrap_or(2)
}

pub fn parse_hex_rgb(hex: &str) -> Option<(f64, f64, f64)> {
    let s = hex.trim().trim_start_matches('#');
    if s.len() < 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()? as f64 / 255.0;
    let g = u8::from_str_radix(&s[2..4], 16).ok()? as f64 / 255.0;
    let b = u8::from_str_radix(&s[4..6], 16).ok()? as f64 / 255.0;
    Some((r, g, b))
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

pub type MatugenColors = (String, String, (f64, f64, f64), (f64, f64, f64));

pub fn load_matugen_colors() -> MatugenColors {
    let home = home_dir();
    let gtk_colors = Path::new(&home).join(".config/gtk-4.0/colors.css");
    if let Ok(content) = fs::read_to_string(&gtk_colors) {
        if !content.trim().is_empty() {
            let mut accent = "#96cdf8".to_string();
            let mut fg = "#e0e3e8".to_string();
            for line in content.lines() {
                if let Some(rest) = line.strip_prefix("@define-color accent_color ") {
                    accent = rest.trim().trim_end_matches(';').to_string();
                } else if let Some(rest) = line.strip_prefix("@define-color window_fg_color ") {
                    fg = rest.trim().trim_end_matches(';').to_string();
                }
            }
            let a_rgb = parse_hex_rgb(&accent).unwrap_or((0.588, 0.804, 0.973));
            let f_rgb = parse_hex_rgb(&fg).unwrap_or((0.89, 0.90, 0.93));
            return (content, accent, a_rgb, f_rgb);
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

    let css = format!(
        "@define-color accent_color {accent};\n\
         @define-color accent_fg_color {bg};\n\
         @define-color window_bg_color {bg};\n\
         @define-color window_fg_color #e0e3e8;\n\
         @define-color card_bg_color #24292e;\n\
         @define-color headerbar_bg_color #1b2024;\n\
         @define-color destructive_color #ffb4ab;\n"
    );
    let a_rgb = parse_hex_rgb(&accent).unwrap_or((0.588, 0.804, 0.973));
    (css, accent, a_rgb, (0.878, 0.890, 0.910))
}

pub fn spawn_detached(cmd: &str, args: &[&str]) {
    let home = home_dir();
    let base_path = env::var("PATH").unwrap_or_else(|_| "/usr/local/bin:/usr/bin:/bin".to_string());
    let enriched_path = format!("{home}/.local/bin:{home}/dotfiles/scripts:{base_path}");

    // Escape wayle.service cgroup into a transient user scope so actions that stop or restart
    // wayle.service (Temas, Barras, Modo Gamer) are never SIGTERM'd mid-execution.
    let scope_res = Command::new("systemd-run")
        .args(["--user", "--scope", "--quiet", "--"])
        .arg(cmd)
        .args(args)
        .env("PATH", &enriched_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    if scope_res.is_ok() {
        return;
    }

    // Fallback via setsid -f when user systemd manager is unavailable
    let res = Command::new("setsid")
        .arg("-f")
        .arg(cmd)
        .args(args)
        .env("PATH", &enriched_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    if res.is_err() {
        let _ = Command::new(cmd)
            .args(args)
            .env("PATH", enriched_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

pub fn read_cpu_pair() -> (u64, u64) {
    if let Ok(stat) = fs::read_to_string("/proc/stat") {
        if let Some(first) = stat.lines().next() {
            let mut parts = first.split_whitespace();
            if parts.next() == Some("cpu") {
                let vals: Vec<u64> = parts.filter_map(|s| s.parse::<u64>().ok()).collect();
                let total: u64 = vals.iter().sum();
                let idle = vals.get(3).copied().unwrap_or(0) + vals.get(4).copied().unwrap_or(0);
                return (total, idle);
            }
        }
    }
    (0, 0)
}

pub fn read_ram_gib() -> (f64, f64) {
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
    let gib = 1024.0 * 1024.0;
    (((total_kb - avail_kb).max(0.0)) / gib, total_kb / gib)
}

pub fn read_temp_c() -> Option<f64> {
    let preferred = ["k10temp", "coretemp", "zenpower", "acpitz"];
    let mut best_prio = usize::MAX;
    let mut best = None;
    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        for entry in entries.flatten() {
            let dir = entry.path();
            let name = fs::read_to_string(dir.join("name"))
                .unwrap_or_default()
                .to_lowercase();
            if let Ok(raw) = fs::read_to_string(dir.join("temp1_input")) {
                if let Ok(milli) = raw.trim().parse::<f64>() {
                    let c = milli / 1000.0;
                    if c > 0.0 && c < 130.0 {
                        let prio = preferred
                            .iter()
                            .position(|&p| name.contains(p))
                            .unwrap_or(preferred.len());
                        if prio < best_prio {
                            best_prio = prio;
                            best = Some(c);
                        }
                    }
                }
            }
        }
    }
    best
}

pub fn read_uptime() -> String {
    if let Ok(raw) = fs::read_to_string("/proc/uptime") {
        if let Some(sec_str) = raw.split_whitespace().next() {
            if let Ok(secs) = sec_str.parse::<f64>() {
                let total_m = (secs as u64) / 60;
                let h = total_m / 60;
                let m = total_m % 60;
                return format!("{h}h {m:02}m");
            }
        }
    }
    "—".to_string()
}

pub fn read_wpctl_volume() -> (f64, bool) {
    let Ok(out) = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
    else {
        return (50.0, false);
    };
    let s = String::from_utf8_lossy(&out.stdout);
    let muted = s.contains("[MUTED]");
    let vol = s
        .split_whitespace()
        .find_map(|w| w.parse::<f64>().ok())
        .unwrap_or(0.5);
    ((vol * 100.0).clamp(0.0, 150.0), muted)
}

pub fn read_wpctl_mic_muted() -> bool {
    let Ok(out) = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SOURCE@"])
        .output()
    else {
        return false;
    };
    String::from_utf8_lossy(&out.stdout).contains("[MUTED]")
}

pub fn read_player_info() -> (String, String, bool) {
    let Ok(status_out) = Command::new("playerctl").arg("status").output() else {
        return (
            "Nenhuma mídia ativa".to_string(),
            "Player ocioso".to_string(),
            false,
        );
    };
    let status = String::from_utf8_lossy(&status_out.stdout).trim().to_string();
    if status != "Playing" && status != "Paused" {
        return (
            "Nenhuma mídia ativa".to_string(),
            "Abra um player ou Spotify".to_string(),
            false,
        );
    }
    let meta = Command::new("playerctl")
        .args(["metadata", "--format", "{{title}}\n{{artist}}"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let mut lines = meta.lines();
    let title = lines
        .next()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("Reproduzindo mídia");
    let artist = lines
        .next()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or(&status);
    (
        title.chars().take(34).collect(),
        artist.chars().take(34).collect(),
        status == "Playing",
    )
}

pub fn read_shader_state() -> String {
    let p = Path::new(&home_dir()).join(".config/hypr/.current_shader");
    fs::read_to_string(p)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "off".to_string())
}

pub fn read_gamemode_active() -> bool {
    runtime_dir().join("hypr_gamemode.state").is_file()
}

pub fn read_power_profile() -> String {
    if read_gamemode_active() {
        return "game".to_string();
    }
    let rt_state = runtime_dir().join("soberano_power_profile.state");
    if let Ok(s) = fs::read_to_string(rt_state) {
        let p = s.trim();
        if !p.is_empty() {
            return p.to_string();
        }
    }
    "balanced".to_string()
}

pub fn read_sound_enabled() -> bool {
    let cfg_dir = env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| Path::new(&home_dir()).join(".config"));
    let p = cfg_dir.join("soberano/sound.conf");
    if let Ok(txt) = fs::read_to_string(p) {
        for line in txt.lines() {
            let clean = line.split('#').next().unwrap_or("").trim();
            if let Some((k, v)) = clean.split_once('=') {
                if k.trim() == "enabled" {
                    return v.trim() != "0";
                }
            }
        }
    }
    true
}

fn query_hypr_socket_raw(cmd: &[u8]) -> Option<String> {
    let sig = env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;
    let sock = runtime_dir().join("hypr").join(sig).join(".socket.sock");
    let mut stream = UnixStream::connect(sock).ok()?;
    stream.write_all(cmd).ok()?;
    let mut out = String::new();
    stream.read_to_string(&mut out).ok()?;
    Some(out)
}

pub fn parse_json_int(raw: &str, key: &str) -> Option<i64> {
    let pat = format!("\"{key}\":");
    let pos = raw.find(&pat)? + pat.len();
    let rest = raw[pos..].trim_start();
    let digits: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    digits.parse().ok()
}

fn parse_json_str(raw: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\":");
    let pos = raw.find(&pat)? + pat.len();
    let rest = raw[pos..].trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn parse_json_pair(raw: &str, key: &str) -> Option<(i64, i64)> {
    let pat = format!("\"{key}\":");
    let pos = raw.find(&pat)? + pat.len();
    let rest = raw[pos..].trim_start().strip_prefix('[')?;
    let end = rest.find(']')?;
    let mut nums = rest[..end]
        .split(',')
        .filter_map(|p| p.trim().parse::<i64>().ok());
    Some((nums.next()?, nums.next()?))
}

pub fn refresh_hypr_snapshot(t: &mut LiveTelemetry) {
    if let Some(aw) = query_hypr_socket_raw(b"j/activeworkspace") {
        if let Some(id) = parse_json_int(&aw, "id") {
            t.active_ws = id.max(1);
        }
    }
    if let Some(mons) = query_hypr_socket_raw(b"j/monitors") {
        if let Some(w) = parse_json_int(&mons, "width") {
            t.mon_w = w;
        }
        if let Some(h) = parse_json_int(&mons, "height") {
            t.mon_h = h;
        }
        if let Some(hz) = parse_json_int(&mons, "refreshRate") {
            t.mon_hz = hz;
        }
    }
    t.has_win = false;
    if let Some(win) = query_hypr_socket_raw(b"j/activewindow") {
        if let Some((w, h)) = parse_json_pair(&win, "size") {
            if w > 0 && h > 0 {
                t.has_win = true;
                t.win_w = w;
                t.win_h = h;
                if let Some(cls) = parse_json_str(&win, "class") {
                    if !cls.is_empty() {
                        t.win_class = cls;
                    }
                }
            }
        }
    }
}

pub fn kanji_ws(id: i64) -> &'static str {
    match id {
        1 => "一",
        2 => "二",
        3 => "三",
        4 => "四",
        5 => "五",
        6 => "六",
        7 => "七",
        8 => "八",
        9 => "九",
        10 => "十",
        _ => "禅",
    }
}

pub fn start_aurora_spectrum_reader(
    stop: Arc<AtomicBool>,
    out_slot: Arc<Mutex<([f64; BANDS_LEN], f64)>>,
) {
    const N: usize = 512;
    const RATE: f64 = 16_000.0;
    const FREQS: [f64; BANDS_LEN] = [
        60.0, 88.0, 125.0, 180.0, 255.0, 360.0, 510.0, 720.0,
        1020.0, 1440.0, 2040.0, 2880.0, 4080.0, 5200.0, 6200.0, 7200.0,
    ];

    let coeffs: [f64; BANDS_LEN] = std::array::from_fn(|i| {
        let k = (N as f64 * FREQS[i] / RATE).round().max(1.0);
        let omega = 2.0 * std::f64::consts::PI * k / N as f64;
        2.0 * omega.cos()
    });
    let hann: Vec<f64> = (0..N)
        .map(|n| 0.5 * (1.0 - (2.0 * std::f64::consts::PI * n as f64 / (N - 1) as f64).cos()))
        .collect();

    std::thread::spawn(move || {
        let sink = Command::new("pactl")
            .args(["get-default-sink"])
            .stderr(Stdio::null())
            .output()
            .ok()
            .and_then(|o| {
                let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
                if s.is_empty() { None } else { Some(format!("{s}.monitor")) }
            });

        let mut cmd = Command::new("parecord");
        cmd.args([
            "--raw",
            "--rate=16000",
            "--channels=1",
            "--format=s16le",
            "--latency-msec=25",
        ]);
        if let Some(ref dev) = sink {
            cmd.args(["-d", dev]);
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());

        let Ok(mut child) = cmd.spawn() else {
            return;
        };

        let mut smooth = [0.0_f64; BANDS_LEN];
        if let Some(mut stdout) = child.stdout.take() {
            let mut raw = [0_u8; N * 2];
            let mut samples = [0.0_f64; N];
            while !stop.load(Ordering::Relaxed) {
                if stdout.read_exact(&mut raw).is_err() {
                    break;
                }
                let mut mean = 0.0_f64;
                let mut sum_sq = 0.0_f64;
                for (idx, chunk) in raw.as_chunks::<2>().0.iter().enumerate() {
                    let s = i16::from_le_bytes([chunk[0], chunk[1]]) as f64 / 32768.0;
                    samples[idx] = s;
                    mean += s;
                    sum_sq += s * s;
                }
                mean /= N as f64;
                let rms = (sum_sq / N as f64 - mean * mean).max(0.0).sqrt();

                let mut peak = 0.0_f64;
                if rms < 0.0012 {
                    for b in &mut smooth {
                        *b *= 0.72;
                        if *b < 0.005 {
                            *b = 0.0;
                        }
                        if *b > peak {
                            peak = *b;
                        }
                    }
                } else {
                    for (idx, s) in samples.iter_mut().enumerate() {
                        *s = (*s - mean) * hann[idx];
                    }
                    for i in 0..BANDS_LEN {
                        let c = coeffs[i];
                        let mut q1 = 0.0_f64;
                        let mut q2 = 0.0_f64;
                        for &x in &samples {
                            let q0 = c * q1 - q2 + x;
                            q2 = q1;
                            q1 = q0;
                        }
                        let power = (q1 * q1 + q2 * q2 - q1 * q2 * c).max(0.0);
                        let mag = power.sqrt() / (N as f64 * 0.25);
                        let norm = (mag.sqrt() * 1.45 * (1.0 + i as f64 * 0.04)).clamp(0.0, 1.0);
                        let alpha = if norm > smooth[i] { 0.62 } else { 0.24 };
                        smooth[i] += (norm - smooth[i]) * alpha;
                        if smooth[i] > peak {
                            peak = smooth[i];
                        }
                    }
                }

                if let Ok(mut guard) = out_slot.lock() {
                    *guard = (smooth, peak);
                }
            }
        }
        let _ = child.kill();
        let _ = child.wait();
    });
}
