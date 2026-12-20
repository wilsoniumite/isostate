//! The cut: the land between the camera and a line through what it looks at is
//! taken away, and the face left standing shows what lies under the ground.
//!
//! Stella, 20 December 2026: "I can't cut away the map and see the mines
//! underneath the earth." C, or the Cut button on the map's column, cuts; C
//! again, or the button, puts the land back. The line runs through the spot
//! the camera looks at, square to the way it looks, and goes with the camera:
//! pan and the cut slides across the land, turn and it turns.
//!
//! What is drawn is the game's own, as it knows it (`face`):
//!
//! - the ground's height along the line, as the land is drawn;
//! - the rock at the surface of each 500 m node (`NewLand::rock`), carried
//!   down the face: what lies under it is not kept;
//! - each deposit the world holds at the node (the core's `prospect::Deposits`):
//!   a band whose top is at its depth in metres, and whose thickness shows its
//!   grade (the depth is kept, the thickness is not);
//! - what the hands have taken: the upper part of a band is worked out, in the
//!   share of its first richness the square has lost (`Holds::left`);
//! - the pits at work within half a square of the line, where the map draws
//!   them: a headframe and a shaft down to the top of the nearest of their
//!   deposit within a working's reach, and a gallery along it, or out to it
//!   where it lies off the line; a quarry or a clay pit is an open cut.
//!
//! Depths are drawn as the hills are, `newland::rise`: the same metres stand
//! as tall under the ground as over it.
//!
//! Everything else in the scene is cut in its shaders: the ground, the sea,
//! the trees, what is built and the ways, the rivers and the smoke all read
//! the plane (`CUT_BINDING`) and draw nothing on the camera's side of it, in
//! every pass, so that what is cut away casts no shadow. The things that move
//! (trains, carts, boats) are hidden one by one where they stand on that side.

// see the note at the top of ui.rs
#![allow(deprecated)]

use std::collections::HashMap;

use bevy::asset::embedded_asset;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use crate::meshkit::{self, hex, Builder};
use crate::newland::NewLand;
use crate::replay::Replay;
use crate::world::{self, Ground};

/// The binding every cut material holds the plane at, in its material's group.
#[cfg_attr(not(test), allow(dead_code))]
pub const CUT_BINDING: u32 = 130;

/// How deep the face is drawn with what the ground holds, in metres: a working's reach is 300
/// (the core's `prospect`), and a little more shows that nothing is drawn below it.
pub const DEPTH_M: f32 = 400.0;

/// The face's rows, in metres: what is drawn finer than this is rounded to it.
const ROW_M: f32 = 4.0;

/// The face's foot under the deepest of what is drawn, in cells.
const FOOT: f32 = 0.05;

/// How far from the line a pit is still drawn on the face, in cells (half a square).
pub const PIT_REACH: f32 = 0.5;

/// How far a working's gallery runs along its deposit from the shaft, in cells: a working
/// leases the deposit within its reach (the core's `MineParams::reach`, 2 cells).
const GALLERY_REACH: f32 = 2.0;

/// The face stands this far behind the plane, in cells, so the ground cut at the plane meets it.
const BEHIND: f32 = 0.002;

/// Where the land is cut, if it is.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct Cut {
    pub on: bool,
    /// the plane's normal across the map, pointing to the side taken away (the camera's)
    pub n: Vec2,
    /// and where it stands: a spot p is taken away where n · p > d
    pub d: f32,
}

impl Cut {
    /// The plane as the shaders read it: the normal in x and y, the distance in z, 1 in w while
    /// the land is cut (nought, and nothing is cut, otherwise).
    pub fn uniform(&self) -> Vec4 {
        if self.on { Vec4::new(self.n.x, self.n.y, self.d, 1.0) } else { Vec4::ZERO }
    }

    /// Whether a spot of the map is taken away.
    pub fn away(&self, x: f32, z: f32) -> bool {
        self.on && self.n.dot(Vec2::new(x, z)) > self.d
    }

    /// The cut through `target`, seen from a camera turned `yaw` about it.
    pub fn through(target: Vec3, yaw: f32) -> Cut {
        let n = Vec2::new(yaw.sin(), yaw.cos());
        Cut { on: true, n, d: n.dot(target.xz()) }
    }
}

/// Press the Cut button.
#[derive(Component)]
pub struct CutButton;

/// The face, one entity, made again when the cut moves or the year changes.
#[derive(Component)]
struct Face;

/// A thing that moves, hidden because it stands on the side cut away.
#[derive(Component)]
struct HiddenByCut;

/// Bevy's StandardMaterial, cut: the rivers and the smoke.
pub type CutStandard = ExtendedMaterial<StandardMaterial, CutOnly>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct CutOnly {
    #[uniform(130)]
    pub cut: Vec4,
}

impl MaterialExtension for CutOnly {
    fn fragment_shader() -> ShaderRef {
        "embedded://isostate_viewer/cut_standard.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://isostate_viewer/cut_prepass.wesl".into()
    }
}

/// A StandardMaterial that the cut takes away.
pub fn standard(base: StandardMaterial) -> CutStandard {
    CutStandard { base, extension: CutOnly::default() }
}

/// Embed the shaders and register the material (for every program that draws the island).
pub fn register(app: &mut App) {
    embedded_asset!(app, "cut_standard.wesl");
    embedded_asset!(app, "cut_prepass.wesl");
    app.add_plugins(MaterialPlugin::<CutStandard>::default());
}

/// The cut's systems, for the game.
pub fn plugin(app: &mut App) {
    app.init_resource::<Cut>().add_systems(Update, (toggle, follow, (to_materials, hide_movers, build_face)).chain());
}

/// How steeply the camera looks down at most once the land is cut, radians (some 29 degrees):
/// from higher the face is seen edge on.
const CUT_PITCH: f32 = 0.5;

fn toggle(keys: Res<ButtonInput<KeyCode>>, cards: Res<crate::game::CardOpen>, buttons: Query<&Interaction, (Changed<Interaction>, With<CutButton>)>, mut orbit: ResMut<crate::Orbit>, mut cut: ResMut<Cut>) {
    let pressed = buttons.iter().any(|i| *i == Interaction::Pressed);
    if pressed || (keys.just_pressed(KeyCode::KeyC) && !cards.0) {
        *cut = if cut.on { Cut::default() } else { Cut::through(orbit.target, orbit.yaw) };
        if cut.on && orbit.pitch > CUT_PITCH {
            orbit.pitch = CUT_PITCH;
        }
    }
}

/// The cut goes with the camera.
fn follow(orbit: Res<crate::Orbit>, mut cut: ResMut<Cut>) {
    if !cut.on {
        return;
    }
    let now = Cut::through(orbit.target, orbit.yaw);
    if (now.n - cut.n).length() > 1e-4 || (now.d - cut.d).abs() > 1e-4 {
        *cut = now;
    }
}

/// The plane to every material that is cut, whenever it moves. While the land is cut the
/// ground and what is built go by the mask, so that the shadows' pass runs their fragment
/// and what is taken away casts no shadow; uncut they are solid again, as they always were.
#[allow(clippy::too_many_arguments)]
fn to_materials(
    cut: Res<Cut>,
    mut grounds: ResMut<Assets<crate::terrain::GroundMaterial>>,
    mut seas: ResMut<Assets<crate::terrain::SeaMaterial>>,
    mut built: ResMut<Assets<crate::built::BuiltMaterial>>,
    mut trees: ResMut<Assets<crate::tree_fade::TreeMaterial>>,
    mut plain: ResMut<Assets<CutStandard>>,
    mut last: Local<Option<Vec4>>,
    mut count: Local<usize>,
) {
    let u = cut.uniform();
    // (a material made since, as a live game's year makes none, but the showcase might)
    let n = grounds.len() + seas.len() + built.len() + trees.len() + plain.len();
    if *last == Some(u) && *count == n {
        return;
    }
    *last = Some(u);
    *count = n;
    let solid = |a: &mut AlphaMode| {
        *a = match (*a, cut.on) {
            (AlphaMode::Opaque, true) => AlphaMode::Mask(0.5),
            (AlphaMode::Mask(_), false) => AlphaMode::Opaque,
            (a, _) => a,
        };
    };
    for (_, m) in grounds.iter_mut() {
        m.extension.cut = u;
        solid(&mut m.base.alpha_mode);
    }
    for (_, m) in built.iter_mut() {
        m.extension.cut = u;
        solid(&mut m.base.alpha_mode);
    }
    for (_, m) in seas.iter_mut() {
        m.extension.cut = u;
    }
    for (_, m) in trees.iter_mut() {
        m.extension.cut = u;
    }
    for (_, m) in plain.iter_mut() {
        m.extension.cut = u;
        if m.base.alpha_mode != AlphaMode::Blend {
            solid(&mut m.base.alpha_mode);
        }
    }
}

/// The trains, carts and boats on the side cut away are hidden where they stand, and shown
/// again when they cross back or the land is whole: anything small in Bevy's own material.
fn hide_movers(
    mut commands: Commands,
    cut: Res<Cut>,
    things: Query<(Entity, &GlobalTransform, &bevy::camera::primitives::Aabb, &Visibility), (With<MeshMaterial3d<StandardMaterial>>, Without<HiddenByCut>, Without<Face>)>,
    mut hidden: Query<(Entity, &GlobalTransform, &mut Visibility), With<HiddenByCut>>,
) {
    for (e, tf, mut vis) in &mut hidden {
        let p = tf.translation();
        if !cut.away(p.x, p.z) {
            *vis = Visibility::Inherited;
            commands.entity(e).remove::<HiddenByCut>();
        }
    }
    if !cut.on {
        return;
    }
    for (e, tf, aabb, vis) in &things {
        let p = tf.translation();
        if *vis != Visibility::Hidden && Vec3::from(aabb.half_extents).max_element() < 0.5 && cut.away(p.x, p.z) {
            commands.entity(e).insert((HiddenByCut, Visibility::Hidden));
        }
    }
}

/// The face, made again when the cut moves, the year turns or a new year comes in.
#[allow(clippy::too_many_arguments)]
fn build_face(
    mut commands: Commands,
    cut: Res<Cut>,
    data: Res<crate::Data>,
    tl: Res<crate::Timeline>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    faces: Query<(Entity, &Mesh3d), With<Face>>,
    mut last: Local<Option<(Cut, usize, usize)>>,
) {
    let k = (tl.t.floor().max(0.0) as usize).min(data.r.ny.saturating_sub(1));
    let now = (*cut, k, data.r.filled);
    if *last == Some(now) {
        return;
    }
    *last = Some(now);
    let built = if cut.on { face(&data.r, &data.g, &data.slots, k, &cut) } else { Builder::default() };
    let face = faces.iter().next();
    if built.is_empty() {
        if let Some((e, _)) = face {
            commands.entity(e).despawn();
        }
        return;
    }
    let mesh = meshkit::into_mesh(built);
    match face {
        Some((_, h)) => {
            if let Some(mut m) = meshes.get_mut(&h.0) {
                *m = mesh;
            }
        }
        None => {
            // (unlit, as a section is printed: its colours read the same whichever way the sun
            // stands to it)
            let mat = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, ..default() });
            commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(mat), Face, NotShadowCaster, NotShadowReceiver));
        }
    }
}

// ------------------------------------------------------------------ what the face shows

/// The rock at the surface, by the core's `landform::ROCK_*`: basement, the hard cap, soft
/// rock, a hard band, the vale, the coal measures, alluvium.
const ROCK: [u32; 7] = [0x8f8d8a, 0x9c968c, 0x958e85, 0xaeab9e, 0x9a9087, 0x74716d, 0xa9a08e];
const SOIL: u32 = 0x5b4632;
const WATER: u32 = 0x4f7d95;
/// Worked out: the galleries and the ground taken.
const WORKED: u32 = 0x5e3b28;
const SHAFT: u32 = 0x1a1512;
const TIMBER: u32 = 0x7a5534;
const IRON_FRAME: u32 = 0x8a3a2a;

/// The fewest rows a deposit's band is drawn in, where the next deposit's top comes close under its
/// own: 12 m, three rows.
const THINNEST: usize = 3;

/// The grounds whose colour on the Deposits view is their family's, shared with others that lie
/// beside them in a face (that view shows one kind at a time; the face shows all at once), each
/// in about the colour it has in a quarry's wall.
const OWN: [(&str, u32); 10] = [
    ("sand", 0xdcb866),
    ("limestone", 0xe6e1d0),
    ("fireclay", 0xc39a7a),
    ("graphite", 0x4b5868),
    ("gypsum", 0xf3f0ea),
    ("dolomite", 0xd6bfae),
    ("barite", 0xe9dccb),
    ("celestine", 0xbfd2e3),
    ("fluorspar", 0xa48cc6),
    ("magnesite", 0xf0eadb),
];

/// The colour of a ground's deposit on the face: its colour on the Deposits view, deep, or its own
/// where that colour is its family's (`OWN`); coal black.
fn ground_colour(ground: &str) -> u32 {
    if let Some((_, c)) = OWN.iter().find(|(g, _)| *g == ground) {
        return *c;
    }
    let field = if ground == isostate_core::world::IRON { "ore" } else { ground };
    crate::overlay::KINDS.iter().find(|k| k.field == field).map_or(0x7a6a5a, |k| k.stops[if ground == "coal" { 4 } else { 3 }])
}

/// A band's thickness on the face for a deposit's grade, in metres: a symbol, not a measure
/// (the core keeps a deposit's top, not how thick it is): 16 m, and 24 more for each step of
/// grade up to 2.
pub fn band_m(grade: f32) -> f32 {
    16.0 + 24.0 * grade.clamp(0.0, 2.0)
}

/// The field of the record that keeps what is left of a ground, as `Holds::left` numbers them.
fn left_kind(ground: &str) -> Option<u8> {
    let field = if ground == isostate_core::world::IRON { "ore" } else { ground };
    crate::replay::DEPOSIT_FIELDS.iter().position(|&f| f == field).map(|i| i as u8)
}

/// The share of its first richness each worked square still has in year k, by (cell, kind).
fn lefts(r: &Replay, k: usize) -> HashMap<(u32, u8), f32> {
    r.holds.left.get(k).map_or_else(HashMap::new, |l| l.iter().map(|&(c, kind, v)| ((c, kind), v as f32 / 255.0)).collect())
}

/// One stretch of a column of the face: from and to, metres under the ground, and its colour.
type Stretch = (f32, f32, u32);

/// What a column of the face holds under node `node`, from the ground down to `DEPTH_M`, as
/// stretches of one colour, top first: the rock, the deposits over it, and what of them is worked.
pub fn column(land: &NewLand, node: usize, cell: usize, left: &HashMap<(u32, u8), f32>) -> Vec<Stretch> {
    let rows = (DEPTH_M / ROW_M) as usize;
    let rock = ROCK.get(land.rock.get(node).copied().unwrap_or(0) as usize).copied().unwrap_or(ROCK[0]);
    let mut row: Vec<u32> = vec![rock; rows];
    row[0] = SOIL;
    let at = |m: f32| ((m / ROW_M).round().max(0.0) as usize).min(rows);
    // the deposits the node holds, from the shallowest: (top's row, band's last row, colour, share worked)
    let mut bands: Vec<(usize, usize, u32, f32)> = land
        .deposits
        .kinds
        .iter()
        .filter(|d| d.holds(node) && d.top_m(node).is_finite() && d.top_m(node) < DEPTH_M)
        .map(|d| {
            let top = d.top_m(node);
            let worked = left_kind(&d.ground).and_then(|kind| left.get(&(cell as u32, kind))).map_or(0.0, |l| (1.0 - l).clamp(0.0, 1.0));
            (at(top), at(top + band_m(d.grade(node))), ground_colour(&d.ground), worked)
        })
        .collect();
    bands.sort_by_key(|b| b.0);
    // a band's top is the deposit's, and its thickness only a symbol of its grade: where the next
    // deposit's top lies inside a band, the band ends there, keeping `THINNEST` rows, so that two
    // deposits at about one depth are both drawn and neither is painted over
    let mut from = 0;
    for i in 0..bands.len() {
        let (top, bottom, colour, worked) = bands[i];
        let a = top.max(from).min(rows);
        let next = bands.get(i + 1).map_or(usize::MAX, |n| n.0);
        let b = bottom.min(next).max(a + THINNEST).min(rows);
        let w = a + ((b - a) as f32 * worked).round() as usize;
        for (j, c) in row.iter_mut().enumerate().take(b).skip(a) {
            *c = if j < w { WORKED } else { colour };
        }
        from = b;
    }
    let mut out: Vec<Stretch> = Vec::new();
    for (i, &c) in row.iter().enumerate() {
        let (from, to) = (i as f32 * ROW_M, (i + 1) as f32 * ROW_M);
        match out.last_mut() {
            Some(s) if s.2 == c => s.1 = to,
            _ => out.push((from, to, c)),
        }
    }
    out
}

/// Where the line of the cut crosses the map: the ends of the stretch of it over the map, as
/// distances along it from the foot of the plane's normal.
fn span(w: f32, h: f32, cut: &Cut) -> Option<(f32, f32)> {
    let t = Vec2::new(-cut.n.y, cut.n.x);
    let o = cut.n * cut.d;
    let (mut lo, mut hi) = (f32::MIN, f32::MAX);
    for (o, t, max) in [(o.x, t.x, w), (o.y, t.y, h)] {
        if t.abs() < 1e-6 {
            if o < 0.0 || o > max {
                return None;
            }
            continue;
        }
        let (a, b) = ((0.0 - o) / t, (max - o) / t);
        lo = lo.max(a.min(b));
        hi = hi.min(a.max(b));
    }
    (hi > lo).then_some((lo, hi))
}

/// The deposit of `ground` a working at `p` digs: of the nodes within its reach that hold any, the
/// nearest, as its depth to the top in metres, the node and the node's middle on the map.
fn nearest(land: &NewLand, p: Vec2, ground: &str) -> Option<(f32, usize, Vec2)> {
    let d = land.deposits.kind(ground)?;
    let f = land.fine as f32;
    let reach = (GALLERY_REACH * f).ceil() as i64;
    let (px, pz) = ((p.x * f).floor() as i64, (p.y * f).floor() as i64);
    let mut best: Option<(f32, f32, usize, Vec2)> = None;
    for dz in -reach..=reach {
        for dx in -reach..=reach {
            let (x, z) = (px + dx, pz + dz);
            if x < 0 || z < 0 || x as usize >= land.fw || z as usize >= land.fh {
                continue;
            }
            let node = z as usize * land.fw + x as usize;
            let at = Vec2::new((x as f32 + 0.5) / f, (z as f32 + 0.5) / f);
            let far = at.distance(p);
            if far <= GALLERY_REACH && d.holds(node) && best.is_none_or(|b| far < b.0) {
                best = Some((far, d.top_m(node), node, at));
            }
        }
    }
    best.map(|b| (b.1, b.2, b.3))
}

/// The face of the cut for year k: the ground's section along the line, what it holds, and the
/// pits at work by it. Nothing where the land is not the new land (no deposits are kept).
pub fn face(r: &Replay, g: &Ground, slots: &crate::scatter::Slots, k: usize, cut: &Cut) -> Builder {
    let mut b = Builder::default();
    let Some(land) = r.land.as_deref() else { return b };
    let Some((s0, s1)) = span(r.w as f32, r.h as f32, cut) else { return b };
    let t = Vec2::new(-cut.n.y, cut.n.x);
    let foot = cut.n * (cut.d - BEHIND);
    let at = |s: f32| foot + t * s;
    let toward = Vec3::new(cut.n.x, 0.0, cut.n.y);
    let left = lefts(r, k);
    let deep = crate::newland::rise(DEPTH_M);
    let step = 1.0 / land.fine as f32;
    // the flat foot of the face, under the deepest of what is drawn
    let n = ((s1 - s0) / step).ceil() as usize;
    let height = |s: f32| {
        let p = at(s);
        world::height_at(g, p.x, p.y)
    };
    let tops: Vec<f32> = (0..=n).map(|i| height(s0 + i as f32 * step)).collect();
    let v = |s: f32, y: f32| {
        let p = at(s);
        Vec3::new(p.x, y, p.y)
    };
    for i in 0..n {
        let (sa, sb) = (s0 + i as f32 * step, (s0 + (i + 1) as f32 * step).min(s1));
        let (ha, hb) = (tops[i], tops[i + 1]);
        let mid = at(0.5 * (sa + sb));
        let (fx, fz) = ((mid.x * land.fine as f32).floor(), (mid.y * land.fine as f32).floor());
        if fx < 0.0 || fz < 0.0 || fx as usize >= land.fw || fz as usize >= land.fh {
            continue;
        }
        let node = fz as usize * land.fw + fx as usize;
        let cell = (mid.y.floor() as usize).min(r.h - 1) * r.w + (mid.x.floor() as usize).min(r.w - 1);
        let quad = |b: &mut Builder, ya: f32, yb: f32, za: f32, zb: f32, c: u32| {
            b.quad_toward([v(sa, ya), v(sb, yb), v(sb, zb), v(sa, za)], [hex(c); 4], toward);
        };
        // under the sea, its water down to its bed, and the ground from there
        if ha < 0.0 || hb < 0.0 {
            quad(&mut b, 0.0, 0.0, ha.min(0.0), hb.min(0.0), WATER);
        }
        for (from, to, c) in column(land, node, cell, &left) {
            let r = crate::newland::rise;
            quad(&mut b, ha - r(from), hb - r(from), ha - r(to), hb - r(to), c);
        }
        let rock = ROCK.get(land.rock.get(node).copied().unwrap_or(0) as usize).copied().unwrap_or(ROCK[0]);
        quad(&mut b, ha - deep, hb - deep, ha.min(0.0) - deep - FOOT, hb.min(0.0) - deep - FOOT, darker(rock));
        // a fine line every hundred metres down, for the scale
        for m in [100.0, 200.0, 300.0] {
            let (ya, yb) = (ha - crate::newland::rise(m), hb - crate::newland::rise(m));
            let lift = toward * 0.001;
            b.quad_toward([v(sa, ya + 0.002) + lift, v(sb, yb + 0.002) + lift, v(sb, yb - 0.002) + lift, v(sa, ya - 0.002) + lift], [[0.0, 0.0, 0.0, 1.0]; 4], toward);
        }
    }
    pits(&mut b, r, g, slots, land, k, cut, &left);
    b
}

fn darker(c: u32) -> u32 {
    let ch = |s: u32| ((((c >> s) & 0xff) as f32) * 0.72) as u32;
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// The pits at work by the line: each a headframe and a shaft down to its deposit with a gallery
/// along it, or for a quarry or a clay pit an open cut, drawn on the face where it stands.
#[allow(clippy::too_many_arguments)]
fn pits(b: &mut Builder, r: &Replay, g: &Ground, slots: &crate::scatter::Slots, land: &NewLand, k: usize, cut: &Cut, left: &HashMap<(u32, u8), f32>) {
    let t = Vec2::new(-cut.n.y, cut.n.x);
    let toward = Vec3::new(cut.n.x, 0.0, cut.n.y);
    let lift = toward * 0.004;
    let on_face = |p: Vec2, y: f32| {
        let s = t.dot(p);
        let q = cut.n * (cut.d - BEHIND) + t * s;
        Vec3::new(q.x, y, q.y) + lift
    };
    let rise = crate::newland::rise;
    let sectors = &r.holds.sectors;
    let list = r.workings.get(k);
    for pit in crate::scatter::pits::standing(r, slots, k) {
        let p = Vec2::new(pit.at.x, pit.at.z);
        let off = cut.n.dot(p) - cut.d;
        if off.abs() > PIT_REACH {
            continue;
        }
        let ground_y = world::height_at(g, p.x, p.y).max(0.0);
        // its sector, so the ground it digs: the first working of its kind on its cell
        let sector = list.and_then(|l| l.iter().find(|w| w.cell as usize == pit.cell && w.class == pit.class && w.opened != 0)).map(|w| w.sector as usize);
        let ground = sector.and_then(|s| sectors.get(s)).map(|s| isostate_core::world::ground_of(&s.field).to_string()).unwrap_or_default();
        let open = pit.class == world::QUARRY || pit.class == world::CLAYPIT;
        if open || land.deposits.kind(&ground).is_none() {
            // an open cut, as deep as what has been taken from its square
            let worked = left_kind(if open && pit.class == world::QUARRY { "rock" } else if open { "clay" } else { &ground }).and_then(|kind| left.get(&(pit.cell as u32, kind))).map_or(0.0, |l| 1.0 - l);
            let depth = rise(8.0 + 40.0 * worked);
            let (a, c) = (on_face(p - t * 0.06, ground_y), on_face(p + t * 0.06, ground_y));
            let (bot_a, bot_c) = (on_face(p - t * 0.035, ground_y - depth), on_face(p + t * 0.035, ground_y - depth));
            b.quad_toward([a, c, bot_c, bot_a], [hex(WORKED); 4], toward);
            continue;
        }
        let Some((top, node, at)) = nearest(land, p, &ground) else { continue };
        let d = land.deposits.kind(&ground).expect("held, as nearest found it");
        let seam = band_m(d.grade(node));
        // the shaft, down to the top of its deposit and into it
        let bottom = ground_y - rise(top + 0.5 * seam);
        let half = 0.012;
        b.quad_toward([on_face(p - t * half, ground_y), on_face(p + t * half, ground_y), on_face(p + t * half, bottom), on_face(p - t * half, bottom)], [hex(SHAFT); 4], toward);
        // where the deposit it reaches lies off the line, a gallery from the shaft's foot toward
        // it, and the deposit at its end: behind the face, drawn on it where it lies along the line
        let s = t.dot(p);
        let s_at = t.dot(at);
        if (s_at - s).abs() > 0.5 / land.fine as f32 || at.distance(p) > 0.5 / land.fine as f32 {
            let h = rise(3.0).max(0.006);
            let end = cut.n * cut.d + t * s_at;
            b.quad_toward([on_face(p, bottom + h), on_face(end, bottom + h), on_face(end, bottom - h), on_face(p, bottom - h)], [hex(SHAFT); 4], toward);
            let half_w = 0.25 / land.fine as f32;
            let (lo, hi) = (bottom + 0.5 * rise(seam), bottom - 0.5 * rise(seam));
            let colour = hex(ground_colour(&ground));
            b.quad_toward([on_face(end - t * half_w, lo), on_face(end + t * half_w, lo), on_face(end + t * half_w, hi), on_face(end - t * half_w, hi)], [colour; 4], toward);
        }
        // the gallery along the deposit, as far as the working reaches and the deposit runs
        let deposit_here = |q: Vec2| {
            let (fx, fz) = ((q.x * land.fine as f32).floor(), (q.y * land.fine as f32).floor());
            if fx < 0.0 || fz < 0.0 || fx as usize >= land.fw || fz as usize >= land.fh {
                return None;
            }
            let node = fz as usize * land.fw + fx as usize;
            d.holds(node).then(|| d.top_m(node))
        };
        let step = 0.5 / land.fine as f32;
        for dir in [-1.0f32, 1.0] {
            let mut u = 0.0;
            while u < GALLERY_REACH {
                let (a, c) = (s + dir * u, s + dir * (u + step));
                let qa = cut.n * cut.d + t * a;
                let qc = cut.n * cut.d + t * c;
                let (Some(ta), Some(tc)) = (deposit_here(qa), deposit_here(qc)) else { break };
                let (ga, gc) = (world::height_at(g, qa.x, qa.y), world::height_at(g, qc.x, qc.y));
                let (ya, yc) = (ga - rise(ta + 0.5 * seam), gc - rise(tc + 0.5 * seam));
                let h = rise(3.0).max(0.006);
                b.quad_toward([on_face(qa, ya + h), on_face(qc, yc + h), on_face(qc, yc - h), on_face(qa, ya - h)], [hex(SHAFT); 4], toward);
                u += step;
            }
        }
        // the headframe over the shaft: two legs and a wheel, timber until the 1850s, then iron
        let frame = if r.y0 + k as i32 >= 1850 { IRON_FRAME } else { TIMBER };
        let up = 0.09;
        let top_p = on_face(p, ground_y + up);
        b.beam(on_face(p - t * 0.04, ground_y), top_p, 0.008, hex(frame));
        b.beam(on_face(p + t * 0.04, ground_y), top_p, 0.008, hex(frame));
        b.beam(on_face(p, ground_y), top_p, 0.006, hex(frame));
        let wheel = 0.022;
        for i in 0..8 {
            let (a0, a1) = (i as f32 / 8.0 * std::f32::consts::TAU, (i + 1) as f32 / 8.0 * std::f32::consts::TAU);
            let rim = |a: f32| top_p + Vec3::new(t.x, 0.0, t.y) * (a.cos() * wheel) + Vec3::Y * (a.sin() * wheel);
            b.beam(rim(a0), rim(a1), 0.004, hex(frame));
        }
    }
}

/// The cut's key, at the head of the map's column while the land is cut: the grounds the region
/// holds in their colours, what is worked out, the shafts, and how the face is drawn.
pub fn key(p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, f: &Handle<Font>, r: &Replay, card_w: f32) {
    use crate::ui::{text, INK, MUTED};
    let says = format!(
        "The land is cut along a line through what the camera looks at; turn or move the camera to move it. Each deposit is a band at its depth; its thickness shows its richness, not its metres. The upper part of a band is what the pits have taken. Depths are drawn {:.0} times, as the hills are; the lines are every 100 m. The rock is the one at the surface.",
        crate::newland::RELIEF * crate::newland::relief()
    );
    let tip = crate::tips::Tip::new("Under the ground", crate::tips::TipBody { term: "Under the ground".into(), says: crate::words::plain(says), ..default() });
    p.spawn((Node { width: Val::Px(card_w), margin: UiRect::top(Val::Px(3.0)), ..default() }, Interaction::default(), tip)).with_children(|row| {
        row.spawn(text(f, "Under the ground", 13.5, INK));
    });
    let Some(land) = r.land.as_deref() else {
        p.spawn(text(f, "No deposits known", 12.0, MUTED));
        return;
    };
    let mut held: Vec<(usize, &str, u32)> = land
        .deposits
        .kinds
        .iter()
        .filter(|d| d.nodes.iter().enumerate().any(|(j, _)| d.grade[j] as f64 > d.floor))
        .map(|d| {
            let field = if d.ground == isostate_core::world::IRON { "ore" } else { d.ground.as_str() };
            let label = crate::overlay::KINDS.iter().find(|k| k.field == field).map_or(d.ground.as_str(), |k| k.label);
            (d.nodes.len(), label, ground_colour(&d.ground))
        })
        .collect();
    held.sort_by(|a, b| b.0.cmp(&a.0));
    p.spawn(Node { align_items: AlignItems::Center, row_gap: Val::Px(3.0), flex_wrap: FlexWrap::Wrap, width: Val::Px(card_w), margin: UiRect::bottom(Val::Px(4.0)), ..default() }).with_children(|row| {
        // (a swatch and its words are one piece, so a line that wraps takes them together)
        let swatch = |row: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, c: u32, words: &str| {
            let rgb = |s: u32| ((c >> s) & 0xff) as u8;
            row.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(6.0), margin: UiRect::right(Val::Px(8.0)), ..default() }).with_children(|one| {
                one.spawn((Node { width: Val::Px(14.0), height: Val::Px(10.0), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() }, BackgroundColor(Color::srgb_u8(rgb(16), rgb(8), rgb(0)))));
                one.spawn((text(f, words, 12.0, INK), TextLayout::default().with_no_wrap()));
            });
        };
        for (_, label, c) in held.iter().take(8) {
            swatch(row, *c, label);
        }
        swatch(row, WORKED, "Worked out");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shader_that_is_cut_reads_the_plane_alike() {
        let plain = |src: &str| src.replace("\r\n", "\n");
        let rule = |src: &str| src.split("fn cut_away(").nth(1).expect("the shader has cut_away").split("\n}\n").next().unwrap().to_string();
        let first = plain(include_str!("cut_prepass.wesl"));
        for src in [include_str!("cut_standard.wesl"), include_str!("terrain.wesl"), include_str!("sea.wesl"), include_str!("built.wesl"), include_str!("tree_fade.wesl"), include_str!("tree_fade_prepass.wesl")] {
            let src = plain(src);
            assert!(src.contains(&format!("@binding({CUT_BINDING}) var<uniform> cut_plane: vec4<f32>;")), "the plane's binding");
            assert_eq!(rule(&src), rule(&first));
        }
    }

    #[test]
    fn the_grounds_a_face_shows_together_are_told_apart() {
        // (on the Deposits view sand, limestone, fireclay and graphite share their family's tan)
        let mut seen = std::collections::HashSet::new();
        for (g, _) in OWN {
            assert!(crate::overlay::KINDS.iter().any(|k| k.field == g), "{g} is no kind of ground");
            assert!(seen.insert(ground_colour(g)), "{g} shares its colour in the face");
        }
        for g in ["coal", isostate_core::world::IRON, "clay", "rock", "salt and potash", "uranium"] {
            assert!(seen.insert(ground_colour(g)), "{g} shares its colour in the face");
        }
    }

    #[test]
    fn the_cut_takes_the_camera_side_away() {
        // looking from the south (+z) at the middle of a map
        let cut = Cut::through(Vec3::new(10.0, 0.0, 10.0), 0.0);
        assert!(cut.away(10.0, 12.0) && !cut.away(10.0, 8.0));
        assert_eq!(Cut::default().uniform(), Vec4::ZERO);
        assert_eq!(cut.uniform().w, 1.0);
    }

    #[test]
    fn the_line_crosses_the_map_from_edge_to_edge() {
        let cut = Cut::through(Vec3::new(10.0, 0.0, 5.0), 0.0);
        let (a, b) = span(20.0, 10.0, &cut).unwrap();
        assert!((b - a - 20.0).abs() < 1e-4, "{a} {b}");
        // and a line beside the map crosses none of it
        assert!(span(20.0, 10.0, &Cut::through(Vec3::new(10.0, 0.0, 15.0), 0.0)).is_none());
    }

    #[test]
    fn a_column_shows_its_deposit_at_its_depth_and_what_is_worked() {
        let nodes = 16;
        let mut land = NewLand {
            w: 1,
            h: 1,
            fine: 4,
            fw: 4,
            fh: 4,
            height: vec![50.0; nodes],
            rock: vec![0; nodes],
            lake: vec![0; nodes],
            wet: vec![0; nodes],
            flow: vec![0.0; nodes],
            lines: Vec::new(),
            oxbows: Vec::new(),
            lakes: Vec::new(),
            drowned: 0.0,
            lake_cell: vec![false],
            shore: vec![false],
            estuary: vec![false],
            middles: Default::default(),
            deposits: Default::default(),
            living: None,
            year: None,
        };
        let mut d = isostate_core::prospect::Deposit::none("coal", 0.18);
        d.set(0, 1.0, 100.0, 0.0);
        land.deposits = std::sync::Arc::new(isostate_core::prospect::Deposits { fine: 4, fw: 4, fh: 4, kinds: vec![d] });
        let none = HashMap::new();
        let col = column(&land, 0, 0, &none);
        let coal = col.iter().find(|s| s.2 == ground_colour("coal")).expect("the seam is drawn");
        assert_eq!((coal.0, coal.1), (100.0, 100.0 + band_m(1.0)));
        // half its richness gone: the upper half of the band is worked out
        let half: HashMap<(u32, u8), f32> = [((0, 0), 0.5)].into_iter().collect();
        let col = column(&land, 0, 0, &half);
        let worked = col.iter().find(|s| s.2 == WORKED).expect("what is worked is drawn");
        assert_eq!((worked.0, worked.1), (100.0, 120.0));
        // and a node that holds nothing is rock to the foot
        assert!(column(&land, 1, 0, &none).iter().all(|s| s.2 != ground_colour("coal") && s.2 != WORKED));
        // two deposits 2 m apart are both drawn: the shallower keeps its top and three rows, and
        // the deeper begins under it, where it would otherwise be painted over
        let deposit = |ground: &str, top: f32| {
            let mut d = isostate_core::prospect::Deposit::none(ground, 0.18);
            d.set(0, 1.0, top, 0.0);
            d
        };
        let with = |kinds: Vec<isostate_core::prospect::Deposit>| {
            let mut l = land.clone();
            l.deposits = std::sync::Arc::new(isostate_core::prospect::Deposits { fine: 4, fw: 4, fh: 4, kinds });
            l
        };
        let of = |l: &NewLand, g: &str| column(l, 0, 0, &none).iter().filter(|s| s.2 == ground_colour(g)).map(|s| (s.0, s.1)).collect::<Vec<_>>();
        let near = with(vec![deposit(isostate_core::world::IRON, 110.0), deposit("uranium", 108.0)]);
        assert_eq!(of(&near, "uranium"), [(108.0, 120.0)]);
        assert_eq!(of(&near, isostate_core::world::IRON), [(120.0, 152.0)]);
        // and two far apart are each drawn whole, from its own top
        let far = with(vec![deposit(isostate_core::world::IRON, 200.0), deposit("uranium", 100.0)]);
        assert_eq!(of(&far, "uranium"), [(100.0, 140.0)]);
        assert_eq!(of(&far, isostate_core::world::IRON), [(200.0, 240.0)]);
    }
}
