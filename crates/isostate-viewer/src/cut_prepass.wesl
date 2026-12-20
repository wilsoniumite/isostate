// The depth, normals and shadows of what the cut takes away (cut.rs): what the
// main pass does not draw is not here either, or the ground behind the cut
// would be hidden by it and shaded as if it stood. The rest is Bevy's own
// prepass for a solid surface, as tree_fade_prepass.wesl has it. The ground,
// what is built, the rivers and the smoke share it.

import bevy_pbr::prepass::io::{VertexOutput, FragmentOutput};
import bevy_pbr::prepass::bindings as prepass_bindings;
import bevy_pbr::render::mesh_view_bindings::view;

// cut.rs Cut::uniform: the plane's normal across the map in x and y, where it stands in z, 1 in
// w while the land is cut
@group(constants::MATERIAL_BIND_GROUP) @binding(130) var<uniform> cut_plane: vec4<f32>;

// Whether a spot is on the side the cut takes away.
fn cut_away(p: vec3<f32>) -> bool {
    return cut_plane.w > 0.5 && dot(p.xz, cut_plane.xy) > cut_plane.z;
}

@if(PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    if (cut_away(in.world_position.xyz)) {
        discard;
    }
    var out: FragmentOutput;
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
@if(NORMAL_PREPASS) {
    let n = normalize(in.world_normal);
    out.normal = vec4<f32>(select(-n, n, is_front) * 0.5 + vec3<f32>(0.5), 1.0);
}
@if(MOTION_VECTOR_PREPASS) {
    let clip_t = view.unjittered_clip_from_world * in.world_position;
    let before_t = prepass_bindings::previous_view_uniforms.unjittered_clip_from_world * in.previous_world_position;
    out.motion_vector = (clip_t.xy / clip_t.w - before_t.xy / before_t.w) * vec2<f32>(0.5, -0.5);
}
    return out;
}
// (a pass that writes nothing but depth, as the shadows' does, still goes by the cut)
@else
@fragment
fn fragment(in: VertexOutput) {
    if (cut_away(in.world_position.xyz)) {
        discard;
    }
}
