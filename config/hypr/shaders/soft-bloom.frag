#version 300 es
// Soft Dream Glow / Film Bloom Shader for Hyprland
precision highp float;
in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;

void main() {
    vec2 uv = v_texcoord;
    vec4 base = texture(tex, uv);

    // 4-tap soft blur box around true highlights only (keeps UI text razor-sharp)
    float offset = 0.0016;
    vec4 blur = texture(tex, uv + vec2(-offset, -offset)) * 0.25;
    blur += texture(tex, uv + vec2(offset, -offset)) * 0.25;
    blur += texture(tex, uv + vec2(-offset, offset)) * 0.25;
    blur += texture(tex, uv + vec2(offset, offset)) * 0.25;

    // Isolate bright highlights (> 0.68) for velvety glow without washing midtones
    vec4 bloom = max(blur - 0.68, 0.0) * 1.4;

    // Gentle screen blend with base image
    vec3 col = 1.0 - (1.0 - base.rgb) * (1.0 - bloom.rgb * 0.22);

    fragColor = vec4(col, base.a);
}
