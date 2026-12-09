# Suíte Nativa Soberano (`tools/`)

Catorze crates em Rust que substituem shell web, Electron, Qt WebEngine e daemons/scripts Python em runtime. Nenhum deles carrega runtime JavaScript ou Python: são binários nativos falando direto com Wayland, Hyprland, PipeWire, D-Bus e `/proc`.

| Crate | O que faz | Como é disparado | Binário publicado |
| :--- | :--- | :--- | :--- |
| [`soberano-overview-rs`](soberano-overview-rs/README.md) | Grid de workspaces com miniaturas ao vivo, arrasto de janelas e teclado | `Super + A` → `scripts/soberano-overview.sh` | `scripts/soberano-overview-rs` |
| [`wallpaper-picker-rs`](wallpaper-picker-rs/README.md) | Cofre de wallpapers com preview, categorias e Matugen na aplicação | `Super + W` → `scripts/WallpaperSelect.sh` | `scripts/wallpaper-picker-rs` |
| [`display-picker-rs`](display-picker-rs/README.md) | Resolução, Hz, VRR, escala e posição por monitor, com arrasto 1:1 | `Super + M` | `scripts/display-picker-rs` |
| [`soberano-cockpit-bar-rs`](soberano-cockpit-bar-rs/README.md) | Barra inferior do preset 18 (Cockpit Split Dual-Surface) | `WayleBarPresetSelect.sh` no preset 18 | `scripts/soberano-cockpit-bar-rs` |
| [`soberano-draft-ruler-rs`](soberano-draft-ruler-rs/README.md) | Régua CAD Cairo no topo + stream de cotas da janela (Preset 19 Blueprint) | `WayleBarPresetSelect.sh` no preset 19 | `scripts/soberano-draft-ruler-rs` |
| [`soberano-theme-hud-rs`](soberano-theme-hud-rs/README.md) | Motor Cairo de borda/selos vetoriais e telemetry streams por tema (`--hud`/`--watch`) | `soberano-theme-rs` + Wayle custom modules | `scripts/soberano-theme-hud-rs` |
| [`soberano-theme-rs`](soberano-theme-rs/README.md) | Motor nativo de 23 temas, 26 presets Wayle, shaders GLSL adaptativos + Studio visual GTK4 | `Super + Ctrl + B` → `scripts/soberano-theme.sh` / `WayleBarPresetSelect.sh` | `scripts/soberano-theme-rs` |
| [`soberano-soundd-rs`](soberano-soundd-rs/README.md) | Daemon de sons interativos (socket `.socket.sock` a 10 Hz + D-Bus) | `autostart.lua` no início da sessão | `scripts/soberano-soundd-rs` |
| [`soberano-keybinds-rs`](soberano-keybinds-rs/README.md) | HUD interativo de atalhos em GTK4 + layer-shell com busca e abas | `Super + K` / `H` / `?` → `scripts/KeyBinds.sh` | `scripts/soberano-keybinds-rs` |
| [`soberano-hardware-menu-rs`](soberano-hardware-menu-rs/README.md) | Popover CPU/RAM/Disco/Top Processos via `/proc` e `statvfs` | Clique CPU/RAM/Disco na barra Wayle | `scripts/soberano-hardware-menu-rs` |
| [`soberano-wallpaper-watcher-rs`](soberano-wallpaper-watcher-rs/README.md) | Auto-mute de live wallpaper via `.socket.sock`/`.socket2.sock` | `scripts/soberano-livewallpaper.sh` | `scripts/soberano-wallpaper-watcher-rs` |
| [`soberano-dashboard-rs`](soberano-dashboard-rs/README.md) | Dashboard adaptativo GTK4 que muda layout, estilo e emblema conforme o tema | Clique no emblema do dashboard na barra Wayle | `scripts/soberano-dashboard-rs` |
| [`soberano-cursors-gen-rs`](soberano-cursors-gen-rs/README.md) | Gerador nativo paralelo (`Cairo` + Deflate `.hlc`) dos 23 cursores | `soberano-theme-rs`, `autostart.lua` e `migrations/0005` | `scripts/soberano-cursors-gen-rs` |
| [`soberano-sysup-rs`](soberano-sysup-rs/README.md) | Central de atualização e compilação nativa opcional (`fast`, `aur`, `source`) | Clique em Updates / `soberano-sysup` | `scripts/soberano-sysup-rs` |
| [`soberano-theme-style`](soberano-theme-style/README.md) | Biblioteca interna compartilhada de geometria, texturas e tipografia dos 23 temas (zero deps) | Linkada estaticamente nas 6 ferramentas GTK4 | *(crate lib interno)* |

## Build

```bash
./tools/build.sh                                  # interativo: recompila todos
./tools/build.sh --only soberano-overview-rs      # um crate
./tools/build.sh --if-stale                       # só o que mudou (usado pelo updater)
./tools/build.sh --force --no-sudo                # força, sem pedir senha
```

O `build.sh` detecta a microarquitetura da CPU, seleciona automaticamente o linker mais rápido disponível (`mold` → `lld` → `ld`), exporta `RUSTFLAGS="-C target-cpu=native..."`, compila em `target/release/` (`lto=true`, `codegen-units=1`, `panic=abort`, `strip=true`) e copia o resultado para `scripts/<crate>` — que é o caminho que os binds e o `install.sh` usam.

## Artefato commitado x build local

- O binário versionado em `scripts/` é **portátil** (`x86-64-v2`, sem instruções AVX-512), para que qualquer cliente consiga abrir a ferramenta logo após o `git pull`.
- Quando a máquina compila localmente, o `build.sh` substitui esse arquivo por um binário nativo. O updater trata todos os catorze como `LOCAL_BINARIES`: não sobrescreve, e recompila se o `--version`/execução falhar.
- O overview é o único com launcher dedicado (`soberano-overview.sh`), porque precisa derrubar daemon obsoleto e, se o artefato não executar (SIGILL/loader), recompilar sozinho.

## Memória medida

Números de uma sessão real em 1920x1080, lidos de `/proc/<pid>/status` e `smaps`:

| Processo | Estado | Privado (anon) | PSS |
| :--- | :--- | ---: | ---: |
| `soberano-overview-rs` | overlay aberto | 38 MB | 79 MB |
| `soberano-overview-rs` | fechado além do timeout | — | — (encerra) |
| `wallpaper-picker-rs` | grid aberto | 74–79 MB | 158 MB |
| `soberano-soundd-rs` | daemon contínuo | 0,6 MB | 0,6 MB (2,6 MB RSS) |
| `wayle` (referência externa) | contínuo | 56 MB | 154 MB |

Duas decisões vêm daí. O overview encerra depois de `SOBERANO_OVERVIEW_IDLE` segundos fechado (padrão 120, `0` desliga), porque um daemon parado custava 79 MB; a partida fria medida é de ~330 ms. O picker carrega miniatura sob demanda — só os cards a meia tela da viewport mantêm textura, o resto solta — porque os 193 cards decodificados a 500x281 somavam ~108 MB privados de uma vez.

## Estrutura de um crate

```text
tools/<crate>/
├── Cargo.toml
├── README.md        # o que faz, como é disparado, como compilar
└── src/
    └── main.rs      # (o overview tem também capture.rs)
```

Os links em `~/.local/bin` e a lista de configs instaladas ficam em `install.sh`; a proteção contra sobrescrita fica em `scripts/soberano-update.sh`.
