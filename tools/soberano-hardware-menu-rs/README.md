# soberano-hardware-menu-rs

Native Rust + GTK4 + `gtk4-layer-shell` hardware telemetry popover for Soberano Linux, replacing `soberano-hardware-menu.py`.

## Features
- Unix socket singleton toggle via `$XDG_RUNTIME_DIR/soberano_hw_menu.sock`
- Zero subprocess telemetry directly from Linux `/proc` and `/sys`:
  - CPU usage (%), frequency (GHz), and `hwmon` temperature (°C)
  - RAM usage (`GiB` and %) from `/proc/meminfo`
  - Root disk `/` usage (`GiB` and %) via `statvfs`
  - Top 2 CPU processes via `/proc/[pid]/stat` delta
- Dynamic Matugen palette (`~/.config/gtk-4.0/colors.css` + `colors_dynamic.lua` fallback)
- Quick actions: `Telas & Hz` (`display-picker-rs`) and `Atualizar` (`soberano-update.sh` in `kitty`)
