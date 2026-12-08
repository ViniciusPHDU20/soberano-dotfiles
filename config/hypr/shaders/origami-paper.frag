#version 300 es
// Origami Paper — Sculpted diagonal folded-corner paper flaps & ultra-fine matte washi fiber grain.
// Static (no time uniform), redraws strictly on compositor damage (0% idle GPU).
precision highp float;

in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;

const vec3 SOBERANO_ACCENT = vec3(0.9059, 0.4353, 0.3176);
const vec3 SOBERANO_HIGHLIGHT = vec3(0.9569, 0.6353, 0.3804);

float hairline(float d, float width) {
    return 1.0 - smoothstep(width * 0.5 - 0.5, width * 0.5 + 0.5, abs(d));
}

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

void main() {
    vec4 src = texture(tex, v_texcoord);
    vec3 col = src.rgb;

    vec2 res = vec2(textureSize(tex, 0));
    vec2 px = v_texcoord * res;

    // Tactile ultra-fine matte paper fiber grain (sub-1.5% amplitude)
    float grain = (hash12(floor(px)) - 0.5) * 0.014;
    col += vec3(grain);

    float dl = px.x, dr = res.x - px.x, db = px.y, dt = res.y - px.y;
    vec2 cDist = vec2(min(dl, dr), min(db, dt));

    // Crisp 26px folded origami paper corners (diagonal crease + inner facet shade)
    float diag = cDist.x + cDist.y;
    float inFlap = 1.0 - smoothstep(24.5, 26.0, diag);
    float creaseLine = hairline(diag - 25.5, 1.35) * 0.56;
    float innerCrease = hairline(diag - 16.0, 0.85) * 0.28;

    col = mix(col, col * 0.82 + SOBERANO_ACCENT * 0.14, inFlap * 0.55);
    col = mix(col, SOBERANO_ACCENT, clamp(creaseLine, 0.0, 0.62));
    col = mix(col, SOBERANO_HIGHLIGHT, clamp(innerCrease, 0.0, 0.36));

    fragColor = vec4(clamp(col, 0.0, 1.0), src.a);
}
