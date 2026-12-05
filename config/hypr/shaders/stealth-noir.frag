#version 300 es
// Stealth Noir — Monochrome matte shadow punch & minimal rangefinder corner notches
// Static (no time uniform) for zero idle GPU overhead.
precision highp float;

in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;

float hairline(float d, float width) {
    return 1.0 - smoothstep(width * 0.5 - 0.5, width * 0.5 + 0.5, abs(d));
}

void main() {
    vec4 src = texture(tex, v_texcoord);
    float luma = dot(src.rgb, vec3(0.2126, 0.7152, 0.0722));
    // Deep crisp filmic noir contrast while keeping greys rich and legible
    float matte = clamp(((luma - 0.5) * 1.12) + 0.5, 0.0, 1.0);
    vec3 col = mix(src.rgb * 0.25 + vec3(matte * 0.75), vec3(matte), 0.72);

    vec2 res = vec2(textureSize(tex, 0));
    vec2 px = v_texcoord * res;
    vec2 c = vec2(min(px.x, res.x - px.x), min(px.y, res.y - px.y));

    float notch = 0.0;
    if (c.x >= 3.0 && c.x <= 15.0 && c.y >= 3.0 && c.y <= 15.0) {
        notch = max(hairline(c.x - 3.0, 1.0), hairline(c.y - 3.0, 1.0));
    }

    col = mix(col, vec3(0.84, 0.86, 0.90), clamp(notch * 0.32, 0.0, 1.0));
    fragColor = vec4(clamp(col, 0.0, 1.0), src.a);
}
