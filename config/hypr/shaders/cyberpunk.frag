// Cyberpunk Neon Chromatic Aberration Shader for Hyprland
precision mediump float;
varying vec2 v_texcoord;
uniform sampler2D tex;

void main() {
    vec2 uv = v_texcoord;
    vec2 center = vec2(0.5, 0.5);
    vec2 dir = uv - center;
    float dist = length(dir);

    // Gentle radial edge aberration (keeps text crisp across center/mid-screen)
    float strength = pow(dist, 2.4) * 0.0045;

    float r = texture2D(tex, uv - dir * strength).r;
    float g = texture2D(tex, uv).g;
    float b = texture2D(tex, uv + dir * strength).b;

    vec3 col = vec3(r, g, b);

    // Subtle cyan/magenta neon lift + deep blacks without clipping highlights
    col.r *= 1.03;
    col.b *= 1.05;
    col = clamp(((col - 0.5) * 1.06) + 0.5, 0.0, 1.0);

    gl_FragColor = vec4(col, 1.0);
}
