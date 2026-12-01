#!/usr/bin/env bash
# ==============================================================================
# Soberano Matugen Engine — color extraction faithful to the wallpaper
# ------------------------------------------------------------------------------
# matugen falls back to Google blue (#4285f4) when an image has no chroma to
# extract (black & white wallpapers, for example). That is why a monochrome
# wallpaper used to paint the whole desktop blue.
#
# This wrapper always hands matugen the image's own average color as
# --fallback-color. matugen only uses it when it can't extract a source color,
# so colorful wallpapers keep their exact palette and grayscale ones get a
# neutral palette instead of the stock blue.
#
# Usage: soberano-matugen.sh <image> <scheme> <contrast> [extra matugen args]
# ==============================================================================
set -euo pipefail

if [ "$#" -lt 3 ]; then
    echo "uso: soberano-matugen.sh <imagem> <scheme> <contraste> [args do matugen...]" >&2
    exit 2
fi

img=$1
scheme=$2
contrast=$3
shift 3

command -v matugen >/dev/null 2>&1 || { echo "soberano-matugen: matugen não encontrado" >&2; exit 1; }
[ -f "$img" ] || { echo "soberano-matugen: imagem não encontrada: $img" >&2; exit 1; }

args=(image "$img" --source-color-index 0 -t "scheme-${scheme}" -m dark --prefer saturation --contrast "$contrast")

# Average color of the wallpaper (first frame, downscaled to one pixel).
# Used only as matugen's fallback source, never overriding a real extraction.
if command -v magick >/dev/null 2>&1; then
    avg=$(magick "$img[0]" -resize '1x1!' -format '%[hex:p{0,0}]' info: 2>/dev/null | grep -oE '^[0-9A-Fa-f]{6}' || true)
elif command -v convert >/dev/null 2>&1; then
    avg=$(convert "$img[0]" -resize '1x1!' -format '%[hex:p{0,0}]' info: 2>/dev/null | grep -oE '^[0-9A-Fa-f]{6}' || true)
fi

[ -n "${avg:-}" ] && args+=(--fallback-color "#${avg}")

exec matugen "${args[@]}" "$@"
