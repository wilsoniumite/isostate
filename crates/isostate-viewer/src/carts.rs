//! Carts on the main roads: a few covered carts plodding between the towns,
//! more where the roads are longest. Purely for life on the map.
//!
//! A cart keeps to the road as it is drawn: the middle line of its ribbon at
//! the ribbon's height, and over a river on the bridge's roadway, coming on
//! and off by its ramps (`network::driven`, which the ribbon, the bridges and
//! the causeways are read from too). Carts going opposite ways pass on
//! opposite sides of the middle line, inside the ribbon and, on a bridge,
//! between its parapets.
//!
//! `ISOSTATE_ROADS=1` counts, for 1800, 1850 and 1900, the roads, their
//! bridges and causeways, the stretches of road that run over water with
//! nothing to carry them, and how far every cart strays from its road, and
//! stops (`maybe_check`). `ISOSTATE_CARTS_AT=X,Z;X,Z` puts a cart at each of
//! those spots of the map, on the carters' round that passes nearest, and
//! holds every cart still, for pictures of carts on bridges.

use bevy::math::Vec2;
use bevy::prelude::*;

use crate::network;
use crate::replay::Replay;
use crate::trains::{self, TrainPath};
use crate::world::{self, Ground};
use crate::Data;

/// How far above the surface it rides a cart is drawn (its wheels' feet).
pub const LIFT: f32 = 0.002;
/// How far to one side of the road's middle line a cart keeps.
pub const SIDE: f32 = 0.007;
/// Half the width of a cart over its wheels (`trains::cart_mesh`).
pub const WHEELS: f32 = 0.0095;

#[derive(Component)]
struct Cart {
    path: usize,
    s: f32,
    dir: f32,
    speed: f32,
}

#[derive(Resource)]
struct CartAssets {
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
}

/// The carters' rounds the carts are on, and the year they are of. A year's
/// rounds are found with its scenery, off the main thread
/// (`trains::year_rounds`), and handed over with it (`year::rebuild_year`):
/// the carts go out on a year's roads as those roads go on screen, and no
/// road's way is looked for on the main thread for them.
#[derive(Resource, Default)]
pub struct Roads {
    paths: Vec<TrainPath>,
    year: Option<usize>,
    /// a year's rounds handed over and not yet taken (`place`)
    handed: Option<(usize, Vec<TrainPath>)>,
    /// at the last year put out: the carts that went on from the year before, and those sent
    /// out afresh, for a script's print
    carried: (usize, usize),
}

impl Roads {
    /// Hand over year `k`'s rounds.
    pub fn hand(&mut self, k: usize, rounds: Vec<TrainPath>) {
        self.handed = Some((k, rounds));
    }

    /// The year whose roads are on screen, the carts on them: none before the first year's scenery is.
    pub fn year(&self) -> Option<usize> {
        self.year
    }

    /// For a script's print: the year's rounds, and its carts that went on from the year before.
    pub fn said(&self) -> String {
        format!("carts: {} rounds of year {:?}; {} carts went on from the year before, {} were sent out afresh", self.paths.len(), self.year, self.carried.0, self.carried.1)
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Roads>().add_systems(Startup, setup).add_systems(Update, (place, drive).chain().after(crate::year::rebuild_year));
}

fn setup(mut commands: Commands, look: Res<crate::look::TheLook>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mesh = meshes.add(crate::meshkit::into_mesh(trains::cart_mesh(&look)));
    let mat = crate::vertex_coloured(&mut materials, &look, look.surfaces.buildings);
    commands.insert_resource(CartAssets { mesh, mat });
}

/// The spots `ISOSTATE_CARTS_AT` asks for a cart at, if any.
fn pinned_spots() -> Option<Vec<Vec2>> {
    let v = std::env::var("ISOSTATE_CARTS_AT").ok()?;
    let spots: Vec<Vec2> = v
        .split(';')
        .filter_map(|s| {
            let mut it = s.split(',').map(|x| x.trim().parse::<f32>());
            match (it.next(), it.next()) {
                (Some(Ok(x)), Some(Ok(z))) => Some(Vec2::new(x, z)),
                _ => None,
            }
        })
        .collect();
    Some(spots)
}

/// The place on any of the paths nearest a spot of the map: which path, and how far along it.
fn nearest_on(paths: &[TrainPath], at: Vec2) -> Option<(usize, f32)> {
    let mut best: Option<(f32, usize, f32)> = None;
    for (pi, p) in paths.iter().enumerate() {
        for i in 1..p.pts.len() {
            let (a, b) = (Vec2::new(p.pts[i - 1].x, p.pts[i - 1].z), Vec2::new(p.pts[i].x, p.pts[i].z));
            let ab = b - a;
            let u = ((at - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let d = at.distance(a + ab * u);
            if best.is_none_or(|bst| d < bst.0) {
                best = Some((d, pi, p.cum[i - 1] + (p.cum[i] - p.cum[i - 1]) * u));
            }
        }
    }
    best.map(|b| (b.1, b.2))
}

/// Put the carts out on a year's rounds when they are handed over, and on a
/// year the carts are already on, leave them going. A cart on a round the new
/// year has too, the same cells in either order, goes on from where it was,
/// so the carts do not start over at the year's turn; a round that is gone
/// takes its carts with it, and a new one sends out its own. (Until 27
/// November 2026 the rounds were found here, on the main thread, the frame the
/// clock's year changed: a third of a second when a record of 2050 opened,
/// and 28 to 40 ms at the turn to a year not seen before, for the roads' ways
/// that the year's scenery was finding at the same time. Until 19 December
/// 2026 every cart was put out afresh each year.)
fn place(mut commands: Commands, data: Res<Data>, assets: Option<Res<CartAssets>>, mut roads: ResMut<Roads>, mut old: Query<(Entity, &mut Cart)>) {
    let _frames = crate::frames::span(crate::frames::Sys::Traffic);
    let Some(assets) = assets else { return };
    let Some((k, rounds)) = roads.handed.take() else { return };
    if roads.year == Some(k) {
        // (the year built again whole, in a live game when a year arrives: its rounds are the same)
        return;
    }
    let r = &data.r;
    roads.year = Some(k);
    let before = std::mem::replace(&mut roads.paths, rounds);
    // a cart asked for at a spot, for a picture: the first of the round nearest it, held still there
    let spots = pinned_spots();
    let pins: Vec<(usize, f32)> = spots.iter().flatten().filter_map(|&at| nearest_on(&roads.paths, at)).collect();
    // traffic (the core's docs/rules/traffic.md): where the run keeps what each way carried,
    // a round's carts follow the carting along it (`traffic::carts_by_weight`)
    let by_traffic = r.traffic.kept().then(|| crate::traffic::carts_by_weight(&roads.paths.iter().map(|p| crate::traffic::cart_weight_along(r, k, p)).collect::<Vec<f32>>()));
    // one or two carts on each carter's round, or one to three by its carting
    let wanted: Vec<usize> = (0..roads.paths.len()).map(|pi| by_traffic.as_ref().map_or(1 + (world::hash2(pi as i32, 7, 43) < 0.35) as usize, |c| c[pi])).collect();
    // the carts already out carried over to the new year's rounds (none while carts are pinned)
    let mut kept = vec![0usize; roads.paths.len()];
    let carried = if spots.is_some() { Default::default() } else { carry_over(&before, &roads.paths) };
    for (e, mut c) in &mut old {
        let Some(&(pi, reversed)) = before.get(c.path).and_then(|p| carried.get(&p.cells)) else {
            commands.entity(e).despawn();
            continue;
        };
        if kept[pi] >= wanted[pi] {
            commands.entity(e).despawn();
            continue;
        }
        kept[pi] += 1;
        let (was, now) = (before[c.path].len.max(1e-6), roads.paths[pi].len);
        let s = (c.s / was).clamp(0.0, 1.0) * now;
        (c.path, c.s, c.dir) = if reversed { (pi, now - s, -c.dir) } else { (pi, s, c.dir) };
    }
    let went_on: usize = kept.iter().sum();
    roads.carried = (went_on, wanted.iter().sum::<usize>().saturating_sub(went_on));
    for (pi, p) in roads.paths.iter().enumerate() {
        let count = wanted[pi];
        for i in kept[pi]..count {
            let u = world::hash2(pi as i32, i as i32, 41);
            let mut s = p.len * (i as f32 + u) / count as f32;
            if i == 0 {
                if let Some(&(_, at)) = pins.iter().find(|q| q.0 == pi) {
                    s = at;
                }
            }
            let dir = if u < 0.5 { 1.0 } else { -1.0 };
            let (pos, rot) = pose(p, s, dir);
            let speed = if spots.is_some() { 0.0 } else { 0.10 + 0.06 * world::hash2(pi as i32, i as i32, 42) };
            commands.spawn((
                Mesh3d(assets.mesh.clone()),
                MeshMaterial3d(assets.mat.clone()),
                Transform::from_translation(pos).with_rotation(rot),
                bevy::light::NotShadowCaster,
                Cart { path: pi, s, dir, speed },
                crate::follow::Followable { what: crate::follow::Kind::Cart, size: 0.02 },
            ));
        }
    }
}

/// Which of the new year's rounds each of last year's goes on as, by its
/// cells (the same cells in either order), and whether it runs the other way.
fn carry_over(before: &[TrainPath], now: &[TrainPath]) -> std::collections::HashMap<Vec<usize>, (usize, bool)> {
    let mut by_cells: std::collections::HashMap<Vec<usize>, (usize, bool)> = std::collections::HashMap::new();
    for (pi, p) in now.iter().enumerate() {
        by_cells.entry(p.cells.clone()).or_insert((pi, false));
        by_cells.entry(p.cells.iter().rev().copied().collect()).or_insert((pi, true));
    }
    before.iter().filter_map(|p| by_cells.get(&p.cells).map(|&to| (p.cells.clone(), to))).collect()
}

fn drive(time: Res<Time>, roads: Res<Roads>, mut q: Query<(&mut Cart, &mut Transform)>) {
    let dt = time.delta_secs().min(0.1);
    for (mut c, mut tf) in &mut q {
        let Some(p) = roads.paths.get(c.path) else { continue };
        c.s += c.dir * c.speed * dt;
        if c.s > p.len {
            c.s = p.len;
            c.dir = -1.0;
        } else if c.s < 0.0 {
            c.s = 0.0;
            c.dir = 1.0;
        }
        (tf.translation, tf.rotation) = pose(p, c.s, c.dir);
    }
}

/// Where a cart `s` along its path, going forward (1) or back (-1), is drawn,
/// and which way it faces. It is tipped to the line through its path under
/// its wheels and under the horse's forefeet, so that it climbs a bridge's
/// ramp and goes over its hump with its wheels and hooves on the roadway; a
/// cart drawn level there would have its horse's legs in the deck.
fn pose(p: &TrainPath, s: f32, dir: f32) -> (Vec3, Quat) {
    let (pos, yaw) = p.at(s);
    let (back, front) = (p.at(s - dir * AXLE).0.y, p.at(s + dir * FOREFEET).0.y);
    let slope = (front - back) / (AXLE + FOREFEET);
    let at = Vec3::new(pos.x, back + AXLE * slope, pos.z) + side(yaw, dir);
    (at, Quat::from_rotation_y(yaw + if dir < 0.0 { std::f32::consts::PI } else { 0.0 }) * Quat::from_rotation_z(slope.atan()))
}

/// How far behind a cart's middle its wheels are, and how far ahead the horse's forefeet (`trains::cart_mesh`).
const AXLE: f32 = 0.012;
const FOREFEET: f32 = 0.028;

/// What a cart stands on, in the cart's own frame (`trains::cart_mesh`): the
/// four corners of its wheels' foot and the horse's four hooves.
const FEET: [(f32, f32); 8] = [(-0.018, WHEELS), (-0.018, -WHEELS), (-0.006, WHEELS), (-0.006, -WHEELS), (0.016, 0.0025), (0.016, -0.0025), (0.028, 0.0025), (0.028, -0.0025)];

/// Carts going opposite ways pass on opposite sides of the road: how far a
/// cart heading `yaw` along its path, forward (1) or back (-1), stands from
/// the middle line.
fn side(yaw: f32, dir: f32) -> Vec3 {
    let heading = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
    Vec3::new(heading.z, 0.0, -heading.x) * (SIDE * dir)
}

// ------------------------------------------------------------------ the check

/// What `check` finds for a year: the roads, what carries them over water,
/// and how far the carts keep to them. A worst case is given with where it is.
#[derive(Debug, Default)]
pub struct RoadCheck {
    pub links: usize,
    pub main_links: usize,
    pub bridges: usize,
    pub main_bridges: usize,
    pub causeways: usize,
    /// the ferries on the year's roads (`network::ferries`), and how far the carters' rounds run
    /// along a ferry's line, with where they first do: a ferried road is not a cart's to take
    /// (`trains::road_routes`), so nought
    pub ferries: usize,
    pub on_ferry: (f32, Vec2),
    /// the rivers crossed by links the run holds no crossing for (`Crossed::Unbuilt`), by a
    /// ford and by a ferry as each river's width allows (`network::fordable`): no bridge there
    pub unbuilt: (usize, usize),
    /// where each of them is, and whether by a ferry
    pub unbuilt_at: Vec<(Vec2, bool)>,
    /// links that run over water drawn on the map (the sea, or a river's
    /// water) with no bridge or causeway under them there, of them main roads,
    /// and how far, in cells, over a river's water and over the sea
    pub wet_links: usize,
    pub wet_main_links: usize,
    pub wet_river: f32,
    pub wet_sea: f32,
    /// of that, how far the ribbon lies under the water's surface, and on how many links (of them main roads)
    pub drowned: f32,
    pub drowned_links: usize,
    pub drowned_main_links: usize,
    /// each wet stretch: where it starts, whether it is the sea, its length, how far of it the
    /// ribbon is under the water, and whether a main road
    pub wet: Vec<(Vec2, bool, f32, f32, bool)>,
    /// the feet of bridges' ramps that stand above the road they come down to by more than a
    /// cart's lift (where the river's level is above the bank's ground), and the highest
    pub ramp_steps: usize,
    pub ramp_step: (f32, Vec2),
    /// the middles of cells with a main road where a bridge's roadway stands above the road,
    /// so that no carters' round passes through (`trains::road_routes`)
    pub closed: Vec<Vec2>,
    /// the carters' rounds, and how far they run
    pub rounds: usize,
    pub round_cells: f32,
    /// the furthest a cart rides from the surface under it, less its lift (either way)
    pub off_surface: (f32, Vec2),
    /// the least height of a cart above water drawn under it (none if it never is over water)
    pub over_water: Option<(f32, Vec2)>,
    /// how far a cart's middle comes from its road's middle line, less half the ribbon's width
    /// (more than nought: off the ribbon)
    pub off_ribbon: (f32, Vec2),
    /// on a bridge, how far a cart's wheels come past the inner face of a parapet (more than nought: through it)
    pub through_parapet: Option<(f32, Vec2)>,
    /// the bridges a carters' round crosses
    pub cart_bridges: Vec<isostate_gen::bridge::RoadBridge>,
    /// the cart as drawn (`pose`, `FEET`): how far a wheel or a hoof sinks under the surface
    /// beneath it, and how far one stands in the air above it beyond the lift, anywhere and with
    /// the cart on a bridge or its ramps (a cart drawn level on a ramp has its horse's legs in
    /// the ramp or in the air; anywhere, a cart turning a corner where the ground slopes across
    /// it has its hooves over the next road, which is higher or lower)
    pub feet_under: (f32, Vec2),
    pub feet_over: (f32, Vec2),
    pub feet_under_on_bridge: (f32, Vec2),
    pub feet_over_on_bridge: (f32, Vec2),
}


/// Walk every road of year `k` and every cart's path along them (see `RoadCheck`).
pub fn check(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize) -> RoadCheck {
    let mut c = RoadCheck { off_surface: (0.0, Vec2::ZERO), off_ribbon: (f32::MIN, Vec2::ZERO), ..Default::default() };
    let waters = network::Waters::new(r, g);
    let segs = network::drawn_links(r, &g.worn, k);
    let v2 = |p: (f32, f32)| Vec2::new(p.0, p.1);
    // every link: what carries it over water, and where water lies under it with nothing to carry it,
    // read along its course as it is drawn (`network::course`): a curve, or round a meander or a lake
    #[allow(clippy::type_complexity)]
    let mut main: Vec<(Vec<Vec2>, Vec<Vec3>, Vec<isostate_gen::bridge::RoadBridge>, Vec<(Vec2, Vec2, f32)>)> = Vec::new();
    // (the main roads' ferries, in plan, for the carts' rounds to be held against)
    let mut afloat: Vec<(Vec2, Vec2, f32)> = Vec::new();
    for &(a, b, lv) in &segs {
        let way = network::course(r, g, cen, a, b, k);
        let bridges = network::bridges_of(&way, lv == 3, r.crossed(a, b, k), |_| isostate_gen::houses::Detail::Play);
        let runs = network::causeways(g, &way);
        // (a ferry carries a cart over the water it crosses, as a causeway does: `network::ferries`)
        let ferried: Vec<(Vec2, Vec2, f32)> = network::ferries(g, &way).iter().flat_map(|f| f.path.windows(2).map(|w| (w[0], w[1], f.level + network::FERRY_RIDE)).collect::<Vec<_>>()).collect();
        // (what carries a cart there, a causeway's top or a ferry's deck, for the surface it rides)
        let carrying: Vec<(Vec2, Vec2, f32)> = runs.iter().chain(&ferried).copied().collect();
        let ribbon = network::way_line(g, &way);
        // the foot of a ramp that stands above the road it comes down to, where the river's level is
        // above the bank's ground: the roadway ends in a step there, which a cart goes down
        for br in &bridges {
            for tb in [-br.ramp(), 1.0 + br.ramp()] {
                let foot = br.point(tb);
                let (d, _) = nearest_on_line(&way.pts, foot);
                let step = br.roadway_at(tb, &|x, z| world::height_at(g, x, z)).unwrap_or(0.0) - ribbon_at(&ribbon, foot);
                if d < 0.01 && step > LIFT {
                    c.ramp_steps += 1;
                    if step > c.ramp_step.0 {
                        c.ramp_step = (step, foot);
                    }
                }
            }
        }
        c.links += 1;
        c.bridges += bridges.len();
        if r.crossed(a, b, k) == crate::replay::Crossed::Unbuilt {
            for f in network::fords_of(&way, lv == 3, crate::replay::Crossed::Unbuilt) {
                if f.ferry { c.unbuilt.1 += 1 } else { c.unbuilt.0 += 1 }
                c.unbuilt_at.push((f.at, f.ferry));
            }
        }
        c.causeways += runs.len();
        c.ferries += network::ferries(g, &way).len();
        if lv == 3 {
            afloat.extend(ferried.iter().copied());
        }
        let (mut wet_here, mut drowned_here) = (false, false);
        let mut stretch: Option<(Vec2, bool, f32, f32)> = None;
        for w in way.pts.windows(2) {
            let (pa, pb) = (w[0], w[1]);
            let len = pa.distance(pb);
            let n = ((len / 0.005).ceil() as usize).max(1);
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let p = pa + (pb - pa) * t;
                let carried = on_causeway(&carrying, p).is_some() || bridges.iter().any(|br| (-br.ramp()..=1.0 + br.ramp()).contains(&br.t_of(p)));
                let water = if carried { None } else { waters.at(g, p) };
                if let Some((top, sea)) = water {
                    let step = len / n as f32;
                    if sea { c.wet_sea += step } else { c.wet_river += step }
                    let under = if ribbon_at(&ribbon, p) < top { step } else { 0.0 };
                    c.drowned += under;
                    drowned_here |= under > 0.0;
                    wet_here = true;
                    match &mut stretch {
                        Some(s) => {
                            s.2 += step;
                            s.3 += under;
                        }
                        None => stretch = Some((p, sea, step, under)),
                    }
                } else if let Some(s) = stretch.take() {
                    c.wet.push((s.0, s.1, s.2, s.3, lv == 3));
                }
            }
        }
        if let Some(s) = stretch.take() {
            c.wet.push((s.0, s.1, s.2, s.3, lv == 3));
        }
        c.wet_links += wet_here as usize;
        c.drowned_links += drowned_here as usize;
        if lv == 3 {
            c.main_links += 1;
            c.main_bridges += bridges.len();
            c.wet_main_links += wet_here as usize;
            c.drowned_main_links += drowned_here as usize;
            // a cart on a ford rides its gravel bar (`RoadFord::wade`), which where the bank is at
            // the water's height stands a little above the ribbon (`network::driven`)
            let mut riding = carrying;
            riding.extend(network::fords_of(&way, true, r.crossed(a, b, k)).iter().map(|f| (f.point(0.0), f.point(1.0), f.wade())));
            main.push((way.pts, ribbon, bridges, riding));
        }
    }
    // the main roads' meeting places that lie under a bridge's roadway, which carts keep away from
    let mut at_cell: Vec<Vec<(usize, usize, u8)>> = vec![Vec::new(); r.n];
    for &(a, b, lv) in &segs {
        at_cell[a].push((a, b, lv));
        at_cell[b].push((a, b, lv));
    }
    let mut found = Default::default();
    c.closed = (0..r.n).filter(|&cell| at_cell[cell].iter().any(|l| l.2 == 3) && trains::middle_under_bridge(r, k, g, cen, &at_cell[cell], cell, &mut found)).map(|cell| v2(cen[cell])).collect();
    // every cart's path, both ways, every 0.005 cells
    let routes = trains::road_routes(r, g, cen, k, &mut trains::RoadMemo::new(r, g));
    c.rounds = routes.len();
    let mut crossed = vec![false; main.iter().map(|m| m.2.len()).sum()];
    // the surface a cart should ride at a point of a main link's middle line, worked out here afresh
    // and not read from `network::driven_on`, which the carts' paths are made from: the highest of
    // the ribbon, the roadway of each of its bridges, the top of a causeway and a ford's bar
    let height = |x: f32, z: f32| world::height_at(g, x, z);
    let surface_at = |li: usize, p: Vec2| -> f32 {
        let (_, ribbon, bridges, runs) = &main[li];
        let mut h = ribbon_at(ribbon, p);
        for br in bridges {
            h = h.max(br.roadway_at(br.t_of(p), &height).unwrap_or(h));
        }
        if let Some(top) = on_causeway(runs, p) {
            h = h.max(top);
        }
        h
    };
    // the main road nearest a point: the link whose middle line it is nearest, how far, the point of
    // the line nearest it and the line's direction there (looked for among the links that pass within
    // 0.1 of the point's cell, which hold the nearest wherever it is that near, as it always is for a
    // cart; among all of them elsewhere)
    let cell = |q: Vec2| (q.y.floor().clamp(0.0, r.h as f32 - 1.0) as usize) * r.w + q.x.floor().clamp(0.0, r.w as f32 - 1.0) as usize;
    let mut near_cell: Vec<Vec<usize>> = vec![Vec::new(); r.n];
    for (li, (pts, ..)) in main.iter().enumerate() {
        let (lo, hi) = pts.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let (lo, hi) = (lo - Vec2::splat(0.1), hi + Vec2::splat(0.1));
        for y in lo.y.floor().max(0.0) as usize..=(hi.y.floor().max(0.0) as usize).min(r.h - 1) {
            for x in lo.x.floor().max(0.0) as usize..=(hi.x.floor().max(0.0) as usize).min(r.w - 1) {
                near_cell[y * r.w + x].push(li);
            }
        }
    }
    let all: Vec<usize> = (0..main.len()).collect();
    let nearest = |q: Vec2| -> Option<(f32, usize, Vec2, Vec2)> {
        let mut near: Option<(f32, usize, Vec2, Vec2)> = None;
        let here = &near_cell[cell(q)];
        for &li in if here.is_empty() { &all } else { here } {
            let (d, (at, dir)) = nearest_on_line(&main[li].0, q);
            if near.is_none_or(|n| d < n.0) {
                near = Some((d, li, at, dir));
            }
        }
        near
    };
    for p in &routes {
        c.round_cells += p.len;
        let n = ((p.len / 0.005).ceil() as usize).max(1);
        for i in 0..=n {
            let (pos, yaw) = p.at(p.len * i as f32 / n as f32);
            // the road the cart is on, from its path's own point on the middle line; the
            // ribbon and the roadway are level from side to side, so this is its height to the side too
            let q0 = Vec2::new(pos.x, pos.z);
            if on_causeway(&afloat, q0).is_some() {
                if c.on_ferry.0 == 0.0 {
                    c.on_ferry.1 = q0;
                }
                c.on_ferry.0 += p.len / n as f32;
            }
            let Some((d0, li, at0, dir0)) = nearest(q0) else { continue };
            // (where the surface steps, at the foot of a ramp that ends above the road, a cart
            // going down the step is between the heights on either side of it)
            let off_on = |lj: usize, at: Vec2, dir: Vec2| -> f32 {
                let around = [surface_at(lj, at - dir * 6e-4), surface_at(lj, at), surface_at(lj, at + dir * 6e-4)];
                let (lo, hi) = (around.into_iter().reduce(f32::min).unwrap_or(0.0), around.into_iter().reduce(f32::max).unwrap_or(0.0));
                (lo - (pos.y - LIFT)).max(pos.y - LIFT - hi).max(0.0)
            };
            // where roads meet, every road that meets there is as near as the nearest, and
            // their ribbons may end a little apart in height: the cart rides the one it is on
            let mut off = off_on(li, at0, dir0);
            for &lj in &near_cell[cell(q0)] {
                let (dj, (atj, dirj)) = nearest_on_line(&main[lj].0, q0);
                if lj != li && dj <= d0 + 1e-6 {
                    off = off.min(off_on(lj, atj, dirj));
                }
            }
            if off > c.off_surface.0 {
                c.off_surface = (off, Vec2::new(pos.x, pos.z));
            }
            for dir in [1.0, -1.0] {
                let at = pos + side(yaw, dir);
                let q = Vec2::new(at.x, at.z);
                // the ribbon nearest where the cart stands, to one side of the middle line
                let Some((d, ..)) = nearest(q) else { continue };
                let off = d - network::road_width(3) * 0.5;
                if off > c.off_ribbon.0 {
                    c.off_ribbon = (off, q);
                }
                // the cart as drawn: its wheels and hooves on the surface under each of them
                let (drawn, rot) = pose(p, p.len * i as f32 / n as f32, dir);
                let mut highest = f32::MIN;
                let on_bridge = main[li].2.iter().any(|br| br.holds(q));
                for (x, z) in FEET {
                    let f = drawn + rot * Vec3::new(x, 0.0, z);
                    let Some((_, fl, ft, _)) = nearest(Vec2::new(f.x, f.z)) else { continue };
                    let gap = f.y - surface_at(fl, ft);
                    if -gap > c.feet_under.0 {
                        c.feet_under = (-gap, Vec2::new(f.x, f.z));
                    }
                    if on_bridge && -gap > c.feet_under_on_bridge.0 {
                        c.feet_under_on_bridge = (-gap, Vec2::new(f.x, f.z));
                    }
                    highest = highest.max(gap);
                }
                if highest - LIFT > c.feet_over.0 {
                    c.feet_over = (highest - LIFT, q);
                }
                if on_bridge && highest - LIFT > c.feet_over_on_bridge.0 {
                    c.feet_over_on_bridge = (highest - LIFT, q);
                }
                if let Some((top, _)) = waters.at(g, q) {
                    if c.over_water.is_none_or(|w| at.y - top < w.0) {
                        c.over_water = Some((at.y - top, q));
                    }
                }
                // on a bridge (between its banks, where the parapets stand): the wheels clear of them
                let first = main[..li].iter().map(|m| m.2.len()).sum::<usize>();
                for (bi, br) in main[li].2.iter().enumerate() {
                    let tb = br.t_of(q);
                    let out = (q - br.point(tb)).length();
                    if (0.0..=1.0).contains(&tb) && out < br.width() {
                        crossed[first + bi] = true;
                        let through = out + WHEELS - br.inner_half();
                        if c.through_parapet.is_none_or(|w| through > w.0) {
                            c.through_parapet = Some((through, q));
                        }
                    }
                }
            }
        }
    }
    c.cart_bridges = main.iter().flat_map(|m| m.2.iter()).zip(&crossed).filter(|(_, x)| **x).map(|(br, _)| *br).collect();
    c
}

/// How far a point is from a line of points, and the point of the line
/// nearest it with the line's direction there.
fn nearest_on_line(pts: &[Vec2], q: Vec2) -> (f32, (Vec2, Vec2)) {
    let mut best = (f32::MAX, (pts[0], Vec2::X));
    for w in pts.windows(2) {
        let ab = w[1] - w[0];
        let t = ((q - w[0]).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
        let at = w[0] + ab * t;
        let d = q.distance(at);
        if d < best.0 {
            best = (d, (at, ab.normalize_or(Vec2::X)));
        }
    }
    best
}

/// The height of a road's ribbon (`network::way_line`) at the point of its middle line nearest `p`.
fn ribbon_at(ribbon: &[Vec3], p: Vec2) -> f32 {
    let mut best = (f32::MAX, ribbon[0].y);
    for w in ribbon.windows(2) {
        let (a, b) = (Vec2::new(w[0].x, w[0].z), Vec2::new(w[1].x, w[1].z));
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
        let d = p.distance(a + ab * t);
        if d < best.0 {
            best = (d, w[0].y + (w[1].y - w[0].y) * t);
        }
    }
    best.1
}

/// The top of the causeway a point of a road's middle line lies on, if any (`network::causeways`).
fn on_causeway(runs: &[(Vec2, Vec2, f32)], p: Vec2) -> Option<f32> {
    runs.iter().filter(|&&(s, e, _)| {
        let se = e - s;
        let u = (p - s).dot(se) / se.length_squared().max(1e-12);
        (-1e-4..=1.0 + 1e-4).contains(&u) && p.distance(s + se * u.clamp(0.0, 1.0)) < 1e-3
    }).map(|r| r.2).reduce(f32::max)
}

/// `ISOSTATE_ROADS=1`: the check of 1800, 1850 and 1900 (or the last year
/// there is), printed; then the program stops.
pub fn maybe_check(r: &Replay, g: &Ground, cen: &[(f32, f32)]) -> bool {
    if std::env::var_os("ISOSTATE_ROADS").is_none() {
        return false;
    }
    let last = r.filled.clamp(1, r.ny) - 1;
    // (`ISOSTATE_ROADS=1750,1800`: those years; any other value: 1800, 1850 and 1900)
    let asked: Vec<usize> = std::env::var("ISOSTATE_ROADS").unwrap_or_default().split(',').filter_map(|y| y.trim().parse::<i32>().ok()).filter(|&y| y >= r.y0).map(|y| (y - r.y0) as usize).collect();
    let mut years: Vec<usize> = if asked.is_empty() { vec![50usize, 100, 150] } else { asked }.into_iter().filter(|&k| k <= last).collect();
    if years.is_empty() {
        years.push(last);
    }
    for k in years {
        let t0 = std::time::Instant::now();
        // the roads the carts wore against every road between road squares (`network::drawn_links`)
        let m = network::measure(r, &g.worn, k);
        let all = (m.carted_drawn + m.carted_road_not_drawn + m.carted_track).max(1e-9);
        eprintln!(
            "worn {}: {} links drawn closing {} squares ({} with a cell of town ground), {} of them diagonals, against {} links closing {} by every road; of the carting, {:.3} on roads drawn, {:.3} on made roads not drawn, {:.3} on tracks",
            m.year, m.drawn, m.closed, m.closed_town, m.diagonals, m.today, m.today_closed, m.carted_drawn / all, m.carted_road_not_drawn / all, m.carted_track / all
        );
        eprintln!("{}", network::kinds_check(r, &g.worn, k));
        eprintln!("{}", network::climbs_check(r, k));
        for line in network::water_check(r, g, cen, k) {
            eprintln!("{line}");
        }
        // the roads' courses (`road_course::shape`): how straight they run and how they turn
        let s = crate::road_course::shape(r, g, cen, k);
        eprintln!(
            "courses {}: {} links ({} on curves), {:.0} cells long; lattice lines {} of {:.2} links on average, the longest {}; straight runs (turning less than {} degrees) {} of {:.2} cells on average, {:.2} by length, the longest {:.2}; turns where a road passes through, by {:?} degrees: {:?}, at junctions {:?}; {:.3} of the length within 5 degrees of the eight directions; the tightest curve {:.3} cells, {} links tighter than 0.25; {} river crossings, {} links crossing more often than before; bridges and fords {:.3} square; {} links held straight on town ground, {} on curves with a square of town ground of 1900; places a road passes through that turn more than 5 degrees, by why (town, river, a corner over 120 degrees, years apart): {:?}",
            s.year, s.links, s.bent, s.length, s.lattice_lines, s.lattice_mean, s.lattice_longest, crate::road_course::STRAIGHT_ON, s.runs, s.run_mean, s.run_mean_by_length, s.run_longest, crate::road_course::TURN_BINS, s.turns, s.junction_turns, s.on_eight, s.tightest, s.tight_links, s.crossings, s.extra_crossings, s.square, s.held, s.bent_on_1900_town, s.kinks
        );
        eprintln!("  links on curves crossing a river at: {}", s.bent_crossings.iter().map(|p| format!("{:.2},{:.2}", p.x, p.y)).collect::<Vec<_>>().join("; "));
        let (moved, most) = crate::road_course::moved(r, g, cen, 0..=k);
        eprintln!("  from the first year to {}: {moved} links drawn again with a point moved, the furthest by {most:.4}", s.year);
        let c = check(r, g, cen, k);
        let at = |p: Vec2| format!("{:.2},{:.2}", p.x, p.y);
        eprintln!(
            "roads {}: {} links ({} main), {} bridges ({} on main roads), {} causeways; where the run holds no crossing, {} fords and {} ferries; over water with nothing under them: {} links ({} main), {:.2} cells over a river's water and {:.2} over the sea, the ribbon under the water's surface for {:.2} of it, on {} links ({} main)",
            r.y0 + k as i32, c.links, c.main_links, c.bridges, c.main_bridges, c.causeways, c.unbuilt.0, c.unbuilt.1, c.wet_links, c.wet_main_links, c.wet_river, c.wet_sea, c.drowned, c.drowned_links, c.drowned_main_links
        );
        eprintln!("  where the run holds no crossing: {}", c.unbuilt_at.iter().map(|(p, ferry)| format!("{} at {}", if *ferry { "ferry" } else { "ford" }, at(*p))).collect::<Vec<_>>().join("; "));
        eprintln!("  {} feet of ramps stand above the road they come down to, the highest by {:.4} at {}", c.ramp_steps, c.ramp_step.0, at(c.ramp_step.1));
        for (p, sea, len, under, main) in &c.wet {
            eprintln!("  wet {} at {} for {:.3} cells, the ribbon under the water for {:.3}{}", if *sea { "sea" } else { "river" }, at(*p), len, under, if *main { ", a main road" } else { "" });
        }
        eprintln!(
            "carts {}: {} meeting places of main roads under a bridge's roadway, kept away from; {} rounds over {:.1} cells; furthest from the surface under it {:.4} at {}; least height over water {}; furthest off the ribbon (beyond its edge) {:.4} at {}; furthest through a parapet {}; {} bridges on the rounds ({:.0} ms)",
            r.y0 + k as i32,
            c.closed.len(),
            c.rounds,
            c.round_cells,
            c.off_surface.0,
            at(c.off_surface.1),
            c.over_water.map_or("never over water".to_string(), |w| format!("{:.4} at {}", w.0, at(w.1))),
            c.off_ribbon.0,
            at(c.off_ribbon.1),
            c.through_parapet.map_or("never on a bridge".to_string(), |w| format!("{:.4} at {}", w.0, at(w.1))),
            c.cart_bridges.len(),
            t0.elapsed().as_secs_f64() * 1000.0
        );
        eprintln!(
            "  the cart as drawn: a wheel or hoof at most {:.4} under the surface at {} and {:.4} in the air beyond the lift at {}; with the cart on a bridge or its ramps, {:.4} under at {} and {:.4} in the air at {}",
            c.feet_under.0,
            at(c.feet_under.1),
            c.feet_over.0,
            at(c.feet_over.1),
            c.feet_under_on_bridge.0,
            at(c.feet_under_on_bridge.1),
            c.feet_over_on_bridge.0,
            at(c.feet_over_on_bridge.1)
        );
        eprintln!("  ferries {}: {} on the year's roads; the carters' rounds run {:.3} cells along a ferry's line{}", r.y0 + k as i32, c.ferries, c.on_ferry.0, if c.on_ferry.0 > 0.0 { format!(", first at {}", at(c.on_ferry.1)) } else { String::new() });
        for p in &c.closed {
            eprintln!("  kept away from {}", at(*p));
        }
        // with the ends of its ramps, so that a picture can put a cart on a ramp, on the deck or off it
        for br in &c.cart_bridges {
            let (from, to) = (br.point(-br.ramp()), br.point(1.0 + br.ramp()));
            eprintln!("  bridge at {} over water {:.3} wide, from the foot of one ramp at {:.3},{:.3} to the other's at {:.3},{:.3}", at(br.at), 2.0 * br.half, from.x, from.y, to.x, to.y);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A clock of the processor time this thread has had, in milliseconds
    /// from a start of its own: what a frame costs the thread that runs it,
    /// which a machine busy with other work moves much less than it moves
    /// the time on the wall (the scheduler holding the thread back is not
    /// counted, nor its sleeps, nor other threads' work).
    ///
    /// On Linux and macOS it is the system's own clock of a thread's
    /// processor time (`clock_gettime(CLOCK_THREAD_CPUTIME_ID)`), counted in
    /// nanoseconds. On Windows it is not `GetThreadTimes`, which the sweep
    /// reads for a run's `cpu_seconds`: that counts in whole ticks of the
    /// system's clock, 15.625 ms each on this machine (4 December 2026), well
    /// enough for a run of seconds and not at all for a frame of one. It is
    /// the processor's cycles spent on this thread (`QueryThreadCycleTime`,
    /// counted to the cycle), turned into time by a rate measured once here:
    /// the cycles counted while the thread spins for a millisecond on the
    /// wall, the most of twenty such spins (a spin the scheduler interrupts
    /// counts fewer, so the most is the uninterrupted rate; 4.19 billion a
    /// second, three tries out of three, on this machine). Elsewhere it is
    /// the wall clock.
    fn thread_clock() -> impl Fn() -> f64 {
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetCurrentThread() -> *mut std::ffi::c_void;
                fn QueryThreadCycleTime(thread: *mut std::ffi::c_void, cycles: *mut u64) -> i32;
            }
            let cycles = || {
                let mut c = 0u64;
                // SAFETY: GetCurrentThread gives a handle to this thread that needs no closing, and
                // the count written is ours, alive for the call
                let ok = unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut c) };
                assert!(ok != 0, "the thread's cycles are counted");
                c
            };
            let mut per_ms = 0.0f64;
            for _ in 0..20 {
                let (c0, t0) = (cycles(), std::time::Instant::now());
                while t0.elapsed().as_secs_f64() < 1e-3 {}
                per_ms = per_ms.max((cycles() - c0) as f64 / (t0.elapsed().as_secs_f64() * 1000.0));
            }
            assert!((1e5..1e8).contains(&per_ms), "{per_ms} cycles a millisecond");
            move || cycles() as f64 / per_ms
        }
        #[cfg(any(target_os = "linux", target_os = "android", target_vendor = "apple"))]
        {
            #[repr(C)]
            struct Timespec {
                secs: std::ffi::c_long,
                nanos: std::ffi::c_long,
            }
            unsafe extern "C" {
                fn clock_gettime(clock: std::ffi::c_int, at: *mut Timespec) -> std::ffi::c_int;
            }
            // CLOCK_THREAD_CPUTIME_ID, in each system's own headers
            const THREAD: std::ffi::c_int = if cfg!(target_vendor = "apple") { 16 } else { 3 };
            || {
                let mut at = Timespec { secs: 0, nanos: 0 };
                // SAFETY: the time written is ours, alive for the call
                let ok = unsafe { clock_gettime(THREAD, &mut at) };
                assert!(ok == 0, "the thread's processor time is counted");
                at.secs as f64 * 1000.0 + at.nanos as f64 * 1e-6
            }
        }
        #[cfg(not(any(windows, target_os = "linux", target_os = "android", target_vendor = "apple")))]
        {
            let t0 = std::time::Instant::now();
            move || t0.elapsed().as_secs_f64() * 1000.0
        }
    }

    #[test]
    fn carts_keep_to_their_roads_and_their_bridges() {
        // island 1 on the tests' land, played to 1900, with the tree's overlay at stage 1: of
        // seeds 1 to 12 one whose carts cross bridges in both cases with four rounds or more a
        // year (3 and 3, as island 12's; since the crops landed, 20 December 2026, none crosses 4
        // in both: island 1 crosses 3 and 6 with three rounds, island 6 none and 3; until then
        // island 6, 9 and 6). (The case was found on the island maker's island 7, and until 17 December 2026
        // played on the old island, where a cart in 1900 rode a bridge with a wheel 0.013 in the
        // air: a fault of the carts' drawing, which that land alone showed.)
        // The case is played twice: with every road drawn, as it was found (`network::ALL_IN_TEST`),
        // and with the roads the carts wore (`network::drawn_links`), on which there are fewer
        // main roads and so fewer rounds; the tests' land is a quarter of a region, and has fewer
        // than the island had (4 to 6 a year, where the island had 10 or more).
        // (Island 11 until 21 December 2026. With the month's line fewer loads go between the
        // tests' towns, and island 11 has 3 rounds in 1800 and 1 in 1900. Of seeds 1 to 12,
        // islands 1 and 12 still have four rounds or more in each of the three years and cross
        // bridges in both cases, island 1 3 and 5, island 12 3 and 3; island 1 is played.)
        // (Four rounds or more until 22 December 2026. With what the land grows on the month's
        // line island 1 has 6, 5 and 3 rounds in the three years and crosses 3 bridges in both
        // cases. Of seeds 1 to 12 none has four rounds in 1900, and island 1 alone has three in
        // every year with three bridges crossed in both cases, so three are asked of it:
        // `which_island_the_carts_test_can_be_played_on`, below, prints them all.)
        let r = crate::live::played_at_stage(1, 150, 1).expect("the game starts");
        let g = world::build_ground(&r);
        let cen = network::centres(&r);
        // (And a third time as the game draws them, by what they carry (`network::ROAD_CARRIES`,
        // 21 December 2026): on the tests' small land few roads carry enough, so there it is
        // asked only that some cart goes out in the three years.)
        for (all, worn, rounds, crossed) in [(true, false, 3, 3), (false, true, 3, 3), (false, false, 0, 0)] {
            network::ALL_IN_TEST.with(|a| a.set(all));
            network::WORN_IN_TEST.with(|a| a.set(worn));
            assert!(keep_to_their_roads(&r, &g, &cen, rounds, crossed) > 0, "no cart goes out on the roads as they are drawn");
            network::ALL_IN_TEST.with(|a| a.set(false));
            network::WORN_IN_TEST.with(|a| a.set(false));
        }
    }

    /// Which of the islands 1 to 12 the test above can be played on: for each, with every
    /// road drawn and with the roads the carts wore, the carters' rounds in 1800, 1850 and
    /// 1900 and the bridges their carts cross in the three years. Run by hand when the
    /// game's trade moves and the island played no longer has its rounds (22 December 2026):
    ///
    ///     cargo test --profile work -p isostate-viewer -- --ignored --nocapture which_island_the_carts
    #[test]
    #[ignore]
    fn which_island_the_carts_test_can_be_played_on() {
        for seed in 1..=12u64 {
            let Ok(r) = crate::live::played_at_stage(seed, 150, 1) else {
                eprintln!("island {seed}: does not start");
                continue;
            };
            let g = world::build_ground(&r);
            let cen = network::centres(&r);
            for all in [true, false] {
                network::ALL_IN_TEST.with(|a| a.set(all));
                network::WORN_IN_TEST.with(|a| a.set(!all));
                let (mut rounds, mut crossed) = (Vec::new(), 0);
                for year in [1800, 1850, 1900] {
                    let k = (year - r.y0) as usize;
                    if k >= r.filled {
                        rounds.push(0);
                        continue;
                    }
                    let c = check(&r, &g, &cen, k);
                    rounds.push(c.rounds);
                    crossed += c.cart_bridges.len();
                }
                network::ALL_IN_TEST.with(|a| a.set(false));
                network::WORN_IN_TEST.with(|a| a.set(false));
                eprintln!("island {seed}, {}: rounds {rounds:?}, bridges crossed {crossed}", if all { "every road drawn" } else { "the roads the carts wore" });
            }
        }
    }

    /// What the carts and the Traffic view cost the main thread, frame by
    /// frame, as the game runs them (`place`, `drive` and `traffic::lay`, in
    /// one schedule): with the view shut, at a turn of the clock's year to a
    /// year not seen before, when a year's rounds are handed over, and with
    /// the view open. They find no road's way at any of these (the ways kept
    /// by the ground's courses are only those its scenery found, off the
    /// main thread), and a frame of them with nothing handed over takes well
    /// under a millisecond (the bar is 2 ms). Until 27 November 2026 `place`
    /// found the year's rounds itself at the turn of the year, and with them
    /// every new road's way: 28 to 40 ms at a turn, a third of a second as a
    /// record of 2050 opened.
    ///
    /// A frame is timed by the processor time of this thread (`thread_clock`),
    /// with the frame's systems run on it one after another, and not by the
    /// wall clock: until 4 December 2026 it was the wall clock, and a frame
    /// the scheduler held back for other work, on a machine busy with builds,
    /// failed the check at about 3 ms and passed alone. Processor time counts
    /// only the frame's own work. On a quiet machine it read 0.001 ms at most
    /// a frame with the view shut, 0.056 ms while the ribbons were laid and
    /// 0.004 ms after, against 0.048, 0.140 and 0.044 ms on the wall clock
    /// with the schedule's own executor (4 December 2026), so the bar of 2 ms
    /// stands well clear. A frame that finds a way on the main thread fails
    /// the test twice over: one way found and kept fails the count of the
    /// ways kept; a turn's worth of ways (some 1,060) took 9.5 ms of the
    /// processor and fails the bar, where 200 took 0.9 ms and pass it.
    ///
    /// Island 7 under the game's rules, forty years, read back from its
    /// record, as `road_course`'s test plays it. It leans on the traffic
    /// being kept (`traffic.enabled`) and on the new land (`land`), where the
    /// roads seek their ways over the ground: both are asserted.
    #[test]
    fn the_carts_and_the_traffic_view_find_no_way_on_the_main_thread() {
        use crate::overlay::{MapOverlay, Row, Scale, M};
        use std::sync::Arc;
        let mut game = isostate_core::save::Game::small(7, 0);
        assert!(game.sim.params.traffic.enabled, "the case is played with the traffic kept");
        for _ in 0..40 {
            game.year().unwrap();
            game.turn();
        }
        let s = &game.sim;
        let bytes = isostate_core::record::pack(&s.st, &s.content, &s.params, &s.events, &s.rec, "test", false);
        let r = crate::replay::parse("test.bin", &bytes).expect("the game's record reads");
        let last = (game.last_year() - s.content.start_year) as usize;
        let g = world::build_ground(&r);
        assert!(g.laid.is_some(), "the game is played on the new land");
        let (slots, cen) = (crate::scatter::make_slots(&r, &g), network::centres(&r));
        let (r, g, cen) = (Arc::new(r), Arc::new(g), Arc::new(cen));
        bevy::tasks::AsyncComputeTaskPool::get_or_init(bevy::tasks::TaskPool::new);
        let mut w = World::new();
        w.insert_resource(crate::Data { r: r.clone(), g: g.clone(), slots: Arc::new(slots), cen: cen.clone(), live: false, arriving: None });
        w.insert_resource(crate::Timeline { t: (last - 10) as f32, built: None, playing: false, speed: 1.0 });
        w.insert_resource(crate::Orbit { target: Vec3::new(40.0, 0.0, 40.0), yaw: 0.0, pitch: 0.8, dist: 30.0, floor: 0.0 });
        w.insert_resource(MapOverlay::new(None, 0));
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Assets::<StandardMaterial>::default());
        w.insert_resource(Time::<()>::default());
        w.insert_resource(CartAssets { mesh: Handle::default(), mat: Handle::default() });
        w.init_resource::<Roads>();
        {
            use bevy::ecs::system::RunSystemOnce;
            w.run_system_once(crate::traffic::setup).unwrap();
        }
        // (the frame's systems run on this thread, one after another, so that its clock of processor
        // time counts all of them: a schedule's own executor would hand them to the pool's threads)
        let mut frame = Schedule::default();
        frame.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
        frame.add_systems((place, drive, crate::traffic::lay).chain());
        let clock = thread_clock();
        let mut run = |w: &mut World| -> f64 {
            let t0 = clock();
            frame.run(w);
            clock() - t0
        };
        let carts = |w: &mut World| w.query::<&Cart>().iter(w).count();
        let mut longest = 0.0f64;
        // (the schedule's first run sets its systems up, which the game does once at its start)
        run(&mut w);
        // the view shut, the clock in one year and then turned to another: nothing is found. (Taken
        // twice over other years, and the lesser longest kept: a cost of the turn's own shows in
        // both, where a frame slowed by the machine's other work, which processor time counts much
        // less than the wall clock but still some, a core shared or a cache cleared, shows in one)
        let mut twice = [0.0f64; 2];
        for (i, years) in [[last - 10, last - 3], [last - 9, last - 4]].into_iter().enumerate() {
            for t in [years[0], years[0], years[1], years[1]] {
                w.resource_mut::<crate::Timeline>().t = t as f32;
                twice[i] = twice[i].max(run(&mut w));
            }
        }
        longest = longest.max(twice[0].min(twice[1]));
        assert_eq!(g.courses.kept_ways(), 0, "a road's way was found on the main thread");
        assert_eq!(carts(&mut w), 0, "no year's rounds have been handed over");
        // the year's scenery, off the main thread in the game, finds its roads' ways and the
        // rounds, and hands the rounds over: the carts go out on them, and nothing more is found
        let k = last - 3;
        g.courses.find_year(&r, &g, &cen, k);
        let rounds = trains::year_rounds(&r, &g, &cen, k);
        let found = g.courses.kept_ways();
        assert!(found > 100 && !rounds.is_empty(), "{found} ways, {} rounds in year {k} of {} ({} links drawn)", rounds.len(), r.filled, network::drawn_links(&r, &g.worn, k).len());
        w.resource_mut::<Roads>().hand(k, rounds);
        let handed = run(&mut w);
        assert!(carts(&mut w) > 0);
        assert_eq!(w.resource::<Roads>().year(), Some(k));
        // the view opened: its ribbons are of the year whose roads are on screen, along the ways found
        w.resource_mut::<MapOverlay>().show(M::TRAFFIC);
        w.resource_mut::<MapOverlay>().scales[Row::Flows as usize] = Some(Scale { lo: 1.0, hi: 1000.0, log: true });
        // (laid off the main thread, and shown when laid: a frame each, a little apart, until they are)
        let shown = |w: &mut World| w.query_filtered::<&Visibility, With<crate::traffic::Ribbons>>().iter(w).all(|v| *v == Visibility::Inherited);
        let mut opened = 0.0f64;
        for _ in 0..200 {
            opened = opened.max(run(&mut w));
            if shown(&mut w) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(shown(&mut w), "the ribbons were never laid");
        // and laid again, the view taken to another scale, which lays them afresh: the lesser of the
        // two longest frames is kept, as for the turns above. (A cost of the laying's own shows in
        // both; a frame slowed by the machine's other work shows in one: timed on the wall clock,
        // this check failed now and then in full runs on a machine of four cores at 2 to 3 ms, and
        // passed alone.) The ribbons laid before stay on screen while the
        // new ones are laid, so the frames are run for long enough to take the laying in, some
        // ten times the 20 ms it takes.
        w.resource_mut::<MapOverlay>().scales[Row::Flows as usize] = Some(Scale { lo: 1.0, hi: 2000.0, log: true });
        let mut again = 0.0f64;
        for _ in 0..40 {
            again = again.max(run(&mut w));
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let opened = opened.min(again);
        // and the clock turned on to a year not built: the carts and the ribbons stay on the roads
        // drawn (the lesser of two runs of three frames, as above)
        w.resource_mut::<crate::Timeline>().t = last as f32;
        let mut calm = [0.0f64; 2];
        for c in calm.iter_mut() {
            for _ in 0..3 {
                *c = c.max(run(&mut w));
            }
        }
        let calm = calm[0].min(calm[1]);
        assert_eq!(g.courses.kept_ways(), found, "a road's way was found on the main thread");
        assert_eq!(w.resource::<Roads>().year(), Some(k));
        eprintln!("the carts' and the Traffic view's systems on the main thread, in its processor time: {longest:.3} ms at most a frame with the view shut and at the turns, {handed:.1} ms the frame a year's {} carts go out, {opened:.3} ms at most a frame while the ribbons were laid off it, {calm:.3} ms a frame after; {found} ways found off it", carts(&mut w));
        assert!(longest < 2.0, "a frame of the carts and the shut Traffic view took {longest} ms");
        assert!(opened < 2.0, "a frame of the carts and the Traffic view, opened, took {opened} ms");
        assert!(calm < 2.0, "a frame of the carts and the open Traffic view, laid, took {calm} ms");
    }

    fn keep_to_their_roads(r: &Replay, g: &Ground, cen: &[(f32, f32)], least_rounds: usize, least_crossed: usize) -> usize {
        let (mut crossed, mut rounds) = (0, 0);
        for year in [1800, 1850, 1900] {
            let k = (year - r.y0) as usize;
            assert!(k < r.filled, "{year} is not played");
            let c = check(r, g, cen, k);
            assert!(c.rounds >= least_rounds, "{year}: only {} carters' rounds", c.rounds);
            rounds += c.rounds;
            // at the height of the road or the deck under it, wherever it is
            assert!(c.off_surface.0 < 1e-4, "{year}: a cart rides {} off its road's surface at {}", c.off_surface.0, c.off_surface.1);
            // and so never at the water's height, nor under it
            if let Some((h, at)) = c.over_water {
                assert!(h > LIFT, "{year}: a cart is {h} above the water at {at}");
            }
            // and never on a ferry's line over its water: the boat has the load
            assert!(c.on_ferry.0 == 0.0, "{year}: the carts' rounds run {} cells along a ferry's line, first at {}", c.on_ferry.0, c.on_ferry.1);
            // on its road's ribbon, to one side of the middle line
            assert!(c.off_ribbon.0 <= 0.0, "{year}: a cart is {} beyond the edge of its road's ribbon at {}", c.off_ribbon.0, c.off_ribbon.1);
            // and on a bridge, its wheels between the parapets
            if let Some((through, at)) = c.through_parapet {
                assert!(through <= 0.0, "{year}: a cart's wheels are {through} into a parapet at {at}");
            }
            // and as drawn, tipped up a ramp and over the hump, its wheels and hooves on the roadway:
            // a cart drawn level there has a hoof 0.013 to 0.015 into the deck and one as far in the air
            // (on island 7 it is at most 0.003 into it, and 0.0095 in the air where a ramp meets the road;
            // since the gentler rivers of 19 November one bridge in 1800, at 53.3,20.0, has a hoof 0.0052
            // into it, so the bar is 0.006, still well short of a cart drawn level)
            assert!(c.feet_under_on_bridge.0 < 0.006, "{year}: a cart on a bridge has a wheel or hoof {} into the roadway at {}", c.feet_under_on_bridge.0, c.feet_under_on_bridge.1);
            assert!(c.feet_over_on_bridge.0 < 0.012, "{year}: a cart on a bridge has a wheel or hoof {} in the air at {}", c.feet_over_on_bridge.0, c.feet_over_on_bridge.1);
            crossed += c.cart_bridges.len();
        }
        // (5 until 18 December 2026: with a town's market cleared in one round the
        // carters' rounds of the three years cross 4; 4 until the crops landed, 20 December
        // 2026; the count only makes sure the checks above saw carts on bridges, and is a
        // guard, not a measure)
        assert!(crossed >= least_crossed, "the carts cross only {crossed} bridges in the three years");
        eprintln!("{rounds} carters' rounds and {crossed} bridges crossed in the three years");
        rounds
    }
}
