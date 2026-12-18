//! The routes of a good (docs/designs/map-views.md, piece 7): a good's year laid on the ways
//! it went by, with marks that move the way it went.
//!
//! The core keeps, year by year, the steps of each town's tree of paths that carried anything
//! (the core's routes.rs; read here from the record's `route_log` or handed over by a live
//! game, `traffic::Ways`). A good's year is laid on them in two parts:
//!
//! - **the trade between towns**, the books' own flows (`Holds::flows`), each from the buyer's
//!   square up the seller's tree to the seller, the way `traffic::year` laid it;
//! - **the districts' goods**, a crop's, wool's, timber's or a pit's, from each square the
//!   Output view puts any on (`overlay::made_map`: a working's own figure, or a town's shared by
//!   class and soil) up its town's tree to the market. A works' goods start at their town.
//!
//! On every link that carried trade alone, the trade of all goods laid so is what the record
//! says the link carried, to the byte's step (`check`, the script's `routecheck:YEAR`).
//!
//! The ribbons are as wide as the square root of what each link carried, cased as a map's
//! roads are, a dark casing under a pale core, so that they read over a dark colour and a light
//! one; carting on a made road follows the road's own course. On the cores, dark marks move the
//! way most of it went, so a good is seen leaving its fields and pits and running from town to
//! town. The ribbons are laid off the main thread when the year, the good or the camera's step
//! changes; the marks are a small mesh laid each frame (on planet 7's grain in 1800, the frame's
//! work in the middle 3.9 ms against the plain map's 3.5).

use std::collections::BTreeMap;

use bevy::prelude::*;
use isostate_core::routes::Trees;
use isostate_core::traffic as tf;

use crate::meshkit::{self, Builder};
use crate::overlay::{self, MapOverlay, Row, M};
use crate::replay::Replay;
use crate::world::{self, Ground};
use crate::Data;

/// The towns' trees of year `k` as the years' logs leave them, from the last whole book at or
/// before it. None where the run keeps no routes, or the year's log does not read.
pub fn trees_at(r: &Replay, k: usize) -> Option<Trees> {
    let ways = &r.traffic.routes;
    if !ways.kept() || k >= r.ny {
        return None;
    }
    let from = (0..=k).rev().find(|&j| ways.bytes(j).is_some_and(|b| b.0)).unwrap_or(0);
    let mut t = Trees::default();
    for j in from..=k {
        if let Some((whole, bytes)) = ways.bytes(j) {
            if let Err(e) = t.take(r.w, bytes, whole) {
                eprintln!("the routes of year {} do not read ({e})", r.y0 + j as i32);
                return None;
            }
        }
    }
    Some(t)
}

/// A town's square.
fn node(r: &Replay, t: usize) -> Option<usize> {
    r.header.towns.get(t).map(|tw| tw.node)
}

/// What the links carried, by link (`c * 4 + slot`): the whole, and what went from `c` toward
/// the link's other end less what came back.
#[derive(Default)]
pub struct Links(pub BTreeMap<usize, (f64, f64)>);

impl Links {
    /// `q` gone from square `a` to its neighbour `b`.
    fn add(&mut self, w: usize, a: usize, b: usize, q: f64) {
        if let Some((c, s)) = tf::link(w, a, b) {
            let e = self.0.entry(c * 4 + s).or_insert((0.0, 0.0));
            e.0 += q;
            e.1 += if c == a { q } else { -q };
        }
    }
}

/// The books' trade between towns of year `k` laid on the trees, each flow's `weigh`ing of its
/// good and quantity (or none, to leave it out): what was laid, and what found no path.
fn lay_trade(r: &Replay, trees: &Trees, k: usize, weigh: impl Fn(usize, f32) -> Option<f64>, out: &mut Links) -> (f64, f64) {
    let (mut laid, mut lost) = (0.0, 0.0);
    for f in r.holds.flows.get(k).into_iter().flatten() {
        let Some(q) = weigh(f.good as usize, f.qty).filter(|q| *q > 0.0) else { continue };
        let (Some(root), Some(to)) = (node(r, f.from as usize), node(r, f.to as usize)) else { continue };
        // (walked from the buyer up the seller's tree; the goods go the other way)
        if trees.walk(f.from as usize, to, root, |a, b| out.add(r.w, b, a, q)) {
            laid += q;
        } else {
            lost += q;
        }
    }
    (laid, lost)
}

/// The markets a square's goods may have gone to in year `k`: the market areas the year began
/// with (the record's at the end of the year before), and the year's own.
fn markets(r: &Replay, k: usize, c: usize) -> [Option<usize>; 2] {
    let was = overlay::market(r, k.saturating_sub(1), c);
    let now = overlay::market(r, k, c);
    [was, now.filter(|&t| Some(t) != was)]
}

/// The districts' goods of good `g` in year `k` laid on the trees, each square's up its town's
/// tree: what was laid, and what found no path.
fn lay_districts(r: &Replay, trees: &Trees, k: usize, g: usize, out: &mut Links) -> (f64, f64) {
    let Some(m) = overlay::made_map(r, k, g).filter(|m| m.by_land) else { return (0.0, 0.0) };
    let (mut laid, mut lost) = (0.0, 0.0);
    for (c, &q) in m.cells.iter().enumerate() {
        if q <= 0.0 {
            continue;
        }
        let q = q as f64;
        let mut walked = Links::default();
        let went = markets(r, k, c).into_iter().flatten().any(|t| {
            walked.0.clear();
            node(r, t).is_some_and(|root| trees.walk(t, c, root, |a, b| walked.add(r.w, a, b, q)))
        });
        if went {
            for (l, (w, d)) in walked.0 {
                let e = out.0.entry(l).or_insert((0.0, 0.0));
                e.0 += w;
                e.1 += d;
            }
            laid += q;
        } else {
            lost += q;
        }
    }
    (laid, lost)
}

/// What each link carried of good `g` in year `k`, in the good's own units, with the way most
/// of it went; None where the run keeps no routes.
pub fn carried(r: &Replay, k: usize, g: usize) -> Option<Links> {
    let trees = trees_at(r, k)?;
    let mut out = Links::default();
    lay_trade(r, &trees, k, |good, q| (good == g).then_some(q as f64), &mut out);
    lay_districts(r, &trees, k, g, &mut out);
    Some(out)
}

/// The routes held against the traffic record in a year (`check`).
#[derive(Debug, Default)]
pub struct Check {
    /// links with any trade laid on them, and those of them no district's goods went over
    pub links: usize,
    pub alone: usize,
    /// of those, how many the record's byte agrees with to its step, and the farthest apart
    pub agree: usize,
    pub worst: u8,
    /// the year's trade by weight, and what of it found no kept path
    pub laid: f64,
    pub lost: f64,
}

/// The routes' test (docs/designs/map-views.md, "What must be kept"): on every link that
/// carried trade alone, the trade of all goods laid on the kept paths is what the record's
/// `way_goods` says the link carried, within the byte's step. A link is counted as a
/// district's where any square of a market area, as the year began or ended, has a kept path
/// over it: more than went, so only links that surely carried trade alone are held.
pub fn check(r: &Replay, k: usize) -> Option<Check> {
    let trees = trees_at(r, k)?;
    if r.traffic.goods.len() < (k + 1) * r.n * 4 {
        return None;
    }
    let mut trade = Links::default();
    let weight = |g: usize| r.header.goods.get(g).and_then(|g| g.weight).unwrap_or(0.0) as f64;
    let (laid, lost) = lay_trade(r, &trees, k, |g, q| Some(q as f64 * weight(g)), &mut trade);
    let mut district = vec![false; r.n * 4];
    for c in (0..r.n).filter(|&c| overlay::land(r, c)) {
        for t in markets(r, k, c).into_iter().flatten() {
            let Some(root) = node(r, t) else { continue };
            trees.walk(t, c, root, |a, b| {
                if let Some((l, s)) = tf::link(r.w, a, b) {
                    district[l * 4 + s] = true;
                }
            });
        }
    }
    let mut out = Check { laid, lost, ..Check::default() };
    for (&l, &(w, _)) in &trade.0 {
        out.links += 1;
        if district[l] {
            continue;
        }
        out.alone += 1;
        let (want, got) = (r.traffic.goods[k * r.n * 4 + l], tf::goods_byte(w));
        let off = want.abs_diff(got);
        out.worst = out.worst.max(off);
        out.agree += (off <= 1) as usize;
    }
    Some(out)
}

// ------------------------------------------------------------------ drawing

/// The widest a ribbon is drawn over the whole region, and the narrowest, in squares.
const WIDE: f32 = 0.7;
const NARROW: f32 = 0.05;
/// Links carrying less than this share of the year's busiest are not drawn.
const FAINT: f32 = 1.0 / 200.0;
/// How far above the ground the ribbons lie (over the traffic's), and the marks over them.
const LIFT: f32 = 0.03;
const MARK_LIFT: f32 = 0.012;
/// How often along a link a ribbon takes the ground's height, in squares.
const STEP: f32 = 0.25;
/// The ribbons' casing: a darker umber than the arcs', a little see-through; and their core,
/// paper, as a share of the width.
const INK: [f32; 4] = [0.13, 0.09, 0.07, 0.85];
const CORE: [f32; 4] = [0.99, 0.95, 0.85, 0.95];
const CORE_PART: f32 = 0.5;
/// The marks' ink, the casing's.
const MARK: [f32; 4] = [0.13, 0.09, 0.07, 1.0];
/// How many links a mark goes in a second, and how many marks a link carries.
const SPEED: f32 = 0.6;
const MARKS: usize = 2;

/// One link drawn: its line over the ground from the end the good left to the end it reached,
/// and its width.
#[derive(Clone)]
pub struct Drawn {
    pub pts: Vec<Vec3>,
    pub width: f32,
}

/// The year's links of good `g` as drawn, lightest first, `near` times as wide as over the
/// whole region.
pub fn drawn(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize, good: usize, near: f32) -> Vec<Drawn> {
    let Some(links) = carried(r, k, good) else { return Vec::new() };
    let top = links.0.values().map(|v| v.0).fold(0.0f64, f64::max);
    if top <= 0.0 {
        return Vec::new();
    }
    let mut list: Vec<(usize, f64, f64)> = links.0.into_iter().filter(|(_, v)| v.0 >= top * FAINT as f64).map(|(l, v)| (l, v.0, v.1)).collect();
    list.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut out = Vec::with_capacity(list.len());
    // (carting between two squares of made road follows the road's own course, as the traffic's
    // ribbons do; the rest goes straight from where the ways of one square meet to the other's)
    let made = |c: usize| crate::network::by_wear() && r.trans[k * r.n + c] & 3 >= 2;
    let over = |a: Vec2, b: Vec2, pts: &mut Vec<Vec3>| {
        let n = ((a.distance(b) / STEP).ceil() as usize).max(1);
        for i in (if pts.is_empty() { 0 } else { 1 })..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            pts.push(Vec3::new(p.x, world::height_at(g, p.x, p.y).max(0.0) + LIFT, p.y));
        }
    };
    for (l, w, along) in list {
        let (c, s) = (l / 4, l % 4);
        let Some(d) = tf::other_end(r.w, r.h, c, s) else { continue };
        let way: Vec<Vec2> = if r.traffic.mode(r.n, k, c, s) == tf::CART && made(c) && made(d) {
            crate::network::course(r, g, cen, c, d, k).pts
        } else {
            vec![crate::network::ways_meet(r, g, cen, k, c), crate::network::ways_meet(r, g, cen, k, d)]
        };
        let mut pts = Vec::new();
        for p in way.windows(2) {
            over(p[0], p[1], &mut pts);
        }
        if along < 0.0 {
            pts.reverse();
        }
        if pts.len() < 2 {
            continue;
        }
        let width = (NARROW + (WIDE - NARROW) * ((w / top) as f32).sqrt()) * near;
        out.push(Drawn { pts, width });
    }
    out
}

/// The ribbons of the links drawn, cased as a map's roads are: every link's dark casing first,
/// then every link's pale core over them, so that they read over a dark colour and a light one
/// alike, and where two meet the cores run on unbroken.
fn ribbons(links: &[Drawn]) -> Builder {
    let mut b = Builder::default();
    for (ink, part) in [(INK, 1.0), (CORE, CORE_PART)] {
        for (i, l) in links.iter().enumerate() {
            let up = 1e-6 * i as f32;
            let pts: Vec<Vec3> = l.pts.iter().map(|p| *p + Vec3::Y * up).collect();
            b.ribbon(&pts, l.width * part, ink);
        }
    }
    b
}

/// The point a share `t` of the way along a line.
fn along(pts: &[Vec3], t: f32) -> (Vec3, Vec3) {
    let n = pts.len() - 1;
    let x = (t.clamp(0.0, 1.0) * n as f32).min(n as f32 - 1e-4);
    let i = x.floor() as usize;
    let (a, b) = (pts[i], pts[(i + 1).min(n)]);
    (a.lerp(b, x - i as f32), (b - a).with_y(0.0).normalize_or_zero())
}

/// The moving marks at `secs` seconds: on every link, `MARKS` small dark lozenges on the pale core going from the end
/// the good left toward the one it reached. Every link's marks keep one beat, so where links
/// meet end to end a mark leaving one is the mark coming onto the next.
fn marks(links: &[Drawn], secs: f32) -> Builder {
    let mut b = Builder::default();
    let beat = (secs * SPEED).fract();
    for l in links {
        for j in 0..MARKS {
            let t = (beat + j as f32 / MARKS as f32).fract();
            let (p, dir) = along(&l.pts, t);
            let side = Vec3::new(-dir.z, 0.0, dir.x);
            let (half, long) = (0.32 * l.width.max(0.08), 1.2 * l.width.max(0.08));
            let p = p + Vec3::Y * MARK_LIFT;
            b.quad(p - dir * long, p - side * half, p + dir * long, p + side * half, MARK);
        }
    }
    b
}

/// The ribbons' and the marks' entities.
#[derive(Component)]
struct Ribbons;
#[derive(Component)]
struct Marks;

/// What the drawing keeps from frame to frame: the links asked for (the year, the good, the
/// run's years and the camera's step), those being laid, and those drawn.
type Key = (usize, usize, usize, i32);
#[derive(Default)]
struct Laying {
    asked: Option<Key>,
    task: Option<(Key, bevy::tasks::Task<Vec<Drawn>>)>,
    drawn: Option<(Key, Vec<Drawn>)>,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(Update, draw.after(crate::overlay::paint));
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    // (the marks are solid, and stand a little over the ribbons, so the ribbons' see-through ink
    // never lies over them)
    let ink = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() });
    let solid = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, cull_mode: None, ..default() });
    for marks in [false, true] {
        let mesh = Mesh3d(meshes.add(meshkit::into_mesh(Builder::default())));
        let common = (mesh, MeshMaterial3d(if marks { solid.clone() } else { ink.clone() }), Transform::default(), Visibility::Hidden, bevy::light::NotShadowCaster);
        if marks {
            commands.spawn((common, Marks));
        } else {
            commands.spawn((common, Ribbons));
        }
    }
}

/// The ribbons laid again, off the main thread, when the year, the good, the run or the
/// camera's step changes while the Flows row holds the routes; the marks moved every frame.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw(
    ov: Res<MapOverlay>,
    tl: Res<crate::Timeline>,
    data: Res<Data>,
    orbit: Res<crate::Orbit>,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut ribbons_q: Query<(&Mesh3d, &mut Visibility), (With<Ribbons>, Without<Marks>)>,
    mut marks_q: Query<(&Mesh3d, &mut Visibility), (With<Marks>, Without<Ribbons>)>,
    hand: Option<Res<crate::handover::HandOver>>,
    mut laying: Local<Laying>,
) {
    let _frames = crate::frames::span(crate::frames::Sys::MapView);
    let (Ok((rmesh, mut rvis)), Ok((mmesh, mut mvis))) = (ribbons_q.single_mut(), marks_q.single_mut()) else { return };
    let r = &data.r;
    if ov.stack.get(Row::Flows) != Some(M::ROUTES) || !r.traffic.routes.kept() {
        rvis.set_if_neq(Visibility::Hidden);
        mvis.set_if_neq(Visibility::Hidden);
        *laying = Laying::default();
        return;
    }
    let k = (tl.t.floor() as usize).min(r.ny - 1);
    let (step, near) = crate::traffic::nearer(orbit.dist);
    // (never under half as wide as over the whole region: a route is one of a few lines, not a town's every road)
    let near = near.max(0.5);
    let key = (k, ov.good, r.filled, step);
    if laying.asked != Some(key) {
        laying.asked = Some(key);
        let (r, g, cen, good) = (data.r.clone(), data.g.clone(), data.cen.clone(), ov.good);
        let laid = async move { world::timed("year routes", || drawn(&r, &g, &cen, k, good, near)) };
        if hand.is_some_and(|h| !h.in_pieces()) {
            // (pictures, which must not be taken before the ribbons are laid, lay them here)
            let links = bevy::tasks::block_on(laid);
            laying.task = None;
            if let Some(mut m) = meshes.get_mut(&rmesh.0) {
                *m = meshkit::into_mesh(ribbons(&links));
            }
            laying.drawn = Some((key, links));
        } else {
            laying.task = Some((key, bevy::tasks::AsyncComputeTaskPool::get().spawn(laid)));
        }
    }
    let asked = laying.asked;
    let ready = laying.task.as_mut().filter(|(at, _)| Some(*at) == asked).and_then(|(at, t)| bevy::tasks::futures::check_ready(t).map(|l| (*at, l)));
    if let Some((at, links)) = ready {
        laying.task = None;
        if let Some(mut m) = meshes.get_mut(&rmesh.0) {
            *m = meshkit::into_mesh(ribbons(&links));
        }
        laying.drawn = Some((at, links));
    }
    let Some((_, links)) = laying.drawn.as_ref().filter(|d| d.0 .0 == k) else {
        rvis.set_if_neq(Visibility::Hidden);
        mvis.set_if_neq(Visibility::Hidden);
        return;
    };
    if let Some(mut m) = meshes.get_mut(&mmesh.0) {
        *m = meshkit::into_mesh(marks(links, time.elapsed_secs()));
    }
    rvis.set_if_neq(Visibility::Inherited);
    mvis.set_if_neq(Visibility::Inherited);
}
