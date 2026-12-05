#version 300 es
// Eclipse Corona — Deep obsidian-crimson shadow balance & tactical corner reticles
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

    // Filmic contrast + warm crimson-amber deep-shadow curve
    col = clamp(((col - 0.5) * 1.05) + 0.5, 0.0, 1.0);
    float luma = dot(col, vec3(0.2126, 0.7152, 0.0722));
    float shadow = pow(clamp(1.0 - luma, 0.0, 1.0), 3.8);
    col += shadow * vec3(0.024, 0.002, 0.004);

    // Corner L-brackets strictly inside 4..18px corner margin
    vec2 c = vec2(min(px.x, res.x - px.x), min(px.y, res.y - px.y));
    float bracket = 0.0;
    if (c.x >= 4.0 && c.x <= 22.0 && c.y >= 4.0 && c.y <= 22.0) {
        float bx = hairline(c.x - 4.0, 1.5);
        float by = hairline(c.y - 4.0, 1.5);
        bracket = max(bx, by);
    }

    vec3 ember = vec3(1.00, 0.34, 0.30);
    col = mix(col, ember, clamp(bracket * 0.52, 0.0, 1.0));

    fragColor = vec4(clamp(col, 0.0, 1.0), src.a);
}
