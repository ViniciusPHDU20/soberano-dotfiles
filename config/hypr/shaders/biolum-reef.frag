#version 300 es
// Biolum Reef — Gentle abyssal underwater corner caustic halo & midnight-ocean depth vignette.
// Static (no time uniform), redraws strictly on compositor damage (0% idle GPU).
precision highp float;

in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;

const vec3 SOBERANO_ACCENT = vec3(0.2196, 0.7412, 0.9725);
const vec3 SOBERANO_HIGHLIGHT = vec3(0.7529, 0.5176, 0.9882);

void main() {
    vec4 src = texture(tex, v_texcoord);
    vec3 col = src.rgb;

    vec2 res = vec2(textureSize(tex, 0));
    vec2 px = v_texcoord * res;

    // Calm midnight-ocean depth vignette
    vec2 centered = v_texcoord - vec2(0.5);
    float vig = smoothstep(0.26, 0.76, dot(centered, centered));
    col *= (1.0 - vig * 0.13);

    // Ethereal organic bioluminescent caustic rim glowing softly near corners
    vec2 cDist = vec2(min(px.x, res.x - px.x), min(px.y, res.y - px.y));
    float dCorner = length(cDist);
    float halo = exp(-dCorner * 0.022);
    float ripple = 0.5 + 0.5 * sin(dCorner * 0.24 + atan(cDist.y + 0.1, cDist.x + 0.1) * 3.0);

    col += SOBERANO_ACCENT * halo * (0.08 + ripple * 0.05);
    col += SOBERANO_HIGHLIGHT * exp(-dCorner * 0.045) * 0.06;

    fragColor = vec4(clamp(col, 0.0, 1.0), src.a);
}
