# soberano-cursors-gen-rs

Gerador nativo em Rust para os 18 pacotes duais de cursor do Soberano Dotfiles (**Hyprcursor** vetorial SVG `.hlc` + **Xcursor** multi-DPI `[24, 32, 48]` + aliases completos).

- **Renderização in-process**: rasteriza os SVGs diretamente via `librsvg` + `cairo::ImageSurface` (`ARgb32`, BGRA pré-multiplicado compatível bit a bit com `Xcur`) e empacota `.hlc` (ZIP RFC 1951 via `flate2`) em paralelo com `rayon`, sem forks de `rsvg-convert` ou `hyprcursor-util`.
- **Aplicação em runtime**: `--theme <id|nome> --apply`, `--all`, `--restore`, gravação de estado (`~/.cache/soberano_cursor_*`), `config/hypr/config/cursor_dynamic.lua`, GTK3/GTK4, `gsettings` e `hyprctl setcursor`.
