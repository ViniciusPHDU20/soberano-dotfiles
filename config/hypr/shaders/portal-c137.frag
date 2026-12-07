#version 300 es
// Portal C-137 Lens — interdimensional containment rim + sub-pixel edge prism
// & radioactive lime-emerald highlight lift.
// Static (no time uniform), so Hyprland only redraws on damage (0% idle GPU).
precision highp float;

in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;

const vec3 PORTAL_LIME = vec3(0.28, 1.00, 0.14);
const vec3 PORTAL_CYAN = vec3(0.00, 0.96, 0.82);

float hairline(float d, float width) {
    return 1.0 - smoothstep(width * 0.5 - 0.5, width * 0.5 + 0.5, abs(d));
}

void main() {
    vec2 res = vec2(textureSize(tex, 0));
    vec2 px = v_texcoord * res;

    // Subtle sub-pixel prismatic dispersion only near the outer 6% of the viewport
    vec2 centered = v_texcoord - vec2(0.5);
    float r2 = dot(centered, centered);
    float edgeMask = smoothstep(0.16, 0.48, r2);
    vec2 shift = centered * (0.0011 * edgeMask);

    float r = texture(tex, clamp(v_texcoord - shift, 0.0, 1.0)).r;
    vec4 base = texture(tex, v_texcoord);
    float b = texture(tex, clamp(v_texcoord + shift, 0.0, 1.0)).b;
    vec3 col = vec3(r, base.g, b);

    // Slight radioactive emerald tint in deep garage shadows + crisp green pop
    float luma = dot(col, vec3(0.2126, 0.7152, 0.0722));
    float deepShadow = pow(clamp(1.0 - luma, 0.0, 1.0), 4.2);
    col += deepShadow * vec3(0.003, 0.017, 0.006);

    float greenDom = clamp(col.g - max(col.r, col.b), 0.0, 1.0);
    col += vec3(0.02, 0.06, 0.01) * greenDom;

    // Outer C-137 dimensional containment frame & corner portal brackets (3..8px)
    float dl = px.x, dr = res.x - px.x, db = px.y, dt = res.y - px.y;
    float edge = min(min(dl, dr), min(db, dt));

    float outerRim = hairline(edge - 3.0, 1.1) * 0.34;
    vec2 cDist = vec2(min(dl, dr), min(db, dt));
    float cornerBracket = 0.0;
    if (cDist.x < 34.0 && cDist.y < 34.0) {
        cornerBracket = hairline(min(cDist.x, cDist.y) - 6.0, 1.5) * 0.62;
    }

    vec3 rimCol = mix(PORTAL_LIME, PORTAL_CYAN, clamp(v_texcoord.x * 0.6 + v_texcoord.y * 0.4, 0.0, 1.0));
    col = mix(col, rimCol, clamp(outerRim + cornerBracket, 0.0, 0.68));

    fragColor = vec4(clamp(col, 0.0, 1.0), base.a);
}
