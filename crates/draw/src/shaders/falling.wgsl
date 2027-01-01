// Rain and snow in the air near the eye. The drops hang in a box of the land itself, so they
// do not travel along when the eye moves; what leaves the box on one side comes in again on
// the other.

struct Fall {
    middle: vec4<f32>,   // the box: its middle, measured from the eye, and its side
    slid: vec4<f32>,     // how far everything has fallen, in sides of the box; 1 for snow
    way: vec4<f32>,      // the way a drop falls, and how long its streak is
}
@group(2) @binding(0) var<uniform> fall: Fall;

struct Out {
    @builtin(position) spot: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) strong: f32,
}

@vertex
fn drop_down(@builtin(vertex_index) v: u32, @builtin(instance_index) k: u32) -> Out {
    var out: Out;
    let snow = fall.slid.w > 0.5;
    let own = vec3<f32>(hash_of(k * 3u + 1u), hash_of(k * 3u + 2u), hash_of(k * 3u + 3u));
    var p = own + fall.slid.xyz;
    if (snow) {
        // Flakes wander.
        let t = scene.skylight.w * 0.6283185;
        p = p + vec3<f32>(sin(t + own.y * 40.0), 0.0, cos(t + own.x * 40.0)) * 0.012;
    }
    let side = fall.middle.w;
    let rel = fall.middle.xyz + (fract(p) - 0.5) * side;
    let corner = vec2<f32>(f32(v == 1u || v == 2u || v == 4u), f32(v == 2u || v == 4u || v == 5u)) * 2.0 - 1.0;
    let deep = max(dot(rel, scene.ahead.xyz), scene.ahead.w);
    // As thin as may be without vanishing between two dots.
    let dot_m = deep / scene.drift.z;
    // Its flat side toward the eye wherever it falls: by the way the eye looks, those beside the middle of a steep
    // view were seen edge on.
    let across = normalize(cross(fall.way.xyz, rel) + vec3<f32>(1e-5, 0.0, 0.0));
    var q = rel;
    if (snow) {
        let size = max(0.16 + 0.12 * own.z, dot_m * 1.1);
        q = rel + (normalize(scene.right.xyz) * corner.x + normalize(scene.up.xyz) * corner.y) * size;
    } else {
        q = rel + across * corner.x * max(0.03, dot_m * 0.65) + fall.way.xyz * corner.y * fall.way.w;
    }
    out.spot = look.to_window * vec4<f32>(q, 1.0);
    out.at = corner;
    // It thins out toward the sides of the box, so that no box is seen.
    let off = abs(fract(p) - 0.5) * 2.0;
    out.strong = 1.0 - smoothstep(0.7, 1.0, max(off.x, max(off.y, off.z)));
    if (behind_cut(rel) < 0.0 || rel.y + scene.eye.y < 0.0) { out.strong = 0.0; }
    return out;
}

@fragment
fn paint(in: Out) -> @location(0) vec4<f32> {
    let light = scene.sunlight.rgb * 0.6 + scene.skylight.rgb;
    if (fall.slid.w > 0.5) {
        let round = 1.0 - smoothstep(0.55, 1.0, length(in.at));
        return vec4<f32>(light, round * in.strong * 0.9);
    }
    // The middle of a dot may lie beyond the edge of a streak that is thinner than it: no rain takes light away.
    let thin = max(1.0 - abs(in.at.x), 0.0) * max(1.0 - abs(in.at.y), 0.0);
    return vec4<f32>(light * vec3<f32>(0.80, 0.88, 1.0), thin * in.strong * 0.55);
}
