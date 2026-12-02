# soberano-sysup-rs

Native Rust + GTK4 + `gtk4-layer-shell` system update & compilation selector for Soberano Linux (`soberano-sysup-run.sh`).

## Features
- Detects pending official updates (`checkupdates`/`pacman`), AUR updates (`yay`/`paru`), and dotfiles git updates asynchronously
- Displays detected CPU microarchitecture, host arch, RAM, and anti-OOM parallel job count
- Lets the user choose per update between:
  - **Rápido (Binários + Dotfiles)**: `pacman -Syu` + AUR + dotfiles sync
  - **Híbrido Nativo (AUR + Rust)**: rebuilds AUR packages & all 10 local Rust tools natively
  - **Compilação Máxima (Source Gentoo-Style)**: clones official PKGBUILDs (`pkgctl`/GitLab) and builds updates locally via `makepkg -march=native` with safe fallback
- Supports `--cli` fallback for headless TTY usage and `--help` / `--version`
