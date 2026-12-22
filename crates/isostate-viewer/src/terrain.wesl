// The island's ground, worked out per pixel so fields and hedges stay crisp at
// any zoom, while Bevy's lighting, shadows, ambient occlusion and fog work as
// for any StandardMaterial.
//
// The land is divided into fields by the field system of fields.rs, repeated
// here, and every parcel of fields has one class for the year, which world.rs
// decides (year_land) and hands over in a texture with a texel for each
// parcel. So the trees and houses that scatter.rs places by the same table
// stand on matching ground. Where wood, heath and grass meet is finer than a
// parcel: world.rs lays the year's wood and heath out as two smooth fields
// (YearLand::field) in a texture of their own, and a pixel of pasture, wood
// or heath is wood or heath where its field stands above a half
// (world::YearLand::at). What is finer still is worked out here and repeated
// on the CPU: the warp and the fraying of those edges, the summer snow line,
// and the glades in the woods.
//
// From far off the ground is drawn as a map-maker would draw it: the woods by
// their canopy, the relief shaded, the rivers as threads that keep a pixel or
// two of width, the shore ruled with sand.
//
// On the new land the sea's shore is drawn smooth, finer than the mesh
// (newland/shore.rs, sea.wesl): on its land side the ground is land, beach
// first, however low the mesh lies, and on its sea side it is water however
// high: where the mesh is above the tide there the sea's own sheet is under
// the ground, so the ground paints the water itself, in the sea's colours,
// with its foam and froth by the sea's own functions.
//
// Colours are mixed in sRGB, as the old CPU painter did, and turned linear at
// the end.

import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::{view, globals},
};

// How wide a pixel is on the map, in cells, where the trees begin to go and
// where they are gone (tree_fade.rs FADE_FROM and FADE_TO), and the noise they
// go by, its cells to a cell of the map (PATCHES): as they go the ground paints
// the canopy they were, drawn from them (canopy.rs), so that a wood is still a
// wood, of its own trees.
const TREES_GO_FROM: f32 = 0.018;
const TREES_GONE: f32 = 0.04;
const TREE_PATCHES: f32 = 2.0;
// the canopy's texels to a cell (canopy.rs PER_CELL)
const CANOPY_PER_CELL: f32 = 4.0;
// The look's, to change by eye: how light the crowns are far off against their
// own colour (each is lit on one side and shaded on the other, and the lower in
// the shade of the higher), and how much darker the ground between them is in
// their shade, which they cast no more once they have gone.
const CANOPY_LIGHT: f32 = 0.8;
const CANOPY_SHADOW: f32 = 0.6;

// terrain.rs PatchworkParams
struct PatchworkParams {
    // the date, the phase of the calendar's year (0 its turn, midwinter on the island): a place's
    // own months are read at it (`conditions_ground`); the island's looks read `isle` and `cold`,
    // the region's own year at it (region_year.rs)
    season: f32,
    // map size in cells
    width: f32,
    height: f32,
    // 1 draws flat, unlit class colours, to check the patchwork against the CPU
    debug: u32,
    // the calendar year shown, for the open fields
    year: f32,
    // how strongly the map overlay is washed over the land: 0 leaves the
    // ground exactly as it is without one
    overlay: f32,
    // how far the overlay's tints run into each other across the edge of a
    // square, in squares: 0.5 is a smooth wash, a small value keeps flat areas
    overlay_soft: f32,
    // 1 draws an ink line where the overlay's regions meet
    overlay_lines: f32,
    // the first block of the parcel textures along each axis (world.rs Land)
    block_i0: i32,
    block_j0: i32,
    // (task A) 1 in a run whose towns keep their ground: their built-up
    // ground then reads as roofs from far off (0 leaves a town's ground
    // exactly as it was drawn before)
    town_kept: f32,
    // 1 on the new land (newland/ground.rs): its shore is the first third of
    // a metre above the tide, drawn far steeper than it lies, and a steep
    // shore there is mud and sand, not shingle (0 leaves every shore exactly
    // as it was drawn before)
    soft_shore: f32,
    // 1 when the map view has cells whose tint lies on built ground only
    // (overlay.rs `Lie`): the lower half of the overlay's texture is then read
    overlay_built: f32,
    // the showcase's row of squares of ground (world::Squares): its first
    // corner and its far one, in cells; and each square's side, 0 for none
    squares: vec4<f32>,
    square_side: f32,
    // how many times taller the hills are drawn than the rules below were written for
    // (newland::relief; 1 as the game comes, and on the old kind of island)
    relief: f32,
    // 1 while the trees are not drawn (a map view): the canopy they would be is
    // painted near and far
    trees_hidden: f32,
    // 1 while the ground is painted the old way, from the look file's colours of
    // each kind of land and not from its conditions (old_ground.rs, Lexi 150)
    old_ground: f32,
    // each year of the leaves the canopy goes by (canopy.rs Years): its tint,
    // linear, and 1 while it is in leaf, 0 while its limbs are bare
    leaves: array<vec4<f32>, 32>,
    // the map view's stack (overlay.rs, stack.rs): 1 where the Colour row
    // tints the land, 0 where the wash only rules the Borders row's lines
    overlay_tint: f32,
    // the base under the rows: 0 the diorama, 1 faded, 2 paper (the ground's
    // relief with water and ways)
    base: f32,
    // 1 draws the Contours row's lines, from the third band of the overlay's texture
    contours: f32,
    // the swipe of a comparison (swipe.rs): left of this x, in the window's pixels, the map
    // view's wash is the other year's, from the fourth and fifth bands of the overlay's
    // texture; below 0, no swipe
    swipe: f32,
    // the phase of the island's year whose look of growing things the region has on the date
    // `season` (region_year.rs `isle`): the fields, the grass, the hedges, the heath, the gardens
    isle: f32,
    // how deep in its winter's cold the region is, 0 to 1 (region_year.rs `cold`): the frost on
    // the ground, the snow line come down the hills, the pools frozen
    cold: f32,
    // 1 on the new land, whose sea's shore is drawn smooth from `shore_tex`
    // (0 leaves the shore where the mesh crosses the tide)
    sea_shore: f32,
}

// 3 where this pixel lies on the compared year's side of the swipe, 0 elsewhere: the band of
// the overlay's texture its tints are read from (set at the top of `fragment`)
var<private> compare_band: i32 = 0;

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> ground: PatchworkParams;

// cut.rs Cut::uniform: the plane's normal across the map in x and y, where it stands in z, 1 in
// w while the land is cut
@group(constants::MATERIAL_BIND_GROUP) @binding(130) var<uniform> cut_plane: vec4<f32>;

// Whether a spot is on the side the cut takes away.
fn cut_away(p: vec3<f32>) -> bool {
    return cut_plane.w > 0.5 && dot(p.xz, cut_plane.xy) > cut_plane.z;
}
// per parcel (eight texels in a row for each block of the field system), this
// year: its class, how many times it is cut into fields (more round a town
// from the year it is founded: world::YearLand::depth), the town density of
// its cell, and what its ground is farmed as where neither wood nor heath
// stands on it (world::YearLand::under)
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var year_parcels: texture_2d<f32>;
// per parcel, fixed: how many times it is cut into fields when the record
// begins (the low four bits; the year's own count is in year_parcels) and its
// terrain class (0 sea, 1 lowland, 2 hills, 3 mountains; the high four); the year its open fields are enclosed, less 1750 (0 if they never
// were open); how much of its arable is under grass; the tone of its soil
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var fixed_parcels: texture_2d<f32>;
// per cell, the map overlay (overlay.rs): a tint, and in alpha the region the
// cell belongs to, 0 for none (the sea, which is left alone)
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var overlay_cells: texture_2d<f32>;
// the rivers for the far view, sixteen texels to a cell: how far the spot is
// from the nearest river's middle (in quarter cells) and how wide that river
// is (its half width over 0.06 of a cell)
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var river_far: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var river_far_sampler: sampler;
// this year's wood and heath, eight texels to a cell and read between them:
// how wooded the land is and how much heath, each above a half where it is
// the one or the other (world::YearLand::field)
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var land_field: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var land_field_sampler: sampler;

// The land's colours, from the look file (look.rs Land, in the same order), in
// sRGB as they are mixed here.
struct LandPaint {
    soil: vec4<f32>,
    soil_winter: vec4<f32>,
    stubble: vec4<f32>,
    corn_green: vec4<f32>,
    wheat_ripe: vec4<f32>,
    barley_ripe: vec4<f32>,
    oats_ripe: vec4<f32>,
    roots: vec4<f32>,
    roots_winter: vec4<f32>,
    hay: vec4<f32>,
    hay_spring: vec4<f32>,
    hay_tall: vec4<f32>,
    hay_drying: vec4<f32>,
    hay_winter: vec4<f32>,
    fallow_weeds: vec4<f32>,
    pasture: vec4<f32>,
    pasture_light: vec4<f32>,
    pasture_deep: vec4<f32>,
    pasture_pale: vec4<f32>,
    grass_dry: vec4<f32>,
    grass_autumn: vec4<f32>,
    grass_winter: vec4<f32>,
    balk: vec4<f32>,
    headland: vec4<f32>,
    water_meadow: vec4<f32>,
    rock: vec4<f32>,
    snow: vec4<f32>,
    frost: vec4<f32>,
    hedge: vec4<f32>,
    hedge_autumn: vec4<f32>,
    hedge_winter: vec4<f32>,
    field_wall: vec4<f32>,
    wood: vec4<f32>,
    wood_shade: vec4<f32>,
    wood_spring: vec4<f32>,
    wood_autumn: vec4<f32>,
    wood_winter: vec4<f32>,
    heath: vec4<f32>,
    heath_hill: vec4<f32>,
    heath_mountain: vec4<f32>,
    heath_brown: vec4<f32>,
    heather_drift: vec4<f32>,
    heather_drift_bloom: vec4<f32>,
    heather: vec4<f32>,
    heather_bloom: vec4<f32>,
    gorse: vec4<f32>,
    gorse_flower: vec4<f32>,
    town_earth: vec4<f32>,
    garden: vec4<f32>,
    garden_dug: vec4<f32>,
    cobbles: vec4<f32>,
    town_far: vec4<f32>,
    yard: vec4<f32>,
    yard_cinder: vec4<f32>,
    yard_gravel: vec4<f32>,
    yard_lane: vec4<f32>,
    derelict: vec4<f32>,
    derelict_weeds: vec4<f32>,
    quarry: vec4<f32>,
    clay_pit: vec4<f32>,
    iron_mine: vec4<f32>,
    colliery: vec4<f32>,
    seabed_sand: vec4<f32>,
    seabed_shelf: vec4<f32>,
    seabed_deep: vec4<f32>,
    beach_wet: vec4<f32>,
    beach: vec4<f32>,
    shingle: vec4<f32>,
    soil_light: vec4<f32>,
    soil_red: vec4<f32>,
    rough_grass: vec4<f32>,
    river_thread: vec4<f32>,
    shore_far: vec4<f32>,
    moor_grass: vec4<f32>,
    bracken: vec4<f32>,
    bracken_autumn: vec4<f32>,
    rushes: vec4<f32>,
    close_grass: vec4<f32>,
    orchard: vec4<f32>,
    orchard_blossom: vec4<f32>,
    town_roofs_far: vec4<f32>,
    town_roofs_far_hills: vec4<f32>,
    close_grass_hills: vec4<f32>,
    marsh_reed: vec4<f32>,
    marsh_reed_winter: vec4<f32>,
    marsh_sedge: vec4<f32>,
    marsh_pool: vec4<f32>,
    marsh_ice: vec4<f32>,
    saltmarsh: vec4<f32>,
    saltmarsh_winter: vec4<f32>,
    saltmarsh_bloom: vec4<f32>,
    mud: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(103) var<uniform> paint: LandPaint;

// The ground worked out from the land's conditions (conditions.rs; Lexi, 7
// December 2026: "conditions -> ground rather than conditions -> biome ->
// ground"). Where the map has them, they are numbers in a texture
// (conditions.rs `image`): a texel to each of the map's cells, its first
// number the row of its place's numbers below them, counted from one (nought
// where the cell has none: `field_cell`), and under the map's cells a row to
// each place, of 50 layers side by side (`field_layer`):
//   0      how far the ground is its own; where the place's waters rise over
//          its land in a season (living.rs `Place::rises`: the Rio Negro's at
//          Manaus), how high they stand at their highest, as drawn (newland
//          `units`), nought where they do not; how many flowers it has (as
//          many of 25-36 as are its); and whether the tides come (1), or it
//          is a desert, whose rivers water their floodplains the year round
//          (-1: living.rs `DESERT`), or neither (0)
//   1-3    the months' mean temperature, °C, four to a texel, January first,
//          brought down to the sea (the kinds of ground say how much colder
//          each spot is by its own height: sites.rs `SiteGrid`)
//   4-6    their rain, mm
//   7-9    how far each has the water to grow in, 0 to 1 (living.rs
//          `Place::water_year`)
//   10-15  each kind of ground's colour as it grows (rock, dry, fresh, moist,
//          wet, shore), mixed from what covers it there (living.rs
//          `Catalogue::covering`), and how much of it greens as the
//          broadleaves leaf (`FIELD_GREEN`)
//   16-21  each one's colour at rest (`FIELD_REST`)
//   22-24  how high its waters stand in each month, as drawn, four to a texel
//          (`FIELD_RISES`)
//   25-36  its flowers of the ground (living.rs `Catalogue::flowers_of`),
//          three layers to each (`FIELD_FLOWERS`), nought for each it has
//          not: its colour and the temperature it comes into flower at; the
//          temperature it is over by (the higher first where it flowers as
//          the months cool, `FLOWER_ACROSS` more where it is out across the
//          warmest weeks, the same, nought, where it comes out as the rains
//          come: `rains_come`), and how far it carpets the rock, the dry ground
//          and the fresh; and how far the moist, the wet and the shore, and
//          whether it grows on the woods' floor alone (1), on the open ground
//          alone (-1) or all over (0), drawn under the trees or in the gaps
//          between them (`floor_tex`), `FLOWER_DEEP` more where its roots are
//          deep
//   37-48  the covers each kind of ground is painted in near, a patch to each
//          (`blob_colour`), two to each kind: the three most of it is, by
//          their place in the covers' order (living.rs `Cover`), and the
//          first one's share of the three as it grows; the second one's, and
//          the first two's at rest (`FIELD_PICKS`)
//   49     its bare rock's colour (`FIELD_ROCK`)
// The covers' colours, as they grow and then at rest, are the look's, laid
// once in a row between the map's cells and the places' rows (`cover_colour`).
// It names no biome and no place, and has room for as many as the map has
// cells: a new place, or a climate that changes across the land, is new
// numbers and not new code here.
const FIELD_GREEN: i32 = 10;
const FIELD_REST: i32 = 16;
const FIELD_RISES: i32 = 22;
const FIELD_FLOWERS: i32 = 25;
const FLOWERS: i32 = 4;
// What a flower's last number has added to it where its roots are deep enough
// to keep it in flower however dry its ground (conditions.rs `DEEP`, living.rs
// `Flower::deep`): its ground's water is then left out.
const FLOWER_DEEP: f32 = 3.0;
// What a flower's second temperature has added to it where it is out across
// the warmest weeks, from the first to the second (conditions.rs `ACROSS`,
// living.rs `Place::across`): more than twice as warm as any month is.
const FLOWER_ACROSS: f32 = 100.0;
const FIELD_PICKS: i32 = 37;
const FIELD_ROCK: i32 = 49;
// How many covers there are, and the woods' floor's and the bare rock's places
// among them (living.rs `Cover`).
const COVERS: i32 = 19;
const COVER_WOODLAND: i32 = 3;
const COVER_ROCK: i32 = 15;
// The covers laid by where the plants stand (`laid_by`, `floor_tex`), a bit to
// each by its number: the plants' floors (a broadleaf wood's, an evergreen
// forest's and a conifer wood's), and the open ground's (its grasses, the
// tundra's, the mire and the fen, the bare earths, the bare rock, and the reed
// beds and the glassworts'). The rest,
// the heath, the hollows' damp growth, the ice and the tides' mud, are neither
// (conditions.rs `laid_by`).
const COVERS_FLOOR: u32 = 56u;
const COVERS_OPEN: u32 = 441735u;
// How much of the ground a flower's heads cover where it carpets all of it in
// the heart of its weeks (`flower_drifts`): its heads cover this much of the
// ground by its share of it there, each in its own colour. The look's, for
// Stella to change: more is more flowers, and as bright.
const FLOWER_DRIFTS: f32 = 0.2;
// How the flowers are drawn (`flower_drifts`, `flower_heads`), the look's too:
// how many beds of a flower to a cell across; how many pixels apart its heads
// are drawn, near or far, and how many to a cell at the least; how wide a head
// is, as a share of the space between two; and how much darker and greener the
// ground is under a bed's leaves, at the most, and in what colour.
const FLOWER_BEDS: f32 = 4.0;
const FLOWER_HEAD_PX: f32 = 9.0;
const FLOWER_HEADS_LEAST: f32 = 10.0;
const FLOWER_HEAD: f32 = 0.48;
const FLOWER_LEAVES: f32 = 0.7;
const FLOWER_LEAF_SHADE: vec3<f32> = vec3<f32>(0.74, 0.88, 0.64);
// Worked out from those (and held to them by `shader_twin.rs`): how much of
// a bed's heart its heads cover, the ground showing between them, and how
// thick a bed is over all its ground, from its heart to its thinning edge.
const FLOWER_HEAD_FILL: f32 = 0.471;
const FLOWER_BED_THICK: f32 = 0.735;
// How a flower stands up close (Considering 7 of Lexi's lists of 14 December), the
// look's too: its heads no more than this many to a cell across, some 16 metres
// apart, so that nearer than where they are drawn that far apart they grow with the
// camera, as the trees do, and do not stay a few pixels wide; standing on stalks as
// they grow, wholly once they are twice as wide on the screen as from afar, and
// standing this much as wide as they lie, so that their stalks show; the stalks
// this many of the spaces between two heads high, each a little more or less, this
// wide, as a share of that space, and this much darker than the bed's leaves; and a
// head's shadow on the ground this dark at the most.
const FLOWER_HEADS_MOST: f32 = 128.0;
const FLOWER_HEAD_UP: f32 = 0.7;
const FLOWER_STALK: f32 = 0.8;
const FLOWER_STEM: f32 = 0.08;
const FLOWER_STEM_SHADE: f32 = 0.6;
const FLOWER_SHADOW: f32 = 0.3;
struct GroundField {
    // the map's cells across and down where it has conditions, nought where it
    // has none; how far, in cells, each cell's conditions reach ragged into its
    // neighbours'; and one where the land is farmed, its plough's fields and
    // what is dug and built kept in their own classes' colours (a game's land),
    // nought where every class of it is painted from its conditions (the
    // showcase's lands, wild through and through)
    size: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(113) var<uniform> ground_field: GroundField;
@group(constants::MATERIAL_BIND_GROUP) @binding(114) var field_tex: texture_2d<f32>;

// A metre, as the ground is drawn above the first few metres over the sea
// (newland `rise`: RELIEF 3 over a cell's 2,000 m): how deep a place's risen
// waters stand before they hide the ground under them.
const FLOOD_METRE: f32 = 0.0015;


// The kinds of ground over the map where they are worked out (sites.rs
// `SiteGrid`, eight texels to a cell, read between them): how dry (fresh 0,
// dry a half, rock 1), how moist, how much the shore, and how many degrees
// colder than its place's months.
@group(constants::MATERIAL_BIND_GROUP) @binding(115) var sites_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(116) var sites_sampler: sampler;
// And on the same grid, where the plants stand (showcase wilds.rs `floors`), how
// far a spot is the woods' floor and how far the open ground's grass, each over
// its mean on its kind of ground at its place: above 1 under the trees and
// nought in the gaps, or the other way about; 1 where none is worked out.
@group(constants::MATERIAL_BIND_GROUP) @binding(117) var floor_tex: texture_2d<f32>;
// The trees summed into the canopy they are far off (canopy.rs Canopy), four
// layers: the evergreens', the leaves' and the bare limbs', each its colour
// (linear) summed by its crowns and its tops, as much of the ground as they
// cover from above; and the three's sides, as much as they cover from a side,
// with the slot of the leaves' year (`ground.leaves`). Read between texels by
// the sites' sampler, a smaller copy as the view goes further off.
@group(constants::MATERIAL_BIND_GROUP) @binding(118) var canopy_tex: texture_2d_array<f32>;

// The sea's colours (look.rs Sea, sea.wesl SeaPaint), for the water the ground paints.
struct SeaPaint {
    shallows: vec4<f32>,
    shelf: vec4<f32>,
    deep: vec4<f32>,
    open: vec4<f32>,
    foam: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(109) var<uniform> sea_paint: SeaPaint;
// the sea's shore drawn smooth, sixteen texels to a cell (terrain.rs shore_image)
@group(constants::MATERIAL_BIND_GROUP) @binding(110) var shore_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(111) var shore_sampler: sampler;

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

@group(constants::MATERIAL_BIND_GROUP) @binding(112) var<uniform> surface: WaterSurface;

// display classes, as in world.rs
const SEA: u32 = 0u;
const FARM: u32 = 1u;
const PASTURE: u32 = 2u;
const WOOD: u32 = 3u;
const HEATH: u32 = 4u;
const QUARRY: u32 = 5u;
const CLAYPIT: u32 = 6u;
const IRONMINE: u32 = 7u;
const COALMINE: u32 = 8u;
const WORKS: u32 = 9u;
const URBAN: u32 = 10u;
const DERELICT: u32 = 11u;

// fields.rs
const BLOCK: f32 = 0.9;
const TURN_C: f32 = 0.9460423;
const TURN_S: f32 = 0.3240436;
const PARCEL_LEVEL: u32 = 3u;
// The cuts from this level on are the plots of a town's built-up ground
// (`town`): deeper than any field or close is cut (fields::MAX_DEPTH).
const PLOT_LEVEL: u32 = 7u;
// half the width of a hedge, in cells
const HEDGE: f32 = 0.0072;
const TAU: f32 = 6.2831853;
// towards the sun, on the map: it stands low in the south-west
const SUN_XZ: vec2<f32> = vec2<f32>(-0.682, 0.731);

// ------------------------------------------------------------------ the CPU rule
// hash2, hash3, vnoise and the field system are world.rs and fields.rs line
// for line; keep them in step. WGSL u32 arithmetic wraps like
// Rust's wrapping_mul, so the hashes match bit for bit. The tests of
// shader_twin.rs read this file, run these functions on the CPU (the field
// system, edge_warp, edge_fray, summer_snow_line, wood_depth, glade,
// parcel_texel and the constants) and fail when they and the Rust disagree;
// what is written inline in the fragment below is not checked by them.

fn hash2(x: i32, y: i32, s: i32) -> f32 {
    var h = (bitcast<u32>(x) * 374761393u) ^ (bitcast<u32>(y) * 668265263u) ^ (bitcast<u32>(s) * 1442695041u);
    h = (h ^ (h >> 13u)) * 1274126177u;
    h = h ^ (h >> 16u);
    return f32(h) / 4294967295.0;
}

fn hash3(a: u32, b: u32, c: u32) -> f32 {
    var h = (a * 374761393u) ^ (b * 668265263u) ^ (c * 1442695041u);
    h = (h ^ (h >> 13u)) * 1274126177u;
    h = h ^ (h >> 16u);
    h = (h ^ (h >> 15u)) * 2246822519u;
    h = h ^ (h >> 13u);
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

// --- the sea's smooth shore (sea.wesl has these word for word, but for `by_narrow`)

// How far a spot is from the sea's smooth shore, in cells: more than nought on the land, less in
// the sea, as far as half a cell either way (newland/shore.rs SPAN).
// (beyond the map, the sea, as sea.wesl's `shore_at` has it: the ground beyond the edge, terrain.rs
// `edge_apron`, is the sea's bed a quarter of a cell out)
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

// How near narrow water a spot is: 1 by it, 0 some 750 m from it (newland/shore.rs `by_narrow`).
fn by_narrow(p: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(shore_tex));
    return textureSampleLevel(shore_tex, shore_sampler, p * 16.0 / size, 0.0).y;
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

// --- the field system (fields.rs)

fn to_block(p: vec2<f32>) -> vec2<f32> {
    let q = vec2<f32>(TURN_C * p.x + TURN_S * p.y, -TURN_S * p.x + TURN_C * p.y) / BLOCK;
    let a = 0.13 * smoothstep(-0.3, 0.5, vnoise(q.x * 0.21 + 3.7, q.y * 0.21 + 1.3, 141));
    let wx = vnoise(q.x * 1.1, q.y * 1.1, 143);
    let wy = vnoise(q.x * 1.1 + 7.1, q.y * 1.1 + 2.9, 147);
    return vec2<f32>(q.x + a * wx, q.y + a * wy);
}

fn from_block(q: vec2<f32>) -> vec2<f32> {
    let s = q * BLOCK;
    return vec2<f32>(TURN_C * s.x - TURN_S * s.y, TURN_S * s.x + TURN_C * s.y);
}

fn corner(i: i32, j: i32) -> vec2<f32> {
    return vec2<f32>(f32(i) + 0.5 * (hash2(i, j, 151) - 0.5), f32(j) + 0.5 * (hash2(i, j, 153) - 0.5));
}

fn cross2(a: vec2<f32>, b: vec2<f32>) -> f32 {
    return a.x * b.y - a.y * b.x;
}

fn inv_bilinear(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, c: vec2<f32>, d: vec2<f32>) -> vec2<f32> {
    let e = b - a;
    let f = d - a;
    let g = a - b + c - d;
    let h = p - a;
    let k2 = cross2(g, f);
    let k1 = cross2(e, f) + cross2(h, g);
    let k0 = cross2(h, e);
    if (abs(k2) < 1e-4) {
        let v = -k0 / k1;
        let u = (h.x - f.x * v) / (e.x + g.x * v);
        return vec2<f32>(u, v);
    }
    let w = sqrt(max(k1 * k1 - 4.0 * k0 * k2, 0.0));
    let ik2 = 0.5 / k2;
    var v = (-k1 - w) * ik2;
    var u = (h.x - f.x * v) / (e.x + g.x * v);
    if (u < 0.0 || u > 1.0 || v < 0.0 || v > 1.0) {
        v = (-k1 + w) * ik2;
        u = (h.x - f.x * v) / (e.x + g.x * v);
    }
    return vec2<f32>(u, v);
}

fn bilinear(a: vec2<f32>, b: vec2<f32>, c: vec2<f32>, d: vec2<f32>, uv: vec2<f32>) -> vec2<f32> {
    return a + (b - a) * uv.x + (d - a) * uv.y + (a - b + c - d) * (uv.x * uv.y);
}

struct Block {
    i: i32,
    j: i32,
    uv: vec2<f32>,
    a: vec2<f32>,
    b: vec2<f32>,
    c: vec2<f32>,
    d: vec2<f32>,
}

fn locate(q: vec2<f32>) -> Block {
    var i = i32(floor(q.x));
    var j = i32(floor(q.y));
    var out: Block;
    for (var it = 0; it < 4; it++) {
        let a = corner(i, j);
        let b = corner(i + 1, j);
        let c = corner(i + 1, j + 1);
        let d = corner(i, j + 1);
        let uv = inv_bilinear(q, a, b, c, d);
        out = Block(i, j, uv, a, b, c, d);
        var di = 0;
        var dj = 0;
        if (uv.x < 0.0) { di = -1; } else if (uv.x >= 1.0) { di = 1; }
        if (uv.y < 0.0) { dj = -1; } else if (uv.y >= 1.0) { dj = 1; }
        if (di == 0 && dj == 0) {
            break;
        }
        i += di;
        j += dj;
    }
    out.uv = clamp(out.uv, vec2<f32>(0.0), vec2<f32>(0.99999));
    return out;
}

struct Cut {
    lo: vec2<f32>,
    hi: vec2<f32>,
    id: u32,
}

fn cut(bl: Block, start: Cut, level: u32, depth: u32) -> Cut {
    let lu = 0.5 * (length(bl.b - bl.a) + length(bl.c - bl.d));
    let lv = 0.5 * (length(bl.d - bl.a) + length(bl.c - bl.b));
    let bi = bitcast<u32>(bl.i);
    let bj = bitcast<u32>(bl.j);
    let strips = hash3(bi, bj, 157u) < 0.25;
    let strip_u = hash3(bi, bj, 158u) < 0.5;
    var c = start;
    var lvl = level;
    loop {
        if (lvl >= depth) {
            break;
        }
        let ex = (c.hi.x - c.lo.x) * lu;
        let ey = (c.hi.y - c.lo.y) * lv;
        let k = hash3(bi, bj + c.id * 7919u, 160u + lvl);
        var along_u = ex >= ey;
        if (lvl >= PLOT_LEVEL) {
            // the plots a town's built-up ground is cut into: always across the
            // longer side, so that a strip of a strip block is cut into plots
            // along it and not into slivers
        } else if (strips && lvl >= PARCEL_LEVEL) {
            along_u = strip_u;
        } else if (k < 0.12) {
            along_u = !along_u;
        }
        let t = 0.36 + 0.28 * hash3(bi + c.id * 104729u, bj, 170u + lvl);
        if (along_u) {
            let s = c.lo.x + (c.hi.x - c.lo.x) * t;
            if (bl.uv.x < s) {
                c.hi.x = s;
                c.id = c.id * 2u;
            } else {
                c.lo.x = s;
                c.id = c.id * 2u + 1u;
            }
        } else {
            let s = c.lo.y + (c.hi.y - c.lo.y) * t;
            if (bl.uv.y < s) {
                c.hi.y = s;
                c.id = c.id * 2u;
            } else {
                c.lo.y = s;
                c.id = c.id * 2u + 1u;
            }
        }
        lvl += 1u;
    }
    return c;
}

// How far the block's point lies from the nearest side of c, in cells.
fn cut_edge(bl: Block, c: Cut) -> f32 {
    let g = bl.a - bl.b + bl.c - bl.d;
    let ju = (bl.b - bl.a) + g * bl.uv.y;
    let jv = (bl.d - bl.a) + g * bl.uv.x;
    let det = max(abs(cross2(ju, jv)), 1e-6);
    let eu = min(bl.uv.x - c.lo.x, c.hi.x - bl.uv.x) * det / max(length(jv), 1e-6);
    let ev = min(bl.uv.y - c.lo.y, c.hi.y - bl.uv.y) * det / max(length(ju), 1e-6);
    return min(eu, ev) * BLOCK;
}

fn field_key(bl: Block, c: Cut) -> u32 {
    return (bitcast<u32>(bl.i) * 73856093u) ^ (bitcast<u32>(bl.j) * 19349663u) ^ (c.id * 83492791u);
}

// Where parcel `id` (8 to 15) of block (i, j) lies in the parcel textures
// (world::Land::index).
fn parcel_texel(i: i32, j: i32, id: u32) -> vec2<i32> {
    let lim = vec2<i32>(textureDimensions(year_parcels)) - vec2<i32>(1);
    return clamp(vec2<i32>(8 * (i - ground.block_i0) + i32(id) - 8, j - ground.block_j0), vec2<i32>(0), lim);
}

// Where the fields of wood and heath are read for a spot: a little way off,
// by a slow noise, so that their edges wander in lobes and bays
// (world::edge_warp).
fn edge_warp(p: vec2<f32>) -> vec2<f32> {
    return p + 0.14 * vec2<f32>(vnoise(p.x * 1.5 + 3.7, p.y * 1.5 + 8.2, 461), vnoise(p.x * 1.5 + 6.4, p.y * 1.5 + 1.1, 463));
}

// What is added to both fields at a spot, to fray their edges (world::edge_fray).
fn edge_fray(p: vec2<f32>) -> f32 {
    return 0.09 * vnoise(p.x * 3.7, p.y * 3.7, 465) + 0.055 * vnoise(p.x * 8.9, p.y * 8.9, 467) + 0.028 * vnoise(p.x * 21.0, p.y * 21.0, 469);
}

// A height as drawn, as the rules read it (newland::ruled): above the shore's stretch (0.055) the
// hills are drawn `relief` times taller than every height in this file was written for, and each
// rule reads the land as it was, so that a taller picture paints the same land.
fn ruled_height(h: f32, relief: f32) -> f32 {
    if (relief == 1.0 || h <= 0.055) {
        return h;
    }
    return 0.055 + (h - 0.055) / relief;
}

// The height at which the snow that lies all summer begins at a spot
// (world::summer_snow_line).
fn summer_snow_line(p: vec2<f32>) -> f32 {
    return snow_line_of(vnoise(p.x * 1.7, p.y * 1.7, 31));
}

// The same from the noise there, which the fragment has to hand.
fn snow_line_of(n: f32) -> f32 {
    return 1.75 - 0.12 * n;
}

// How wooded a spot is, 0 to 1, from the wood's field there: a wood deepens
// inward faster than its field (world::wood_depth, WOOD_DEPTH).
fn wood_depth(w: f32) -> f32 {
    return clamp(select(w, 0.5 + 1.8 * (w - 0.5), w > 0.5), 0.0, 1.0);
}

// ------------------------------------------------------------------ helpers

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

fn linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(hi, lo, c <= vec3<f32>(0.0031308));
}

// A one-dimensional value noise in 0..1 along t, different for every line k.
fn noise1(t: f32, k: i32, s: i32) -> f32 {
    let i = floor(t);
    let f = t - i;
    let a = hash2(i32(i), k, s);
    let b = hash2(i32(i) + 1, k, s);
    return mix(a, b, f * f * (3.0 - 2.0 * f));
}

// How wide a contour's line is, as a share of the step between two contours: 0.07 of it, and
// no more than three pixels of the screen (`cw` is the step's share one pixel crosses). On a
// hilltop's near-level ground 0.07 of a step is a band tens of metres across, which was drawn
// as a ring round the summit.
fn contour_width(cw: f32) -> f32 {
    return min(0.07, 3.0 * cw);
}

// Box-filtered cover of lines of width lw centred on the integers, seen through
// a pixel that spans fw units: exact at any zoom, so thin lines neither shimmer
// nor vanish, and far away they settle on their average share of the ground.
fn lines(x: f32, fw: f32, lw: f32) -> f32 {
    let w = max(fw, 1e-4);
    let x0 = x - floor(x);
    let a = x0 + 0.5 * lw + 0.5 * w;
    let b = x0 + 0.5 * lw - 0.5 * w;
    let ia = floor(a) * lw + min(fract(a), lw);
    let ib = floor(b) * lw + min(fract(b), lw);
    return clamp((ia - ib) / w, 0.0, 1.0);
}

// Cover of a band from distance 0 to w, for a spot at distance d from its edge,
// seen through a pixel of size fw: crisp up close, its average share far away.
fn band(d: f32, w: f32, fw: f32) -> f32 {
    let f = max(fw, 1e-5);
    return clamp((w - d) / f + 0.5, 0.0, 1.0);
}

// Cover of the spots where a value noise n is above thr. Edges are softened
// over nf, the noise's change across a pixel, and when the spots shrink below a
// pixel (detail falling to 0) the cover settles on its average share `area`.
fn spots(n: f32, thr: f32, nf: f32, d: f32, area: f32) -> f32 {
    return mix(area, smoothstep(thr - nf, thr + nf, n), d);
}

// What a value noise (`vnoise`, from -1 to 1) is over on `area` of the ground,
// from none of it to all: so the spots where it is over this cover that share,
// as many and as wide as the share asks (`spots`). Fitted to the noise's own
// spread, within three hundredths of the share asked from half a hundredth of
// the ground up (`shader_twin.rs`); nothing is over 1, where none is asked.
fn over_on(area: f32) -> f32 {
    let a = clamp(area, 0.0, 1.0);
    return 1.0 - 1.35 * sqrt(a) + 0.13 * a - 0.45 * a * a;
}

// 1 where a pattern of `freq` repeats per cell is comfortably larger than a
// pixel, falling to 0 as it shrinks below one.
fn detail(freq: f32, foot: f32) -> f32 {
    return 1.0 - smoothstep(0.35, 0.7, freq * foot);
}

// 1 at phase c, falling to 0 at distance w either side, round the year.
fn bell(ph: f32, c: f32, w: f32) -> f32 {
    let d = abs(fract(ph - c + 0.5) - 0.5);
    return 1.0 - smoothstep(0.0, w, d);
}

// 1 in midwinter, gone by early March and from early November.
fn winter(ph: f32) -> f32 {
    return 1.0 - smoothstep(0.06, 0.2, min(ph, 1.0 - ph));
}

// ------------------------------------------------------------------ what a spot knows

struct Spot {
    // map position in cells
    p: vec2<f32>,
    // cells per pixel
    foot: f32,
    // the date, the phase of the calendar's year, at which a place's own months are read
    // (`conditions_ground`); and the phase of the island's year whose look the region's own year
    // has on it, which the island's looks read (region_year.rs `isle`); and how deep in its
    // winter's cold the region is (`cold`)
    ph: f32,
    isle: f32,
    cold: f32,
    // terrain class of the cell and its town density, 0..1
    terr: u32,
    dense: f32,
    // rock on steep slopes, snow on high ground, winter frost: 0..1
    rock: f32,
    snow: f32,
    frost: f32,
    // on a river's valley floor: 0..1
    flood: f32,
    // on marsh (the core's wet ground: terrain.rs, the mesh's second texture
    // coordinate), 0..1; and how near the sea it lies, 1 by the shore to 0 some
    // 800 m inland, so that marsh by the sea is saltmarsh
    marsh: f32,
    salt: f32,
    // the field: its number, its block and cut, and the spot's distance to the
    // field's nearest edge (cells) and which way that edge lies on the map
    key: u32,
    bl: Block,
    leaf: Cut,
    edge: f32,
    toward: vec2<f32>,
    // the field's narrower side, in cells
    size: f32,
    // an open field, not yet enclosed: strips and no hedges
    open: bool,
    // the ground's height
    h: f32,
    // how much of the parcel's arable is under grass and green crops, and the
    // tone of its soil, both 0..1
    ley: f32,
    soil: f32,
    // how wooded the spot is: 0.5 at a wood's edge, deeper as it rises; and
    // how much heath, likewise
    wood: f32,
    heath: f32,
    // the spot's parcel has walls or hedges: it is farmed, or it is an intake
    // the record has as pasture though heath has grown over its grass; and
    // how far below the summer snow the spot is, 1 well below it to 0 at the
    // line, where the walls stop
    walled: bool,
    enclosed: f32,
    // how far up the last climb to the summer snow the spot is, 0 below the
    // climb to 1 at the snow: the trees dwindle over it (world::above_tree_line)
    // and wood and grass alike go to the moor's rough grass
    climb: f32,
    // 0 near, rising to 1 as the view draws so far off that trees and fields
    // are too small to see one by one
    far: f32,
    // how far along the ground, away from the camera, a point a unit above it
    // is seen: a flower standing up close is drawn as far from its foot
    // (`flower_heads`)
    lean: vec2<f32>,
    // (task A) town ground: the close the spot lies in (its parcel cut three
    // times more, world::CLOSE_LEVEL), and whether that close is open ground
    // at the town's edge and not built up (world::town_ground)
    close: Cut,
    town_open: bool,
    // the close lies in a filled square (world::TownCell::filled): if it is
    // open it is the square's park, never a paddock of the town's edge
    filled: bool,
}

// ------------------------------------------------------------------ fields

struct Look {
    col: vec3<f32>,
    // how strongly rows, furrows or windrows show, as a share of the brightness
    rows: f32,
}

// A field of `crop` (the ten-way choice of the old painter: wheat, wheat,
// barley, barley, oats, green crop, green crop, hay, fallow, wheat) at phase ph
// of its own year; k is the field's own random number.
fn crop_look(crop: u32, ph: f32, k: f32, tone: f32) -> Look {
    // the soil of the district: pale on the light lands, red on the marls
    var earth = mix(paint.soil.rgb, paint.soil_light.rgb, 0.7 * smoothstep(0.55, 0.9, tone));
    earth = mix(earth, paint.soil_red.rgb, 0.7 * smoothstep(0.45, 0.1, tone));
    let soil = mix(earth, paint.soil_winter.rgb, 0.6 * winter(ph));
    let stubble = paint.stubble.rgb;
    var canopy = paint.corn_green.rgb;
    var cover = 0.0;
    var stub = 0.0;
    var rows = 0.0;
    switch crop {
        case 0u, 1u, 9u: {
            // winter wheat: green shoots through the winter, gold in July,
            // stubble in August, ploughed and sown again in October
            let harvest = 0.61 + 0.05 * k;
            let plough = 0.75 + 0.07 * k;
            if (ph < harvest) {
                let cut = smoothstep(harvest - 0.015, harvest, ph);
                cover = mix(0.3, 1.0, smoothstep(0.1, 0.36, ph)) * (1.0 - cut);
                stub = cut;
                canopy = mix(canopy, paint.wheat_ripe.rgb, smoothstep(0.42, 0.53, ph));
            } else {
                // stubble, then the plough, then next year's shoots
                stub = 1.0 - smoothstep(plough, plough + 0.03, ph);
                cover = 0.3 * smoothstep(plough + 0.05, plough + 0.15, ph);
            }
            rows = mix(0.07, 0.02, cover);
        }
        case 2u, 3u, 4u: {
            // barley and oats: sown in spring, pale gold in high summer, the
            // stubble left until late autumn
            let sow = 0.24 + 0.04 * k;
            let harvest = 0.64 + 0.05 * k;
            let plough = 0.84 + 0.1 * k;
            if (ph >= sow && ph < harvest) {
                let cut = smoothstep(harvest - 0.015, harvest, ph);
                cover = smoothstep(sow + 0.03, sow + 0.17, ph) * (1.0 - cut);
                stub = cut;
            } else if (ph >= harvest) {
                stub = 1.0 - smoothstep(plough, plough + 0.03, ph);
            }
            let ripe = select(paint.barley_ripe.rgb, paint.oats_ripe.rgb, crop == 4u);
            canopy = mix(canopy, ripe, smoothstep(0.44, 0.54, ph));
            rows = mix(0.07, 0.02, cover);
        }
        case 5u, 6u: {
            // turnips and clover: green all year, darker and grazed in winter
            cover = 0.96 - 0.3 * winter(ph);
            canopy = mix(paint.roots.rgb, paint.roots_winter.rgb, winter(ph));
            rows = 0.045;
        }
        case 7u: {
            // hay meadow: fresh in spring, cut in early summer and left in
            // windrows to dry, green again by autumn
            let cut = 0.5 + 0.04 * k;
            cover = 1.0;
            var grass = mix(paint.hay.rgb, paint.hay_spring.rgb, bell(ph, 0.32, 0.12));
            grass = mix(grass, paint.hay_tall.rgb, smoothstep(0.38, 0.48, ph) * (1.0 - smoothstep(cut, cut + 0.01, ph)));
            let drying = smoothstep(cut, cut + 0.01, ph) * (1.0 - smoothstep(cut + 0.08, cut + 0.2, ph));
            canopy = mix(grass, paint.hay_drying.rgb, drying);
            canopy = mix(canopy, paint.hay_winter.rgb, 0.5 * winter(ph));
            rows = 0.06 * drying;
        }
        default: {
            // fallow: bare furrows, a little green with weeds in summer
            cover = 0.25 * bell(ph, 0.58, 0.14);
            canopy = paint.fallow_weeds.rgb;
            rows = 0.07;
        }
    }
    let base = mix(soil, stubble, stub);
    return Look(mix(base, canopy, cover), rows);
}

// Pasture through the year: fresh in spring, a little dry late in summer, olive
// in autumn and dull in winter.
fn grass_season(c0: vec3<f32>, ph: f32) -> vec3<f32> {
    var c = c0;
    c = mix(c, c * vec3<f32>(1.02, 1.06, 0.92), bell(ph, 0.33, 0.12));
    c = mix(c, mix(c, paint.grass_dry.rgb, 0.3), bell(ph, 0.67, 0.08));
    c = mix(c, mix(c, paint.grass_autumn.rgb, 0.35), bell(ph, 0.84, 0.1));
    c = mix(c, mix(c, paint.grass_winter.rgb, 0.55), winter(ph));
    return c;
}

fn meadow_look(m: u32, ph: f32) -> Look {
    var c = paint.pasture.rgb;
    switch m {
        case 1u: { c = paint.pasture_light.rgb; }
        case 2u: { c = paint.pasture_deep.rgb; }
        case 3u: { c = paint.pasture_pale.rgb; }
        default: {}
    }
    return Look(grass_season(c, ph), 0.0);
}

// The look of field number `key`: its crop chosen by hash, grass and green
// crops as often as the district's share of them (`ley`: grass country and
// corn country) and corn, with a fallow now and then, for the rest; its own
// calendar a week or so either way, and its own shade. Pasture is deeper on
// heavy land and paler on light.
fn field_look(key: u32, pasture: bool, ph: f32, ley: f32, tone: f32) -> Look {
    let u = hash3(key, 41u, 0u);
    let v = hash3(key, 43u, 0u);
    let k = hash3(key, 53u, 0u);
    var look: Look;
    if (pasture) {
        look = meadow_look(u32(u * 4.0) % 4u, ph);
        look.col *= vec3<f32>(0.94 + 0.12 * tone, 0.95 + 0.1 * tone, 0.97 + 0.04 * tone);
    } else {
        var crop = 0u;
        if (u < ley) {
            // roots, clover, hay
            crop = select(select(5u, 6u, v > 0.33), 7u, v > 0.6);
        } else {
            // wheat, barley, oats, fallow
            crop = select(select(select(0u, 2u, v > 0.45), 4u, v > 0.73), 8u, v > 0.85);
        }
        look = crop_look(crop, fract(ph + 0.06 * (k - 0.5)), k, tone);
    }
    look.col *= 0.955 + 0.09 * fract(k * 7.31);
    return look;
}

// What a crowd of fields too small to see one by one averages out to.
fn fields_far(pasture: bool, ph: f32, ley: f32, tone: f32) -> vec3<f32> {
    if (pasture) {
        return 0.5 * (meadow_look(0u, ph).col + meadow_look(2u, ph).col) * vec3<f32>(0.94 + 0.12 * tone, 0.95 + 0.1 * tone, 0.97 + 0.04 * tone);
    }
    let grass = 0.6 * crop_look(5u, ph, 0.5, tone).col + 0.4 * crop_look(7u, ph, 0.5, tone).col;
    let corn = 0.45 * crop_look(0u, ph, 0.5, tone).col + 0.4 * crop_look(2u, ph, 0.5, tone).col + 0.15 * crop_look(8u, ph, 0.5, tone).col;
    return mix(corn, grass, ley);
}

// An open field before its parish is enclosed: each furlong ploughed in long
// strips, every strip its own crop, with ridge and furrow along them and a
// grass balk between, and a headland of grass at the furlong's edge instead of
// a hedge. Common pasture and meadow lie open.
fn open_field(sp: Spot, pasture: bool) -> vec3<f32> {
    let bl = sp.bl;
    let g = bl.a - bl.b + bl.c - bl.d;
    let ju = (bl.b - bl.a) + g * bl.uv.y;
    let jv = (bl.d - bl.a) + g * bl.uv.x;
    let det = abs(cross2(ju, jv));
    let su = det / max(length(jv), 1e-6) * BLOCK;
    let sv = det / max(length(ju), 1e-6) * BLOCK;
    var c: vec3<f32>;
    if (pasture) {
        c = meadow_look(u32(hash3(sp.key, 5u, 0u) * 4.0) % 4u, sp.isle).col;
        c *= 1.0 + 0.06 * vnoise(sp.p.x * 11.0, sp.p.y * 11.0, 83) * detail(11.0, sp.foot);
    } else {
        // across the strips, which run the long way of the furlong
        let long_u = (sp.leaf.hi.x - sp.leaf.lo.x) * su > (sp.leaf.hi.y - sp.leaf.lo.y) * sv;
        var x = (bl.uv.x - sp.leaf.lo.x) * su;
        if (long_u) {
            x = (bl.uv.y - sp.leaf.lo.y) * sv;
        }
        let strip = 0.026;
        let si = floor(x / strip);
        let skey = sp.key * 31u + bitcast<u32>(i32(si)) * 2654435761u;
        let look = field_look(skey, false, sp.isle, sp.ley, sp.soil);
        c = look.col;
        let fx = fract(x / strip);
        let ridges = cos(TAU * fx * 3.0) * (1.0 - smoothstep(0.25, 0.5, sp.foot * 3.0 / strip));
        c *= 1.0 + (0.05 + look.rows) * ridges;
        let balk = band(min(fx, 1.0 - fx) * strip, 0.0018, sp.foot);
        c = mix(c, paint.balk.rgb, 0.8 * balk);
        let lod = smoothstep(1.5, 4.0, strip / max(sp.foot, 1e-5));
        c = mix(fields_far(false, sp.isle, sp.ley, sp.soil), c, lod);
    }
    // the headland round the furlong
    let headland = band(sp.edge, 0.005, sp.foot);
    c = mix(c, grass_season(paint.headland.rgb, sp.isle), 0.85 * headland);
    c = mix(c, paint.rock.rgb, sp.rock);
    c = mix(c, paint.snow.rgb, sp.snow);
    return c;
}

// The rough grass of the hill margins at a spot: what a pasture goes toward as
// it nears the moor, and the moor's edge goes toward, with bracken on the
// drier ground and rushes in the wet breaking the line between them. `near`
// is 0 well away from the line and 1 at it.
fn moor_margin(sp: Spot, near: f32) -> vec3<f32> {
    var c = grass_season(paint.moor_grass.rgb, sp.isle);
    // bracken in drifts that thicken toward the line: green in summer, rust from October to spring
    let rust = max(smoothstep(0.72, 0.82, sp.isle), 1.0 - smoothstep(0.2, 0.3, sp.isle));
    let fern = mix(paint.bracken.rgb, paint.bracken_autumn.rgb, rust);
    let drift = 0.5 + 0.5 * (0.6 * vnoise(sp.p.x * 5.3 + 1.7, sp.p.y * 5.3 + 4.9, 471) + 0.4 * vnoise(sp.p.x * 13.0, sp.p.y * 13.0, 473));
    let thr = mix(0.78, 0.56, near);
    let bracken = spots(drift, thr, 0.02 + 6.0 * sp.foot, detail(5.3, sp.foot), 0.05 + 0.35 * near);
    c = mix(c, fern, 0.85 * bracken);
    // rushes in small dark tufts
    let n = vnoise(sp.p.x * 27.0, sp.p.y * 27.0, 475);
    let rushes = spots(n, 0.42, 27.0 * sp.foot, detail(27.0, sp.foot), 0.12);
    return mix(c, paint.rushes.rgb, 0.5 * rushes * (0.4 + 0.6 * near));
}

// A field of farm or pasture, with rows along one of its sides. Its hedges
// are drawn over it by `hedged`.
fn fields(sp: Spot, pasture: bool) -> vec3<f32> {
    if (sp.open) {
        return open_field(sp, pasture);
    }
    let look = field_look(sp.key, pasture, sp.isle, sp.ley, sp.soil);
    var c = look.col;
    // rows across the field, along one side, fading before they are finer than a pixel
    let r = hash3(sp.key, 47u, 0u);
    let bl = sp.bl;
    let g = bl.a - bl.b + bl.c - bl.d;
    let ju = (bl.b - bl.a) + g * bl.uv.y;
    let jv = (bl.d - bl.a) + g * bl.uv.x;
    let det = abs(cross2(ju, jv));
    var x: f32;
    if (r < 0.5) {
        x = (bl.uv.x - sp.leaf.lo.x) * det / max(length(jv), 1e-6) * BLOCK;
    } else {
        x = (bl.uv.y - sp.leaf.lo.y) * det / max(length(ju), 1e-6) * BLOCK;
    }
    let spacing = 0.016 + 0.006 * fract(r * 13.0);
    let wave = cos(TAU * x / spacing) * (1.0 - smoothstep(0.25, 0.5, sp.foot / spacing));
    c *= 1.0 + look.rows * wave;
    // far away the fields blend into their average
    let lod = smoothstep(1.5, 4.0, sp.size / max(sp.foot, 1e-5));
    c = mix(fields_far(pasture, sp.isle, sp.ley, sp.soil), c, lod);
    if (pasture) {
        // tussocks and wetter hollows
        c *= 1.0 + 0.06 * vnoise(sp.p.x * 11.0, sp.p.y * 11.0, 83) * detail(11.0, sp.foot);
        // The higher a pasture lies and the nearer the moor, the rougher and
        // paler its grass, with bracken and rushes in it, until at the moor's
        // edge it is hard to tell from the moor: an intake still stands out
        // by its walls and its greener middle, not by a cut line.
        let high = smoothstep(0.3, 0.8, sp.h + 0.08 * vnoise(sp.p.x * 1.9, sp.p.y * 1.9, 445));
        let near = smoothstep(0.3, 0.5, sp.heath);
        let roughness = clamp(0.4 * high + near * (0.45 + 0.3 * high), 0.0, 0.85);
        if (roughness > 0.0) {
            c = mix(c, moor_margin(sp, near), roughness);
        }
    }
    // water meadows on the valley floors: greener, with darker rushes
    c = mix(c, paint.water_meadow.rgb * (1.0 + 0.08 * vnoise(sp.p.x * 9.0, sp.p.y * 9.0, 87)), 0.5 * sp.flood);
    c = mix(c, paint.rock.rgb, sp.rock);
    c = mix(c, paint.snow.rgb, sp.snow);
    return c;
}

// The hedges of an enclosed field (stone walls on the hills) over its ground
// c0, each standing a little proud with a painted shadow on the side away
// from the sun. They stand whatever has grown over the field's grass, and
// stop where the summer snow begins: nothing is enclosed above it.
fn hedged(c0: vec3<f32>, sp: Spot) -> vec3<f32> {
    if (sp.open || !sp.walled || sp.enclosed <= 0.0) {
        return c0;
    }
    var c = c0;
    let bl = sp.bl;
    // nobody hedges a marsh: the hedge and its shadow stop where the marsh begins to be painted
    // (from 0.3, `class_colour`), and do not fade on across it under the reeds
    let dry = 1.0 - smoothstep(0.1, 0.3, sp.marsh);
    // the hedge or wall: uneven along its length and bushy up close
    let along = dot(sp.p, vec2<f32>(-sp.toward.y, sp.toward.x));
    let wall = sp.terr >= 3u || (sp.terr == 2u && hash3(bitcast<u32>(bl.i), bitcast<u32>(bl.j), 181u) < 0.65);
    let bushy = 0.3 * detail(140.0, sp.foot);
    var hw = HEDGE * (0.8 + 0.4 * noise1(along * 9.0, i32(sp.key & 1023u), 71) + bushy * (noise1(along * 40.0, i32(sp.key & 1023u), 75) - 0.5));
    if (wall) {
        hw = HEDGE * 0.55;
    }
    // the shadow falls on the side away from the sun
    let shade_side = smoothstep(0.0, 0.35, dot(sp.toward, SUN_XZ));
    let sw = 1.2 * hw;
    let shadow = band(sp.edge, hw + sw, sp.foot) * shade_side;
    c *= 1.0 - 0.18 * shadow * sp.enclosed * dry;
    let cover = band(sp.edge, hw, sp.foot);
    var hc = paint.hedge.rgb;
    hc = mix(hc, paint.hedge_autumn.rgb, 0.6 * bell(sp.isle, 0.84, 0.1));
    hc = mix(hc, paint.hedge_winter.rgb, 0.6 * winter(sp.isle));
    // darker and lighter bushes along the hedge, which shows through snow
    hc *= 1.0 + 0.14 * vnoise(sp.p.x * 60.0, sp.p.y * 60.0, 77) * detail(60.0, sp.foot);
    if (wall) {
        hc = paint.field_wall.rgb * (1.0 + 0.1 * vnoise(along * 80.0, 3.0, 79) * detail(80.0, sp.foot));
    }
    hc = mix(hc, paint.snow.rgb, 0.35 * sp.snow);
    return mix(c, hc, 0.92 * cover * sp.enclosed * dry);
}

// ------------------------------------------------------------------ other ground

// How open a wood is at a spot, 0 under the trees to 1 in a glade or a ride,
// for a wood of depth `deep` (0 at its edge to 1 far inside): scatter.rs
// thins the trees by the same measure (world::glade). Glades are many and
// wide near a wood's edge and few inside; rides are narrow lanes.
fn glade(p: vec2<f32>, deep: f32) -> f32 {
    let q = p + 0.12 * vec2<f32>(vnoise(p.x * 2.1 + 3.3, p.y * 2.1 + 7.1, 431), vnoise(p.x * 2.1 + 9.2, p.y * 2.1 + 1.4, 433));
    let n = 0.5 + 0.5 * (0.7 * vnoise(q.x * 3.7, q.y * 3.7, 435) + 0.3 * vnoise(q.x * 9.1, q.y * 9.1, 437));
    let open = smoothstep(0.0, 0.07, n - mix(0.66, 0.8, deep));
    let ride = 1.0 - smoothstep(0.012, 0.03, abs(vnoise(q.x * 1.3 + 5.5, q.y * 1.3 + 2.5, 439)));
    // a ride faint, a lighter trace the trees half fill (world::RIDE, Lexi 64 and 70)
    return max(open, 0.3 * ride * deep);
}

// Rough grass and scrub: a glade, a ride, the margin of a wood or a heath.
fn rough(sp: Spot) -> vec3<f32> {
    var c = grass_season(paint.rough_grass.rgb, sp.isle);
    let n = vnoise(sp.p.x * 21.0, sp.p.y * 21.0, 441);
    let scrub = spots(n, 0.3, 21.0 * sp.foot, detail(21.0, sp.foot), 0.2);
    c = mix(c, paint.wood_shade.rgb, 0.45 * scrub);
    // beside a heath and on high ground it is the rough grass of the hill
    // margins, with its bracken
    let near = smoothstep(0.3, 0.5, sp.heath);
    let high = smoothstep(0.3, 0.8, sp.h + 0.08 * vnoise(sp.p.x * 1.9, sp.p.y * 1.9, 445));
    let moorish = clamp(0.6 * high + near, 0.0, 1.0);
    if (moorish > 0.0) {
        c = mix(c, moor_margin(sp, near), moorish);
    }
    return c;
}

fn wood_floor(sp: Spot) -> vec3<f32> {
    let n = vnoise(sp.p.x * 12.0, sp.p.y * 12.0, 81);
    let shade = spots(n, 0.125, 12.0 * sp.foot, detail(12.0, sp.foot), 0.4);
    var c = mix(paint.wood.rgb, paint.wood_shade.rgb, shade);
    c = mix(c, paint.wood_spring.rgb, 0.35 * bell(sp.isle, 0.33, 0.12));
    c = mix(c, paint.wood_autumn.rgb, 0.45 * bell(sp.isle, 0.83, 0.12));
    c = mix(c, paint.wood_winter.rgb, 0.5 * winter(sp.isle));
    let deep = clamp(sp.wood * 2.0 - 1.0, 0.0, 1.0);
    // under the thin trees of a wood's edge, and all through a small copse,
    // the floor is half grass: it darkens inward, so the floor has no hard
    // rim and a copse of a dozen trees is not a dark stain on its field
    c = mix(grass_season(paint.rough_grass.rgb, sp.isle), c, 0.5 + 0.5 * smoothstep(0.0, 0.4, deep));
    // (from far off, where the trees have gone, the wood reads by the canopy
    // they were, painted over its floor: `canopy_at`)
    // glades and rides, which the trees keep out of
    let open = glade(sp.p, deep) * (1.0 - smoothstep(0.03, 0.08, sp.foot));
    c = mix(c, rough(sp), open);
    // under the summer snow the trees dwindle to nothing, and the floor with
    // them: a wood does not end in a green stain against the moor
    if (sp.climb > 0.0) {
        c = mix(c, moor_margin(sp, 1.0), sp.climb);
    }
    return c;
}

// ------------------------------------------------------------------ the canopy far off

// How many of the trees at `p` have gone, as a share of their pixels, where the
// view is `fade` into their going (`gone`, by the trees' own measure). A tree's
// pixel goes where fade > 0.04 + 0.92 (0.75 clump + 0.25 grain) (tree_fade.wesl
// `faded`), its grain even over nought to one from pixel to pixel: so where the
// clump is c, (fade - 0.04 - 0.69 c) / 0.23 of them have gone, none below and
// all above.
fn trees_gone(p: vec2<f32>, fade: f32) -> f32 {
    let clump = 0.5 + 0.5 * vnoise(p.x * TREE_PATCHES, p.y * TREE_PATCHES, 86);
    return clamp((fade - 0.04 - 0.69 * clump) / 0.23, 0.0, 1.0);
}

// The trees' crowns over a spot, as the ground paints them where the trees have
// gone: their colour (sRGB), how much of the ground they cover from where it is
// seen, and how much of it lies in their shade.
struct Crowns {
    colour: vec3<f32>,
    cover: f32,
    shade: f32,
}

// The crowns over a spot seen from `v` (the way to the eye) on ground facing
// `n`: `e`, `l` and `b` the evergreens', the leaves' and the bare limbs' colour
// (linear) summed by their crowns, and their tops, as much of the ground as they
// cover from above; `s` the three's sides, as much as they cover from a side;
// `leaf` the leaves' year here, its tint (linear) and 1 in leaf, 0 bare.
fn canopy_of(e: vec4<f32>, l: vec4<f32>, b: vec4<f32>, s: vec4<f32>, leaf: vec4<f32>, v: vec3<f32>, n: vec3<f32>) -> Crowns {
    let tops = e.w + mix(b.w, l.w, leaf.w);
    let sides = s.x + mix(s.z, s.y, leaf.w);
    var c: Crowns;
    // their tops as much as they face the eye and their sides likewise, over as
    // much as the ground does; strewn as they are, they leave as much of it
    // uncovered as none of them falls on. From above the gaps between them show
    // the ground; from low down their sides close them up, as the trees did.
    let seen = (tops * max(v.y, 0.0) + sides * length(v.xz)) * n.y / max(dot(v, n), 0.05);
    c.cover = 1.0 - exp(-seen);
    // (and from the sun, high or low, about as much as from above with half their sides)
    c.shade = 1.0 - exp(-(tops + 0.5 * sides));
    let sum = e.rgb + mix(b.rgb, l.rgb * leaf.xyz, leaf.w);
    c.colour = linear_to_srgb(CANOPY_LIGHT * sum / max(tops + sides, 0.000001));
    return c;
}

// The canopy at `p`, read at the size a pixel `foot` cells across reads it at,
// seen from `v` on ground facing `n` (`canopy_of`), the leaves by the year of
// those most of them there go by.
fn canopy_at(p: vec2<f32>, foot: f32, v: vec3<f32>, n: vec3<f32>) -> Crowns {
    let uv = p * CANOPY_PER_CELL / vec2<f32>(textureDimensions(canopy_tex, 0));
    let lod = max(log2(max(foot * CANOPY_PER_CELL, 0.000001)), 0.0);
    let e = textureSampleLevel(canopy_tex, sites_sampler, uv, 0, lod);
    let l = textureSampleLevel(canopy_tex, sites_sampler, uv, 1, lod);
    let b = textureSampleLevel(canopy_tex, sites_sampler, uv, 2, lod);
    let s = textureSampleLevel(canopy_tex, sites_sampler, uv, 3, lod);
    let level = min(u32(round(lod)), textureNumLevels(canopy_tex) - 1u);
    let dims = vec2<i32>(textureDimensions(canopy_tex, level));
    let texel = clamp(vec2<i32>(floor(uv * vec2<f32>(dims))), vec2<i32>(0), dims - vec2<i32>(1));
    let slot = clamp(i32(textureLoad(canopy_tex, texel, 3, level).w + 0.5), 0, 31);
    return canopy_of(e, l, b, s, ground.leaves[slot], v, n);
}

fn heath(sp: Spot) -> vec3<f32> {
    // lowland heath, the hills' rough grass and the mountains' bare moor, by
    // the height of the ground and not by the square it lies in
    let hh = sp.h + 0.08 * vnoise(sp.p.x * 1.9, sp.p.y * 1.9, 445);
    var base = mix(paint.heath.rgb, paint.heath_hill.rgb, smoothstep(0.32, 0.6, hh));
    let mountain = smoothstep(0.9, 1.45, hh);
    base = mix(base, paint.heath_mountain.rgb, mountain);
    // Up on the mountains' bare moor the heather is short and thin and hardly flowers, and no
    // gorse grows above the hills: their clumps go with the height, which in late summer stood in
    // purple and green spots on the grey moor (Lexi 116, "Mountains get spots of green and purple
    // during some season?").
    let heather_up = 1.0 - 0.85 * smoothstep(0.6, 1.1, hh);
    let gorse_up = 1.0 - smoothstep(0.45, 0.8, hh);
    // heather flowers in late summer, gorse in spring; brown in autumn and winter
    let bloom = smoothstep(0.52, 0.6, sp.isle) * (1.0 - smoothstep(0.72, 0.8, sp.isle)) * (1.0 - 0.9 * smoothstep(0.75, 1.2, hh));
    let flower = bell(sp.isle, 0.34, 0.09);
    // soft drifts where heather grows thicker, a few hundred metres across
    let drift = smoothstep(-0.2, 0.6, vnoise(sp.p.x * 6.0 + 4.1, sp.p.y * 6.0 + 2.3, 19));
    base = mix(base, mix(paint.heather_drift.rgb, paint.heather_drift_bloom.rgb, bloom), (0.22 + 0.14 * bloom) * drift);
    base = mix(base, paint.heath_brown.rgb, 0.3 * max(winter(sp.isle), bell(sp.isle, 0.86, 0.1)));
    // toward its edge the moor goes to rough grass and bracken, as the
    // pasture beside it does, so the two meet without a line
    let inside = smoothstep(0.5, 0.66, sp.heath);
    if (inside < 1.0) {
        base = mix(moor_margin(sp, 1.0), base, 0.45 + 0.55 * inside);
    }
    // and small clumps of heather and gorse
    let n = vnoise(sp.p.x * 34.0, sp.p.y * 34.0, 17);
    let nf = 34.0 * sp.foot;
    let d = detail(34.0, sp.foot);
    let heather = spots(n, 0.433, nf, d, 0.18);
    let gorse = spots(-n, 0.58, nf, d, 0.1);
    var c = mix(base, mix(paint.heather.rgb, paint.heather_bloom.rgb, bloom), heather * mix(0.4, 0.6, bloom) * heather_up);
    c = mix(c, mix(paint.gorse.rgb, paint.gorse_flower.rgb, flower), gorse * mix(0.4, 0.7, flower) * gorse_up);
    return c;
}

// Light mottling for bare ground.
fn mottled(base: vec3<f32>, sp: Spot, amount: f32) -> vec3<f32> {
    let n = vnoise(sp.p.x * 9.0, sp.p.y * 9.0, 95);
    return base * (1.0 + amount * n * detail(9.0, sp.foot));
}

// Plain town ground, with no streets of its own: the parcel cut a little
// further into plots of beaten earth, cobbles and gardens, fewer gardens in a
// crowded town, and a thin line of wall or fence between the plots.
fn town(sp: Spot) -> vec3<f32> {
    // two more cuts than the fields round the town
    let plot = cut(sp.bl, sp.leaf, 7u, 9u);
    let k = hash3(field_key(sp.bl, plot), 91u, 0u);
    let garden_share = max(0.42 - 0.38 * sp.dense, 0.04);
    var c = paint.town_earth.rgb;
    // (task D, winter) a garden is dug over from November to March: its green
    // goes to the winter soil of the fields, and the frost lies on that
    let bare = winter(sp.isle);
    let garden = mix(paint.garden.rgb, paint.soil_winter.rgb, 0.72 * bare);
    if (k < garden_share) {
        // a garden: beds of green and dug earth
        let rows = 0.5 + 0.5 * cos(TAU * dot(sp.p, vec2<f32>(0.6, 0.8)) / 0.011);
        let dug = mix(paint.garden_dug.rgb, paint.soil_winter.rgb * 0.93, 0.85 * bare);
        c = mix(garden, dug, rows * detail(90.0, sp.foot));
    } else if (k < garden_share + 0.3) {
        // cobbles
        c = paint.cobbles.rgb * (1.0 + 0.06 * vnoise(sp.p.x * 120.0, sp.p.y * 120.0, 97) * detail(120.0, sp.foot));
    }
    // far away the plots blend into the town's average ground
    let lod = detail(18.0, sp.foot);
    let avg = mix(paint.town_far.rgb, garden, garden_share * 0.8);
    c = mix(avg, c, lod);
    let edge = band(cut_edge(sp.bl, plot), 0.0016, sp.foot);
    c = mix(c, c * 0.84, edge * lod);
    return mottled(c, sp, 0.03);
}

// (task A) The open ground of a town, which is most of a town's ground: what
// lies between its streets and the fields. The close is cut once more into
// small closes, each within its hedge: a paddock, an orchard with its trees
// in rows, garden ground in beds, or a green of pale grass. From far off they
// run together into one deep green that is not the fields'.
fn town_edge(sp: Spot) -> vec3<f32> {
    let close = cut(sp.bl, sp.close, 6u, 7u);
    let key = field_key(sp.bl, close);
    let k = hash3(key, 95u, 0u);
    let k2 = hash3(key, 97u, 0u);
    // (a setting of the look, off as it stands: once the hills' closes are given a
    // tone of their own, a hill town's closes take it and are walled, not hedged)
    let apart = paint.close_grass_hills.rgb - paint.close_grass.rgb;
    let hills = sp.terr >= 2u && dot(apart, apart) > 1e-6;
    var turf = paint.close_grass.rgb;
    if (hills) {
        turf = paint.close_grass_hills.rgb;
    }
    let grass = grass_season(turf, sp.isle) * (0.95 + 0.1 * k2);
    var crown = paint.orchard.rgb;
    crown = mix(crown, paint.orchard_blossom.rgb, 0.7 * bell(sp.isle, 0.31, 0.045));
    crown = mix(crown, paint.hedge_autumn.rgb, 0.55 * bell(sp.isle, 0.84, 0.1));
    crown = mix(crown, grass, 0.7 * winter(sp.isle));
    var c = grass;
    var avg = grass;
    var hedged = 1.0;
    if (k < 0.3) {
        // a paddock, grazed short and worn in patches
        c *= 1.0 + 0.08 * vnoise(sp.p.x * 13.0, sp.p.y * 13.0, 471) * detail(13.0, sp.foot);
    } else if (k < 0.54) {
        // an orchard: trees in rows on grass, each with its shadow
        let a = TAU * k2;
        let q = vec2<f32>(cos(a) * sp.p.x - sin(a) * sp.p.y, sin(a) * sp.p.x + cos(a) * sp.p.y) / 0.0125;
        let at = (fract(q) - 0.5) * 0.0125;
        let sun = vec2<f32>(cos(a) * SUN_XZ.x - sin(a) * SUN_XZ.y, sin(a) * SUN_XZ.x + cos(a) * SUN_XZ.y);
        let seen = detail(80.0, sp.foot);
        let size = 0.0032 + 0.0012 * hash2(i32(floor(q.x)), i32(floor(q.y)), 473);
        c *= 1.0 - 0.2 * band(length(at + sun * 0.0022), size, sp.foot) * seen;
        c = mix(c, crown, band(length(at), size, sp.foot) * seen);
        avg = mix(grass, crown, 0.22);
        c = mix(avg, c, seen);
    } else if (k < 0.8) {
        // garden ground: beds of green and dug earth, dull in winter
        let a = TAU * k2;
        let rows = 0.5 + 0.5 * cos(TAU * dot(sp.p, vec2<f32>(cos(a), sin(a))) / 0.011);
        avg = mix(mix(paint.garden.rgb, paint.garden_dug.rgb, 0.5), paint.soil_winter.rgb, 0.3 * winter(sp.isle));
        c = mix(avg, mix(paint.garden.rgb, paint.garden_dug.rgb, rows), detail(90.0, sp.foot) * (1.0 - 0.5 * winter(sp.isle)));
    } else {
        // a green, or a drying ground: pale open grass
        c = grass_season(paint.pasture_pale.rgb, sp.isle);
        avg = c;
        hedged = 0.35;
    }
    c = mix(c, paint.water_meadow.rgb, 0.4 * sp.flood);
    // its hedge, with a little shade either side
    let e = cut_edge(sp.bl, close);
    var hw = HEDGE * 0.7;
    var hc = paint.hedge.rgb;
    hc = mix(hc, paint.hedge_autumn.rgb, 0.6 * bell(sp.isle, 0.84, 0.1));
    hc = mix(hc, paint.hedge_winter.rgb, 0.6 * winter(sp.isle));
    hc *= 1.0 + 0.14 * vnoise(sp.p.x * 60.0, sp.p.y * 60.0, 77) * detail(60.0, sp.foot);
    if (hills) {
        // a wall of the hills' stone, narrower than a hedge and the same all year
        hw = HEDGE * 0.5;
        hc = paint.field_wall.rgb * (1.0 + 0.1 * vnoise(sp.p.x * 80.0, sp.p.y * 80.0, 79) * detail(80.0, sp.foot));
    }
    c *= 1.0 - 0.1 * band(e, hw * 2.4, sp.foot);
    c = mix(c, hc, 0.9 * band(e, hw, sp.foot) * hedged);
    // far away the closes blend into the town edge's own green: deeper than
    // the fields, with its hedges and trees in it
    let size = min((close.hi.x - close.lo.x), (close.hi.y - close.lo.y)) * BLOCK;
    let lod = smoothstep(1.5, 4.0, size / max(sp.foot, 1e-5));
    c = mix(mix(avg, hc, 0.16), c, lod);
    return c;
}

// A filled square's park (world::TownCell::park): the last of the square's
// ground, kept open when the town built the rest of it whole. Mown grass,
// lighter and darker in stripes close to; a gravel walk round each close and
// one across it; and on wet ground (a river's floor) a pond. Its trees are
// put in with the other trees (scatter.rs).
fn park(sp: Spot) -> vec3<f32> {
    let close = sp.close;
    let key = field_key(sp.bl, close);
    let k = hash3(key, 99u, 0u);
    let lawn = grass_season(paint.pasture_light.rgb, sp.isle);
    let stripes = 0.5 + 0.5 * cos(TAU * dot(sp.p, vec2<f32>(cos(TAU * k), sin(TAU * k))) / 0.008);
    var c = lawn * (1.0 + 0.05 * (stripes - 0.5) * detail(120.0, sp.foot) * (1.0 - winter(sp.isle)));
    // a pond where the ground is wet: a round of water in the middle of the close
    let mid = 0.5 * (close.lo + close.hi);
    let from_mid = abs(sp.bl.uv - mid) / max(close.hi - close.lo, vec2<f32>(1e-5));
    let pond = sp.flood > 0.3 && k < 0.6;
    if (pond) {
        let r = length(from_mid * vec2<f32>(1.0, 1.3)) + 0.06 * vnoise(sp.p.x * 160.0, sp.p.y * 160.0, 475);
        let water = mix(paint.seabed_shelf.rgb, paint.river_thread.rgb, 0.4);
        c = mix(c, paint.rushes.rgb, smoothstep(0.36, 0.3, r));
        c = mix(c, water, smoothstep(0.31, 0.27, r));
    }
    // the walks: round the close, set in from its edge, and one across it
    let path = paint.yard_gravel.rgb * 1.08;
    let e = cut_edge(sp.bl, close) * BLOCK;
    let seen = detail(60.0, sp.foot);
    c = mix(c, path, 0.85 * band(abs(e - 0.006), 0.0012, sp.foot) * seen);
    let across = select(from_mid.x - from_mid.y, from_mid.x + from_mid.y - 1.0, k < 0.5);
    if (!pond) {
        c = mix(c, path, 0.85 * band(abs(across) * min(close.hi.x - close.lo.x, close.hi.y - close.lo.y) * BLOCK, 0.0012, sp.foot) * seen);
    }
    // its railings or hedge at the edge
    c = mix(c, paint.hedge.rgb, 0.7 * band(e, HEDGE * 0.5, sp.foot) * seen);
    return c;
}

// How much of works ground is laid with cinder and hard standing at a spot,
// 0 to 1: drifts a few hundred metres across with frayed edges, laid by a
// noise turned against the map and bent, and never by a tile, so that no
// edge of it runs along the map's axes (shader_twin.rs measures it).
fn works_drift(p: vec2<f32>) -> f32 {
    let t = vec2<f32>(0.8 * p.x - 0.6 * p.y, 0.6 * p.x + 0.8 * p.y);
    let q = t + 0.22 * vec2<f32>(vnoise(t.x * 1.9 + 4.1, t.y * 1.9 + 6.7, 191), vnoise(t.x * 1.9 + 8.3, t.y * 1.9 + 2.2, 192));
    let n = 0.7 * vnoise(q.x * 3.3, q.y * 3.3, 193) + 0.3 * vnoise(q.x * 8.9 + 1.7, q.y * 8.9 + 5.3, 197);
    return clamp(0.5 + 0.9 * n, 0.0, 1.0);
}

// Works ground: what lies between the works' own yards and the ways, both of
// which are drawn over it (the yards with the works, the ways as ribbons).
// Rough grass on made ground, worn to bare earth and spread with cinder and
// gravel in drifts. It has no lanes and no tiles of its own: until 26
// November 2026 it was cut into squares of 571 m on the map's axes, each its
// own colour, with lanes between, and a town of 2050 read as a board.
fn works_ground(sp: Spot) -> vec3<f32> {
    let d = works_drift(sp.p);
    let grass = mix(grass_season(paint.rough_grass.rgb, sp.isle), paint.yard.rgb, 0.5);
    // close to, the hard ground is cinder in one place and gravel in another
    let t = vec2<f32>(0.6 * sp.p.x + 0.8 * sp.p.y, -0.8 * sp.p.x + 0.6 * sp.p.y);
    let n = vnoise(t.x * 17.0, t.y * 17.0, 199);
    let hard_near = mix(paint.yard_cinder.rgb, paint.yard_gravel.rgb, smoothstep(-0.35, 0.35, n));
    let hard = mix(mix(paint.yard_cinder.rgb, paint.yard_gravel.rgb, 0.45), hard_near, detail(17.0, sp.foot));
    let c = mix(grass, hard, 0.85 * smoothstep(0.45, 0.85, d));
    return mottled(c, sp, 0.05);
}

fn derelict(sp: Spot) -> vec3<f32> {
    let n = vnoise(sp.p.x * 7.0, sp.p.y * 7.0, 97);
    let weeds = spots(n, 0.19, 7.0 * sp.foot, detail(7.0, sp.foot), 0.35);
    return mix(paint.derelict.rgb, paint.derelict_weeds.rgb, 0.6 * weeds);
}

// ------------------------------------------------------------------ marsh

// Marsh, over the open land of its parcels (Lexi, 3 December 2026: "You can start building marsh
// land"). Inland a fen: reed beds and sedge in patches, with dark pools in the hollows ringed with
// rushes. The reeds are green from June to September and stand dead and pale as straw the rest of
// the year; the pools are fuller in winter and spring and freeze in midwinter. By the sea (`salt`)
// a saltmarsh: a low grey-green sward, sea lavender in flower in late summer, cut by winding creeks
// of mud with bare pans between. Far off each pattern settles on its average, so a marsh keeps its
// tone from across the island.
fn marsh_ground(sp: Spot) -> vec3<f32> {
    let p = sp.p;
    let ph = sp.isle;
    let wint = winter(ph);
    // the fen: reed and sedge in beds a few hundred metres across, the reeds' fine grain over them
    let green = smoothstep(0.38, 0.47, ph) * (1.0 - smoothstep(0.68, 0.8, ph));
    let reed = mix(paint.marsh_reed_winter.rgb, paint.marsh_reed.rgb, green);
    let sedge = mix(mix(paint.marsh_sedge.rgb, paint.heath_brown.rgb, 0.45), paint.marsh_sedge.rgb, green);
    let bedn = 0.6 * vnoise(p.x * 9.0 + 3.1, p.y * 9.0 + 7.7, 151) + 0.4 * vnoise(p.x * 23.0, p.y * 23.0, 153);
    let beds = spots(bedn, 0.0, 23.0 * sp.foot, detail(9.0, sp.foot), 0.5);
    var fen = mix(sedge, reed, beds);
    fen *= 1.0 + 0.08 * vnoise(p.x * 70.0, p.y * 70.0, 155) * detail(70.0, sp.foot);
    // the pools, a fringe of rushes round each, only well into the marsh; more of them in winter
    // and in the spring floods
    let pn = 0.65 * vnoise(p.x * 16.0 + 1.3, p.y * 16.0 + 5.2, 157) + 0.35 * vnoise(p.x * 41.0, p.y * 41.0, 159);
    let thr = 0.44 - 0.07 * wint - 0.05 * bell(ph, 0.22, 0.1);
    let dp = detail(16.0, sp.foot);
    let deep = smoothstep(0.6, 0.85, sp.marsh);
    let fringe = spots(pn, thr - 0.09, 41.0 * sp.foot, dp, 0.16) * deep;
    let pool = spots(pn, thr, 41.0 * sp.foot, dp, 0.08) * deep;
    fen = mix(fen, paint.rushes.rgb, 0.6 * fringe);
    let water = mix(paint.marsh_pool.rgb, paint.marsh_ice.rgb, smoothstep(0.45, 0.85, sp.cold));
    fen = mix(fen, water, pool);
    if (sp.salt <= 0.0) {
        return fen;
    }
    // the saltmarsh: its sward, greyer and browner from autumn to spring, with the lavender's haze
    let summer = smoothstep(0.3, 0.42, ph) * (1.0 - smoothstep(0.74, 0.86, ph));
    var sm = mix(paint.saltmarsh_winter.rgb, paint.saltmarsh.rgb, summer);
    sm *= 1.0 + 0.06 * vnoise(p.x * 30.0, p.y * 30.0, 161) * detail(30.0, sp.foot);
    let lav = bell(ph, 0.6, 0.08) * spots(vnoise(p.x * 12.0 + 9.0, p.y * 12.0 + 2.0, 163), 0.1, 12.0 * sp.foot, detail(12.0, sp.foot), 0.4);
    sm = mix(sm, paint.saltmarsh_bloom.rgb, 0.5 * lav);
    // its creeks: winding lines of mud where a warped noise crosses nought, a few larger and many
    // smaller; and pans of bare mud, wet and shining, between them
    let q = p + 0.08 * vec2<f32>(vnoise(p.x * 5.0, p.y * 5.0, 165), vnoise(p.x * 5.0 + 7.0, p.y * 5.0 + 3.0, 167));
    let c1 = abs(vnoise(q.x * 6.0, q.y * 6.0, 169));
    let c2 = abs(vnoise(q.x * 17.0, q.y * 17.0, 171));
    let creeks = max(spots(-c1, -0.05, 9.0 * sp.foot, detail(40.0, sp.foot), 0.05), 0.8 * spots(-c2, -0.045, 25.0 * sp.foot, detail(110.0, sp.foot), 0.04));
    let pans = spots(vnoise(p.x * 26.0 + 4.0, p.y * 26.0 + 8.0, 173), 0.62, 26.0 * sp.foot, detail(26.0, sp.foot), 0.03);
    sm = mix(sm, mix(paint.mud.rgb, paint.marsh_ice.rgb, 0.25), 0.8 * pans);
    sm = mix(sm, paint.mud.rgb, creeks);
    return mix(fen, sm, sp.salt);
}

// How far off a spot its place is read where the field's cells' sides are not
// the land's (`field_cell`), `r` the most, by two noises of its own.
fn ragged_off(p: vec2<f32>, r: f32) -> vec2<f32> {
    return r * vec2<f32>(
        0.67 * vnoise(p.x * 1.9, p.y * 1.9, 211) + 0.33 * vnoise(p.x * 6.1, p.y * 6.1, 213),
        0.67 * vnoise(p.x * 1.9 + 9.2, p.y * 1.9 + 4.1, 217) + 0.33 * vnoise(p.x * 6.1 + 3.3, p.y * 6.1 + 7.7, 219),
    );
}

// The row of the field's numbers of the cell a spot is in, or -1 where it has
// none: kept in its first and third numbers, the remainder by 2048 and how many
// times it goes in (conditions.rs `ROW_SPLIT`), each a whole number a half float
// holds.
fn field_row(p: vec2<f32>) -> i32 {
    let t = textureLoad(field_tex, vec2<i32>(floor(p)), 0);
    return i32(round(t.x)) + 2048 * i32(round(t.z)) - 1;
}

// The row of the field's numbers of the place whose conditions the cell a spot
// is in has, or -1 across where the map has none there (conditions.rs `image`).
// Where the field says its cells' sides are not the land's (a game's land, a
// place to each cell: its third number, conditions.rs `Field::ragged`), the
// spot is read a little way off, so that each cell's place reaches ragged into
// its neighbours' and no straight side is drawn; but its own cell's where the
// one read off has none (the sea). How far off, by two noises of the spot's
// own (`ragged_off`), is what a click on a game's flowers reads too
// (conditions.rs `Field::drawn_at`, held to this by shader_twin.rs).
fn field_cell(p: vec2<f32>) -> vec2<i32> {
    if (ground_field.size.x <= 0.0 || p.x < 0.0 || p.y < 0.0 || p.x >= ground_field.size.x || p.y >= ground_field.size.y) {
        return vec2<i32>(-1, -1);
    }
    var row = field_row(p);
    let r = ground_field.size.z;
    if (r > 0.0 && row >= 0) {
        let q = clamp(p + ragged_off(p, r), vec2<f32>(0.0), ground_field.size.xy - vec2<f32>(0.001));
        let there = field_row(q);
        if (there >= 0) {
            row = there;
        }
    }
    return vec2<i32>(row, row);
}

// A game's land's river's floods at a spot (`h` its height as the rules read it) at a phase of the
// year: how far they stand over the ground, and how deep they are over it; under nought where they
// stand under it, as where no river's floods reach the spot's cell or the ground keeps no rivers'
// levels (the showcase's lands, the old island). The river is the cell's (the field's second
// number: conditions.rs `Field::floods`), its stage through the year its row at the foot of the
// field (`Field::stages`), read off the year's curve; its level and its depth at its mean flow are
// the mesh's, at each vertex the nearest river's (terrain.rs `one_chunks`). Ground lower than the
// river's level is counted at it: under the floods while they stand over the level, and dry while
// the river is low (newland/one_ground.rs `OneGround::flood_over`, which the kinds of ground read).
// How deep the floods must stand over the ground for it to be under them: a tenth of a metre
// (one_ground.rs `FLOOD_EDGE`), so that their edge lies where their depth fades through it and not
// along the mesh's squares.
const FLOOD_EDGE: f32 = 0.00015;

fn river_flood(in: VertexOutput, p: vec2<f32>, h: f32, ph: f32) -> vec2<f32> {
    var out = vec2<f32>(-1.0, 0.0);
    @if(VERTEX_COLORS) {
        let c = in.color;
        let inside = p.x >= 0.0 && p.y >= 0.0 && p.x < ground_field.size.x && p.y < ground_field.size.y;
        if (c.y > 0.0 && inside) {
            let line = i32(round(textureLoad(field_tex, vec2<i32>(floor(p)), 0).y));
            if (line > 0) {
                let row = i32(textureDimensions(field_tex).y) - line;
                var stage: array<f32, 12>;
                for (var q = 0; q < 3; q++) {
                    let s4 = textureLoad(field_tex, vec2<i32>(q, row), 0);
                    stage[q * 4] = s4.x;
                    stage[q * 4 + 1] = s4.y;
                    stage[q * 4 + 2] = s4.z;
                    stage[q * 4 + 3] = s4.w;
                }
                let rise = c.y * year_curve(stage, ph).x;
                out = vec2<f32>(rise - max(h - c.x, 0.0) - FLOOD_EDGE, c.x + rise - h);
            }
        }
    }
    return out;
}

// A layer of a place's numbers in the field, by its row (`field_cell`): under
// the map's cells and the covers' row.
fn field_layer(c: vec2<i32>, l: i32) -> vec4<f32> {
    return textureLoad(field_tex, vec2<i32>(l, i32(ground_field.size.y) + 1 + c.x), 0);
}

// A cover's colour as it grows, or at rest, the look's (`[ground_cover]`), from
// the field's row of them under the map's cells (conditions.rs `image`); the
// bare rock's the place's own (`FIELD_ROCK`).
fn cover_colour(c: vec2<i32>, i: i32, at_rest: bool) -> vec3<f32> {
    if (i == COVER_ROCK) {
        return field_layer(c, FIELD_ROCK).rgb;
    }
    return textureLoad(field_tex, vec2<i32>(i + select(0, COVERS, at_rest), i32(ground_field.size.y)), 0).rgb;
}

// Each kind of ground's share of a spot (rock, dry, fresh, moist, wet, shore),
// each laid over those before it (`laid`): fresh into dry into rock, with the
// rock coming through in slabs; the moist hollows; the shore, and the marsh's
// wet ground; from the kinds of ground's numbers there (`k`, sites.rs
// `SiteGrid`), the marsh's, and two noises of the spot's own (`n`, `fine`).
// A click on a flower reads them too (sites.rs `shares`, held to this by
// shader_twin.rs).
fn site_shares(k: vec4<f32>, marsh: f32, n: f32, fine: f32) -> array<f32, 6> {
    let slabs = k.r + 0.35 * (fine - 0.5) + 0.15 * (n - 0.5);
    var w: array<f32, 6>;
    w[2] = 1.0;
    w = laid(w, 1, smoothstep(0.1, 0.45, k.r + 0.2 * (n - 0.5)));
    w = laid(w, 0, smoothstep(0.62, 0.8, slabs));
    w = laid(w, 3, smoothstep(0.2, 0.7, k.g));
    w = laid(w, 5, smoothstep(0.3, 0.8, k.b));
    w = laid(w, 4, smoothstep(0.25, 0.6, marsh));
    return w;
}

// Shares of the kinds of ground with one more of them, `k`, laid over the rest
// as far as `a`: each of the rest kept as far as it shows through.
fn laid(w: array<f32, 6>, k: i32, a: f32) -> array<f32, 6> {
    var v = w;
    for (var i = 0; i < 6; i++) {
        v[i] *= 1.0 - a;
    }
    v[k] += a;
    return v;
}

// How far a flower of the ground is in flower (living.rs `Place::bloom`), by
// how far the year is rising and falling (`year_turn`) and how warm the
// months are, `at`, on land `cold` degrees colder than them: as they warm
// through `opens` to `ends` while the year rises, coming out over its first two
// degrees and over by the second; or, where `opens` is the higher, as they
// cool through them while it falls, coming over its first two and gone by the
// second, and later on the colder land (the late summer's flowers); or, where
// `ends` has `FLOWER_ACROSS` added to it, across the warmest weeks, from as
// they warm through `opens` to as they cool through `ends` (less it), the mark
// it is out over going from the one to the other as the year turns at its top
// (`turn`'s third number), and later on the colder land at either end
// (living.rs `Place::across`: the fireweed).
fn in_flower(turn: vec4<f32>, at: f32, cold: f32, opens: f32, ends: f32) -> f32 {
    if (ends > 0.5 * FLOWER_ACROSS) {
        let mark = mix(ends - FLOWER_ACROSS, opens, turn.z);
        return turn.w * smoothstep(mark, mark + 2.0, at - cold * (2.0 * turn.z - 1.0));
    }
    if (opens > ends) {
        let t = at + cold;
        return turn.y * (1.0 - smoothstep(opens - 2.0, opens, t)) * smoothstep(ends, ends + 2.0, t);
    }
    let t = at - cold;
    return turn.x * smoothstep(opens, opens + 2.0, t) * (1.0 - smoothstep(ends - 2.0, ends, t));
}

// How fast the ground is to be filling with the water to grow in, a share of
// it a month, for a flower that comes out as the rains come to be wholly out
// (living.rs `RAINS_COME`).
const RAINS_COME: f32 = 0.2;

// How far a flower of the ground that comes out as the rains come is in flower
// (living.rs `Place::rains_come`): as fast as the ground is filling with the
// water to grow in (`filling`, how fast the year's curve through the months'
// water rises, `year_curve`'s second number), as far as the month is warm
// enough to grow in (`warm`), so that the savanna's lilies and morning glories
// come up out of the dry ground with the first good rains, and the grass is up
// over them as the ground has its fill.
fn rains_come(filling: f32, warm: f32) -> f32 {
    return smoothstep(0.0, RAINS_COME, filling) * warm;
}

// How far a kind of ground has the water to grow in (living.rs
// `Place::water_on`): as the months have it (`wet`, read off the year's curve
// through their water), or wholly as far as it is a desert's floodplain's
// watered ground (`watered`, living.rs `watered`), as its grass greens.
fn water_on(wet: f32, watered: f32) -> f32 {
    return mix(wet, 1.0, watered);
}

// How a place's flower covers a spot (`flower_drifts`): how much its heads
// cover; how thick its bed's leaves are under them; how bright the head over the
// spot is, about its colour; how much its stalks cover, where it stands up close;
// and how dark its heads' shadows are on the ground there.
struct Bed {
    heads: f32,
    leaves: f32,
    bright: f32,
    stalks: f32,
    shade: f32,
}

// How a place's `f`th flower covers a spot, where it is out on `area` of the
// ground (its share of the kinds of ground there in its weeks, by
// `FLOWER_DRIFTS`), seen from the camera as `lean` says (`Spot::lean`).
// It grows in beds of its own, a quarter of a cell or so across (`FLOWER_BEDS`),
// few and small as it comes out and goes over and many and wide in the heart
// of its weeks, with a ragged edge (the spot moved by the finer noises `fine`
// and `speck`); each bed is thick with heads in its heart and thins to none at
// its edge, the ground showing between them (`flower_heads`), so that it reads
// as a bed of flowers and not as a patch of ground of another colour, as the
// drifts of the flower's colour all through did beside the toy ground's blobs
// (Lexi 161); up close its heads grow with the camera and stand on their
// stalks, a little narrower. Lying, as many heads cover as much of the ground
// at every distance, and the beds' share of it as they shrink below a pixel.
fn flower_drifts(p: vec2<f32>, f: i32, area: f32, fine: f32, speck: f32, foot: f32, lean: vec2<f32>) -> Bed {
    let d = detail(FLOWER_BEDS, foot);
    let a = min(area / (FLOWER_BED_THICK * FLOWER_HEAD_FILL), 1.0);
    var near = Bed(0.0, 0.0, 1.0, 0.0, 0.0);
    if (d > 0.0) {
        // (the heads FLOWER_HEAD_PX apart, of two sizes, each twice the other, the
        // larger going as the smaller come in as the camera nears, so that new heads
        // come up among the old ones and none swims; nearer than where they are
        // FLOWER_HEADS_MOST to a cell, those alone, growing with the camera, and
        // standing up as they grow, wholly an octave nearer)
        let fit = max(log2(1.0 / (FLOWER_HEAD_PX * max(foot, 1e-6))), log2(FLOWER_HEADS_LEAST));
        let most = floor(log2(FLOWER_HEADS_MOST) + 0.5);
        let lod = min(fit, most);
        let up = clamp(fit - most, 0.0, 1.0);
        let o = floor(lod);
        let t = lod - o;
        // (the bed's edge ragged with the finer noises, and drawn clean of them as the
        // heads stand, so that each head is there or not by where its own foot is in
        // the bed and is drawn whole)
        let q = (p + (1.0 - up) * 0.06 * vec2<f32>(fine, speck)) * FLOWER_BEDS;
        let lo = over_on(a);
        let hi = over_on(0.5 * a);
        // (thick where the noise is over the line of half the beds' share, and
        // thinning from there to their edge, over the line of all of it)
        let thick = smoothstep(lo, hi, vnoise(q.x, q.y, 191 + 20 * f));
        // (a standing head is drawn up to a square from its foot, so a spot that far
        // out of a bed may have one over it: the noise rises no faster than 3 a bed)
        var reach = thick > 0.0;
        if (up > 0.0) {
            let c = p * FLOWER_BEDS;
            reach = reach || vnoise(c.x, c.y, 191 + 20 * f) > lo - 3.0 * FLOWER_BEDS / exp2(o);
        }
        if (reach) {
            let bed = vec3<f32>(lo, hi, 1.0 - t);
            let big = flower_heads(p, o, 300 + 40 * f, thick * (1.0 - t), foot, lean, up, bed, 191 + 20 * f);
            var small = vec4<f32>(0.0, 1.0, 0.0, 0.0);
            if (t > 0.0) {
                small = flower_heads(p, o + 1.0, 300 + 40 * f, thick * t, foot, lean, up, vec3<f32>(lo, hi, t), 191 + 20 * f);
            }
            near = Bed(min(big.x + small.x, 1.0), thick, select(big.y, small.y, small.x > big.x), min(big.z + small.z, 1.0), max(big.w, small.w));
        }
    }
    return Bed(mix(area, near.heads, d), mix(FLOWER_BED_THICK * a, near.leaves, d), near.bright, near.stalks * d, near.shade * d);
}

// A flower's heads, 2^o of them to a cell across, each there as far as `there`
// says (none where it is nought, all where it is one) and the same heads
// always, each at a spot of its own in its square of the grid, of its own
// width and brightness, and lit on its side toward the sun as a cushion of
// petals is: how much they cover a spot (x), how bright the one over it is (y),
// how much their stalks cover it (z) and how dark their shadows are on it (w);
// below a pixel, their share of the ground (`FLOWER_HEAD_FILL` where all are
// there). The grid starts again every eight cells, so that its numbers stay
// small enough to be exact however fine it is.
//
// Up close, as far as `up` says, each stands on its stalk, `FLOWER_STALK` of a
// square high and a little more or less, its head `FLOWER_HEAD_UP` as wide as
// lying, and is drawn where the camera sees it,
// `lean` along the ground from its foot for each of its height (no more than a
// little over half a square, so that the three squares each way about the spot
// reach every head, stalk and shadow over it: seen from low, the stalks are
// drawn shorter); its stalk runs from its foot to it, and its shadow lies on the
// ground a little way off its foot, away from the sun; of two over the spot, the
// one nearer the camera is drawn over the other. A standing head is there as far
// as its own foot is in its bed, by the noise `b` and the lines `bed` says (the
// line of its edge, the line of its heart, and how much of the bed these heads
// are), and not as far as the spot is, so that it is drawn whole or not at all.
// Where it lies flat, it is as it was.
fn flower_heads(p: vec2<f32>, o: f32, s: i32, there: f32, foot: f32, lean: vec2<f32>, up: f32, bed: vec3<f32>, b: i32) -> vec4<f32> {
    let n = exp2(o);
    let wrap = floor(p * 0.125);
    let q = (p - 8.0 * wrap) * n;
    let c = floor(q);
    let seed = s + 13 * i32(o) + 7919 * i32(wrap.x) + 104729 * i32(wrap.y);
    let px = n * foot;
    let dt = detail(n, foot);
    if (up <= 0.0) {
        // (a head is never wider than half its square, so only the square the spot is
        // in and the three on the side of it nearest the spot can reach it)
        let toward = vec2<f32>(select(1.0, -1.0, q.x - c.x < 0.5), select(1.0, -1.0, q.y - c.y < 0.5));
        var cover = 0.0;
        var bright = 1.0;
        for (var j = 0; j < 2; j++) {
            for (var i = 0; i < 2; i++) {
                let at = c + vec2<f32>(f32(i), f32(j)) * toward;
                let ix = i32(at.x);
                let iy = i32(at.y);
                if (hash2(ix, iy, seed) < there) {
                    let h = hash2(ix, iy, seed + 3);
                    let r = FLOWER_HEAD * (0.7 + 0.3 * h);
                    let mid = at + vec2<f32>(hash2(ix, iy, seed + 1), hash2(ix, iy, seed + 2));
                    let k = 1.0 - smoothstep(r - 0.5 * px, r + 0.5 * px, length(q - mid));
                    if (k > cover) {
                        cover = k;
                        bright = (0.86 + 0.28 * fract(h * 7.31)) * (1.0 + 0.2 * dot(q - mid, SUN_XZ) / r);
                    }
                }
            }
        }
        return vec4<f32>(mix(there * FLOWER_HEAD_FILL, cover, dt), mix(1.0, bright, dt), 0.0, 0.0);
    }
    var lift = up * FLOWER_STALK * lean;
    lift = lift * min(1.0, 0.55 / max(length(lift), 1e-6));
    let fall = -0.25 * up * SUN_XZ;
    let low = floor(q - 0.5 * lift) - vec2<f32>(1.0);
    // (the two nearest the camera over the spot, each as how far from the camera
    // its foot is along the view, how much its head and its stalk cover the spot,
    // and how bright its head is there)
    var first = vec4<f32>(1e9, 0.0, 0.0, 1.0);
    var second = vec4<f32>(1e9, 0.0, 0.0, 1.0);
    var shade = 0.0;
    for (var j = 0; j < 3; j++) {
        for (var i = 0; i < 3; i++) {
            let at = low + vec2<f32>(f32(i), f32(j));
            let ix = i32(at.x);
            let iy = i32(at.y);
            let mid = at + vec2<f32>(hash2(ix, iy, seed + 1), hash2(ix, iy, seed + 2));
            let m = (mid / n + 8.0 * wrap) * FLOWER_BEDS;
            let k = hash2(ix, iy, seed);
            if (k < bed.z && k < bed.z * smoothstep(bed.x, bed.y, vnoise(m.x, m.y, b))) {
                let h = hash2(ix, iy, seed + 3);
                let r = FLOWER_HEAD * (0.7 + 0.3 * h) * mix(1.0, FLOWER_HEAD_UP, up);
                let tall = 0.8 + 0.4 * fract(h * 3.7);
                let top = mid + lift * tall;
                let kh = 1.0 - smoothstep(r - 0.5 * px, r + 0.5 * px, length(q - top));
                let stem = top - mid;
                let along = clamp(dot(q - mid, stem) / max(dot(stem, stem), 1e-6), 0.0, 1.0);
                let ks = (1.0 - smoothstep(0.5 * (FLOWER_STEM - px), 0.5 * (FLOWER_STEM + px), length(q - mid - along * stem))) * (1.0 - kh);
                shade = max(shade, 1.0 - smoothstep(0.8 * r - px, 0.8 * r + px, length(q - mid - fall * tall)));
                if (kh + ks > 0.0) {
                    let one = vec4<f32>(dot(mid, lift), kh, ks, (0.86 + 0.28 * fract(h * 7.31)) * (1.0 + 0.2 * dot(q - top, SUN_XZ) / r));
                    if (one.x < first.x) {
                        second = first;
                        first = one;
                    } else if (one.x < second.x) {
                        second = one;
                    }
                }
            }
        }
    }
    let behind = 1.0 - first.y - first.z;
    let heads = first.y + behind * second.y;
    let stalks = first.z + behind * second.z;
    let bright = select(second.w, first.w, first.y >= behind * second.y);
    return vec4<f32>(mix(there * FLOWER_HEAD_FILL, heads, dt), mix(1.0, bright, dt), stalks * dt, shade * max(1.0 - heads - stalks, 0.0) * dt);
}

// Midwinter, the 21st of December, as a date of the calendar's year (0 its
// turn): a phase of the year here is from it (living.rs `MIDWINTER`).
const MIDWINTER: f32 = 0.976;

// The year's curve through twelve months' values at a phase of the year (0
// midwinter, the 21st of December), and how fast it rises there, in their unit
// a month: each month's own value at its middle, and between two middles a
// cubic that runs on into the next with no corner at either and never goes
// past either month's value (living.rs `year_curve`: Fritsch and Carlson's).
fn year_curve(months: array<f32, 12>, ph: f32) -> vec2<f32> {
    var v = months;
    let u = fract(ph + MIDWINTER) * 12.0 - 0.5;
    let f = floor(u);
    let t = u - f;
    let a = (i32(f) + 12) % 12;
    let p0 = v[a];
    let p1 = v[(a + 1) % 12];
    let m0 = tangent(p0 - v[(a + 11) % 12], p1 - p0);
    let m1 = tangent(p1 - p0, v[(a + 2) % 12] - p1);
    let t2 = t * t;
    let t3 = t * t * t;
    let value = (2.0 * t3 - 3.0 * t2 + 1.0) * p0 + (t3 - 2.0 * t2 + t) * m0 + (3.0 * t2 - 2.0 * t3) * p1 + (t3 - t2) * m1;
    let slope = 6.0 * (t2 - t) * (p0 - p1) + (3.0 * t2 - 4.0 * t + 1.0) * m0 + (3.0 * t2 - 2.0 * t) * m1;
    return vec2<f32>(value, slope);
}

// (the curve's slope at a month's middle, from the months' steps either side:
// none where it is the highest or the lowest of them)
fn tangent(x: f32, y: f32) -> f32 {
    if (x * y > 0.0) {
        return 2.0 * x * y / (x + y);
    }
    return 0.0;
}

// How fast the year warms (°C a month) for it to be rising wholly, and how far
// its first harmonic swings either way of its mean for its flowers that open as
// it warms to open not at all and wholly (living.rs `RISING` and `SWING`).
const RISING: f32 = 0.1;
const SWING_FROM: f32 = 0.5;
const SWING_TO: f32 = 1.5;

// How far twelve months are on the year's rise at a phase of it, and on its
// fall, each 0 to 1 (living.rs `rising`): on their first harmonic's rising
// half, or its falling half, and a month either side of it, as fast as the
// year's curve rises there, or falls, up to `RISING`; and as far as the year
// swings at all. Then which way they are going, 1 rising and 0 falling, a half
// where the year is level, and how far the year swings at all (living.rs
// `heading`). `slope` is the year's curve's own at `ph` (`year_curve`'s second
// number), which the caller has worked out already.
fn year_turn(months: array<f32, 12>, ph: f32, slope: f32) -> vec4<f32> {
    var v = months;
    var c = 0.0;
    var s = 0.0;
    for (var m = 0; m < 12; m++) {
        let x = 6.2831855 * ((f32(m) + 0.5) / 12.0 - MIDWINTER);
        c += v[m] * cos(x);
        s += v[m] * sin(x);
    }
    let since = fract(ph - atan2(s, c) / 6.2831855);
    let swung = smoothstep(SWING_FROM, SWING_TO, length(vec2<f32>(c, s)) / 6.0);
    var turn = vec4<f32>(0.0, 0.0, smoothstep(-RISING, RISING, slope), swung);
    if (since >= 0.5 - 1.0 / 12.0 || since < 1.0 / 12.0) {
        turn.x = smoothstep(0.0, RISING, slope) * swung;
    }
    if (since < 0.5 + 1.0 / 12.0 || since >= 1.0 - 1.0 / 12.0) {
        turn.y = smoothstep(0.0, RISING, -slope) * swung;
    }
    return turn;
}

// What has fallen as snow and lies at the middle of month `m`, on land `cold`
// degrees colder than the months: each month back, as far as it was under
// freezing (from 2 °C over it to 2 under), adds what fell in it and keeps what
// fell before it; and the month a thaw is in keeps it all, as far as the year
// is rising (`thaw`).
fn fallen_by(temp: array<f32, 12>, rain: array<f32, 12>, cold: f32, m: i32, thaw: f32) -> f32 {
    var t = temp;
    var r = rain;
    var fallen = 0.0;
    var keep = 1.0;
    for (var q = 0; q < 12; q++) {
        let i = (m - q + 12) % 12;
        let lies = smoothstep(2.0, -2.0, t[i] - cold);
        fallen += r[i] * lies * keep;
        keep *= select(lies, lies + (1.0 - lies) * thaw, q == 0);
        if (keep < 0.01) {
            break;
        }
    }
    return fallen;
}

// How far the snow lies on level ground at a phase of the year, 0 to 1, on land
// `cold` degrees colder than the months (living.rs `Place::snow_at`): as deep
// as has fallen and lies, between the months' middles as far from the one to
// the next as the year has gone, and what is falling now; where the year is
// below freezing, and in a thaw (as fast as the year warms) not until it is a
// few degrees above, the more the deeper it lies. `now` is the year's curve
// through the months at `ph` (`year_curve`), which the caller has already.
fn snow_lying(temp: array<f32, 12>, rain: array<f32, 12>, cold: f32, ph: f32, now: vec2<f32>) -> f32 {
    let thaw = smoothstep(0.0, 1.0, now.y);
    let u = fract(ph + MIDWINTER) * 12.0 - 0.5;
    let a = (i32(floor(u)) + 12) % 12;
    let by = fallen_by(temp, rain, cold, a, thaw);
    let fallen = year_curve(rain, ph).x + by + (fallen_by(temp, rain, cold, (a + 1) % 12, thaw) - by) * (u - floor(u));
    let melt = thaw * clamp(0.25 * sqrt(fallen), 0.0, 4.0);
    return smoothstep(1.0 + melt, -3.0 + melt, now.x - cold) * smoothstep(4.0, 24.0, fallen);
}

// How far the snow that lies at a spot (`snow_lying`) covers it, 0 to 1: its edge clean, as the
// ground's blobs' are, and a little less on the crests' bare rock (`crest`, the kinds of ground's
// first number there), which the wind sweeps. `fine` is the spot's fine noise
// (`conditions_ground`'s).
fn snow_cover(snow: f32, sp: Spot, crest: f32, fine: f32) -> f32 {
    let p = sp.p;
    let soft = clamp(1.2 * snow + 0.25 * vnoise(p.x * 4.1, p.y * 4.1, 185) - 0.12, 0.0, 1.0);
    let cover = mix(soft, band(0.5, soft, max(4.0 * sp.foot, 0.0001)), detail(4.1, sp.foot));
    let swept = 1.0 - 0.4 * smoothstep(0.6, 0.9, crest + 0.3 * (fine - 0.5));
    return cover * swept;
}

// From how many degrees over freezing, on the year's curve through the months, no snow lies at
// all: `snow_lying`'s thaw melts it from four degrees over at most (held by shader_twin.rs).
const SNOW_NONE_OVER: f32 = 5.0;

// The snow a place's months lay at a spot of its cell (`cell`), as far as it covers it
// (`snow_lying`, `snow_cover`), as `conditions_ground` lays it: for a farmed land's ground the
// game farms, digs and builds on, which is not drawn from them, so that its arable is under the
// same snow as the pasture, the heath and the wood beside it, and not the region's snow line's
// (in January on planet 7 at 56° north the pastures lay white and the arable between them bare).
// Where the month is too warm for any, its rain is not read.
fn place_snow(cell: vec2<i32>, sp: Spot) -> f32 {
    let k = textureSampleLevel(sites_tex, sites_sampler, sp.p / ground_field.size.xy, 0.0);
    var temp: array<f32, 12>;
    for (var q = 0; q < 3; q++) {
        let t4 = field_layer(cell, 1 + q);
        temp[q * 4] = t4.x;
        temp[q * 4 + 1] = t4.y;
        temp[q * 4 + 2] = t4.z;
        temp[q * 4 + 3] = t4.w;
    }
    let now = year_curve(temp, sp.ph);
    if (now.x - k.a >= SNOW_NONE_OVER) {
        return 0.0;
    }
    var rain: array<f32, 12>;
    for (var q = 0; q < 3; q++) {
        let r4 = field_layer(cell, 4 + q);
        rain[q * 4] = r4.x;
        rain[q * 4 + 1] = r4.y;
        rain[q * 4 + 2] = r4.z;
        rain[q * 4 + 3] = r4.w;
    }
    return snow_cover(snow_lying(temp, rain, k.a, sp.ph, now), sp, k.r, vnoise(sp.p.x * 9.0, sp.p.y * 9.0, 183));
}

// ------------------------------------------------------------------ the ground in blobs

// The ground its conditions say is painted as the old ground was, in blobs of clean colour (Lexi,
// 12 December 2026, note 150: "The old ground looked better. We theorise that it looked more
// toy-like instead of being faux-realistic. The variation in ground is good but the overall look
// is not"; and the next day, "Both shapes and colours are off"): each blob one kind of ground of
// those that lie there, and of its covers (the meadow, a woods' floor, the heath, the straw of a
// dry summer) one, at one of four tones between its colour at rest and its green, with a clean
// edge between one blob and the next; and not every kind and every cover mixed into every spot at
// its own share, with soft blotches over it. Each is picked where a number that changes smoothly
// over the ground (`even`) is under its share, so that the blobs are round and as much of the
// ground is each kind and each cover as before, and as green: from far off, where the blobs are
// smaller than a pixel or two, it is the mix it was (`detail`).
//
// How many blobs to a cell, near enough, each way: of the kinds of ground, of the covers, of the
// tones and of the shades.
const BLOB_KIND: f32 = 1.6;
const BLOB_COVER: f32 = 1.2;
const BLOB_TONE: f32 = 1.0;
const BLOB_SHADE: f32 = 1.9;

// A number from nought to one that changes smoothly over the ground, `f` blobs to a cell, as often
// at each stretch of its range as at any other: the noise's own spread evened out by a curve fitted
// to it (to within a hundredth; a share of a fifth of the ground is a fifth to within a five
// hundredth), so that a cover with a fifth of the ground has a fifth of the blobs. It changes by
// some 0.8 `f` over a cell, and by 1.5 `f` where it changes fastest of nine spots in ten.
fn even(p: vec2<f32>, f: f32, s: i32) -> f32 {
    let q = p * f;
    let n = 0.7 * vnoise(q.x, q.y, s) + 0.3 * vnoise(q.x * 2.3 + 5.1, q.y * 2.3 + 1.7, s + 1);
    let n2 = n * n;
    return clamp(0.5 + n * (1.1024 + n2 * (-1.0473 + n2 * (0.4696 - 0.0102 * n2))), 0.0, 1.0);
}

// How far each kind of ground is the one a number `r` picks, against their shares `w`
// laid end to end from nought to one: wholly the one whose stretch `r` is in, and between it and
// the next over `fw` (a pixel's worth of `r`), so that the edge is clean.
fn picked(w: array<f32, 6>, r: f32, fw: f32) -> array<f32, 6> {
    var share = w;
    var v: array<f32, 6>;
    var upto = 0.0;
    var below = 0.0;
    for (var s = 0; s < 6; s++) {
        upto += share[s];
        let reach = select(band(r, upto, fw), 1.0, s == 5);
        v[s] = reach - below;
        below = reach;
    }
    return v;
}

// The same of a kind of ground's three covers, by their shares `s.x`, `s.y` and the rest.
fn slots(s: vec2<f32>, r: f32, fw: f32) -> vec3<f32> {
    let a = band(r, s.x, fw);
    let b = band(r, s.x + s.y, fw);
    return vec3<f32>(a, b - a, 1.0 - b);
}

// How far a cover is laid at a spot by where the plants stand there (`under`,
// `floor_tex`: how far the spot is the woods' floor and how far the open
// ground's, over their means): a plants' floor by the first, the open ground's
// by the second, and the rest as they are (`COVERS_FLOOR`, `COVERS_OPEN`).
fn laid_by(cover: i32, under: vec2<f32>) -> f32 {
    let bit = 1u << u32(cover);
    if ((COVERS_FLOOR & bit) != 0u) {
        return under.x;
    }
    if ((COVERS_OPEN & bit) != 0u) {
        return under.y;
    }
    return 1.0;
}

// A kind of ground's three covers' shares (`s`, the third the rest), each as
// far as the spot is what it covers (`laid_by`), summing to one again: the
// woods' floor under the trees and the open ground in the gaps between them;
// as they are where none of the three is laid there. (Named apart from `laid`,
// a toy island's kinds of ground laid one over another.)
fn laid_where(s: vec2<f32>, covers: vec3<i32>, under: vec2<f32>) -> vec2<f32> {
    let v = vec3<f32>(s.x, s.y, max(1.0 - s.x - s.y, 0.0)) * vec3<f32>(laid_by(covers.x, under), laid_by(covers.y, under), laid_by(covers.z, under));
    let sum = v.x + v.y + v.z;
    if (sum <= 0.0) {
        return s;
    }
    return v.xy / sum;
}

// How green a blob is, as a step of four (nought, a third, two thirds, wholly), where the ground
// is `g` green, the blob a little sooner or later than the rest by its number `r` (`fw` a pixel's
// worth of it): half way through a season the ground is blobs of green and of straw and the two
// tones between, and not all of it the olive between them.
fn blob_green(g: f32, r: f32, fw: f32) -> f32 {
    let s = clamp(g + 0.5 * (r - 0.5), 0.0, 1.0) * 3.0;
    return (floor(s) + band(0.5, fract(s), max(1.5 * fw, 0.001))) / 3.0;
}

// The ground's colour in blobs at `p` (in cells, of the place whose row is `cell`): the kind of
// ground picked there of the kinds' shares `w` (`picked`), and of its covers the one picked
// (`slots`), as it grows and at rest, which may be another cover (the grass green in the rains is
// straw out of them, an evergreen wood's dark floor its fallen leaves through a dry season); at the
// tone it is at (`blob_green`, as green as `g` says: `g.x` the open ground's, `g.y` a woods'
// floor's, which greens as the broadleaves leaf, and `g.zw` the same on the watered kinds); at one
// of two shades; each cover as far as the spot is what it covers, by where the
// plants stand (`laid_where`, `under`). `foot` is a pixel's footprint in cells.
fn blob_colour(cell: vec2<i32>, p: vec2<f32>, w: array<f32, 6>, g: vec4<f32>, under: vec2<f32>, foot: f32) -> vec3<f32> {
    // (each read a little way off by a slow noise, so that the blobs are lobed)
    let q = p + 0.15 * vec2<f32>(vnoise(p.x * 0.9 + 1.9, p.y * 0.9 + 6.1, 223), vnoise(p.x * 0.9 + 7.3, p.y * 0.9 + 3.4, 225));
    let f = vec4<f32>(BLOB_KIND, BLOB_TONE, BLOB_SHADE, BLOB_COVER);
    let r = vec4<f32>(even(q, f.x, 231), even(q, f.y, 233), even(q, f.z, 235), even(q, f.w, 237));
    let fw = max(1.5 * f * foot, vec4<f32>(0.0005));
    let k = picked(w, r.x, fw.x);
    var c = vec3<f32>(0.0);
    for (var s = 0; s < 6; s++) {
        if (k[s] > 0.0) {
            let a = field_layer(cell, FIELD_PICKS + 2 * s);
            let b = field_layer(cell, FIELD_PICKS + 2 * s + 1);
            let covers = vec3<i32>(i32(round(a.x)), i32(round(a.y)), i32(round(a.z)));
            let wg = slots(laid_where(vec2<f32>(a.w, b.x), covers, under), r.w, fw.w);
            let wr = slots(laid_where(b.yz, covers, under), r.w, fw.w);
            let gs = select(g.xy, g.zw, s >= 3);
            var green = vec3<f32>(0.0);
            var rest = vec3<f32>(0.0);
            var grow = 0.0;
            for (var j = 0; j < 3; j++) {
                if (wg[j] > 0.0) {
                    green += wg[j] * cover_colour(cell, covers[j], false);
                    grow += wg[j] * select(gs.x, gs.y, covers[j] == COVER_WOODLAND);
                }
                if (wr[j] > 0.0) {
                    rest += wr[j] * cover_colour(cell, covers[j], true);
                }
            }
            c += k[s] * mix(rest, green, blob_green(grow, r.y, fw.y));
        }
    }
    return c * (0.96 + 0.08 * band(0.5, r.z, fw.z));
}

// The ground of a cell with conditions, from them alone (conditions.rs): each
// kind of ground where it lies (sites.rs), between its colour at rest and its
// green by the month as cold as the spot is, over a little of the ground of its
// own class (`lc`: a real place's land keeps some of the woods' floor's glades
// and rides), and under the snow where the month is below freezing at that
// height: the crests and the hollows white first and longest, the bare rock
// blown clear.
//
// The months are read off the year's curve through them (`year_curve`, Pink 3,
// Lexi, 9 December 2026: "use a continuous year rather than numbered months"),
// so that the season goes on through a month's middle with no corner, as it
// went on in straight lines between them.
//
// A month is one to grow in as far as it has the water to grow in (by its own
// rain against its warmth where the winter is cold, by the water the ground
// holds where it is mild: living.rs `Place::water_year`, so Ouro Preto's campo
// is straw from its dry winter until the rains have filled the ground, and not
// greened by September's first showers) and is warm enough, in patches where
// the season comes a little sooner or later. A woods' floor greens as the
// broadleaves leaf, from about 5 to 10 °C, and lies under their brown leaves
// the rest of the year however mild it is. Each of the flowers that live
// there, up to three, lies in drifts of its own as the months warm through its
// bloom, as far as the year is rising (the bluebells of the Severn's woods in
// April and May), or as they cool through it, as far as the year is falling
// (the late summer's), on as much of each kind of ground as it carpets and as
// far as that ground has the water to grow in (`year_turn`, `in_flower`,
// `water_on`), or however dry it is where its roots are deep (`FLOWER_DEEP`);
// or as the rains come (`rains_come`).
//
// The snow is as deep as has fallen since the last month above freezing, and
// lies where the month is below it: so up the hills it comes sooner and stays
// longer (a dry cold place lies bare, as Kashgar does; a cold one keeps all its
// winter's snow, as Yakutsk does). A month about freezing, from 2 °C over it to
// 2 under, keeps the more of what falls in it and of what lay before it the
// colder it is, so that the snow deepens up a hill as its months there go
// under freezing, and not all at once at the height where one of them does
// (Hustai's October, a degree over freezing in its valleys and two under on its
// ridge, drew the snow on its flanks with a hard edge). In spring a deep
// winter's snow takes a while to melt: it lies until the month is a few degrees
// above freezing (four, for some 250 mm of water in it, as a Swedish coast's
// winter has), and the month the thaw is in still counts the winter's snow
// before it, as far as the year warms (`snow_lying`).
//
// Its fourth number is how far the snow covers the spot (`snow_cover`), for the walls and hedges
// drawn over it.
fn conditions_ground(cell: vec2<i32>, head: vec4<f32>, lc: vec3<f32>, sp: Spot) -> vec4<f32> {
    let p = sp.p;
    let k = textureSampleLevel(sites_tex, sites_sampler, p / ground_field.size.xy, 0.0);
    let cold = k.a;
    var temp: array<f32, 12>;
    var rain: array<f32, 12>;
    var water: array<f32, 12>;
    for (var q = 0; q < 3; q++) {
        let t4 = field_layer(cell, 1 + q);
        let r4 = field_layer(cell, 4 + q);
        let w4 = field_layer(cell, 7 + q);
        temp[q * 4] = t4.x;
        temp[q * 4 + 1] = t4.y;
        temp[q * 4 + 2] = t4.z;
        temp[q * 4 + 3] = t4.w;
        rain[q * 4] = r4.x;
        rain[q * 4 + 1] = r4.y;
        rain[q * 4 + 2] = r4.z;
        rain[q * 4 + 3] = r4.w;
        water[q * 4] = w4.x;
        water[q * 4 + 1] = w4.y;
        water[q * 4 + 2] = w4.z;
        water[q * 4 + 3] = w4.w;
    }
    // (midwinter, the season's nought, is the 21st of December)
    let now = year_curve(temp, sp.ph);
    let at = now.x;
    let t = at - cold;
    let wet = year_curve(water, sp.ph);
    let warm = smoothstep(-2.0, 8.0, t);
    let grow = wet.x * warm;
    let snow = snow_lying(temp, rain, cold, sp.ph, now);
    let n = vnoise(p.x * 2.3, p.y * 2.3, 181);
    let fine = vnoise(p.x * 9.0, p.y * 9.0, 183);
    let g_open = clamp(grow, 0.0, 1.0);
    let leafing = smoothstep(5.0, 10.0, t + 1.5 * (n - 0.5));
    let g_woods = g_open * leafing;
    // (the moist ground, the wet and the shores of a place whose river waters its floodplain the
    // year round, living.rs `watered`, as far as it is a desert, the head's fourth number under
    // nought: as far as the month is warm enough, whatever the rain, the edge ragged by a degree
    // and a half either way, so that Cairo's, never under 14 °C, is wholly)
    let watered = max(-head.w, 0.0);
    let g_watered = mix(g_open, smoothstep(-2.0, 8.0, t + 3.0 * (n - 0.5)), watered);
    let g_watered_woods = g_watered * leafing;
    // each kind of ground's share of the spot (`site_shares`)
    var w = site_shares(k, sp.marsh, n, fine);
    // their colours, the moist ground, the wet and the shore greening as
    // watered: in blobs, each one cover of one kind at one tone
    // (`blob_colour`), and far off, where the blobs are too small to see,
    // mixed by their shares, only where the blobs are not wholly seen
    // (gone by the time the kinds' blobs are some three pixels across)
    let seen = detail(2.0 * BLOB_KIND, sp.foot);
    var mixed = vec3<f32>(0.0, 0.0, 0.0);
    if (seen < 1.0) {
        for (var s = 0; s < 6; s++) {
            if (w[s] > 0.0) {
                let on_watered = s >= 3;
                let gr = field_layer(cell, FIELD_GREEN + s);
                let g = mix(select(g_open, g_watered, on_watered), select(g_woods, g_watered_woods, on_watered), gr.a);
                mixed += w[s] * mix(field_layer(cell, FIELD_REST + s).rgb, gr.rgb, g);
            }
        }
    }
    // (how far the spot is the woods' floor and how far the open ground, by where
    // the plants stand: the showcase's real places' and a game's woods, sites.rs
    // `SiteGrid::floors`; the mean elsewhere), read a little way off by a noise
    // about a tree's spacing across, so that a gap between the trees is frayed
    // and not a round spot)
    let fray = 0.07 * vec2<f32>(vnoise(p.x * 5.0 + 2.3, p.y * 5.0 + 8.9, 241), vnoise(p.x * 5.0 + 6.7, p.y * 5.0 + 1.3, 243));
    let under = textureSampleLevel(floor_tex, sites_sampler, (p + fray) / ground_field.size.xy, 0.0).xy;
    var col = mixed;
    if (seen > 0.0) {
        col = mix(mixed, blob_colour(cell, p, w, vec4<f32>(g_open, g_woods, g_watered, g_watered_woods), under, sp.foot), seen);
    }
    // the place's flowers, each in beds of its own, its heads over its leaves
    // (`flower_drifts`), as many and as wide as it carpets the kinds of ground
    // here, in its weeks (`in_flower`), or as the rains come where its weeks are
    // its two temperatures the same (`rains_come`): as many as the place has
    // (the head's third number), and the drifts only where one is out; one of
    // the woods' floor alone under the trees, and one of the open ground alone
    // in the gaps between them, as far as the spot is that over its mean
    // (`floor_tex`), so that the bluebells and the anemones are drawn under the
    // oaks and the buttercups between them, as many as before
    let flowers = i32(head.z);
    if (flowers > 0) {
        // (their stalks, up close, the green of the ground's leaves, darker)
        let stem = col * FLOWER_LEAF_SHADE * FLOWER_STEM_SHADE;
        let turn = year_turn(temp, sp.ph, now.y);
        let speck = vnoise(p.x * 23.0, p.y * 23.0, 187);
        for (var f = 0; f < FLOWERS; f++) {
            if (f >= flowers) {
                break;
            }
            let l = FIELD_FLOWERS + 3 * f;
            let a = field_layer(cell, l);
            let b = field_layer(cell, l + 1);
            let e = field_layer(cell, l + 2);
            let deep = e.w > 0.5 * FLOWER_DEEP;
            let grows = e.w - select(0.0, FLOWER_DEEP, deep);
            let lies = select(1.0, select(under.y, under.x, grows > 0.0), grows != 0.0);
            // (one that goes by the warmth only as far as its ground has the water to
            // grow in, the rock, the dry and the fresh ground as the months have it
            // and the moist, the wet and the shore as a desert's floodplain does:
            // `water_on`, but where its roots are deep; one that comes out as the
            // rains come, with them)
            var weeks: f32;
            var water = vec2<f32>(1.0, 1.0);
            if (a.w == b.x) {
                weeks = rains_come(wet.y, warm);
            } else {
                weeks = in_flower(turn, at, cold, a.w, b.x);
                if (!deep) {
                    water = vec2<f32>(wet.x, water_on(wet.x, watered));
                }
            }
            let share = min(lies * ((w[0] * b.y + w[1] * b.z + w[2] * b.w) * water.x + (w[3] * e.x + w[4] * e.y + w[5] * e.z) * water.y), 1.0);
            let out = share * weeks;
            if (out > 0.0) {
                let fl = flower_drifts(p, f, FLOWER_DRIFTS * out, fine, speck, sp.foot, sp.lean);
                col = mix(col, col * FLOWER_LEAF_SHADE, FLOWER_LEAVES * fl.leaves);
                col *= 1.0 - FLOWER_SHADOW * fl.shade;
                col = mix(col, stem, fl.stalks);
                col = mix(col, a.rgb * fl.bright, fl.heads);
            }
        }
    }
    col = mix(lc, col, head.x);
    let white = snow_cover(snow, sp, k.r, fine);
    return vec4<f32>(mix(col, paint.snow.rgb, white), white);
}

fn class_colour(cls: u32, sp: Spot) -> vec3<f32> {
    var c: vec3<f32>;
    // just outside a wood, and outside a heath where the plough comes up to
    // it, the ground is rough with scrub (world::SCRUB); a pasture grades
    // into the moor by itself
    let seen = 1.0 - smoothstep(0.006, 0.02, sp.foot);
    let by_wood = smoothstep(0.42, 0.5, sp.wood) * seen;
    let by_heath = smoothstep(0.42, 0.5, sp.heath) * seen;
    switch cls {
        case FARM: {
            c = fields(sp, false);
            let scrub = 0.85 * max(by_wood, by_heath);
            if (scrub > 0.0) {
                c = mix(c, rough(sp), scrub);
            }
            c = hedged(c, sp);
        }
        case PASTURE: {
            c = fields(sp, true);
            if (by_wood > 0.0) {
                c = mix(c, rough(sp), 0.85 * by_wood);
            }
            c = hedged(c, sp);
        }
        case WOOD: { c = wood_floor(sp); }
        case HEATH: { c = heath(sp); }
        case QUARRY: { c = mottled(paint.quarry.rgb, sp, 0.06); }
        case CLAYPIT: { c = mottled(paint.clay_pit.rgb, sp, 0.08); }
        case IRONMINE: { c = mottled(paint.iron_mine.rgb, sp, 0.08); }
        case COALMINE: { c = mottled(paint.colliery.rgb, sp, 0.12); }
        case WORKS: { c = works_ground(sp); }
        case URBAN: {
            // (task A) built-up ground, or the open closes of the town's edge
            // From across the island the houses are a pixel or less, and the
            // ground stands for them as a map-maker draws a town, as a mass:
            // the roofs of the built-up closes run together, the more of them
            // the fuller the cell, and the gardens between take their tone by
            // how full the cell is, so an old middle is one mass and the young
            // ground at a town's edge is closes with a thread of roofs through
            // them. A town in the hills is slate over stone.
            // The mass is the town's blocks, not its square: the streets between its closes
            // are left the light of its ground, as a town plan draws them, some 12 m wide and
            // never under half a pixel, so that from across the island a town is the shape of
            // its streets and blocks and not a dark square for each 2 km it fills.
            let roofs = select(paint.town_roofs_far.rgb, paint.town_roofs_far_hills.rgb, sp.terr >= 2u);
            let mass = ground.town_kept * sp.far;
            let street = band(cut_edge(sp.bl, sp.close), max(0.003, 0.5 * sp.foot), sp.foot) * mass;
            if (sp.town_open && sp.filled) {
                // a filled square's park: from far off a deep green in the roofs
                c = mix(park(sp), roofs, mass * 0.25);
            } else if (sp.town_open) {
                c = mix(town_edge(sp), roofs, mass * 0.9 * sp.dense * (1.0 - street));
            } else {
                c = mix(town(sp), roofs, mass * (0.42 + 0.45 * sp.dense) * (1.0 - street));
                c = mix(c, paint.cobbles.rgb, 0.8 * street);
            }
        }
        case DERELICT: { c = derelict(sp); }
        case SEA: {
            // land that lies in a sea cell: rough coastal grass
            c = paint.heath.rgb;
        }
        default: { c = rough(sp); }
    }
    // marsh over the open land of its parcels, its hedges and walls with it: nobody fences a marsh;
    // and over a wood's floor, where no tree stands on it (scatter.rs)
    if (sp.marsh > 0.0 && (cls == FARM || cls == PASTURE || cls == HEATH || cls == WOOD)) {
        c = mix(c, marsh_ground(sp), smoothstep(0.3, 0.75, sp.marsh));
    }
    // (the frost lies on a wood's floor, which the trees hide, and far off the canopy they were)
    var frost = sp.frost;
    if ((cls == URBAN && !sp.town_open) || cls == WORKS) {
        frost *= 0.6;
    } else if (cls != FARM && cls != PASTURE) {
        // fields() lays its own rock and snow under the hedges
        c = mix(c, paint.rock.rgb, sp.rock);
        c = mix(c, paint.snow.rgb, sp.snow);
        if (cls == HEATH) {
            // heath that has grown over an intake: its walls still stand
            c = hedged(c, sp);
        }
    }
    return mix(c, paint.frost.rgb, frost);
}

fn debug_colour(cls: u32) -> vec3<f32> {
    var c = vec3<f32>(0.5);
    switch cls {
        case SEA: { c = vec3<f32>(0.0, 0.0, 1.0); }
        case FARM: { c = vec3<f32>(1.0, 1.0, 0.0); }
        case PASTURE: { c = vec3<f32>(0.0, 1.0, 0.0); }
        case WOOD: { c = vec3<f32>(0.0, 0.5, 0.0); }
        case HEATH: { c = vec3<f32>(1.0, 0.0, 1.0); }
        case QUARRY: { c = vec3<f32>(0.0, 1.0, 1.0); }
        case CLAYPIT: { c = vec3<f32>(1.0, 0.5, 0.0); }
        case IRONMINE: { c = vec3<f32>(0.5, 0.0, 0.0); }
        case COALMINE: { c = vec3<f32>(0.5, 0.0, 1.0); }
        case WORKS: { c = vec3<f32>(1.0, 0.0, 0.0); }
        case URBAN: { c = vec3<f32>(0.0, 0.5, 1.0); }
        case DERELICT: { c = vec3<f32>(0.5, 1.0, 0.5); }
        default: {}
    }
    return c;
}

// ------------------------------------------------------------------ the map overlay

fn overlay_tap(c: vec2<i32>) -> vec4<f32> {
    let lim = vec2<i32>(i32(ground.width) - 1, i32(ground.height) - 1);
    return textureLoad(overlay_cells, clamp(c, vec2<i32>(0), lim) + vec2<i32>(0, compare_band * i32(ground.height)), 0);
}

// How a cell's tint lies (overlay.rs `Lie`), from the lower half of the
// overlay's texture: in r, 0 over all its land, 1 over its built ground only,
// 2 as a soft patch over any ground (ground gone, under a trend); in gba, the
// tint of the land under a built cell's tint, for ground there that is not built.
fn overlay_lie(c: vec2<i32>) -> vec4<f32> {
    let lim = vec2<i32>(i32(ground.width) - 1, i32(ground.height) - 1);
    return textureLoad(overlay_cells, clamp(c, vec2<i32>(0), lim) + vec2<i32>(0, (1 + compare_band) * i32(ground.height)), 0);
}

// world::warp_raw: the warp that bends the squares into the shapes built
// ground takes. A parcel is town ground where its point, so warped, lies in a
// square of town ground (world::class_key).
fn warp_raw(p: vec2<f32>) -> vec2<f32> {
    let wx = p.x + 0.40 * vnoise(p.x * 0.7, p.y * 0.7, 5) + 0.15 * vnoise(p.x * 2.3, p.y * 2.3, 9);
    let wy = p.y + 0.40 * vnoise(p.x * 0.7 + 31.7, p.y * 0.7 + 17.3, 7) + 0.15 * vnoise(p.x * 2.3 + 5.1, p.y * 2.3 + 9.7, 13);
    return vec2<f32>(wx, wy);
}

// How far a built cell's tint runs across the edge of its square, in the
// warped squares: its tints blend within a quarter of a square of the edge.
const BUILT_SOFT: f32 = 0.25;

// Where a view of town ground reads its built tints for the spot `p`: the
// spot warped as the parcels are (warp_raw), and frayed a little more at the
// scale of a few fields (330 m, by up to 180 m), so that the edges of the
// tints wander as a hedge line does; where the warp alone bends little, the
// sides of the squares would otherwise run on straight for half a kilometre
// along the map's axes (shader_twin.rs measures it).
fn built_at(p: vec2<f32>) -> vec2<f32> {
    let fray = 0.09 * vec2<f32>(vnoise(p.x * 6.1 + 2.7, p.y * 6.1 + 8.1, 221), vnoise(p.x * 6.1 + 6.4, p.y * 6.1 + 3.9, 223));
    return warp_raw(p) + fray;
}

// The part of a view that goes by built ground, at a spot `f` of the way
// between four cells' middles in the warped map (taps `t`, lies `l`): its tint,
// and in w how strongly it lies there. Only cells whose tint lies on built
// ground count. The strength is how much of the four's weight is theirs (half
// at the edge of their warped squares, as the parcels' class changes there),
// faded from nothing at that edge to full a fifth of a square in, so that the
// tint follows the warped outline of the ground and no edge of a square; on
// ground that is not built it is nought unless the cells are soft patches.
fn built_reach(f: vec2<f32>, t00: vec4<f32>, t10: vec4<f32>, t01: vec4<f32>, t11: vec4<f32>, l00: f32, l10: f32, l01: f32, l11: f32, built: f32) -> vec4<f32> {
    let wx = smoothstep(0.5 - BUILT_SOFT, 0.5 + BUILT_SOFT, f.x);
    let wy = smoothstep(0.5 - BUILT_SOFT, 0.5 + BUILT_SOFT, f.y);
    let w00 = (1.0 - wx) * (1.0 - wy) * step(0.002, t00.a);
    let w10 = wx * (1.0 - wy) * step(0.002, t10.a);
    let w01 = (1.0 - wx) * wy * step(0.002, t01.a);
    let w11 = wx * wy * step(0.002, t11.a);
    let b00 = w00 * step(0.5, l00);
    let b10 = w10 * step(0.5, l10);
    let b01 = w01 * step(0.5, l01);
    let b11 = w11 * step(0.5, l11);
    let on = b00 + b10 + b01 + b11;
    if (on <= 0.001) {
        return vec4<f32>(0.0);
    }
    let tint = (b00 * t00.rgb + b10 * t10.rgb + b01 * t01.rgb + b11 * t11.rgb) / on;
    let reach = on / max(w00 + w10 + w01 + w11, 1e-4);
    let gone = (b00 * step(1.5, l00) + b10 * step(1.5, l10) + b01 * step(1.5, l01) + b11 * step(1.5, l11)) / on;
    return vec4<f32>(tint, max(built, gone) * smoothstep(0.5, 0.9, reach));
}

// The Contours row's field at cell `c`, from the third band of the overlay's
// texture (overlay.rs `contour_band`): where the cell's figure lies among the
// legend's round figures, 0 at the first and 1 at each next, in sixteen bits
// of r and g; b is 1 where the cell has a figure.
fn contour_tap(c: vec2<i32>) -> vec2<f32> {
    let lim = vec2<i32>(i32(ground.width) - 1, i32(ground.height) - 1);
    let t = textureLoad(overlay_cells, clamp(c, vec2<i32>(0), lim) + vec2<i32>(0, 2 * i32(ground.height)), 0);
    return vec2<f32>((t.r * 255.0 * 256.0 + t.g * 255.0) / 256.0, t.b);
}

// How much of a contour's ink lies at `p`: a thin dark line wherever the
// field, read smoothly between the cells' middles, crosses a whole number,
// kept about a pixel and a quarter wide whatever the distance; nothing where a
// cell round the spot has no figure.
fn contour_ink(p: vec2<f32>) -> f32 {
    let b = p - 0.5;
    let i0 = vec2<i32>(floor(b));
    let f = b - floor(b);
    let a = contour_tap(i0);
    let c = contour_tap(i0 + vec2<i32>(1, 0));
    let d = contour_tap(i0 + vec2<i32>(0, 1));
    let e = contour_tap(i0 + vec2<i32>(1, 1));
    let u = mix(mix(a.x, c.x, f.x), mix(d.x, e.x, f.x), f.y);
    // (the width is taken before anything is left out, as a derivative must be)
    let w = max(fwidth(u), 1e-4);
    let off = abs(u - round(u)) / w;
    let has = step(0.5, min(min(a.y, c.y), min(d.y, e.y)));
    return has * (1.0 - smoothstep(0.6, 1.25, off));
}

// The base under the map view's rows (stack.rs `Base`): faded pales the
// ground toward the paper; paper is the paper itself over the land, with
// the hills' light and shade left to the lighting.
const BASE_PAPER: vec3<f32> = vec3<f32>(0.914, 0.882, 0.816);
fn base_look(col: vec3<f32>, land: f32) -> vec3<f32> {
    if (ground.base > 1.5) {
        return mix(col, BASE_PAPER, land);
    }
    if (ground.base > 0.5) {
        return mix(col, BASE_PAPER, 0.45 * land);
    }
    return col;
}

// The overlay washed over the ground colour `col` at `p`: the tint of the
// square the economy works in, as flat colour on a paper map, with the fields
// and hedges showing through faintly. The edges of the squares wander a
// little, as if drawn by hand, and where two regions meet (two towns' market
// areas) there is an ink line, kept at least a pixel and a half wide. A view
// of town ground (residents, growth, the town part of rent, what a town's
// works made, and a trend of these) tints the ground that is built by its
// own outline instead (`built`: 1 where the spot is town, works or derelict
// ground), fading at its edge, and the land round it as the country.
fn overlay_wash(col: vec3<f32>, shade: vec3<f32>, p: vec2<f32>, foot: f32, land: f32, built: f32) -> vec3<f32> {
    let q = p + 0.11 * vec2<f32>(vnoise(p.x * 1.7 + 3.1, p.y * 1.7 + 9.2, 91), vnoise(p.x * 1.7 + 7.7, p.y * 1.7 + 1.3, 93));
    let b = q - 0.5;
    let i0 = vec2<i32>(floor(b));
    let f = b - floor(b);
    var t00 = overlay_tap(i0);
    var t10 = overlay_tap(i0 + vec2<i32>(1, 0));
    var t01 = overlay_tap(i0 + vec2<i32>(0, 1));
    var t11 = overlay_tap(i0 + vec2<i32>(1, 1));
    var bt = vec4<f32>(0.0);
    if (ground.overlay_built > 0.0) {
        // a built cell's tint stands for its built ground: the land round it
        // takes the country's tint it carries
        let l00 = overlay_lie(i0);
        let l10 = overlay_lie(i0 + vec2<i32>(1, 0));
        let l01 = overlay_lie(i0 + vec2<i32>(0, 1));
        let l11 = overlay_lie(i0 + vec2<i32>(1, 1));
        t00 = vec4<f32>(select(t00.rgb, l00.gba, l00.r > 0.002), t00.a);
        t10 = vec4<f32>(select(t10.rgb, l10.gba, l10.r > 0.002), t10.a);
        t01 = vec4<f32>(select(t01.rgb, l01.gba, l01.r > 0.002), t01.a);
        t11 = vec4<f32>(select(t11.rgb, l11.gba, l11.r > 0.002), t11.a);
        // and the built ground by its own outline, read in the warped map
        let wq = built_at(p) - 0.5;
        let j0 = vec2<i32>(floor(wq));
        let lie = vec4<f32>(overlay_lie(j0).r, overlay_lie(j0 + vec2<i32>(1, 0)).r, overlay_lie(j0 + vec2<i32>(0, 1)).r, overlay_lie(j0 + vec2<i32>(1, 1)).r) * 255.0;
        bt = built_reach(wq - floor(wq), overlay_tap(j0), overlay_tap(j0 + vec2<i32>(1, 0)), overlay_tap(j0 + vec2<i32>(0, 1)), overlay_tap(j0 + vec2<i32>(1, 1)), lie.x, lie.y, lie.z, lie.w, built);
    }
    // blend the four squares round the nearest corner, leaving out any with no tint
    let s = max(ground.overlay_soft, 0.75 * foot);
    let wx = smoothstep(0.5 - s, 0.5 + s, f.x);
    let wy = smoothstep(0.5 - s, 0.5 + s, f.y);
    let w00 = (1.0 - wx) * (1.0 - wy) * step(0.002, t00.a);
    let w10 = wx * (1.0 - wy) * step(0.002, t10.a);
    let w01 = (1.0 - wx) * wy * step(0.002, t01.a);
    let w11 = wx * wy * step(0.002, t11.a);
    let cover = w00 + w10 + w01 + w11;
    if (cover <= 0.001) {
        return col;
    }
    let tint = mix((w00 * t00.rgb + w10 * t10.rgb + w01 * t01.rgb + w11 * t11.rgb) / cover, bt.rgb, bt.w);
    // the ground under the wash, as light and dark only, before a faded base paled it (`shade`), so
    // that the tints keep their strength on it; with no Colour row the ground is left as it is
    let grey = dot(shade, vec3<f32>(0.30, 0.59, 0.11));
    var washed = mix(col, tint * (0.74 + 0.52 * grey), ground.overlay_tint);
    // the square this spot is in, and its neighbours across the two nearest edges
    let right = f.x >= 0.5;
    let down = f.y >= 0.5;
    let own = select(select(t00.a, t10.a, right), select(t01.a, t11.a, right), down);
    let nx = select(select(t10.a, t00.a, right), select(t11.a, t01.a, right), down);
    let ny = select(select(t01.a, t11.a, right), select(t00.a, t10.a, right), down);
    // (the Borders row, `overlay_lines` 2, rules the markets thin, light and dashed: a boundary,
    // not a road; a deposit's worked ground, 1, keeps its solid line)
    let dashed = ground.overlay_lines > 1.5;
    let hw = select(max(0.035, 0.8 * foot), max(0.015, 0.45 * foot), dashed);
    let aa = max(0.5 * foot, 1e-4);
    // dashes about a third of a square long, or six pixels where a square is smaller
    let period = max(0.5, 14.0 * foot);
    var ink = 0.0;
    if (own > 0.002 && nx > 0.002 && abs(own - nx) > 0.002) {
        let on = select(1.0, step(fract(p.y / period), 0.6), dashed);
        ink = max(ink, on * (1.0 - smoothstep(hw - aa, hw + aa, abs(f.x - 0.5))));
    }
    if (own > 0.002 && ny > 0.002 && abs(own - ny) > 0.002) {
        let on = select(1.0, step(fract(p.x / period), 0.6), dashed);
        ink = max(ink, on * (1.0 - smoothstep(hw - aa, hw + aa, abs(f.y - 0.5))));
    }
    let line_ink = select(vec3<f32>(0.27, 0.22, 0.17), vec3<f32>(0.36, 0.30, 0.25), dashed);
    washed = mix(washed, line_ink, select(0.72, 0.5, dashed) * ink * min(ground.overlay_lines, 1.0));
    return mix(col, washed, ground.overlay * min(cover, 1.0) * land);
}

// ------------------------------------------------------------------ the one ground's water

// The one ground (newland/one_ground.rs, terrain.rs `one_chunks`) carries at every vertex a second
// pair: how far it is from the rivers' and lakes' edge, in cells (under nought in their water), and
// how deep it lies under their water, in the drawn height. The rest of the ground has no such pair,
// and is far from any water of its own.
fn by_inland_water(in: VertexOutput) -> vec2<f32> {
    var w = vec2<f32>(1.0, 0.0);
    @if(VERTEX_UVS_B) {
        w = in.uv_b;
    }
    return w;
}

// The beds and the banks of the one ground's rivers and lakes. Under their water the bed is painted
// as the sea's floor is, sand going to the shelf with the depth (read twenty times deeper, as the
// water's colour reads it), so that no field shows through a lake. On the bank, the first few metres
// are wet earth, and behind them reeds and sedge stand in clumps for some 40 m, green in summer and
// pale as straw the rest of the year, as in a fen (`marsh_ground`), and fewer where the bank is steep
// or the ground is built on. Only the look's colours.
fn beds_and_banks(col: vec3<f32>, p: vec2<f32>, foot: f32, wd: vec2<f32>, ph: f32, slope: f32, built: f32) -> vec3<f32> {
    let w = wd.x;
    if (w > 0.03) {
        return col;
    }
    let soft = max(foot, 1e-5);
    // the bank
    let n = 0.6 * vnoise(p.x * 60.0, p.y * 60.0, 181) + 0.4 * vnoise(p.x * 150.0, p.y * 150.0, 183);
    let green = smoothstep(0.38, 0.47, ph) * (1.0 - smoothstep(0.68, 0.8, ph));
    let reed = mix(paint.marsh_reed_winter.rgb, paint.marsh_reed.rgb, green);
    let sedge = mix(mix(paint.marsh_sedge.rgb, paint.heath_brown.rgb, 0.45), paint.marsh_sedge.rgb, green);
    let fringe = mix(sedge, reed, smoothstep(-0.2, 0.3, n));
    let reach = 0.018 + 0.01 * n;
    // (the reeds' clumps fade out as their band narrows to a few pixels: from the middle distance
    // on they read as beads strung along a narrow river, and the bank is the mud's even line)
    let wide = smoothstep(3.0, 8.0, reach / soft);
    let reeds = (1.0 - smoothstep(reach - 0.5 * soft, reach + 0.5 * soft, w)) * spots(n, -0.15, 60.0 * foot, detail(60.0, foot), 0.3) * wide;
    var c = mix(col, fringe, 0.85 * reeds * (1.0 - smoothstep(0.5, 1.2, slope)) * (1.0 - built));
    let earth = 1.0 - smoothstep(0.003 + 0.002 * n, 0.006 + 0.002 * n + soft, w);
    c = mix(c, paint.mud.rgb * (1.0 + 0.06 * vnoise(p.x * 30.0, p.y * 30.0, 185)), 0.8 * earth);
    // the bed, under the water
    let dc = wd.y * 20.0;
    let bed = select(
        mix(paint.seabed_shelf.rgb, paint.seabed_deep.rgb, min((dc - 0.12) / 0.6, 1.0)),
        mix(paint.seabed_sand.rgb, paint.seabed_shelf.rgb, dc / 0.12),
        dc < 0.12,
    );
    return mix(c, bed, clamp(-w / soft + 0.5, 0.0, 1.0));
}

// The thread a river is drawn as far off on the one ground (`river_far` with its third byte set):
// as wide as the river or as `thread_w` would have it, whichever is wider, and drawn as the river's
// own water fades out (sea.wesl `to_thread`, the same words), so the two meet with no gap and are
// never both drawn. The half width is to 0.15 of a cell here.
fn one_thread(rv: vec4<f32>, px: f32) -> f32 {
    let half = rv.g * 0.15;
    let w = max(px * (0.25 + 0.9 * min(rv.g * 2.5, 1.0)), half);
    let on = smoothstep(0.7, 1.4, px / max(2.0 * half, 1e-5));
    return (1.0 - smoothstep(w, w + px, rv.r * 0.25)) * on;
}

// ------------------------------------------------------------------ the fragment

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    if (cut_away(in.world_position.xyz)) {
        discard;
    }
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let p = in.world_position.xz;
    // (the compared year's side of a swipe reads its tints from the texture's fourth band)
    compare_band = select(0, 3, ground.swipe >= 0.0 && in.position.x < ground.swipe);
    // (the height as the rules read it: the same land whatever the relief drawn)
    let h = ruled_height(in.world_position.y, ground.relief);

    // Everything that needs screen-space derivatives comes first, while the
    // control flow is still uniform.
    let foot = max(length(dpdx(p)), length(dpdy(p)));
    // and the pixel's narrow side: seen from low, a pixel's footprint is long down the view and
    // narrow across it (the river threads, Lexi 83)
    let thin = min(length(dpdx(p)), length(dpdy(p)));
    let hf = max(fwidth(h), 1e-5);
    // the sea's smooth shore (on the new land): 1 on its sea side, 0 on its land side, the edge
    // a pixel soft; and on the old kind of island nothing
    let st = shore_texel(p);
    let s = shore_of(p, st);
    let sw = max(fwidth(s), 1e-5);
    let sea_side = clamp(-s / sw + 0.5, 0.0, 1.0) * ground.sea_shore;
    // and near it, the ground's height as the beach, the land behind it and the sea's bed are
    // painted by: the ground as drawn smoothed alike every way round (`Shore::rise`), not the
    // mesh's own triangles, which drew a rock as an hourglass on a square (Lexi 120); from half the
    // shore's reach on, the mesh's
    let near = ground.sea_shore * (1.0 - smoothstep(0.3, 0.48, abs(s)));
    let hd = mix(h, st.z, near);
    let hdf = max(fwidth(hd), 1e-5);
    // by narrow water, the land a beach's width back from its shore is land however low the mesh
    // lies there (the mesh drew narrow water wider than it is drawn)
    // (read once: the salt of a marsh by the shore wants it too)
    let narrow = by_narrow(p);
    let banks = smoothstep(0.015, 0.04, s) * narrow * ground.sea_shore;

    // the parcel here (fields::parcel)
    let bl = locate(to_block(p));
    let whole = Cut(vec2<f32>(0.0), vec2<f32>(1.0), 1u);
    let pc = cut(bl, whole, 0u, PARCEL_LEVEL);
    // its class this year and what does not change about it, from the parcel
    // textures (world::Land::index): the CPU decides the class of every
    // parcel (world::year_land) and the shader only looks it up
    // in one of the showcase's squares, what the ground is is read at the
    // square's middle, so that it is one kind to its straight edges
    // (world::Squares, world::place_at)
    var cp = p;
    var pt = parcel_texel(bl.i, bl.j, pc.id);
    if (ground.square_side > 0.0 && p.x >= ground.squares.x && p.y >= ground.squares.y && p.x < ground.squares.z && p.y < ground.squares.w) {
        cp = ground.squares.xy + (floor((p - ground.squares.xy) / ground.square_side) + 0.5) * ground.square_side;
        let cbl = locate(to_block(cp));
        let cpc = cut(cbl, whole, 0u, PARCEL_LEVEL);
        pt = parcel_texel(cbl.i, cbl.j, cpc.id);
    }
    let yp = textureLoad(year_parcels, pt, 0);
    let fp = textureLoad(fixed_parcels, pt, 0);
    let own_cls = u32(round(yp.x * 255.0));
    let fixed_bits = u32(round(fp.x * 255.0));
    let terr = fixed_bits >> 4u;
    // the block's Jacobian at the spot, for distances to the sides of its pieces
    let g = bl.a - bl.b + bl.c - bl.d;
    let ju = (bl.b - bl.a) + g * bl.uv.y;
    let jv = (bl.d - bl.a) + g * bl.uv.x;
    let jdet = cross2(ju, jv);
    let det = max(abs(jdet), 1e-6);
    let su = det / max(length(jv), 1e-6);
    let sv = det / max(length(ju), 1e-6);

    // Where wood and heath meet the farmed land is decided here, pixel by
    // pixel (world::place_at, YearLand::at): a pixel of open land is wood
    // where the year's field of wood stands above a half, read a little way
    // off and frayed; failing that, heath where the field of heath does;
    // failing both, it is farmed as its parcel is, a parcel of wood or heath
    // too, and rough with scrub just outside a wood. Above the snow that
    // lies all summer nothing is enclosed: it is all moor.
    var cls = own_cls;
    var wooded = 0.0;
    var heathy = 0.0;
    var walled = false;
    // the parcel's grass is open range: too few hands to have fenced it (world::YearLand::range)
    var range = false;
    let snow_n = vnoise(p.x * 1.7, p.y * 1.7, 31);
    // how far above the summer snow line
    let above = h - snow_line_of(snow_n);
    if (own_cls >= FARM && own_cls <= HEATH) {
        if (above > 0.0) {
            cls = HEATH;
            wooded = 0.0;
            // the moor's own colours come in over the first of the ground above
            // the line, as the grass below it has gone rough toward it
            heathy = 0.5 + 0.5 * smoothstep(0.0, 0.12, above);
        } else {
            let f = textureSampleLevel(land_field, land_field_sampler, edge_warp(cp) / vec2<f32>(ground.width, ground.height), 0.0).rg + vec2<f32>(edge_fray(cp));
            wooded = wood_depth(f.x);
            heathy = clamp(f.y, 0.0, 1.0);
            let farmed_as = u32(round(yp.w * 255.0));
            let under = farmed_as & 63u;
            range = (farmed_as & 64u) != 0u;
            // the parcel's walls and hedges stand, whatever grows over its grass
            walled = (under == FARM || under == PASTURE) && !range;
            if (f.x > 0.5) {
                cls = WOOD;
                walled = false;
            } else if (f.y > 0.5) {
                cls = HEATH;
                // an intake the moor has grown over keeps its walls; the moor's own
                // parcels were never enclosed
                walled = own_cls == PASTURE && !range;
            } else {
                cls = under;
                // toward the summer snow the grass goes rough as it does toward a
                // moor, so the line where all is moor is not a cut one
                heathy = max(heathy, 0.5 * smoothstep(-0.14, 0.0, above));
            }
        }
    }

    if (ground.debug != 0u) {
        // the class alone, unlit, for checking against world::class_at
        var dbg: FragmentOutput;
        dbg.color = vec4<f32>(srgb_to_linear(debug_colour(cls)), 1.0);
        return dbg;
    }

    // the field: the parcel cut as finely as it asks (world::field_at)
    // (the depth byte's high bit marks a parcel of a filled square: terrain::FILLED_BIT)
    let depth_byte = u32(round(yp.y * 255.0));
    let depth = max(depth_byte & 127u, PARCEL_LEVEL);
    let open_code = round(fp.y * 255.0);
    let open = open_code > 0.0 && ground.year < 1750.0 + open_code;
    let leaf = cut(bl, pc, PARCEL_LEVEL, depth);
    // distance to its nearest side, through the Jacobian of the block (fields::field)
    let du0 = bl.uv.x - leaf.lo.x;
    let du1 = leaf.hi.x - bl.uv.x;
    let dv0 = bl.uv.y - leaf.lo.y;
    let dv1 = leaf.hi.y - bl.uv.y;
    let eu = min(du0, du1) * su;
    let ev = min(dv0, dv1) * sv;
    let gu = vec2<f32>(jv.y, -jv.x) / jdet;
    let gv = vec2<f32>(-ju.y, ju.x) / jdet;
    var edge = ev;
    var dir = select(gv, -gv, dv0 < dv1);
    if (eu < ev) {
        edge = eu;
        dir = select(gu, -gu, du0 < du1);
    }
    dir = normalize(dir);
    let toward = vec2<f32>(TURN_C * dir.x - TURN_S * dir.y, TURN_S * dir.x + TURN_C * dir.y);
    let size = min((leaf.hi.x - leaf.lo.x) * su, (leaf.hi.y - leaf.lo.y) * sv) * BLOCK;

    // (the phase of the year the living land is read at, from midwinter, the 21st of December: the
    // clock's date less `MIDWINTER`, living.rs `phase_of`; the island's looks read `ground.isle`)
    let ph = fract(ground.season - MIDWINTER);
    // a slow swell of lighter and darker, warmer and cooler ground, so wide
    // areas do not look flat
    let swell = 0.6 * vnoise(p.x * 0.35 + 11.3, p.y * 0.35 + 5.9, 61) + 0.4 * vnoise(p.x * 1.3, p.y * 1.3, 67);
    let warm = vnoise(p.x * 0.5 + 3.3, p.y * 0.5 + 8.1, 63);
    let n2 = vnoise(p.x * 3.9, p.y * 3.9, 37);

    // sea floor below -0.004, beach up to 0.022, land above; a river's valley
    // floor is land however low it lies
    // (on the new land, the sea's smooth shore decides which side is the sea's: the mesh's height
    // the rest, the beach and the land behind it)
    let landk = max(max(clamp((hd - 0.022) / hdf + 0.5, 0.0, 1.0), smoothstep(0.35, 0.75, in.uv.x)), banks) * (1.0 - sea_side);
    let wetk = mix(clamp((-0.004 - h) / hf + 0.5, 0.0, 1.0), sea_side, ground.sea_shore);
    let depth_w = clamp(-hd, 0.0, 1.0);
    // where the tides come (the field's first layer, its fourth number: conditions.rs `layers`),
    // the ground they cover and leave twice a day is the shore's own, the Sundarbans' grey mud, and
    // not the look's sand: the band under the tide, and the channels' shallow beds under the water
    // (the shore's colour at rest, `FIELD_REST` + 5); the same number under nought is a desert's,
    // whose rivers' floods are not tides, and as a weight would paint the sand twice as bright
    var tide = 0.0;
    var tide_mud = vec3<f32>(0.0);
    // (the place's first layer, read once: whether its land is its own, its high water, how many
    // flowers it has and its tides)
    let tc = field_cell(p);
    var head = vec4<f32>(0.0);
    if (tc.x >= 0) {
        head = field_layer(tc, 0);
        tide = max(head.w, 0.0);
        if (tide > 0.0) {
            tide_mud = field_layer(tc, FIELD_REST + 5).rgb * (1.0 + 0.06 * vnoise(p.x * 30.0, p.y * 30.0, 175));
        }
    }
    // how far the ground here is painted from its conditions (below; the contour lines ask too)
    var toned = 0.0;
    var col = select(
        mix(paint.seabed_shelf.rgb, paint.seabed_deep.rgb, min((depth_w - 0.12) / 0.6, 1.0)),
        mix(mix(paint.seabed_sand.rgb, 0.8 * tide_mud, tide), paint.seabed_shelf.rgb, depth_w / 0.12),
        depth_w < 0.12,
    );
    let nrm = normalize(in.world_normal);
    // (and the slope as the rules read it: drawn taller, the hills are as much steeper)
    let slope = length(nrm.xz) / max(nrm.y, 0.05) / select(1.0, ground.relief, in.world_position.y > 0.055);
    // how far off the view is: 0 at play distance, 1 from where the whole
    // island is seen
    let far = smoothstep(0.012, 0.05, foot);
    // how far the trees here have gone, by the same measure as theirs (tree_fade.wesl)
    let per_cell = 2.0 / (view.clip_from_view[1][1] * view.viewport.w);
    let gone = smoothstep(TREES_GO_FROM, TREES_GONE, distance(in.world_position.xyz, view.world_position) * per_cell);
    // (the crowns painted where the trees have gone, their colour and how much of the ground they
    // cover: painted again over a flood the trees stand in)
    var crowns_over = vec4<f32>(0.0);
    if (wetk < 1.0) {
        // dry sand, darker where the sea has just been; shingle and rock on a steep shore
        // (on the new land wet only so far in from the sea's drawn shore, some 10 m, however low the
        // ground: the land under the tide on the shore's land side is a beach, and painted all wet it
        // read as water, a lone rock's dry top alone as land, a diamond; Lexi 120)
        let dry_sand = max(smoothstep(0.0, 0.012, hd), smoothstep(0.004, 0.02, s) * ground.sea_shore);
        var top = mix(paint.beach_wet.rgb, paint.beach.rgb, dry_sand);
        top = mix(top, paint.shingle.rgb, smoothstep(0.5, 1.2, slope) * (1.0 - ground.soft_shore));
        // (the tides' mud, darker where the water has just left it)
        top = mix(top, tide_mud * mix(0.8, 1.0, dry_sand), tide);
        // a marsh's shore is mud, not sand (and where there is no marsh, which is most of the
        // island, its noise is not worked out: Lexi 111)
        if (in.uv.y > 0.3) {
            top = mix(top, paint.mud.rgb * (1.0 + 0.06 * vnoise(p.x * 30.0, p.y * 30.0, 175)), smoothstep(0.3, 0.75, in.uv.y));
        }
        if (landk > 0.0) {
            // (the cold the region's own: region_year.rs `cold`, the island's `winter` where it has no
            // months of its own)
            let winter_k = ground.cold;
            var sp: Spot;
            sp.p = p;
            sp.foot = foot;
            sp.ph = ph;
            sp.isle = fract(ground.isle);
            sp.cold = ground.cold;
            sp.terr = terr;
            sp.dense = yp.z;
            sp.rock = clamp((slope - 1.15 + 0.3 * n2) / 1.1, 0.0, 1.0);
            // the snow line comes down the hills in winter
            sp.snow = clamp((h - 1.75 + 0.55 * winter_k + 0.12 * snow_n) / 0.45, 0.0, 1.0) * (1.0 - 0.5 * sp.rock);
            sp.frost = winter_k * clamp(0.36 + 0.2 * swell + 0.12 * h, 0.0, 0.62);
            sp.flood = in.uv.x;
            sp.marsh = in.uv.y;
            // (by the sea's shore, or by narrow water, which is the sea's too; only a marsh asks)
            sp.salt = 0.0;
            if (sp.marsh > 0.0) {
                sp.salt = max(1.0 - smoothstep(0.1, 0.4, s), 0.8 * narrow) * ground.sea_shore;
            }
            sp.key = field_key(bl, leaf);
            sp.bl = bl;
            sp.leaf = leaf;
            sp.edge = edge * BLOCK;
            sp.toward = toward;
            sp.size = size;
            sp.open = open;
            sp.h = h;
            sp.ley = fp.z;
            sp.soil = fp.w;
            sp.wood = wooded;
            sp.heath = heathy;
            sp.walled = walled;
            sp.enclosed = 1.0 - smoothstep(-0.1, -0.01, above);
            sp.climb = smoothstep(-0.3, 0.0, above);
            sp.far = far;
            let ray = in.world_position.xyz - view.world_position;
            sp.lean = ray.xz / max(-ray.y, 1e-3);
            // (task A) on town ground, the close and whether it is built up:
            // a bit for each of a parcel's eight closes, in the year's texture
            // (where a parcel of open land has what it is farmed as)
            sp.close = pc;
            sp.town_open = false;
            sp.filled = false;
            if (cls == URBAN) {
                sp.close = cut(bl, pc, PARCEL_LEVEL, 6u);
                sp.town_open = ((u32(round(yp.w * 255.0)) >> (sp.close.id & 7u)) & 1u) == 0u;
                sp.filled = (depth_byte & 128u) != 0u;
            }
            // (where the land has conditions, its ground worked out from them,
            // as far as it is its own: the showcase's land of biomes and its
            // real places' lands, a game's land; conditions.rs. On farmed land
            // only what grows by itself, its woods, its heath and its pasture's
            // grass: the plough's fields, and what is dug and built, keep their
            // own; and none of it while the old ground is asked for, Lexi 150)
            if (tc.x >= 0 && ground.old_ground < 0.5 && (ground_field.size.w < 0.5 || cls == WOOD || cls == HEATH || cls == PASTURE)) {
                toned = head.x;
            }
            // (a wood's, under its trees, its floor as its conditions say, near
            // and far: far off the canopy drawn from its trees is over it, below)
            // (a farmed land's pasture is a field the game farms, grazed: its grass
            // its place's, without the drifts of flowers of the wild ground, which only
            // the open range keeps, where few graze it (world::YearLand::range); and the
            // walls and hedges of a parcel walled stand over that ground whole, as
            // an arable field's do, and not under it; living-mend)
            let farmed = ground_field.size.w >= 0.5;
            // (and the rest of a farmed land's ground, which keeps its own look, its arable and
            // what is dug and built, under the snow its place's months lay, as the pasture and
            // the heath beside it are, where it laid the region's snow line's; the January snow)
            if (tc.x >= 0 && ground.old_ground < 0.5 && farmed && toned <= 0.0) {
                sp.snow = place_snow(tc, sp);
            }
            let fenced = toned > 0.0 && farmed && sp.walled;
            var unfenced = sp;
            unfenced.walled = sp.walled && !fenced;
            var lc = vec3<f32>(0.0);
            if (toned < 1.0) {
                lc = class_colour(cls, unfenced);
            }
            if (toned > 0.0) {
                let grazed = farmed && cls == PASTURE && !range;
                let g = conditions_ground(tc, select(head, vec4<f32>(head.xy, 0.0, head.w), grazed), lc, sp);
                lc = g.rgb;
                // (its walls and hedges under the same snow)
                sp.snow = g.a;
            }
            if (fenced) {
                lc = hedged(lc, sp);
            }
            // where the trees have gone far off, the canopy they were, drawn from
            // them, as far as they have gone; all of it while they are not drawn
            // (canopy.rs; Lexi 131 to 135, 146, 147 and 152). Its noise is read only
            // where some may have gone: none have where `gone` is 0.04 or less
            var went = 1.0;
            if (ground.trees_hidden <= 0.5) {
                went = 0.0;
                if (gone > 0.04) {
                    went = trees_gone(p, gone);
                }
            }
            if (went > 0.0) {
                let crowns = canopy_at(p, foot, normalize(view.world_position - in.world_position.xyz), nrm);
                lc = mix(lc * (1.0 - CANOPY_SHADOW * crowns.shade * went), crowns.colour, crowns.cover * went);
                crowns_over = vec4<f32>(crowns.colour, crowns.cover * went * landk);
            }
            top = mix(top, lc, landk);
        }
        col = mix(top, col, wetk);
    }
    col *= 1.0 + 0.05 * swell;
    col *= vec3<f32>(1.0 + 0.015 * warm, 1.0, 1.0 - 0.035 * warm);
    // the one ground's beds and banks (on any other ground there are none)
    let wd = by_inland_water(in);
    if (wd.x < 0.03) {
        let built = select(0.0, 1.0, cls == URBAN || cls == WORKS || cls == DERELICT);
        col = mix(col, beds_and_banks(col, p, foot, wd, fract(ground.isle), slope, built), 1.0 - sea_side);
    }
    // faint contour lines on the open hillsides (heath and moor, rock and
    // snow), as on an engraved map; not across fields, where they would read as
    // marks on the crops. Gone before they crowd closer than a few pixels.
    // Where the ground is painted from its conditions, heath, pasture and a wood's floor are one
    // ground to the eye, and the lines between them, where the fields of heath and wood cross a
    // half, are not to be seen: there the contours run over all of it, as an engraved map's run
    // on through its woods; and nowhere over the crowns drawn where the trees have gone (Lexi 151:
    // they stopped short in the middle of the grass, at such an unseen line, and read as a fault)
    let ci = h / 0.08;
    let cw = hf / 0.08;
    let class_open = select(0.0, 1.0, cls == HEATH || cls == DERELICT || terr >= 3u);
    let open_ground = mix(class_open, 1.0, toned) * (1.0 - crowns_over.a);
    let contour = lines(ci, cw, contour_width(cw)) * smoothstep(0.45, 0.7, h) * (1.0 - smoothstep(0.12, 0.3, cw));
    col *= 1.0 - 0.15 * contour * landk * open_ground;
    // fine grain, gone before it gets smaller than a pixel
    col *= 1.0 + 0.025 * vnoise(p.x * 23.0, p.y * 23.0, 77) * detail(23.0, foot);
    // The far view, drawn as a map-maker would. Relief is shaded more
    // strongly the further off it is seen, so that the uplands do not go
    // flat: slopes that face the sun lighter, those turned from it darker.
    let dry = landk * (1.0 - wetk);
    let facing = clamp(2.4 * dot(nrm.xz, SUN_XZ), -1.0, 1.0);
    col *= 1.0 + 0.2 * far * facing * dry;
    // A river keeps its line to the sea as a thread that is never thinner
    // than a pixel or two, wider for a great river than for a stream; up
    // close the river's own water is all there is. The pixel is taken between
    // its long side and its narrow one: held to its long side, as until 30
    // November 2026, every stream seen from low and far was a band many pixels
    // wide, and the land between them went blue (Lexi 83); held to its narrow
    // side they all but went.
    let rv = textureSampleLevel(river_far, river_far_sampler, p / vec2<f32>(ground.width, ground.height), 0.0);
    let px = sqrt(foot * thin);
    let thread_w = px * (0.25 + 0.9 * rv.g);
    var thread = (1.0 - smoothstep(thread_w, thread_w + px, rv.r * 0.25)) * smoothstep(0.02, 0.045, px);
    // (on the one ground the thread takes over from the river's own water: `one_thread`)
    if (rv.b > 0.5) {
        thread = one_thread(rv, px);
    }
    col = mix(col, paint.river_thread.rgb, 0.85 * thread * dry);
    // And the shore is ruled with a pale line of sand that holds its width (on the new land, just
    // inside its smooth shore).
    let off_shore = select(abs(h - 0.014) / hf, abs(s - 1.2 * sw) / sw, ground.sea_shore > 0.0);
    let shore = (1.0 - smoothstep(0.7, 1.7, off_shore)) * far;
    col = mix(col, paint.shore_far.rgb, 0.6 * shore);
    // Where the sea's smooth shore lies over ground the mesh has above the tide, the sea's sheet is
    // under the ground there, and the ground paints the water: as the sea draws it over its bed,
    // as deep as the ground as drawn smoothed lies there (so the water it paints and the sea's own
    // are one colour across: a rock's corners of mesh over the tide showed as pale triangles,
    // Lexi 120), with the sea's foam at the edge and its froth (sea.wesl), lit as the level sea is.
    let painted = sea_side * clamp(h / hf + 0.5, 0.0, 1.0);
    if (painted > 0.0) {
        // (the game's clock, or the moment the water is held at: `--time`)
        let t = select(globals.time, surface.clock, surface.clock >= 0.0);
        let d = max(-hd, 0.0);
        let bed = select(
            mix(paint.seabed_shelf.rgb, paint.seabed_deep.rgb, min((d - 0.12) / 0.6, 1.0)),
            mix(paint.seabed_sand.rgb, paint.seabed_shelf.rgb, d / 0.12),
            d < 0.12,
        );
        var over = mix(sea_paint.shallows.rgb, sea_paint.shelf.rgb, smoothstep(0.0, 0.07, d));
        over = mix(over, sea_paint.deep.rgb, smoothstep(0.05, 0.5, d));
        var water = mix(bed, over, mix(surface.opacity_shallows, surface.opacity_deep, smoothstep(0.0, 0.3, d)));
        let white = max(edge_foam(p, max(-s, 0.0), foot, t), froth_at(p, foot, t) * surface.froth_white);
        water = mix(water, sea_paint.foam.rgb, clamp(white, 0.0, 1.0));
        col = mix(col, water, painted);
        pbr_input.N = normalize(mix(pbr_input.N, vec3<f32>(0.0, 1.0, 0.0), painted));
    }
    // Where the place's waters rise over its land in a season (the field's layers 22 to 24:
    // living.rs `Place::rises`; the Rio Negro's and the Solimões' at Manaus, some ten metres from
    // November to June, Lexi, 8 December 2026), or on a game's land its river's floods in its own
    // months (`river_flood`), the ground lower than they stand in the month is under them: painted
    // as their water, in the colour the river's own channels are drawn in (the sea's shallows), over
    // the ground, which it hides as it deepens to a metre or so (the black water and the white are
    // both as dark as that), level and still. The trees stand up out of it, as the flooded forest's
    // do; a town's streets and its works' yards are left dry, as their banks keep them.
    if (sea_side < 1.0) {
        // (how far over the ground they stand, as the rules read heights, and how deep)
        var flood = vec2<f32>(-1.0, 0.0);
        if (cls != URBAN && cls != WORKS) {
            flood = river_flood(in, p, h, ph);
        }
        if (tc.x >= 0) {
            let high = head.y;
            if (high > 0.0 && h < high + hf) {
                var level: array<f32, 12>;
                for (var q = 0; q < 3; q++) {
                    let l4 = field_layer(tc, FIELD_RISES + q);
                    level[q * 4] = l4.x;
                    level[q * 4 + 1] = l4.y;
                    level[q * 4 + 2] = l4.z;
                    level[q * 4 + 3] = l4.w;
                }
                // (off the year's curve through its months, as the ground's months are read)
                flood = max(flood, vec2<f32>(year_curve(level, ph).x - h));
            }
        }
        let under = clamp(flood.x / hf + 0.5, 0.0, 1.0) * (1.0 - sea_side);
        if (under > 0.0) {
            let deep = smoothstep(0.0, FLOOD_METRE, flood.y);
            let water = mix(col, sea_paint.shallows.rgb, mix(surface.opacity_shallows, 1.0, deep));
            col = mix(col, water, under);
            // (and far off, where the trees have gone, the crowns they were over it)
            col = mix(col, crowns_over.rgb, crowns_over.a * under);
            pbr_input.N = normalize(mix(pbr_input.N, vec3<f32>(0.0, 1.0, 0.0), under));
        }
    }
    // a map view, when one is chosen; without one nothing here runs
    let shade = col;
    if (ground.base > 0.5) {
        col = base_look(col, landk * (1.0 - wetk));
    }
    if (ground.overlay > 0.0) {
        let on_built = select(0.0, 1.0, cls == URBAN || cls == WORKS || cls == DERELICT);
        col = overlay_wash(col, shade, p, foot, landk * (1.0 - wetk), on_built);
    }
    if (ground.contours > 0.0) {
        // in slate blue, apart from the markets' warm dashes and the traffic's browns (marks.rs `SLATE`)
        // (the contours are the clock's year's: none on the compared year's side of a swipe)
        let own_year = select(1.0, 0.0, compare_band != 0);
        col = mix(col, vec3<f32>(0.25, 0.31, 0.40), 0.85 * contour_ink(p) * landk * (1.0 - wetk) * own_year);
    }

    pbr_input.material.base_color = vec4<f32>(srgb_to_linear(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0))), 1.0);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
