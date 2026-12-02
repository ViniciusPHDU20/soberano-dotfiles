# Soberano Sound Daemon (`soberano-soundd-rs`)

Daemon nativo em Rust para sons interativos do Soberano (substitui `soberano-soundd.py`).

- **Consumo típico**: ~2,7 MB RSS, ~0,0% CPU em idle (contra ~12,7 MB no Python)
- **IPC direto**: consulta `.socket.sock` do Hyprland a 10 Hz sem `fork/exec` de `hyprctl` por tick
- **Notificações**: monitora `org.freedesktop.Notifications.Notify` no D-Bus em thread dedicada
- **Fullscreen guard**: silencia eventos ambientes (`open`, `close`, `workspace`, `notify`) sobre jogos/vídeos em tela cheia
- **Compatibilidade**: mesmo `daemon.lock` (`flock`) e `~/.config/soberano/sound.conf` usados pelo `soberano-sound-ctl.sh`

## Build

```bash
./tools/build.sh --only soberano-soundd-rs --clean
```
