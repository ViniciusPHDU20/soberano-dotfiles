#version 300 es
// Cyberpunk Neon — Radial edge chromatic dispersion + subtle cybernetic corner reticles
// Static (no time uniform) for zero idle GPU overhead.
precision highp float;

in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;

float hairline(float d, float width) {
    return 1.0 - smoothstep(width * 0.5 - 0.5, width * 0.5 + 0.5, abs(d));
}

void main() {
    vec2 uv = v_texcoord;
    vec2 dir = uv - vec2(0.5);
    float dist = length(dir);

    // Gentle radial edge aberration (keeps text crisp across center/mid-screen)
    float strength = pow(dist, 2.4) * 0.0042;
    float r = texture(tex, uv - dir * strength).r;
    float g = texture(tex, uv).g;
    float b = texture(tex, uv + dir * strength).b;

    vec3 col = vec3(r * 1.03, g, b * 1.05);
    col = clamp(((col - 0.5) * 1.06) + 0.5, 0.0, 1.0);

    // Subtle cyber corner brackets (3..17px)
    vec2 res = vec2(textureSize(tex, 0));
    vec2 px = uv * res;
    vec2 c = vec2(min(px.x, res.x - px.x), min(px.y, res.y - px.y));
    if (c.x >= 3.0 && c.x <= 18.0 && c.y >= 3.0 && c.y <= 18.0) {
        float ret = max(hairline(c.x - 3.0, 1.2), hairline(c.y - 3.0, 1.2));
        vec3 neon = (px.x < res.x * 0.5) ? vec3(0.05, 0.92, 1.0) : vec3(0.96, 0.24, 0.86);
        col = mix(col, neon, clamp(ret * 0.42, 0.0, 1.0));
    }

    fragColor = vec4(col, 1.0);
}
