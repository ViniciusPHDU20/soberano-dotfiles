# soberano-wallpaper-watcher-rs

Native Rust daemon that monitors Hyprland workspace/window focus and fullscreen state via IPC sockets to dynamically mute/unmute live wallpapers (`soberano-livewallpaper.sh --runtime-mute <0|1>`), replacing `soberano-wallpaper-watcher.py` with zero Python runtime or `hyprctl` subprocess forks.
