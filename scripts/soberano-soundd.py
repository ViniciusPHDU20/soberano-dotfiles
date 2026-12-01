#!/usr/bin/env python3
# ==============================================================================
# Soberano Interactive Sound Daemon
#
# Hyprland 0.57 (Lua config) no longer writes the legacy socket2 event stream,
# and the Lua `hl.on("window.open")` handlers only bind on a fresh compositor
# start — not on `hyprctl reload`. So the daemon diffs Hyprland state instead.
#
# The state comes straight from the command socket (`.socket.sock`), not from
# `hyprctl`: one connect, one write, one read. No fork/exec every 150 ms, which
# is what keeps this at a fraction of a percent of a core on weak hardware.
# If the socket is missing (older build, different runtime dir), it falls back
# to spawning hyprctl, so the feature degrades instead of dying.
#
#   new window address   -> open
#   address gone         -> close
#   active workspace id  -> workspace
#   Notify on the bus    -> notify
#
# Every event goes through soberano-sound.sh, which resolves the active theme,
# debounces and stays quiet over a fullscreen window.
#
# Start: exec-once from autostart.lua. Single instance via flock.
# ==============================================================================
from __future__ import annotations

import fcntl
import glob
import json
import os
import signal
import socket
import subprocess
import sys
import threading
import time
from pathlib import Path

HOME = Path.home()
SCRIPT = HOME / "dotfiles" / "scripts" / "soberano-sound.sh"
RUNTIME = Path(os.environ.get("XDG_RUNTIME_DIR", "/tmp")) / "soberano-sound"
LOG = RUNTIME / "daemon.log"

INTERVAL = 0.10          # poll period
MIN_GAP = 0.060          # global floor between two spawns
HYPRCTL = "hyprctl"

_socket_path: Path | None = None


def log(msg: str) -> None:
    try:
        RUNTIME.mkdir(parents=True, exist_ok=True)
        if LOG.exists() and LOG.stat().st_size > 256_000:
            LOG.write_text("")
        with LOG.open("a") as fh:
            fh.write(f"{time.strftime('%H:%M:%S')} {msg}\n")
    except OSError:
        pass


def play(event: str) -> None:
    try:
        subprocess.Popen(
            [str(SCRIPT), event],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            start_new_session=True,
        )
        log(f"play {event}")
    except OSError as exc:
        log(f"spawn {event}: {exc}")


def find_socket() -> Path | None:
    """Locate the compositor command socket, cached after the first hit."""
    global _socket_path
    if _socket_path and _socket_path.exists():
        return _socket_path

    base = Path(os.environ.get("XDG_RUNTIME_DIR", f"/run/user/{os.getuid()}")) / "hypr"
    sig = os.environ.get("HYPRLAND_INSTANCE_SIGNATURE", "")
    candidates = []
    if sig:
        candidates.append(base / sig / ".socket.sock")
    candidates.extend(Path(p) for p in glob.glob(str(base / "*" / ".socket.sock")))
    candidates = [c for c in candidates if c.exists()]
    if not candidates:
        _socket_path = None
        return None
    _socket_path = max(candidates, key=lambda p: p.stat().st_mtime)
    return _socket_path


def query_socket(command: str) -> bytes:
    sock_path = find_socket()
    if sock_path is None:
        raise OSError("sem socket do compositor")
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as sock:
        sock.settimeout(0.5)
        sock.connect(str(sock_path))
        sock.sendall(b"j/" + command.encode())
        chunks = []
        while True:
            chunk = sock.recv(65536)
            if not chunk:
                break
            chunks.append(chunk)
    return b"".join(chunks)


def hypr(query: str):
    for read in (query_socket, None):
        try:
            raw = read(query) if read else subprocess.run(
                [HYPRCTL, "-j", query],
                capture_output=True,
                timeout=2.0,
            ).stdout
        except (OSError, subprocess.SubprocessError):
            continue
        if not raw or not raw.strip():
            continue
        try:
            return json.loads(raw)
        except json.JSONDecodeError:
            continue
    return None


def snapshot():
    clients = hypr("clients")
    if clients is None:
        return None, None
    ws = hypr("activeworkspace") or {}
    addresses = {c.get("address") for c in clients if isinstance(c, dict)}
    addresses.discard(None)
    return addresses, ws.get("id")


def watch_windows() -> None:
    while True:
        prev_addr, prev_ws = snapshot()
        if prev_addr is None:
            time.sleep(1.0)
            continue
        break

    log(f"baseline {len(prev_addr)} janelas, workspace {prev_ws}")

    last = 0.0
    while True:
        time.sleep(INTERVAL)
        addr, ws = snapshot()
        if addr is None:
            continue

        now = time.monotonic()
        events = []
        if addr - prev_addr:
            events.append("open")
        if prev_addr - addr:
            events.append("close")
        if ws != prev_ws and ws is not None:
            events.append("workspace")

        prev_addr, prev_ws = addr, ws

        for event in events:
            if now - last < MIN_GAP:
                break
            last = now
            play(event)


def watch_notifications() -> None:
    cmd = [
        "dbus-monitor",
        "--session",
        "interface='org.freedesktop.Notifications',member='Notify'",
    ]
    while True:
        try:
            proc = subprocess.Popen(
                cmd, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, bufsize=1
            )
        except OSError:
            log("dbus-monitor ausente: notificações sem som")
            return

        last = 0.0
        try:
            assert proc.stdout is not None
            for line in proc.stdout:
                if "member=Notify" not in line:
                    continue
                now = time.monotonic()
                if now - last < 0.25:
                    continue
                last = now
                play("notify")
        except (OSError, ValueError):
            pass
        finally:
            proc.terminate()
        time.sleep(2.0)


def main() -> int:
    RUNTIME.mkdir(parents=True, exist_ok=True)

    lock = (RUNTIME / "daemon.lock").open("w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        return 0  # já rodando

    if not SCRIPT.is_file():
        log(f"faltando {SCRIPT}")
        return 1

    def stop(*_):
        raise SystemExit(0)

    signal.signal(signal.SIGTERM, stop)
    signal.signal(signal.SIGINT, stop)

    log("start")
    log(f"socket {find_socket() or 'indisponível, usando hyprctl'}")
    threading.Thread(target=watch_notifications, daemon=True).start()
    watch_windows()
    return 0


if __name__ == "__main__":
    sys.exit(main())
