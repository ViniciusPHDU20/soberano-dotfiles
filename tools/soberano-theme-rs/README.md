# soberano-theme-rs

Motor nativo em Rust (zero Python residente) responsável por aplicar os **23 bundles de temas oficiais**, os **26 presets de barra Wayle**, os **shaders GLSL 300 es adaptativos**, pacotes **externos declarativos (`theme.toml`)** e a **Loja GitHub** com verificação obrigatória de SHA-256 — além do estúdio visual GTK4 **Soberano Studio** (3 abas: `Temas`, `Barras`, `Loja · GitHub`), que adapta sua própria geometria, texturas e emblema ao tema ativo.

## Comandos CLI

```bash
soberano-theme-rs                        # Abre o Soberano Studio (aba Temas)
soberano-theme-rs <1..23 | nome>         # Aplica um dos 23 temas oficiais
soberano-theme-rs ext:<slug>             # Aplica tema externo instalado da Loja
soberano-theme-rs preset [1..26 | nome]  # Abre aba Barras ou aplica preset Wayle
soberano-theme-rs store                  # Abre o Soberano Studio na aba Loja · GitHub
soberano-theme-rs store list             # Lista temas do catálogo remoto
soberano-theme-rs store install <slug> [--apply]  # Baixa, valida SHA-256 e instala
soberano-theme-rs store remove <slug>    # Remove tema instalado (~/.local/share/soberano/themes/<slug>)
soberano-theme-rs shader <nome|refresh|off>       # Aplica/atualiza shader GLSL adaptativo
```

## Pacotes de Tema da Loja (`theme.toml` — Schema v1)

Temas externos vivem em `~/.local/share/soberano/themes/<slug>/` (sem recompilar Rust).
O cliente valida antes de extrair:

- **URL HTTPS obrigatória** (`http://127.0.0.1` permitido apenas com `SOBERANO_STORE_URL` explícito para QA local);
- **SHA-256 exato** verificado via `sha256sum` antes de abrir o `.tar.zst` (limite 50 MB);
- **Listagem `tar --zstd -tvf` saneada** (bloqueia caminhos absolutos, `..` e symlinks/hardlinks);
- **Invariantes Soberano**: `bar.scss` sem cores `#hex` fixas (100% Matugen), `shader.glsl` com `#version 300 es` e `wayle_layout` sem `"systray"` dentro de `modules = [...]` (regra Wayle 0.7.1);
- **Seção `[ui]` tipada**: sobrescreve geometria/bordas/tipografia em todas as janelas GTK4 via `soberano-theme-style` sem permitir injeção arbitrária de CSS.

Para empacotar um tema e gerar/atualizar o `registry.json`:

```bash
tools/pack-theme.sh ./caminho/do-tema ./dist https://raw.githubusercontent.com/ViniciusPHDU20/soberano-themes/main
```

## Build e Testes

```bash
cargo test --manifest-path tools/soberano-theme-rs/Cargo.toml
bash tools/build.sh --portable --no-sudo --only soberano-theme-rs
```
