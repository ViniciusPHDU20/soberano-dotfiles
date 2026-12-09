#!/usr/bin/env bash
# ==============================================================================
# Soberano Dotfiles — Automated Clean-VM End-to-End QA Harness
# Verifies static invariants, clean Arch KVM installation, all 23 themes inside
# a live Hyprland compositor (0 tray apps, strict Mesa GLSL ES), and live
# wallpaper-driven Matugen color adaptation before tagging a release.
#
# Usage:
#   tools/qa-vm.sh [--repo PATH] [--base-qcow PATH] [--port 2224] [--static-only] [--screenshots DIR]
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
BASE_QCOW="${HOME}/VMs/soberano-test/base-arch.qcow2"
SSH_PORT="2224"
STATIC_ONLY=false
KEEP_VM=false
SHOTS_DIR=""

while [ $# -gt 0 ]; do
    case "$1" in
        --repo)        REPO_DIR="$(readlink -f "$2")"; shift 2 ;;
        --base-qcow)   BASE_QCOW="$2"; shift 2 ;;
        --port)        SSH_PORT="$2"; shift 2 ;;
        --static-only) STATIC_ONLY=true; shift ;;
        --keep-vm)     KEEP_VM=true; shift ;;
        --screenshots) SHOTS_DIR="$2"; shift 2 ;;
        -h|--help)
            sed -n '2,11p' "$0"
            exit 0
            ;;
        *) echo "Opção desconhecida: $1" >&2; exit 2 ;;
    esac
done

C_G=$'\033[1;32m'; C_R=$'\033[1;31m'; C_Y=$'\033[1;33m'; C_C=$'\033[1;36m'; C_0=$'\033[0m'
PASS_CNT=0
FAIL_CNT=0

pass() { PASS_CNT=$((PASS_CNT + 1)); printf "${C_G}✓ PASS${C_0} %s\n" "$1"; }
fail() { FAIL_CNT=$((FAIL_CNT + 1)); printf "${C_R}✗ FAIL${C_0} %s\n" "$1" >&2; }
step() { printf "\n${C_C}=== %s ===${C_0}\n" "$1"; }

# ------------------------------------------------------------------------------
# PHASE 1: Local Static & Portability Gates
# ------------------------------------------------------------------------------
step "Fase 1/3 — Validação Estática, Shaders GLSL 300 es, SCSS Matugen e Portabilidade"

# 1.1 Shell syntax
sh_bad=0
while IFS= read -r -d '' f; do
    if ! bash -n "$f" 2>/dev/null; then
        fail "bash -n falhou em $f"
        sh_bad=1
    fi
done < <(find "$REPO_DIR" -maxdepth 4 -type f -name '*.sh' -not -path '*/.git/*' -not -path '*/target/*' -print0)
[ "$sh_bad" -eq 0 ] && pass "Sintaxe bash válida em install.sh e todos os *.sh"

# 1.2 Lua syntax
if command -v luac >/dev/null 2>&1; then
    lua_bad=0
    while IFS= read -r -d '' f; do
        if ! luac -p "$f" 2>/dev/null; then
            fail "luac -p falhou em $f"
            lua_bad=1
        fi
    done < <(find "$REPO_DIR/config/hypr" -type f -name '*.lua' -print0)
    [ "$lua_bad" -eq 0 ] && pass "Sintaxe Lua válida em config/hypr/**/*.lua"
else
    printf "${C_Y}! SKIP${C_0} luac ausente no host\n"
fi

# 1.3 GLSL ES 300 strict check across all fragment shaders
frag_bad=0
for f in "$REPO_DIR"/config/hypr/shaders/*.frag; do
    if ! head -n 1 "$f" | grep -qx '#version 300 es'; then
        fail "Shader sem #version 300 es: $(basename "$f")"
        frag_bad=1
    fi
    if grep -qE '\b(texture2D|gl_FragColor|varying)\b' "$f"; then
        fail "Shader contém sintaxe GLSL ES 100 legada: $(basename "$f")"
        frag_bad=1
    fi
done
[ "$frag_bad" -eq 0 ] && pass "Todos os $(ls -1 "$REPO_DIR"/config/hypr/shaders/*.frag | wc -l) shaders usam #version 300 es puro"

# 1.4 Zero hardcoded non-grayscale colors in Wayle SCSS (guarantees wallpaper color adaptation)
scss_hits=$(grep -rnE '#[0-9a-fA-F]{3,8}|rgba?\([0-9,\. ]+\)' "$REPO_DIR"/config/wayle/styles/_*.scss \
    | grep -vE 'rgba?\(0,\s*0,\s*0|rgba?\(255,\s*255,\s*255' || true)
if [ -z "$scss_hits" ]; then
    pass "Zero cores fixas hardcoded nos $(ls -1 "$REPO_DIR"/config/wayle/styles/_*.scss | wc -l) arquivos Wayle _*.scss (100% adaptável ao papel de parede)"
else
    fail "Cores fixas hardcoded encontradas em Wayle SCSS:"
    printf "%s\n" "$scss_hits" >&2
fi

# 1.5 Portable x86-64 binaries (0 AVX-512 %zmm instructions)
if command -v objdump >/dev/null 2>&1; then
    bin_bad=0
    for b in "$REPO_DIR"/scripts/*-rs; do
        [ -x "$b" ] || continue
        zmm=$(objdump -d "$b" 2>/dev/null | grep -c '%zmm' || true)
        if [ "$zmm" -gt 0 ]; then
            fail "Binário $(basename "$b") contém $zmm instruções AVX-512 (%zmm) — recompile com --portable"
            bin_bad=1
        fi
    done
    [ "$bin_bad" -eq 0 ] && pass "Todos os binários Rust em scripts/*-rs são portáveis (0 instruções AVX-512)"
fi

if [ "$STATIC_ONLY" = true ]; then
    printf "\nResumo estático: %d PASS, %d FAIL\n" "$PASS_CNT" "$FAIL_CNT"
    [ "$FAIL_CNT" -eq 0 ]
    exit $?
fi

# ------------------------------------------------------------------------------
# PHASE 2: Disposable Clean Arch KVM Install
# ------------------------------------------------------------------------------
step "Fase 2/3 — Instalação Limpa em VM KVM Descartável (porta $SSH_PORT)"

for req in qemu-system-x86_64 qemu-img sshpass; do
    if ! command -v "$req" >/dev/null 2>&1; then
        fail "Dependência ausente no host para QA em VM: $req"
        exit 1
    fi
done
if [ ! -f "$BASE_QCOW" ]; then
    fail "Imagem base não encontrada: $BASE_QCOW"
    exit 1
fi

TMP_VM="$(mktemp -d /tmp/soberano-qa-vm.XXXXXX)"
cleanup() {
    if [ "$KEEP_VM" = false ]; then
        if [ -f "$TMP_VM/qemu.pid" ]; then
            kill "$(cat "$TMP_VM/qemu.pid")" 2>/dev/null || true
            sleep 0.5
        fi
        rm -rf "$TMP_VM"
    else
        printf "${C_Y}! VM mantida em %s (porta %s)${C_0}\n" "$TMP_VM" "$SSH_PORT"
    fi
}
trap cleanup EXIT

cp /usr/share/edk2/x64/OVMF_VARS.4m.fd "$TMP_VM/ovmf-vars.fd"
qemu-img create -q -f qcow2 -F qcow2 -b "$BASE_QCOW" "$TMP_VM/disk.qcow2"

setsid qemu-system-x86_64 \
    -name "Soberano-QA-VM" \
    -machine q35,accel=kvm \
    -enable-kvm \
    -cpu host \
    -smp 6 \
    -m 4G \
    -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \
    -drive if=pflash,format=raw,file="$TMP_VM/ovmf-vars.fd" \
    -drive if=virtio,format=qcow2,file="$TMP_VM/disk.qcow2" \
    -netdev "user,id=net0,hostfwd=tcp:127.0.0.1:${SSH_PORT}-:22" \
    -device virtio-net-pci,netdev=net0 \
    -device qemu-xhci -device usb-tablet \
    -device virtio-vga,xres=1920,yres=1080 -display none \
    -pidfile "$TMP_VM/qemu.pid" \
    >"$TMP_VM/qemu.log" 2>&1 </dev/null &

vm_ssh() {
    sshpass -p soberano ssh -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR -o ConnectTimeout=5 -p "$SSH_PORT" soberano@localhost "$@"
}

ssh_ok=false
for _ in $(seq 1 45); do
    if vm_ssh "true" 2>/dev/null; then
        ssh_ok=true
        break
    fi
    sleep 1
done
if [ "$ssh_ok" = false ]; then
    fail "Timeout aguardando SSH na VM descartável (porta $SSH_PORT)"
    cat "$TMP_VM/qemu.log" >&2
    exit 1
fi
pass "VM Arch limpa pronta via SSH na porta $SSH_PORT"

# Stage clean release snapshot (HEAD + modified tracked files, never machine-local monitors/fish_variables)
STAGE_DIR="$TMP_VM/dotfiles-stage"
mkdir -p "$STAGE_DIR"
git -C "$REPO_DIR" archive HEAD | tar -x -C "$STAGE_DIR"
while IFS= read -r -d '' entry; do
    rel="${entry:3}"
    case "$rel" in
        config/hypr/config/monitors.lua|config/fish/fish_variables|config/hypr/config/hardware.lua) continue ;;
    esac
    if [ -f "$REPO_DIR/$rel" ]; then
        mkdir -p "$STAGE_DIR/$(dirname "$rel")"
        cp -a "$REPO_DIR/$rel" "$STAGE_DIR/$rel"
    fi
done < <(git -C "$REPO_DIR" status --porcelain -uall -z)
tar -C "$STAGE_DIR" -cf - . | vm_ssh "rm -rf ~/dotfiles && mkdir -p ~/dotfiles && tar -xf - -C ~/dotfiles && cd ~/dotfiles && git init -q"

t0=$(date +%s)
if vm_ssh "cd ~/dotfiles && TERM=xterm-kitty ./install.sh --auto" >"$TMP_VM/install.log" 2>&1; then
    dt=$(( $(date +%s) - t0 ))
    pass "Instalação limpa (TERM=xterm-kitty ./install.sh --auto) concluída em ${dt}s (exit 0)"
else
    fail "Instalação limpa falhou! Últimas 30 linhas de $TMP_VM/install.log:"
    tail -n 30 "$TMP_VM/install.log" >&2
    exit 1
fi

# Post-install headless invariants
if vm_ssh 'systemctl is-enabled greetd.service | grep -qx enabled && [ -f /etc/greetd/config.toml ] && [ -d /var/cache/tuigreet ]'; then
    pass "greetd + tuigreet habilitados com /etc/greetd/config.toml e /var/cache/tuigreet"
else
    fail "greetd + tuigreet não configurados corretamente"
fi

if vm_ssh '[ "$(systemctl --user is-active wayle.service 2>/dev/null || true)" != "active" ]'; then
    pass "wayle.service permaneceu inativo após install via SSH (zero processo zumbi GTK)"
else
    fail "wayle.service iniciou indevidamente durante instalação SSH!"
fi

if vm_ssh 'fuzzel --version >/dev/null 2>&1'; then
    pass "fuzzel executa sem erros de biblioteca compartilhada ($(vm_ssh 'fuzzel --version | head -n1'))"
else
    fail "fuzzel quebrou na VM ($(vm_ssh 'fuzzel --version 2>&1 || true'))"
fi

if vm_ssh 'grep -q "no_hardware_cursors = 1" ~/dotfiles/config/hypr/config/hardware.lua && Hyprland --verify-config 2>&1 | grep -qx "config ok"'; then
    pass "hardware.lua gerou no_hardware_cursors = 1 e Hyprland --verify-config retornou config ok"
else
    fail "Falha na validação de hardware.lua ou Hyprland --verify-config:"
    vm_ssh 'cat ~/dotfiles/config/hypr/config/hardware.lua; Hyprland --verify-config 2>&1 | tail -n 15' >&2 || true
fi

# ------------------------------------------------------------------------------
# PHASE 3: Real greetd + start-hyprland Graphical Session + 23 Themes + Adaptation
# ------------------------------------------------------------------------------
step "Fase 3/3 — Sessão Real via greetd + start-hyprland na VM: 23 Temas + Adaptação de Cores"

vm_ssh '
sudo tee -a /etc/greetd/config.toml >/dev/null << EOF

[initial_session]
command = "start-hyprland"
user = "soberano"
EOF
sudo systemctl start greetd.service
export XDG_RUNTIME_DIR="/run/user/$(id -u)"
for _ in $(seq 1 60); do
    sig=$(ls -1t "$XDG_RUNTIME_DIR/hypr" 2>/dev/null | head -n1 || true)
    wdisp=$(ls -1 "$XDG_RUNTIME_DIR"/wayland-* 2>/dev/null | grep -v "\.lock$" | head -n1 | xargs -r basename || true)
    if [ -n "$sig" ] && [ -n "$wdisp" ]; then
        export HYPRLAND_INSTANCE_SIGNATURE="$sig" WAYLAND_DISPLAY="$wdisp"
        if hyprctl layers 2>/dev/null | grep -q "wayle-bar-"; then
            exit 0
        fi
    fi
    sleep 0.5
done
echo "GREETD_HYPRLAND_BOOT_FAILED" >&2
systemctl status greetd.service --no-pager >&2 || true
systemctl --user status wayle.service --no-pager >&2 || true
exit 1
' && pass "Primeiro boot real via greetd -> start-hyprland -> autostart.lua subiu barra Wayle e awww sozinhos" || {
    fail "Falha no boot gráfico real via greetd + start-hyprland"
    exit 1
}

# Test all 23 themes via systemd-run --user --scope (exact dashboard cgroup escape path)
THEME_REPORT=$(vm_ssh '
export XDG_RUNTIME_DIR="/run/user/$(id -u)"
export HYPRLAND_INSTANCE_SIGNATURE=$(ls -1t "$XDG_RUNTIME_DIR/hypr" | head -n1)
export WAYLAND_DISPLAY=$(ls -1 "$XDG_RUNTIME_DIR"/wayland-* | grep -v "\.lock$" | head -n1 | xargs -r basename)
bad=0
for t in $(seq 1 23); do
    systemd-run --user --scope --quiet -- ~/dotfiles/scripts/soberano-theme.sh "$t" >/dev/null 2>&1 || true
    sleep 1.0
    bar_line=$(hyprctl layers 2>/dev/null | grep "wayle-bar-" | head -n1 || true)
    wh=$(echo "$bar_line" | sed -n "s/.*xywh: [0-9-]* [0-9-]* \([0-9]*\) \([0-9]*\).*/\1x\2/p")
    bw="${wh%x*}"; bh="${wh#*x}"
    errs=$(hyprctl configerrors 2>/dev/null | tr "\n" " " | xargs || true)
    wp_state=$(cat ~/.cache/soberano_wallpaper.txt 2>/dev/null || true)
    awww_out=$(awww query 2>/dev/null || true)
    ok_bar=0
    if [ -n "$bw" ] && [ -n "$bh" ] && [ "$bw" -ge 36 ] && [ "$bh" -ge 36 ]; then
        ok_bar=1
    fi
    ok_wp=0
    if [ -n "$wp_state" ] && echo "$awww_out" | grep -Fq "$(basename "$wp_state")"; then
        ok_wp=1
    fi
    if [ "$ok_bar" -eq 1 ] && [ "$ok_wp" -eq 1 ] && [ -z "$errs" ]; then
        printf "OK   Theme %2d | bar=%-10s | wp=%-35s | glsl=ok\n" "$t" "$wh" "$(basename "$wp_state")"
    else
        printf "FAIL Theme %2d | bar=%-10s | wp_match=%d | errs=%s\n" "$t" "${wh:-NONE}" "$ok_wp" "${errs:-none}"
        bad=1
    fi
done
exit $bad
' 2>&1) && {
    printf "%s\n" "$THEME_REPORT"
    pass "Todos os 23 temas renderizaram barra real (>=36px), aplicaram wallpaper e passaram com 0 erros GLSL"
} || {
    printf "%s\n" "$THEME_REPORT" >&2
    fail "Um ou mais dos 23 temas falharam no check ao vivo da VM"
}

# Verify Rust HUD (soberano-theme-hud) + Rust Dashboard (soberano-dashboard) on the 5 new creative themes (19..23)
# and optionally capture real 1920x1080 showcase screenshots via grim.
CAPTURE_FLAG=0
[ -n "$SHOTS_DIR" ] && CAPTURE_FLAG=1
HUD_DASH_REPORT=$(vm_ssh "CAPTURE_FLAG=$CAPTURE_FLAG bash -s" <<'REMOTE_SH'
export XDG_RUNTIME_DIR="/run/user/$(id -u)"
export HYPRLAND_INSTANCE_SIGNATURE=$(ls -1t "$XDG_RUNTIME_DIR/hypr" | head -n1)
export WAYLAND_DISPLAY=$(ls -1 "$XDG_RUNTIME_DIR"/wayland-* | grep -v "\.lock$" | head -n1 | xargs -r basename)
mkdir -p /tmp/qa-shots
bad=0
declare -A SLUGS=(
    [19]="chronos-astrolabe"
    [20]="radar-sonar"
    [21]="origami-paper"
    [22]="synthwave-tape"
    [23]="biolum-reef"
)
for t in 19 20 21 22 23; do
    systemd-run --user --scope --quiet -- ~/dotfiles/scripts/soberano-theme.sh "$t" >/dev/null 2>&1 || true
    if [ "$CAPTURE_FLAG" -eq 1 ]; then
        sleep 6.2
    else
        sleep 1.4
    fi
    hud_line=$(hyprctl layers 2>/dev/null | grep "soberano-theme-hud" | head -n1 || true)
    hud_wh=$(echo "$hud_line" | sed -n "s/.*xywh: [0-9-]* [0-9-]* \([0-9]*\) \([0-9]*\).*/\1x\2/p")
    hw="${hud_wh%x*}"; hh="${hud_wh#*x}"

    # Open Rust GTK4 Dashboard and confirm overlay layer renders
    systemd-run --user --scope --quiet -- ~/dotfiles/scripts/soberano-dashboard-rs >/dev/null 2>&1 &
    dash_wh=""
    for _ in $(seq 1 25); do
        dash_line=$(hyprctl layers 2>/dev/null | grep "soberano-dashboard" | head -n1 || true)
        dash_wh=$(echo "$dash_line" | sed -n "s/.*xywh: [0-9-]* [0-9-]* \([0-9]*\) \([0-9]*\).*/\1x\2/p")
        if [ -n "$dash_wh" ]; then
            break
        fi
        sleep 0.15
    done
    sleep 1.2

    shot_status="skip"
    if [ "$CAPTURE_FLAG" -eq 1 ]; then
        out="/tmp/qa-shots/tema-${SLUGS[$t]}.png"
        if grim "$out" 2>/dev/null && [ -s "$out" ]; then
            shot_status="ok"
        else
            shot_status="FAIL"
            bad=1
        fi
    fi

    # Close dashboard via socket toggle
    ~/dotfiles/scripts/soberano-dashboard-rs >/dev/null 2>&1 || true
    sleep 0.4

    ok_hud=0
    if [ -n "$hw" ] && [ -n "$hh" ] && [ "$hw" -ge 18 ] && [ "$hh" -ge 18 ]; then
        ok_hud=1
    fi
    ok_dash=0
    if [ -n "$dash_wh" ]; then
        ok_dash=1
    fi
    if [ "$ok_hud" -eq 1 ] && [ "$ok_dash" -eq 1 ] && [ "$shot_status" != "FAIL" ]; then
        printf "OK   Theme %2d | hud=%-10s | dash=%-10s | shot=%s\n" "$t" "$hud_wh" "$dash_wh" "$shot_status"
    else
        printf "FAIL Theme %2d | hud=%-10s | dash=%-10s | shot=%s\n" "$t" "${hud_wh:-NONE}" "${dash_wh:-NONE}" "$shot_status"
        bad=1
    fi
done

# Verify new GTK4 Visual Theme Studio (`soberano-theme-rs`) morphs across themes and captures UI shots
capture_studio() {
    local out_name="$1"
    systemd-run --user --scope --quiet -- ~/dotfiles/scripts/soberano-theme-rs >/dev/null 2>&1 &
    local swh=""
    for _ in $(seq 1 30); do
        local st_line=$(hyprctl layers 2>/dev/null | grep "soberano-theme-studio" | head -n1 || true)
        swh=$(echo "$st_line" | sed -n "s/.*xywh: [0-9-]* [0-9-]* \([0-9]*\) \([0-9]*\).*/\1x\2/p")
        [ -n "$swh" ] && break
        sleep 0.15
    done
    sleep 2.2
    if [ "$CAPTURE_FLAG" -eq 1 ] && [ -n "$swh" ]; then
        grim "/tmp/qa-shots/${out_name}.png" 2>/dev/null || bad=1
    fi
    ~/dotfiles/scripts/soberano-theme-rs >/dev/null 2>&1 || true
    sleep 0.4
    echo "$swh"
}

studio_wh=$(capture_studio "ferramenta-temas")

# Helper to open, verify surface, optionally screenshot, and close any GTK4 tool
capture_layer_tool() {
    local cmd="$1" ns="$2" out_name="$3" close_cmd="$4" max_tries="${5:-30}"
    systemd-run --user --scope --quiet -- $cmd >/dev/null 2>&1 &
    local twh=""
    for _ in $(seq 1 "$max_tries"); do
        local ln=$(hyprctl layers 2>/dev/null | grep "$ns" | head -n1 || true)
        twh=$(echo "$ln" | sed -n "s/.*xywh: [0-9-]* [0-9-]* \([0-9]*\) \([0-9]*\).*/\1x\2/p")
        [ -n "$twh" ] && break
        sleep 0.15
    done
    sleep 1.4
    if [ "$CAPTURE_FLAG" -eq 1 ] && [ -n "$twh" ] && [ -n "$out_name" ]; then
        grim "/tmp/qa-shots/${out_name}.png" 2>/dev/null || bad=1
    fi
    $close_cmd >/dev/null 2>&1 || true
    sleep 0.35
    echo "$twh"
}

# Verify morphed GTK4 suite on Biolum Reef (22px organic membrane)
kb_bio=$(capture_layer_tool "$HOME/dotfiles/scripts/soberano-keybinds-rs" "soberano-keybinds" "suite-keybinds-biolum" "$HOME/dotfiles/scripts/soberano-keybinds-rs")
hw_bio=$(capture_layer_tool "$HOME/dotfiles/scripts/soberano-hardware-menu-rs" "soberano-hardware-menu" "suite-hardware-biolum" "$HOME/dotfiles/scripts/soberano-hardware-menu-rs")

# Switch to sharp 0px Origami Paper (Theme 21) and verify morph across Studio + GTK4 suite
systemd-run --user --scope --quiet -- ~/dotfiles/scripts/soberano-theme.sh 21 >/dev/null 2>&1 || true
if [ "$CAPTURE_FLAG" -eq 1 ]; then sleep 6.0; else sleep 1.4; fi
studio_origami_wh=$(capture_studio "ferramenta-temas-origami")
kb_ori=$(capture_layer_tool "$HOME/dotfiles/scripts/soberano-keybinds-rs" "soberano-keybinds" "suite-keybinds-origami" "$HOME/dotfiles/scripts/soberano-keybinds-rs")
hw_ori=$(capture_layer_tool "$HOME/dotfiles/scripts/soberano-hardware-menu-rs" "soberano-hardware-menu" "suite-hardware-origami" "$HOME/dotfiles/scripts/soberano-hardware-menu-rs")
sys_ori=$(capture_layer_tool "$HOME/dotfiles/scripts/soberano-sysup-rs" "soberano-sysup" "suite-sysup-origami" "$HOME/dotfiles/scripts/soberano-sysup-rs")
wp_ori=$(capture_layer_tool "$HOME/dotfiles/scripts/wallpaper-picker-rs" "soberano-wallpaper-picker" "suite-wallpaper-origami" "pkill -f wallpaper-picker-rs" 40)
ov_ori=$(capture_layer_tool "$HOME/dotfiles/scripts/soberano-overview.sh" "soberano-overview-rs" "suite-overview-origami" "$HOME/dotfiles/scripts/soberano-overview.sh")
pkill -f '^/.*soberano-overview-rs$' >/dev/null 2>&1 || true

# Verify Display Picker (regular Hyprland client window) live morph
systemd-run --user --scope --quiet -- ~/dotfiles/scripts/display-picker-rs >/dev/null 2>&1 &
dp_ori=""
for _ in $(seq 1 30); do
    if hyprctl clients 2>/dev/null | grep -qi "Soberano Display Manager\|display-picker"; then
        dp_ori="ok"
        break
    fi
    sleep 0.15
done
sleep 1.2
if [ "$CAPTURE_FLAG" -eq 1 ] && [ -n "$dp_ori" ]; then
    grim "/tmp/qa-shots/suite-display-origami.png" 2>/dev/null || bad=1
fi
pkill -f display-picker-rs >/dev/null 2>&1 || true
sleep 0.35

if [ -n "$studio_wh" ] && [ -n "$studio_origami_wh" ]; then
    printf "OK   Studio   | biolum=%-10s | origami=%-10s | morph=ok\n" "$studio_wh" "$studio_origami_wh"
else
    printf "FAIL Studio   | biolum=%-10s | origami=%-10s\n" "${studio_wh:-NONE}" "${studio_origami_wh:-NONE}"
    bad=1
fi
if [ -n "$kb_bio" ] && [ -n "$hw_bio" ] && [ -n "$kb_ori" ] && [ -n "$hw_ori" ] && [ -n "$sys_ori" ] && [ -n "$wp_ori" ] && [ -n "$ov_ori" ] && [ -n "$dp_ori" ]; then
    printf "OK   GTK4Suite| kb=%s/%s | hw=%s/%s | sys=%s | wp=%s | ov=%s | disp=%s\n" "$kb_bio" "$kb_ori" "$hw_bio" "$hw_ori" "$sys_ori" "$wp_ori" "$ov_ori" "$dp_ori"
else
    printf "FAIL GTK4Suite| kb=%s/%s | hw=%s/%s | sys=%s | wp=%s | ov=%s | disp=%s\n" "${kb_bio:-NONE}" "${kb_ori:-NONE}" "${hw_bio:-NONE}" "${hw_ori:-NONE}" "${sys_ori:-NONE}" "${wp_ori:-NONE}" "${ov_ori:-NONE}" "${dp_ori:-NONE}"
    bad=1
fi

# Verify GitHub Theme Store end-to-end (pack-theme.sh -> local HTTP registry -> Studio Loja tab -> SHA-256 install/apply -> remove)
rm -rf /tmp/qa-store-src /tmp/qa-store-dist
mkdir -p /tmp/qa-store-src
cp -f ~/dotfiles/wallpapers/Origami-Paper.webp /tmp/qa-store-src/wallpaper.webp
cat > /tmp/qa-store-src/bar.scss <<'SCSS'
/* External Store theme test partial (100% Matugen adaptive, zero hardcoded hex) */
.bar {
    border-right: 2px solid var(--accent);
}
SCSS
cat > /tmp/qa-store-src/theme.toml <<'TOML'
schema = 1
slug = "dual-obsidian"
name = "Dual Obsidian"
tagline = "Trilho Esquerdo + Fita Direita • Dual-Edge"
author = "Soberano QA"
version = "1.0.0"
tags = ["dual-edge", "vertical", "monolith"]
base_theme_id = 21
base_preset = 24
matugen_scheme = "scheme-fidelity"
matugen_contrast = "0.0"
anim_profile = "11. Origami-Fold"
sound_slug = "origami"
icon_theme = "Papirus-Dark"
cursor_theme = "Soberano-Origami"
wallpaper = "wallpaper.webp"
bar_scss = "bar.scss"
shader = "off"
rounding = 0
border_size = 2

[ui]
texture_preset = 21
shell_radius = 0
card_radius = 0
control_radius = 0
pill_radius = 0
thumb_radius = 0
shell_bw = 2
font_preset = "mono"
title_transform = "uppercase"
letter_spacing = "0.85px"
studio_title = "DUAL OBSIDIAN // LOJA"
TOML

store_ok=0
if bash ~/dotfiles/tools/pack-theme.sh /tmp/qa-store-src /tmp/qa-store-dist "http://127.0.0.1:18765" >/dev/null 2>&1; then
    python3 -m http.server 18765 --bind 127.0.0.1 --directory /tmp/qa-store-dist >/dev/null 2>&1 &
    HTTP_PID=$!
    sleep 0.6
    export SOBERANO_STORE_URL="http://127.0.0.1:18765/registry.json"

    list_out=$(~/dotfiles/scripts/soberano-theme-rs store list 2>&1 || true)
    # Open Studio directly on Store tab and capture screenshot
    store_ui_wh=$(capture_layer_tool "env SOBERANO_STORE_URL=http://127.0.0.1:18765/registry.json $HOME/dotfiles/scripts/soberano-theme-rs store" "soberano-theme-studio" "studio-loja" "$HOME/dotfiles/scripts/soberano-theme-rs" 40)
    # Install + apply via Store CLI (validates SHA-256 + tar + theme.toml + SCSS + Wayle)
    inst_ok=0
    if ~/dotfiles/scripts/soberano-theme-rs store install dual-obsidian --apply >/dev/null 2>&1; then
        sleep 1.4
        ext_active=$(cat ~/.cache/soberano_active_ext_theme.txt 2>/dev/null | tr -d '[:space:]' || true)
        if [ "$ext_active" = "dual-obsidian" ] && [ -f ~/.cache/soberano_active_theme_ui.toml ]; then
            inst_ok=1
        fi
    fi
    # Verify external theme morphs other GTK4 tools too (keybinds)
    kb_ext=$(capture_layer_tool "$HOME/dotfiles/scripts/soberano-keybinds-rs" "soberano-keybinds" "suite-keybinds-store" "$HOME/dotfiles/scripts/soberano-keybinds-rs")
    # Cleanly remove external theme and confirm fallback to built-in theme
    rm_ok=0
    if ~/dotfiles/scripts/soberano-theme-rs store remove dual-obsidian >/dev/null 2>&1; then
        if [ ! -d ~/.local/share/soberano/themes/dual-obsidian ] && [ ! -f ~/.cache/soberano_active_ext_theme.txt ]; then
            rm_ok=1
        fi
    fi
    kill "$HTTP_PID" 2>/dev/null || true
    unset SOBERANO_STORE_URL

    if printf '%s' "$list_out" | grep -q "dual-obsidian" && [ -n "$store_ui_wh" ] && [ "$inst_ok" -eq 1 ] && [ -n "$kb_ext" ] && [ "$rm_ok" -eq 1 ]; then
        store_ok=1
        printf "OK   StoreE2E | ui=%s | sha256_install=ok | ext_morph=%s | remove=ok\n" "$store_ui_wh" "$kb_ext"
    else
        printf "FAIL StoreE2E | ui=%s | inst=%s | kb_ext=%s | rm=%s\n" "${store_ui_wh:-NONE}" "$inst_ok" "${kb_ext:-NONE}" "$rm_ok"
    fi
fi
if [ "$store_ok" -ne 1 ]; then
    bad=1
fi
exit $bad
REMOTE_SH
) && {
    printf "%s\n" "$HUD_DASH_REPORT"
    pass "HUD Rust Cairo e Dashboard GTK4 validados ao vivo nos 5 temas novos (19..23)"
    if [ -n "$SHOTS_DIR" ]; then
        mkdir -p "$SHOTS_DIR"
        vm_ssh 'tar -C /tmp/qa-shots -cf - .' | tar -xf - -C "$SHOTS_DIR"
        pass "5 screenshots reais 1920x1080 exportados para $SHOTS_DIR"
    fi
} || {
    printf "%s\n" "$HUD_DASH_REPORT" >&2
    fail "Falha na validação de HUD/Dashboard/screenshots nos temas 19..23"
}

# Test live wallpaper color adaptation across the 5 new creative themes (19..23) + Theme 18
ADAPT_REPORT=$(vm_ssh '
export XDG_RUNTIME_DIR="/run/user/$(id -u)"
export HYPRLAND_INSTANCE_SIGNATURE=$(ls -1t "$XDG_RUNTIME_DIR/hypr" | head -n1)
export WAYLAND_DISPLAY=$(ls -1 "$XDG_RUNTIME_DIR"/wayland-* | grep -v "\.lock$" | head -n1 | xargs -r basename)
bad=0
get_sig() {
    local gtk wayle hypr kitty fuzzel
    gtk=$(awk "/@define-color accent_color/{print \$3}" ~/.config/gtk-4.0/colors.css | tr -d ";")
    wayle=$(python3 -c "import json; d=json.load(open(\"/home/soberano/.cache/wayle/matugen-colors.json\")); print(d[\"colors\"][\"primary\"][\"dark\"][\"color\"])" 2>/dev/null || echo NONE)
    hypr=$(grep -m1 "DYNAMIC_ACTIVE_1" ~/.config/hypr/config/colors_dynamic.lua 2>/dev/null | grep -oE "[0-9a-fA-F]{6}" | head -n1 || echo NONE)
    kitty=$(grep -m1 "^cursor " ~/.config/kitty/themes/matugen.conf 2>/dev/null | awk "{print \$2}" || echo NONE)
    fuzzel=$(grep -m1 "^selection=" ~/.config/fuzzel/colors.ini 2>/dev/null | cut -d= -f2 || echo NONE)
    printf "%s|%s|%s|%s|%s" "$gtk" "$wayle" "$hypr" "$kitty" "$fuzzel"
}
for t in 18 19 20 21 22 23; do
    systemd-run --user --scope --quiet -- ~/dotfiles/scripts/soberano-theme.sh "$t" >/dev/null 2>&1 || true
    sleep 0.9
    ~/dotfiles/scripts/WallpaperSelect.sh --apply ~/dotfiles/wallpapers/Portal-C137-Lab.webp >/dev/null 2>&1
    sleep 0.8
    sig_a=$(get_sig)
    ~/dotfiles/scripts/WallpaperSelect.sh --apply ~/dotfiles/wallpapers/Red_Eclipse.webp >/dev/null 2>&1
    sleep 0.8
    sig_b=$(get_sig)
    sh_chk="ok"
    [ -f ~/.cache/soberano_active_shader.frag ] || sh_chk="MISSING_ADAPTIVE_SHADER"
    if [ "$sig_a" != "$sig_b" ] && ! echo "$sig_a $sig_b" | grep -q "NONE" && [ "$sh_chk" = "ok" ]; then
        printf "OK   Theme %2d adapt: green=[%s] -> red=[%s] | shader=%s\n" "$t" "$sig_a" "$sig_b" "$sh_chk"
    else
        printf "FAIL Theme %2d adapt: green=[%s] -> red=[%s] | shader=%s\n" "$t" "$sig_a" "$sig_b" "$sh_chk"
        bad=1
    fi
done
exit $bad
' 2>&1) && {
    printf "%s\n" "$ADAPT_REPORT"
    pass "Adaptação dinâmica de cores ao trocar papel de parede validada (GTK4, Wayle, Hyprland, Kitty, Fuzzel)"
} || {
    printf "%s\n" "$ADAPT_REPORT" >&2
    fail "Falha na adaptação de cores ao trocar papel de parede"
}

step "Resumo Final do QA"
printf "PASS: %d | FAIL: %d\n" "$PASS_CNT" "$FAIL_CNT"
[ "$FAIL_CNT" -eq 0 ]
