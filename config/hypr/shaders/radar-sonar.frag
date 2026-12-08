#version 300 es
// Radar Sonar — Bathymetric rangefinder perimeter ticks, corner bearing crosshairs & abyssal vignette.
// Static (no time uniform), redraws strictly on compositor damage (0% idle GPU).
precision highp float;

in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;

const vec3 SOBERANO_ACCENT = vec3(0.1255, 0.8902, 0.6980);
const vec3 SOBERANO_HIGHLIGHT = vec3(0.4353, 1.0000, 0.9137);

float hairline(float d, float width) {
    return 1.0 - smoothstep(width * 0.5 - 0.5, width * 0.5 + 0.5, abs(d));
}

void main() {
    vec4 src = texture(tex, v_texcoord);
    vec3 col = src.rgb;

    vec2 res = vec2(textureSize(tex, 0));
    vec2 px = v_texcoord * res;

    // Deep abyssal sonar scope edge vignette
    vec2 centered = v_texcoord - vec2(0.5);
    float vig = smoothstep(0.24, 0.72, dot(centered, centered));
    col *= (1.0 - vig * 0.13);

    float dl = px.x, dr = res.x - px.x, db = px.y, dt = res.y - px.y;
    float edge = min(min(dl, dr), min(db, dt));

    // Corner bearing L-reticles (28px tactical arms + inner target pip)
    vec2 cDist = vec2(min(dl, dr), min(db, dt));
    float hArm = hairline(cDist.y - 8.0, 1.15) * step(8.0, cDist.x) * step(cDist.x, 30.0);
    float vArm = hairline(cDist.x - 8.0, 1.15) * step(8.0, cDist.y) * step(cDist.y, 30.0);
    float bracket = max(hArm, vArm) * 0.52;

    // Fine rangefinder ticks along top/bottom horizontal borders
    float hTicks = 0.0;
    if (min(db, dt) >= 2.0 && min(db, dt) <= 7.0) {
        float m = abs(mod(px.x + 32.0, 64.0) - 32.0);
        hTicks = hairline(m, 1.0) * 0.34;
    }

    // Center axis compass hairlines at the 4 edge midpoints
    vec2 mid = res * 0.5;
    float cardinal = 0.0;
    if (edge >= 2.0 && edge <= 14.0) {
        cardinal = max(hairline(px.x - mid.x, 1.2), hairline(px.y - mid.y, 1.2)) * 0.52;
    }

    col = mix(col, SOBERANO_ACCENT, clamp(bracket + hTicks, 0.0, 0.56));
    col = mix(col, SOBERANO_HIGHLIGHT, clamp(cardinal, 0.0, 0.58));

    fragColor = vec4(clamp(col, 0.0, 1.0), src.a);
}
