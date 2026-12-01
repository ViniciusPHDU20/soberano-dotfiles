# Soberano Overview (`soberano-overview-rs`)

Overview de workspaces em GTK4 sobre `wlr-layer-shell`: cada tile é uma workspace, cada janela aparece em miniatura **ao vivo**, e arrastar a miniatura move a janela de workspace.

- **Atalho**: `Super + A` → `scripts/soberano-overview.sh`
- **Stack**: Rust + GTK4 + `gtk4-layer-shell`, sem runtime web
- **Captura**: `ext-image-copy-capture` sobre os toplevels de `ext-foreign-toplevel-list-v1`; o `identifier` do protocolo é o `stableId`, com fallback por classe e título
- **Previews**: ~700 ms por ciclo, numa thread de captura persistente com coalescência e descarte por geração; buffers em `memfd`, damage total, `ready` aguardado, transform desfeito, box-filter e alpha forçado em 255
- **Gestos**: arrastar move a janela para o tile sob o ponteiro; soltar fora da grade devolve ao lugar de origem. Clique esquerdo troca de workspace, clique do meio fecha a janela
- **Teclado**: setas navegam, `Enter` foca, `Esc` fecha
- **Paleta**: lida do cache do Matugen a cada abertura, com os mesmos tokens do `Appearance.qml` (raio 23/14/12, topo 110, cores `mix`)
- **Daemon**: socket em `$XDG_RUNTIME_DIR/soberano-overview-rs.sock`; `--toggle` retorna `1` quando não há listener

## Custo medido

Um processo residente, ~38 MB privados (79 MB de PSS com as bibliotecas GTK4 compartilhadas), 0% de CPU com o overlay fechado e ~2% aberto. Binário de 738 KB.

Fechado por mais de `SOBERANO_OVERVIEW_IDLE` segundos (padrão 120, `0` desliga o timeout), o daemon encerra e devolve a memória; o próximo `Super + A` sobe de novo em ~330 ms.

## Build

```bash
./tools/build.sh --only soberano-overview-rs
```

O launcher `scripts/soberano-overview.sh` já cobre o cliente: derruba daemon obsoleto (compara o btime em `/proc`), remove link órfão e, se o binário não executar na CPU, recompila localmente antes de abrir.
