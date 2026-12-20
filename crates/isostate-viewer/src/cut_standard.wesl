// Bevy's StandardMaterial with one thing first: nothing is drawn on the side the
// cut takes away (cut.rs). The rivers and the smoke are drawn in it; their depth
// and shadows go by the same rule (cut_prepass.wesl).

import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

// cut.rs Cut::uniform: the plane's normal across the map in x and y, where it stands in z, 1 in
// w while the land is cut
@group(constants::MATERIAL_BIND_GROUP) @binding(130) var<uniform> cut_plane: vec4<f32>;

// Whether a spot is on the side the cut takes away.
fn cut_away(p: vec3<f32>) -> bool {
    return cut_plane.w > 0.5 && dot(p.xz, cut_plane.xy) > cut_plane.z;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    if (cut_away(in.world_position.xyz)) {
        discard;
    }
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
