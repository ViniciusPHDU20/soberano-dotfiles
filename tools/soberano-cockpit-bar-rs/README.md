# Soberano Cockpit Bar (`soberano-cockpit-bar-rs`)

Barra inferior GTK4 `layer-shell` do preset 18 do Wayle (Cockpit Split Dual-Surface): relógio com calendário, notificações, volume e rede em ilhas separadas.

- **Sem atalho próprio**: sobe e desce junto com o preset de barra
- **Ciclo de vida**: `scripts/WayleBarPresetSelect.sh` no preset 18 roda `systemd-run --user --unit=soberano-cockpit-bar`; em qualquer outro preset o unit é parado e o processo encerrado
- **Paleta**: herda o Matugen por `~/.config/gtk-4.0/gtk.css` — não faz extração de cor própria, então a troca de tema vale sem reiniciar
- **Camada**: `wlr-layer-shell` na borda inferior, sem roubar foco da janela ativa

## Build

```bash
./tools/build.sh --only soberano-cockpit-bar-rs
```

O binário sai em `scripts/soberano-cockpit-bar-rs`, com link em `~/.local/bin/soberano-cockpit-bar-rs`. Como depende do preset 18 para existir, não há launcher dedicado: quem manda é o seletor de presets.
