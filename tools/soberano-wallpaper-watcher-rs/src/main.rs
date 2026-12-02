use serde_json::Value;
use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static RUNNING: AtomicBool = AtomicBool::new(true);

extern "C" fn handle_signal(_sig: libc::c_int) {
    RUNNING.store(false, Ordering::SeqCst);
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct WatcherConfig {
    silent: bool,
    automute: bool,
    fullscreen_pause: bool,
}

impl Default for WatcherConfig {
    fn default() -> Self {
        Self {
            silent: false,
            automute: false,
            fullscreen_pause: true,
        }
    }
}

fn find_hypr_socket(sock_name: &str) -> Option<PathBuf> {
    let uid = unsafe { libc::getuid() };
    let base = env::var("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(format!("/run/user/{uid}")))
        .join("hypr");

    let mut candidates = Vec::new();
    if let Ok(sig) = env::var("HYPRLAND_INSTANCE_SIGNATURE") {
        if !sig.is_empty() {
            let p = base.join(sig).join(sock_name);
            if p.exists() {
                candidates.push(p);
            }
        }
    }
    if let Ok(entries) = fs::read_dir(&base) {
        for e in entries.flatten() {
            let p = e.path().join(sock_name);
            if p.exists() {
                candidates.push(p);
            }
        }
    }

    candidates.into_iter().max_by_key(|p| {
        fs::metadata(p)
            .and_then(|m| m.modified())
            .unwrap_or(UNIX_EPOCH)
    })
}

fn query_hypr(sock_cache: &mut Option<PathBuf>, cmd: &str) -> Option<Value> {
    if sock_cache.as_ref().map_or(true, |p| !p.exists()) {
        *sock_cache = find_hypr_socket(".socket.sock");
    }
    let sock_path = sock_cache.as_ref()?;
    let Ok(mut stream) = UnixStream::connect(sock_path) else {
        *sock_cache = None;
        return None;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(400)));
    let req = format!("j/{cmd}");
    if stream.write_all(req.as_bytes()).is_err() {
        *sock_cache = None;
        return None;
    }
    let mut buf = Vec::with_capacity(4096);
    if stream.read_to_end(&mut buf).is_err() || buf.is_empty() {
        return None;
    }
    serde_json::from_slice(&buf).ok()
}

fn is_fullscreen_val(val: Option<&Value>) -> bool {
    match val {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_u64().unwrap_or(0) > 0,
        _ => false,
    }
}

fn read_config(
    path: &Path,
    last_mtime: &mut Option<SystemTime>,
    cached: &mut WatcherConfig,
) -> WatcherConfig {
    let mtime = fs::metadata(path).and_then(|m| m.modified()).ok();
    if mtime == *last_mtime && last_mtime.is_some() {
        return *cached;
    }
    *last_mtime = mtime;

    let mut cfg = WatcherConfig::default();
    if let Ok(raw) = fs::read_to_string(path) {
        if let Ok(v) = serde_json::from_str::<Value>(&raw) {
            cfg.silent = v.get("silent").and_then(|x| x.as_bool()).unwrap_or(false);
            cfg.automute = v.get("automute").and_then(|x| x.as_bool()).unwrap_or(false);
            cfg.fullscreen_pause = v
                .get("fullscreen_pause")
                .and_then(|x| x.as_bool())
                .unwrap_or(true);
        }
    }
    *cached = cfg;
    cfg
}

fn apply_runtime_mute(script_path: &Path, mute: bool) {
    let arg = if mute { "1" } else { "0" };
    let _ = Command::new(script_path)
        .args(["--runtime-mute", arg])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn spawn_socket2_notifier(notify_pair: Arc<(Mutex<u64>, Condvar)>) {
    std::thread::spawn(move || {
        while RUNNING.load(Ordering::SeqCst) {
            if let Some(sock2) = find_hypr_socket(".socket2.sock") {
                if let Ok(stream) = UnixStream::connect(&sock2) {
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let mut reader = BufReader::new(stream);
                    let mut line = String::new();
                    while RUNNING.load(Ordering::SeqCst) {
                        line.clear();
                        match reader.read_line(&mut line) {
                            Ok(0) => break,
                            Ok(_) => {
                                if line.starts_with("workspace")
                                    || line.starts_with("activewindow")
                                    || line.starts_with("fullscreen")
                                    || line.starts_with("openwindow")
                                    || line.starts_with("closewindow")
                                    || line.starts_with("focusedmon")
                                {
                                    let (lock, cvar) = &*notify_pair;
                                    let mut seq = lock.lock().unwrap();
                                    *seq = seq.wrapping_add(1);
                                    cvar.notify_all();
                                }
                            }
                            Err(ref e)
                                if e.kind() == std::io::ErrorKind::WouldBlock
                                    || e.kind() == std::io::ErrorKind::TimedOut =>
                            {
                                continue;
                            }
                            Err(_) => break,
                        }
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
}

fn main() {
    if env::args().any(|a| a == "--help" || a == "-h") {
        println!("soberano-wallpaper-watcher-rs — Native Hyprland live wallpaper audio watcher");
        println!("Usage: soberano-wallpaper-watcher-rs [--help|--version]");
        return;
    }
    if env::args().any(|a| a == "--version" || a == "-V") {
        println!("soberano-wallpaper-watcher-rs {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    unsafe {
        libc::signal(libc::SIGINT, handle_signal as *const () as libc::sighandler_t);
        libc::signal(libc::SIGTERM, handle_signal as *const () as libc::sighandler_t);
    }

    let home = env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let config_dir = env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(&home).join(".config"));
    let cfg_path = config_dir.join("soberano/livewallpaper.json");

    let script_path = env::current_exe()
        .ok()
        .and_then(|p| fs::canonicalize(p).ok())
        .and_then(|p| p.parent().map(|d| d.join("soberano-livewallpaper.sh")))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| PathBuf::from(&home).join("dotfiles/scripts/soberano-livewallpaper.sh"));

    let notify_pair = Arc::new((Mutex::new(0u64), Condvar::new()));
    spawn_socket2_notifier(Arc::clone(&notify_pair));

    let mut last_mtime: Option<SystemTime> = None;
    let mut cached_cfg = WatcherConfig::default();
    let mut sock_cache: Option<PathBuf> = None;
    let mut last_muted: Option<bool> = None;
    let mut last_seq = 0u64;

    while RUNNING.load(Ordering::SeqCst) {
        let cfg = read_config(&cfg_path, &mut last_mtime, &mut cached_cfg);

        if cfg.silent {
            if last_muted != Some(true) {
                apply_runtime_mute(&script_path, true);
                last_muted = Some(true);
            }
        } else if !cfg.automute && !cfg.fullscreen_pause {
            if last_muted != Some(false) {
                apply_runtime_mute(&script_path, false);
                last_muted = Some(false);
            }
        } else {
            let ws = query_hypr(&mut sock_cache, "activeworkspace");
            let win = query_hypr(&mut sock_cache, "activewindow");

            let ws_windows = ws
                .as_ref()
                .and_then(|v| v.get("windows"))
                .and_then(|w| w.as_i64())
                .unwrap_or(0);
            let ws_fullscreen =
                ws.as_ref().and_then(|v| v.get("hasfullscreen")).and_then(|f| f.as_bool()).unwrap_or(false);
            let win_fullscreen = is_fullscreen_val(win.as_ref().and_then(|v| v.get("fullscreen")));

            let should_mute = (cfg.fullscreen_pause && (win_fullscreen || ws_fullscreen))
                || (cfg.automute && ws_windows > 0);

            if last_muted != Some(should_mute) {
                apply_runtime_mute(&script_path, should_mute);
                last_muted = Some(should_mute);
            }
        }

        let (lock, cvar) = &*notify_pair;
        let guard = lock.lock().unwrap();
        if *guard == last_seq {
            let (new_guard, _) = cvar.wait_timeout(guard, Duration::from_millis(500)).unwrap();
            last_seq = *new_guard;
        } else {
            last_seq = *guard;
        }
    }
}
