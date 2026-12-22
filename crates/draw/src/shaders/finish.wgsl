// The last step of a picture: the narrow focus, the line round the chosen thing, and light
// turned into the numbers of a screen.

struct Finish {
    dots: vec4<f32>,      // the window in dots; 1 if the card turns light into numbers itself; how narrow the focus
    outline: vec4<f32>,   // the ink of the line round what is chosen; how many dots wide
    more: vec4<f32>,      // seconds
}
@group(0) @binding(0) var<uniform> finish: Finish;
@group(0) @binding(1) var picture: texture_2d<f32>;
@group(0) @binding(2) var chosen: texture_2d<f32>;
@group(0) @binding(3) var even: sampler;

struct Out { @builtin(position) spot: vec4<f32>, @location(0) uv: vec2<f32> }

@vertex
fn whole(@builtin(vertex_index) i: u32) -> Out {
    var out: Out;
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    out.spot = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
    out.uv = vec2<f32>(p.x, 1.0 - p.y);
    return out;
}

const TURN: f32 = 2.39996323;

// As a photograph of a model shows it: sharp where one looks, soft before and behind.
fn narrow(uv: vec2<f32>) -> vec3<f32> {
    let here = textureSampleLevel(picture, even, uv, 0.0);
    let most = finish.dots.w * finish.dots.y / 1080.0 * 11.0;
    let own = abs(here.a) * most;
    var sum = here.rgb;
    var all = 1.0;
    for (var i: i32 = 1; i < 40; i = i + 1) {
        let r = sqrt(f32(i) / 40.0) * most;
        let t = f32(i) * TURN;
        let c = textureSampleLevel(picture, even, uv + vec2<f32>(cos(t), sin(t)) * r / finish.dots.xy, 0.0);
        // Something sharp does not smear over what is soft beside it, unless it is nearer.
        let spreads = select(min(abs(c.a), abs(here.a)), abs(c.a), c.a < 0.0) * most;
        let w = smoothstep(r - 1.0, r + 1.0, spreads);
        sum = sum + c.rgb * w;
        all = all + w;
    }
    return mix(here.rgb, sum / all, smoothstep(0.3, 1.2, max(own, all * 0.08)));
}

fn ring(uv: vec2<f32>) -> f32 {
    let inside = textureSampleLevel(chosen, even, uv, 0.0).r;
    var most = 0.0;
    for (var i: i32 = 0; i < 16; i = i + 1) {
        let t = f32(i) * 0.3926991;
        let r = select(finish.outline.w, finish.outline.w * 0.55, i % 2 == 1);
        most = max(most, textureSampleLevel(chosen, even, uv + vec2<f32>(cos(t), sin(t)) * r / finish.dots.xy, 0.0).r);
    }
    return clamp(most - inside, 0.0, 1.0);
}

fn written(c: vec3<f32>) -> vec3<f32> {
    let low = c * 12.92;
    let high = 1.055 * pow(max(c, vec3<f32>(0.0031308)), vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(high, low, c < vec3<f32>(0.0031308));
}

@fragment
fn paint(in: Out) -> @location(0) vec4<f32> {
    var col: vec3<f32>;
    if (finish.dots.w > 0.0) { col = narrow(in.uv); }
    else { col = textureSampleLevel(picture, even, in.uv, 0.0).rgb; }

    // What is brighter than a screen can show goes softly toward white, and everything
    // below that is left just as it was painted.
    let over = max(col - 0.8, vec3<f32>(0.0));
    col = min(col, vec3<f32>(0.8)) + 0.2 * (1.0 - exp(-over / 0.2));

    if (finish.outline.w > 0.0) { col = mix(col, finish.outline.rgb, ring(in.uv)); }

    if (finish.dots.z > 0.5) { return vec4<f32>(col, 1.0); }
    // A trace of grain, or a clear sky would show steps.
    let q = vec2<u32>(in.spot.xy);
    let g = f32(((q.x * 0x9E3779B1u) ^ (q.y * 0x85EBCA77u)) >> 24u) / 255.0 - 0.5;
    return vec4<f32>(written(col) + g / 255.0, 1.0);
}
