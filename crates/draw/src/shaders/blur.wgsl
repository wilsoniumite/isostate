// Smooths a map of figures along one direction, so that no border between two tracts is seen.
// It is drawn twice, across and down.

struct Smooth { step: vec4<f32> }
@group(0) @binding(0) var<uniform> smoothing: Smooth;
@group(0) @binding(1) var figures: texture_2d<f32>;
@group(0) @binding(2) var values: texture_2d<f32>;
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

struct Maps { @location(0) figure: vec4<f32>, @location(1) value: vec4<f32> }

@fragment
fn soften(in: Out) -> Maps {
    var out: Maps;
    out.figure = vec4<f32>(0.0);
    out.value = vec4<f32>(0.0);
    var all = 0.0;
    for (var k: i32 = -9; k <= 9; k = k + 1) {
        let t = f32(k) / 9.0;
        let w = exp(-t * t * 3.2);
        let uv = in.uv + smoothing.step.xy * t;
        out.figure = out.figure + textureSampleLevel(figures, even, uv, 0.0) * w;
        out.value = out.value + textureSampleLevel(values, even, uv, 0.0) * w;
        all = all + w;
    }
    out.figure = out.figure / all;
    out.value = out.value / all;
    return out;
}
