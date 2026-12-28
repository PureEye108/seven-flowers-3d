//! Watercolour: the finished picture is painted once more by the graphics card, with wet edges,
//! washes that are lighter here and darker there, and the grain of the paper.
pub const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying highp vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
}"#;
pub const FRAG: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec4 view;   // camera x, y, zoom, fade to paper
uniform vec4 size;   // picture size in points, points per picture unit, 0

float hash(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float cloud(vec2 p) {
    return noise(p) * 0.55 + noise(p * 2.1 + 7.3) * 0.28 + noise(p * 4.3 + 3.1) * 0.17;
}
void main() {
    vec2 px = 1.0 / size.xy;
    vec2 screen = uv * size.xy / size.z;
    // the wash belongs to the world, so it moves with the camera
    vec2 p = (screen - 0.5 * size.xy / size.z) / view.z + view.xy;
    vec2 w = vec2(noise(p * 0.035), noise(p * 0.035 + 40.0)) - 0.5;
    vec2 v = vec2(noise(p * 0.16 + 9.0), noise(p * 0.16 + 70.0)) - 0.5;
    vec2 at = uv + (w * 4.4 + v * 1.3) * (1.0 - 0.55 * size.w) * size.z * px;

    vec3 c = texture2D(Texture, at).rgb;
    vec3 a = vec3(0.0);
    vec2 r = 2.6 * size.z * px;
    vec3 a1 = texture2D(Texture, at + vec2(r.x, 0.0)).rgb;
    vec3 a2 = texture2D(Texture, at - vec2(r.x, 0.0)).rgb;
    vec3 a3 = texture2D(Texture, at + vec2(0.0, r.y)).rgb;
    vec3 a4 = texture2D(Texture, at - vec2(0.0, r.y)).rgb;
    vec2 d = r * 1.9;
    vec3 b1 = texture2D(Texture, at + d).rgb;
    vec3 b2 = texture2D(Texture, at - d).rgb;
    vec3 b3 = texture2D(Texture, at + vec2(d.x, -d.y)).rgb;
    vec3 b4 = texture2D(Texture, at + vec2(-d.x, d.y)).rgb;
    a = (a1 + a2 + a3 + a4) * 0.15 + (b1 + b2 + b3 + b4) * 0.1;

    // colour bleeds a little; pigment gathers where a wash ends
    float edge = length(c - a);
    vec3 col = mix(c, a, 0.34 - 0.14 * size.w);
    float dry = dot(a - c, vec3(0.34, 0.45, 0.21));
    col *= 1.0 - clamp(dry * 1.5, 0.0, 0.2) - clamp(edge * 0.35, 0.0, 0.09);

    // wet and dry places
    float big = cloud(p * 0.0065);
    float mid = cloud(p * 0.021 + 5.0);
    col = mix(col, vec3(1.0, 0.99, 0.965), clamp((big - 0.42) * 0.6, 0.0, 0.22) * (1.0 - 0.6 * size.w));
    col *= 1.0 - (mid - 0.5) * (0.2 - 0.09 * size.w);
    // rims of dried water
    float rim = 1.0 - smoothstep(0.0, 0.016, abs(mid - 0.56));
    col *= 1.0 - rim * 0.022;

    float l = dot(col, vec3(0.3, 0.55, 0.15));
    col = mix(vec3(l), col, 1.14);
    // paper grain: pigment sits in the hollows
    float g = noise(screen * 0.75) * 0.5 + noise(screen * 1.6 + 11.0) * 0.5 - 0.5;
    col -= g * (0.05 + 0.13 * (1.0 - l));

    // white, uneven border of the sheet
    vec2 full = size.xy / size.z;
    vec2 q = min(screen, full - screen);
    float b = min(q.x, q.y) + (noise(screen * 0.03) - 0.5) * 11.0 + (noise(screen * 0.13) - 0.5) * 2.0;
    vec3 paper = vec3(0.992, 0.978, 0.945) - g * 0.05;
    float brd = smoothstep(4.0, 9.0, b);
    col *= 1.0 - (1.0 - smoothstep(9.0, 15.0, b)) * brd * 0.12;
    col = mix(paper, col, brd);

    // turning a page: the paint dries away and comes back
    float n = cloud(screen * 0.007 + 2.0);
    float f = smoothstep(n - 0.2, n + 0.2, view.w * 1.5 - 0.25);
    col = mix(col, paper, f);
    gl_FragColor = vec4(clamp(col, 0.0, 1.0), 1.0);
}"#;
