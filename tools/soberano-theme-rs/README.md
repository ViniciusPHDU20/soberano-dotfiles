# soberano-theme-rs

Motor nativo em **Rust + GTK4 (`gtk4-layer-shell`)** responsável por toda a engine de **Temas Unificados (`1..23`)**, **Presets de Barra Wayle (`1..26`)**, **Shaders GLSL `#version 300 es` Adaptativos** e pelo **Seletor Visual GTK4 (`Soberano Studio`)** — substituindo integralmente a lógica Bash + Python inline que antes vivia em `WayleBarPresetSelect.sh` e `soberano-theme.sh`.

## Recursos

- **Zero Python em runtime**: edição determinística de `config/wayle/config.toml`, `gaps_dynamic.lua`, `index.scss`, `kitty.conf`, GTK/Qt/Fuzzel e injeção de paleta Matugen nos shaders GLSL em Rust puro.
- **Invariantes verificados em tempo de compilação e `cargo test`**:
  - `Rounding` tipado (`none | sm | md | lg | full` — nunca `"xl"`).
  - Garantia automatizada de que `"systray"` nunca entra em grupos `{ name = ..., modules = [...] }` do Wayle 0.7.1.
- **Seletor Visual GTK4 (`Super + Ctrl + B`)**: cards visuais dos 23 temas com miniaturas em cache assíncrono (`~/.cache/soberano-theme-thumbs/`), busca instantânea, aba dedicada para os 26 presets de barra e aplicação isolada via `systemd-run --user --scope`.
