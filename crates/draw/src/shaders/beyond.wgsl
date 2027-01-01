// What lies behind everything: the open sea round the region, like a model on a table, and
// the sky over it. It is drawn last of all solid things, only where nothing else stands.

struct Out { @builtin(position) spot: vec4<f32>, @location(0) at: vec2<f32> }

@vertex
fn whole(@builtin(vertex_index) i: u32) -> Out {
    var out: Out;
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    out.spot = vec4<f32>(p, 0.0, 1.0);
    out.at = p;
    return out;
}

struct Drawn { @location(0) colour: vec4<f32>, @builtin(frag_depth) depth: f32 }

// A little under the sea of the patches.
const SEA: f32 = -1.5;

@fragment
fn paint(in: Out) -> Drawn {
    let way = scene.ahead.xyz + scene.right.xyz * in.at.x + scene.up.xyz * in.at.y;
    var out: Drawn;
    let long = length(way);
    let rise = way.y / long;
    // The sky: haze at its foot, a deeper blue higher up.
    let high = scene.haze.rgb * mix(vec3<f32>(0.62, 0.74, 0.92), vec3<f32>(0.35, 0.45, 0.8), scene.sunlight.w);
    var col = mix(air_toward(way), high, smoothstep(0.0, 0.5, rise));
    // Over the place where it went down the red goes over into gold and that into the blue of the evening.
    let toward = max(dot(normalize(way.xz), scene.dusk.xy), 0.0);
    col = mix(col, vec3<f32>(1.0, 0.72, 0.38), scene.dusk.z * toward * 0.55 * smoothstep(0.0, 0.08, rise) * (1.0 - smoothstep(0.08, 0.42, rise)));
    // As far off as the sky, and so behind whatever stands there. A depth of its own would be
    // one for the whole dot, while the land has one for each quarter of it: from high above, low
    // coasts would lie half under the sea.
    out.depth = 0.0;
    var soft = blur_of(way / long * scene.eye.w * 40.0);
    let down = scene.eye.y - SEA * scene.bounce.w;
    if (way.y < -1e-5 && down > 0.0) {
        let t = down / -way.y;
        let rel = way * t;
        if (behind_cut(rel) >= 0.0) {
            let deep = in_the_dark(palette.ground[33].now.rgb);
            // A slow broad swell, so that the open sea is not one flat colour.
            let far = 1.0 - smoothstep(40.0, 200.0, scene.eye.w / 1000.0);
            let s = swell(scene.wind.xy * 0.5 + rel.xz / 10400.0, 32.0);
            // All else as the water of the patches has it (`watered` in `ground.wgsl`), step by step, or one sees where they end.
            let along = 1.0 - clamp(-way.y / long, 0.0, 1.0);
            let sea = mix(deep * (1.0 + 0.06 * (s - 0.5) * far), scene.haze.rgb, pow(along, 5.0) * 0.55) * water_at_night();
            let light = scene.sunlight.rgb * scene.sun.y * mix(under_clouds(rel), 1.0, 0.35) + scene.skylight.rgb;
            col = hazy(sea * light, rel);
            soft = blur_of(rel);
        } else {
            // Before the cut there is nothing: a dark that lets the face stand out.
            col = mix(vec3<f32>(0.115, 0.098, 0.082), vec3<f32>(0.02, 0.022, 0.03), scene.sunlight.w);
        }
    }
    out.colour = vec4<f32>(col, soft);
    return out;
}
