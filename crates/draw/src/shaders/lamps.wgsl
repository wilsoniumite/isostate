// Light on the ground round a lamp at night, or the shine of one over a roof, seen from far off. Added to what is there.

// `shines` is 1 for the second of them. That one is no light on anything and is round from wherever one looks.
struct Pool { at: vec3<f32>, wide: f32, ink: vec3<f32>, shines: f32 }
@group(2) @binding(0) var<storage, read> pools: array<Pool>;

struct Out { @builtin(position) spot: vec4<f32>, @location(0) at: vec2<f32>, @location(1) ink: vec3<f32> }

@vertex
fn spread_out(@builtin(vertex_index) v: u32, @builtin(instance_index) k: u32) -> Out {
    var out: Out;
    let p = pools[k];
    let corner = vec2<f32>(f32(v == 1u || v == 2u || v == 4u), f32(v == 2u || v == 4u || v == 5u)) * 2.0 - 1.0;
    let flat = vec3<f32>(corner.x, 0.0, corner.y);
    let facing = normalize(scene.right.xyz) * corner.x + normalize(scene.up.xyz) * corner.y;
    let rel = p.at + select(flat, facing, p.shines > 0.5) * p.wide;
    var spot = look.to_window * vec4<f32>(rel, 1.0);
    // A little toward the eye, so that uneven ground does not swallow it.
    spot.z = spot.z * 1.012;
    out.spot = spot;
    out.at = corner;
    out.ink = p.ink;
    if (behind_cut(rel) < 0.0) { out.spot = vec4<f32>(0.0, 0.0, -1.0, 1.0); }
    return out;
}

@fragment
fn paint(in: Out) -> @location(0) vec4<f32> {
    let off = clamp(1.0 - length(in.at), 0.0, 1.0);
    return vec4<f32>(in.ink * off * off * 0.55, 0.0);
}
