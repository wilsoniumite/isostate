//! Trade as arcs between towns, and the works and mines as symbols
//! (docs/designs/map-views.md, piece 6).
//!
//! **Trade.** The Flows row's Trade measure draws one arc for each pair of
//! towns that traded the trail's good in the year, from the seller to the
//! buyer: wide where it leaves and narrow where it arrives, so a reader sees
//! which way the good went without an arrow. Its width in pixels is in
//! proportion to the quantity (`LINE_MAX` at `trade_hi`), the same near or far,
//! so the key's three widths can be laid against it. It runs along the way the
//! good went, road or rail, where the routes know it (`ways`), and straight,
//! bowed a little to its right, where they do not. The figures are the books' flows
//! (`Holds::flows`, the core's `accounts::Flow`), the same rows the books'
//! `sent` and `received` add up: a town's arcs out sum to what it sent, its
//! arcs in to what it received (`sums`, held by a test). The arcs are a thin,
//! dark ink a little see-through, never as wide as a town's disc, so the
//! colour under them still reads; and only the largest are drawn (`drawn`).
//!
//! **Works and mines.** The Firms row puts a small square at each square of
//! the map that holds a works or a pit, as large in area as what it can make
//! in a year (a works' capacity, a pit's year's raising) at its good's first
//! price, in the goods group's own colour (`goods_list::group_colour`) with an
//! ink edge. A square of the map with several works takes their sum and the
//! colour of the greatest. They are a few hundred nodes of the interface,
//! drawn as the towns' discs are (marks.rs).

use bevy::prelude::*;

use crate::meshkit::{self, Builder};
use crate::overlay::{MapOverlay, Row, M};
use crate::replay::Replay;
use crate::world;
use crate::Data;

/// One flow of the books between two towns in a year: the seller, the buyer, the good and the
/// quantity, in the good's own units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flow {
    pub from: u16,
    pub to: u16,
    pub good: u16,
    pub qty: f32,
}

/// The books' flows between towns of a recorded run, year by year: `off` the rows each books'
/// year starts at (one more than the years), `key` (seller, buyer, good) and `val` (quantity,
/// worth, carting) a row each, the books' first year `first` years after the run's.
pub fn flows_of_books(off: &[i32], key: &[i32], val: &[f32], first: usize, ny: usize) -> Vec<Vec<Flow>> {
    let rows = key.len() / 3;
    if off.is_empty() || val.len() != rows * 3 || key.len() != rows * 3 {
        return Vec::new();
    }
    let mut out = vec![Vec::new(); ny];
    for b in 0..off.len() - 1 {
        let (lo, hi) = (off[b].max(0) as usize, (off[b + 1].max(0) as usize).min(rows));
        let Some(slot) = out.get_mut(first + b) else { break };
        *slot = (lo..hi).map(|i| Flow { from: key[i * 3] as u16, to: key[i * 3 + 1] as u16, good: key[i * 3 + 2] as u16, qty: val[i * 3] }).filter(|f| f.from != f.to && f.qty > 0.0).collect();
    }
    out
}

/// The year's flows of the core's books, as a game hands them over.
pub fn flows_of(trade: &[isostate_core::accounts::Flow]) -> Vec<Flow> {
    trade.iter().filter(|f| f.from != f.to && f.qty > 0.0).map(|f| Flow { from: f.from, to: f.to, good: f.good, qty: f.qty }).collect()
}

/// The arcs of good `g` in year `k`: seller, buyer and quantity, a pair of towns at a time.
pub fn arcs(r: &Replay, k: usize, g: usize) -> Vec<(usize, usize, f32)> {
    let mut out: Vec<(usize, usize, f32)> = Vec::new();
    for f in r.holds.flows.get(k).into_iter().flatten().filter(|f| f.good as usize == g) {
        let (a, b) = (f.from as usize, f.to as usize);
        match out.iter_mut().find(|x| x.0 == a && x.1 == b) {
            Some(x) => x.2 += f.qty,
            None => out.push((a, b, f.qty)),
        }
    }
    out
}

/// The arcs drawn of those of a year: the largest, none under `FAINT` of the largest and no more
/// than `MOST`, the smallest first so that the largest lie on top. (Coal in 1900 on planet 7 has
/// some seven hundred arcs; drawn all, they hide the colour under them.)
pub fn drawn(mut arcs: Vec<(usize, usize, f32)>) -> Vec<(usize, usize, f32)> {
    let top = arcs.iter().map(|a| a.2).fold(0.0f32, f32::max);
    arcs.retain(|a| a.2 >= top * FAINT);
    arcs.sort_by(|x, y| y.2.total_cmp(&x.2));
    arcs.truncate(MOST);
    arcs.reverse();
    arcs
}

/// Arcs carrying less than this share of the year's largest are not drawn.
pub const FAINT: f32 = 1.0 / 40.0;
/// The most arcs drawn in a year.
pub const MOST: usize = 120;
/// The people's arcs drawn in a year: the largest net moves between two towns that together carry
/// this share of the year's net moves between towns, and no more than `PEOPLE_MOST` of them. Until 18
/// December 2026 every pair the record keeps was drawn both ways, sixty at most, and a late year
/// was a bundle of long straight arcs across the whole map, most of them a pair's two ways
/// cancelling; the rest of the moves now stand in each town's ring (`rings`).
pub const PEOPLE_SHARE: f32 = 0.5;
const PEOPLE_MOST: usize = 16;
/// The widest a town's ring of migration is drawn, in pixels, and the narrowest drawn at all.
pub const RING_MAX: f32 = 7.0;
const RING_LEAST: f32 = 1.5;

/// What each town's arcs of good `g` in year `k` add up to: what went out of it, and what came in.
#[cfg_attr(not(test), allow(dead_code))]
pub fn sums(r: &Replay, k: usize, g: usize) -> Vec<(f64, f64)> {
    let mut out = vec![(0.0f64, 0.0f64); r.n_towns.max(r.holds.made_towns)];
    for (a, b, q) in arcs(r, k, g) {
        if let Some(x) = out.get_mut(a) {
            x.0 += q as f64;
        }
        if let Some(x) = out.get_mut(b) {
            x.1 += q as f64;
        }
    }
    out
}

/// How much of an arc's width is left where it arrives.
const ARRIVES: f32 = 0.18;
/// How far an arc bows to its right, as a share of its length.
const BOW: f32 = 0.16;
/// How far above the ground an arc lies, over the traffic's ribbons, and how often along it the
/// ground's height is taken, in squares.
const LIFT: f32 = 0.05;
const STEP: f32 = 0.25;
/// How many lengths an arc is drawn in.
const PIECES: usize = 24;
/// The trade's ink: a dark umber, a little see-through, so the colour under them reads.
pub const INK: [f32; 4] = [0.2, 0.11, 0.06, 0.9];
/// The migration's ink: people, not goods, in a dark slate, as see-through; and over the sea,
/// where a dark ink is lost, the settlers' in a pale sail's.
pub const PEOPLE_INK: [f32; 4] = [0.15, 0.21, 0.32, 0.6];
const SAIL_INK: [f32; 4] = [0.98, 0.95, 0.86, 0.85];

/// The widest a trade's line is drawn where it leaves its seller, in pixels: the width of the
/// greatest figure on its scale (`trade_hi`). A line is as wide as what it carried, and never
/// narrower than `LINE_LEAST`. Both picked by hand, a line a little narrower than the widest disc.
pub const LINE_MAX: f32 = 12.0;
pub const LINE_LEAST: f32 = 2.0;

/// The figure the widest trade line of good `g` in year `k` stands for, in the good's own units:
/// the year's largest flow between two towns, rounded up to a round figure in the unit on the map.
pub fn trade_hi(r: &Replay, k: usize, g: usize) -> Option<f32> {
    let top = arcs(r, k, g).iter().map(|a| a.2).fold(0.0f32, f32::max);
    if top <= 0.0 {
        return None;
    }
    let (_, per) = crate::overlay::measure::good_unit(r, g);
    Some(crate::overlay::round_up(top * per) / per)
}

/// The way each of good `g`'s lines of year `k` went, square by square from the seller to the
/// buyer, along the roads, rivers and railways the core's paths took (routes.rs); None for a
/// pair whose path the record does not keep, which is drawn straight.
pub fn ways(r: &Replay, k: usize, good: usize) -> Vec<((usize, usize), Option<Vec<usize>>)> {
    let trees = crate::routes::trees_at(r, k);
    drawn(arcs(r, k, good))
        .into_iter()
        .map(|(a, b, _)| {
            let way = trees.as_ref().and_then(|trees| {
                let (root, to) = (r.header.towns.get(a)?.node, r.header.towns.get(b)?.node);
                let mut sq = vec![to];
                let reached = trees.walk(a, to, root, |x, y| {
                    if sq.last() != Some(&x) {
                        sq.push(x);
                    }
                    sq.push(y);
                });
                sq.dedup();
                (reached && sq.len() >= 2).then(|| {
                    sq.reverse();
                    sq
                })
            });
            ((a, b), way)
        })
        .collect()
}

/// The trade lines of good `g` in year `k`, `px` world units to a pixel at the view's middle, so
/// that a line is as many pixels wide as the legend says: along the way each went where `ways`
/// knows it, straight and bowed otherwise.
pub fn lay(r: &Replay, g: &world::Ground, cen: &[(f32, f32)], k: usize, good: usize, eye: &Eye, ways: &[((usize, usize), Option<Vec<usize>>)]) -> Builder {
    let mut b = Builder::default();
    let Some(hi) = trade_hi(r, k, good) else { return b };
    for (i, (a, c, q)) in drawn(arcs(r, k, good)).into_iter().enumerate() {
        let (Some(p0), Some(p1)) = (town_at(r, cen, a), town_at(r, cen, c)) else { continue };
        let w0 = LINE_MAX * q / hi;
        let way = ways.iter().find(|w| w.0 == (a, c)).and_then(|w| w.1.as_ref());
        let pts: Vec<Vec2> = match way {
            Some(sq) => smooth(sq.iter().filter_map(|&s| cen.get(s)).map(|&(x, z)| Vec2::new(x, z)).collect()),
            _ => bowed(p0, p1),
        };
        ribbon(&mut b, g, &pts, eye, |t| (w0 * (1.0 - (1.0 - ARRIVES) * t)).max(LINE_LEAST), INK, i);
    }
    b
}

/// Where the camera's eye is, and how wide a pixel is for each square of distance from it: a line
/// is laid as many pixels wide as its legend says, near or far.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub at: Vec3,
    pub per: f32,
}

/// A straight line from `p0` to `p1`, bowed a little to its right so that the two ways between a
/// pair lie apart.
fn bowed(p0: Vec2, p1: Vec2) -> Vec<Vec2> {
    let d = p1 - p0;
    let len = d.length();
    if len < 1e-3 {
        return Vec::new();
    }
    let right = Vec2::new(-d.y, d.x) / len;
    let mid = (p0 + p1) * 0.5 + right * (BOW * len);
    (0..=PIECES).map(|j| j as f32 / PIECES as f32).map(|t| p0 * (1.0 - t) * (1.0 - t) + mid * 2.0 * t * (1.0 - t) + p1 * t * t).collect()
}

/// A way of squares' middles with its corners cut twice (Chaikin's), so that it bends as a road does.
fn smooth(mut pts: Vec<Vec2>) -> Vec<Vec2> {
    for _ in 0..2 {
        if pts.len() < 3 {
            return pts;
        }
        let mut out = vec![pts[0]];
        for w in pts.windows(2) {
            out.push(w[0] * 0.75 + w[1] * 0.25);
            out.push(w[0] * 0.25 + w[1] * 0.75);
        }
        out.push(*pts.last().unwrap());
        pts = out;
    }
    pts
}

/// A ribbon along `pts` over the ground, `width(t)` wide at the share `t` of its length.
fn ribbon(b: &mut Builder, g: &world::Ground, pts: &[Vec2], eye: &Eye, width: impl Fn(f32) -> f32, ink: [f32; 4], i: usize) {
    if pts.len() < 2 {
        return;
    }
    // the ground's height taken every `STEP` squares, as the traffic's ribbons take it, so that a
    // ribbon never dips under a hill between two of its points
    let mut dense = vec![pts[0]];
    for w in pts.windows(2) {
        let n = ((w[1] - w[0]).length() / STEP).ceil().max(1.0) as usize;
        dense.extend((1..=n).map(|j| w[0].lerp(w[1], j as f32 / n as f32)));
    }
    let pts = &dense[..];
    let mut along = vec![0.0f32];
    for w in pts.windows(2) {
        along.push(along.last().unwrap() + (w[1] - w[0]).length());
    }
    let len = along.last().copied().unwrap_or(0.0).max(1e-6);
    let at = |n: usize| {
        let p = pts[n];
        // (each a hair over the one before, so that two never fight for the same pixels)
        Vec3::new(p.x, world::height_at(g, p.x, p.y).max(0.0) + LIFT + 1e-4 * i as f32, p.y)
    };
    // each point's half-width across the line, turned to face the eye and as wide in pixels as
    // `width` says wherever it lies; shared by the two pieces that meet there, so no seam opens
    let ps: Vec<Vec3> = (0..pts.len()).map(at).collect();
    let mut last = Vec3::X;
    let half: Vec<Vec3> = (0..ps.len())
        .map(|n| {
            let dir = ps[(n + 1).min(ps.len() - 1)] - ps[n.saturating_sub(1)];
            let side = dir.cross(ps[n] - eye.at).normalize_or_zero();
            if side != Vec3::ZERO {
                last = side;
            }
            last * width(along[n] / len) * eye.per * (ps[n] - eye.at).length() * 0.5
        })
        .collect();
    for n in 0..ps.len() - 1 {
        let (a, c) = (ps[n], ps[n + 1]);
        b.quad(a - half[n], c - half[n + 1], c + half[n + 1], a + half[n], ink);
    }
}

/// The towns at the ends of the trade's arcs drawn in year `k`, with what each carries and the
/// points it joins, for the arrows to towns off the screen (edges.rs).
pub fn reached(r: &Replay, cen: &[(f32, f32)], k: usize, good: usize) -> Vec<crate::edges::Reaches> {
    drawn(arcs(r, k, good)).into_iter().filter_map(|(a, b, q)| Some(crate::edges::Reaches { from: Some(a), to: b, q, p0: town_at(r, cen, a)?, p1: town_at(r, cen, b)? })).collect()
}

/// The same for the migration's arcs: between towns, and from the sea to a port.
pub fn reached_moves(r: &Replay, cen: &[(f32, f32)], k: usize) -> Vec<crate::edges::Reaches> {
    let all = moves(r, k);
    let between = people_drawn(&all);
    let mut out: Vec<crate::edges::Reaches> = between.into_iter().filter_map(|(a, b, q)| Some(crate::edges::Reaches { from: Some(a), to: b, q, p0: town_at(r, cen, a)?, p1: town_at(r, cen, b)? })).collect();
    out.extend(all.iter().filter(|m| m.0.is_none()).filter_map(|&(_, b, q)| Some(crate::edges::Reaches { from: None, to: b, q, p0: offshore(r, cen, b)?, p1: town_at(r, cen, b)? })));
    out
}

/// A town's square on the map.
fn town_at(r: &Replay, cen: &[(f32, f32)], t: usize) -> Option<Vec2> {
    r.header.towns.get(t).and_then(|tw| cen.get(tw.node)).map(|&(x, z)| Vec2::new(x, z))
}

/// Who moved from town to town in year `k`, a pair at a time (the largest, those the record
/// keeps), and the settlers by sea to each port, from no town (`None`).
pub fn moves(r: &Replay, k: usize) -> Vec<(Option<usize>, usize, f32)> {
    let sea = isostate_core::record::FROM_SEA;
    r.holds.moves.get(k).into_iter().flatten().filter(|m| m.1 != sea).map(|&(a, b, q)| ((a != sea).then_some(a as usize), b as usize, q)).collect()
}

/// Who moved between each pair of towns in year `k`, net: the two ways of a pair set against
/// each other, from the town that lost people to the one that gained them, largest first.
pub fn net_moves(all: &[(Option<usize>, usize, f32)]) -> Vec<(usize, usize, f32)> {
    let mut pairs: std::collections::BTreeMap<(usize, usize), f32> = Default::default();
    for &(a, b, q) in all {
        let Some(a) = a else { continue };
        if a == b {
            continue;
        }
        // (kept as low to high, the way from the lower town counted up)
        let (key, sign) = if a < b { ((a, b), 1.0) } else { ((b, a), -1.0) };
        *pairs.entry(key).or_default() += sign * q;
    }
    let mut out: Vec<(usize, usize, f32)> = pairs.into_iter().filter(|(_, q)| q.abs() > 0.0).map(|((a, b), q)| if q > 0.0 { (a, b, q) } else { (b, a, -q) }).collect();
    out.sort_by(|x, y| y.2.total_cmp(&x.2).then((x.0, x.1).cmp(&(y.0, y.1))));
    out
}

/// The people's arcs drawn between towns of a year's moves: the largest net moves, until they
/// carry `PEOPLE_SHARE` of the year's net moves between towns, `PEOPLE_MOST` at most, smallest first.
pub fn people_drawn(all: &[(Option<usize>, usize, f32)]) -> Vec<(usize, usize, f32)> {
    let net = net_moves(all);
    let sum: f32 = net.iter().map(|m| m.2).sum();
    let mut out = Vec::new();
    let mut carried = 0.0;
    for m in net.into_iter().take(PEOPLE_MOST) {
        if carried >= sum * PEOPLE_SHARE {
            break;
        }
        carried += m.2;
        out.push(m);
    }
    out.reverse();
    out
}

/// Each town's ring of year `k`'s migration: what it gained or lost in all the moves the record
/// keeps, the settlers by sea among them, as (town, width in pixels, gained). The greatest is
/// `RING_MAX` wide, and a town that gained or lost under a fortieth of that is left without.
pub fn rings(r: &Replay, k: usize) -> Vec<(usize, f32, bool)> {
    let mut by: std::collections::BTreeMap<usize, f32> = Default::default();
    for (a, b, q) in moves(r, k) {
        *by.entry(b).or_default() += q;
        if let Some(a) = a {
            *by.entry(a).or_default() -= q;
        }
    }
    let top = by.values().map(|v| v.abs()).fold(0.0f32, f32::max);
    if top <= 0.0 {
        return Vec::new();
    }
    by.into_iter().filter(|(_, v)| v.abs() >= top * FAINT).map(|(t, v)| (t, (RING_MAX * (v.abs() / top).sqrt()).max(RING_LEAST), v > 0.0)).collect()
}

/// All who moved from town to town in year `k`, the small moves with the large.
pub fn all_moved(r: &Replay, k: usize) -> f32 {
    let sea = isostate_core::record::FROM_SEA;
    r.holds.moves.get(k).into_iter().flatten().filter(|m| m.0 == sea && m.1 == sea).map(|m| m.2).sum()
}

/// How far out to sea a settlers' arc begins, in squares.
const OFFSHORE: f32 = 22.0;

/// Where the settlers to a port come from: the open sea off it, the way most of the water within
/// a dozen squares of it lies.
pub fn offshore(r: &Replay, cen: &[(f32, f32)], t: usize) -> Option<Vec2> {
    let node = r.header.towns.get(t)?.node;
    let (x0, y0) = ((node % r.w) as i32, (node / r.w) as i32);
    let mut dir = Vec2::ZERO;
    for dy in -12..=12 {
        for dx in -12..=12 {
            let (x, y) = (x0 + dx, y0 + dy);
            if (dx == 0 && dy == 0) || x < 0 || y < 0 || x >= r.w as i32 || y >= r.h as i32 || dx * dx + dy * dy > 144 {
                continue;
            }
            if !crate::overlay::land(r, y as usize * r.w + x as usize) {
                dir += Vec2::new(dx as f32, dy as f32).normalize();
            }
        }
    }
    let at = town_at(r, cen, t)?;
    // (a port on no open water within reach takes its settlers from the north, the sea's side of a map drawn with the sea above)
    let dir = if dir.length() > 1e-3 { dir.normalize() } else { Vec2::new(0.0, -1.0) };
    Some(at + dir * OFFSHORE)
}

/// The figure the widest migration arc of year `k` stands for: its largest arc, between towns
/// or from the sea, rounded up to a round figure. None in a year nobody moved.
pub fn people_hi(r: &Replay, k: usize) -> Option<f32> {
    let all = moves(r, k);
    let top = people_drawn(&all).iter().map(|m| m.2).chain(all.iter().filter(|m| m.0.is_none()).map(|m| m.2)).fold(0.0f32, f32::max);
    (top > 0.0).then(|| crate::overlay::round_up(top))
}

/// The migration's arcs of year `k`: the largest net moves between towns (`people_drawn`), and
/// every port's settlers from the sea, as many pixels wide as the legend says at the view's
/// middle (`px` world units to a pixel), on the trade's scale of widths.
pub fn lay_moves(r: &Replay, g: &world::Ground, cen: &[(f32, f32)], k: usize, eye: &Eye) -> Builder {
    let mut b = Builder::default();
    let Some(hi) = people_hi(r, k) else { return b };
    let all = moves(r, k);
    let between = people_drawn(&all);
    let mut arcs: Vec<(Vec2, Vec2, f32, [f32; 4])> = between.into_iter().filter_map(|(a, b, q)| Some((town_at(r, cen, a)?, town_at(r, cen, b)?, q, PEOPLE_INK))).collect();
    arcs.extend(all.iter().filter(|m| m.0.is_none()).filter_map(|&(_, b, q)| Some((offshore(r, cen, b)?, town_at(r, cen, b)?, q, SAIL_INK))));
    arcs.sort_by(|x, y| x.2.total_cmp(&y.2));
    for (i, (p0, p1, q, ink)) in arcs.into_iter().enumerate() {
        let w0 = LINE_MAX * q / hi;
        ribbon(&mut b, g, &bowed(p0, p1), eye, |t| (w0 * (1.0 - (1.0 - ARRIVES) * t)).max(LINE_LEAST), ink, i);
    }
    b
}

/// The arcs' entity.
#[derive(Component)]
struct Arcs;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(Update, draw.after(crate::overlay::paint));
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    // (no haze: a line far off is as dark as one near, as the key says)
    let mat = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, fog_enabled: false, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() });
    commands.spawn((Mesh3d(meshes.add(meshkit::into_mesh(Builder::default()))), MeshMaterial3d(mat), Transform::default(), Visibility::Hidden, bevy::light::NotShadowCaster, bevy::camera::visibility::NoFrustumCulling, Arcs));
}

/// The arcs laid again when the year, the good, the run or the camera's step changes, while the
/// Flows row holds the trade; hidden otherwise. A year's arcs are a few hundred at most, laid
/// here in well under a millisecond.
#[allow(clippy::too_many_arguments)]
fn draw(
    ov: Res<MapOverlay>,
    tl: Res<crate::Timeline>,
    data: Res<Data>,
    orbit: Res<crate::Orbit>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut q: Query<(&Mesh3d, &mut Visibility), With<Arcs>>,
    mut drawn: Local<Option<(usize, usize, usize, i32)>>,
    mut ways_of: Local<Option<((usize, usize, usize), Vec<((usize, usize), Option<Vec<usize>>)>)>>,
    cams: Query<(&Camera, &GlobalTransform, &Projection), With<crate::MainCam>>,
    mut last_eye: Local<Option<Eye>>,
    mut reach: ResMut<crate::edges::Reach>,
) {
    let _frames = crate::frames::span(crate::frames::Sys::MapView);
    let Ok((mesh, mut vis)) = q.single_mut() else { return };
    let flows = ov.stack.get(Row::Flows);
    if flows != Some(M::TRADE) && flows != Some(M::MIGRATION) {
        vis.set_if_neq(Visibility::Hidden);
        *drawn = None;
        if !reach.0.is_empty() {
            reach.0.clear();
        }
        return;
    }
    let r = &data.r;
    let k = (tl.t.floor() as usize).min(r.ny - 1);
    // the lines are as wide in pixels as the legend says: laid again when the eye has moved a
    // fortieth of its distance
    let Some(eye) = cams.iter().next().map(|(cam, at, proj)| Eye { at: at.translation(), per: crate::tree_fade::pixel_per_cell(crate::tree_fade::fov_of(proj), cam.logical_viewport_size().map_or(1000.0, |s| s.y)) }) else { return };
    let moved = last_eye.is_none_or(|e: Eye| (e.at - eye.at).length() > 0.025 * orbit.dist.max(1.0));
    if moved {
        *last_eye = Some(eye);
    }
    let eye = last_eye.unwrap_or(eye);
    let step = (eye.at * 1000.0).as_ivec3().x ^ (eye.at * 1000.0).as_ivec3().z.rotate_left(16) ^ (eye.at * 1000.0).as_ivec3().y.rotate_left(8);
    // (the good is no matter to the migration; usize::MAX stands for it)
    let key = (k, if flows == Some(M::TRADE) { ov.good } else { usize::MAX }, r.filled, step);
    if *drawn != Some(key) {
        *drawn = Some(key);
        if flows == Some(M::TRADE) && ways_of.as_ref().map(|w| w.0) != Some((k, ov.good, r.filled)) {
            *ways_of = Some(((k, ov.good, r.filled), ways(r, k, ov.good)));
        }
        if let Some(mut m) = meshes.get_mut(&mesh.0) {
            *m = meshkit::into_mesh(if flows == Some(M::TRADE) { lay(r, &data.g, &data.cen, k, ov.good, &eye, ways_of.as_ref().map_or(&[], |w| &w.1)) } else { lay_moves(r, &data.g, &data.cen, k, &eye) });
        }
        reach.0 = if flows == Some(M::TRADE) { reached(r, &data.cen, k, ov.good) } else { reached_moves(r, &data.cen, k) };
    }
    vis.set_if_neq(Visibility::Inherited);
}

/// The works and pits of year `k` as the Firms row draws them: each square of the map that holds
/// any, with what they can make in a year at their goods' first prices and the colour of the
/// greatest's goods group.
pub fn works_and_pits(r: &Replay, k: usize) -> Vec<(usize, f32, [u8; 3])> {
    let year = r.y0 + k as i32;
    let price = |g: usize| r.header.goods.get(g).and_then(|g| g.price).filter(|p| *p > 0.0).unwrap_or(1.0) as f64;
    let colour = |g: usize| {
        let c = r.goods.of_real(g).map(|b| crate::goods_list::group_colour(&r.goods.key, r.goods.key.group_of[b])).unwrap_or(Color::srgb(0.4, 0.35, 0.3));
        let s = c.to_srgba();
        [(s.red * 255.0) as u8, (s.green * 255.0) as u8, (s.blue * 255.0) as u8]
    };
    // by square: the sum, and the greatest with its good
    let mut by: std::collections::BTreeMap<usize, (f64, f64, usize)> = std::collections::BTreeMap::new();
    let mut add = |c: usize, v: f64, g: usize| {
        let e = by.entry(c).or_insert((0.0, 0.0, g));
        e.0 += v;
        if v > e.1 {
            (e.1, e.2) = (v, g);
        }
    };
    for (f, firm) in r.header.firms.iter().enumerate() {
        let (Some(&first), Some(&len), Some(&off)) = (r.firm_first.get(f), r.firm_len.get(f), r.firm_off.get(f)) else { continue };
        if (k as i32) < first || k as i32 >= first + len {
            continue;
        }
        let Some(&cap) = r.firm_k.get(off.max(0) as usize + (k as i32 - first) as usize) else { continue };
        let Some(g) = r.header.methods.get(firm.method).map(|m| m.out) else { continue };
        if cap > 0.0 {
            add(firm.cell, cap as f64 * price(g), g);
        }
    }
    for w in r.workings.get(k).into_iter().flatten().filter(|w| w.opened > 0 && w.opened <= year && w.out > 0.0) {
        let Some(g) = r.holds.sectors.iter().find(|s| s.class == w.class).map(|s| s.good) else { continue };
        add(w.cell as usize, w.out as f64 * price(g), g);
    }
    by.into_iter().map(|(c, (v, _, g))| (c, v as f32, colour(g))).collect()
}
