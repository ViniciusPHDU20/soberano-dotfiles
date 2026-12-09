#!/usr/bin/env bash
# ==============================================================================
# Soberano Reproducible Local Benchmark Suite
# Measures live RSS / PSS / Private RAM, CPU%, binary sizes, and Hyprland IPC
# socket latency on the current machine.
#
# Usage:
#   ./bench/run.sh [--markdown]
# ==============================================================================
set -euo pipefail

SCRIPT_PATH="$(readlink -f "${BASH_SOURCE[0]}")"
SCRIPT_DIR="$(cd "$(dirname "$SCRIPT_PATH")" && pwd)"
DOTFILES_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
MARKDOWN=false
[[ "${1:-}" == "--markdown" ]] && MARKDOWN=true

CPU_MODEL=$(grep -m1 "model name" /proc/cpuinfo | cut -d: -f2 | xargs 2>/dev/null || echo "Unknown CPU")
KERNEL=$(uname -r)
DATE_STR=$(date "+%Y-%m-%d %H:%M")

# Read PSS / RSS / Private_Dirty from /proc/<pid>/smaps_rollup (in MB)
proc_mem() {
    local pid="$1"
    if [ -r "/proc/$pid/smaps_rollup" ]; then
        awk '
            /^Rss:/           { rss = $2 }
            /^Pss:/           { pss = $2 }
            /^Private_Clean:/ { pc  = $2 }
            /^Private_Dirty:/ { pd  = $2 }
            END {
                printf "%.1f MB | %.1f MB | %.1f MB", (pc+pd)/1024, pss/1024, rss/1024
            }
        ' "/proc/$pid/smaps_rollup"
    else
        local rss_kb
        rss_kb=$(ps -o rss= -p "$pid" 2>/dev/null | xargs || echo 0)
        awk -v r="$rss_kb" 'BEGIN { printf "- | - | %.1f MB", r/1024 }'
    fi
}

# Measure Hyprland command socket round-trip latency (20 iterations, median ms)
measure_ipc() {
    python3 - <<'PY'
import os, glob, socket, time, statistics
base = os.path.join(os.environ.get("XDG_RUNTIME_DIR", f"/run/user/{os.getuid()}"), "hypr")
socks = glob.glob(os.path.join(base, "*", ".socket.sock"))
if not socks:
    print("N/A (sem sessão Hyprland)")
    raise SystemExit(0)
sock_path = max(socks, key=os.path.getmtime)
samples = []
for _ in range(20):
    t0 = time.perf_counter()
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(0.5)
        s.connect(sock_path)
        s.sendall(b"j/activeworkspace")
        while s.recv(65536):
            pass
    samples.append((time.perf_counter() - t0) * 1000.0)
print(f"mediana {statistics.median(samples):.2f} ms (min {min(samples):.2f} ms, max {max(samples):.2f} ms)")
PY
}

COMPONENTS=(
    "Hyprland:Hyprland"
    "wayle:wayle"
    "awww-daemon:awww-daemon"
    "soberano-soundd-rs:soberano-soundd"
    "soberano-cockpit-bar-rs:soberano-cockpit"
    "soberano-draft-ruler-rs:soberano-draft-"
    "soberano-theme-hud-rs:soberano-theme-"
    "soberano-overview-rs:soberano-overvi"
    "soberano-keybinds-rs:soberano-keybin"
    "soberano-hardware-menu-rs:soberano-hardwa"
    "soberano-wallpaper-watcher-rs:soberano-wallpa"
    "soberano-dashboard-rs:soberano-dashbo"
    "soberano-sysup-rs:soberano-sysup-"
)

BINARIES=(
    "display-picker-rs"
    "wallpaper-picker-rs"
    "soberano-overview-rs"
    "soberano-cockpit-bar-rs"
    "soberano-draft-ruler-rs"
    "soberano-theme-hud-rs"
    "soberano-theme-rs"
    "soberano-cursors-gen-rs"
    "soberano-soundd-rs"
    "soberano-keybinds-rs"
    "soberano-hardware-menu-rs"
    "soberano-wallpaper-watcher-rs"
    "soberano-dashboard-rs"
    "soberano-sysup-rs"
)

IPC_RESULT=$(measure_ipc)

if [ "$MARKDOWN" = true ]; then
    echo "### Benchmark Soberano ($DATE_STR)"
    echo ""
    echo "- **CPU:** $CPU_MODEL"
    echo "- **Kernel:** $KERNEL"
    echo "- **Hyprland IPC (\`.socket.sock\`):** $IPC_RESULT"
    echo ""
    echo "| Componente | Privado | PSS | RSS | CPU |"
    echo "| :--- | ---: | ---: | ---: | ---: |"
    for item in "${COMPONENTS[@]}"; do
        label="${item%%:*}"
        pat="${item#*:}"
        pid=$(pgrep -x "$pat" 2>/dev/null | head -1 || true)
        if [ -n "$pid" ]; then
            mem=$(proc_mem "$pid")
            cpu=$(ps -o %cpu= -p "$pid" 2>/dev/null | xargs || echo "0.0")
            echo "| \`$label\` | ${mem} | ${cpu}% |"
        else
            echo "| \`$label\` | *(inativo)* | - | - | - |"
        fi
    done
    echo ""
    echo "| Binário nativo (Rust) | Tamanho |"
    echo "| :--- | ---: |"
    for b in "${BINARIES[@]}"; do
        p="$DOTFILES_DIR/scripts/$b"
        if [ -x "$p" ]; then
            sz=$(du -h "$p" | cut -f1)
            echo "| \`$b\` | $sz |"
        fi
    done
else
    printf "\n=== Soberano Benchmark (%s) ===\n" "$DATE_STR"
    printf "CPU:    %s\n" "$CPU_MODEL"
    printf "Kernel: %s\n" "$KERNEL"
    printf "IPC:    %s\n\n" "$IPC_RESULT"

    printf "%-25s %-12s %-12s %-12s %-6s\n" "COMPONENTE" "PRIVADO" "PSS" "RSS" "CPU"
    printf "%-25s %-12s %-12s %-12s %-6s\n" "-------------------------" "------------" "------------" "------------" "------"
    for item in "${COMPONENTS[@]}"; do
        label="${item%%:*}"
        pat="${item#*:}"
        pid=$(pgrep -x "$pat" 2>/dev/null | head -1 || true)
        if [ -n "$pid" ]; then
            IFS='|' read -r priv pss rss <<<"$(proc_mem "$pid")"
            cpu=$(ps -o %cpu= -p "$pid" 2>/dev/null | xargs || echo "0.0")
            printf "%-25s %-12s %-12s %-12s %s%%\n" "$label" "${priv// /}" "${pss// /}" "${rss// /}" "$cpu"
        else
            printf "%-25s %-12s %-12s %-12s %s\n" "$label" "(inativo)" "-" "-" "-"
        fi
    done

    printf "\n%-25s %s\n" "BINÁRIO RUST" "TAMANHO"
    printf "%-25s %s\n" "-------------------------" "-------"
    for b in "${BINARIES[@]}"; do
        p="$DOTFILES_DIR/scripts/$b"
        if [ -x "$p" ]; then
            printf "%-25s %s\n" "$b" "$(du -h "$p" | cut -f1)"
        fi
    done
    printf "\nDica: rode './bench/run.sh --markdown' para gerar a tabela pronta para o README.\n\n"
fi
