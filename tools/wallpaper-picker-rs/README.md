# Soberano Wallpaper Picker (`wallpaper-picker-rs`)

Cofre de papéis de parede com preview grande, miniaturas assíncronas e filtro por categoria, em GTK4 + `gtk4-layer-shell`.

- **Atalho**: `Super + W`
- **Acervo**: 193 itens de `wallpapers/`, com chips Todos / Dynamic / Anime / Lofi / Natureza / City / Space
- **Preview**: miniatura em resolução cheia do item selecionado, com badge `ATUAL NO DESKTOP`
- **Ações**: aplicar (dispara o Matugen), sortear aleatório, parar live wallpaper
- **Teclado**: `Enter` aplica, `Esc` fecha, duplo clique aplica
- **Tema**: paleta do Matugen aplicada na abertura; nenhum asset de cor próprio

## Build

```bash
./tools/build.sh --only wallpaper-picker-rs
```

O binário sai em `scripts/wallpaper-picker-rs` (o `build.sh` copia de `target/release/`). A compilação usa `-C target-cpu=native`; o artefato commitado é portátil (`x86-64-v2`) e serve de fallback quando o build local não roda na CPU do cliente.
