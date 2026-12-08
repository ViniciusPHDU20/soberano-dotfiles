#version 300 es
// Retro CRT Terminal Shader with Scanlines & Barrel Distortion for Hyprland
precision highp float;
in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;

// Gentle CRT curve preserving screen corners & top/bottom bars
vec2 curve(vec2 uv) {
    uv = (uv - 0.5) * 2.0;
    uv *= 1.015;
    uv.x *= 1.0 + pow((abs(uv.y) / 9.0), 2.0);
    uv.y *= 1.0 + pow((abs(uv.x) / 8.0), 2.0);
    uv = (uv / 2.0) + 0.5;
    uv = uv * 0.982 + 0.009;
    return uv;
}

void main() {
    vec2 uv = curve(v_texcoord);

    // Soft bevel outside gentle CRT frame
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
        fragColor = vec4(0.0, 0.0, 0.0, 1.0);
        return;
    }

    // Subtle RGB phosphor subpixel shift
    float r = texture(tex, vec2(uv.x + 0.0006, uv.y)).r;
    float g = texture(tex, vec2(uv.x, uv.y)).g;
    float b = texture(tex, vec2(uv.x - 0.0006, uv.y)).b;
    vec3 col = vec3(r, g, b);

    // Subtle horizontal scanlines (legible for daily terminal use)
    float scanline = sin(uv.y * 920.0) * 0.032;
    col -= scanline;

    // Gentle corner vignette
    float vig = uv.x * (1.0 - uv.x) * uv.y * (1.0 - uv.y) * 18.0;
    col *= clamp(pow(vig, 0.16), 0.0, 1.0);

    // Slight CRT phosphor contrast
    col.r *= 1.01;
    col.g *= 1.03;

    fragColor = vec4(col, 1.0);
}
