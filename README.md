# Soberano — Desktop Wayland em Rust

<p align="center">
  <img src="assets/screenshots/soberano-desktop.webp" alt="Desktop Soberano: Hyprland, barra Wayle e Matugen" width="100%">
</p>

Arquitetura enxuta, modular e de altíssimo desempenho para **Arch Linux** e **CachyOS**, construída do zero sobre **Hyprland (Lua Nativo)**, **Wayle Shell (`wayle-bin` em Rust/GTK4)**, **Matugen (Material Design 3)**, **Fuzzel** e **awww**. O overview de workspaces também é nativo: GTK4 + `wlr-layer-shell`, escrito em Rust neste repositório.

---

## Galeria Visual & Presets

O **Soberano** foi desenvolvido com um motor de temas responsivo integrado ao Material Design 3. Ao trocar o tema, todos os componentes do sistema (Barra Wayle, Dashboard, Hyprland, Kitty, Fuzzel, Btop, GTK, o cursor dual e o pack de sons de interação) se adaptam harmonicamente em milissegundos.

| Nordic Slate (Foco & Código) | Cyberpunk Glow (Neon Cyberpunk) |
| :---: | :---: |
| <img src="assets/screenshots/tema-nordic-slate.webp" width="100%"> | <img src="assets/screenshots/tema-cyberpunk-glow.webp" width="100%"> |

| Catppuccin Velvet (Pastel Suave) | Japanese Minimalist (Wabi-Sabi & Zen) |
| :---: | :---: |
| <img src="assets/screenshots/tema-catppuccin-velvet.webp" width="100%"> | <img src="assets/screenshots/tema-japanese-minimalist.webp" width="100%"> |

| Everforest Mist (Névoa Orgânica) | Crimson Eclipse (Eclipse Tático) |
| :---: | :---: |
| <img src="assets/screenshots/tema-everforest-mist.webp" width="100%"> | <img src="assets/screenshots/tema-crimson-eclipse.webp" width="100%"> |

| Aurora Soundstage (Espectro & Áudio) | Tokyo Sakura (Primavera Japonesa) |
| :---: | :---: |
| <img src="assets/screenshots/tema-aurora-soundstage.webp" width="100%"> | <img src="assets/screenshots/tema-tokyo-sakura.webp" width="100%"> |

| Glassmorphism Frost (Vidro Fosco) | ROG Cyber-HUD (Telemetria) |
| :---: | :---: |
| <img src="assets/screenshots/tema-glassmorphism-frost.webp" width="100%"> | <img src="assets/screenshots/tema-rog-cyber-hud.webp" width="100%"> |

| Swiss Editorial (Grade Tipográfica) | Retro Terminal (Mainframe CRT) |
| :---: | :---: |
| <img src="assets/screenshots/tema-swiss-editorial.webp" width="100%"> | <img src="assets/screenshots/tema-retro-terminal.webp" width="100%"> |

| Archipelago Float (Ilhas Flutuantes) | macOS Dock (Dock Inferior) |
| :---: | :---: |
| <img src="assets/screenshots/tema-archipelago-float.webp" width="100%"> | <img src="assets/screenshots/tema-macos-dock.webp" width="100%"> |

| Stealth Dark (Zero Distrações) | Blueprint Cyanotype (Prancha CAD) |
| :---: | :---: |
| <img src="assets/screenshots/tema-stealth-dark.webp" width="100%"> | <img src="assets/screenshots/tema-blueprint-cyanotype.webp" width="100%"> |

| Portal C-137 (Garagem &amp; Multiverso) | Baphomet Sigil (Altar Hermético) |
| :---: | :---: |
| <img src="assets/screenshots/tema-portal-c137.webp" width="100%"> | <img src="assets/screenshots/tema-baphomet-sigil.webp" width="100%"> |

| Chronos Astrolabe (Observatório Horológico) | Radar Sonar (Escopo PPI Abissal) |
| :---: | :---: |
| <img src="assets/screenshots/tema-chronos-astrolabe.webp" width="100%"> | <img src="assets/screenshots/tema-radar-sonar.webp" width="100%"> |

| Origami Paper (Trilho Dobrado &amp; φ) | Synthwave Tape (Deck Hi-Fi &amp; VU PipeWire) |
| :---: | :---: |
| <img src="assets/screenshots/tema-origami-paper.webp" width="100%"> | <img src="assets/screenshots/tema-synthwave-tape.webp" width="100%"> |

| Biolum Reef (Santuário Abissal) | Soberano Studio Adaptativo (`soberano-theme-rs`) |
| :---: | :---: |
| <img src="assets/screenshots/tema-biolum-reef.webp" width="100%"> | <img src="assets/screenshots/ferramenta-temas.webp" width="100%"> |

> [!TIP]
> **São 23 bundles nativos + Loja GitHub oficial (`ViniciusPHDU20/soberano-themes`) com temas multi-edge sob demanda verificados por SHA-256; todas as capturas são da sessão real, sem mockup.**
> Alterne com **`Super + Ctrl + B`** ou **`soberano-theme`** no terminal (estúdio GTK4 nativo `soberano-theme-rs`, abas **Temas · 23**, **Barras · 26** e **Loja · GitHub**). Cada bundle aplica o wallpaper, a geometria da barra do Wayle (26 presets + bordas customizadas), o dashboard e esquema do Matugen, os shaders GLSL 300 es adaptativos, o perfil de animação, o tema de cursor (`Hyprcursor` + `Xcursor`) e o pack de sons — de uma vez, sem Python residente.

### Som interativo por tema

Cada bundle traz um conjunto próprio de 10 sons sintetizados — não é o mesmo arquivo transposto, é outro instrumento. Um sino de templo, um square distorcido e um pad lento diferem pelas parciais harmônicas e pelo envelope, não só pelo pitch.

| Evento | Dispara em |
| :--- | :--- |
| `theme` | troca de bundle |
| `open` / `close` | janela aberta / fechada |
| `workspace` | troca de workspace |
| `notify` | notificação do Wayle |
| `error` | janela pedindo atenção |
| `volume` / `mute` | teclas de áudio |
| `shot` | screenshot |
| `lock` | lock de sessão |

O daemon nativo em Rust (`scripts/soberano-soundd-rs`) lê o estado direto do socket de comando do Hyprland a 10 Hz — **0,0% CPU em idle**, **0,6 MB privados (2,6 MB RSS)** — sem `hyprctl` por tick, sem Python residente e sem `fork/exec` de shell por evento. Eventos ambientes se calam sobre janela em fullscreen (jogo ou vídeo); ações explícitas (volume, mute, screenshot, lock) sempre respondem. A reprodução tenta `pw-play` → `paplay` → `ffplay`, então sobrevive a um `libsndfile` sem Opus. Ajustes: `SOBERANO_SOUND_VOLUME` (0–1, padrão `0.55`) e `SOBERANO_SOUND_DEBOUNCE` (ms, padrão `110`). O pack é regerado e normalizado (EBU R128 `loudnorm`) por `scripts/soberano-sounds-gen.sh`.

Controle: `Super + Alt + M` abre o menu, ou `soberano-sounds` no terminal — `volume <0-100>`, `on`, `off`, `toggle`, `test`, `reset`. As preferências ficam em `~/.config/soberano/sound.conf` (volume e `enabled`), sobrevivem a reboot e não dependem de variável de ambiente; `SOBERANO_SOUND_VOLUME` continua tendo precedência para testes pontuais.

No login, o bundle ativo toca a própria assinatura (`theme.opus`) uma vez, depois que o servidor de áudio responde — o mesmo som da troca de tema, sem asset novo. Quem não quer o chime desliga os sons no menu; volume e chave geral valem para ele igual aos demais eventos.

---

## Overview de Workspaces (Nativo)

<p align="center">
  <img src="assets/screenshots/soberano-overview.webp" alt="Overview de workspaces do Soberano, com miniaturas ao vivo" width="100%">
</p>

`Super + A` abre um grid de workspaces em GTK4 sobre `wlr-layer-shell`, escrito em Rust e mantido em `tools/soberano-overview-rs`. Cada tile é uma workspace; as janelas aparecem em miniatura **ao vivo**, capturadas por `ext-image-copy-capture` a cada ~700 ms — sem `grim` no caminho, sem servidor de captura intermediário e sem runtime web.

- **Arrastar e soltar**: segure a miniatura e solte em outro tile para mover a janela de workspace; soltar fora da grade devolve ao lugar de origem.
- **Teclado e mouse**: setas navegam, `Enter` foca, `Esc` fecha. Clique esquerdo troca de workspace, clique do meio fecha a janela.
- **Paleta viva**: as cores vêm do cache do Matugen e são relidas a cada abertura — trocar de tema vale na hora, sem reiniciar nada.
- **Custo real**: ~38 MB privados (79 MB de PSS com as bibliotecas GTK4 compartilhadas), 0% de CPU com o overlay fechado e ~2% com ele aberto. Fechado por mais de `SOBERANO_OVERVIEW_IDLE` segundos (padrão 120, `0` desliga), o daemon encerra e devolve tudo; o próximo `Super + A` parte frio em ~330 ms.
- **À prova de build antiga**: o launcher `soberano-overview.sh` derruba daemon obsoleto e recompila localmente se o artefato publicado não executar na CPU do cliente.

## Ferramentas Nativas

| Soberano Studio — Biolum Reef (23 bundles · 26 barras) | Soberano Studio — Origami Paper (geometria 0px) |
| :---: | :---: |
| <img src="assets/screenshots/ferramenta-temas.webp" width="100%"> | <img src="assets/screenshots/ferramenta-temas-origami.webp" width="100%"> |

| Seletor de wallpapers (201 itens) | HUD de atalhos (`soberano-keybinds-rs`) |
| :---: | :---: |
| <img src="assets/screenshots/ferramenta-wallpapers.webp" width="100%"> | <img src="assets/screenshots/ferramenta-atalhos.webp" width="100%"> |

As quatro telas acima são nativas em Rust + GTK4 (`gtk4-layer-shell`): `soberano-theme-rs` (estúdio de temas e barras que adapta sua própria geometria, emblema SVG e texturas aos 23 temas), `wallpaper-picker-rs` e `soberano-keybinds-rs` (acionado por `KeyBinds.sh`), todos lendo a paleta viva do Matugen ao abrir.

---

## Destaques da Arquitetura

- **Instalador TUI Inteligente (Inspirado no Gentoo)**: Interface via `dialog` com alto contraste, autodetecção de hardware e validação sem quebras visuais.
- **Auto-Detecção de Hardware & Microarquitetura**:
  - Detecção precisa de GPUs (NVIDIA Híbrido, AMD Radeon iGPU/dGPU, Intel Iris/Xe, ou Máquinas Virtuais).
  - Leitura do ISA real da CPU (ex: `znver5`, `znver4`, `alderlake`, `skylake`) e extensões vetoriais (`AVX-512`, `AVX2`, `FMA`, `AES`, `SHA`).
  - Calibragem automática de `CFLAGS="-march=native -O3 -pipe -fno-plt"` e `MAKEFLAGS="-j$CORES"` em `/etc/makepkg.conf.d/` para que pacotes do AUR compilem com máxima performance de hardware.
  - Reconhecimento de chassi para ativação de gestos de touchpad em notebooks (`workspace_swipe`).
- **Sincronização Contínua & Auto-Atualização Git**:
  - Serviço e timer systemd (`soberano-autoupdate.timer`) para verificar e atualizar os dotfiles em segundo plano sem quebrar configs locais.
  - Notificações de desktop nativas (`notify-send`) informando novas revisões aplicadas.
  - Comando direto `soberano-update` no terminal.
- **Wayle Desktop Shell (Rust)**:
  - 23 bundles visuais completos alternáveis instantaneamente via `Super + Ctrl + B` (`soberano-theme-rs`: Floating Pill, Cyber Blade, Dynamic Island, Blueprint Cyanotype, Portal C-137, Baphomet Sigil, Chronos Astrolabe, Radar Sonar, Origami Paper, Synthwave Tape, Biolum Reef, etc.).
  - 26 presets de geometria da barra executados pelo motor Rust `soberano-theme-rs` (via shim `WayleBarPresetSelect.sh`), do Floating Pill ao Cockpit Split Dual-Surface, Drafting Title-Block, Portal C-137 Capsules, Occult Sanctum Arch, Horology Meridian, Sonar Tactical, Origami Rail, Synthwave Deck e Biolum Reef; o preset 18 sobe a barra inferior nativa `soberano-cockpit-bar-rs`.
- **Overview Nativo de Workspaces**:
  - `Super + A` abre um grid GTK4 + layer-shell com miniaturas ao vivo (`ext-image-copy-capture`), arrasto de janelas entre workspaces e navegação por teclado — código próprio em `tools/soberano-overview-rs`.
- **Material You Engine (Matugen)**:
  - Extração harmônica de cores em tempo real via algoritmo Material Design 3 (`Super + Alt + B`).
  - Papéis de parede sem croma (P&B, monocromáticos) usam um fallback neutro; o azul padrão do Matugen não entra mais no lugar da cor do wallpaper.
- **Shaders GLSL Hyprland**:
  - Filtros visuais de pós-processamento aplicados em tempo real na GPU (`Super + Alt + S`).

---

## ⚡ Por que Rust? A Superioridade do Wayle e dos Utilitários Soberano

O **Soberano** abandonou deliberadamente soluções obsoletas baseadas em JavaScript, GJS e Electron (como Noctalia, AGS ou shells web interpretados). Em seu lugar, adotamos uma arquitetura nativa focada em **desempenho determinístico, latência zero e consumo irrisório de memória**.

### 1. Wayle Shell (`wayle` em Rust puro)

O Wayle é um projeto upstream — [`wayle-rs/wayle`](https://github.com/wayle-rs/wayle) — adotado aqui como shell do desktop; os utilitários da seção seguinte são deste repositório.
- **Zero Garbage Collector (GC)**: Camadas web e runtimes JS sofrem com pausas estocásticas do coletor de lixo do V8/Spidermonkey, causando micro-stutters em monitores de alta taxa de atualização (144Hz–360Hz). O Wayle compila em código de máquina direto, mantendo frame pacing estável a 144+ FPS.
- **Pegada de Memória Mínima**: Enquanto barras em Electron/GJS consomem entre **300 MB e 800 MB de RAM** apenas em repouso, o Wayle fica em **~56 MB privados (~154 MB de PSS** com as bibliotecas GTK4 compartilhadas), com notificações, OSD, CAVA, clima e áudio no mesmo processo.
- **Composição e IPC Direto**: Comunicação direta e assíncrona com os protocolos Wayland (`wlr-layer-shell`, `xdg-shell`), renderizador de áudio PipeWire e D-Bus sem intermediários lentos.

### 2. Utilitários Nativos Soberano (`tools/` em Rust + GTK4)
- **`soberano-overview-rs` (Super + A)**: Overview de workspaces em GTK4 + `wlr-layer-shell`, com miniaturas ao vivo via `ext-image-copy-capture`, arrasto de janelas entre workspaces e retorno automático ao lugar de origem quando o solto acontece fora da grade.
- **`wallpaper-picker-rs` (Super + W)**: Seletor de papéis de parede ultrarrápido com renderização assíncrona de miniaturas na GPU e extração instantânea via Matugen.
- **`display-picker-rs` (Super + M)**: Gerenciador gráfico de monitores, resoluções, taxas de atualização (Hz) e escala HiDPI. Utiliza `gtk4::WindowHandle` integrado à GPU do Hyprland, eliminando qualquer atraso de arrasto do cursor (movimentação 1:1 com latência zero).
- **`soberano-cockpit-bar-rs` (Preset 18)**: Barra inferior GTK4 `layer-shell` do bundle Cockpit Split Dual-Surface — relógio com calendário, notificações, volume e rede em ilhas. Sobe e desce junto com o preset 18 e herda a paleta do Matugen via `~/.config/gtk-4.0/gtk.css`, sem extração de cor própria.
- **`soberano-draft-ruler-rs` (Preset 19 — Blueprint Cyanotype)**: Régua vetorial em GTK4 `layer-shell` + Cairo no topo da tela (com pass-through de ponteiro e stream `--watch-geo`) que desenha escala calibrada em pixels e cotas CAD vivas para a janela em foco via `.socket.sock`/`.socket2.sock`.
- **`soberano-theme-rs` (Super + Ctrl + B — Motor de Temas & Soberano Studio)**: Motor nativo em Rust + GTK4 que substitui mais de 2.400 linhas de Bash/Python para aplicar os 23 temas, 26 presets de barra Wayle e shaders GLSL 300 es adaptativos; inclui o estúdio visual `Soberano Studio`, que muta cantos, bordas, texturas e emblema SVG conforme o tema ativo.
- **`soberano-theme-hud-rs` (Motor Cairo por Tema)**: Binário unificado `--hud <modo>` / `--watch <modo>` para os decks vetoriais, selo *Hanko* flutuante, linha TTY mainframe, cabeçalho editorial suíço, asas corona e os HUDs horológico, sonar, origami, VU PipeWire e bioluminescente.
- **`soberano-soundd-rs` (Daemon de Som)**: Daemon residente em Rust puro (`0,6 MB` privados / `2,6 MB` RSS) que monitora `.socket.sock` do Hyprland e notificações D-Bus em thread dedicada, com debounce e guarda de tela cheia em memória.
- **`soberano-keybinds-rs` (Super + K / H / ?)**: HUD interativo de atalhos em Rust + GTK4 + `gtk4-layer-shell`, substituindo a antiga camada PyQt6 + Chromium WebEngine com busca instantânea, abas por categoria e fechamento por `Esc` ou clique fora.
- **`soberano-hardware-menu-rs` (Popover CPU/RAM/Disco)**: Popover de telemetria em Rust + GTK4 que lê `/proc` e `statvfs` diretamente sem forks de subprocesso, com toggle via socket Unix e paleta do Matugen.
- **`soberano-wallpaper-watcher-rs` (Auto-Mute Live Wallpaper)**: Daemon enxuto em Rust que monitora o foco/fullscreen do Hyprland via `.socket.sock` e `.socket2.sock` sem polling de `hyprctl`.
- **`soberano-dashboard-rs` (Dashboard Adaptativo)**: Menu interno do dashboard em Rust + GTK4 que muda o emblema da barra, o arquétipo visual interno (Cyber HUD, Apple Control Center, Glass Crystal, Zen Editorial, Retro Mainframe, Drafting Sheet, Portal Lab C-137, Occult Sanctum, Horology, Sonar PPI, Origami Bauhaus, Mastering Deck e Biolum Sanctuary), sliders de volume/player e atalhos conforme o tema ativo.
- **`soberano-cursors-gen-rs` (Motor de Cursores por Tema)**: Compilador paralelo em Rust (`librsvg` + Cairo + ZIP Deflate `.hlc`) que gera e aplica em milissegundos os 23 pacotes duais (`Hyprcursor` vetorial + `Xcursor` multi-DPI) adaptados a cada bundle.
- **`soberano-sysup-rs` (Atualização & Compilação Nativa)**: Seletor gráfico (e `--cli`) que permite escolher em toda atualização entre modo rápido (`pacman`), recompilação AUR+Rust ou compilação máxima do código-fonte via `pkgctl`/`makepkg -march=native` (estilo Gentoo).
- **Compilação Otimizada no Cliente (`target-cpu=native` + `mold`/`lld` + Anti-OOM)**: Durante a instalação via `install.sh` (perfis **Completo** ou **`--minimal`**, modo binário ou **`--source`**), os pacotes e as ferramentas são calibrados para a arquitetura/CPU real do usuário (`x86_64`, Zen 1–5, Intel, VMs ou `aarch64`) com limite seguro de threads por RAM.
- **Organização Modular da Suíte Nativa**: Todo o código-fonte das 14 ferramentas em Rust (`soberano-theme-rs`, `display-picker-rs`, `wallpaper-picker-rs`, `soberano-cockpit-bar-rs`, `soberano-draft-ruler-rs`, `soberano-theme-hud-rs`, `soberano-overview-rs`, `soberano-soundd-rs`, `soberano-keybinds-rs`, `soberano-hardware-menu-rs`, `soberano-wallpaper-watcher-rs`, `soberano-dashboard-rs`, `soberano-cursors-gen-rs` e `soberano-sysup-rs`) é mantido unificado em `tools/`, com um `build.sh` único e um README por crate — o índice com build, disparo e política de artefato está em [`tools/README.md`](tools/README.md).
- **Benchmarks Locais Reprodutíveis**: Rode `./bench/run.sh` (ou `./bench/run.sh --markdown`) para medir em tempo real Privado/PSS/RSS via `smaps_rollup`, CPU%, latência IPC do socket do Hyprland e tamanho dos binários na própria máquina.

| Métrica | Tecnologias Obsoletas (Noctalia / AGS / Electron) | Arquitetura Soberano (Wayle + Rust Nativo) |
| :--- | :--- | :--- |
| **Linguagem & Runtime** | JavaScript / GJS / V8 Engine | **Rust (Código Nativo LLVM)** |
| **Uso de Memória RAM** | 350 MB – 850 MB | **~56 MB privados / ~154 MB de PSS** (redução de >55%) |
| **Latência de Entrada (Frame Drops)** | Alta (Pausas de GC e serialização JSON) | **Zero (Determinístico / Frame Pacing 144Hz+)** |
| **Arrasto de Janela & UI** | Atraso perceptível no ponteiro | **Hardware Accelerated via GPU (`WindowHandle`)** |
| **Otimização de Hardware** | Genérica (Bytecode interpretado) | **Nativa (`-C target-cpu=native`, AVX-512)** |
| **Estabilidade** | Crashes por runtime/node_modules | **Memory Safe, sem Null Pointers, Binários Estáticos** |

---

## Stack de Componentes

| Componente | Binário | Função Principal |
| :--- | :--- | :--- |
| **Compositor** | `Hyprland` (`hyprland.lua`) | Gerenciador de janelas Wayland configurado 100% em Lua nativo (`144Hz`, VRR, Direct Scanout) |
| **Desktop Shell** | `wayle` (`wayle-bin`) | Barra, Central de Notificações, OSD, CAVA, Áudio, Rede, Clima e Integração Nativa Matugen |
| **Overview** | `soberano-overview-rs` | Grid de workspaces com miniaturas ao vivo, arrasto entre workspaces e navegação por teclado (GTK4 + layer-shell) |
| **Motor de Cores** | `matugen` (`matugen-bin`) | Harmonização Material Design 3 sincronizando Wayle, Hyprland, Kitty, Fuzzel, Btop e GTK3/4 |
| **App Launcher** | `fuzzel` | Launcher Wayland ultraleve em C estilizado dinamicamente pelo Matugen |
| **Wallpaper Engine** | `awww` (`awww-daemon`) | Transições fluidas a 144 FPS controladas diretamente pelo Wayle (~2.7 MB RAM) |
| **Terminal & Monitor** | `kitty` + `btop` | Sincronizados em tempo real via templates Matugen |
| **Auto-Updater** | `soberano-update` | Sincronizador contínuo com repositório remoto via git e systemd timer |

---

## Como Instalar

### 1. Pré-Requisitos
O ecossistema foi desenvolvido nativamente para **Arch Linux**, **CachyOS** ou distribuições baseadas em Arch (EndeavourOS, Manjaro). Certifique-se de ter o `git` e a base de compilação instalados:

```bash
sudo pacman -S --needed git base-devel
```

### 2. Clonar o Repositório

```bash
git clone https://github.com/ViniciusPHDU20/soberano-dotfiles.git ~/dotfiles
cd ~/dotfiles
```

### 3. Modo de Simulação / Teste (Dry-Run Seguro)
Permite visualizar a interface TUI do instalador, inspecionar o diagnóstico automático de hardware da sua máquina (CPU SIMD, modelo da GPU e chassi) sem alterar nenhum pacote ou arquivo do sistema:

```bash
./install.sh --test
```

### 4. Instalação Definitiva
Executa a instalação completa com aceleração gráfica correta (NVIDIA, AMD Radeon, Intel ou VM), otimizações de compilação nativas (`target-cpu=native`), vínculo de dotfiles em `~/.config` e sanitização multi-usuário:

```bash
chmod +x install.sh
./install.sh
```

---

## Atualizações Automáticas (Clientes)

O instalador configura opcionalmente o **Soberano Auto-Updater**, mantendo a máquina do cliente sempre sincronizada com as novidades do repositório:

- **Automático via Systemd**: o timer `soberano-autoupdate.timer` executa a sincronização periódica silenciosamente. Quando você envia um commit no GitHub, a máquina do cliente baixa as novidades, recarrega o Hyprland ao vivo e envia uma notificação visual.
- **Manual via Terminal**: a qualquer momento, o usuário pode rodar:
  ```bash
  soberano-update
  ```

### Garantias de atualização

- **Migrações versionadas** (`migrations/NNNN-*.sh`): rodam uma única vez por máquina, em ordem, mesmo quando não há commit novo. O marcador só é gravado após sucesso; falha interrompe a fila e volta a ser tentada na execução seguinte. O executor é `soberano-migrate` (`--list`, `--dry-run`, `--retry ID`).
- **Edições do cliente**: antes de qualquer stash/checkout, o updater grava cópia e patch em `~/.local/state/soberano/backups/<data>/`. Todos os overrides ignorados pelo Git (`user_*.lua` — binds, variables, rules, autostart) entram sempre nessa cópia. Se o `stash pop` conflitar, o aviso aponta o backup.
- **Gate do Hyprland**: depois do reload, `hyprctl configerrors` é conferido. Configuração recusada gera notificação crítica com o commit anterior, o backup e o comando de rollback.
- **Updater novo no mesmo ciclo**: se o próprio `soberano-update.sh` chegar no pull, ele re-executa o arquivo novo (`--resume`) e conclui a atualização com a lógica recém-baixada, sem esperar o próximo timer.

---

## Atalhos de Teclado Principais

| Atalho | Ação |
| :--- | :--- |
| `Super + Enter` | Abrir Terminal Kitty |
| `Super + Q` | Fechar Janela Focada |
| `Super + Shift + Q` | Forçar Finalização do Processo Ativo (`KillActiveProcess`) |
| `Super + D` | Lançador de Aplicativos (Fuzzel) |
| `Super + Espaço` | Alternar Janela Flutuante / Tiling |
| `Super + Shift + S` / `Print` | **Captura de Região com Swappy** *(Otimizado para teclados 60% e edição com setas/blur)* |
| `Super + Print` | Captura de Tela Inteira com Swappy |
| `Super + Shift + Print` | Cópia Instantânea de Área para o Clipboard (Sem editor) |
| `Super + A` | Overview de Workspaces (miniaturas ao vivo, arrasto entre workspaces) |
| `Super + Tab` | Próximo Workspace Ocupado (com apps abertos) |
| `Alt + Tab` | Ciclar entre todas as Janelas Abertas |
| `Super + W` | Galeria de Wallpapers GTK4 (Cinema Studio / Wallpaper Animator IA) |
| `Super + Shift + W` | Seletor de Wallpapers Animados (Steam Wallpaper Engine + Matugen) |
| `Super + Alt + W` | Wallpaper Aleatório com Transição + Matugen |
| `Super + Ctrl + B` | Soberano Studio (`soberano-theme-rs` — 23 bundles completos e 26 barras Wayle) |
| `Super + Alt + M` | Controle dos Sons do Sistema (volume, mudo, desligar, testar) |
| `Super + Alt + B` | Seletor de Esquemas de Cores Material You |
| `Super + Alt + S` | Alternar Shaders GLSL de Tela (Cyberpunk, CRT, etc.) |
| `Super + Alt + A` | Seletor de Perfis de Animação do Hyprland |
| `Super + V` | Histórico da Área de Transferência (`cliphist` + `fuzzel`) |
| `Super + G` / `Super + F1` | GameMode Competitivo (Clocks GPU Travados + CPU Performance + Zero Overhead) |
| `Super + Shift + P` / `Super + F2` | Menu de Perfis de Energia (Eco Silencioso, Balanceado, Computação, Game) |
| `Super + Shift + E` | Alternar Modo Eco Rápido (Menor Clock & TDP) |
| `Super + M` | Gerenciador de Monitores, Resolução & Taxa Hz (Nativo em Rust) |
| `Super + H` / `Super + K` / `Super + ?` | HUD Visual de Atalhos do Sistema (Soberano) |
| `Super + S` | Alternar Scratchpad Especial (Workspace Oculto) |
| `Super + Ctrl + S` | Mover Janela para o Scratchpad Especial |
| `Super + C` | Abrir Calculadora |
| `Super + E` | Abrir Gerenciador de Arquivos |
| `Super + B` | Abrir Navegador Web |
| `Super + L` | Bloquear Sessão |

### Como Personalizar os Atalhos

- **`config/hypr/config/binds.lua`**: arquivo principal das teclas de atalho (`hl.bind(...)`) e da tecla modificadora `mainMod` (`"SUPER"`). Basta editar e salvar (ou rodar `hyprctl reload` caso o reload automático não dispare):
  ```lua
  hl.bind(mainMod .. " + Q", hl.dsp.window.close())
  hl.bind(mainMod .. " + SHIFT + S", hl.dsp.exec_cmd(scriptsDir .. "/ScreenShot.sh --swappy"))
  ```
- **Overrides à prova de atualização (`config/hypr/config/user_binds.lua`, `user_variables.lua`, `user_rules.lua`)**: arquivos opcionais ignorados pelo Git e carregados pelo `hyprland.lua` após os padrões. Ideal para clientes personalizarem atalhos ou apps sem risco de conflito no `soberano-update`.
- **`config/hypr/config/variables.lua`**: define os programas padrão abertos pelos atalhos (`TERMINAL`, `FILE_MANAGER`, `BROWSER`, `EDITOR`, `CALCULATOR`, `LAUNCHER`) e `NUM_WPM`.
- **`config/hypr/config/inputs.lua`**: layout do teclado (`kb_layout`), perfil de mouse (`accel_profile`) e gestos de touchpad (`hl.gesture`).
- **`tools/soberano-keybinds-rs`**: o HUD visual (`Super + H` / `Super + K`) é um binário nativo em Rust + GTK4 (`gtk4-layer-shell`); ao alterar combinações em `binds.lua`, atualize também o catálogo em `tools/soberano-keybinds-rs/src/main.rs` (e a tabela acima).

---

## Perfis de Energia (CPU + GPU)

O motor `scripts/soberano-power-profile.sh` resolve o perfil pelo hardware real, não por uma lista fixa de modelos.

```bash
soberano-power-profile.sh --menu          # fuzzel (Super + F2 / Super + Shift + P)
soberano-power-profile.sh --eco           # piso de clock por núcleo + GPU fria
soberano-power-profile.sh --balanced      # clocks dinâmicos + GPU auto
soberano-power-profile.sh --compute       # teto por núcleo + GPU desbloqueada
soberano-power-profile.sh --toggle-eco    # Super + Shift + E
soberano-power-profile.sh --status
soberano-power-profile.sh --probe         # dump do hardware (driver, EPP, PL da GPU)
soberano-power-profile.sh --dry-run       # imprime cada escrita em sysfs, sem tocar em nada
```

**Política de governor por driver** — o nome `powersave` não significa a mesma coisa em todo lugar:

| Driver | eco | balanced | compute |
|---|---|---|---|
| `amd-pstate-epp` / `intel_pstate` | `powersave` + EPP `power` | `powersave` + EPP `balance_performance` | `performance` + EPP `performance` |
| `acpi-cpufreq` / `intel_cpufreq` | `powersave` (piso estático) | `schedutil` → `ondemand` → `conservative` | `performance` → `conservative` |

Em `acpi-cpufreq` o governor `powersave` é *frequência mínima fixa* — usá-lo em "balanced" travaria a máquina no clock mais baixo. O motor escolhe `schedutil` nesses casos.

**Tetos por núcleo** — cada núcleo recebe o seu próprio `cpuinfo_max_freq`, nunca o do `cpu0`. Em CPUs híbridas (Intel P+E), escrever o teto do P-core nos E-cores falha com `EINVAL` e deixaria os E-cores presos no clamp anterior até o reboot. O estado original é gravado em `$XDG_RUNTIME_DIR/soberano-power/cpu-limits/` e restaurado núcleo a núcleo.

O GameMode usa a mesma camada (`scripts/soberano-hw-lib.sh`) e, ao desligar, devolve o perfil que estava ativo embaixo dele — eco continua eco.

---

## Estrutura do Projeto

```text
soberano-dotfiles/
├── assets/
│   └── screenshots/        # Capturas reais do desktop, do overview e das ferramentas
├── bench/
│   └── run.sh              # Benchmark local reprodutível (PSS/RSS/Privado + latência IPC)
├── config/
│   ├── hypr/               # Configuração modular em Lua nativo (hyprland.lua)
│   ├── wayle/              # Configuração do Wayle Shell (schema 0.7.0) + ícones custom (Beastie)
│   ├── matugen/            # Templates Material Design 3
│   ├── fuzzel/             # Launcher Wayland ultraleve
│   ├── kitty/              # Terminal acelerado por GPU
│   ├── btop/               # Monitor de recursos com tema dinâmico
│   ├── systemd/user/       # Units do timer de auto-atualização contínua
│   ├── fastfetch/
│   └── fish/
├── scripts/
│   ├── soberano-update.sh        # Motor de sincronização contínua Git
│   ├── soberano-migrate.sh       # Executor das migrações versionadas (--list, --dry-run, --retry)
│   ├── soberano-overview.sh      # Launcher do overview nativo (auto-recupera o binário)
│   ├── soberano-cleanup-quickshell.sh # Remoção assistida do pacote Quickshell
│   ├── soberano-livewallpaper.sh # Motor de Live Wallpapers (Steam Wallpaper Engine + Matugen)
│   ├── soberano-hw-lib.sh        # Camada de hardware compartilhada (governor, EPP, tetos por núcleo, GPU)
│   ├── soberano-power-profile.sh # Perfis de energia eco / balanced / compute / game
│   ├── soberano-sounds-gen.sh    # Gerador do pack de 230 sons (DSP + loudnorm + Opus 32 kbps mono)
│   ├── soberano-sound.sh         # Reprodutor de um evento do tema ativo (debounce + guarda fullscreen)
│   ├── soberano-soundd-rs        # Daemon nativo em Rust (socket .socket.sock + D-Bus)
│   ├── soberano-boot-sound.sh    # Chime de login do tema ativo (espera o PipeWire responder)
│   ├── soberano-sound-ctl.sh     # volume / on / off / teste (comando soberano-sounds)
│   ├── soberano-sound-menu.sh    # Menu Fuzzel do controle de sons
│   ├── WallpaperSelect.sh        # Seletor de Wallpaper Estático + Matugen
│   ├── MatugenSchemeSelect.sh    # Seletor de Esquemas de Cores
│   ├── soberano-theme-rs         # Motor nativo de 23 temas, 26 presets Wayle + Soberano Studio GTK4
│   ├── WayleBarPresetSelect.sh   # Shim compatível → soberano-theme-rs (26 presets de barra)
│   ├── HyprAnimationsSelector.sh # Perfis de física e animações
│   ├── GameMode.sh               # Modo de baixa latência para jogos
│   └── KeyBinds.sh               # HUD de atalhos interativo
├── tools/                  # 14 crates Rust, um README por crate + índice em tools/README.md
├── migrations/             # Migrações versionadas, idempotentes, com estado por máquina (0001–0006)
├── sounds/
│   └── themes/             # 23 packs × 10 eventos (.opus 48 kHz mono, loudnorm)
├── wallpapers/             # Biblioteca curada de papéis de parede dinâmicos (.webp)
└── install.sh              # Instalador TUI Gentoo-Style com autoprobing
```

---

## Licença

O código deste repositório está sob a **MIT** — use, modifique e redistribua, inclusive comercialmente, mantendo o aviso de copyright. O texto completo está em [`LICENSE`](LICENSE).

As imagens em `wallpapers/` são de terceiros e não fazem parte da licença: continuam pertencendo a quem as criou.

---

<p align="center">
  <b>Soberano</b> • Desktop Wayland em Rust para Arch Linux & CachyOS
</p>
