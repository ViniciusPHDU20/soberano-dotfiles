#version 300 es
// Baphomet Sigil — Hermetic Grimoire double-inlaid gold & crimson border
// with corner ritual diamonds, abyssal obsidian vignette, and warm ember shadow grade.
// Static (no time uniform), redraws strictly on compositor damage (0% idle GPU).
precision highp float;

in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;

const vec3 ALCHEMY_GOLD = vec3(0.83, 0.69, 0.22);
const vec3 EMBER_CRIMSON = vec3(0.82, 0.11, 0.18);

float hairline(float d, float width) {
    return 1.0 - smoothstep(width * 0.5 - 0.5, width * 0.5 + 0.5, abs(d));
}

void main() {
    vec4 src = texture(tex, v_texcoord);
    vec3 col = src.rgb;

    vec2 res = vec2(textureSize(tex, 0));
    vec2 px = v_texcoord * res;

    // Subtle obsidian vignette + warm sulfur/cinnabar shadow & highlight grade
    vec2 centered = v_texcoord - vec2(0.5);
    float vig = smoothstep(0.22, 0.72, dot(centered, centered));
    col *= (1.0 - vig * 0.14);

    float luma = dot(col, vec3(0.2126, 0.7152, 0.0722));
    float shadow = pow(clamp(1.0 - luma, 0.0, 1.0), 4.0);
    col += shadow * vec3(0.016, 0.003, 0.005);
    col += pow(clamp(luma, 0.0, 1.0), 3.0) * vec3(0.018, 0.012, 0.002);

    // Double Hermetic Grimoire trim (3px crimson outer rule + 7px antique gold inner rule)
    float dl = px.x, dr = res.x - px.x, db = px.y, dt = res.y - px.y;
    float edge = min(min(dl, dr), min(db, dt));

    float crimsonLine = hairline(edge - 3.0, 1.1) * 0.42;
    float goldLine = hairline(edge - 7.0, 1.1) * 0.34;

    // Corner hermetic diamond sigils (Manhattan distance around 11,11 px)
    vec2 cDist = vec2(min(dl, dr), min(db, dt)) - vec2(11.0);
    float diamond = hairline((abs(cDist.x) + abs(cDist.y)) - 5.5, 1.25) * 0.60;
    if (max(abs(cDist.x), abs(cDist.y)) > 8.0) {
        diamond = 0.0;
    }

    // Cardinal axis ticks at midpoints of top/bottom/left/right edges
    vec2 mid = res * 0.5;
    float cardinal = 0.0;
    if (edge >= 3.0 && edge <= 10.0) {
        cardinal = max(hairline(px.x - mid.x, 1.2), hairline(px.y - mid.y, 1.2)) * 0.45;
    }

    col = mix(col, EMBER_CRIMSON, clamp(crimsonLine, 0.0, 0.65));
    col = mix(col, ALCHEMY_GOLD, clamp(goldLine + diamond + cardinal, 0.0, 0.68));

    fragColor = vec4(clamp(col, 0.0, 1.0), src.a);
}
