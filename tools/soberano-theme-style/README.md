# soberano-theme-style

Biblioteca interna compartilhada (zero dependências externas) que expõe a geometria, bordas, texturas CSS, tipografia e overrides de foco/scrollbar para todos os **23 temas oficiais** do Soberano Dotfiles.

## Invariantes

- **Zero cores fixas hardcoded (`#rrggbb`)**: todas as superfícies, bordas, brilhos e texturas usam exclusivamente os tokens dinâmicos do Matugen (`@accent_color`, `@window_bg_color`, `@card_bg_color`, `@window_fg_color` ou os valores hex já resolvidos do papel de parede ativo) combinados com transparências neutras.
- **Fonte única do tema ativo**: lê `~/.cache/soberano_active_theme.txt` (`1..=23`, fallback `1`).
- **Consumidores**: `soberano-keybinds-rs`, `soberano-hardware-menu-rs`, `soberano-overview-rs`, `wallpaper-picker-rs`, `display-picker-rs` e `soberano-sysup-rs`.

## Testes unitários

```bash
cargo test --manifest-path tools/soberano-theme-style/Cargo.toml
```
