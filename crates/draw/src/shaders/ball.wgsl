// The planet, as a ball in the dark or as a flat map. Kilometres, measured from the eye.

struct Globe {
    to_window: mat4x4<f32>,
    middle: vec4<f32>,    // of the ball; its size
    sun: vec4<f32>,       // 1 for a flat map
    ahead: vec4<f32>,     // the nearest that is drawn
    right: vec4<f32>,     // as long as half the window at a distance of one
    up: vec4<f32>,
    dots: vec4<f32>,      // the window in dots, dots to a point, dots a kilometre takes at a distance of one
}
@group(0) @binding(0) var<uniform> globe: Globe;

struct In {
    @location(0) at: vec3<f32>,
    @location(1) face: vec4<f32>,
    @location(2) ink: vec4<f32>,    // as written on a page; 1 for water
}
// At the rim a triangle covers only a corner of a dot. What it is told there is taken where it covers it (`centroid`):
// in the middle of the dot, beyond its corners, an ink would be drawn out into black or yellow.
struct Out {
    @builtin(position) spot: vec4<f32>,
    @location(0) @interpolate(perspective, centroid) rel: vec3<f32>,
    @location(1) @interpolate(perspective, centroid) up: vec3<f32>,
    @location(2) @interpolate(perspective, centroid) ink: vec4<f32>,
}

fn to_light(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c < vec3<f32>(0.04045));
}

// The flat map is drawn three times side by side, each once round the planet from the next, so
// that whoever looks at its edge sees what lies beyond. The ball is drawn once.
@vertex
fn stand(in: In, @builtin(instance_index) copy: u32) -> Out {
    var out: Out;
    let round = select(0.0, (f32(copy) - 1.0) * 6.2831853 * globe.middle.w, globe.sun.w > 0.5);
    let rel = in.at + globe.middle.xyz + vec3<f32>(round, 0.0, 0.0);
    out.spot = globe.to_window * vec4<f32>(rel, 1.0);
    out.rel = rel;
    out.up = in.face.xyz;
    out.ink = vec4<f32>(to_light(in.ink.rgb), in.ink.a);
    return out;
}

@fragment
fn paint(in: Out) -> @location(0) vec4<f32> {
    let n = normalize(in.up);
    let eye = normalize(in.rel);
    // The same warm sun and cool sky as over the region.
    let sun = max(dot(n, globe.sun.xyz), 0.0);
    var light = vec3<f32>(1.0, 0.95, 0.86) * sun * 0.92 + vec3<f32>(0.60, 0.70, 0.86) * 0.36;
    var col = in.ink.rgb * light;
    if (globe.sun.w < 0.5) {
        let out_way = normalize(in.rel - globe.middle.xyz);
        // Toward its edge one looks through more and more air.
        let edge = pow(1.0 - clamp(-dot(eye, out_way), 0.0, 1.0), 3.0);
        let day = smoothstep(-0.25, 0.35, dot(out_way, globe.sun.xyz));
        col = mix(col, vec3<f32>(0.42, 0.62, 0.86) * (0.15 + 0.85 * day), edge * 0.55);
        // The sun on the sea.
        let shine = pow(max(dot(reflect(eye, out_way), globe.sun.xyz), 0.0), 26.0);
        col = col + vec3<f32>(1.0, 0.95, 0.85) * shine * 0.10 * in.ink.a;
    }
    return vec4<f32>(col, 0.0);
}

// ---------------------------------------------------------------- the dark round it

struct Whole { @builtin(position) spot: vec4<f32>, @location(0) at: vec2<f32> }

@vertex
fn whole(@builtin(vertex_index) i: u32) -> Whole {
    var out: Whole;
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    out.spot = vec4<f32>(p, 0.0, 1.0);
    out.at = p;
    return out;
}

@fragment
fn paint_dark(in: Whole) -> @location(0) vec4<f32> {
    let way = normalize(globe.ahead.xyz + globe.right.xyz * in.at.x + globe.up.xyz * in.at.y);
    var col = vec3<f32>(0.0035, 0.0045, 0.0085);
    if (globe.sun.w < 0.5) {
        // A thin shell of air shines beyond the edge, most on the side of the sun.
        let along = dot(globe.middle.xyz, way);
        let past = length(globe.middle.xyz - way * along) - globe.middle.w;
        let limb = normalize(way * along - globe.middle.xyz);
        let day = smoothstep(-0.45, 0.6, dot(limb, globe.sun.xyz));
        let air = exp(-max(past, 0.0) / (globe.middle.w * 0.028));
        col = col + vec3<f32>(0.22, 0.42, 0.75) * air * (0.06 + 0.6 * day);
    }
    return vec4<f32>(col, 0.0);
}

// ---------------------------------------------------------------- rivers and the frame

struct Thread {
    @location(0) a: vec4<f32>,       // where it begins; how wide it is there, in kilometres
    @location(1) b: vec4<f32>,
    @location(2) ink: vec4<f32>,     // and the fewest dots it is drawn wide
}
struct ThreadOut {
    @builtin(position) spot: vec4<f32>,
    @location(0) across: f32,
    @location(1) half: f32,
    @location(2) ink: vec3<f32>,
}

@vertex
fn draw_thread(@builtin(vertex_index) v: u32, in: Thread) -> ThreadOut {
    var out: ThreadOut;
    let ra = in.a.xyz + globe.middle.xyz;
    let rb = in.b.xyz + globe.middle.xyz;
    let a = globe.to_window * vec4<f32>(ra, 1.0);
    let b = globe.to_window * vec4<f32>(rb, 1.0);
    if (a.w < globe.ahead.w || b.w < globe.ahead.w) {
        out.spot = vec4<f32>(0.0, 0.0, -1.0, 1.0);
        return out;
    }
    let at_b = v == 1u || v == 2u || v == 4u;
    let right = v == 2u || v == 4u || v == 5u;
    let window = globe.dots.xy * 0.5;
    let da = a.xy / a.w * window;
    let db = b.xy / b.w * window;
    let long = max(length(db - da), 1e-3);
    let way = (db - da) / long;
    let side = vec2<f32>(way.y, -way.x);
    let spot = select(a, b, at_b);
    let wide = select(in.a.w, in.b.w, at_b);
    let half = max(wide * globe.dots.w / spot.w, in.ink.w * globe.dots.z) * 0.5;
    let reach = half + 1.0;
    // A little longer at both ends, so that a bend does not open.
    let on = select(-1.0, 1.0, at_b) * half * 0.6;
    let moved = select(da, db, at_b) + side * reach * select(-1.0, 1.0, right) + way * on;
    out.spot = vec4<f32>(moved / window * spot.w, spot.z * 1.004, spot.w);
    out.across = reach * select(-1.0, 1.0, right);
    out.half = half;
    out.ink = to_light(in.ink.rgb);
    return out;
}

@fragment
fn paint_thread(in: ThreadOut) -> @location(0) vec4<f32> {
    let a = clamp(in.half + 0.5 - abs(in.across), 0.0, 1.0) * clamp(in.half * 2.0, 0.0, 1.0);
    return vec4<f32>(in.ink, a);
}
