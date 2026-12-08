#version 300 es
// Chronos Astrolabe — Celestial quarter-arc compass corners, engraved degree ticks & observatory vignette.
// Static (no time uniform), redraws strictly on compositor damage (0% idle GPU).
precision highp float;

in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;

const vec3 SOBERANO_ACCENT = vec3(0.8863, 0.7216, 0.4000);
const vec3 SOBERANO_HIGHLIGHT = vec3(0.9600, 0.8700, 0.6800);

float hairline(float d, float width) {
    return 1.0 - smoothstep(width * 0.5 - 0.5, width * 0.5 + 0.5, abs(d));
}

void main() {
    vec4 src = texture(tex, v_texcoord);
    vec3 col = src.rgb;

    vec2 res = vec2(textureSize(tex, 0));
    vec2 px = v_texcoord * res;

    // Subtle deep observatory vignette
    vec2 centered = v_texcoord - vec2(0.5);
    float vig = smoothstep(0.24, 0.74, dot(centered, centered));
    col *= (1.0 - vig * 0.12);

    float dl = px.x, dr = res.x - px.x, db = px.y, dt = res.y - px.y;
    float edge = min(min(dl, dr), min(db, dt));

    // Fine engraved double brass rule along perimeter
    float outerRule = hairline(edge - 2.5, 1.0) * 0.34;
    float innerRule = hairline(edge - 6.0, 0.9) * 0.22;

    // Astrolabe celestial quarter-arcs radiating from all four corners
    vec2 cDist = vec2(min(dl, dr), min(db, dt));
    float rCorner = length(cDist);
    float arcOuter = hairline(rCorner - 34.0, 1.2) * 0.46;
    float arcInner = hairline(rCorner - 22.0, 0.95) * 0.30;
    float pivotDot = (1.0 - smoothstep(1.8, 3.2, length(cDist - vec2(10.5)))) * 0.62;

    // Meridian degree ticks along left & right vertical edges
    float tick = 0.0;
    if (min(dl, dr) >= 2.5 && min(dl, dr) <= 9.5) {
        float m = abs(mod(px.y + 24.0, 48.0) - 24.0);
        tick = hairline(m, 1.0) * 0.34;
    }

    col = mix(col, SOBERANO_ACCENT, clamp(outerRule + arcOuter + tick, 0.0, 0.58));
    col = mix(col, SOBERANO_HIGHLIGHT, clamp(innerRule + arcInner + pivotDot, 0.0, 0.62));

    fragColor = vec4(clamp(col, 0.0, 1.0), src.a);
}
