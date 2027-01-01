// The weather of the last week or month and that of the next, mixed into the one that everything looks up.

struct How { last: vec4<f32> }
@group(0) @binding(0) var<uniform> how: How;
@group(0) @binding(1) var both: texture_2d_array<f32>;

@vertex
fn whole(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0, 0.0, 1.0);
}

struct Out { @location(0) a: vec4<f32>, @location(1) b: vec4<f32>, @location(2) c: vec4<f32> }

fn mixed(at: vec2<i32>, layer: i32) -> vec4<f32> {
    return mix(textureLoad(both, at, layer, 0), textureLoad(both, at, layer + 3, 0), how.last.x);
}

@fragment
fn mix_both(@builtin(position) spot: vec4<f32>) -> Out {
    let at = vec2<i32>(spot.xy);
    return Out(mixed(at, 0), mixed(at, 1), mixed(at, 2));
}
