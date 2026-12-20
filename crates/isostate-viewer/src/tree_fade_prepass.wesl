// The trees' depth, normals and shadows: what tree_fade.wesl does not draw is
// not here either, or the ground behind a tree gone would be hidden by it and
// shaded as if it stood (tree_fade.rs). The rest is Bevy's own prepass for a
// solid surface: the depth, the normal for the shading that reads it, and,
// where the camera smooths over frames (look.toml [ambient_occlusion]
// temporal), how far the spot moved on the screen since the frame before.

import bevy_pbr::prepass::io::{VertexOutput, FragmentOutput};
import bevy_pbr::prepass::bindings as prepass_bindings;
import bevy_pbr::render::mesh_view_bindings::view;

// tree_fade.rs FadeParams
struct FadeParams {
    // xyz: where the main camera stands; w: how wide a pixel is on the map for each cell of
    // distance from it (0 while there is no camera)
    camera: vec4<f32>,
    // x, y: how wide a pixel is where the trees begin to go and where they are gone; z: the
    // noise's cells to a cell of the map
    band: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> fade: FadeParams;

// cut.rs Cut::uniform: the plane's normal across the map in x and y, where it stands in z, 1 in
// w while the land is cut
@group(constants::MATERIAL_BIND_GROUP) @binding(130) var<uniform> cut_plane: vec4<f32>;

// Whether a spot is on the side the cut takes away.
fn cut_away(p: vec3<f32>) -> bool {
    return cut_plane.w > 0.5 && dot(p.xz, cut_plane.xy) > cut_plane.z;
}

fn hash2(x: i32, y: i32, s: i32) -> f32 {
    var h = (bitcast<u32>(x) * 374761393u) ^ (bitcast<u32>(y) * 668265263u) ^ (bitcast<u32>(s) * 1442695041u);
    h = (h ^ (h >> 13u)) * 1274126177u;
    h = h ^ (h >> 16u);
    return f32(h) / 4294967295.0;
}

fn vnoise(x: f32, y: f32, s: i32) -> f32 {
    let fx = floor(x);
    let fy = floor(y);
    let tx = x - fx;
    let ty = y - fy;
    let ix = i32(fx);
    let iy = i32(fy);
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sy = ty * ty * (3.0 - 2.0 * ty);
    let a = hash2(ix, iy, s);
    let b = hash2(ix + 1, iy, s);
    let c = hash2(ix, iy + 1, s);
    let d = hash2(ix + 1, iy + 1, s);
    return mix(mix(a, b, sx), mix(c, d, sx), sy);
}

// Whether the tree here is gone: `p` the spot on it, `frag` the pixel. As a tree
// comes down from three pixels across to one it goes, a patch of the wood at a
// time by a slow noise over the map, with a little of the pixel's own noise
// (interleaved gradient noise) to soften each patch's edge.
fn faded(p: vec3<f32>, frag: vec2<f32>) -> bool {
    if (fade.camera.w <= 0.0) {
        return false;
    }
    let px = distance(p, fade.camera.xyz) * fade.camera.w;
    let f = smoothstep(fade.band.x, fade.band.y, px);
    if (f <= 0.0) {
        return false;
    }
    let clump = vnoise(p.x * fade.band.z, p.z * fade.band.z, 86);
    let grain = fract(52.9829189 * fract(dot(frag, vec2<f32>(0.06711056, 0.00583715))));
    return f > 0.04 + 0.92 * (0.75 * clump + 0.25 * grain);
}

@if(PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    if (faded(in.world_position.xyz, in.position.xy) || cut_away(in.world_position.xyz)) {
        discard;
    }
    var out: FragmentOutput;
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
@if(NORMAL_PREPASS) {
    let n = normalize(in.world_normal);
    out.normal = vec4<f32>(select(-n, n, is_front) * 0.5 + vec3<f32>(0.5), 1.0);
}
// as Bevy's own prepass works it out: a tree stands still, but the camera moves, and a
// nought here would leave the trees smeared behind it
@if(MOTION_VECTOR_PREPASS) {
    let clip_t = view.unjittered_clip_from_world * in.world_position;
    let before_t = prepass_bindings::previous_view_uniforms.unjittered_clip_from_world * in.previous_world_position;
    out.motion_vector = (clip_t.xy / clip_t.w - before_t.xy / before_t.w) * vec2<f32>(0.5, -0.5);
}
    return out;
}
// (a pass that writes nothing but depth, as the shadows' does, still goes by the rule)
@else
@fragment
fn fragment(in: VertexOutput) {
    if (faded(in.world_position.xyz, in.position.xy) || cut_away(in.world_position.xyz)) {
        discard;
    }
}
