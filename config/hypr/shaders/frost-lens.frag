#version 300 es
// Frost Lens — Glacial peripheral clarity, cool shadow tint & subtle icy corner bevel
// Static (no time uniform) for zero idle GPU overhead.
precision highp float;

in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;

float hairline(float d, float width) {
    return 1.0 - smoothstep(width * 0.5 - 0.5, width * 0.5 + 0.5, abs(d));
}

void main() {
    vec2 res = vec2(textureSize(tex, 0));
    vec2 px = v_texcoord * res;
    vec2 center = v_texcoord - vec2(0.5);
    float dist = length(center);

    // Subtle cool dispersion strictly in extreme corners
    float disp = pow(clamp(dist * 1.45, 0.0, 1.0), 3.2) * 0.0014;
    float r = texture(tex, v_texcoord - center * disp).r;
    float g = texture(tex, v_texcoord).g;
    float b = texture(tex, v_texcoord + center * disp * 1.3).b;
    vec3 col = vec3(r, g, b);

    // Glacial sapphire shadow depth
    float luma = dot(col, vec3(0.2126, 0.7152, 0.0722));
    float shadow = pow(clamp(1.0 - luma, 0.0, 1.0), 3.5);
    col += shadow * vec3(0.000, 0.012, 0.028);

    // Outer icy specular rim (0..9px fade) + subtle frost frame at 3px
    float edge = min(min(px.x, res.x - px.x), min(px.y, res.y - px.y));
    float frostGlow = exp(-edge / 5.0) * 0.08;
    float rim = hairline(edge - 3.0, 1.0) * 0.25;
    vec3 ice = vec3(0.80, 0.93, 1.00);
    col = mix(col + ice * frostGlow, ice, rim);

    fragColor = vec4(clamp(col, 0.0, 1.0), 1.0);
}
