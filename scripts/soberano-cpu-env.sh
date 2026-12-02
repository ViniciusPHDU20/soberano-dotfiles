#!/usr/bin/env bash
# ==============================================================================
# Soberano Multi-CPU, Multi-Arch & Multi-Distro Compiler Environment Helper
# Shared by install.sh, tools/build.sh, and soberano-sysup-run.sh
# ==============================================================================

soberano_detect_env() {
    HOST_ARCH="$(uname -m)"
    CPU_CORES="$(nproc --all 2>/dev/null || echo 4)"
    RAM_KB="$(awk '/^MemTotal:/ {print $2; exit}' /proc/meminfo 2>/dev/null || echo 4194304)"
    RAM_MB=$(( RAM_KB / 1024 ))
    RAM_GB="$(awk -v kb="$RAM_KB" 'BEGIN {printf "%.1f GB", kb/1024/1024}')"

    # Anti-OOM job cap (~1.5 GiB per concurrent LTO / C++ compiler job)
    local ram_jobs=$(( RAM_MB / 1536 ))
    [ "$ram_jobs" -lt 1 ] && ram_jobs=1
    SAFE_JOBS="$CPU_CORES"
    if [ "$ram_jobs" -lt "$SAFE_JOBS" ]; then
        SAFE_JOBS="$ram_jobs"
    fi

    # Distro detection (Arch, CachyOS, Manjaro, EndeavourOS, Garuda...)
    DISTRO_ID="arch"
    DISTRO_NAME="Arch Linux"
    if [ -r /etc/os-release ]; then
        DISTRO_ID=$(. /etc/os-release && echo "${ID:-arch}" | tr '[:upper:]' '[:lower:]')
        DISTRO_NAME=$(. /etc/os-release && echo "${PRETTY_NAME:-${NAME:-Arch Linux}}")
    fi

    # Raw CPU name
    RAW_CPU=$(grep -m1 -E '^(model name|Hardware|Processor)' /proc/cpuinfo 2>/dev/null | cut -d: -f2 | xargs || true)
    [ -z "$RAW_CPU" ] && RAW_CPU="$HOST_ARCH Processor"
    CPU_MODEL=$(echo "$RAW_CPU" | sed -E "s/ [0-9]+-Core Processor//; s/ Processor//; s/ CPU//; s/@.*//" | xargs)

    # Virtualization probe
    HOST_IS_VM=false
    if command -v systemd-detect-virt >/dev/null 2>&1; then
        local virt
        virt=$(systemd-detect-virt 2>/dev/null || echo "none")
        [ "$virt" != "none" ] && [ -n "$virt" ] && HOST_IS_VM=true
    fi

    # SIMD extensions
    local proc_flags
    proc_flags=$(grep -m1 -E '^(flags|Features)' /proc/cpuinfo 2>/dev/null | cut -d: -f2 || true)
    CPU_SIMD=""
    if [ "$HOST_ARCH" = "x86_64" ]; then
        for f in avx512f avx2 avx fma aes sha_ni sse4_2; do
            if echo "$proc_flags" | grep -qw "$f"; then
                case "$f" in
                    sha_ni) CPU_SIMD+="SHA " ;;
                    sse4_2) CPU_SIMD+="SSE4.2 " ;;
                    *)      CPU_SIMD+="$(echo "$f" | tr '[:lower:]' '[:upper:]') " ;;
                esac
            fi
        done
    elif [ "$HOST_ARCH" = "aarch64" ]; then
        for f in asimd aes sha1 sha2 crc32 sve; do
            if echo "$proc_flags" | grep -qw "$f"; then
                CPU_SIMD+="$(echo "$f" | tr '[:lower:]' '[:upper:]') "
            fi
        done
    fi
    CPU_SIMD=$(echo "$CPU_SIMD" | xargs | sed 's/ /, /g')
    [ -z "$CPU_SIMD" ] && CPU_SIMD="Padrão ($HOST_ARCH)"

    # Compiler-verified microarchitecture flags (safe across AMD Zen, Intel P/E, legacy, VMs, ARM64)
    CPU_ARCH="generic"
    GCC_ARCH_FLAG=""
    GCC_EXTRA_FLAGS=""
    RUST_CPU_FLAG=""

    if [ "$HOST_ARCH" = "x86_64" ]; then
        if command -v gcc >/dev/null 2>&1 && echo 'int main(void){return 0;}' | gcc -x c - -march=native -o /dev/null 2>/dev/null; then
            GCC_ARCH_FLAG="-march=native"
            local detected
            detected=$(gcc -Q --help=target -march=native 2>/dev/null | grep -m1 "\-march=" | awk '{print $2}' | tr -d '[:space:]' || true)
            CPU_ARCH="${detected:-native}"
        elif echo "$proc_flags" | grep -qw "avx2" && echo "$proc_flags" | grep -qw "fma"; then
            GCC_ARCH_FLAG="-march=x86-64-v3"
            CPU_ARCH="x86-64-v3"
        elif echo "$proc_flags" | grep -qw "sse4_2"; then
            GCC_ARCH_FLAG="-march=x86-64-v2"
            CPU_ARCH="x86-64-v2"
        else
            GCC_ARCH_FLAG="-march=x86-64 -mtune=generic"
            CPU_ARCH="x86-64"
        fi

        if command -v gcc >/dev/null 2>&1 && echo 'int main(void){return 0;}' | gcc -x c - -fcf-protection -o /dev/null 2>/dev/null; then
            GCC_EXTRA_FLAGS=" -fcf-protection"
        fi
    elif [ "$HOST_ARCH" = "aarch64" ]; then
        if command -v gcc >/dev/null 2>&1 && echo 'int main(void){return 0;}' | gcc -x c - -mcpu=native -o /dev/null 2>/dev/null; then
            GCC_ARCH_FLAG="-mcpu=native"
            CPU_ARCH="arm64-native"
        else
            GCC_ARCH_FLAG="-march=armv8-a -mtune=cortex-a72"
            CPU_ARCH="armv8-a"
        fi
    else
        GCC_ARCH_FLAG="-mtune=generic"
        CPU_ARCH="$HOST_ARCH"
    fi

    # Verify rustc target-cpu support cleanly (rustc cannot overwrite /dev/null on some linkers)
    local _rust_probe
    _rust_probe=$(mktemp /tmp/soberano_rust_probe.XXXXXX 2>/dev/null || echo "/tmp/soberano_rust_probe")
    if command -v rustc >/dev/null 2>&1 && echo 'fn main(){}' | rustc - -C target-cpu=native -o "$_rust_probe" 2>/dev/null; then
        RUST_CPU_FLAG="-C target-cpu=native"
    elif [ "$HOST_ARCH" = "x86_64" ]; then
        if echo "$proc_flags" | grep -qw "avx2" && echo "$proc_flags" | grep -qw "fma"; then
            RUST_CPU_FLAG="-C target-cpu=x86-64-v3"
        elif echo "$proc_flags" | grep -qw "sse4_2"; then
            RUST_CPU_FLAG="-C target-cpu=x86-64-v2"
        else
            RUST_CPU_FLAG="-C target-cpu=generic"
        fi
    else
        RUST_CPU_FLAG="-C target-cpu=generic"
    fi
    rm -f "$_rust_probe" 2>/dev/null || true

    # Fastest available linker
    FAST_LINKER="ld (padrão)"
    RUST_LINKER_FLAG=""
    if command -v mold >/dev/null 2>&1; then
        FAST_LINKER="mold"
        RUST_LINKER_FLAG=" -C link-arg=-fuse-ld=mold"
    elif command -v ld.lld >/dev/null 2>&1 || command -v lld >/dev/null 2>&1; then
        FAST_LINKER="lld"
        RUST_LINKER_FLAG=" -C link-arg=-fuse-ld=lld"
    fi

    OPTIMIZED_CFLAGS="${GCC_ARCH_FLAG} -O3 -pipe -fno-plt -fexceptions -Wp,-D_FORTIFY_SOURCE=3 -Wformat -Werror=format-security -fstack-clash-protection${GCC_EXTRA_FLAGS}"
    OPTIMIZED_CFLAGS=$(echo "$OPTIMIZED_CFLAGS" | xargs)
    OPTIMIZED_CXXFLAGS="${OPTIMIZED_CFLAGS} -Wp,-D_GLIBCXX_ASSERTIONS"
    OPTIMIZED_MAKEFLAGS="-j${SAFE_JOBS}"
    OPTIMIZED_RUSTFLAGS="${RUST_CPU_FLAG}${RUST_LINKER_FLAG}"
}

soberano_write_makepkg_native() {
    soberano_detect_env
    sudo mkdir -p /etc/makepkg.conf.d 2>/dev/null || true
    cat << EOF | sudo tee /etc/makepkg.conf.d/10-soberano-native.conf >/dev/null
# ==============================================================================
# Soberano Edition — Otimização Nativa Multi-CPU / Multi-Arch
# Distro: $DISTRO_NAME | Arch: $HOST_ARCH | CPU: $CPU_ARCH ($CPU_SIMD)
# Jobs Anti-OOM: $SAFE_JOBS (RAM: $RAM_GB / Threads: $CPU_CORES)
# ==============================================================================
CFLAGS="$OPTIMIZED_CFLAGS"
CXXFLAGS="$OPTIMIZED_CXXFLAGS"
MAKEFLAGS="$OPTIMIZED_MAKEFLAGS"
RUSTFLAGS="$OPTIMIZED_RUSTFLAGS"
EOF
    mkdir -p "$HOME/.config/pacman" 2>/dev/null || true
    cp -f /etc/makepkg.conf.d/10-soberano-native.conf "$HOME/.config/pacman/makepkg.conf" 2>/dev/null || true
}
