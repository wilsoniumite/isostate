// The sea's surface, and the lakes' (terrain.rs, `spawn_sea`). It knows how
// deep the water is under every pixel, from the ground's own heightfield and
// the water's own level, so the colour runs from clear turquoise over the
// shallows to dark blue far out, and surf runs in to the shore: a line of foam
// at the water's edge and bands of it that roll in and fade. Along every shore,
// a band of stylised white froth, and out on the open water a few whitecaps,
// both stepping through three states, a flip-book of the water's movement, and
// sized to the pixel so they are seen from far off (Lexi 95: "Water often
// looks like it's just not even there ... add stylised white froth with a
// simple two or three state animation"). Small ripples move over it. Light,
// shadows and haze are Bevy's, as for any StandardMaterial.
//
// On the new land the sea's shore is not where the ground's mesh crosses the
// tide but a smooth line worked out finer than the mesh (newland/shore.rs,
// Lexi's question after her note 100, on the inlets "still off and angular in
// places, and the land bridges where the generation says there should be a
// waterway"): none of the sea is drawn on its land side, and the foam runs
// along it. Where it lies over ground the mesh has above the tide, the ground
// paints the water (terrain.wesl), and the foam and the froth there by the same
// functions as here, `edge_foam` and `froth_at`, word for word.

import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::globals,
};

// terrain.rs SeaParams
struct SeaParams {
    // the heightfield's size in vertices, and vertices per cell
    grid_w: f32,
    grid_h: f32,
    res: f32,
    // phase of the year
    season: f32,
    // how many times deeper the water reads than the ground says (1 for the sea, more for a lake)
    depth_scale: f32,
    // the water's colour multiplied by tint.rgb, as much as tint.w (a lake in winter)
    tint: vec4<f32>,
    // 1 for the one ground's water, which carries its own depth and span at every vertex (`own`)
    own_depth: f32,
    // 1 for the sea of the new land, its shore drawn smooth from `shore`; 0 for a lake
    shore: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> sea: SeaParams;

// cut.rs Cut::uniform: the plane's normal across the map in x and y, where it stands in z, 1 in
// w while the land is cut
@group(constants::MATERIAL_BIND_GROUP) @binding(130) var<uniform> cut_plane: vec4<f32>;

// Whether a spot is on the side the cut takes away.
fn cut_away(p: vec3<f32>) -> bool {
    return cut_plane.w > 0.5 && dot(p.xz, cut_plane.xy) > cut_plane.z;
}
// the ground's height at every vertex
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var heights: texture_2d<f32>;

// The water's colours, from the look file (look.rs Sea, in the same order), in sRGB.
struct SeaPaint {
    shallows: vec4<f32>,
    shelf: vec4<f32>,
    deep: vec4<f32>,
    open: vec4<f32>,
    foam: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(102) var<uniform> paint: SeaPaint;
// the sea's shore drawn smooth, sixteen texels to a cell (terrain.rs shore_image)
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var shore_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var shore_sampler: sampler;

// How the water moves and froths and how clear it is, from the look file (look.rs WaterSurface, in
// the same order), and the clock it moves by: the game's below nought, or a moment it stands at.
struct WaterSurface {
    steps_per_second: f32,
    froth_grain: f32,
    froth_threshold: f32,
    froth_far: f32,
    froth_white: f32,
    froth_band: f32,
    froth_band_most: f32,
    caps_grain: f32,
    caps_threshold: f32,
    caps_white: f32,
    surf_speed: f32,
    surf_spacing: f32,
    surf_white: f32,
    ripple_grain: f32,
    ripple_speed: f32,
    ripple_strength: f32,
    opacity_shallows: f32,
    opacity_deep: f32,
    clock: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(105) var<uniform> surface: WaterSurface;

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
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
    return (a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy) * 2.0 - 1.0;
}

// The ground under the water, as the terrain mesh has it. Off the map the floor goes on from the
// map's edge and falls to the deep floor over six cells as the ground beyond the map does
// (terrain.rs `apron_height`), so the water's colour has no step along the edge.
fn ground_at(p: vec2<f32>) -> f32 {
    let raw = p * sea.res;
    let g = clamp(raw, vec2<f32>(0.0), vec2<f32>(sea.grid_w - 1.001, sea.grid_h - 1.001));
    let off = length(raw - g) / sea.res;
    let i = vec2<i32>(floor(g));
    let f = g - floor(g);
    let a = textureLoad(heights, i, 0).x;
    let b = textureLoad(heights, i + vec2<i32>(1, 0), 0).x;
    let c = textureLoad(heights, i + vec2<i32>(0, 1), 0).x;
    let d = textureLoad(heights, i + vec2<i32>(1, 1), 0).x;
    let here = mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
    if (off <= 0.0) {
        return here;
    }
    let wet = min(here, -0.02);
    let t = clamp(off / 6.0, 0.0, 1.0);
    let steep = 1.0 - smoothstep(0.1, 0.5, -wet);
    let fall = mix(smoothstep(0.0, 1.0, t), 1.0 - (1.0 - t) * (1.0 - t), steep);
    return mix(wet, -1.15, fall) + (here - wet) * (1.0 - smoothstep(0.0, 0.3, off));
}

// How far a spot is from the sea's smooth shore, in cells: more than nought on the land, less in
// the sea, as far as half a cell either way (newland/shore.rs SPAN).
// Beyond the map, the sea (as `Shore::at` has it): the field read at the edge would go on out
// to the world's end, and land at the edge would leave a band of no water to it (Lexi 122);
// the shore of land at the edge is a quarter of a cell out.
fn shore_at(p: vec2<f32>) -> f32 {
    return shore_of(p, shore_texel(p));
}

// The same, from the shore's texel at the spot as `shore_texel` reads it.
fn shore_of(p: vec2<f32>, t: vec4<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(shore_tex));
    let q = p * 16.0;
    let off = length(max(max(-q, q - size), vec2<f32>(0.0))) / 16.0;
    let s = (t.x * 2.0 - 1.0) * 0.5;
    return clamp(s - 2.0 * off, -0.5, 0.5);
}

// The shore's texture at a spot, read between its texels on a smooth curve (a cubic B-spline, from
// four reads each between four texels), so that a shore a few texels across, a rock's, is round and
// not a polygon (Lexi 120): x the distance as `Shore::texels` packs it, y how near narrow water, z
// the ground as drawn smoothed (`Shore::rise`).
fn shore_texel(p: vec2<f32>) -> vec4<f32> {
    let size = vec2<f32>(textureDimensions(shore_tex));
    let q = p * 16.0 - 0.5;
    let i = floor(q);
    let f = q - i;
    let f2 = f * f;
    let f3 = f2 * f;
    let w0 = (1.0 - 3.0 * f + 3.0 * f2 - f3) / 6.0;
    let w1 = (4.0 - 6.0 * f2 + 3.0 * f3) / 6.0;
    let w2 = (1.0 + 3.0 * f + 3.0 * f2 - 3.0 * f3) / 6.0;
    let w3 = f3 / 6.0;
    let g0 = w0 + w1;
    let g1 = w2 + w3;
    let lo = (i - 0.5 + w1 / g0) / size;
    let hi = (i + 1.5 + w3 / g1) / size;
    let a = textureSampleLevel(shore_tex, shore_sampler, vec2<f32>(lo.x, lo.y), 0.0);
    let b = textureSampleLevel(shore_tex, shore_sampler, vec2<f32>(hi.x, lo.y), 0.0);
    let c = textureSampleLevel(shore_tex, shore_sampler, vec2<f32>(lo.x, hi.y), 0.0);
    let d = textureSampleLevel(shore_tex, shore_sampler, vec2<f32>(hi.x, hi.y), 0.0);
    return g0.y * (g0.x * a + g1.x * b) + g1.y * (g0.x * c + g1.x * d);
}

// The line of foam at the water's edge, `out` cells out from the shore, a pixel `foot` wide.
fn edge_foam(p: vec2<f32>, out: f32, foot: f32, t: f32) -> f32 {
    let breakup = 0.5 + 0.5 * vnoise(p.x * 9.0 + t * 0.05, p.y * 9.0, 7);
    let edge = 1.0 - smoothstep(0.0, 0.01 + 0.6 * foot, out);
    return edge * (0.55 + 0.45 * breakup);
}

// The stylised froth: blobs of a noise in one of three states, stepping on a little more than once
// a second. They are of one size on the water, some 60 m across, wherever and however steeply it is
// seen, and their edges are about a pixel soft (Lexi 103: "The animated water is too pixelated,
// and the shimmer from far away view doesn't blend nicely with it (it also distractingly depends on
// viewing angle)"); a second layer, finer and turned, keeps them from being square. As a pixel comes
// to cover more of the water than a layer can be drawn in, the layer fades to what it is on the
// whole: the fine one first, then the blobs into a still wash as white as they are on the whole
// (`froth_far`), so the froth near and the froth far meet with no seam. The numbers are the look's
// (`surface`).
fn froth_at(p: vec2<f32>, foot: f32, t: f32) -> f32 {
    let state = floor(fract(t * surface.steps_per_second / 3.0) * 3.0);
    let grain = surface.froth_grain;
    let turned = vec2<f32>(p.x * 0.8 - p.y * 0.6, p.x * 0.6 + p.y * 0.8) * (grain * 2.3);
    let fine = 1.0 - smoothstep(0.25, 0.6, foot * grain * 2.3);
    let blob = 0.7 * vnoise(p.x * grain + state * 17.31, p.y * grain - state * 9.17, 23) + 0.3 * fine * vnoise(turned.x - state * 5.1, turned.y + state * 3.7, 31);
    let soft = 0.01 + 0.7 * grain * foot;
    let far = smoothstep(0.25, 0.6, foot * grain);
    let edge = surface.froth_threshold;
    return mix(smoothstep(edge - soft, edge + soft, blob), surface.froth_far, far);
}

// The one ground's water (newland/one_ground.rs, terrain.rs `one_water`): the rivers, the lakes and
// their joins with the sea as one mesh, every vertex carrying the depth its colour reads (x: its
// own depth over the ground drawn, and by the sea's shore the depth the sea reads there, so the two
// meet in one colour) and its span (y: a river's half width in cells, or 1 for a lake). The rest of
// the water has no such pair, and reads as still water.
fn own(in: VertexOutput) -> vec2<f32> {
    var o = vec2<f32>(0.0, 1.0);
    @if(VERTEX_UVS_A) {
        o = in.uv;
    }
    return o;
}

// How far a river has gone over to the thread the ground draws for it far off (terrain.wesl
// `one_thread`, the same words, so that the two meet with no gap and are never both drawn): none
// while it is wider than about a pixel and a half, all of it once it is narrower than one.
fn to_thread(px: f32, half: f32) -> f32 {
    return smoothstep(0.7, 1.4, px / max(2.0 * half, 1e-5));
}

// How near the rivers' and lakes' water is, from the fourth channel of the one ground's shore (terrain.rs
// `one_shore_image`): 1 in their water, nought 60 m from it and on any other shore. Where a river
// comes into the sea there is no line of foam across its mouth.
fn mouth_at(p: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(shore_tex));
    let inland = 0.125 - 0.25 * textureSampleLevel(shore_tex, shore_sampler, p * 16.0 / size, 0.0).w;
    return 1.0 - smoothstep(0.0, 0.03, inland);
}

// How much of the surf's bands and the froth a spot of the sea has by how far out it is from the
// smooth shore (`s`, in cells, under nought in the sea): all of them to 60 m out and none from
// 120 m. Both are told by the water's depth, and a narrow bay's floor, laid between nodes 500 m
// apart, is drawn under a metre deep from side to side, so such a bay was white across its whole
// width. Waves break on a shore: the white is its rim. (Water with no smooth shore is as it was.)
fn by_shore(s: f32) -> f32 {
    return mix(1.0, 1.0 - smoothstep(0.03, 0.06, -s), sea.shore);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    if (cut_away(in.world_position.xyz)) {
        discard;
    }
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let p = in.world_position.xz;
    let foot = max(length(dpdx(p)), length(dpdy(p)));
    let thin = min(length(dpdx(p)), length(dpdy(p)));
    // (the game's clock, or the moment the water is held at: `--time`)
    let t = select(globals.time, surface.clock, surface.clock >= 0.0);
    // the sea's smooth shore, and how far it moves across a pixel (for its edge, not jagged)
    let st = shore_texel(p);
    let s = shore_of(p, st);
    let sw = max(fwidth(s), 1e-5);
    // near it, the ground under the water as drawn smoothed alike every way round (`Shore::rise`),
    // as the ground paints its bed there (terrain.wesl), not the mesh's own triangles: a rock's
    // shallows were a square (Lexi 120)
    let by_rise = sea.shore * (1.0 - smoothstep(0.3, 0.48, abs(s)));
    // (from the water's own level: nought for the sea, a lake's for a lake)
    // The water far off (Lexi 100: "Give water its own LOD, when zoomed out it has similar weird
    // flickering and pixelation like the forests did"): `far` rises as a pixel comes to cover more
    // of the map than the froth's blobs and the shelf's steps can be drawn in. The depth is then
    // the average of five spots across the pixel, not one, so the colours do not crawl.
    let far = smoothstep(0.009, 0.025, foot);
    let here = max(in.world_position.y - mix(ground_at(p), st.z, by_rise), 0.0);
    var depth = here;
    if (far > 0.0 && sea.own_depth == 0.0) {
        let o = 0.35 * foot;
        let around = 0.2 * (here
            + max(in.world_position.y - ground_at(p + vec2<f32>(o, 0.0)), 0.0)
            + max(in.world_position.y - ground_at(p - vec2<f32>(o, 0.0)), 0.0)
            + max(in.world_position.y - ground_at(p + vec2<f32>(0.0, o)), 0.0)
            + max(in.world_position.y - ground_at(p - vec2<f32>(0.0, o)), 0.0));
        depth = mix(here, around, far);
    }
    depth *= sea.depth_scale;
    // the one ground's water reads its own depth and span; a river has no surf, foam or froth
    // (`still`), and fades into its thread when it is too narrow to draw (`gone`); the sea has no
    // foam across a river's mouth (`mouth`)
    var still = 1.0;
    var gone = 0.0;
    var mouth = 0.0;
    if (sea.own_depth > 0.0) {
        let o = own(in);
        depth = o.x;
        still = smoothstep(0.08, 0.3, o.y);
        gone = to_thread(sqrt(foot * thin), o.y);
    } else if (sea.shore > 0.0) {
        mouth = mouth_at(p);
    }

    // clear over the sand, green-blue over the shelf, dark blue far out
    let k1 = smoothstep(0.0, 0.07, depth);
    let k2 = smoothstep(0.05, 0.5, depth);
    let k3 = smoothstep(0.4, 1.1, depth);
    var col = mix(paint.shallows.rgb, paint.shelf.rgb, k1);
    col = mix(col, paint.deep.rgb, k2);
    col = mix(col, paint.open.rgb, k3);
    // (the shallows less clear than they were, so the water reads as water over them)
    var alpha = mix(surface.opacity_shallows, surface.opacity_deep, smoothstep(0.0, 0.3, depth));

    // surf: a line of foam at the edge, and bands rolling in over the
    // shallows, broken up so they never make a perfect ring; gone before they
    // are smaller than a pixel
    let breakup = 0.5 + 0.5 * vnoise(p.x * 9.0 + t * 0.05, p.y * 9.0, 7);
    var edge = (1.0 - smoothstep(0.0, 0.006 + 0.6 * foot, depth)) * (0.55 + 0.45 * breakup);
    if (sea.shore > 0.0) {
        // (on the new land the edge is the smooth shore's, not the mesh's)
        edge = edge_foam(p, max(-s, 0.0), foot, t);
    }
    edge *= still * (1.0 - mouth);
    let roll = fract(depth * surface.surf_spacing - t * surface.surf_speed + 0.35 * vnoise(p.x * 2.0, p.y * 2.0, 5));
    let near = by_shore(s);
    let bands = smoothstep(0.82, 0.97, roll) * (1.0 - smoothstep(0.004, 0.05, depth)) * smoothstep(0.25, 0.75, breakup) * still * near;
    let fine = 1.0 - smoothstep(0.004, 0.02, foot);
    let foam = clamp(edge + surface.surf_white * bands * fine, 0.0, 1.0);
    col = mix(col, paint.foam.rgb, foam);
    alpha = max(alpha, foam * 0.95);

    // stylised froth along the shore (`froth_at`), and a few whitecaps on the open water, in the
    // same three states
    let state = floor(fract(t * surface.steps_per_second / 3.0) * 3.0);
    let px = max(foot, 0.0005);
    // (the band no wider than the shallows next the shore however far off, so a wide shallow bay
    // is not all froth; on the new land it runs right up to the smooth shore, and on over the
    // water the ground paints, where the mesh is above the tide)
    let shore_w = min(surface.froth_band + 1.2 * px, surface.froth_band_most);
    let in_band = (1.0 - smoothstep(0.45 * shore_w, shore_w, depth)) * max(step(0.0005, depth), sea.shore) * still * near;
    let froth = froth_at(p, foot, t) * in_band;
    // (the whitecaps are flecks of the froth's kind, not dashes: a noise of two layers, as the
    // froth's, of one size on the water, its peaks some 40 m across and a pixel soft, on a fiftieth
    // of the open water; as they come to be too small to be drawn they fade to what they are on the
    // whole, two hundredths, which is next to nothing: far off they would be a speckle)
    // (the look's `caps_grain` across, and a third more along; the finer layer 2.6 times as fine)
    let cg = surface.caps_grain;
    let cap_turned = vec2<f32>(p.x * 0.6 + p.y * 0.8, p.y * 0.6 - p.x * 0.8) * (cg * 2.6);
    let cap_fine = 1.0 - smoothstep(0.25, 0.6, foot * cg * 2.6);
    let cap = 0.75 * vnoise(p.x * cg + state * 31.7, p.y * cg * 1.3 - state * 5.3, 29) + 0.25 * cap_fine * vnoise(cap_turned.x + state * 2.9, cap_turned.y - state * 7.1, 37);
    let cap_soft = 0.01 + 0.65 * cg * foot;
    let ct = surface.caps_threshold;
    let caps = smoothstep(ct - cap_soft, ct + cap_soft, cap) * smoothstep(0.12, 0.35, depth) * surface.caps_white * (1.0 - smoothstep(0.25, 0.6, foot * cg * 2.0)) * still;
    let white = clamp(max(froth * surface.froth_white, caps), 0.0, 1.0);
    col = mix(col, paint.foam.rgb, white);
    alpha = max(alpha, white * 0.95);

    // a lake goes to steel with the rivers in the depth of winter
    col = col * mix(vec3<f32>(1.0), sea.tint.rgb, sea.tint.w);

    // ripples: the surface's normal wobbles a little, so the sun glints
    // (two layers, the second 47/22 as fine, each drifting at a pace of its own times the look's speed)
    let rg = surface.ripple_grain;
    let rg2 = rg * (47.0 / 22.0);
    let tr = t * surface.ripple_speed;
    let rx = vnoise(p.x * rg + tr * 0.35, p.y * rg - tr * 0.2, 11) + 0.5 * vnoise(p.x * rg2 - tr * 0.5, p.y * rg2 + tr * 0.3, 13);
    let rz = vnoise(p.x * rg - tr * 0.25, p.y * rg + tr * 0.3, 17) + 0.5 * vnoise(p.x * rg2 + tr * 0.4, p.y * rg2 - tr * 0.45, 19);
    let calm = 1.0 - smoothstep(0.003, 0.012, foot);
    pbr_input.N = normalize(pbr_input.N + vec3<f32>(rx, 0.0, rz) * surface.ripple_strength * calm);

    // none of the sea on the land's side of its smooth shore
    alpha *= mix(1.0, clamp(-s / sw + 0.5, 0.0, 1.0), sea.shore);
    // and none of a river too narrow to draw, whose thread the ground draws instead
    alpha *= 1.0 - gone;

    pbr_input.material.base_color = vec4<f32>(srgb_to_linear(col), alpha);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
