//! The island itself: a heightfield mesh, the ground material that paints the
//! land patchwork per pixel (the fragment shader is terrain.wesl), and the sea.

use bevy::asset::{embedded_asset, RenderAssetUsages};
use bevy::image::{Image, ImageSampler};
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;

use crate::replay::Replay;
use crate::world::{Ground, VRES};

/// Cells along each side of a terrain chunk.
const CHUNK: usize = 8;

/// The ground as one mesh per chunk of 8 x 8 cells, so the parts out of view
/// are not drawn. Chunks that are only open sea, far from any shore, are left
/// out: the sea's own surface covers them. The normal comes from the whole
/// heightfield, so chunks meet without seams. The first texture coordinate
/// carries how much each vertex lies on a river's valley floor, the second how
/// much on marsh (the new land's `Laid::marsh`; none on the old island).
pub fn terrain_chunks(g: &Ground) -> Vec<Mesh> {
    if let Some(one) = &g.one {
        return one_chunks(g, one);
    }
    let step = 1.0 / VRES as f32;
    let (gw, gh) = (g.gw, g.gh);
    let marsh = |k: usize| g.laid.as_ref().and_then(|l| l.marsh.get(k).copied()).unwrap_or(0.0);
    let normal = |i: usize, j: usize| {
        let hl = g.hgt[j * gw + i.saturating_sub(1)];
        let hr = g.hgt[j * gw + (i + 1).min(gw - 1)];
        let hu = g.hgt[j.saturating_sub(1) * gw + i];
        let hd = g.hgt[(j + 1).min(gh - 1) * gw + i];
        bevy::math::Vec3::new(hl - hr, 2.0 * step, hu - hd).normalize().to_array()
    };
    let mut out = Vec::new();
    let cv = CHUNK * VRES;
    for cj in 0..g.h.div_ceil(CHUNK) {
        for ci in 0..g.w.div_ceil(CHUNK) {
            let (i0, j0) = (ci * cv, cj * cv);
            let (i1, j1) = ((i0 + cv).min(gw - 1), (j0 + cv).min(gh - 1));
            // anything above the deep sea floor here?
            let mut shallow = false;
            for j in j0..=j1 {
                for i in i0..=i1 {
                    if g.hgt[j * gw + i] > -0.75 {
                        shallow = true;
                    }
                }
            }
            if !shallow {
                continue;
            }
            let (nw, nh) = (i1 - i0 + 1, j1 - j0 + 1);
            let mut pos = Vec::with_capacity(nw * nh);
            let mut nrm = Vec::with_capacity(nw * nh);
            let mut uv = Vec::with_capacity(nw * nh);
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let k = j * gw + i;
                    pos.push([i as f32 * step, g.hgt[k], j as f32 * step]);
                    nrm.push(normal(i, j));
                    uv.push([g.floodplain[k], marsh(k)]);
                }
            }
            let mut idx = Vec::with_capacity((nw - 1) * (nh - 1) * 6);
            for j in 0..nh - 1 {
                for i in 0..nw - 1 {
                    let a = (j * nw + i) as u32;
                    let b = a + 1;
                    let c = a + nw as u32;
                    let d = c + 1;
                    idx.extend_from_slice(&[a, c, b, b, c, d]);
                }
            }
            let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
            m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
            m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
            m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
            m.insert_indices(Indices::U32(idx));
            out.push(m);
        }
    }
    out
}

/// The one ground's mesh in chunks of 8 by 8 cells, as `terrain_chunks` makes the regular one's
/// (`newland::one_ground`): its own vertices and triangles, its normals from its triangles, and the
/// valley floor and marsh read at each vertex from the grid. On a game's land whose rivers keep
/// their seasons (`conditions::Field::stages`), each vertex's colour is the nearest river's level
/// and its depth at its mean flow, as the rules read heights (`newland::ruled`), for its floods
/// (terrain.wesl `river_flood`).
fn one_chunks(g: &Ground, one: &crate::newland::one_ground::OneGround) -> Vec<Mesh> {
    let normals = one.normals();
    let marsh = |x: f32, z: f32| g.laid.as_ref().map_or(0.0, |l| crate::world::grid_at(&l.marsh, g.gw, g.gh, x, z));
    let cv = CHUNK * VRES;
    let mut out = Vec::new();
    for cj in 0..g.h.div_ceil(CHUNK) {
        for ci in 0..g.w.div_ceil(CHUNK) {
            let (i0, j0) = (ci * cv, cj * cv);
            let (i1, j1) = ((i0 + cv).min(g.gw - 1), (j0 + cv).min(g.gh - 1));
            let (used, idx) = one.chunk(i0, j0, i1, j1);
            if idx.is_empty() || used.iter().all(|&v| one.verts[v as usize].y <= -0.75) {
                continue;
            }
            let pos: Vec<[f32; 3]> = used.iter().map(|&v| one.verts[v as usize].to_array()).collect();
            let nrm: Vec<[f32; 3]> = used.iter().map(|&v| normals[v as usize].to_array()).collect();
            let uv: Vec<[f32; 2]> = used.iter().map(|&v| {
                let p = one.verts[v as usize];
                [crate::world::flood_at(g, p.x, p.z), marsh(p.x, p.z)]
            }).collect();
            // (and a second pair, for the beds and the banks the ground paints, terrain.wesl
            // `beds_and_banks`: the distance from the rivers' and lakes' edge, the depth under
            // their water)
            let water: Vec<[f32; 2]> = used.iter().map(|&v| {
                let v = v as usize;
                [one.inland[v], crate::newland::one_ground::bed_depth(one.level[v], one.verts[v].y)]
            }).collect();
            let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
            m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
            m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
            m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
            m.insert_attribute(Mesh::ATTRIBUTE_UV_1, water);
            if !g.conditions.stages.is_empty() {
                let ruled = crate::newland::ruled;
                let floods: Vec<[f32; 4]> = used.iter().map(|&v| {
                    let (level, depth) = (one.level[v as usize], one.depth[v as usize]);
                    [ruled(level), ruled(level + depth) - ruled(level), 0.0, 1.0]
                }).collect();
                m.insert_attribute(Mesh::ATTRIBUTE_COLOR, floods);
            }
            m.insert_indices(Indices::U32(idx));
            out.push(m);
        }
    }
    out
}

/// Height of the terrain mesh itself, two flat triangles per quad as
/// `terrain_mesh` builds it (inside a quad this differs a little from the
/// bilinear `world::height_at`).
pub fn mesh_height(g: &Ground, x: f32, z: f32) -> f32 {
    if let Some(one) = &g.one {
        return one.height(x, z);
    }
    let gx = (x * VRES as f32).clamp(0.0, (g.gw - 1) as f32 - 0.001);
    let gy = (z * VRES as f32).clamp(0.0, (g.gh - 1) as f32 - 0.001);
    let (i, j) = (gx.floor() as usize, gy.floor() as usize);
    let (tx, ty) = (gx - i as f32, gy - j as f32);
    let k = j * g.gw + i;
    let (a, b, c, d) = (g.hgt[k], g.hgt[k + 1], g.hgt[k + g.gw], g.hgt[k + g.gw + 1]);
    if tx + ty <= 1.0 { a + (b - a) * tx + (c - a) * ty } else { d + (c - d) * (1.0 - tx) + (b - d) * (1.0 - ty) }
}

/// The deep floor beyond the map, under the sea's surface.
pub const SEA_FLOOR: f32 = -1.15;

/// How far the ground beyond the map runs, in cells, from the map's edge down to the deep floor.
pub const APRON_REACH: f32 = 6.0;

/// The ground beyond the map's edge, `off` cells out from a point of the edge at height `edge`:
/// land at the edge comes down to the water within a quarter of a cell or so, as a shore does,
/// and the shallows go on down steeply at first, as a shore's do; deep water's floor goes on
/// level from the edge, with no crease there for the water's colour to show; and each comes
/// level with the deep floor at `APRON_REACH`. sea.wesl's `ground_at` has the same.
pub fn apron_height(edge: f32, off: f32) -> f32 {
    let smooth = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let wet = edge.min(-0.02);
    let t = (off / APRON_REACH).clamp(0.0, 1.0);
    let steep = 1.0 - smooth((-wet - 0.1) / 0.4);
    let fall = smooth(t) + (1.0 - (1.0 - t) * (1.0 - t) - smooth(t)) * steep;
    wet + (SEA_FLOOR - wet) * fall + (edge - wet) * (1.0 - smooth(off / 0.3))
}

/// The rings of the ground beyond the map, in cells out from its edge.
const APRON_RINGS: [f32; 11] = [0.0, 0.06, 0.15, 0.3, 0.5, 0.8, 1.2, 1.8, 2.7, 4.0, APRON_REACH];

/// The ground beyond the map's edge, from the edge's own heights down to the deep floor, drawn
/// with the ground's material as the map's own ground is (Lexi, 5 December 2026, note 122:
/// "Placing land at the edge of the world gives a funky line of no water"): land at the edge runs
/// down into the sea and is not cut off, and the sea bed seen through the water has no step at
/// the edge, where it went from the ground's own to the flat floor beyond.
pub fn edge_apron(g: &Ground) -> Mesh {
    let step = 1.0 / VRES as f32;
    let (gw, gh) = (g.gw, g.gh);
    let (w, h) = ((gw - 1) as f32 * step, (gh - 1) as f32 * step);
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut nrm: Vec<[f32; 3]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    // a strip of rings out from a line of the edge's points, each with its height and the way
    // out; each point's normal from its fall outward (so the strips and the fans at the corners
    // meet with no seam)
    let mut strip = |edge: &[(f32, f32, f32)], out: &dyn Fn(usize) -> (f32, f32)| {
        let base = pos.len() as u32;
        let n = edge.len();
        for &off in &APRON_RINGS {
            for (i, &(x, z, y)) in edge.iter().enumerate() {
                let (ox, oz) = out(i);
                let yy = apron_height(y, off);
                let fall = (apron_height(y, off + 0.01) - apron_height(y, (off - 0.01).max(0.0))) / (off + 0.01 - (off - 0.01).max(0.0));
                pos.push([x + ox * off, yy, z + oz * off]);
                nrm.push(bevy::math::Vec3::new(-fall * ox, 1.0, -fall * oz).normalize().to_array());
            }
        }
        for r in 0..APRON_RINGS.len() - 1 {
            for i in 0..n - 1 {
                let a = base + (r * n + i) as u32;
                let (b, c, d) = (a + 1, a + n as u32 + 1, a + n as u32);
                idx.extend([a, b, c, a, c, d]);
            }
        }
    };
    let hgt = |i: usize, j: usize| g.hgt[j * gw + i];
    let north: Vec<_> = (0..gw).map(|i| (i as f32 * step, 0.0, hgt(i, 0))).collect();
    let south: Vec<_> = (0..gw).map(|i| (i as f32 * step, h, hgt(i, gh - 1))).collect();
    let west: Vec<_> = (0..gh).map(|j| (0.0, j as f32 * step, hgt(0, j))).collect();
    let east: Vec<_> = (0..gh).map(|j| (w, j as f32 * step, hgt(gw - 1, j))).collect();
    strip(&north, &|_| (0.0, -1.0));
    strip(&south, &|_| (0.0, 1.0));
    strip(&west, &|_| (-1.0, 0.0));
    strip(&east, &|_| (1.0, 0.0));
    // and round each corner, a fan of the corner's own height between the two strips
    const FAN: usize = 8;
    for (x, z, y, a0) in [(0.0, 0.0, hgt(0, 0), 180.0f32), (w, 0.0, hgt(gw - 1, 0), 270.0), (w, h, hgt(gw - 1, gh - 1), 0.0), (0.0, h, hgt(0, gh - 1), 90.0)] {
        let around: Vec<(f32, f32, f32)> = (0..=FAN).map(|_| (x, z, y)).collect();
        strip(&around, &|i| {
            let a = (a0 + 90.0 * i as f32 / FAN as f32).to_radians();
            (a.cos(), a.sin())
        });
    }
    // each triangle facing up
    for t in idx.chunks_mut(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| bevy::math::Vec3::from_array(pos[i as usize]));
        if (b - a).cross(c - a).y < 0.0 {
            t.swap(1, 2);
        }
    }
    let uv = vec![[0.0f32, 0.0]; pos.len()];
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_indices(Indices::U32(idx));
    m
}

/// A flat square at height `y`, facing up.
pub fn plane(x0: f32, z0: f32, x1: f32, z1: f32, y: f32) -> Mesh {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]]);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 4]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
    m.insert_indices(Indices::U32(vec![0, 2, 1, 0, 3, 2]));
    m
}

// ------------------------------------------------------------------ the ground material

/// The ground: Bevy's StandardMaterial for light, shadow, ambient occlusion and
/// fog, with a fragment shader that paints the land patchwork per pixel.
pub type GroundMaterial = ExtendedMaterial<StandardMaterial, Patchwork>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Patchwork {
    #[uniform(100)]
    pub params: PatchworkParams,
    /// per parcel, this year: its class, how wooded it is and its town density (`year_parcels`)
    #[texture(101)]
    pub year: Handle<Image>,
    /// per parcel, fixed: the field depth and terrain class, the year of
    /// enclosure, the grass among its arable and its soil (`fixed_parcels`)
    #[texture(102)]
    pub fixed: Handle<Image>,
    /// the land's colours, from the look
    #[uniform(103)]
    pub paint: crate::look::LandUniform,
    /// per cell, the map overlay: a tint and the region it belongs to (`overlay.rs`)
    #[texture(104)]
    pub overlay: Handle<Image>,
    /// the rivers for the far view: the distance to the nearest and its width (`river_far`)
    #[texture(105)]
    #[sampler(106)]
    pub rivers: Handle<Image>,
    /// this year's wood and heath as two smooth fields, eight texels to a
    /// cell and read between them (`world::YearLand::field`, `land_field`)
    #[texture(107)]
    #[sampler(108)]
    pub field: Handle<Image>,
    /// the sea's colours, for the water the ground paints where the sea's smooth shore lies over
    /// ground the mesh has above the tide
    #[uniform(109)]
    pub sea_paint: crate::look::SeaUniform,
    /// the sea's shore drawn smooth (`shore_image`)
    #[texture(110)]
    #[sampler(111)]
    pub shore: Handle<Image>,
    /// how the water moves and froths, for the water the ground paints as the sea does, and the
    /// clock it moves by (`WaterClock`)
    #[uniform(112)]
    pub surface: crate::look::WaterSurfaceUniform,
    /// the ground worked out from the land's conditions (`conditions::Field`): the map's cells across
    /// and down where it has any, nought where it has none
    #[uniform(113)]
    pub conditions: GroundField,
    /// and those conditions cell by cell, as numbers: the months, their water, each kind of
    /// ground's colours (`conditions::image`)
    #[texture(114)]
    pub conditions_field: Handle<Image>,
    /// the kinds of ground over the map where they are worked out (`sites::SiteGrid`,
    /// `sites_image`), read between texels
    #[texture(115)]
    #[sampler(116)]
    pub sites: Handle<Image>,
    /// and how far each spot of them is the woods' floor and how far the open ground's grass, over
    /// their means (`sites::SiteGrid::floors`, `floors_image`), read between texels by the same
    /// sampler
    #[texture(117)]
    pub floors: Handle<Image>,
    /// the trees summed into the canopy they are far off, four layers (`canopy::Canopy`), read
    /// between texels by the sites' sampler
    #[texture(118, dimension = "2d_array")]
    pub canopy: Handle<Image>,
    /// the cut (cut.rs `Cut::uniform`): nothing is drawn on the side it takes away
    #[uniform(130)]
    pub cut: Vec4,
}

/// The ground worked out from the land's conditions as the ground's shader reads it (terrain.wesl
/// `GroundField`): the map's cells across and down where it has any (`conditions::size`), nought where
/// it has none. Everything else of it is in its texture, which has room for as many places as
/// the map has cells.
#[derive(Clone, Copy, Debug, Default, Reflect, ShaderType)]
pub struct GroundField {
    pub size: Vec4,
}

#[derive(Clone, Copy, Debug, Reflect, ShaderType)]
pub struct PatchworkParams {
    /// the date, the phase of the calendar's year (0 its turn, midwinter on the island): a place's
    /// own months are read at it (the ground from its conditions); the island's looks read `isle`
    /// and `cold`, the region's own year at it (region_year.rs)
    pub season: f32,
    /// map size in cells
    pub width: f32,
    pub height: f32,
    /// 1 draws flat, unlit class colours for checking against `world::class_at`
    pub debug: u32,
    /// the calendar year shown, for the open fields
    pub year: f32,
    /// how strongly the map overlay is washed over the land; 0 for none, and
    /// then the ground is drawn exactly as without one
    pub overlay: f32,
    /// how far the overlay's tints blend across the edge of a square, in squares
    pub overlay_soft: f32,
    /// 1 draws an ink line where the overlay's regions meet
    pub overlay_lines: f32,
    /// the first block of the parcel textures along each axis (`world::Land`)
    pub block_i0: i32,
    pub block_j0: i32,
    /// (task A) 1 in a run whose towns keep their ground (`Replay::kept`)
    pub town_kept: f32,
    /// 1 on the new land, whose shore is the first third of a metre above the
    /// tide stretched to a beach's height (`newland::units`): it is drawn far
    /// steeper than it is, and is not turned to shingle for that
    pub soft_shore: f32,
    /// 1 when the map view has cells whose tint lies on built ground only
    /// (`overlay::Lie`): the shader then reads the lower half of the overlay's texture
    pub overlay_built: f32,
    /// the showcase's row of squares of ground (`world::Squares`): its first corner and its far
    /// one, in cells; and each square's side, 0 for none
    pub squares: Vec4,
    pub square_side: f32,
    /// how many times taller the hills are drawn than the shader's rules were written for
    /// (`newland::relief`): 1 as the game comes and on the old kind of island
    pub relief: f32,
    /// 1 while the trees are not drawn (a map view, `--ground-debug`): the ground then paints the
    /// canopy they would be near and far (canopy.rs)
    pub trees_hidden: f32,
    /// 1 while the ground is painted the old way, from the look file's colours of each kind of land
    /// and not from its conditions, to set beside the new (old_ground.rs; Lexi 150)
    pub old_ground: f32,
    /// each year of the leaves the canopy goes by (`canopy::Years`): its tint, linear, and 1 while
    /// it is in leaf (`canopy::leaves_now`)
    pub leaves: [Vec4; crate::canopy::SLOTS],
    /// the map view's stack (`overlay::paint`): 1 where the Colour row tints the land, 0 where
    /// the wash only rules the Borders row's lines
    pub overlay_tint: f32,
    /// the base under the rows (`stack::Base`): 0 the diorama, 1 faded, 2 paper
    pub base: f32,
    /// 1 draws the Contours row's lines, from the third band of the overlay's texture
    pub contours: f32,
    /// the swipe of a comparison (`swipe.rs`): left of this x, in the window's pixels, the wash
    /// is the compared year's (the overlay texture's fourth and fifth bands); below 0, none
    pub swipe: f32,
    /// the phase of the island's year whose look of growing things the region has on the date
    /// `season` (region_year.rs `isle`): the fields, the grass, the hedges, the heath, the gardens
    pub isle: f32,
    /// how deep in its winter's cold the region is, 0 to 1 (region_year.rs `cold`): the frost on
    /// the ground, the snow line come down the hills, the pools frozen
    pub cold: f32,
    /// 1 on the new land, whose sea's shore is drawn smooth from `shore` (`newland::shore`); 0
    /// leaves the shore where the mesh crosses the tide, as it was drawn before
    pub sea_shore: f32,
}

impl MaterialExtension for Patchwork {
    fn fragment_shader() -> ShaderRef {
        "embedded://isostate_viewer/terrain.wesl".into()
    }

    // (the depth, normals and shadows go by the cut, cut.rs)
    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://isostate_viewer/cut_prepass.wesl".into()
    }
}

/// Embed the ground and sea shaders in the binary and register the materials.
pub fn register(app: &mut App) {
    embedded_asset!(app, "terrain.wesl");
    embedded_asset!(app, "sea.wesl");
    embedded_asset!(app, "cut_prepass.wesl");
    app.add_plugins(MaterialPlugin::<GroundMaterial>::default())
        .add_plugins(MaterialPlugin::<SeaMaterial>::default());
}

/// The ground's and the sea's systems, for the game (main.rs `game_plugins`): the materials are
/// the program's (`register`), the sea and its clock the game's.
pub fn plugin(app: &mut App) {
    app.init_resource::<WaterClock>().add_systems(Startup, spawn_sea).add_systems(Update, (show_year, hold_the_water));
}

/// The clock the water moves by: the game's, or a moment it is held at, in seconds (`--time`, and
/// each moment of a strip of pictures: main.rs `take_shot`). Held, a picture of the water is the
/// same picture every time it is taken.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct WaterClock(pub Option<f32>);

/// The water's clock handed to the sea, the lakes and the ground whenever it changes.
fn hold_the_water(clock: Res<WaterClock>, mut seas: ResMut<Assets<SeaMaterial>>, mut grounds: ResMut<Assets<GroundMaterial>>) {
    if !clock.is_changed() {
        return;
    }
    let at = clock.0.map_or(crate::look::FOLLOW_THE_GAME, |t| t.max(0.0));
    for (_, m) in seas.iter_mut() {
        m.extension.surface.clock = at;
    }
    for (_, m) in grounds.iter_mut() {
        m.extension.surface.clock = at;
    }
}

/// Tell the ground shader which year is shown, for the open fields round the
/// towns, which are enclosed in a year of their own.
fn show_year(tl: Res<crate::Timeline>, data: Res<crate::Data>, sm: Option<Res<crate::SeasonMats>>, mut mats: ResMut<Assets<GroundMaterial>>, mut last: Local<Option<i32>>) {
    let Some(sm) = sm else { return };
    let year = data.r.y0 + (tl.t.floor() as i32).clamp(0, data.r.ny as i32 - 1);
    if *last == Some(year) {
        return;
    }
    if let Some(mut m) = mats.get_mut(&sm.terrain) {
        m.extension.params.year = year as f32;
        // (task A) a live game knows whether its towns keep their ground once its first year is in
        m.extension.params.town_kept = data.r.kept() as u8 as f32;
        *last = Some(year);
    }
}

// ------------------------------------------------------------------ the sea

/// The sea's surface: Bevy's StandardMaterial, blended, with a fragment shader
/// (sea.wesl) that reads the depth of the water from the ground's heightfield.
pub type SeaMaterial = ExtendedMaterial<StandardMaterial, Sea>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Sea {
    #[uniform(100)]
    pub params: SeaParams,
    /// the ground's height at every vertex, one float each
    #[texture(101, sample_type = "float", filterable = false)]
    pub heights: Handle<Image>,
    /// the water's colours, from the look
    #[uniform(102)]
    pub paint: crate::look::SeaUniform,
    /// the sea's shore drawn smooth (`shore_image`)
    #[texture(103)]
    #[sampler(104)]
    pub shore: Handle<Image>,
    /// how the water moves and froths and how clear it is, from the look, and the clock it moves
    /// by (`WaterClock`)
    #[uniform(105)]
    pub surface: crate::look::WaterSurfaceUniform,
    /// the cut (cut.rs `Cut::uniform`): nothing is drawn on the side it takes away
    #[uniform(130)]
    pub cut: Vec4,
}

#[derive(Clone, Copy, Debug, Reflect, ShaderType)]
pub struct SeaParams {
    pub grid_w: f32,
    pub grid_h: f32,
    pub res: f32,
    pub season: f32,
    /// how many times deeper the water reads than the ground says: 1 for the sea; for a lake,
    /// whose depth the ground draws far shallower than the sea's (newland::units), more
    pub depth_scale: f32,
    /// what the water's colour is multiplied by (rgb), and how much (w): a lake goes to steel
    /// with the rivers in the depth of winter (main.rs, `seasons`); the sea, nothing
    pub tint: Vec4,
    /// 1 for the one ground's water (`newland::one_ground`), which carries the depth its colour
    /// reads and its span at every vertex (UV_0), and is not read from `heights`; 0 for the rest
    pub own_depth: f32,
    /// 1 for the sea of the new land, whose shore is drawn smooth from `shore`: none of it on the
    /// land's side, and the foam along it; 0 for a lake, and for the sea of the old kind of island
    pub shore: f32,
}

/// How much deeper a lake's water reads than the ground draws it: four metres of lake are drawn
/// some twenty times shallower than four metres of sea, so that its shallows, its froth and its
/// deep go by the same depths as the sea's.
pub const LAKE_DEPTH_SCALE: f32 = 20.0;

/// The lakes' water (on the new land), drawn as the sea is: its handle, for the seasons.
#[derive(Resource)]
pub struct LakeWater(pub Handle<SeaMaterial>);

impl MaterialExtension for Sea {
    fn fragment_shader() -> ShaderRef {
        "embedded://isostate_viewer/sea.wesl".into()
    }
}

/// A sheet of water at sea level over the whole map and well beyond.
fn spawn_sea(mut commands: Commands, data: Res<crate::Data>, look: Res<crate::look::TheLook>, mut meshes: ResMut<Assets<Mesh>>, mut seas: ResMut<Assets<SeaMaterial>>, mut images: ResMut<Assets<Image>>) {
    let g = &data.g;
    let size = Extent3d { width: g.gw as u32, height: g.gh as u32, depth_or_array_layers: 1 };
    let bytes: Vec<u8> = g.hgt.iter().flat_map(|h| h.to_le_bytes()).collect();
    let mut img = Image::new(size, TextureDimension::D2, bytes, TextureFormat::R32Float, RenderAssetUsages::RENDER_WORLD);
    img.sampler = ImageSampler::nearest();
    let heights = images.add(img);
    let shore = images.add(shore_image(g));
    let (w, h) = (g.w as f32, g.h as f32);
    let mat = seas.add(SeaMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: look.surfaces.sea,
            reflectance: look.surfaces.sea_reflectance,
            ..default()
        },
        extension: Sea {
            params: SeaParams { grid_w: g.gw as f32, grid_h: g.gh as f32, res: VRES as f32, season: 0.5, depth_scale: 1.0, tint: Vec4::new(1.0, 1.0, 1.0, 0.0), shore: smooth_shore(g), own_depth: 0.0 },
            heights: heights.clone(),
            paint: look.sea.uniform(),
            shore,
            surface: look.water_surface.uniform(crate::look::FOLLOW_THE_GAME),
            cut: Vec4::ZERO,
        },
    });
    commands.spawn((Mesh3d(meshes.add(plane(-4.0 * w, -4.0 * h, 5.0 * w, 5.0 * h, 0.0))), MeshMaterial3d(mat.clone()), bevy::light::NotShadowCaster));
    // the lakes, each a sheet at its level, in the sea's water: their shallows, their froth along
    // the shore and their deep as the sea's (Lexi 95: "in big enough bits of water (like lakes and
    // around the coastline) add stylised white froth")
    // (on the one ground the rivers, the lakes and their joins with the sea are its own water,
    // one mesh in the sea's material: `one_water`)
    if let Some(one) = &g.one {
        let mut water = seas.get(&mat).cloned().expect("the sea's water was just made");
        water.extension.params.own_depth = 1.0;
        water.extension.params.tint = Vec4::new(1.0, 1.0, 1.0, 1.0);
        water.extension.params.shore = 0.0;
        let water = seas.add(water);
        commands.spawn((Mesh3d(meshes.add(one_water(one))), MeshMaterial3d(water.clone()), bevy::light::NotShadowCaster));
        commands.insert_resource(LakeWater(water));
        return;
    }
    if let Some(laid) = g.laid.as_ref() {
        let mut b = crate::meshkit::Builder::default();
        laid.sheets(&mut b, *look.water.river);
        if !b.is_empty() {
            let mut lake = seas.get(&mat).cloned().expect("the sea's water was just made");
            lake.extension.params.depth_scale = LAKE_DEPTH_SCALE / crate::newland::relief();
            lake.extension.params.tint = Vec4::new(1.0, 1.0, 1.0, 1.0);
            // (a lake's shore is its sheet's edge)
            lake.extension.params.shore = 0.0;
            let lake = seas.add(lake);
            commands.spawn((Mesh3d(meshes.add(crate::meshkit::into_mesh(b))), MeshMaterial3d(lake.clone()), bevy::light::NotShadowCaster));
            commands.insert_resource(LakeWater(lake));
        }
    }
}

/// The one ground's water as a mesh for the sea's material (`OneGround::water_mesh`): facing up,
/// each vertex with the depth its colour reads and its span (UV_0, sea.wesl `own_depth`).
fn one_water(one: &crate::newland::one_ground::OneGround) -> Mesh {
    let w = one.water_mesh();
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; w.pos.len()]);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, w.pos);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, w.uv);
    m.insert_indices(Indices::U32(w.idx));
    m
}

pub fn patchwork_params(r: &Replay, g: &Ground, season: f32, debug: bool) -> PatchworkParams {
    let year = crate::region_year::of(r);
    PatchworkParams { season, isle: year.isle(season), cold: year.cold(season), width: r.w as f32, height: r.h as f32, debug: debug as u32, year: r.y0 as f32, overlay: 0.0, overlay_soft: 0.06, overlay_lines: 0.0, block_i0: g.land.bi0, block_j0: g.land.bj0, town_kept: r.kept() as u8 as f32, soft_shore: g.laid.is_some() as u8 as f32, overlay_built: 0.0, sea_shore: smooth_shore(g), squares: Vec4::new(g.squares.lo.x, g.squares.lo.y, g.squares.hi.x, g.squares.hi.y), square_side: g.squares.side, relief: if g.laid.is_some() { crate::newland::relief() } else { 1.0 }, trees_hidden: 0.0, old_ground: 0.0, leaves: [Vec4::ZERO; crate::canopy::SLOTS], overlay_tint: 1.0, base: 0.0, contours: 0.0, swipe: -1.0 }
}

/// 1 where the sea's shore is drawn smooth (`newland::shore`): on the new land, unless
/// `ISOSTATE_OLD_SHORE` is set (`newland::shore::shore_unless_old`).
pub fn smooth_shore(g: &Ground) -> f32 {
    g.laid.as_ref().is_some_and(|l| l.sea_shore.w > 0) as u8 as f32
}

/// The sea's shore drawn smooth (`newland::shore`), as the shaders read it, between texels,
/// sixteen to a cell: the distance from the shore, the shore at a half, the land above it and the
/// sea below; how near narrow water the spot is; and the ground as drawn, smoothed (`Shore::texels`). (On the old kind of island,
/// which has none, one texel of land, which nothing reads.)
pub fn shore_image(g: &Ground) -> Image {
    let (w, h, data) = match &g.laid {
        Some(laid) if laid.sea_shore.w > 0 => (laid.sea_shore.w, laid.sea_shore.h, laid.sea_shore.texels()),
        _ => (1, 1, crate::sites::half_bytes([1.0, 0.0, 0.0, 0.0])),
    };
    let size = Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 };
    if let (Some(one), true) = (&g.one, w > 1) {
        return one_shore_image(one, size, data);
    }
    let mut img = Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba16Float, RenderAssetUsages::RENDER_WORLD);
    img.sampler = ImageSampler::linear();
    img
}

/// The kinds of ground over the map as the ground's shader reads them (`sites::SiteGrid`,
/// `showcase::wilds::sites_grid`), read between texels; one texel of fresh ground where
/// there are none.
pub fn sites_image(grid: &crate::sites::SiteGrid) -> Image {
    if grid.texels.is_empty() {
        halves(1, 1, &[0.0; 4], TextureFormat::Rgba16Float)
    } else {
        halves(grid.w, grid.h, grid.texels.as_flattened(), TextureFormat::Rgba16Float)
    }
}

/// How far each spot of the real places' lands is the woods' floor and how far the open ground's
/// grass, over their means, as the ground's shader reads them (`sites::SiteGrid::floors`), read
/// between texels; one texel of each at its mean where they are not worked out. On a planet's land
/// (`by_year`), whose are laid by each year's trees (`scatter::YearMeshes::floors`, written in by
/// year.rs `rebuild_year`), as many texels as the kinds of ground's, each at the mean until then.
pub fn floors_image(grid: &crate::sites::SiteGrid, by_year: bool) -> Image {
    if !grid.floors.is_empty() {
        halves(grid.w, grid.h, grid.floors.as_flattened(), TextureFormat::Rg16Float)
    } else if by_year && !grid.texels.is_empty() {
        halves(grid.w, grid.h, &vec![1.0; 2 * grid.w * grid.h], TextureFormat::Rg16Float)
    } else {
        halves(1, 1, &[1.0; 2], TextureFormat::Rg16Float)
    }
}

/// A texture of `w` by `h` texels of half floats, as many to each as `format` has, read between
/// texels.
fn halves(w: usize, h: usize, values: &[f32], format: TextureFormat) -> Image {
    let data = crate::sites::half_bytes(values.iter().copied());
    let size = Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 };
    let mut img = Image::new(size, TextureDimension::D2, data, format, RenderAssetUsages::RENDER_WORLD);
    img.sampler = ImageSampler::linear();
    img
}

/// The sea's shore drawn smooth as `shore_image` gives it, on the one ground (`newland::one_ground`)
/// with its fourth half float: how near the rivers' and lakes' water is, so that the sea's foam is not
/// ruled across a river's mouth (sea.wesl, `mouth_at`). It is nought an eighth of a cell (250 m) or
/// more from their water and rises to 1 an eighth of a cell inside it, read between texels.
fn one_shore_image(one: &crate::newland::one_ground::OneGround, size: Extent3d, mut data: Vec<u8>) -> Image {
    use rayon::prelude::*;
    let (w, per) = (size.width as usize, crate::newland::shore::PER_CELL as f32);
    data.par_chunks_mut(8).enumerate().for_each(|(i, t)| {
        let (x, z) = (((i % w) as f32 + 0.5) / per, ((i / w) as f32 + 0.5) / per);
        let near = ((0.125 - one.water.at(x, z).inland) / 0.25).clamp(0.0, 1.0);
        t[6..8].copy_from_slice(&crate::sites::half_bits(near).to_le_bytes());
    });
    let mut img = Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba16Float, RenderAssetUsages::RENDER_WORLD);
    img.sampler = ImageSampler::linear();
    img
}

/// The bit of a parcel's depth byte that says it lies in a filled square
/// (terrain.wesl reads the depth from the low seven, which never reach it).
pub const FILLED_BIT: u8 = 128;
/// The bit of what a parcel is farmed as that says its grass is open range (`YearLand::range`).
pub const RANGE_BIT: u8 = 64;

/// The year's land for every parcel, as the shader reads it: its class
/// (`world::year_land`), how many times it is cut into fields this year
/// (`YearLand::depth`), the town density of its cell that scatter.rs builds
/// houses by, and what it is farmed as where neither wood nor heath stands
/// on it (`YearLand::under`).
pub fn year_parcels(r: &Replay, g: &Ground, k: usize, land: &crate::world::YearLand) -> Vec<u8> {
    let mut out = Vec::with_capacity(land.class.len() * 4);
    for (i, &class) in land.class.iter().enumerate() {
        let off = k * r.n + g.land.wcell[i] as usize;
        // (task A) on kept town ground, how many houses stand on the cell against the most a cell
        // comes to hold: its closes are gardens between the houses while it is young
        let kept = land.town.cells.get(&g.land.wcell[i]).filter(|_| class == crate::world::URBAN).map(|c| (c.houses as f32 / 119.0 * 255.0).min(255.0) as u8);
        let dense = kept.unwrap_or(if r.use_[off] == r.header.urban_use() { r.inten[off] } else { 115 });
        // (task A) a parcel of town ground is never farmed, so its last byte says which of
        // its eight closes are built up
        let last = if class == crate::world::URBAN { land.town.built[i] } else { land.under[i] | if land.range.get(i).is_some_and(|&x| x) { RANGE_BIT } else { 0 } };
        // (on town ground the depth's high bit says the parcel is in a filled square, whose
        // closes not built up are its park, never the paddocks of a town's edge)
        let filled = class == crate::world::URBAN && land.town.in_filled(g.land.wcell[i]);
        out.extend_from_slice(&[class, land.depth[i] | if filled { FILLED_BIT } else { 0 }, dense, last]);
    }
    out
}

/// What does not change about each parcel: how finely it is cut into fields
/// (the low four bits) and the terrain class of its cell (0 sea, 1 lowland,
/// 2 hills, 3 mountains; the high four); the year its open fields are
/// enclosed, less 1750 (0 if they never were open); how much of its arable is
/// under grass; and the tone of its soil.
pub fn fixed_parcels(r: &Replay, g: &Ground) -> Vec<u8> {
    let l = &g.land;
    let mut out = Vec::with_capacity(l.at.len() * 4);
    for i in 0..l.at.len() {
        let open = if l.open_until[i] > 0 { (l.open_until[i] - 1750).clamp(1, 255) as u8 } else { 0 };
        out.extend_from_slice(&[l.depth[i] | (r.terrain[l.wcell[i] as usize] << 4), open, l.ley[i], l.soil[i]]);
    }
    out
}

/// The rivers as the far view draws them, sixteen texels to a cell and read
/// between texels: how far each spot is from the middle of the nearest river
/// (255 is a quarter of a cell or more), and that river's half width (255 is
/// 0.06 of a cell). From far off the shader rules a thread along the rivers
/// that keeps a pixel or two of width, as a map does.
pub fn river_far(g: &Ground) -> Image {
    use rayon::prelude::*;
    const RES: usize = 16;
    let (tw, th) = (g.w * RES, g.h * RES);
    if let Some(one) = &g.one {
        return one_river_far(one, tw, th, RES);
    }
    let data: Vec<u8> = (0..tw * th)
        .into_par_iter()
        .flat_map_iter(|i| {
            let p = Vec2::new(((i % tw) as f32 + 0.5) / RES as f32, ((i / tw) as f32 + 0.5) / RES as f32);
            let (d, half) = g.water.nearest(p);
            [((d / 0.25).clamp(0.0, 1.0) * 255.0) as u8, ((half / 0.06).clamp(0.0, 1.0) * 255.0) as u8]
        })
        .collect();
    let size = Extent3d { width: tw as u32, height: th as u32, depth_or_array_layers: 1 };
    let mut img = Image::new(size, TextureDimension::D2, data, TextureFormat::Rg8Unorm, RenderAssetUsages::RENDER_WORLD);
    img.sampler = ImageSampler::linear();
    img
}

/// The rivers as the far view draws them on the one ground (`newland::one_ground`), as `river_far`
/// does but from the water drawn (`OneGround::far_river`): a river carried into a lake, and a
/// mouth's funnel, as the near water has them. The half width is to 0.15 of a cell (a mouth's
/// funnel at its widest), and the third byte, 255, tells the shader that the thread takes over
/// from the near water where a river comes to be too narrow to draw (terrain.wesl `one_thread`).
fn one_river_far(one: &crate::newland::one_ground::OneGround, tw: usize, th: usize, res: usize) -> Image {
    use rayon::prelude::*;
    let data: Vec<u8> = (0..tw * th)
        .into_par_iter()
        .flat_map_iter(|i| {
            let (d, half) = one.far_river(((i % tw) as f32 + 0.5) / res as f32, ((i / tw) as f32 + 0.5) / res as f32);
            [((d / 0.25).clamp(0.0, 1.0) * 255.0) as u8, ((half / 0.15).clamp(0.0, 1.0) * 255.0).round() as u8, 255, 255]
        })
        .collect();
    let size = Extent3d { width: tw as u32, height: th as u32, depth_or_array_layers: 1 };
    let mut img = Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
    img.sampler = ImageSampler::linear();
    img
}

/// A texture with one texel per parcel, eight in a row for each block of the
/// field system, which the shader reads with textureLoad. Replacing its data
/// later writes into the same GPU texture.
pub fn parcel_image(g: &Ground, data: Vec<u8>) -> Image {
    let size = Extent3d { width: (g.land.bw * 8) as u32, height: g.land.bh as u32, depth_or_array_layers: 1 };
    let mut img = Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba8Unorm, RenderAssetUsages::default());
    img.sampler = ImageSampler::nearest();
    img
}

/// The year's wood and heath (`world::YearLand::field`) as a texture the
/// shader reads between texels. Replacing its data later writes into the
/// same GPU texture.
pub fn field_image(g: &Ground, data: Vec<u8>) -> Image {
    let size = Extent3d { width: g.land.tw as u32, height: g.land.th as u32, depth_or_array_layers: 1 };
    let mut img = Image::new(size, TextureDimension::D2, data, TextureFormat::Rg8Unorm, RenderAssetUsages::default());
    img.sampler = ImageSampler::linear();
    img
}

/// A texture with one texel per map cell, which the shader reads with
/// textureLoad. Replacing its data later writes into the same GPU texture.
pub fn cell_image(r: &Replay, data: Vec<u8>, format: TextureFormat) -> Image {
    let size = Extent3d { width: r.w as u32, height: r.h as u32, depth_or_array_layers: 1 };
    let mut img = Image::new(size, TextureDimension::D2, data, format, RenderAssetUsages::default());
    img.sampler = ImageSampler::nearest();
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ground of the sea with land up to its east edge (Lexi 122: "Placing land at the edge of
    /// the world gives a funky line of no water").
    fn land_at_the_edge() -> Ground {
        let mut rows = vec![vec!['o'; 32]; 32];
        for row in rows.iter_mut().take(20).skip(12) {
            for c in row.iter_mut().skip(22) {
                *c = 'x';
            }
        }
        let text: String = rows.iter().map(|r| r.iter().collect::<String>() + "\n").collect();
        let m = crate::showcase::parse(&text).unwrap();
        let r = crate::showcase::replay(&m, &crate::showcase::fair::Fair::default());
        crate::world::build_ground(&r)
    }

    #[test]
    fn the_ground_beyond_the_edge_goes_from_the_edge_down_to_the_deep_floor() {
        for edge in [0.4, 0.05, -0.02, -0.3, -0.74, -1.0] {
            // it starts at the edge and ends on the floor, and never rises
            assert!((apron_height(edge, 0.0) - edge).abs() < 1e-6, "{edge}");
            assert!((apron_height(edge, APRON_REACH) - SEA_FLOOR).abs() < 1e-5 && (apron_height(edge, 9.0) - SEA_FLOOR).abs() < 1e-5, "{edge}");
            let mut last = apron_height(edge, 0.0);
            for i in 1..=600 {
                let h = apron_height(edge, i as f32 * 0.01);
                assert!(h <= last + 1e-6, "{edge}: rises at {}", i as f32 * 0.01);
                last = h;
            }
        }
        // land at the edge is under the water within a third of a cell, as a shore is
        for edge in [0.4, 0.1, 0.02] {
            assert!(apron_height(edge, 0.3) < 0.0, "{edge}: {}", apron_height(edge, 0.3));
        }
        // and deep water's floor goes on level from the edge: no crease for the water's colour
        let slope = (apron_height(-0.74, 0.05) - apron_height(-0.74, 0.0)) / 0.05;
        assert!(slope.abs() < 0.01, "{slope}");
    }

    #[test]
    fn the_ground_beyond_the_edge_meets_the_map_and_faces_up() {
        let g = land_at_the_edge();
        let m = edge_apron(&g);
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!("no positions") };
        let Some(Indices::U32(idx)) = m.indices() else { panic!("no indices") };
        let step = 1.0 / VRES as f32;
        let (w, h) = ((g.gw - 1) as f32 * step, (g.gh - 1) as f32 * step);
        // every point of the map's edge is a point of it, at the same height
        for j in 0..g.gh {
            let (z, y) = (j as f32 * step, g.hgt[j * g.gw + g.gw - 1]);
            assert!(pos.iter().any(|p| (p[0] - w).abs() < 1e-5 && (p[2] - z).abs() < 1e-5 && (p[1] - y).abs() < 1e-5), "the east edge at {z}");
        }
        // nothing of it is on the map, and it goes all the way round to the deep floor
        assert!(pos.iter().all(|p| p[0] <= 1e-4 || p[0] >= w - 1e-4 || p[2] <= 1e-4 || p[2] >= h - 1e-4));
        for (x, z) in [(-APRON_REACH, h * 0.5), (w + APRON_REACH, h * 0.5), (w * 0.5, -APRON_REACH), (w * 0.5, h + APRON_REACH), (w + APRON_REACH * std::f32::consts::FRAC_1_SQRT_2, h + APRON_REACH * std::f32::consts::FRAC_1_SQRT_2)] {
            assert!(pos.iter().any(|p| (p[0] - x).abs() < 0.2 && (p[2] - z).abs() < 0.2 && (p[1] - SEA_FLOOR).abs() < 1e-4), "nothing at the floor by {x},{z}");
        }
        // the land at the east edge stands there and goes down into the sea beyond it
        let land = g.hgt.iter().enumerate().filter(|(k, _)| k % g.gw == g.gw - 1).map(|(_, &y)| y).fold(f32::MIN, f32::max);
        assert!(land > 0.0, "the land does not reach the edge: {land}");
        for t in idx.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| bevy::math::Vec3::from_array(pos[i as usize]));
            assert!((b - a).cross(c - a).y >= -1e-9, "a triangle faces down at {a}");
        }
    }
}
