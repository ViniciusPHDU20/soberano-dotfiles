# Soberano Display Picker (`display-picker-rs`)

Gerenciador nativo de monitores para Hyprland: resolução, taxa de atualização, escala e posição, numa janela GTK4 sobre `gtk4-layer-shell`.

- **Atalho**: `Super + M` (e `Super + Shift + M`)
- **Stack**: Rust + GTK4 + `gtk4-layer-shell`, IPC por `hyprctl monitors -j`
- **Arrasto 1:1**: `gtk4::WindowHandle` move a janela junto com o ponteiro, sem atraso perceptível
- **Tema**: paleta do Matugen lida em tempo de abertura, sem extração de cor própria
- **Sem daemon**: processo único, encerra ao fechar a janela

## Build

```bash
./tools/build.sh --only display-picker-rs
```

O binário sai em `scripts/display-picker-rs` (o `build.sh` copia de `target/release/`). A compilação usa `-C target-cpu=native`; o artefato commitado no repositório é portátil (`x86-64-v2`) e é substituído pelo build local quando a máquina compila.
