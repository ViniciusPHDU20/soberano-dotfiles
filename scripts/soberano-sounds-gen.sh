#!/usr/bin/env bash
# ==============================================================================
# Soberano Interactive Sound Pack Generator
# Builds a 10-event sound set for each of the 23 theme bundles.
#
# Identity comes from the instrument, not from a filter. Each theme declares its
# own harmonic ratios, envelope and tone — a temple bell and a marimba differ
# because the partials differ, not because one is pitched lower.
#
#   wave        carrier
#   r2, r3      harmonic ratios (2.0 = octave, 2.76 = inharmonic bell, 1.5 = fifth)
#   atk         attack in seconds
#   spd         time multiplier (slow pads vs hard clicks)
#   drop        close/lock pitch ratio
#   lp, hp      tone shaping
#   drive       saturation
#   tail        reverb amount (0 = dry)
#
# Output: sounds/themes/<slug>/{theme,open,close,workspace,notify,error,
#                               volume,mute,shot,lock}.opus
# Run:    ./scripts/soberano-sounds-gen.sh [--force]
# ==============================================================================
set -euo pipefail

SCRIPT_PATH="$(readlink -f "${BASH_SOURCE[0]}")"
SCRIPT_DIR="$(cd "$(dirname "$SCRIPT_PATH")" && pwd)"
DOTFILES_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
OUT="${DOTFILES_DIR}/sounds/themes"
FORCE="${1:-}"

command -v ffmpeg >/dev/null 2>&1 || { echo "ffmpeg ausente" >&2; exit 1; }
DSP_PY="${SCRIPT_DIR}/soberano-sounds-dsp.py"
HAS_PY_DSP=0
if [ -f "$DSP_PY" ] && python3 -c "import numpy" >/dev/null 2>&1; then
    HAS_PY_DSP=1
else
    command -v sox >/dev/null 2>&1 || { echo "sox ausente e numpy indisponível" >&2; exit 1; }
fi

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

RATE=48000
# Opus mono: a 30ms blip in Vorbis costs 4.5 kB because the codebook header
# dwarfs the samples. Opus headers are ~250 B, so the pack is payload, not
# metadata. 32k mono is transparent for this material and 3-10x smaller.
BITRATE=32k
EVENTS=(theme open close workspace notify error volume mute shot lock)

# slug | wave | r2 | r3 | atk | spd | drop | lp | hp | drive | tail | base
THEMES=(
"nordic-slate|sine|2.00|3.00|0.002|1.00|1.70|12000|300|0|14|392"
"cyberpunk-glow|sawtooth|1.50|2.02|0.001|0.85|2.20|5000|200|26|18|220"
"catppuccin-velvet|sine|1.19|1.50|0.045|1.25|1.40|3200|120|0|30|349"
"japanese-minimalist|sine|2.76|5.40|0.001|1.60|1.90|14000|300|0|42|523"
"everforest-mist|triangle|2.00|3.90|0.001|0.90|1.60|5000|220|0|20|300"
"crimson-eclipse|square|2.00|3.00|0.001|1.10|2.40|2600|60|20|26|164"
"aurora-soundstage|sine|1.50|2.25|0.030|1.45|1.30|16000|500|0|46|587"
"tokyo-sakura|triangle|2.00|2.70|0.001|0.80|1.80|11000|400|4|16|466"
"glassmorphism-frost|sine|3.00|4.50|0.001|0.75|2.60|18000|900|0|24|784"
"rog-cyber-hud|square|1.50|2.00|0.001|0.70|2.00|4000|180|34|4|196"
"swiss-editorial|triangle|2.00|3.00|0.001|0.65|1.50|7000|250|0|0|440"
"retro-terminal|square|2.00|4.00|0.001|0.70|1.70|3800|150|18|6|330"
"archipelago-float|sine|1.20|1.80|0.060|1.35|1.35|8000|260|0|38|415"
"macos-dock|sine|2.00|1.50|0.004|0.70|1.60|6000|220|0|8|494"
"stealth-dark|sine|1.00|2.00|0.006|1.20|1.80|1800|50|8|28|147"
"blueprint-cyanotype|triangle|2.76|4.14|0.001|0.62|1.85|11000|420|0|4|587"
"portal-c137|sawtooth|1.62|2.41|0.002|0.82|2.30|9600|240|16|24|370"
"baphomet-sigil|sine|1.41|2.00|0.004|1.35|1.80|4200|80|12|38|147"
"chronos-astrolabe|triangle|2.00|2.76|0.002|0.90|1.60|11000|300|0|24|523"
"radar-sonar|sine|1.00|2.00|0.003|1.20|1.80|10000|400|0|44|1175"
"origami-paper|triangle|1.50|3.00|0.001|0.65|1.55|7500|350|0|8|660"
"synthwave-tape|sawtooth|1.25|1.50|0.018|1.15|1.70|4600|140|10|32|220"
"biolum-reef|sine|1.50|2.25|0.032|1.45|1.40|9000|260|0|48|294"
)

hz() { awk -v b="$1" -v r="$2" 'BEGIN{printf "%d", b*r}'; }

# fade in/out that always fits: attack clamped to 25% of the event, fade-out
# capped at 0.30s and stopped before the end.
fadeargs() {
    awk -v a="$1" -v d="$2" 'BEGIN{
        if (a > d*0.25) a = d*0.25;
        if (a < 0.001) a = 0.001;
        o = d*0.35; if (o > 0.30) o = 0.30;
        s = d - o; if (s < a + 0.004) s = a + 0.004;
        printf "h %.4f %.4f %.4f", a, s, o;
    }'
}


# Build the unsynthesised layer for one event, into $dst (mono wav).
build_raw() {
    local ev="$1" wave="$2" r2="$3" r3="$4" atk="$5" spd="$6" drop="$7" base="$8" dst="$9"

    local f2 f3 lo hi
    f2=$(hz "$base" "$r2")
    f3=$(hz "$base" "$r3")
    lo=$(awk -v b="$base" -v s="$spd" 'BEGIN{printf "%.2f", 0.10*s}')
    hi=$(awk -v b="$base" -v s="$spd" 'BEGIN{printf "%.2f", 0.55*s}')

    case "$ev" in
        theme)
            # The bundle's signature chord: root + two partials of its own ratio set.
            sox -n -r "$RATE" -c 1 "$dst" \
                synth "$hi" "$wave" "$base" \
                synth "$hi" "$wave" "$f2" \
                synth "$hi" "$wave" "$f3" \
                fade $(fadeargs "$atk" "$hi")
            ;;
        open)
            # Rising gesture toward the theme's second partial.
            sox -n -r "$RATE" -c 1 "$dst" \
                synth "$lo" "$wave" "${base}:${f2}" \
                fade $(fadeargs "$atk" "$lo")
            ;;
        close)
            # Falling gesture away from the drop ratio — the mirror of open.
            sox -n -r "$RATE" -c 1 "$dst" \
                synth "$lo" "$wave" "$(hz "$base" "$drop"):${base}" \
                fade $(fadeargs "$atk" "$lo")
            ;;
        workspace)
            # Two hits, second on the third partial: a step, not a sweep.
            sox -n -r "$RATE" -c 1 "$TMP/a.wav" synth "$lo" "$wave" "$f2" fade $(fadeargs "$atk" "$lo")
            sox -n -r "$RATE" -c 1 "$TMP/g.wav" trim 0 0.03
            sox -n -r "$RATE" -c 1 "$TMP/b.wav" synth "$lo" "$wave" "$f3" fade $(fadeargs "$atk" "$lo")
            sox "$TMP/a.wav" "$TMP/g.wav" "$TMP/b.wav" "$dst"
            ;;
        notify)
            # Bell: partials stacked, long body, no sweep.
            sox -n -r "$RATE" -c 1 "$dst" \
                synth "$hi" "$wave" "$f3" \
                synth "$hi" "$wave" "$(hz "$f3" 1.5)" \
                synth "$hi" "$wave" "$(hz "$f3" 0.5)" \
                gain -n -8 fade $(fadeargs "$atk" "$hi")
            ;;
        error)
            # Two descending thuds on the root: the only low gesture in the set.
            sox -n -r "$RATE" -c 1 "$TMP/a.wav" synth "$lo" square "$base" fade $(fadeargs 0.002 "$lo")
            sox -n -r "$RATE" -c 1 "$TMP/g.wav" trim 0 0.05
            sox -n -r "$RATE" -c 1 "$TMP/b.wav" synth "$lo" square "$(hz "$base" 0.75)" fade $(fadeargs 0.002 "$lo")
            sox "$TMP/a.wav" "$TMP/g.wav" "$TMP/b.wav" "$dst"
            ;;
        volume)
            # Shortest event in the pack: third partial, hard decay.
            sox -n -r "$RATE" -c 1 "$dst" \
                synth 0.04 "$wave" "$f3" fade $(fadeargs "$atk" 0.04)
            ;;
        mute)
            sox -n -r "$RATE" -c 1 "$dst" \
                synth 0.10 pinknoise fade $(fadeargs 0.002 0.10)
            ;;
        shot)
            # Shutter: noise click, gap, tone body.
            sox -n -r "$RATE" -c 1 "$TMP/a.wav" synth 0.015 pinknoise fade $(fadeargs 0.001 0.015)
            sox -n -r "$RATE" -c 1 "$TMP/g.wav" trim 0 0.025
            sox -n -r "$RATE" -c 1 "$TMP/b.wav" synth 0.06 "$wave" "$f2" fade $(fadeargs "$atk" 0.06)
            sox "$TMP/a.wav" "$TMP/g.wav" "$TMP/b.wav" "$dst"
            ;;
        lock)
            # Long fall through the drop ratio, full tail.
            sox -n -r "$RATE" -c 1 "$dst" \
                synth "$(awk -v s="$spd" 'BEGIN{printf "%.2f", 0.45*s}')" "$wave" \
                "$(hz "$base" 1.4):$(hz "$base" 0.5)" \
                fade $(fadeargs "$atk" "$(awk -v s="$spd" 'BEGIN{printf "%.2f", 0.45*s}')")
            ;;
        *) return 1 ;;
    esac
}

total=0
for row in "${THEMES[@]}"; do
    IFS='|' read -r slug wave r2 r3 atk spd drop lp hp drive tail base <<<"$row"
    dir="$OUT/$slug"
    mkdir -p "$dir"

    for ev in "${EVENTS[@]}"; do
        dst="$dir/$ev.opus"
        rm -f "$dir/$ev.ogg"
        if [ -f "$dst" ] && [ "$FORCE" != "--force" ]; then
            continue
        fi

        if [ "$HAS_PY_DSP" -eq 1 ]; then
            python3 "$DSP_PY" "$slug" "$ev" "$TMP/proc.wav"
        else
            build_raw "$ev" "$wave" "$r2" "$r3" "$atk" "$spd" "$drop" "$base" "$TMP/raw.wav"

            # Headroom before each stage: filters and drive clip on their own, and
            # norm after the fact cannot undo clipping.
            chain=(gain -9 lowpass "$lp")
            [ "$hp" -gt 0 ] && chain+=(highpass "$hp")
            [ "$drive" -gt 0 ] && chain+=(overdrive "$drive")
            [ "$tail" -gt 0 ] && chain+=(gain -4 reverb "$tail" 50)
            chain+=(norm -9)

            sox "$TMP/raw.wav" -r "$RATE" -c 1 "$TMP/proc.wav" "${chain[@]}"
        fi
        ffmpeg -hide_banner -loglevel error -y -i "$TMP/proc.wav" \
            -af "loudnorm=I=-16:TP=-1.5:LRA=11" \
            -c:a libopus -b:a "$BITRATE" -ac 1 -application audio "$dst"
        total=$((total + 1))
    done
    printf "  %-24s %2d eventos\n" "$slug" "${#EVENTS[@]}"
done

echo
echo "Gerados: $total arquivos em $OUT"
echo "Tamanho: $(du -sh "$OUT" | cut -f1)"
