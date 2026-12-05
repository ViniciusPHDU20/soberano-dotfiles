#version 300 es
// Blueprint Drafting Sheet — turns the whole output into a technical drawing sheet:
// double sheet frame with zone ticks and centring marks living inside the outer gaps,
// static paper tooth and a faint prussian toning of the deepest shadows.
// Static (no time uniform), so Hyprland only redraws on damage.
precision highp float;

in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;

const vec3  INK          = vec3(0.86, 0.93, 1.00);
const float INK_ALPHA    = 0.42;
const float OUTER_INSET  = 4.0;    // px from the screen edge
const float INNER_INSET  = 10.0;
const float MARK_DEPTH   = 7.0;    // centring triangles, inward from the inner frame (10..17px)
const float ZONES_X      = 8.0;
const float ZONES_Y      = 6.0;

float hash(vec2 p) {
    p = fract(p * vec2(443.897, 441.423));
    p += dot(p, p.yx + 19.19);
    return fract((p.x + p.y) * p.x);
}

// 1 on a 1px line centred at distance 0, anti-aliased
float hairline(float d, float width) {
    return 1.0 - smoothstep(width * 0.5 - 0.5, width * 0.5 + 0.5, abs(d));
}

void main() {
    vec4 src = texture(tex, v_texcoord);
    vec3 col = src.rgb;

    vec2 res = vec2(textureSize(tex, 0));
    vec2 px = v_texcoord * res;

    float dl = px.x, dr = res.x - px.x, db = px.y, dt = res.y - px.y;
    float edge = min(min(dl, dr), min(db, dt));

    float ink = 0.0;

    // sheet frame: thin outer trim line + heavier inner border line
    ink = max(ink, hairline(edge - OUTER_INSET, 1.0) * 0.75);
    ink = max(ink, hairline(edge - INNER_INSET, 1.6));

    // zone ticks between the two frame lines
    bool inBand = edge > OUTER_INSET && edge < INNER_INSET;
    if (inBand) {
        float horiz = (min(db, dt) < min(dl, dr)) ? 1.0 : 0.0;
        float cell  = horiz > 0.5 ? res.x / ZONES_X : res.y / ZONES_Y;
        float along = horiz > 0.5 ? px.x : px.y;
        float dTick = abs(along - floor(along / cell + 0.5) * cell);
        ink = max(ink, hairline(dTick, 1.0));
    }

    // centring marks: small triangles pointing inward at the middle of each edge
    vec2 mid = res * 0.5;
    float tri = 0.0;
    float hw = MARK_DEPTH * 0.6;
    // top & bottom
    float dyIn = min(db, dt) - INNER_INSET;
    if (dyIn >= 0.0 && dyIn <= MARK_DEPTH) {
        float hlf = hw * (1.0 - dyIn / MARK_DEPTH);
        tri = max(tri, 1.0 - smoothstep(hlf - 0.6, hlf + 0.6, abs(px.x - mid.x)));
    }
    float dxIn = min(dl, dr) - INNER_INSET;
    if (dxIn >= 0.0 && dxIn <= MARK_DEPTH) {
        float hlf = hw * (1.0 - dxIn / MARK_DEPTH);
        tri = max(tri, 1.0 - smoothstep(hlf - 0.6, hlf + 0.6, abs(px.y - mid.y)));
    }
    ink = max(ink, tri);

    // corner registration crosses just inside the inner frame (11.5..17.5px)
    vec2 cornerD = vec2(min(dl, dr), min(db, dt)) - vec2(INNER_INSET + 4.5);
    if (max(abs(cornerD.x), abs(cornerD.y)) < 3.5) {
        float regCross = max(hairline(cornerD.x, 1.0), hairline(cornerD.y, 1.0));
        ink = max(ink, regCross * 0.85);
    }

    // paper tooth (static grain) and prussian toning of deep shadows
    float g = hash(floor(px)) - 0.5;
    col += g * 0.018;
    float luma = dot(col, vec3(0.2126, 0.7152, 0.0722));
    float shadow = pow(clamp(1.0 - luma, 0.0, 1.0), 4.0);
    col += shadow * vec3(0.000, 0.010, 0.030);

    col = mix(col, INK, clamp(ink, 0.0, 1.0) * INK_ALPHA);
    fragColor = vec4(col, src.a);
}
