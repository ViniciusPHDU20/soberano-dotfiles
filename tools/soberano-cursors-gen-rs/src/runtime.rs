use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::specs::CursorSpec;

pub fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

pub fn config_dir() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"))
}

pub fn cache_dir() -> PathBuf {
    env::var_os("XDG_CACHE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".cache"))
}

pub fn default_icons_dir() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local").join("share"))
        .join("icons")
}

/// Resolve dotfiles checkout cleanly relative to the binary in `<dotfiles>/scripts/`, with `$HOME/dotfiles` fallback.
pub fn dotfiles_dir() -> PathBuf {
    if let Ok(exe) = env::current_exe() {
        if let Ok(canon) = fs::canonicalize(&exe) {
            if let Some(scripts_dir) = canon.parent() {
                if scripts_dir.file_name().and_then(|n| n.to_str()) == Some("scripts") {
                    if let Some(root) = scripts_dir.parent() {
                        if root.join("config").is_dir() {
                            return root.to_path_buf();
                        }
                    }
                }
            }
        }
    }
    home_dir().join("dotfiles")
}

fn upsert_ini_keys(ini_path: &Path, updates: &[(&str, String)]) -> Result<(), String> {
    if let Some(parent) = ini_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let lines: Vec<String> = if ini_path.is_file() {
        fs::read_to_string(ini_path)
            .unwrap_or_default()
            .lines()
            .map(String::from)
            .collect()
    } else {
        vec!["[Settings]".to_string()]
    };

    let mut seen = vec![false; updates.len()];
    let mut new_lines = Vec::with_capacity(lines.len() + updates.len());

    for line in lines {
        let trimmed = line.trim();
        let mut replaced = false;
        for (idx, (k, v)) in updates.iter().enumerate() {
            if trimmed.starts_with(&format!("{k}=")) {
                new_lines.push(format!("{k}={v}"));
                seen[idx] = true;
                replaced = true;
                break;
            }
        }
        if !replaced {
            new_lines.push(line);
        }
    }

    for (idx, (k, v)) in updates.iter().enumerate() {
        if !seen[idx] {
            new_lines.push(format!("{k}={v}"));
        }
    }

    fs::write(ini_path, format!("{}\n", new_lines.join("\n"))).map_err(|e| e.to_string())
}

/// Persist and live-apply active cursor across Hyprland, GTK3/GTK4, and gsettings.
pub fn apply_cursor_runtime(spec: &CursorSpec, size_px: u32) -> Result<(), String> {
    let cache = cache_dir();
    fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
    fs::write(cache.join("soberano_cursor_theme.txt"), format!("{}\n", spec.theme_name))
        .map_err(|e| e.to_string())?;
    fs::write(cache.join("soberano_cursor_size.txt"), format!("{size_px}\n"))
        .map_err(|e| e.to_string())?;

    let hypr_cfg = dotfiles_dir().join("config/hypr/config");
    if hypr_cfg.is_dir() {
        let lua = format!(
            "-- Active Theme Cursor Environment (Auto-managed by soberano-theme)\n\
             hl.env(\"HYPRCURSOR_THEME\", \"{}\")\n\
             hl.env(\"HYPRCURSOR_SIZE\", \"{size_px}\")\n\
             hl.env(\"XCURSOR_THEME\", \"{}\")\n\
             hl.env(\"XCURSOR_SIZE\", \"{size_px}\")\n",
            spec.theme_name, spec.theme_name
        );
        fs::write(hypr_cfg.join("cursor_dynamic.lua"), lua).map_err(|e| e.to_string())?;
    }

    let cfg = config_dir();
    let sz_str = size_px.to_string();
    let gtk_updates = [
        ("gtk-cursor-theme-name", spec.theme_name.to_string()),
        ("gtk-cursor-theme-size", sz_str.clone()),
    ];
    upsert_ini_keys(&cfg.join("gtk-3.0/settings.ini"), &gtk_updates)?;
    upsert_ini_keys(&cfg.join("gtk-4.0/settings.ini"), &gtk_updates)?;

    for args in [
        ["set", "org.gnome.desktop.interface", "cursor-theme", spec.theme_name],
        ["set", "org.gnome.desktop.interface", "cursor-size", &sz_str],
    ] {
        let _ = Command::new("gsettings")
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    if env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        let _ = Command::new("hyprctl")
            .args(["setcursor", spec.theme_name, &sz_str])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    Ok(())
}
