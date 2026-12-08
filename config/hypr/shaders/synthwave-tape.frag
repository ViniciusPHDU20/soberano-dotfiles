#version 300 es
// Synthwave Tape — Analog mastering rack bevel edges, corner tracking chevrons & warm cinema vignette.
// Static (no time uniform), redraws strictly on compositor damage (0% idle GPU).
precision highp float;

in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;

const vec3 SOBERANO_ACCENT = vec3(0.9608, 0.6196, 0.0431);
const vec3 SOBERANO_HIGHLIGHT = vec3(0.8510, 0.2745, 0.9373);

float hairline(float d, float width) {
    return 1.0 - smoothstep(width * 0.5 - 0.5, width * 0.5 + 0.5, abs(d));
}

void main() {
    vec4 src = texture(tex, v_texcoord);
    vec3 col = src.rgb;

    vec2 res = vec2(textureSize(tex, 0));
    vec2 px = v_texcoord * res;

    // Warm studio vignette + ultra-subtle analog magnetic tracking sheen along outer edge
    vec2 centered = v_texcoord - vec2(0.5);
    float vig = smoothstep(0.24, 0.74, dot(centered, centered));
    col *= (1.0 - vig * 0.12);

    float dl = px.x, dr = res.x - px.x, db = px.y, dt = res.y - px.y;
    float vEdge = min(db, dt);
    float hEdge = min(dl, dr);

    // Dual top/bottom hi-fi rack trim lines
    float rackTrim = hairline(vEdge - 2.0, 1.1) * 0.36;
    float sideGuide = hairline(hEdge - 3.0, 1.0) * 0.26;

    // Corner tape-reel alignment ticks
    vec2 cDist = vec2(hEdge, vEdge);
    float cornerDash = hairline(cDist.y - 6.0, 1.1) * step(6.0, cDist.x) * step(cDist.x, 34.0) * 0.44;

    col = mix(col, SOBERANO_ACCENT, clamp(rackTrim + cornerDash, 0.0, 0.54));
    col = mix(col, SOBERANO_HIGHLIGHT, clamp(sideGuide, 0.0, 0.40));

    fragColor = vec4(clamp(col, 0.0, 1.0), src.a);
}
