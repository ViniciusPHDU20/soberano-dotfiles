# Soberano Draft Ruler (`soberano-draft-ruler-rs`)

Régua de engenharia vetorial em GTK4 `gtk4-layer-shell` + Cairo usada pelo tema **Blueprint Cyanotype** (Preset 19 do Wayle).

- Ancorada no topo da tela (`24 px`), com área transparente e pass-through de mouse (`input_region` vazia).
- Desenha escala graduada em pixels com marcas a cada `10 px`, `50 px` e `100 px`.
- Ouve `.socket2.sock` / `.socket.sock` do Hyprland sem polling (0% CPU em idle) para destacar com cotas CAD a largura e posição exatas da janela em foco.
- Modo `--watch-geo` fornece stream JSON reativo para o módulo `custom-cadgeo` no carimbo inferior do Wayle.

## Compilação

```bash
./tools/build.sh --only soberano-draft-ruler-rs
```
