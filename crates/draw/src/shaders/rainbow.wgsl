// A rainbow. Each drop that the sun shines on sends its colours back about the way the light came: red at 42 degrees round the
// point where one's own shadow falls, violet at 40. From high up one sees more of it than half. Ten degrees further out stands a second,
// fainter, with its colours the other way round, and between the two the sky is a little darker.

struct Out { @builtin(position) spot: vec4<f32>, @location(0) at: vec2<f32> }

@vertex
fn whole(@builtin(vertex_index) i: u32) -> Out {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    return Out(vec4<f32>(p, 0.0, 1.0), p);
}

fn hump(x: f32, at: f32, wide: f32) -> f32 { let t = (x - at) / wide; return exp(-t * t); }

// From violet, 0, to red, 1.
fn colours(t: f32) -> vec3<f32> {
    let pure = vec3<f32>(hump(t, 0.88, 0.26) + 0.35 * hump(t, 0.02, 0.12), hump(t, 0.56, 0.22), hump(t, 0.22, 0.20));
    // The sun is no point, and neighbouring colours run into one another: pale, and never as bright as paint.
    return mix(pure, vec3<f32>(dot(pure, vec3<f32>(0.3, 0.5, 0.2))), 0.3) * smoothstep(-0.25, 0.25, t) * (1.0 - smoothstep(0.8, 1.25, t));
}

@fragment
fn paint(in: Out) -> @location(0) vec4<f32> {
    let way = normalize(scene.ahead.xyz + scene.right.xyz * in.at.x + scene.up.xyz * in.at.y);
    let off = degrees(acos(clamp(dot(way, -scene.sun.xyz), -1.0, 1.0)));
    // As wide as it is, and half as wide again, for one sees it on a screen and not over half the sky.
    let first = colours((off - 39.6) / 3.0);
    let second = colours((54.6 - off) / 4.2) * 0.32;
    // Within the bow the sky is lighter.
    let inside = 0.05 * (1.0 - smoothstep(36.0, 40.0, off));
    // Few drops hang before what lies close under the eye.
    let down = 1.0 - 0.85 * smoothstep(0.02, 0.45, -way.y);
    return vec4<f32>((first + second + inside) * 0.19 * scene.dusk.w * down * scene.sunlight.rgb, 0.0);
}
