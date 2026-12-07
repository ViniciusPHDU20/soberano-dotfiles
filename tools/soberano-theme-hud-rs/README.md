# Soberano Theme HUD (`soberano-theme-hud-rs`)

Motor unificado em Rust + GTK4 `gtk4-layer-shell` + Cairo que fornece os instrumentos vetoriais de borda e selos de desktop por tema no Soberano Dotfiles (presets do `WayleBarPresetSelect.sh`).

Modos `--hud <modo>`:
- `cyberpunk` — Deck inferior de telemetria Night City (barras segmentadas de CPU/RAM + alvo ativo + chanfros 45°)
- `swiss` — Cabeçalho tipográfico suíço superior (grade de referência, índice de fólio e coordenadas)
- `retro` — Linha de mainframe TTY/fósforo inferior (`tty`, load average, memória e uptime)
- `crimson` — Asas táticas inferiores com medidor térmico circular e trava angular de janela
- `stealth` — Retículas mínimas monocromáticas e leitura de coordenadas sem desfoque
- `zen` — Carimbo *Hanko* flutuante no canto do papel de parede (`Layer::Bottom`, sem reserva de espaço)
- `aurora` — Fita espectral inferior integrada ao papel de parede (`Layer::Bottom`, sem reserva de espaço)
- `portal` — Cápsulas chanfradas inferiores da Portal Gun C-137 (vórtice dimensional + fluido quântico e telemetria)
- `baphomet` — Lajes herméticas inferiores de obsidiana e ouro alquímico com Oraculum central (`SOLVE ET COAGULA`, Lua Sinódica, Hora Planetária e `TABULA 𒁹..𒐝`)

Modo `--watch <modo>` emite stream JSON via socket2 do Hyprland para módulos customizados do Wayle.

## Compilação

```bash
./tools/build.sh --only soberano-theme-hud-rs
```
