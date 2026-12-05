#version 300 es
// Washi Zen — Handmade mulberry paper tooth, quiet sumi border & gentle warm ink balance
// Static (no time uniform) for zero idle GPU overhead.
precision highp float;

in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;

float hash(vec2 p) {
    p = fract(p * vec2(443.897, 441.423));
    p += dot(p, p.yx + 19.19);
    return fract((p.x + p.y) * p.x);
}

float hairline(float d, float width) {
    return 1.0 - smoothstep(width * 0.5 - 0.5, width * 0.5 + 0.5, abs(d));
}

void main() {
    vec4 src = texture(tex, v_texcoord);
    vec3 col = src.rgb;

    vec2 res = vec2(textureSize(tex, 0));
    vec2 px = v_texcoord * res;

    // Gentle rice-paper tooth + subtle warm bamboo shadow balance
    float tooth = (hash(floor(px * 0.5)) - 0.5) * 0.014;
    col += tooth;

    float luma = dot(col, vec3(0.2126, 0.7152, 0.0722));
    float darkMask = pow(clamp(1.0 - luma, 0.0, 1.0), 3.0);
    col += darkMask * vec3(0.010, 0.012, 0.008);

    // Traditional minimalist scroll outer line at 4px from edge
    float edge = min(min(px.x, res.x - px.x), min(px.y, res.y - px.y));
    float frame = hairline(edge - 4.0, 1.0);
    // Faint vertical shoji margin marks at top/bottom centers
    float midMark = (min(px.y, res.y - px.y) < 9.0 && abs(px.x - res.x * 0.5) < 0.8) ? 1.0 : 0.0;

    vec3 ink = vec3(0.84, 0.82, 0.75);
    col = mix(col, ink, clamp(max(frame * 0.24, midMark * 0.28), 0.0, 1.0));

    fragColor = vec4(clamp(col, 0.0, 1.0), src.a);
}
