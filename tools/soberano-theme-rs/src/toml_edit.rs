//! Pure-Rust deterministic TOML / INI / config updaters for Wayle, GTK, Kitty, Fuzzel, and Qt.
//! Replaces the inline Python regex rewriter previously embedded in WayleBarPresetSelect.sh.

use std::collections::HashSet;

/// Update or insert `key = value` pairs inside a single TOML `[table_name]` section,
/// preserving comments, blank lines, and all unrelated keys and tables.
pub fn update_toml_table(toml_text: &str, table_name: &str, kvs: &[(&str, &str)]) -> String {
    let target_header = format!("[{table_name}]");
    let lines: Vec<&str> = toml_text.lines().collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len() + kvs.len());
    let mut in_table = false;
    let mut found_table = false;
    let mut found_keys: HashSet<&str> = HashSet::new();

    for line in lines {
        let trimmed = line.trim();
        if trimmed == target_header {
            in_table = true;
            found_table = true;
            out.push(line.to_string());
            continue;
        }
        if in_table && (trimmed.starts_with('[') || trimmed.starts_with("[[")) {
            for &(k, v) in kvs {
                if !found_keys.contains(k) {
                    out.push(format!("{k} = {v}"));
                }
            }
            in_table = false;
        }
        if in_table {
            let mut replaced = false;
            for &(k, v) in kvs {
                if key_matches_line(trimmed, k) {
                    out.push(format!("{k} = {v}"));
                    found_keys.insert(k);
                    replaced = true;
                    break;
                }
            }
            if !replaced {
                out.push(line.to_string());
            }
        } else {
            out.push(line.to_string());
        }
    }

    if in_table {
        for &(k, v) in kvs {
            if !found_keys.contains(k) {
                out.push(format!("{k} = {v}"));
            }
        }
    }

    if !found_table {
        return toml_text.to_string();
    }

    let mut result = out.join("\n");
    if toml_text.ends_with('\n') {
        result.push('\n');
    }
    result
}

/// Replace the `[[bar.layout]]` block up to the next `[styling]` (or next `[...]` non-layout) section.
pub fn replace_bar_layout(toml_text: &str, new_layout: &str) -> String {
    let Some(start) = toml_text.find("[[bar.layout]]") else {
        return toml_text.to_string();
    };
    let rest = &toml_text[start..];
    // Wayle config always places `[styling]` immediately after `[[bar.layout]]`.
    let end_rel = rest
        .find("\n[styling]")
        .or_else(|| {
            // Fallback: find the next top-level `[` header after the first line.
            let after_first = rest.find('\n')? + 1;
            let mut offset = after_first;
            for line in rest[after_first..].split_inclusive('\n') {
                let t = line.trim();
                if t.starts_with('[') && !t.starts_with("[[bar.layout]]") {
                    return Some(offset.saturating_sub(1));
                }
                offset += line.len();
            }
            None
        })
        .unwrap_or(rest.len());

    let mut result = String::with_capacity(toml_text.len() + new_layout.len());
    result.push_str(&toml_text[..start]);
    result.push_str(new_layout.trim());
    result.push_str(&rest[end_rel..]);
    result
}

/// Update or append a simple `key=value` or `key = value` line in INI-like files
/// (`gtk-3.0/settings.ini`, `gtk-4.0/settings.ini`, `fuzzel.ini`, `qt5ct.conf`).
pub fn upsert_ini_key(text: &str, key: &str, value: &str, sep: &str, ensure_header: Option<&str>) -> String {
    let mut lines: Vec<String> = text.lines().map(ToString::to_string).collect();
    let mut found = false;
    for line in &mut lines {
        let trimmed = line.trim();
        if let Some(after) = trimmed.strip_prefix(key) {
            let after = after.trim_start();
            if after.starts_with('=') {
                *line = format!("{key}{sep}{value}");
                found = true;
                break;
            }
        }
    }
    if !found {
        if lines.is_empty() {
            if let Some(hdr) = ensure_header {
                lines.push(hdr.to_string());
            }
        }
        lines.push(format!("{key}{sep}{value}"));
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// Update Kitty `background_opacity` line while preserving exact formatting.
pub fn update_kitty_opacity(text: &str, opacity: &str) -> String {
    let mut found = false;
    let mut out: Vec<String> = text
        .lines()
        .map(|line| {
            let t = line.trim_start();
            if t.starts_with("background_opacity")
                && t["background_opacity".len()..]
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_whitespace())
            {
                found = true;
                format!("background_opacity          {opacity}")
            } else {
                line.to_string()
            }
        })
        .collect();
    if !found {
        out.push(format!("background_opacity          {opacity}"));
    }
    let mut s = out.join("\n");
    s.push('\n');
    s
}

fn key_matches_line(trimmed: &str, key: &str) -> bool {
    if let Some(rest) = trimmed.strip_prefix(key) {
        rest.starts_with('=') || rest.starts_with(' ') || rest.starts_with('\t')
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toml_table_updates_existing_and_inserts_missing_without_clobbering_other_tables() {
        let src = "\
[bar]
location = \"top\"
rounding = \"md\"

[[bar.layout]]
monitor = \"*\"
show = true
left = [\"dashboard\"]
center = []
right = []
[styling]
rounding = \"md\"
matugen-scheme = \"neutral\"
";
        let updated = update_toml_table(
            src,
            "bar",
            &[
                ("location", "\"bottom\""),
                ("rounding", "\"lg\""),
                ("shadow", "\"floating\""),
            ],
        );
        assert!(updated.contains("location = \"bottom\""));
        assert!(updated.contains("rounding = \"lg\""));
        assert!(updated.contains("shadow = \"floating\""));
        // Styling table rounding must remain untouched
        assert!(updated.contains("[styling]\nrounding = \"md\""));
    }

    #[test]
    fn replace_bar_layout_swaps_block_cleanly() {
        let src = "\
[bar]
scale = 0.94

[[bar.layout]]
monitor = \"*\"
show = true
left = [\"old\"]
center = []
right = []

[styling]
rounding = \"lg\"
";
        let new_l = "[[bar.layout]]\nmonitor = \"*\"\nshow = true\nleft = [\"new\"]\ncenter = [\"clock\"]\nright = [\"systray\"]";
        let out = replace_bar_layout(src, new_l);
        assert!(out.contains("left = [\"new\"]"));
        assert!(!out.contains("left = [\"old\"]"));
        assert!(out.contains("\n[styling]\nrounding = \"lg\""));
    }

    #[test]
    fn ini_and_kitty_updaters_preserve_other_lines() {
        let ini = "[Settings]\ngtk-theme-name=Adwaita\ngtk-icon-theme-name=Old\n";
        let out = upsert_ini_key(ini, "gtk-icon-theme-name", "Tela-blue-dark", "=", Some("[Settings]"));
        assert!(out.contains("gtk-icon-theme-name=Tela-blue-dark"));
        assert!(out.contains("gtk-theme-name=Adwaita"));

        let kitty = "font_size 11.0\nbackground_opacity          0.85\n";
        let kout = update_kitty_opacity(kitty, "0.93");
        assert!(kout.contains("background_opacity          0.93"));
        assert!(kout.contains("font_size 11.0"));
    }
}
