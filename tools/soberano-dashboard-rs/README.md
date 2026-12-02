# soberano-dashboard-rs

Native Rust + GTK4 + `gtk4-layer-shell` adaptive Dashboard menu for Soberano Linux (`left-click` on the Wayle dashboard module).

## Features
- Adapts internal layout, border geometry, transparency, typography, emblem icon and badge header to the active Soberano theme (`1..15`)
- Automatically anchors below, above, or beside the active Wayle bar preset (`top`, `bottom`, `left`, `dock`, `notch`, `cockpit`)
- Direct quick-launchers (Themes, Wallpapers, Keybinds, Monitors, Shaders, Power Profile, Game Mode, UI Sounds)
- Live PipeWire volume slider (`wpctl`), MPRIS media controls (`playerctl`), `/proc` telemetry, and session power bar (`Lock`, `Logout`, `Reboot`, `Poweroff`)
- Toggle singleton via `$XDG_RUNTIME_DIR/soberano_dashboard.sock` (`0 MB` idle when closed)
