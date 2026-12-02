# soberano-keybinds-rs

Native Rust + GTK4 + `gtk4-layer-shell` Keybindings HUD for Soberano Linux, replacing the PyQt6 + Chromium WebEngine HUD (`HyprKeybindsHUD.py`).

## Features
- Toggle singleton via `$XDG_RUNTIME_DIR/soberano_keybinds_hud.sock` (`Super + K` opens/closes cleanly)
- Live search by shortcut name, description, key combo, or tags
- Category filter tabs (`Todos`, `Rice`, `Janelas`, `Workspaces`, `Utilitários`)
- Hides Live Wallpaper shortcuts automatically if `linux-wallpaperengine` is not installed
- Dynamic Matugen palette (`~/.config/gtk-4.0/colors.css` + `colors_dynamic.lua` fallback)
- Layer-shell overlay with `Esc`, close button, and click-outside backdrop dismissal
