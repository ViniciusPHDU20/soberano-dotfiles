#version 300 es
// Swiss Grid — Editorial print-proof crop marks & registration crosshairs on margins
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
    vec3 col = src.rgb;

    vec2 res = vec2(textureSize(tex, 0));
    vec2 px = v_texcoord * res;

    // Printmaker corner crop marks (12px ticks inset at 5px from edge)
    vec2 c = vec2(min(px.x, res.x - px.x), min(px.y, res.y - px.y));
    float crop = 0.0;
    if (c.x < 14.0 && c.y < 14.0) {
        if (c.x >= 5.0) crop = max(crop, hairline(c.y - 5.0, 1.0));
        if (c.y >= 5.0) crop = max(crop, hairline(c.x - 5.0, 1.0));
    }

    // Fine editorial registration crosshairs at top/bottom mid-sheet (4..10px)
    vec2 mid = res * 0.5;
    float edgeY = min(px.y, res.y - px.y);
    float edgeX = min(px.x, res.x - px.x);
    if (edgeY >= 2.0 && edgeY <= 9.0 && abs(px.x - mid.x) < 4.5) {
        crop = max(crop, max(hairline(px.x - mid.x, 1.0), hairline(edgeY - 5.5, 1.0)));
    }
    if (edgeX >= 2.0 && edgeX <= 9.0 && abs(px.y - mid.y) < 4.5) {
        crop = max(crop, max(hairline(px.y - mid.y, 1.0), hairline(edgeX - 5.5, 1.0)));
    }

    vec3 proofInk = vec3(0.92, 0.92, 0.90);
    col = mix(col, proofInk, clamp(crop * 0.34, 0.0, 1.0));

    fragColor = vec4(col, src.a);
}
