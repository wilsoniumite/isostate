//! Rivers, roads and railways as ribbons over the terrain. The rivers are
//! made in rivers.rs and the railways in rails.rs; the roads are draped here.
//!
//! A road between two cells is drawn between the two cells' middles
//! (`centres`), straight in plan, or round the meanders its straight line
//! cuts and, on the new land, round a lake or a tideway (`route`); and
//! everything that goes with it is read from here: the ribbon on the ground
//! (`way_line`), the bridges where it crosses a river (`road_bridges`), the
//! causeway where it runs over drowned ground (`causeways`), and the surface
//! a cart rides along it, which is whichever of those is on top (`driven`).

use bevy::math::{Vec2, Vec3};
use isostate_gen::bridge::{RoadBridge, RoadFord};
use isostate_gen::houses::Detail;

use crate::look::Look;
use crate::meshkit::Builder;
use crate::replay::{Crossed, Replay};
use crate::world::{self, Ground};

/// Cell centres with a little jitter, shared by every line on the map: where
/// a cell's roads meet, its town has its market square and its railway
/// passes. On the new land a land cell's is moved onto the nearest dry and
/// level spot of the cell (newland/middles.rs): the water there is where the
/// core put it, and the old island's middle is as often as not in it. On the
/// old island they are where they always were.
pub fn centres(r: &Replay) -> Vec<(f32, f32)> {
    if let Some(land) = &r.land {
        return land.middles(&r.terrain).to_vec();
    }
    (0..r.n)
        .map(|c| {
            let (x, y) = ((c % r.w) as f32, (c / r.w) as f32);
            (
                x + 0.5 + 0.36 * (world::hash2(c as i32, 11, 1) - 0.5),
                y + 0.5 + 0.36 * (world::hash2(c as i32, 13, 2) - 0.5),
            )
        })
        .collect()
}

fn drape(g: &Ground, pts2: &[(f32, f32)], lift: f32) -> Vec<Vec3> {
    // resample so the ribbon follows the ground closely
    let mut out = Vec::new();
    for w in pts2.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let n = ((len / 0.08).ceil() as usize).max(1);
        for i in 0..n {
            let t = i as f32 / n as f32;
            let (x, z) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            out.push(Vec3::new(x, world::height_at(g, x, z).max(0.0) + lift, z));
        }
    }
    if let Some(&(x, z)) = pts2.last() {
        out.push(Vec3::new(x, world::height_at(g, x, z).max(0.0) + lift, z));
    }
    out
}

/// How far above the ground a road's ribbon lies (never below the sea's surface).
pub const ROAD_LIFT: f32 = 0.01;
/// The top of a causeway, over drowned ground.
pub const CAUSEWAY_TOP: f32 = 0.016;

/// How wide a road's ribbon is: a main road (level 3), a lesser one, or a path (`PATH`).
pub fn road_width(lv: u8) -> f32 {
    match lv {
        3 => 0.034,
        PATH => 0.009,
        _ => 0.022,
    }
}

/// The level `drawn_links` gives a link that is drawn as a path: too little goes along it for a
/// road, so it is a thin trodden line with no carts, seen only from near (`PATHS_FROM`).
pub const PATH: u8 = 1;
/// What a link must carry by cart in a year, on average over the last `LOOK_BACK` years, to be
/// drawn as a road, and as a path; one that carries less is not drawn at all (Stella, 21 December
/// 2026: "make the roads taking least traffic to be invisible, and then have some bucket be
/// smaller than current roads and have no carts possible on them"). In the goods' units of weight,
/// as the Traffic view has them. The two are the loads at which the core first treads a track and
/// last makes a road good (`road_thresholds`), and were kept because the pictures at them read best
/// (docs/rules/courses.md).
pub const ROAD_CARRIES: f32 = 40_000.0;
pub const PATH_CARRIES: f32 = 1_500.0;
/// And what one drawn so must carry to stay so: half as much, so that a link whose load goes up
/// and down about a bound does not come and go with it (`stays`). Picked by hand.
pub const ROAD_KEEPS: f32 = 0.5 * ROAD_CARRIES;
pub const PATH_KEEPS: f32 = 0.5 * PATH_CARRIES;
/// Over how many years a link's traffic is averaged, so that a road does not come and go with one
/// year's harvest.
pub const LOOK_BACK: usize = 5;
/// From how far off the camera no longer draws the paths, in cells from where it looks: where a
/// path is 0.8 of a pixel wide on a screen 1080 high (1.6 at 2160), a faint line about to break up.
pub const PATHS_FROM: f32 = 22.0;

/// What the link between neighbouring cells `c` and `m` carried by cart a year, on average over
/// the `LOOK_BACK` years to year `k`: the Traffic view's own reading. (A link keeps the one mode
/// that carried most, so a road whose loads went by the railway beside it counts as carrying none.)
pub fn carted(r: &Replay, k: usize, c: usize, m: usize) -> f32 {
    let Some((o, s)) = isostate_core::traffic::link(r.w, c.min(m), c.max(m)) else { return 0.0 };
    let from = (k + 1).saturating_sub(LOOK_BACK);
    let sum: f32 = (from..=k).filter(|&y| r.traffic.mode(r.n, y, o, s) == isostate_core::traffic::CART).map(|y| r.traffic.weight(r.n, y, o, s)).sum();
    sum / (k + 1 - from) as f32
}

/// Whether the link carries `from` a year by year `k` (`carted`), or carried it once and has never
/// since fallen under `keeps`: read back from year `k`, so that any year asked for says the same.
fn stays(r: &Replay, k: usize, c: usize, m: usize, from: f32, keeps: f32) -> bool {
    for y in (0..=k).rev() {
        let carries = carted(r, y, c, m);
        if carries >= from || carries < keeps {
            return carries >= from;
        }
    }
    false
}

/// Whether the picture before the ways' second stage left the road between
/// two cells' middles out: on the new land, where a tenth of a cell of its
/// straight line or more (200 m) lay under standing water (a lake or the
/// tide), looked at every fortieth of a cell. Every road is in the picture
/// now (`route` takes it round the water, or over it on a causeway); this is
/// kept for the roads' check (`ISOSTATE_ROADS`), to count what was left out.
pub fn was_left_out(g: &Ground, a: Vec2, b: Vec2) -> bool {
    if g.laid.is_none() {
        return false;
    }
    let n = ((a.distance(b) / 0.025).ceil() as usize).max(1);
    let under = (0..=n).filter(|&i| {
        let p = a.lerp(b, i as f32 / n as f32);
        world::height_at(g, p.x, p.y) < 0.0
    });
    under.count() >= 4
}

/// The middle line of the ribbon of the road from `a` to `b` (two cells'
/// middles), as it is drawn: straight in plan, and at the ground's height
/// plus `ROAD_LIFT` every 0.08 cells or less, straight from one point to the next.
pub fn road_line(g: &Ground, a: (f32, f32), b: (f32, f32)) -> Vec<Vec3> {
    drape(g, &[a, b], ROAD_LIFT)
}

/// How far from a river's water a road going round a meander keeps, in
/// cells (some 20 m), beyond half its own width.
const BANK_GAP: f32 = 0.01;

/// A road's way between two cells' middles, as it is drawn (`route`).
#[derive(Clone, Debug)]
pub struct Way {
    /// the way in plan, from the one middle to the other
    pub pts: Vec<Vec2>,
    /// where it crosses water: the point on the river's middle line, the
    /// river's direction there, its half width, its water level, and the way
    /// the road runs across it
    pub crossings: Vec<(Vec2, Vec2, f32, f32, Vec2)>,
    /// what it does about standing water (a lake or the tide) on its line
    pub water: OnWater,
    /// the longest stretch of standing water it is carried over on a causeway,
    /// in cells: what the builders of the year it is drawn in had made
    /// (`water_span`); a longer stretch is a ferry's (`ferries`). No limit
    /// for a way drawn without a year.
    pub span: f32,
}

impl Way {
    /// Whether the way is the straight line between the two middles.
    pub fn straight(&self) -> bool {
        self.pts.len() == 2
    }
}

/// What a road's way does about standing water, a lake or the tide, on the
/// line it would otherwise take (the new land only).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OnWater {
    /// there is none on its line
    #[default]
    None,
    /// it goes round on dry ground, along the shore
    Round,
    /// it cannot get round inside its cells without crossing water the run
    /// keeps no crossing for, and is carried over on a causeway: the
    /// simulation carries a road over water no rule of its own has priced
    /// (docs/rules/crossings.md, "Lakes and tideways")
    Causeway,
}

/// The ways found round standing water, kept by the two middles (as bits)
/// and whether the run keeps its crossings (`Ground::detours`).
#[derive(Default)]
#[allow(clippy::type_complexity)]
pub struct Detours(std::sync::Mutex<std::collections::HashMap<(u32, u32, u32, u32, bool), Way>>);

impl Detours {
    /// Forget every way found, so that the next are found afresh (for timing them).
    pub fn forget(&self) {
        if let Ok(mut m) = self.0.lock() {
            m.clear();
        }
    }
}

/// The way of the road from `a` to `b` (two cells' middles). Straight, as
/// every road was drawn before the crossings; and so on a run that keeps no
/// crossings (`round` false: the old island, or the rule off). With `round`,
/// where its straight line cuts the same river an even number of times, it
/// keeps to its bank and goes round the meander, along the water's edge;
/// where it cuts it an odd number of times, it goes round to the middle of
/// those points, crosses there once, straight over, and goes round on the
/// far bank. This is the core's way (`crossings::links_for`, "going round"),
/// which finds the same points: a drawn road crosses a drawn river only where
/// the simulation has a bridge or a ford.
///
/// On the new land the way then keeps off standing water, a lake or the tide
/// (`round_water`): where its line runs over some, it goes round on dry
/// ground inside its two cells (or the cells beside them), along the shore,
/// and where it cannot, it crosses on a causeway. What it finds is kept in
/// `Ground::detours`, since finding it takes a few milliseconds.
pub fn route(g: &Ground, a: Vec2, b: Vec2, round: bool) -> Way {
    let way = route_rivers(g, a, b, round);
    if g.laid.is_none() || !standing_on(g, &way.pts) {
        return way;
    }
    let key = (a.x.to_bits(), a.y.to_bits(), b.x.to_bits(), b.y.to_bits(), round);
    if let Some(kept) = g.detours.0.lock().ok().and_then(|m| m.get(&key).cloned()) {
        return kept;
    }
    let found = round_water(g, a, b, way);
    if let Ok(mut m) = g.detours.0.lock() {
        m.insert(key, found.clone());
    }
    found
}

/// How finely a way is looked along for standing water, in cells (as the
/// picture before looked along a link to leave it out).
const LOOK: f32 = 0.025;

/// Whether any of a line of points stands in a lake or the tide, looked at every `LOOK`.
fn standing_on(g: &Ground, pts: &[Vec2]) -> bool {
    standing_every(g, pts, LOOK)
}

/// Whether any of a line of points stands in a lake or the tide, looked at every `step`.
fn standing_every(g: &Ground, pts: &[Vec2], step: f32) -> bool {
    pts.windows(2).any(|w| {
        let n = ((w[0].distance(w[1]) / step).ceil() as usize).max(1);
        (0..=n).any(|i| {
            let p = w[0].lerp(w[1], i as f32 / n as f32);
            world::height_at(g, p.x, p.y) < 0.0
        })
    })
}

/// How high ground must stand for a way to go over it with no causeway
/// under it (the causeway's own test, `causeway_runs`).
const DRY: f32 = 0.004;
/// The squares of the grid a way round water is looked for on, a cell's side
/// divided (some 60 m).
const GRID: usize = 32;
/// What a step over water costs a way going round, against one over dry
/// ground: it goes round wherever the cells give it ground to, and over the
/// water only where they do not.
const OVER_WATER: f32 = 30.0;
/// What a step in a cell beside the two the road joins costs, against one in
/// them: a third cell is used where the shore asks for it.
const THIRD_CELL: f32 = 1.25;
/// What a step onto a point beside the water (a grid's square from it) or on
/// the beach (below `BEACH`) costs, against one further back: the way keeps
/// a field's breadth back from the shore where it can, and runs along the
/// water's edge where it must.
const SHORE: f32 = 4.0;
/// The top of the beach the ground is painted with, in the viewer's height.
const BEACH: f32 = 0.022;
/// How much dry ground a way drawn straight between two of its points keeps
/// on either hand of its middle line, in cells (40 m: a main road's ribbon
/// is 0.034 wide).
const CLEAR: f32 = 0.02;

/// `route` on the new land, for a way whose line runs over standing water:
/// each stretch of it over the water is replaced by the cheapest way between
/// the dry ground before and after it (`shore_way`), over a grid of the
/// cells the road joins and, for two cells side by side, the cells beside
/// them. The way never crosses a river there that its line did not cross,
/// so a drawn road still crosses a river only where the simulation has a
/// crossing; where nothing dry is left, it goes over the water by the
/// shortest crossing it can find, on a causeway.
fn round_water(g: &Ground, a: Vec2, b: Vec2, way: Way) -> Way {
    // the way, looked along every LOOK: each point, and whether it is one of the way's own
    let mut look: Vec<(Vec2, bool, bool)> = Vec::new();
    for w in way.pts.windows(2) {
        let n = ((w[0].distance(w[1]) / LOOK).ceil() as usize).max(1);
        for i in 0..n {
            let p = w[0].lerp(w[1], i as f32 / n as f32);
            look.push((p, i == 0, world::height_at(g, p.x, p.y) < 0.0));
        }
    }
    let last = *way.pts.last().unwrap();
    look.push((last, true, world::height_at(g, last.x, last.y) < 0.0));
    // the stretches over water, as the points of dry ground either side (two closer than a tenth of a cell are one)
    let mut stretches: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < look.len() {
        if !look[i].2 {
            i += 1;
            continue;
        }
        let mut j = i;
        while j + 1 < look.len() && look[j + 1].2 {
            j += 1;
        }
        let (from, to) = (i.saturating_sub(1), (j + 1).min(look.len() - 1));
        match stretches.last_mut() {
            Some(s) if from <= s.1 + 4 => s.1 = to,
            _ => stretches.push((from, to)),
        }
        i = j + 1;
    }
    let area = Area::of(g, a, b);
    let mut pts = Vec::new();
    let mut wet = false;
    let mut next = 0;
    for (from, to) in stretches {
        pts.extend(look[next..from].iter().filter(|l| l.1).map(|l| l.0));
        let (p, q) = (look[from].0, look[to].0);
        pts.push(p);
        match area.shore_way(g, p, q) {
            Some((inner, over)) => {
                pts.extend(inner);
                wet |= over;
            }
            None => wet = true,
        }
        pts.push(q);
        next = to + 1;
    }
    pts.extend(look[next..].iter().filter(|l| l.1).map(|l| l.0));
    pts.dedup_by(|x, y| x.distance(*y) < 1e-6);
    // where the way turns back on itself (where it leaves its line for the grid's nearest
    // point), it goes straight on, so long as that keeps out of standing water and crosses no river
    let mut i = 1;
    while i + 1 < pts.len() {
        let (u, v, w) = (pts[i - 1], pts[i], pts[i + 1]);
        let back = (v - u).normalize_or(Vec2::X).dot((w - v).normalize_or(Vec2::X)) < 0.0;
        if back && !standing_every(g, &[u, w], 0.01) && crate::rivers::crossing_points(&g.rivers, &g.water, u, w).is_empty() {
            pts.remove(i);
            i = i.saturating_sub(1).max(1);
        } else {
            i += 1;
        }
    }
    // (a point found again after going round water is still the way's end)
    if pts.len() < 2 {
        pts = vec![a, b];
    }
    // it crosses water on a causeway if any of it still stands in water, looked at as closely as the check looks
    let wet = wet && standing_every(g, &pts, 0.01);
    Way { pts, crossings: way.crossings, water: if wet { OnWater::Causeway } else { OnWater::Round }, span: way.span }
}

/// The grid a way round water is looked for on: the cells the road joins and,
/// for two cells side by side, the cells beside them on either hand.
struct Area {
    /// the corner of the grid, and its size in points
    x0: f32,
    y0: f32,
    nx: usize,
    ny: usize,
    /// the two cells the road joins (and, on a diagonal, the two its line passes between), as the box of them
    own: (usize, usize, usize, usize),
}

impl Area {
    fn of(g: &Ground, a: Vec2, b: Vec2) -> Area {
        let (ax, ay, bx, by) = (a.x.floor() as isize, a.y.floor() as isize, b.x.floor() as isize, b.y.floor() as isize);
        let (mut x0, mut x1, mut y0, mut y1) = (ax.min(bx), ax.max(bx), ay.min(by), ay.max(by));
        let own = (x0.max(0) as usize, x1.max(0) as usize, y0.max(0) as usize, y1.max(0) as usize);
        if ay == by {
            (y0, y1) = (y0 - 1, y1 + 1);
        }
        if ax == bx {
            (x0, x1) = (x0 - 1, x1 + 1);
        }
        let (x0, x1) = (x0.max(0), x1.min(g.w as isize - 1));
        let (y0, y1) = (y0.max(0), y1.min(g.h as isize - 1));
        Area { x0: x0 as f32, y0: y0 as f32, nx: (x1 - x0 + 1) as usize * GRID + 1, ny: (y1 - y0 + 1) as usize * GRID + 1, own }
    }

    fn at(&self, i: usize) -> Vec2 {
        Vec2::new(self.x0 + (i % self.nx) as f32 / GRID as f32, self.y0 + (i / self.nx) as f32 / GRID as f32)
    }

    fn nearest(&self, p: Vec2) -> usize {
        let i = (((p.x - self.x0) * GRID as f32).round().max(0.0) as usize).min(self.nx - 1);
        let j = (((p.y - self.y0) * GRID as f32).round().max(0.0) as usize).min(self.ny - 1);
        j * self.nx + i
    }

    /// The way from `p` to `q`, two points of dry ground either side of
    /// water: the points between, and whether it still goes over water. The
    /// cheapest way over the grid's points, a step costing its length, times
    /// `OVER_WATER` where it ends in water and `THIRD_CELL` outside the two
    /// cells, and never across a river's line; then drawn straight from
    /// point to point wherever the straight line keeps as dry, so that it
    /// follows the shore and no grid. None if no way is found at all.
    fn shore_way(&self, g: &Ground, p: Vec2, q: Vec2) -> Option<(Vec<Vec2>, bool)> {
        use std::cmp::Reverse;
        let n = self.nx * self.ny;
        let step = 1.0 / GRID as f32;
        let hi = Vec2::new(self.x0 + (self.nx - 1) as f32 * step, self.y0 + (self.ny - 1) as f32 * step);
        let rivers = crate::rivers::lengths_in(&g.rivers, &g.water, Vec2::new(self.x0, self.y0), hi);
        let heights: Vec<f32> = (0..n).map(|i| {
            let s = self.at(i);
            world::height_at(g, s.x, s.y)
        }).collect();
        let wet: Vec<bool> = heights.iter().map(|&h| h < DRY).collect();
        // the dry points on the beach or beside the water
        let shore: Vec<bool> = (0..n).map(|i| {
            let (x, y) = ((i % self.nx) as isize, (i / self.nx) as isize);
            !wet[i] && (heights[i] < BEACH || (-1..=1isize).any(|dy| (-1..=1isize).any(|dx| {
                let (u, v) = (x + dx, y + dy);
                u >= 0 && v >= 0 && (u as usize) < self.nx && (v as usize) < self.ny && wet[v as usize * self.nx + u as usize]
            })))
        }).collect();
        // the points near a river's line, whose steps are looked at for crossing it
        let mut near = vec![false; n];
        for &(r0, r1, half) in &rivers {
            let reach = half + 1.5 * step;
            let (lo, top) = (r0.min(r1) - Vec2::splat(reach), r0.max(r1) + Vec2::splat(reach));
            let (i0, j0) = (((lo.x - self.x0) * GRID as f32).floor().max(0.0) as usize, ((lo.y - self.y0) * GRID as f32).floor().max(0.0) as usize);
            let (i1, j1) = ((((top.x - self.x0) * GRID as f32).ceil().max(0.0) as usize).min(self.nx - 1), (((top.y - self.y0) * GRID as f32).ceil().max(0.0) as usize).min(self.ny - 1));
            for j in j0..=j1 {
                for i in i0..=i1 {
                    near[j * self.nx + i] = true;
                }
            }
        }
        let crosses_river = |u: Vec2, v: Vec2| rivers.iter().any(|&(r0, r1, _)| meets(u, v, r0, r1));
        let third = |s: Vec2| {
            let (cx, cy) = (s.x.floor().max(0.0) as usize, s.y.floor().max(0.0) as usize);
            !(self.own.0..=self.own.1).contains(&cx) || !(self.own.2..=self.own.3).contains(&cy)
        };
        let (start, goal) = (self.nearest(p), self.nearest(q));
        let goal_at = self.at(goal);
        let mut cost = vec![f32::MAX; n];
        let mut came = vec![usize::MAX; n];
        let mut heap = std::collections::BinaryHeap::new();
        cost[start] = 0.0;
        heap.push((Reverse(self.at(start).distance(goal_at).to_bits()), start));
        while let Some((_, u)) = heap.pop() {
            if u == goal {
                break;
            }
            let (ui, uj) = ((u % self.nx) as isize, (u / self.nx) as isize);
            let at_u = self.at(u);
            for (di, dj) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (vi, vj) = (ui + di, uj + dj);
                if vi < 0 || vj < 0 || vi as usize >= self.nx || vj as usize >= self.ny {
                    continue;
                }
                let v = vj as usize * self.nx + vi as usize;
                let at_v = self.at(v);
                if (near[u] || near[v]) && crosses_river(at_u, at_v) {
                    continue;
                }
                let len = if di != 0 && dj != 0 { std::f32::consts::SQRT_2 * step } else { step };
                let c = cost[u] + len * if wet[v] { OVER_WATER } else if shore[v] { SHORE } else { 1.0 } * if third(at_v) { THIRD_CELL } else { 1.0 };
                if c < cost[v] {
                    cost[v] = c;
                    came[v] = u;
                    // (costs are never below nought, so their bits order as they do)
                    heap.push((Reverse((c + at_v.distance(goal_at)).to_bits()), v));
                }
            }
        }
        if cost[goal] == f32::MAX {
            return None;
        }
        let mut path = vec![goal];
        while *path.last().unwrap() != start {
            path.push(came[*path.last().unwrap()]);
        }
        path.reverse();
        // the points, from p to q, and whether each is in water
        let mut way: Vec<(Vec2, bool)> = vec![(p, false)];
        way.extend(path.iter().map(|&i| (self.at(i), wet[i])));
        way.push((q, false));
        // straight wherever it keeps dry, with `CLEAR` of dry ground either hand, and off the
        // beach unless it is on the beach at either end already, and crosses no river; over water
        // straight from shore to shore
        let height = |t: Vec2| world::height_at(g, t.x, t.y);
        let dry_line = |u: Vec2, v: Vec2| {
            let k = ((u.distance(v) / 0.01).ceil() as usize).max(1);
            let side = (v - u).normalize_or(Vec2::X).perp() * CLEAR;
            let least = BEACH.min(height(u)).min(height(v));
            (0..=k).all(|i| {
                let s = u.lerp(v, i as f32 / k as f32);
                height(s) >= least && height(s + side) >= DRY && height(s - side) >= DRY
            }) && !crosses_river(u, v)
        };
        let mut out: Vec<Vec2> = Vec::new();
        let mut over = false;
        let mut i = 0;
        while i + 1 < way.len() {
            if way[i + 1].1 {
                // into the water: on to the first dry point after it
                let mut j = i + 1;
                while j + 1 < way.len() && way[j].1 {
                    j += 1;
                }
                over = true;
                if crosses_river(way[i].0, way[j].0) {
                    out.extend(way[i + 1..=j].iter().map(|w| w.0));
                } else {
                    out.push(way[j].0);
                }
                i = j;
                continue;
            }
            let mut j = i + 1;
            while j + 1 < way.len() && !way[j + 1].1 && dry_line(way[i].0, way[j + 1].0) {
                j += 1;
            }
            out.push(way[j].0);
            i = j;
        }
        // (the last is q, which the caller puts in)
        out.pop();
        Some((out, over))
    }
}

/// Whether the lengths from `a` to `b` and from `p` to `q` meet.
fn meets(a: Vec2, b: Vec2, p: Vec2, q: Vec2) -> bool {
    let (d, e) = (b - a, q - p);
    let den = d.perp_dot(e);
    if den.abs() < 1e-12 {
        return false;
    }
    let w = p - a;
    let (t, u) = (w.perp_dot(e) / den, w.perp_dot(d) / den);
    (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)
}

/// `route` before the water: round the meanders, as the crossings' stage drew it.
fn route_rivers(g: &Ground, a: Vec2, b: Vec2, round: bool) -> Way {
    use crate::rivers::River;
    let straight = || {
        let along = (b - a).normalize_or(Vec2::X);
        let crossings = crate::rivers::crossings(&g.rivers, &g.water, a, b).into_iter().map(|(at, river, half, level)| (at, river, half, level, along)).collect();
        Way { pts: vec![a, b], crossings, water: OnWater::None, span: f32::INFINITY }
    };
    if !round {
        return straight();
    }
    let found = crate::rivers::crossing_points(&g.rivers, &g.water, a, b);
    // by river, in order along the road
    let mut groups: Vec<(u32, Vec<(f32, u32, f32)>)> = Vec::new();
    for &(t, ri, i, u) in &found {
        match groups.iter_mut().find(|gr| gr.0 == ri) {
            Some(gr) => gr.1.push((t, i, u)),
            None => groups.push((ri, vec![(t, i, u)])),
        }
    }
    if groups.iter().all(|gr| gr.1.len() < 2) {
        return straight();
    }
    // a river's points along the road must not run among another's (then it is drawn straight)
    for (x, gx) in groups.iter().enumerate() {
        for gy in &groups[x + 1..] {
            let (x0, x1, y0, y1) = (gx.1[0].0, gx.1[gx.1.len() - 1].0, gy.1[0].0, gy.1[gy.1.len() - 1].0);
            if x0 <= y1 && y0 <= x1 {
                return straight();
            }
        }
    }
    let at = |rv: &River, s: f32| {
        let i = (s.floor() as usize).min(rv.pts.len() - 2);
        let u = s - i as f32;
        (rv.pts[i].lerp(rv.pts[i + 1], u), (rv.pts[i + 1] - rv.pts[i]).normalize_or(Vec2::X), rv.half[i] + (rv.half[i + 1] - rv.half[i]) * u, rv.level[i] + (rv.level[i + 1] - rv.level[i]) * u)
    };
    // the water's edge on one side (`side` 1 is the left of the way the river runs, -1 the right), and a little back
    let edge = |rv: &River, s: f32, side: f32| {
        let (p, dir, half, _) = at(rv, s);
        p + dir.perp() * side * (half + BANK_GAP)
    };
    // along the edge from s0 to s1, past every point of the river between
    let bank = |rv: &River, s0: f32, s1: f32, side: f32, out: &mut Vec<Vec2>| {
        out.push(edge(rv, s0, side));
        let (lo, hi) = (s0.min(s1), s0.max(s1));
        let mut inner: Vec<usize> = ((lo.floor() as usize + 1)..=(hi.ceil() as usize).min(rv.pts.len() - 1)).filter(|&i| (i as f32) > lo && (i as f32) < hi).collect();
        if s1 < s0 {
            inner.reverse();
        }
        for i in inner {
            let dir = (rv.pts[(i + 1).min(rv.pts.len() - 1)] - rv.pts[i.saturating_sub(1)]).normalize_or(Vec2::X);
            out.push(rv.pts[i] + dir.perp() * side * (rv.half[i] + BANK_GAP));
        }
        out.push(edge(rv, s1, side));
    };
    groups.sort_by(|x, y| x.1[0].0.total_cmp(&y.1[0].0));
    let mut pts = vec![a];
    let mut crossings = Vec::new();
    let line_along = (b - a).normalize_or(Vec2::X);
    for (ri, list) in &groups {
        let rv = &g.rivers[*ri as usize];
        let s: Vec<f32> = list.iter().map(|&(_, i, u)| i as f32 + u).collect();
        if list.len() == 1 {
            let (p, dir, half, level) = at(rv, s[0]);
            crossings.push((p, dir, half, level, line_along));
            continue;
        }
        // the bank the road comes from
        let (p, dir, _, _) = at(rv, s[0]);
        let from = *pts.last().unwrap();
        let near = if dir.perp_dot(from - p) >= 0.0 { 1.0 } else { -1.0 };
        let k = list.len();
        if k % 2 == 0 {
            bank(rv, s[0], s[k - 1], near, &mut pts);
        } else {
            let m = k / 2;
            bank(rv, s[0], s[m], near, &mut pts);
            let (p, dir, half, level) = at(rv, s[m]);
            let (here, there) = (edge(rv, s[m], near), edge(rv, s[m], -near));
            crossings.push((p, dir, half, level, (there - here).normalize_or(line_along)));
            bank(rv, s[m], s[k - 1], -near, &mut pts);
        }
    }
    pts.push(b);
    Way { pts, crossings, water: OnWater::None, span: f32::INFINITY }
}

/// How far a road's curve may leave its straight line where it crosses a
/// river to cross it square: at most this angle from the line (60 degrees),
/// so that a river running nearly along the road does not twist it into an S.
const SQUARE_MOST: f32 = 0.5;
/// How far past a bridge's ramp (`isostate_gen::bridge::APPROACH`, 0.02)
/// a road's curve runs straight on, so that a cart is square on the bridge
/// before it climbs.
const APPROACH_PAST: f32 = 0.03;

/// The way of the road from `a` to `b` (two cells' middles) as a smooth
/// curve (`road_course`): it leaves `a` along `da` and arrives at `b` along
/// `db` (both of length one), on the railways' curve (`course::Ends`).
/// Where the straight line crosses a river, the curve passes through the
/// same point, square to the water (or as near square as `SQUARE_MOST`
/// lets it), and it must cross every river exactly as often as the way
/// `route` draws does: a drawn road crosses a drawn river only where the
/// simulation has a bridge or a ford, and no more often. Where it would
/// not, or where `route` takes the road round a meander along the bank, the
/// way is `route`'s. On the new land it then keeps off standing water as
/// `route` does (`round_water`). (Drawn only for a run that keeps no
/// courses of its own: `road_course`.)
pub fn bent_route(g: &Ground, a: Vec2, b: Vec2, da: Vec2, db: Vec2, round: bool) -> Way {
    let straight = route_rivers(g, a, b, round);
    // (a way that goes round a meander, a lake or the tide keeps the way it had)
    if !straight.straight() || route(g, a, b, round).water != OnWater::None {
        return route(g, a, b, round);
    }
    let chord = (b - a).normalize_or(Vec2::X);
    // the points the curve passes through, in order along the road, with its direction at each
    let mut marks: Vec<(f32, Vec2, Vec2, f32)> = straight
        .crossings
        .iter()
        .map(|&(at, river, half, _, _)| {
            let mut square = river.perp();
            if square.dot(chord) < 0.0 {
                square = -square;
            }
            if square.dot(chord) < SQUARE_MOST {
                square = (square + chord).normalize_or(chord);
            }
            // straight across the bridge or the ford and its ramps, from bank to bank and a little past
            let reach = half / square.perp_dot(river).abs().max(0.34) + 0.0175 + APPROACH_PAST;
            ((at - a).dot(chord), at, square, reach)
        })
        .collect();
    marks.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut stops: Vec<(Vec2, Vec2)> = vec![(a, da)];
    for &(_, at, along, reach) in &marks {
        stops.push((at - along * reach, along));
        stops.push((at + along * reach, along));
    }
    stops.push((b, db));
    // (the straight lengths must leave room for the curve between them)
    if stops.windows(2).any(|w| (w[1].0 - w[0].0).dot(chord) < 0.03) {
        return route(g, a, b, round);
    }
    let mut pts: Vec<Vec2> = vec![a];
    for w in stops.windows(2) {
        let ends = crate::course::Ends { a: w[0].0, da: w[0].1, b: w[1].0, db: w[1].1 };
        let n = ((w[0].0.distance(w[1].0) / 0.04).ceil() as usize).max(4);
        pts.extend((1..=n).map(|i| ends.point(i as f32 / n as f32, 0.0)));
    }
    // it crosses each river as often as the straight line it is drawn for does, and only there
    let count = |pts: &[Vec2]| {
        let mut by: Vec<(u32, usize)> = Vec::new();
        for w in pts.windows(2) {
            for (_, ri, _, _) in crate::rivers::crossing_points(&g.rivers, &g.water, w[0], w[1]) {
                match by.iter_mut().find(|x| x.0 == ri) {
                    Some(x) => x.1 += 1,
                    None => by.push((ri, 1)),
                }
            }
        }
        by.sort_unstable();
        by
    };
    if count(&pts) != count(&[a, b]) {
        return route(g, a, b, round);
    }
    // each crossing as the straight line has it, crossed the way the curve runs there
    let crossings = straight.crossings.iter().map(|&(at, river, half, level, _)| (at, river, half, level, marks.iter().find(|m| m.1 == at).map_or(chord, |m| m.2))).collect();
    let way = Way { pts, crossings, water: OnWater::None, span: f32::INFINITY };
    if g.laid.is_none() || !standing_on(g, &way.pts) {
        return way;
    }
    round_water(g, a, b, way)
}

/// The way of a road drawn on the course the simulation keeps for it (the
/// core's courses.rs: from one place to the next, found over the ground and
/// pulled taut; `Worn::course`), through `pts` as they are drawn
/// (`road_course::eased`). It crosses a river wherever its line crosses one,
/// square or aslant as its line runs there, and stands over standing water,
/// on a causeway, only where its course does: the simulation's prices for
/// the water keep it off wherever there is ground to go round by.
pub fn kept_way(g: &Ground, pts: Vec<Vec2>) -> Way {
    let mut crossings = Vec::new();
    for w in pts.windows(2) {
        let along = (w[1] - w[0]).normalize_or(Vec2::X);
        crossings.extend(crate::rivers::crossings(&g.rivers, &g.water, w[0], w[1]).into_iter().map(|(at, river, half, level)| (at, river, half, level, along)));
    }
    let water = if g.laid.is_some() && standing_on(g, &pts) { OnWater::Causeway } else { OnWater::None };
    Way { pts, crossings, water, span: f32::INFINITY }
}

/// The road from a link's way as a cart drives it (`driven`), for any way.
pub fn driven_on(g: &Ground, way: &Way, main: bool, crossed: Crossed, round: bool) -> Vec<Vec3> {
    // (a straight way that a ferry may carry over water is read as it is, with its year's span)
    if way.straight() && way.span == f32::INFINITY {
        let (a, b) = (way.pts[0], way.pts[1]);
        return driven(g, (a.x, a.y), (b.x, b.y), main, crossed, round);
    }
    let bridges = if crossed == Crossed::Bridge { bridges_on(way, main, |_| Detail::Play) } else { Vec::new() };
    let fords = if crossed != Crossed::Bridge { fords_on(way, main, crossed) } else { Vec::new() };
    driven_round(g, way, &bridges, &fords)
}

/// The bridges on a link's way (`course`): one wherever it crosses a
/// river's middle line, each built at the level of detail `detail` gives
/// for its place. None where the run says the road crosses its water by a
/// ford or a ferry (`crossed`, from `Replay::crossed`: the core's
/// docs/rules/crossings.md).
pub fn bridges_of(way: &Way, main: bool, crossed: Crossed, detail: impl Fn(Vec2) -> Detail) -> Vec<RoadBridge> {
    if crossed != Crossed::Bridge {
        return Vec::new();
    }
    bridges_on(way, main, detail)
}

/// The fords (or a ferry's landings) on a link's way, where the run says it
/// crosses its water with no bridge: one wherever the way crosses a river's
/// middle line, reaching along the road as far as the water does.
pub fn fords_of(way: &Way, main: bool, crossed: Crossed) -> Vec<RoadFord> {
    if crossed == Crossed::Bridge {
        return Vec::new();
    }
    fords_on(way, main, crossed)
}

/// The way the road between cells `c` and `m` is drawn in year `k`: its
/// course as `road_course` fixed it the year it was first drawn.
pub fn course(r: &Replay, g: &Ground, cen: &[(f32, f32)], c: usize, m: usize, k: usize) -> Way {
    let mut way = g.courses.way(r, g, cen, c, m, k);
    // (what carries it over standing water is the year's: a causeway as long as that
    // year's builders had made, a ferry over anything longer)
    if way.water == OnWater::Causeway {
        way.span = water_span(r.y0 + k as i32) / crate::newland::CELL_M;
    }
    way
}

/// The longest stretch of standing water, a lake or the tide, that a road is
/// carried over on a causeway or a bridge in a year, in metres: the longest
/// that road builders had made by then. A longer stretch is crossed by a
/// ferry (`ferries`). Three lengths from history, and no price: what a
/// crossing costs, and who pays for a bridge, is the simulation's to say, and
/// it does not yet (docs/designs/globe.md at the tag v0.6.0, "Before 0.3.0").
///
/// - To 1792: 373 m, Westminster Bridge as it opened in 1750, 1,223 feet on
///   fifteen arches of stone (Berwick's bridge of 1624 over the tidal Tweed
///   is 1,164 feet).
/// - From 1793: 1,062 m, the West Boston Bridge over the Charles's tidewater,
///   3,483 feet on timber piles.
/// - From 1878, the year of the first Tay Bridge (two miles of iron over a
///   tideway): any stretch a link of the map can hold.
pub fn water_span(year: i32) -> f32 {
    match year {
        ..=1792 => 373.0,
        1793..=1877 => 1062.0,
        _ => f32::INFINITY,
    }
}

/// The middle line of the ribbon of the road along `way`, as `road_line` drapes a straight one.
pub fn way_line(g: &Ground, way: &Way) -> Vec<Vec3> {
    let pts: Vec<(f32, f32)> = way.pts.iter().map(|p| (p.x, p.y)).collect();
    drape(g, &pts, ROAD_LIFT)
}

/// The bridges where a way crosses water.
fn bridges_on(way: &Way, main: bool, detail: impl Fn(Vec2) -> Detail) -> Vec<RoadBridge> {
    way.crossings
        .iter()
        .map(|&(at, river, half, level, along)| {
            // a road that crosses aslant has further to go from bank to bank (up to three times as far)
            let half = half / along.perp_dot(river).abs().max(0.34);
            RoadBridge { at, along, half, level, main, detail: detail(at) }
        })
        .collect()
}

/// The fords or ferries where a way crosses water. Where the run holds no
/// crossing for the link (`Crossed::Unbuilt`), each water is a ford or a
/// ferry by its own width (`fordable`).
fn fords_on(way: &Way, main: bool, crossed: Crossed) -> Vec<RoadFord> {
    way.crossings
        .iter()
        .map(|&(at, river, half, level, along)| {
            // a road that crosses aslant has further to go from bank to bank (up to three times as far)
            let reach = half / along.perp_dot(river).abs().max(0.34) + 0.004;
            let ferry = crossed == Crossed::Ferry || (crossed == Crossed::Unbuilt && !fordable(half));
            // (the water's surface as the one ground draws it, `one_ground::LIFT` over the river's
            // level: 0.009 over it, as the ribbons of water stood before the one ground, the ford's
            // bar floated over the river as a road on nothing)
            RoadFord { at, along, reach, surface: level.max(0.0) + crate::newland::one_ground::LIFT, main, ferry }
        })
        .collect()
}

/// Whether a river drawn `half` a cell wide either side of its middle is
/// forded, by the crossings' own rule (the core's `crossings::links_for`):
/// its water as a textbook has it (`crossings::WIDTH_PER_ROOT_FLOW` times the
/// root of the flow) no wider than `ford_width`, 25 m. The river is drawn at
/// the land's width for its flow (`landwater::river_width`, 11 m times the
/// root), so the flow is read back from the width drawn; a braided river,
/// drawn 2.2 times as wide, is read as a larger one.
pub fn fordable(half: f32) -> bool {
    let drawn = 2.0 * half as f64 * crate::newland::CELL_M as f64;
    let root_flow = drawn / isostate_core::landwater::river_width(1.0);
    isostate_core::crossings::WIDTH_PER_ROOT_FLOW * root_flow <= isostate_core::crossings::CrossingParams::game().ford_width
}

/// Where the straight road from `a` to `c` runs over drowned ground (the
/// mouth of a river, a creek) and a causeway carries it at `CAUSEWAY_TOP`:
/// each stretch as how far along the road it starts and ends (0 at `a`, 1 at
/// `c`), from one dry end to the other and a little past each, looked at
/// every `step` along the road.
fn causeway_runs_every(g: &Ground, a: Vec2, c: Vec2, step: f32) -> Vec<(f32, f32)> {
    let len = a.distance(c);
    let n = ((len / step).ceil() as usize).max(2);
    let wet = |t: f32| {
        let p = a + (c - a) * t;
        world::height_at(g, p.x, p.y) < 0.004
    };
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        if !wet(i as f32 / n as f32) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n && wet(j as f32 / n as f32) {
            j += 1;
        }
        out.push((((i as f32 - 1.0) / n as f32).max(0.0), ((j as f32 + 0.5) / n as f32).min(1.0)));
        i = j;
    }
    out
}

/// The causeways along a road's way: on each of its straight lengths, where
/// it runs over drowned ground (`causeway_runs`), from where to where, and how
/// high its top stands: `CAUSEWAY_TOP` over the tide, and as much over a
/// lake's water where the way crosses a lake (`OnWater::Causeway`).
///
/// A crossing longer than the way's builders had made (`Way::span`) has none:
/// it is a ferry's (`ferries`).
pub fn causeways(g: &Ground, way: &Way) -> Vec<(Vec2, Vec2, f32)> {
    let runs = over_water(g, way);
    if way.span == f32::INFINITY {
        return runs.into_iter().map(|r| (r.1, r.2, r.3)).collect();
    }
    let mut out = Vec::new();
    for (from, to) in water_crossings(&runs) {
        if drawn_water(g, &runs[from..to]).map_or(true, |w| w.4 <= way.span) {
            out.extend(runs[from..to].iter().map(|r| (r.1, r.2, r.3)));
        }
    }
    out
}

/// Every stretch of a way over drowned ground or standing water, a straight
/// length of the way each: which of its lengths (from point `i` to the
/// next), from where to where, and how high a causeway's top stands there.
fn over_water(g: &Ground, way: &Way) -> Vec<(usize, Vec2, Vec2, f32)> {
    let mut out = Vec::new();
    // (a way that meets standing water is looked along twice as closely, so that no narrow
    // reach of water slips between two looks)
    let step = if way.water == OnWater::None { 0.02 } else { 0.01 };
    for (i, w) in way.pts.windows(2).enumerate() {
        for (t0, t1) in causeway_runs_every(g, w[0], w[1], step) {
            let (p, q) = (w[0].lerp(w[1], t0), w[0].lerp(w[1], t1));
            out.push((i, p, q, water_top(g, p.lerp(q, 0.5)) + CAUSEWAY_TOP));
        }
    }
    out
}

/// The stretches of a way over water (`over_water`) as crossings, from one
/// shore to the other: stretches that each begin where the last ended, at the
/// same height, are one crossing. Each as its first stretch and the one past
/// its last.
fn water_crossings(runs: &[(usize, Vec2, Vec2, f32)]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (i, r) in runs.iter().enumerate() {
        match out.last_mut() {
            Some(c) if (runs[i - 1].3 - r.3).abs() < 1e-5 && runs[i - 1].2.distance(r.1) < 1e-4 => c.1 = i + 1,
            _ => out.push((i, i + 1)),
        }
    }
    out
}

/// The water as it is drawn under one crossing (its stretches, `over_water`):
/// the first and the last spot of it that stand in the water drawn, each with
/// the stretch it lies on, and how far it is from the one to the other along
/// the crossing, in cells. A crossing's stretches begin and end on the low
/// ground of the beach, which no rule builds on and the picture draws dry; a
/// bridge's length, and a ferry's, is the water's. None where the crossing
/// stands in no water drawn (ground under the tide that is painted land).
fn drawn_water(g: &Ground, runs: &[(usize, Vec2, Vec2, f32)]) -> Option<(usize, Vec2, usize, Vec2, f32)> {
    // looked at every 5 m
    const STEP: f32 = 0.0025;
    let sea = runs[0].3 - CAUSEWAY_TOP < 1e-6;
    let wet = |p: Vec2| match &g.laid {
        Some(laid) if sea => laid.sea_shore.at(p.x, p.y) < 0.0,
        _ => world::height_at(g, p.x, p.y) < 0.0,
    };
    let (mut first, mut last) = (None, None);
    let (mut so_far, mut at_first, mut at_last) = (0.0, 0.0, 0.0);
    for (i, r) in runs.iter().enumerate() {
        let len = r.1.distance(r.2);
        let n = ((len / STEP).ceil() as usize).max(1);
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let p = r.1.lerp(r.2, t);
            if wet(p) {
                if first.is_none() {
                    first = Some((i, p));
                    at_first = so_far + len * t;
                }
                last = Some((i, p));
                at_last = so_far + len * t;
            }
        }
        so_far += len;
    }
    let ((i0, p0), (i1, p1)) = (first?, last?);
    Some((i0, p0, i1, p1, at_last - at_first))
}

/// How far over its water a ferry carries a cart (`driven_on`): its deck's
/// height, the landing stages' (`ferry_landings`).
pub const FERRY_RIDE: f32 = 0.006;

/// A ferry over standing water on a road's way: which of the way's lengths
/// it leaves the shore on, the one it lands on, its line over the water from
/// the one shore to the other as they are drawn, and the height of the water.
#[derive(Clone, Debug)]
pub struct Ferry {
    pub from: usize,
    pub to: usize,
    pub path: Vec<Vec2>,
    pub level: f32,
}

/// The ferries on a road's way: every crossing of standing water longer than
/// its builders carried a road over in the year it is drawn in (`Way::span`,
/// `water_span`). None on a way drawn without a year.
pub fn ferries(g: &Ground, way: &Way) -> Vec<Ferry> {
    if way.span == f32::INFINITY {
        return Vec::new();
    }
    let runs = over_water(g, way);
    let mut out = Vec::new();
    for (from, to) in water_crossings(&runs) {
        let Some((i0, p0, i1, p1, len)) = drawn_water(g, &runs[from..to]) else { continue };
        if len <= way.span {
            continue;
        }
        let of = &runs[from..to];
        let mut path = vec![p0];
        path.extend(of[i0..i1].iter().map(|r| r.2));
        path.push(p1);
        path.dedup();
        if path.len() >= 2 {
            out.push(Ferry { from: of[i0].0, to: of[i1].0, path, level: of[0].3 - CAUSEWAY_TOP });
        }
    }
    out
}

/// A road's way in plan as its ribbon is laid: the whole of it, or, where a
/// ferry carries it over water (`ferries`), each length of it between one
/// shore and the next, so that no road lies on the water a ferry crosses.
pub fn dry_lengths(g: &Ground, way: &Way) -> Vec<Vec<Vec2>> {
    let mut out = Vec::new();
    // (where the length being laid begins: the point of the way before it, and the spot itself)
    let mut from = (0usize, way.pts[0]);
    for f in ferries(g, way) {
        let mut pts = vec![from.1];
        pts.extend(way.pts[from.0 + 1..=f.from].iter().copied());
        pts.push(f.path[0]);
        pts.dedup();
        out.push(pts);
        from = (f.to, *f.path.last().unwrap());
    }
    let mut pts = vec![from.1];
    pts.extend(way.pts[from.0 + 1..].iter().copied());
    pts.dedup();
    out.push(pts);
    out.retain(|p| p.len() >= 2);
    out
}

/// The landings of the ferries on a road's way and the boat of each (as a
/// river's ferry has them, `isostate_gen::bridge::road_ford`): a stage of
/// planks out from each shore over the shallows, a road's width wide, and
/// the ferry's flat boat moored at the end of the first.
pub fn ferry_landings(b: &mut Builder, lk: &Look, g: &Ground, way: &Way, main: bool) {
    use crate::meshkit::shade;
    // how far a stage reaches back onto the shore and out over the water from the water's
    // edge, in cells (10 m and 50 m), and how high its deck stands over the water
    const BACK: f32 = 0.005;
    const STAGE: f32 = 0.025;
    const DECK: f32 = FERRY_RIDE;
    let half = if main { 0.017 } else { 0.011 };
    let deck = *lk.timber.planks;
    for f in ferries(g, way) {
        let n = f.path.len();
        let ends = [(f.path[0], f.path[1] - f.path[0]), (f.path[n - 1], f.path[n - 2] - f.path[n - 1])];
        for (k, &(shore, out)) in ends.iter().enumerate() {
            let d = out.normalize_or(Vec2::X);
            let side = Vec3::new(-d.y, 0.0, d.x) * half;
            let at = |t: f32, y: f32| Vec3::new(shore.x + d.x * t, y, shore.y + d.y * t);
            let (top, foot) = (f.level + DECK, f.level - 0.004);
            b.quad(at(-BACK, top) + side, at(STAGE, top) + side, at(STAGE, top) - side, at(-BACK, top) - side, deck);
            b.quad(at(-BACK, foot) + side, at(STAGE, foot) + side, at(STAGE, top) + side, at(-BACK, top) + side, shade(deck, 0.8));
            b.quad(at(STAGE, foot) - side, at(-BACK, foot) - side, at(-BACK, top) - side, at(STAGE, top) - side, shade(deck, 0.7));
            b.quad(at(STAGE, foot) + side, at(STAGE, foot) - side, at(STAGE, top) - side, at(STAGE, top) + side, shade(deck, 0.75));
            if k == 0 {
                let yaw = -d.y.atan2(d.x);
                b.block(at(STAGE + 0.016, f.level - 0.001), 0.024, 2.0 * half, 0.004, yaw, *lk.vehicles.boat_hull, Some(shade(deck, 0.9)), 0.0);
            }
        }
    }
}

/// The height of the water's surface at a spot under standing water: a
/// lake's sheet where one lies over it, else the sea's, nought.
fn water_top(g: &Ground, p: Vec2) -> f32 {
    let Some(laid) = &g.laid else { return 0.0 };
    if let Some(one) = &g.one {
        return one.lake_top(p.x, p.y).unwrap_or(0.0);
    }
    let h = world::grid_at(&g.hgt, g.gw, g.gh, p.x, p.y);
    laid.lake_over(h, p.x, p.y).unwrap_or(0.0)
}

/// The road from `a` to `b` as a cart drives it: its ribbon's middle line,
/// at the height of whatever is on top there, the ribbon itself, a bridge's
/// roadway (up its ramp, over the hump and down again) or a causeway. Each
/// is straight from one of its points to the next, so the surface is too,
/// and the points returned are every place where one of them bends or one
/// rises above another. The bridges are read at the play distance's detail,
/// whose roadway is the same as the near one's; from far off a bridge's
/// roadway is drawn in fewer lengths, and the cart rides a shade above it.
pub fn driven(g: &Ground, a: (f32, f32), b: (f32, f32), main: bool, crossed: Crossed, round: bool) -> Vec<Vec3> {
    let (pa, pb) = (Vec2::new(a.0, a.1), Vec2::new(b.0, b.1));
    let way = route(g, pa, pb, round);
    let height = |x: f32, z: f32| world::height_at(g, x, z);
    let bridges = if crossed == Crossed::Bridge { bridges_on(&way, main, |_| Detail::Play) } else { Vec::new() };
    let fords = if crossed != Crossed::Bridge { fords_on(&way, main, crossed) } else { Vec::new() };
    if !way.straight() {
        return driven_round(g, &way, &bridges, &fords);
    }
    let ribbon = road_line(g, a, b);
    let len = pa.distance(pb);
    if len < 1e-6 {
        return ribbon;
    }
    let dir = (pb - pa) / len;
    let t_of = |p: Vec2| (p - pa).dot(dir) / len;
    // (a cart drives a ford at the ribbon's height, though the ribbon drawn stops at its banks
    // (`off_the_fords`): brought down to the ford's bar, it came off the bank by a step taller than
    // a cart goes down (`trains::steps`), and the carters' rounds left every ford alone)
    let mut layers: Vec<Vec<(f32, f32)>> = vec![ribbon.iter().map(|p| (t_of(Vec2::new(p.x, p.z)), p.y)).collect()];
    for br in &bridges {
        layers.push(br.roadway(&height).into_iter().map(|(t, h)| (t_of(br.point(t)), h)).collect());
    }
    // (a cart wades a ford a hair over the water, on its bar of gravel; a ferry carries it at the same height)
    for f in &fords {
        layers.push(vec![(t_of(f.point(0.0)), f.wade()), (t_of(f.point(1.0)), f.wade())]);
    }
    for (p, q, top) in causeways(g, &way) {
        layers.push(vec![(t_of(p), top), (t_of(q), top)]);
    }
    envelope(&layers).into_iter().map(|(t, h)| {
        let p = pa + dir * (len * t);
        Vec3::new(p.x, h, p.y)
    }).collect()
}

/// `driven` for a way that goes round a meander, or round a lake's shore or
/// a tideway's: the same layers, read along the way by how far along it they
/// lie.
fn driven_round(g: &Ground, way: &Way, bridges: &[RoadBridge], fords: &[RoadFord]) -> Vec<Vec3> {
    let pts = &way.pts;
    let mut cum = vec![0.0f32];
    for w in pts.windows(2) {
        cum.push(cum[cum.len() - 1] + w[0].distance(w[1]));
    }
    let total = cum[cum.len() - 1].max(1e-6);
    // how far along the way a point of the map lies, by the nearest of its lengths
    let t_of = |p: Vec2| {
        let mut best = (f32::MAX, 0.0f32);
        for i in 0..pts.len() - 1 {
            let (q, r) = (pts[i], pts[i + 1]);
            let len2 = q.distance_squared(r).max(1e-12);
            let u = ((p - q).dot(r - q) / len2).clamp(0.0, 1.0);
            let d = p.distance_squared(q.lerp(r, u));
            if d < best.0 {
                best = (d, cum[i] + u * (cum[i + 1] - cum[i]));
            }
        }
        best.1 / total
    };
    let at = |t: f32| {
        let s = t * total;
        let i = cum.partition_point(|&c| c < s).clamp(1, pts.len() - 1);
        let u = ((s - cum[i - 1]) / (cum[i] - cum[i - 1]).max(1e-9)).clamp(0.0, 1.0);
        pts[i - 1].lerp(pts[i], u)
    };
    let height = |x: f32, z: f32| world::height_at(g, x, z);
    let ribbon = way_line(g, way);
    // (at a ford the ribbon's height, as `driven` has it)
    let mut layers: Vec<Vec<(f32, f32)>> = vec![ribbon.iter().map(|p| (t_of(Vec2::new(p.x, p.z)), p.y)).collect()];
    for br in bridges {
        layers.push(br.roadway(&height).into_iter().map(|(t, h)| (t_of(br.point(t)), h)).collect());
    }
    for f in fords {
        let (t0, t1) = (t_of(f.point(0.0)), t_of(f.point(1.0)));
        layers.push(vec![(t0.min(t1), f.wade()), (t0.max(t1), f.wade())]);
    }
    for (p, q, top) in causeways(g, way) {
        let (t0, t1) = (t_of(p), t_of(q));
        layers.push(vec![(t0.min(t1), top), (t0.max(t1), top)]);
    }
    // (a ferry carries a cart over its water on its deck, as a river's does: `ferries`)
    for f in ferries(g, way) {
        for w in f.path.windows(2) {
            let (t0, t1) = (t_of(w[0]), t_of(w[1]));
            layers.push(vec![(t0.min(t1), f.level + FERRY_RIDE), (t0.max(t1), f.level + FERRY_RIDE)]);
        }
    }
    for l in layers.iter_mut() {
        l.sort_by(|x, y| x.0.total_cmp(&y.0));
    }
    envelope(&layers).into_iter().map(|(t, h)| {
        let p = at(t);
        Vec3::new(p.x, h, p.y)
    }).collect()
}

/// A road's ribbon as heights along it (`t`, 0 to 1, in order), cut where it fords water: the
/// lengths outside each ford's span (`fords`, from bank to bank, either way round), each ending at
/// the ford's bank (`off_the_fords`). Over a ford the road is the ford's bar, under the water.
fn cut_layer(ribbon: &[(f32, f32)], fords: &[(f32, f32)]) -> Vec<Vec<(f32, f32)>> {
    let spans: Vec<(f32, f32)> = fords.iter().map(|&(a, b)| (a.min(b), a.max(b))).collect();
    let height = |t: f32| {
        let i = ribbon.partition_point(|p| p.0 < t).clamp(1, ribbon.len().max(2) - 1);
        let ((t0, h0), (t1, h1)) = (ribbon[i - 1], ribbon[i]);
        if t1 - t0 > 1e-9 { h0 + (h1 - h0) * ((t - t0) / (t1 - t0)).clamp(0.0, 1.0) } else { h1 }
    };
    if ribbon.len() < 2 || spans.is_empty() {
        return vec![ribbon.to_vec()];
    }
    let mut out = Vec::new();
    let mut piece: Vec<(f32, f32)> = Vec::new();
    let inside = |t: f32| spans.iter().any(|&(a, b)| t > a && t < b);
    // the ribbon's own points, and the banks of every ford, in order
    let mut ts: Vec<f32> = ribbon.iter().map(|p| p.0).chain(spans.iter().flat_map(|&(a, b)| [a, b])).filter(|&t| t >= ribbon[0].0 && t <= ribbon[ribbon.len() - 1].0).collect();
    ts.sort_by(f32::total_cmp);
    ts.dedup_by(|x, y| (*x - *y).abs() < 1e-9);
    for t in ts {
        if inside(t) {
            if piece.len() > 1 {
                out.push(std::mem::take(&mut piece));
            }
            piece.clear();
            continue;
        }
        piece.push((t, height(t)));
        // a bank where a ford begins ends the length
        if spans.iter().any(|&(a, _)| (t - a).abs() < 1e-9) {
            if piece.len() > 1 {
                out.push(std::mem::take(&mut piece));
            }
            piece.clear();
        }
    }
    if piece.len() > 1 {
        out.push(piece);
    }
    out
}

/// The way's points cut where it fords water, as the ribbon of its road is laid: the lengths of
/// the way up to each bank of each ford (`fords_on`), the ford's span left out. A road `width`
/// wide that crosses aslant is cut so much further back that neither corner of its square end
/// stands over the water.
pub fn off_the_fords(way: &Way, width: f32) -> Vec<Vec<Vec2>> {
    let pts = &way.pts;
    if way.crossings.is_empty() || pts.len() < 2 {
        return vec![pts.clone()];
    }
    let fords: Vec<RoadFord> = way
        .crossings
        .iter()
        .zip(fords_on(way, false, Crossed::Ford))
        .map(|(&(_, river, _, _, along), f)| {
            let aslant = along.dot(river).abs() / along.perp_dot(river).abs().max(0.34);
            RoadFord { reach: f.reach + 0.5 * width * aslant, ..f }
        })
        .collect();
    let mut cum = vec![0.0f32];
    for w in pts.windows(2) {
        cum.push(cum[cum.len() - 1] + w[0].distance(w[1]));
    }
    let total = cum[cum.len() - 1].max(1e-6);
    let t_of = |p: Vec2| {
        let mut best = (f32::MAX, 0.0f32);
        for i in 0..pts.len() - 1 {
            let (q, r) = (pts[i], pts[i + 1]);
            let u = ((p - q).dot(r - q) / q.distance_squared(r).max(1e-12)).clamp(0.0, 1.0);
            let d = p.distance_squared(q.lerp(r, u));
            if d < best.0 {
                best = (d, cum[i] + u * (cum[i + 1] - cum[i]));
            }
        }
        best.1 / total
    };
    let at = |t: f32| {
        let s = t * total;
        let i = cum.partition_point(|&c| c < s).clamp(1, pts.len() - 1);
        let u = ((s - cum[i - 1]) / (cum[i] - cum[i - 1]).max(1e-9)).clamp(0.0, 1.0);
        pts[i - 1].lerp(pts[i], u)
    };
    let layer: Vec<(f32, f32)> = cum.iter().map(|&c| (c / total, 0.0)).collect();
    cut_layer(&layer, &fords.iter().map(|f| (t_of(f.point(0.0)), t_of(f.point(1.0)))).collect::<Vec<_>>())
        .into_iter()
        .map(|l| l.into_iter().map(|(t, _)| at(t)).collect())
        .collect()
}

/// The top of several surfaces along a road, each given as heights at points
/// along it (0 to 1) and straight between them, and nothing outside its first
/// and last: the height of the highest at every point where one of them
/// bends, begins or ends, or two of them cross, from 0 to 1. Where one begins
/// or ends standing above the rest (the foot of a bridge's ramp where the
/// river's level stands above the bank), the top steps there, within `STEP`
/// of the way along, rather than sloping across what lies below.
fn envelope(layers: &[Vec<(f32, f32)>]) -> Vec<(f32, f32)> {
    const EPS: f32 = 1e-6;
    const STEP: f32 = 1e-4;
    let at = |l: &[(f32, f32)], t: f32| -> Option<f32> {
        let (first, last) = (l.first()?, l.last()?);
        if t < first.0 - EPS || t > last.0 + EPS {
            return None;
        }
        if l.len() == 1 {
            return Some(first.1);
        }
        let i = l.partition_point(|p| p.0 < t).clamp(1, l.len() - 1);
        let ((t0, h0), (t1, h1)) = (l[i - 1], l[i]);
        Some(if t1 - t0 > EPS { h0 + (h1 - h0) * ((t - t0) / (t1 - t0)).clamp(0.0, 1.0) } else { h1 })
    };
    // (and just outside where each begins and ends, for the step)
    let edges = layers.iter().filter_map(|l| Some([l.first()?.0 - STEP, l.last()?.0 + STEP])).flatten();
    let mut ts: Vec<f32> = layers.iter().flatten().map(|p| p.0).chain(edges).filter(|t| (0.0..=1.0).contains(t)).collect();
    ts.extend([0.0, 1.0]);
    ts.sort_by(f32::total_cmp);
    ts.dedup_by(|x, y| (*x - *y).abs() < EPS);
    // where two surfaces cross between two of those points, the top bends there too
    let mut more = Vec::new();
    for w in ts.windows(2) {
        let (t0, t1) = (w[0], w[1]);
        let ends: Vec<(f32, f32)> = layers.iter().filter_map(|l| Some((at(l, t0)?, at(l, t1)?))).collect();
        for i in 0..ends.len() {
            for j in i + 1..ends.len() {
                let (d0, d1) = (ends[i].0 - ends[j].0, ends[i].1 - ends[j].1);
                if d0 * d1 < 0.0 {
                    more.push(t0 + (t1 - t0) * d0 / (d0 - d1));
                }
            }
        }
    }
    ts.extend(more);
    ts.sort_by(f32::total_cmp);
    ts.dedup_by(|x, y| (*x - *y).abs() < EPS);
    ts.into_iter().filter_map(|t| Some((t, layers.iter().filter_map(|l| at(l, t)).reduce(f32::max)?))).collect()
}

/// The height of a line of points at `t` of the way from its first to its
/// last, measured in plan along the straight line between them (as for a
/// road's line from `driven`).
pub fn height_along(pts: &[Vec3], t: f32) -> f32 {
    let (a, b) = (Vec2::new(pts[0].x, pts[0].z), Vec2::new(pts[pts.len() - 1].x, pts[pts.len() - 1].z));
    let (dir, len) = ((b - a).normalize_or(Vec2::X), a.distance(b).max(1e-6));
    let ts: Vec<f32> = pts.iter().map(|p| (Vec2::new(p.x, p.z) - a).dot(dir) / len).collect();
    let i = ts.partition_point(|&s| s < t).clamp(1, pts.len() - 1);
    let (t0, t1) = (ts[i - 1], ts[i]);
    let u = if t1 - t0 > 1e-6 { ((t - t0) / (t1 - t0)).clamp(0.0, 1.0) } else { 1.0 };
    pts[i - 1].y + (pts[i].y - pts[i - 1].y) * u
}

/// The water that shows on the map, for asking where a road meets it: the
/// sea, and the rivers' water as `rivers::ribbons` draws it, bucketed by
/// cell (each length of a river whose two ends both lie above the sea, with
/// its half width and its surface at either end).
pub struct Waters {
    w: usize,
    h: usize,
    cells: std::collections::HashMap<usize, Vec<(Vec2, Vec2, f32, f32, f32, f32)>>,
}

impl Waters {
    pub fn new(r: &Replay, g: &Ground) -> Waters {
        let mut cells: std::collections::HashMap<usize, Vec<(Vec2, Vec2, f32, f32, f32, f32)>> = Default::default();
        for rv in &g.rivers {
            for i in 1..rv.pts.len() {
                // drawn where the level stands above the sea, its surface 0.009 over the level
                if rv.level[i - 1] <= 0.004 || rv.level[i] <= 0.004 {
                    continue;
                }
                let seg = (rv.pts[i - 1], rv.pts[i], rv.half[i - 1], rv.half[i], rv.level[i - 1].max(0.0) + 0.009, rv.level[i].max(0.0) + 0.009);
                let reach = rv.half[i - 1].max(rv.half[i]) + 0.02;
                let (lo, hi) = (rv.pts[i - 1].min(rv.pts[i]) - Vec2::splat(reach), rv.pts[i - 1].max(rv.pts[i]) + Vec2::splat(reach));
                for y in (lo.y.floor().max(0.0) as usize)..=(hi.y.floor().max(0.0) as usize).min(r.h - 1) {
                    for x in (lo.x.floor().max(0.0) as usize)..=(hi.x.floor().max(0.0) as usize).min(r.w - 1) {
                        cells.entry(y * r.w + x).or_default().push(seg);
                    }
                }
            }
        }
        Waters { w: r.w, h: r.h, cells }
    }

    /// The water that shows at a spot, if any: its surface's height, and
    /// whether it is the sea. A river's water is drawn flat across its width,
    /// and where the bank stands higher than it the ground hides it, so it
    /// counts only where it lies above the ground.
    pub fn at(&self, g: &Ground, p: Vec2) -> Option<(f32, bool)> {
        let ground = world::height_at(g, p.x, p.y);
        if ground < 0.0 {
            return Some((0.0, true));
        }
        let (x, y) = (p.x.floor().clamp(0.0, self.w as f32 - 1.0) as usize, p.y.floor().clamp(0.0, self.h as f32 - 1.0) as usize);
        let mut top: Option<f32> = None;
        for &(a, b, ha, hb, la, lb) in self.cells.get(&(y * self.w + x)).into_iter().flatten() {
            let ab = b - a;
            let u = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
            if p.distance(a + ab * u) < ha + (hb - ha) * u {
                let level = la + (lb - la) * u;
                top = Some(top.map_or(level, |t: f32| t.max(level)));
            }
        }
        top.filter(|&t| t > ground).map(|t| (t, false))
    }

    /// Whether any river's water lies near the straight road from `a` to `b`
    /// (in the cells under it: those its two ends lie in and, on a diagonal,
    /// the two beside them). Only a river can drown a road, as the ribbon lies
    /// at least `ROAD_LIFT` above the sea, and most roads have none near.
    pub fn near(&self, a: Vec2, b: Vec2) -> bool {
        let (lo, hi) = (a.min(b), b.max(a));
        (lo.y.floor().max(0.0) as usize..=(hi.y.floor().max(0.0) as usize).min(self.h - 1))
            .any(|y| (lo.x.floor().max(0.0) as usize..=(hi.x.floor().max(0.0) as usize).min(self.w - 1)).any(|x| self.cells.contains_key(&(y * self.w + x))))
    }

    /// Whether a road's line from `driven` goes under the water anywhere:
    /// where it runs along a river's channel inside its water, with no bridge
    /// or causeway to carry it, the ribbon lies on the channel's bed. Looked
    /// at every 0.01 cells, on the middle line and where a cart keeps to
    /// either side of it (`carts::SIDE`): the edge of a river's water can
    /// stand over the road beside the middle line and not on it (island 7
    /// with the shelves going with the district, docs/rules/prices.md, has
    /// a cart 0.0009 under the water at 94.05,28.53 in 1850 otherwise).
    pub fn drowns(&self, g: &Ground, pts: &[Vec3]) -> bool {
        let (a, b) = (Vec2::new(pts[0].x, pts[0].z), Vec2::new(pts[pts.len() - 1].x, pts[pts.len() - 1].z));
        // crossings: a way that goes round a meander is read along its own lengths
        let off = |p: &Vec3| (Vec2::new(p.x, p.z) - a).perp_dot((b - a).normalize_or(Vec2::X)).abs();
        if pts.iter().any(|p| off(p) > 1e-3) {
            return pts.windows(2).any(|w| {
                let (p, q) = (Vec2::new(w[0].x, w[0].z), Vec2::new(w[1].x, w[1].z));
                let across = (q - p).normalize_or(Vec2::X).perp() * crate::carts::SIDE;
                let n = ((p.distance(q) / 0.01).ceil() as usize).max(1);
                (0..=n).any(|i| {
                    let t = i as f32 / n as f32;
                    let (s, h) = (p.lerp(q, t), w[0].y + (w[1].y - w[0].y) * t);
                    [s, s + across, s - across].into_iter().any(|x| self.at(g, x).is_some_and(|(top, _)| h < top))
                })
            });
        }
        if !self.near(a, b) {
            return false;
        }
        let across = (b - a).normalize_or(Vec2::X).perp() * crate::carts::SIDE;
        let n = ((a.distance(b) / 0.01).ceil() as usize).max(1);
        (0..=n).any(|i| {
            let t = i as f32 / n as f32;
            let p = a + (b - a) * t;
            [p, p + across, p - across].into_iter().any(|q| self.at(g, q).is_some_and(|(top, _)| height_along(pts, t) < top))
        })
    }
}

/// The rivers: water and wet banks, lying on each river's own level (see
/// rivers.rs). On the new land the lakes are drawn apart, in the sea's water
/// (terrain.rs, `spawn_sea`; Lexi 95), and go to steel in the depth of winter
/// with the rivers that feed them (main.rs, `seasons`).
pub fn rivers(g: &Ground, lk: &Look) -> Builder {
    // (on the one ground the water is its own, drawn in the sea's material with the lakes:
    // terrain.rs `spawn_sea`; only the falls are drawn here, on that water)
    if let Some(one) = &g.one {
        return crate::rivers::falls_on(&g.rivers, &|p| one.water(p.x, p.y).map(|(level, _)| level), &|p| one.lake_top(p.x, p.y).is_some());
    }
    crate::rivers::ribbons(&g.rivers, lk)
}

pub struct Nets {
    pub roads: Builder,
    /// the paths (`PATH`), a mesh of their own because they are drawn only from near
    pub paths: Builder,
    pub rails: Builder,
}

/// The roads drawn in year `k`: (cell, neighbouring cell, level 2 or 3). Each
/// link appears once; a diagonal is left out where a pair of straight links
/// already joins the two cells.
pub fn road_segments(r: &Replay, k: usize) -> Vec<(usize, usize, u8)> {
    let (w, h, n) = (r.w, r.h, r.n);
    let tr = &r.trans[k * n..(k + 1) * n];
    let bit = |x: isize, y: isize| -> bool { x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h && tr[y as usize * w + x as usize] & 2 != 0 };
    let mut out = Vec::new();
    for c in 0..n {
        let v = tr[c];
        if v & 3 < 2 {
            continue;
        }
        let (x, y) = ((c % w) as isize, (c / w) as isize);
        for (dx, dy) in [(1isize, 0isize), (0, 1), (1, 1), (-1, 1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || nx >= w as isize || ny >= h as isize {
                continue;
            }
            let m = ny as usize * w + nx as usize;
            let lv = (v & 3).min(tr[m] & 3);
            let diag = dx != 0 && dy != 0;
            if lv >= 2 && !(diag && (bit(x + dx, y) || bit(x, y + dy))) {
                out.push((c, m, lv));
            }
        }
    }
    out
}

/// What a link must carry by cart in a year for that year to wear it, in
/// the goods' units of weight: the simulation's own first threshold, at
/// which a square's traffic makes it a track (`road_thresholds`, the core's
/// params.rs), here read on the link (the core's docs/rules/traffic.md).
pub const WORN_WEIGHT: f32 = 1500.0;
/// In how many years of the last `WORN_WINDOW` a link must carry
/// `WORN_WEIGHT` by cart for the carts to have worn a road along it.
pub const WORN_YEARS: u16 = 10;
pub const WORN_WINDOW: u16 = 20;
/// A worn road goes back to grass in the picture once fewer than this many
/// of the last `WORN_WINDOW` years wore it: after twenty years in which it
/// never carried `WORN_WEIGHT`. The simulation's road stays (its squares
/// keep their level); what goes is the link the picture drew it on. The
/// simulation's trees of cheapest paths move from one link to a parallel one
/// over the years, and a road kept on every link it ever wore piles three
/// centuries of them into a net (on island 7 in 2050, 7,170 links, as many
/// as every road between road squares; `drawn_links`).
pub const WORN_FADE: u16 = 1;
/// A year a link carries this much by cart, a turnpike's traffic (the
/// core's third threshold), wears it as `HEAVY_COUNTS` years do: a new way
/// that takes a heavy flow at once (to a new pit, a new works) is worn in
/// two such years.
pub const WORN_HEAVY: f32 = 40_000.0;
pub const HEAVY_COUNTS: u16 = 5;

/// A rule of wear: a link is worn once it has carried `weight` or more by
/// cart in `years` of the last `window` years (every year so far where
/// `window` is 0), a year of `WORN_HEAVY` counting `HEAVY_COUNTS`; and a
/// worn link goes back to grass once fewer than `fade` of the last `window`
/// years wore it (never where `fade` is 0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WornRule {
    pub weight: f32,
    pub years: u16,
    pub window: u16,
    pub fade: u16,
}

/// The roads the carts wore, as far as the record has been gone through:
/// for each link (`c * 4 + slot`, the core's `traffic::SLOTS`), whether it
/// was worn in each year. Kept in `Ground::worn`.
pub struct Worn {
    known: std::sync::Mutex<WornKnown>,
    rule: WornRule,
}

impl Default for Worn {
    fn default() -> Worn {
        Worn::by(WornRule { weight: WORN_WEIGHT, years: WORN_YEARS, window: WORN_WINDOW, fade: WORN_FADE })
    }
}

#[derive(Default)]
struct WornKnown {
    /// whether what is known was read from the simulation's ways' log
    /// (`read_through`) rather than worked out by the rule (`wear_through`)
    logged: bool,
    /// read from the log: each cell's place, where its ways meet, in cells
    places: Vec<Option<Vec2>>,
    /// and each link's course (`c * 4 + slot`), from its own cell's place to its neighbour's, in cells
    courses: std::collections::HashMap<u32, std::sync::Arc<[Vec2]>>,
    /// how many years have been gone through
    through: usize,
    /// for each link, the years of wear so far (with no window), or the last
    /// 32 years as bits, the latest lowest: worn, and worn heavily
    count: Vec<u16>,
    bits: Vec<u32>,
    heavy: Vec<u32>,
    /// for each link, whether it is worn now
    on: Vec<bool>,
    /// for each year, the links worn, as bits
    years: Vec<Vec<u64>>,
}

impl WornKnown {
    fn worn(&self, k: usize, l: usize) -> bool {
        self.years.get(k).is_some_and(|b| b[l / 64] >> (l % 64) & 1 != 0)
    }
}

impl Worn {
    /// Wear by another rule than the game's (for the measure, `tests::measure_a_recorded_run`).
    pub fn by(rule: WornRule) -> Worn {
        Worn { known: Default::default(), rule }
    }

    /// An edit taken back (back.rs): the years from `from` (counted from the
    /// start) are gone through again when next asked for. The counts cannot
    /// be unwound a year at a time, so everything is gone through again.
    pub fn forget_from(&self, from: usize) {
        if let Ok(mut known) = self.known.lock() {
            if from < known.through {
                *known = WornKnown::default();
            }
        }
    }

    /// The course the simulation keeps for the link between cells `c` and `m`
    /// as year `k` ends (the core's courses.rs), from `c`'s place to `m`'s, in
    /// cells; None where the run keeps no courses, or none for this link yet.
    pub fn course(&self, r: &Replay, k: usize, c: usize, m: usize) -> Option<std::sync::Arc<[Vec2]>> {
        let (lo, hi) = (c.min(m), c.max(m));
        let (o, s) = isostate_core::traffic::link(r.w, lo, hi)?;
        let mut known = self.known.lock().unwrap();
        if !logged(r) || k >= r.filled.min(r.ny) {
            return None;
        }
        read_through(r, &mut known, k);
        let pts = known.courses.get(&((o * 4 + s) as u32))?.clone();
        Some(if o == c { pts } else { pts.iter().rev().copied().collect() })
    }

    /// Where cell `c`'s ways meet as year `k` ends, as the simulation keeps it
    /// (its place); None where the run keeps no courses, or none has reached the cell.
    pub fn place(&self, r: &Replay, k: usize, c: usize) -> Option<Vec2> {
        let mut known = self.known.lock().unwrap();
        if !logged(r) || k >= r.filled.min(r.ny) {
            return None;
        }
        read_through(r, &mut known, k);
        known.places.get(c).copied().flatten()
    }
}

thread_local! {
    /// In a test: work the roads drawn out by the viewer's own rule of wear,
    /// as for a record that keeps no ways' log, to set the two side by side.
    pub static WEAR_IN_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the roads are read from the simulation's ways' log (the core's
/// courses.rs): wherever the run keeps one.
pub fn logged(r: &Replay) -> bool {
    r.traffic.ways.kept() && !WEAR_IN_TEST.with(|a| a.get())
}

/// Where the ways of cell `c` meet in year `k`: the simulation's place for it
/// where the run keeps one (`Worn::place`), else its meeting place (`centres`).
pub fn ways_meet(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize, c: usize) -> Vec2 {
    g.worn.place(r, k, c).unwrap_or(Vec2::new(cen[c].0, cen[c].1))
}

/// Go through the ways' log up to year `k` (`Worn::course`): each year's
/// places and courses kept, and the links drawn that year, as bits by link.
/// A year whose log is the whole book starts from nothing; a year a live
/// game never handed over draws what the year before drew.
fn read_through(r: &Replay, known: &mut WornKnown, k: usize) {
    let n4 = r.n * 4;
    if !known.logged || known.on.len() != n4 {
        *known = WornKnown { logged: true, places: vec![None; r.n], on: vec![false; n4], ..Default::default() };
    }
    let unit = isostate_core::courses::UNIT;
    let at = |p: [u16; 2]| Vec2::new(p[0] as f32 / unit, p[1] as f32 / unit);
    while known.through <= k {
        if let Some((whole, year)) = r.traffic.ways.year(known.through) {
            if whole {
                known.places.iter_mut().for_each(|p| *p = None);
                known.courses.clear();
                known.on.iter_mut().for_each(|o| *o = false);
            }
            for (c, p, _) in year.places {
                if let Some(slot) = known.places.get_mut(c as usize) {
                    *slot = Some(at(p));
                }
            }
            for (l, drawn, course) in year.links {
                if let Some(o) = known.on.get_mut(l as usize) {
                    *o = drawn;
                }
                if let Some(course) = course {
                    known.courses.insert(l, course.pts.iter().map(|&p| at(p)).collect());
                }
            }
        }
        let mut bits = vec![0u64; n4.div_ceil(64)];
        for (l, _) in known.on.iter().enumerate().filter(|x| *x.1) {
            bits[l / 64] |= 1 << (l % 64);
        }
        known.years.push(bits);
        known.through += 1;
    }
}

/// Whether cell `c` is a town's ground in year `k`, as the town's streets
/// are laid on it (`scatter::towns`).
pub(crate) fn town_ground(r: &Replay, k: usize, c: usize) -> bool {
    let off = k * r.n + c;
    if r.kept() {
        r.built[off] > 0
    } else {
        r.use_[off] == r.header.urban_use() || r.mix_a[off] == world::URBAN || r.mix_b[off] == world::URBAN
    }
}

thread_local! {
    /// In a test: draw every road by `road_segments`' rule, as before the
    /// roads the carts wore (as `ISOSTATE_WORN=off` does for a run).
    pub static ALL_IN_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// In a test: draw every link the carts wore as a road, whatever it carries now (`worn_links`).
    pub static WORN_IN_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the roads are drawn by wear (`drawn_links`): unless
/// `ISOSTATE_WORN=off` asks for the picture before, to set the two side by side.
pub fn by_wear() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    !ALL_IN_TEST.with(|a| a.get()) && !*OFF.get_or_init(|| std::env::var("ISOSTATE_WORN").is_ok_and(|v| v == "off"))
}

/// The roads drawn in year `k`, as (cell, neighbouring cell, level): of the links the carts wore
/// (`worn_links`), those that carry enough by cart (`carted`, `stays`) to be a road, at their own level 2 or
/// 3, or a path, at level `PATH`; the rest are left out. A trunk road or a bypass is a road
/// whatever it carries, and so is a link with both its ends on town ground, where it is a street.
pub fn drawn_links(r: &Replay, worn: &Worn, k: usize) -> Vec<(usize, usize, u8)> {
    let mut links = worn_links(r, worn, k);
    if !r.traffic.kept() || k >= r.filled.min(r.ny) || !by_wear() || WORN_IN_TEST.with(|a| a.get()) {
        return links;
    }
    let tr = &r.trans[k * r.n..(k + 1) * r.n];
    links.retain_mut(|(c, m, lv)| {
        let (c, m) = (*c, *m);
        if tr[c] & tr[m] & (64 | 128) != 0 || (town_ground(r, k, c) && town_ground(r, k, m)) {
            return true;
        }
        if stays(r, k, c, m, ROAD_CARRIES, ROAD_KEEPS) {
            return true;
        }
        *lv = PATH;
        stays(r, k, c, m, PATH_CARRIES, PATH_KEEPS)
    });
    links
}

/// The links the carts wore by year `k`, as (cell, neighbouring cell, level 2 or 3),
/// each link once and in the order `road_segments` gives them. A link
/// between two squares of made road or turnpike is drawn where the carts
/// wore it (`Worn`): where it has carried `WORN_WEIGHT` or more by cart in
/// `WORN_YEARS` of the last `WORN_WINDOW` years (a year of `WORN_HEAVY` or
/// more counting `HEAVY_COUNTS`; in the record's first years, in every year
/// so far), a diagonal as a diagonal; and once worn it stays drawn while
/// both its squares are made roads, until twenty years go by in which it
/// never carries `WORN_WEIGHT` (`WORN_FADE`). A trunk road's or a bypass's
/// link is drawn where `road_segments`' rule draws it, as always, so that
/// the state's roads keep their lines, and as a diagonal too where the carts
/// wore one. A run that kept no traffic (the traffic's rule off, or a record
/// made before 25 November 2026) has every road drawn by `road_segments`, and so
/// does a year past what the record holds.
///
/// A town's streets are laid along every road through its ground, worn or
/// not (`scatter::towns`), so that no street or house moves; where the
/// carts did not wear one, the town draws it as its own street, along its
/// houses and its built-up ground (`kept.rs`), and the country beyond has no
/// road there.
///
/// Which links are drawn is decided here alone; how a link is drawn (its
/// course, ribbon, bridges) is `route` and `year_nets`. The picture draws those of them with
/// traffic enough (`drawn_links`).
pub fn worn_links(r: &Replay, worn: &Worn, k: usize) -> Vec<(usize, usize, u8)> {
    let today = road_segments(r, k);
    if !r.traffic.kept() || k >= r.filled.min(r.ny) || !by_wear() {
        return today;
    }
    let mut known = worn.known.lock().unwrap();
    // (the simulation's own links drawn, where the run keeps its ways' log: the same links
    // by the same rule, `the_roads_drawn_are_those_the_carts_wore_and_close_few_squares`)
    let log = logged(r);
    if log {
        read_through(r, &mut known, k);
    } else {
        wear_through(r, worn, &mut known, k);
    }
    let (w, h, n) = (r.w, r.h, r.n);
    let tr = &r.trans[k * n..(k + 1) * n];
    let state = |c: usize, m: usize| (tr[c] & 64 != 0 && tr[m] & 64 != 0) || (tr[c] & 128 != 0 && tr[m] & 128 != 0);
    let mut today = today.into_iter().peekable();
    let mut out = Vec::new();
    for c in 0..n {
        if tr[c] & 3 < 2 {
            continue;
        }
        let (x, y) = ((c % w) as isize, (c / w) as isize);
        for (s, (dx, dy)) in isostate_core::traffic::SLOTS.into_iter().enumerate() {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || nx >= w as isize || ny >= h as isize {
                continue;
            }
            let m = ny as usize * w + nx as usize;
            let lv = (tr[c] & 3).min(tr[m] & 3);
            if lv < 2 {
                continue;
            }
            // (road_segments gives the same links in the same order, less some diagonals)
            let drawn_today = today.next_if(|&(a, b, _)| a == c && b == m).is_some();
            let keep = (!log && state(c, m) && drawn_today) || known.worn(k, c * 4 + s);
            if keep {
                out.push((c, m, lv));
            }
        }
    }
    out
}

/// Go through the record's years up to `k` for `Worn`. In the record's
/// first `WORN_YEARS` years a link is worn by carrying `WORN_WEIGHT` in
/// every year so far: the island's roads are older than the record, and
/// what the carts use from its first year is all there is to go by.
fn wear_through(r: &Replay, worn: &Worn, known: &mut WornKnown, k: usize) {
    let (n, rule) = (r.n, worn.rule);
    if known.on.len() != n * 4 {
        *known = WornKnown { through: 0, count: vec![0; n * 4], bits: vec![0; n * 4], heavy: vec![0; n * 4], on: vec![false; n * 4], years: Vec::new(), ..Default::default() };
    }
    if known.logged {
        *known = WornKnown::default();
    }
    let window = rule.window.min(32);
    let mask = if window == 0 { 0 } else { u32::MAX >> (32 - window) };
    while known.through <= k {
        let y = known.through;
        // (in the record's first years, every year so far)
        let need = rule.years.min(y as u16 + 1);
        let full = window == 0 || y + 1 >= window as usize;
        let mut year = vec![0u64; (n * 4).div_ceil(64)];
        for c in 0..n {
            for s in 0..4 {
                let l = c * 4 + s;
                let w = if r.traffic.mode(n, y, c, s) == isostate_core::traffic::CART { r.traffic.weight(n, y, c, s) } else { 0.0 };
                let (wore, heavy) = (w >= rule.weight, w >= WORN_HEAVY.max(rule.weight));
                let count = if window == 0 {
                    known.count[l] = known.count[l].saturating_add(if heavy { HEAVY_COUNTS } else { wore as u16 });
                    known.count[l]
                } else {
                    known.bits[l] = (known.bits[l] << 1) | wore as u32;
                    known.heavy[l] = (known.heavy[l] << 1) | heavy as u32;
                    ((known.bits[l] & mask).count_ones() + (HEAVY_COUNTS as u32 - 1) * (known.heavy[l] & mask).count_ones()) as u16
                };
                if !known.on[l] && count >= need {
                    known.on[l] = true;
                } else if known.on[l] && rule.fade > 0 && full && count < rule.fade {
                    known.on[l] = false;
                }
                if known.on[l] {
                    year[l / 64] |= 1 << (l % 64);
                }
            }
        }
        known.years.push(year);
        known.through += 1;
    }
}

/// How many squares of four cells the links close: blocks of four cells
/// whose four sides (the links between them east and south) are all drawn,
/// a square 2 km on a side. The measure of the lattice in the picture.
pub fn closed_squares(w: usize, h: usize, links: &[(usize, usize, u8)]) -> usize {
    let mut side = vec![[false; 2]; w * h];
    for &(c, m, _) in links {
        if m == c + 1 {
            side[c][0] = true;
        } else if m == c + w {
            side[c][1] = true;
        }
    }
    (0..w * h).filter(|&c| c % w + 1 < w && c / w + 1 < h && side[c][0] && side[c][1] && side[c + 1][1] && side[c + w][0]).count()
}

/// The roads of a year measured (`measure`): how many links today's rule
/// (`road_segments`) draws and how many squares they close, the same for
/// the links the carts wore (`worn_links`, before any is left out or drawn as a path for what it
/// carries), and where the year's carting
/// went: the weight carried by cart times the length of the link, on the
/// links drawn, on made roads not drawn, and on tracks and open ground.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RoadMeasure {
    pub year: i32,
    pub today: usize,
    pub today_closed: usize,
    pub drawn: usize,
    pub closed: usize,
    /// the closed squares with a cell of town ground among their four
    pub closed_town: usize,
    /// diagonals drawn that today's rule leaves out
    pub diagonals: usize,
    pub carted_drawn: f64,
    pub carted_road_not_drawn: f64,
    pub carted_track: f64,
}

/// Measure the roads of year `k` (`RoadMeasure`), by the rule `worn`.
pub fn measure(r: &Replay, worn: &Worn, k: usize) -> RoadMeasure {
    let today = road_segments(r, k);
    let drawn = worn_links(r, worn, k);
    let (w, n) = (r.w, r.n);
    let tr = &r.trans[k * n..(k + 1) * n];
    let on_town = |c: usize| town_ground(r, k, c);
    let mut side = vec![[false; 2]; n];
    for &(c, m, _) in &drawn {
        if m == c + 1 {
            side[c][0] = true;
        } else if m == c + w {
            side[c][1] = true;
        }
    }
    let closed: Vec<usize> = (0..n).filter(|&c| c % w + 1 < w && c / w + 1 < r.h && side[c][0] && side[c][1] && side[c + 1][1] && side[c + w][0]).collect();
    let set: std::collections::HashSet<(usize, usize)> = drawn.iter().map(|&(c, m, _)| (c, m)).collect();
    let was: std::collections::HashSet<(usize, usize)> = today.iter().map(|&(c, m, _)| (c, m)).collect();
    let mut out = RoadMeasure {
        year: r.y0 + k as i32,
        today: today.len(),
        today_closed: closed_squares(w, r.h, &today),
        drawn: drawn.len(),
        closed: closed.len(),
        closed_town: closed.iter().filter(|&&c| [c, c + 1, c + w, c + w + 1].into_iter().any(on_town)).count(),
        diagonals: drawn.iter().filter(|&&(c, m, _)| m != c + 1 && m != c + w && !was.contains(&(c, m))).count(),
        ..Default::default()
    };
    if !r.traffic.kept() {
        return out;
    }
    for c in 0..n {
        for s in 0..4 {
            let Some(m) = isostate_core::traffic::other_end(w, r.h, c, s) else { continue };
            if r.traffic.mode(n, k, c, s) != isostate_core::traffic::CART {
                continue;
            }
            let carted = r.traffic.weight(n, k, c, s) as f64 * isostate_core::traffic::slot_len(s);
            if set.contains(&(c, m)) {
                out.carted_drawn += carted;
            } else if (tr[c] & 3).min(tr[m] & 3) >= 2 {
                out.carted_road_not_drawn += carted;
            } else {
                out.carted_track += carted;
            }
        }
    }
    out
}

/// The roads of year `k` by what they carry (`ISOSTATE_ROADS`, from `carts::maybe_check`), as a
/// line to print: how many links the carts wore, how many of them are drawn as a road, as a path
/// and not at all, and what share of the links carries less than each of some weights a year.
pub fn kinds_check(r: &Replay, worn: &Worn, k: usize) -> String {
    let all = worn_links(r, worn, k);
    let drawn = drawn_links(r, worn, k);
    let paths = drawn.iter().filter(|l| l.2 == PATH).count();
    let n = all.len().max(1) as f32;
    let carries: Vec<f32> = all.iter().map(|&(c, m, _)| carted(r, k, c, m)).collect();
    let under: Vec<String> = [1.0, 1500.0, 3000.0, 4000.0, 6000.0, 9000.0, 12_000.0, 20_000.0, 40_000.0, 80_000.0, 200_000.0].iter().map(|&w| format!("{:.0}: {:.0}%", w, 100.0 * carries.iter().filter(|&&x| x < w).count() as f32 / n)).collect();
    // (of those that carry nothing by cart, how many carry by another way in the year)
    let other = all.iter().zip(&carries).filter(|&(&(c, m, _), &x)| x < 1.0 && isostate_core::traffic::link(r.w, c.min(m), c.max(m)).is_some_and(|(o, s)| r.traffic.weight(r.n, k, o, s) > 0.0)).count();
    // (and the parishes' bridges over rivers, which stand for good, by what is drawn over them now)
    let level: std::collections::HashMap<(usize, usize), u8> = drawn.iter().map(|&(c, m, lv)| ((c, m), lv)).collect();
    let mut bridged = [0usize; 3];
    for &(c, m, _) in all.iter().filter(|l| r.crossed(l.0, l.1, k) == Crossed::Bridge) {
        bridged[match level.get(&(c, m)) { Some(&PATH) => 1, Some(_) => 0, None => 2 }] += 1;
    }
    // (where a town's street goes on as a path, to aim pictures at)
    let out_of: Vec<usize> = drawn.iter().filter(|l| l.2 == PATH && town_ground(r, k, l.0) != town_ground(r, k, l.1)).map(|l| if town_ground(r, k, l.0) { l.0 } else { l.1 }).collect();
    let at: Vec<String> = out_of.iter().take(40).map(|c| format!("{},{}", c % r.w, c / r.w)).collect();
    format!("kinds {}: river bridges on roads, paths and links not drawn {bridged:?}; {} links worn, {other} of them with loads by boat or rail and none by cart; {} drawn as roads ({:.0}%), {paths} as paths ({:.0}%), {} not drawn ({:.0}%); links carrying less by cart a year than {}; {} paths out of a town, the first at {}", r.y0 + k as i32, all.len(), drawn.len() - paths, 100.0 * (drawn.len() - paths) as f32 / n, 100.0 * paths as f32 / n, all.len() - drawn.len(), 100.0 * (all.len() - drawn.len()) as f32 / n, under.join(", "), out_of.len(), at.join(" "))
}

/// Where the railway has sidings in year `k`: two at a big town's station,
/// one at a middling town's, and one in a cell where three works or more
/// stand by the line.
fn sidings(r: &Replay, cen: &[(f32, f32)], k: usize) -> Vec<crate::rails::Sidings> {
    let railed = |c: usize| r.trans[k * r.n + c] & 4 != 0;
    let middle = |c: usize| bevy::math::Vec2::new(cen[c].0, cen[c].1);
    let mut out: Vec<crate::rails::Sidings> = Vec::new();
    for t in 0..r.n_towns.min(r.header.towns.len()) {
        let node = r.header.towns[t].node;
        let urban = r.town_urban[k * r.n_towns + t];
        if r.town_active[k * r.n_towns + t] != 0 && railed(node) && urban > 3000.0 {
            out.push((node, if urban > 12000.0 { 2 } else { 1 }, middle(node)));
        }
    }
    let mut works: std::collections::HashMap<usize, usize> = Default::default();
    for (f, firm) in r.header.firms.iter().enumerate() {
        let (first, len, off) = (r.firm_first[f].max(0) as usize, r.firm_len[f].max(0) as usize, r.firm_off[f].max(0) as usize);
        if railed(firm.cell) && k >= first && k < first + len && r.firm_k[off + k - first] > 0.0 {
            *works.entry(firm.cell).or_default() += 1;
        }
    }
    let mut districts: Vec<usize> = works.into_iter().filter(|&(c, n)| n >= 3 && !out.iter().any(|s| s.0 == c)).map(|(c, _)| c).collect();
    districts.sort_unstable();
    out.extend(districts.into_iter().map(|c| (c, 1, middle(c))));
    out
}

/// What the roads of year `k` do about standing water (`ISOSTATE_ROADS`,
/// from `carts::maybe_check`), as lines to print: how many links the picture
/// before this stage left out, how many now go round and how many cross on a
/// causeway (with the longest), how those links cross rivers, and how many
/// lie on standing water with nothing under them (none, if all is well);
/// and how long it takes to find every link's way that year with none of the
/// ways round water kept from before.
pub fn water_check(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize) -> Vec<String> {
    g.detours.forget();
    let t0 = std::time::Instant::now();
    let segs = drawn_links(r, &g.worn, k);
    for &(c, m, _) in &segs {
        route(g, Vec2::new(cen[c].0, cen[c].1), Vec2::new(cen[m].0, cen[m].1), r.round());
    }
    let cold = t0.elapsed().as_secs_f64() * 1000.0;
    let t0 = std::time::Instant::now();
    for &(c, m, _) in &segs {
        route(g, Vec2::new(cen[c].0, cen[c].1), Vec2::new(cen[m].0, cen[m].1), r.round());
    }
    let warm = t0.elapsed().as_secs_f64() * 1000.0;
    let (mut links, mut main) = (0, 0);
    let (mut left, mut left_main) = (0, 0);
    let (mut wet, mut wet_main, mut roundw, mut round_main, mut over, mut over_main) = (0, 0, 0, 0, 0, 0);
    let (mut bare, mut bare_main, mut bare_len) = (0, 0, 0.0f32);
    let mut kinds = [0usize; 4];
    let mut extra = 0.0f32;
    let mut faults: Vec<(f32, Vec2, Vec2, bool, bool)> = Vec::new();
    let mut over_lake = 0;
    let mut rounds: Vec<(f32, Vec2, bool)> = Vec::new();
    let mut bares: Vec<(f32, Vec2, OnWater)> = Vec::new();
    for (c, m, lv) in segs {
        let (a, b) = (Vec2::new(cen[c].0, cen[c].1), Vec2::new(cen[m].0, cen[m].1));
        links += 1;
        main += (lv == 3) as usize;
        if was_left_out(g, a, b) {
            left += 1;
            left_main += (lv == 3) as usize;
        }
        let way = route(g, a, b, r.round());
        if way.water == OnWater::None {
            continue;
        }
        wet += 1;
        wet_main += (lv == 3) as usize;
        let len = |pts: &[Vec2]| pts.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
        let further = len(&way.pts) - len(&route_rivers(g, a, b, r.round()).pts);
        if !way.crossings.is_empty() {
            kinds[r.crossed(c, m, k) as usize] += 1;
        }
        let runs = causeways(g, &way);
        match way.water {
            OnWater::Round => {
                roundw += 1;
                round_main += (lv == 3) as usize;
                extra += further;
                rounds.push((further, a.lerp(b, 0.5), lv == 3));
            }
            _ => {
                over += 1;
                over_main += (lv == 3) as usize;
                let water: f32 = runs.iter().map(|(p, q, _)| p.distance(*q)).sum();
                // (over a lake where a causeway's top stands above the sea's)
                let lake = runs.iter().any(|r| r.2 > CAUSEWAY_TOP + 1e-4);
                over_lake += lake as usize;
                faults.push((water, runs.first().map_or(a, |x| x.0), a.lerp(b, 0.5), lv == 3, lake));
            }
        }
        // on standing water with no causeway under it, looked at every 0.01 of a cell
        let mut here = 0.0f32;
        for w in way.pts.windows(2) {
            let n = ((w[0].distance(w[1]) / 0.01).ceil() as usize).max(1);
            for i in 0..=n {
                let p = w[0].lerp(w[1], i as f32 / n as f32);
                let carried = runs.iter().any(|&(s, e, _)| {
                    let se = e - s;
                    let u = (p - s).dot(se) / se.length_squared().max(1e-12);
                    (-1e-3..=1.0 + 1e-3).contains(&u) && p.distance(s + se * u.clamp(0.0, 1.0)) < 1e-3
                });
                if world::height_at(g, p.x, p.y) < 0.0 && !carried {
                    here += w[0].distance(w[1]) / n as f32;
                }
            }
        }
        if here > 0.0 {
            bares.push((here, a.lerp(b, 0.5), way.water));
            bare += 1;
            bare_main += (lv == 3) as usize;
            bare_len += here;
        }
    }
    faults.sort_by(|x, y| y.0.total_cmp(&x.0));
    let at = |p: Vec2| format!("{:.2},{:.2}", p.x, p.y);
    let year = r.y0 + k as i32;
    let mut out = vec![
        format!("water {year}: {links} links ({main} main); the picture before left out {left} ({left_main} main); standing water on the way of {wet} ({wet_main} main): {roundw} ({round_main} main) go round on dry ground, {:.1} cells further in all, and {over} ({over_main} main) cross on a causeway ({over_lake} of them over a lake), {:.2} cells of it; of those links, {} also cross a river on a bridge, {} by a ford, {} by a ferry, {} with no crossing in the books (forded or ferried by width); on standing water with nothing under them: {bare} links ({bare_main} main), {bare_len:.3} cells; every link's way found in {cold:.1} ms with no way round water kept, {warm:.1} ms with them kept",
            extra, faults.iter().map(|f| f.0).sum::<f32>(), kinds[Crossed::Bridge as usize], kinds[Crossed::Ford as usize], kinds[Crossed::Ferry as usize], kinds[Crossed::Unbuilt as usize]),
    ];
    for (water, p, mid, is_main, lake) in &faults {
        out.push(format!("  causeway at {} for {:.3} cells over {}, on the link through {}{}", at(*p), water, if *lake { "a lake" } else { "the tide" }, at(*mid), if *is_main { ", a main road" } else { "" }));
    }
    for (len, mid, water) in &bares {
        out.push(format!("  on standing water with nothing under it for {:.3} cells, the link through {} ({water:?})", len, at(*mid)));
    }
    rounds.sort_by(|x, y| y.0.total_cmp(&x.0));
    for (further, mid, is_main) in &rounds {
        out.push(format!("  round the water on the link through {}, {:.3} cells further{}", at(*mid), further, if *is_main { ", a main road" } else { "" }));
    }
    out
}

pub fn year_nets(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize, lk: &Look) -> Nets {
    world::timed("year nets", || year_nets_inner(r, g, cen, k, lk))
}

/// How far from its end a road begins to narrow, in cells: most of its last link. Its load begins in
/// the square it ends in, a little from each field, so a road of full width cut off there looked
/// broken off (21 December 2026). Picked by hand.
const TAPER: f32 = 0.8;

/// A road's width `d` cells from an end of it: a path's at the end itself, its own from `TAPER` on.
fn tapered(width: f32, d: f32) -> f32 {
    let t = (d / TAPER).clamp(0.0, 1.0);
    road_width(PATH) + (width - road_width(PATH)) * t
}

/// The squares where a road ends: one drawn road comes to them and no more, off town ground, whose
/// streets take it on.
fn road_ends(r: &Replay, k: usize, drawn: &[(usize, usize, u8)]) -> std::collections::HashSet<usize> {
    let mut meet: std::collections::HashMap<usize, u32> = std::collections::HashMap::new();
    for &(c, m, _) in drawn.iter().filter(|l| l.2 != PATH) {
        *meet.entry(c).or_default() += 1;
        *meet.entry(m).or_default() += 1;
    }
    meet.into_iter().filter(|&(c, n)| n == 1 && !town_ground(r, k, c)).map(|(c, _)| c).collect()
}

fn year_nets_inner(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize, lk: &Look) -> Nets {
    let (mut roads, mut paths) = (Builder::default(), Builder::default());
    // the railways are graded curves with their own works (rails.rs)
    let rails = crate::rails::track(&crate::rails::year(r, g, cen, k), g, lk, &sidings(r, cen, k));
    let (lane, main) = (*lk.ground.lane_dust, *lk.ground.road_gravel);
    // highways (the core's docs/rules/highways.md): the record marks a trunk road's
    // square 64 and a bypass's 128; a link between two such squares is drawn in
    // tarmac, a bypass's paler, until their look is drawn (a later piece)
    let tr = &r.trans[k * r.n..(k + 1) * r.n];
    let drawn = drawn_links(r, &g.worn, k);
    let ends = road_ends(r, k, &drawn);
    for (c, m, lv) in drawn {
        let b = if lv == PATH { &mut paths } else { &mut roads };
        let trunk = tr[c] & 64 != 0 && tr[m] & 64 != 0;
        let colour = match (trunk, tr[c] & 128 != 0 || tr[m] & 128 != 0) {
            (true, true) => *lk.ground.tarmac_worn,
            (true, false) => *lk.ground.tarmac,
            _ if lv == 3 => main,
            _ => lane,
        };
        // (its course, fixed the year it was first drawn: a curve through the meeting places,
        // or round the meanders its straight line cuts; on the new land round a lake or a
        // tideway, or over it on a causeway)
        let way = course(r, g, cen, c, m, k);
        // (a road narrows to a path's width where it ends, `TAPER`)
        let tips: Vec<Vec2> = [c, m]
            .into_iter()
            .filter(|e| lv != PATH && ends.contains(e))
            .filter_map(|e| {
                // (the end of its course that lies in that square)
                let mid = Vec2::new(cen[e].0, cen[e].1);
                [way.pts.first()?, way.pts.last()?].into_iter().min_by(|p, q| p.distance(mid).total_cmp(&q.distance(mid))).copied()
            })
            .collect();
        let lay = |b: &mut Builder, line: &[Vec3], colour| {
            if tips.is_empty() {
                return b.ribbon(line, road_width(lv), colour);
            }
            let widths: Vec<f32> = line.iter().map(|p| tapered(road_width(lv), tips.iter().map(|t| t.distance(Vec2::new(p.x, p.z))).fold(f32::INFINITY, f32::min))).collect();
            b.ribbon_var(line, &widths, colour);
        };
        if way.span == f32::INFINITY {
            // (where it fords a river, or is ferried, the ribbon stops at each bank, and a ford's bar lies under
            // the water between: laid on across, the ribbon stood over the water, and a ford read
            // as a road that crossed the river on nothing)
            if r.crossed(c, m, k) != Crossed::Bridge && !way.crossings.is_empty() {
                for pts in off_the_fords(&way, road_width(lv)) {
                    lay(b, &way_line(g, &Way { pts, crossings: Vec::new(), water: way.water, span: way.span }), colour);
                }
                continue;
            }
            lay(b, &way_line(g, &way), colour);
            continue;
        }
        // (a way that meets standing water: no road is laid on the water a ferry crosses)
        for pts in dry_lengths(g, &way) {
            let pts: Vec<(f32, f32)> = pts.iter().map(|p| (p.x, p.y)).collect();
            lay(b, &drape(g, &pts, ROAD_LIFT), colour);
        }
    }
    canals(r, g, cen, k, lk, &mut roads);
    Nets { roads, paths, rails }
}

/// How far a canal runs beside the roads' meeting place of each square it passes, in cells (some
/// 180 m), so that it lies beside the roads between two squares and not under them.
const CANAL_ASIDE: Vec2 = Vec2::new(0.065, 0.065);
/// The width of a canal's water, and of its cut with a towpath either side, in cells (as wide as a
/// lane, and a main road, as the view draws them: a canal was some 10 m of water and two paths).
const CANAL_WATER: f32 = 0.016;
const CANAL_CUT: f32 = 0.03;
/// How far under the roads' ribbons a canal's lie, so that a road crosses over one as on a bridge.
const CANAL_UNDER: f32 = 0.0008;

/// The spots a canal between two squares is drawn through: from beside the meeting place of the
/// one (`CANAL_ASIDE`) to beside the other's.
pub fn canal_line(cen: &[(f32, f32)], a: usize, b: usize) -> (Vec2, Vec2) {
    (Vec2::new(cen[a].0, cen[a].1) + CANAL_ASIDE, Vec2::new(cen[b].0, cen[b].1) + CANAL_ASIDE)
}

/// The canals of year `k` (the core's docs/rules/canals.md), on the ground in every view as the
/// roads are, from the links the run keeps (`Header::canals`), never guessed between squares that
/// both have one: each open link a cut with its water and a towpath either side, each link being
/// dug its cut of bare clay, laid under the roads, and none on standing water. A link the run
/// dug on a course runs on it (`canal_way`), with a lock wherever its water steps
/// enough (`canal_locks`) and a wharf where it ends on a town's ground (`canal_wharf`); one with no
/// course is drawn straight beside the roads (`canal_line`).
fn canals(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize, lk: &Look, b: &mut Builder) {
    use crate::replay::CanalStands;
    let year = r.y0 + k as i32;
    for l in &r.header.canals.links {
        let stands = l.stands(year);
        if stands == CanalStands::No || l.a >= cen.len() || l.b >= cen.len() {
            continue;
        }
        let line = canal_way(cen, l);
        let (runs, aqueducts) = canal_runs(g, &line);
        for pts in runs {
            let cut = drape(g, &pts, ROAD_LIFT - 2.0 * CANAL_UNDER);
            match stands {
                CanalStands::Open => {
                    b.ribbon(&cut, CANAL_CUT, *lk.ground.lane_dust);
                    b.ribbon(&drape(g, &pts, ROAD_LIFT - CANAL_UNDER), CANAL_WATER, *lk.water.river);
                }
                _ => b.ribbon(&cut, CANAL_CUT, *lk.ground.spoil_clay),
            }
        }
        for (p, q) in aqueducts {
            canal_aqueduct(g, lk, b, p, q, stands == CanalStands::Open);
        }
        if stands != CanalStands::Open {
            continue;
        }
        for (c, at, along) in [(l.a, line[0], line[1] - line[0]), (l.b, line[line.len() - 1], line[line.len() - 2] - line[line.len() - 1])] {
            if town_ground(r, k, c) && world::height_at(g, at.x, at.y) > 0.02 {
                canal_wharf(g, lk, b, at, along.normalize_or(Vec2::X));
            }
        }
    }
    for (at, along) in canal_locks(&open_canals(r, year)) {
        if world::height_at(g, at.x, at.y) > 0.02 && world::water_dist(g, at.x, at.y) > 0.0 {
            canal_lock(g, lk, b, at, along);
        }
    }
}

/// The longest a canal is carried over a river on an aqueduct, in cells (some 600 m): a gap in its
/// dry ground any longer is water it is let into, the sea, a lake or a river's mouth.
const AQUEDUCT_MAX: f32 = 0.3;

/// A canal's line cut into its dry lengths, where it is drawn on the ground, and the stretches
/// between two of them where it crosses a river (`AQUEDUCT_MAX`), each from the last dry spot
/// to the next. A canal ends where it meets the sea, a lake or a river it is let into.
pub fn canal_runs(g: &Ground, line: &[Vec2]) -> (Vec<Vec<(f32, f32)>>, Vec<(Vec2, Vec2)>) {
    let mut dense = vec![line[0]];
    for w in line.windows(2) {
        let n = ((w[0].distance(w[1]) / 0.02).ceil() as usize).max(1);
        dense.extend((1..=n).map(|i| w[0].lerp(w[1], i as f32 / n as f32)));
    }
    let land = |at: Vec2| world::height_at(g, at.x, at.y) > 0.02;
    let dry: Vec<bool> = dense.iter().map(|&at| land(at) && world::water_dist(g, at.x, at.y) > 0.0).collect();
    let (mut runs, mut aqueducts) = (Vec::new(), Vec::new());
    let mut i = 0;
    while i < dense.len() {
        let mut j = i;
        while j < dense.len() && dry[j] == dry[i] {
            j += 1;
        }
        if dry[i] {
            if j - i > 1 {
                runs.push(dense[i..j].iter().map(|p| (p.x, p.y)).collect());
            }
        } else if i > 0 && j < dense.len() && dense[i - 1].distance(dense[j]) <= AQUEDUCT_MAX && dense[i..j].iter().all(|&p| land(p)) {
            aqueducts.push((dense[i - 1], dense[j]));
        }
        i = j;
    }
    (runs, aqueducts)
}

/// The canals of year `k`, each link's line as it is drawn (`canal_way`), and whether it is open:
/// for what keeps off them (the trees and houses) and the roads' bridges over them. An open
/// link's end on a town's ground has its basin (`canal_wharf`), as two lines more along its sides,
/// which the trees and houses keep off and the roads are not bridged over.
pub fn canal_lines(r: &Replay, cen: &[(f32, f32)], k: usize) -> Vec<(Vec<Vec2>, bool)> {
    use crate::replay::CanalStands;
    let year = r.y0 + k as i32;
    let mut out = Vec::new();
    for l in r.header.canals.links.iter().filter(|l| l.a < cen.len() && l.b < cen.len()) {
        let stands = l.stands(year);
        if stands == CanalStands::No {
            continue;
        }
        let line = canal_way(cen, l);
        if stands == CanalStands::Open && line.len() >= 2 {
            let n = line.len();
            for (c, at, along) in [(l.a, line[0], line[1] - line[0]), (l.b, line[n - 1], line[n - 2] - line[n - 1])] {
                if town_ground(r, k, c) {
                    let along = along.normalize_or(Vec2::X);
                    let side = Vec2::new(-along.y, along.x) * 0.5 * (BASIN_WATER - CANAL_WATER);
                    for s in [side, -side] {
                        // (not open, so that no road is bridged over a basin's side)
                        out.push((vec![at + s, at + s + along * BASIN_LONG], false));
                    }
                }
            }
        }
        out.push((line, stands == CanalStands::Open));
    }
    out
}

/// The straight lengths of a year's open canals (`canal_lines`), in their order, by the squares
/// they lie in, for the roads' bridges over them.
pub struct OpenCanals {
    lengths: Vec<(Vec2, Vec2)>,
    near: crate::near::Near,
}

impl OpenCanals {
    pub fn of(lines: &[(Vec<Vec2>, bool)], w: usize, h: usize) -> OpenCanals {
        let lengths: Vec<(Vec2, Vec2)> = lines.iter().filter(|(_, open)| *open).flat_map(|(line, _)| line.windows(2).map(|c| (c[0], c[1]))).collect();
        let mut near = crate::near::Near::over(w, h, 4);
        for (i, &(p, q)) in lengths.iter().enumerate() {
            near.put(i, p.min(q), p.max(q));
        }
        OpenCanals { lengths, near }
    }
}

/// The bridges that carry a road's way over the open canals (`OpenCanals`): one
/// wherever the two cross on dry ground, a hump of stone over the cut, as a road's over a river.
/// (Each length of the way is set against the canals' lengths in the squares it lies in. Set
/// against every length of every canal it was 20 of the 37 s of a year's scenery in 1950.)
pub fn canal_bridges(g: &Ground, way: &Way, canals: &OpenCanals, main: bool, detail: impl Fn(Vec2) -> Detail) -> Vec<RoadBridge> {
    let mut out = Vec::new();
    if canals.lengths.is_empty() {
        return out;
    }
    let mut close = Vec::new();
    for w in way.pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (lo, hi) = (a.min(b), a.max(b));
        canals.near.touching(lo, hi, &mut close);
        for &c in &close {
            let (p, q) = canals.lengths[c];
            if p.min(q).cmpgt(hi).any() || p.max(q).cmplt(lo).any() {
                continue;
            }
            let (r_, s_) = (b - a, q - p);
            let den = r_.perp_dot(s_);
            if den.abs() < 1e-9 {
                continue;
            }
            let (t, u) = ((p - a).perp_dot(s_) / den, (p - a).perp_dot(r_) / den);
            if !(0.0..=1.0).contains(&t) || !(0.0..=1.0).contains(&u) {
                continue;
            }
            let at = a + r_ * t;
            if world::height_at(g, at.x, at.y) <= 0.02 || world::water_dist(g, at.x, at.y) <= 0.0 {
                continue;
            }
            let along = r_.normalize_or(Vec2::X);
            // (a road that crosses aslant has further to go from side to side, up to three times as far)
            let half = 0.5 * CANAL_CUT / along.perp_dot(s_.normalize_or(Vec2::X)).abs().max(0.34);
            let level = world::height_at(g, at.x, at.y).max(0.0) + ROAD_LIFT - CANAL_UNDER;
            out.push(RoadBridge { at, along, half, level, main, detail: detail(at) });
        }
    }
    out
}

/// An aqueduct carrying a canal over a river from `p` to `q`, its last dry spots on either bank:
/// a stone trough on piers at the higher bank's level, its water in it once the canal is open.
fn canal_aqueduct(g: &Ground, lk: &Look, b: &mut Builder, p: Vec2, q: Vec2, open: bool) {
    let along = (q - p).normalize_or(Vec2::X);
    let (p, q) = (p - along * 0.01, q + along * 0.01);
    let deck = world::height_at(g, p.x, p.y).max(world::height_at(g, q.x, q.y)).max(0.0) + ROAD_LIFT - CANAL_UNDER;
    let side = Vec2::new(-along.y, along.x) * (0.5 * CANAL_WATER + 0.5 * LOCK_WALL);
    let stone = *lk.rail.stone;
    let (len, yaw) = (p.distance(q), along.y.atan2(along.x));
    let mid = p.lerp(q, 0.5);
    let wide = CANAL_WATER + 2.0 * LOCK_WALL;
    // the trough's floor and its two walls
    b.block(Vec3::new(mid.x, deck - 0.004, mid.y), len, wide, 0.004, -yaw, stone, Some(stone), 0.0);
    for s in [side, -side] {
        b.beam(Vec3::new(p.x + s.x, deck + 0.5 * LOCK_WALL, p.y + s.y), Vec3::new(q.x + s.x, deck + 0.5 * LOCK_WALL, q.y + s.y), LOCK_WALL, stone);
    }
    if open {
        b.ribbon(&[Vec3::new(p.x, deck, p.y), Vec3::new(q.x, deck, q.y)], CANAL_WATER, *lk.water.river);
    }
    // its piers, standing in the river and on its banks
    let n = ((len / 0.05).ceil() as usize).max(1);
    for i in 0..=n {
        let at = p.lerp(q, i as f32 / n as f32);
        let foot = world::height_at(g, at.x, at.y).max(0.0) - 0.002;
        if deck - 0.004 > foot {
            b.block(Vec3::new(at.x, foot, at.y), 0.01, wide, deck - 0.004 - foot, -yaw, stone, Some(stone), 0.002);
        }
    }
}

/// The line a link of canal is drawn on: its course as the run dug it, eased as a road's is
/// (the core's `courses::eased`), or, where it has none, straight beside the roads (`canal_line`).
pub fn canal_way(cen: &[(f32, f32)], l: &crate::replay::CanalLink) -> Vec<Vec2> {
    if l.pts.len() >= 2 {
        let at: Vec<(f32, f32)> = l.pts.iter().map(|&p| isostate_core::courses::CourseBook::at(p)).collect();
        isostate_core::courses::eased(&at).into_iter().map(|(x, y)| Vec2::new(x, y)).collect()
    } else {
        let (p, q) = canal_line(cen, l.a, l.b);
        vec![p, q]
    }
}

/// A step of a canal's water, a lock or a few in the simulation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    /// the spot, and the way the canal runs there toward the higher water
    pub at: Vec2,
    pub up: Vec2,
    /// the water's level under it and over it, in decimetres
    pub low: i32,
    pub high: i32,
    /// the link of canal it is on, by its place in the run's list
    pub link: usize,
}

/// One climb of a canal: the steps of its water from where it turns to rise (or to fall) to where
/// it turns back, however many squares it runs through and however far apart they are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Climb {
    pub steps: Vec<Step>,
}

impl Climb {
    /// How far the water steps over the whole climb, in metres.
    pub fn rise(&self) -> f32 {
        self.steps.iter().map(|s| s.high - s.low).sum::<i32>() as f32 / 10.0
    }
    /// The steps a lock is drawn at: those that pass a line of the level, one every `LOCK_SHOWN_M`
    /// of height above the sea, so that a lock stays where it is when a new canal lengthens the
    /// climb; on a climb that passes none, the step half way up; and none at all on a climb of less
    /// than `LOCK_LEAST_M`.
    pub fn locks(&self) -> Vec<Step> {
        if self.rise() < LOCK_LEAST_M {
            return Vec::new();
        }
        let every = (LOCK_SHOWN_M * 10.0) as i32;
        let line = |level: i32| (level + every / 2).div_euclid(every);
        let out: Vec<Step> = self.steps.iter().copied().filter(|s| line(s.low) != line(s.high)).collect();
        if !out.is_empty() {
            return out;
        }
        let half = self.steps.iter().map(|s| s.high - s.low).sum::<i32>() / 2;
        let mut done = 0;
        self.steps.iter().copied().find(|s| { done += s.high - s.low; done >= half }).into_iter().collect()
    }
}

/// The canals of `links` (each with its place in the run's list) as whole lines of water, square
/// after square: each point's spot, the water's level there in decimetres, and the link it is of.
/// Links that end at one square's canal point are joined there two and two, the two that run on
/// most nearly straight first, so that a climb is the canal's and not one square's.
fn canal_waters(links: &[(usize, &crate::replay::CanalLink)]) -> Vec<Vec<(Vec2, i32, usize)>> {
    let own: Vec<Vec<(Vec2, i32, usize)>> = links.iter().map(|&(i, l)| {
        let at: Vec<(f32, f32)> = l.pts.iter().map(|&p| isostate_core::courses::CourseBook::at(p)).collect();
        if at.len() < 2 {
            return Vec::new();
        }
        let sp = isostate_core::courses::spaced(&at);
        if sp.len() != l.levels.len() {
            return Vec::new();
        }
        sp.into_iter().zip(&l.levels).map(|((x, y), &v)| (Vec2::new(x, y), v as i32, i)).collect()
    }).collect();
    // the links' ends by square: (link, whether its far end), and which way each sets out from it
    let mut ends: std::collections::BTreeMap<usize, Vec<(usize, bool, Vec2)>> = Default::default();
    for (j, (&(_, l), w)) in links.iter().zip(&own).enumerate() {
        if let [first, second, ..] = w[..] {
            let (last, before) = (w[w.len() - 1], w[w.len() - 2]);
            ends.entry(l.a).or_default().push((j, false, (second.0 - first.0).normalize_or(Vec2::X)));
            ends.entry(l.b).or_default().push((j, true, (before.0 - last.0).normalize_or(Vec2::X)));
        }
    }
    let mut on: std::collections::HashMap<(usize, bool), (usize, bool)> = Default::default();
    for v in ends.values() {
        let mut pairs: Vec<(f32, usize, usize)> = (0..v.len()).flat_map(|i| (i + 1..v.len()).map(move |j| (i, j))).map(|(i, j)| (v[i].2.dot(v[j].2), i, j)).collect();
        pairs.sort_by(|p, q| p.0.total_cmp(&q.0).then((p.1, p.2).cmp(&(q.1, q.2))));
        for (_, i, j) in pairs {
            let (p, q) = ((v[i].0, v[i].1), (v[j].0, v[j].1));
            if !on.contains_key(&p) && !on.contains_key(&q) {
                on.insert(p, q);
                on.insert(q, p);
            }
        }
    }
    // each line walked from an end that nothing joins, and then the rings
    let mut done = vec![false; links.len()];
    let mut out = Vec::new();
    let begins = (0..links.len()).flat_map(|j| [(j, false), (j, true)]);
    let free: Vec<(usize, bool)> = begins.clone().filter(|e| !on.contains_key(e)).collect();
    for (mut j, mut far) in free.into_iter().chain(begins) {
        let mut line: Vec<(Vec2, i32, usize)> = Vec::new();
        while !done[j] {
            done[j] = true;
            if far {
                line.extend(own[j].iter().rev());
            } else {
                line.extend(own[j].iter());
            }
            let Some(&next) = on.get(&(j, !far)) else { break };
            (j, far) = next;
        }
        if line.len() > 1 {
            out.push(line);
        }
    }
    out
}

/// The climbs of the canals of `links` (`Climb`).
pub fn canal_climbs(links: &[(usize, &crate::replay::CanalLink)]) -> Vec<Climb> {
    let mut out: Vec<Climb> = Vec::new();
    for w in canal_waters(links) {
        let mut was = 0;
        for j in 1..w.len() {
            let step = w[j].1 - w[j - 1].1;
            if step == 0 {
                continue;
            }
            if step.signum() != was {
                out.push(Climb::default());
                was = step.signum();
            }
            let up = (w[(j + 1).min(w.len() - 1)].0 - w[j - 1].0).normalize_or(Vec2::X) * was as f32;
            out.last_mut().unwrap().steps.push(Step { at: w[j].0, up, low: w[j].1.min(w[j - 1].1), high: w[j].1.max(w[j - 1].1), link: w[j].2 });
        }
    }
    out
}

/// The locks drawn on the canals of `links`, each as its spot and the way the canal runs there,
/// uphill: every climb's (`Climb::locks`), less any nearer than `LOCK_PITCH` to one already
/// there, the older canal's before the newer's. The simulation's own are more: one for
/// each 2.5 m (`canals::lock_count`), forty or so on a climb of 100 m. Drawn one by one they stood
/// in a ladder a quarter of a square long (Stella, 21 December 2026: "saw a canal with like a
/// billion locks in a row"), so the view draws one large lock for many.
pub fn canal_locks(links: &[(usize, &crate::replay::CanalLink)]) -> Vec<(Vec2, Vec2)> {
    let mut all: Vec<Step> = canal_climbs(links).iter().flat_map(Climb::locks).collect();
    all.sort_by_key(|s| s.link);
    let mut out: Vec<(Vec2, Vec2)> = Vec::new();
    for s in all {
        if out.iter().all(|l| l.0.distance(s.at) >= LOCK_PITCH) {
            out.push((s.at, s.up));
        }
    }
    out
}

/// The run's links of canal open in `year`, each with its place in the list.
fn open_canals(r: &Replay, year: i32) -> Vec<(usize, &crate::replay::CanalLink)> {
    r.header.canals.links.iter().enumerate().filter(|(_, l)| l.stands(year) == crate::replay::CanalStands::Open).collect()
}

/// How much of a climb one drawn lock stands for, and the least climb that has one, in metres.
/// Picked by hand from the climbs of two games (docs/rules/canals.md).
const LOCK_SHOWN_M: f32 = 25.0;
const LOCK_LEAST_M: f32 = 5.0;
/// A drawn lock's chamber, in cells: its length along the canal, and its walls' thickness and how
/// far they stand over its water, the toy's own (a narrow lock was some 22 m by 2 m; the view
/// draws the canal itself as wide as a lane).
const LOCK_LEN: f32 = 0.07;
const LOCK_WALL: f32 = 0.006;
const LOCK_FREE: f32 = 0.004;
/// The nearest two drawn locks stand, in cells: a pound between each two.
const LOCK_PITCH: f32 = 0.16;

/// A lock at `at` on a canal that climbs along `up`: a stone chamber held level at the height of
/// the canal above it, so that it stands out of the hillside at its lower end; its water, a pair
/// of tall timber gates at that end and a low pair at the upper, and their balance beams.
fn canal_lock(g: &Ground, lk: &Look, b: &mut Builder, at: Vec2, up: Vec2) {
    let half = up * (0.5 * LOCK_LEN);
    let ground = |p: Vec2| world::height_at(g, p.x, p.y).max(0.0) + ROAD_LIFT;
    let (low, high) = (at - half, at + half);
    // (level with the ground at its upper end, and over all the ground along it)
    let water = (0..=4).map(|i| ground(low.lerp(high, i as f32 / 4.0))).fold(0.0, f32::max) + 0.001;
    let foot = ground(low).min(ground(high)) - 0.01;
    let (yaw, top) = (up.y.atan2(up.x), water + LOCK_FREE);
    let side = Vec2::new(-up.y, up.x) * (0.5 * CANAL_WATER + 0.5 * LOCK_WALL);
    let (stone, timber, beam) = (*lk.rail.stone, *lk.timber.waterwheel, *lk.timber.fence);
    for s in [side, -side] {
        b.block(Vec3::new(at.x + s.x, foot, at.y + s.y), LOCK_LEN, LOCK_WALL, top - foot, -yaw, stone, Some(stone), 0.0);
    }
    b.ribbon(&[Vec3::new(low.x, water, low.y), Vec3::new(high.x, water, high.y)], CANAL_WATER, *lk.water.river);
    // the gates: the lower pair from the water below to the walls' top, the upper only over the water
    for (e, from) in [(low, ground(low) - 0.002), (high, water - 0.002)] {
        b.block(Vec3::new(e.x, from, e.y), 0.004, CANAL_WATER, top + 0.001 - from, -yaw, timber, Some(timber), 0.0);
        // the balance beams, swung out over the towpath
        for s in [side, -side] {
            let (p, q) = (e + s * 0.3, e + s * 2.4 + (e - at).normalize_or(up) * 0.004);
            b.beam(Vec3::new(p.x, top + 0.0025, p.y), Vec3::new(q.x, top + 0.0025, q.y), 0.0025, beam);
        }
    }
}

/// The canals of year `k` measured (`ISOSTATE_ROADS`, from `carts::maybe_check`), as a line to
/// print: the climbs by their rise, and the locks the simulation has on them and the view draws.
pub fn climbs_check(r: &Replay, k: usize) -> String {
    let year = r.y0 + k as i32;
    let open = open_canals(r, year);
    let climbs = canal_climbs(&open);
    let rises = [2.5f32, 5.0, 7.5, 10.0, 15.0, 25.0, 50.0, 75.0, 100.0, 150.0, 250.0, f32::INFINITY];
    let mut by = [0usize; 12];
    for c in &climbs {
        by[rises.iter().position(|&m| c.rise() <= m + 0.01).unwrap()] += 1;
    }
    let of: usize = open.iter().map(|&(_, l)| l.levels.windows(2).map(|w| ((w[1] as i32 - w[0] as i32).unsigned_abs() as usize).div_ceil((isostate_core::canals::LOCK_RISE_M * 10.0) as usize)).sum::<usize>()).sum();
    // the locks drawn by how many stand in a row, each within three pitches of the next (1 km)
    let locks = canal_locks(&open);
    let (mut rows, mut seen, mut most) = ([0usize; 12], vec![false; locks.len()], (0, Vec2::ZERO));
    for i in 0..locks.len() {
        let mut todo = vec![i];
        let mut n = 0;
        while let Some(a) = todo.pop() {
            if std::mem::replace(&mut seen[a], true) {
                continue;
            }
            n += 1;
            todo.extend((0..locks.len()).filter(|&b| !seen[b] && locks[a].0.distance(locks[b].0) <= 3.0 * LOCK_PITCH));
        }
        if n > 0 {
            rows[n.min(12) - 1] += 1;
            if n > most.0 { most = (n, locks[i].0) }
        }
    }
    let bins: Vec<String> = rises.iter().zip(by).map(|(m, n)| format!("{m}: {n}")).collect();
    format!("climbs {year}: {} of canals; by rise up to m, {}; {of} locks in the simulation, {} drawn; rows of 1, 2, 3.. locks: {rows:?}; the longest row {} at {:.2},{:.2}", climbs.len(), bins.join(", "), locks.len(), most.0, most.1.x, most.1.y)
}

/// A town's basin, where a canal ends on a town's ground (the core puts it at the built ground's
/// edge, `canals::basin`): the canal's water widened to this, in cells (some 70 m, as the
/// Birmingham Canal's Old Wharf and Gas Street basins, from memory), for this length back along it
/// (some 160 m), so that boats lay beside the quay and turned.
const BASIN_WATER: f32 = 0.035;
const BASIN_LONG: f32 = 0.08;

/// A town's basin and its wharf where a canal ends on a town's ground: its water widened
/// (`BASIN_WATER`) for a length back along the canal, in a cut as the canal's; a stone quay
/// beside it along its length, and a heap of what it landed.
fn canal_wharf(g: &Ground, lk: &Look, b: &mut Builder, at: Vec2, along: Vec2) {
    let side = Vec2::new(-along.y, along.x);
    let end = at + along * BASIN_LONG;
    let pts = [(at.x, at.y), (end.x, end.y)];
    b.ribbon(&drape(g, &pts, ROAD_LIFT - 2.0 * CANAL_UNDER), BASIN_WATER + CANAL_CUT - CANAL_WATER, *lk.ground.lane_dust);
    b.ribbon(&drape(g, &pts, ROAD_LIFT - CANAL_UNDER), BASIN_WATER, *lk.water.river);
    let quay = at + along * (0.5 * BASIN_LONG) + side * (0.5 * BASIN_WATER + 0.008);
    let base = Vec3::new(quay.x, world::height_at(g, quay.x, quay.y).max(0.0) + ROAD_LIFT - 0.001, quay.y);
    let yaw = along.y.atan2(along.x);
    b.block(base, 0.04, 0.014, 0.003, -yaw, *lk.stone.yard_wall, Some(*lk.stone.yard_wall), 0.002);
    let heap = quay + side * 0.003 + along * 0.008;
    b.block(Vec3::new(heap.x, base.y + 0.003, heap.y), 0.008, 0.006, 0.004, -yaw, *lk.timber.planks, Some(*lk.timber.planks), 0.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_road_narrows_to_a_path_where_it_ends() {
        assert_eq!(tapered(road_width(3), 0.0), road_width(PATH));
        assert_eq!(tapered(road_width(3), TAPER), road_width(3));
        assert_eq!(tapered(road_width(2), 5.0), road_width(2));
        assert!(tapered(road_width(3), 0.3) < tapered(road_width(3), 0.6));
    }

    #[test]
    fn a_climb_of_many_locks_is_drawn_as_a_few_and_a_small_one_as_none() {
        // (`n` steps of `m` metres from sea level, each `apart` cells from the last)
        let climb = |n: i32, m: f32, apart: f32| Climb { steps: (0..n).map(|i| Step { at: Vec2::new(i as f32 * apart, 0.0), up: Vec2::X, low: (i as f32 * m * 10.0) as i32, high: ((i + 1) as f32 * m * 10.0) as i32, link: 0 }).collect() };
        // Caen Hill's sort of climb: 29 locks and 72 m in 3 km
        assert_eq!(climb(29, 2.5, 0.05).locks().len(), (72.5 / LOCK_SHOWN_M).ceil() as usize);
        // one great step is one lock, and a rise of less than the least none
        assert_eq!(climb(1, 60.0, 0.0).locks().len(), 1);
        assert_eq!(climb(1, 2.5, 0.0).locks().len(), 0);
        assert_eq!(climb(2, 2.5, 0.1).locks().len(), 1);
    }

    /// A canal through ten squares, each rising a lock of 2.5 m, climbs 25 m and has a lock; the
    /// links are one line whichever way each was dug; and a canal lengthened keeps the locks it had.
    #[test]
    fn a_canal_s_climb_is_summed_over_its_squares_and_its_locks_stay() {
        let unit = isostate_core::courses::UNIT;
        // (from the middle of square `i` to the next, up `up` decimetres `where_` of the way along, dug backward if `back`)
        let link = |i: usize, from: i16, up: i16, where_: f32, back: bool| {
            let mut pts: Vec<[u16; 2]> = [i as f32 + 0.5, i as f32 + 1.5].iter().map(|x| [(x * unit) as u16, (0.5 * unit) as u16]).collect();
            let n = isostate_core::courses::spaced(&pts.iter().map(|&p| isostate_core::courses::CourseBook::at(p)).collect::<Vec<_>>()).len();
            let mut levels: Vec<i16> = (0..n).map(|j| if (j as f32) < where_ * n as f32 { from } else { from + up }).collect();
            let (mut a, mut b) = (i, i + 1);
            if back {
                pts.reverse();
                levels.reverse();
                (a, b) = (b, a);
            }
            crate::replay::CanalLink { a, b, begun: 0, opened: Some(0.0), pts, levels }
        };
        let gentle: Vec<_> = (0..20).map(|i| link(i, 25 * i as i16, 25, 0.5, i % 3 == 1)).collect();
        let of = |n: usize| gentle[..n].iter().enumerate().collect::<Vec<_>>();
        let climbs = canal_climbs(&of(10));
        assert_eq!(climbs.len(), 1, "{climbs:?}");
        assert!((climbs[0].rise() - 25.0).abs() < 1e-4 && climbs[0].steps.iter().all(|s| s.up.x > 0.9));
        let (ten, twenty) = (canal_locks(&of(10)), canal_locks(&of(20)));
        assert_eq!((ten.len(), twenty.len()), (1, 2));
        assert_eq!(ten[0], twenty[0], "a longer canal moved a lock");
        // a steep one: no two locks nearer than their pitch, over the squares' meeting points too
        let steep: Vec<_> = (0..6).map(|i| link(i, 600 * i as i16, 600, if i % 2 == 0 { 0.95 } else { 0.05 }, false)).collect();
        let locks = canal_locks(&steep.iter().enumerate().collect::<Vec<_>>());
        assert!(locks.len() == 3 && (0..locks.len()).all(|i| (0..i).all(|j| locks[i].0.distance(locks[j].0) >= LOCK_PITCH)), "{locks:?}");
    }

    #[test]
    fn a_ford_cuts_the_road_s_ribbon_at_its_banks_and_nowhere_else() {
        let ribbon = [(0.0, 1.0), (0.5, 2.0), (1.0, 3.0)];
        // a ford from 0.6 back to 0.4 (a way may cross either way round)
        let cut = cut_layer(&ribbon, &[(0.6, 0.4)]);
        assert_eq!(cut.len(), 2, "{cut:?}");
        assert_eq!(cut[0].first(), Some(&(0.0, 1.0)));
        let (end, start) = (cut[0].last().unwrap(), cut[1].first().unwrap());
        assert!((end.0 - 0.4).abs() < 1e-6 && (end.1 - 1.8).abs() < 1e-5, "the first length ends at the near bank, on the ribbon: {end:?}");
        assert!((start.0 - 0.6).abs() < 1e-6 && (start.1 - 2.2).abs() < 1e-5, "the second begins at the far bank: {start:?}");
        assert_eq!(cut[1].last(), Some(&(1.0, 3.0)));
        // no ford, the ribbon whole
        assert_eq!(cut_layer(&ribbon, &[]), vec![ribbon.to_vec()]);
        // a way cut so, as the road is laid: two lengths, from each end to a bank
        let way = Way { pts: vec![Vec2::ZERO, Vec2::new(1.0, 0.0)], crossings: Vec::new(), water: OnWater::None, span: f32::INFINITY };
        // (a river 0.05 wide either side of its middle at 0.5, square across the road; then aslant)
        let square = Way { crossings: vec![(Vec2::new(0.5, 0.0), Vec2::Y, 0.05, 0.0, Vec2::X)], ..way.clone() };
        let lengths = off_the_fords(&square, 0.02);
        let bank = 0.05 + 0.004;
        assert_eq!(lengths.len(), 2);
        assert!(lengths[0].last().unwrap().distance(Vec2::new(0.5 - bank, 0.0)) < 1e-5 && lengths[1][0].distance(Vec2::new(0.5 + bank, 0.0)) < 1e-5, "{lengths:?}");
        let aslant = Way { crossings: vec![(Vec2::new(0.5, 0.0), Vec2::new(1.0, 1.0).normalize(), 0.05, 0.0, Vec2::X)], ..way.clone() };
        let cut = off_the_fords(&aslant, 0.02);
        assert!(cut[0].last().unwrap().x < 0.5 - 0.05 * 2f32.sqrt() - 0.01, "cut back further, by half the road's width: {cut:?}");
        assert_eq!(off_the_fords(&way, 0.02), vec![way.pts.clone()]);
    }

    /// The roads the carts wore, measured on recorded runs: for each run
    /// named in `ISOSTATE_WORN_RUNS` (paths to `run.bin`, apart by `;`) and
    /// each rule in `ISOSTATE_WORN_RULES` (`weight:years`, apart by `,`; the
    /// game's if none), a line a year of 1800, 1850, 1900, 1950, 2000 and
    /// 2050 with the measure (`RoadMeasure`). Run by hand, with
    /// `cargo test -p isostate-viewer measure_a_recorded_run -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn measure_a_recorded_run() {
        let Ok(paths) = std::env::var("ISOSTATE_WORN_RUNS") else { return };
        let rules: Vec<WornRule> = std::env::var("ISOSTATE_WORN_RULES").map_or(vec![Worn::default().rule], |v| {
            v.split(',').map(|r| {
                let p: Vec<&str> = r.split(':').collect();
                WornRule { weight: p[0].parse().unwrap(), years: p[1].parse().unwrap(), window: p.get(2).map_or(0, |x| x.parse().unwrap()), fade: p.get(3).map_or(0, |x| x.parse().unwrap()) }
            }).collect()
        });
        for path in paths.split(';') {
            let bytes = std::fs::read(path).unwrap();
            let r = crate::replay::parse(path, &bytes).unwrap();
            for &rule in &rules {
                let worn = Worn::by(rule);
                let WornRule { weight, years, window, fade } = rule;
                for year in [1800, 1850, 1900, 1950, 2000, 2050] {
                    let k = (year - r.y0) as usize;
                    if k >= r.ny {
                        continue;
                    }
                    let m = measure(&r, &worn, k);
                    if std::env::var_os("ISOSTATE_WORN_HEAVY").is_some() {
                        // the heaviest carting on made roads not drawn: where, how much, and its years of wear
                        let drawn: std::collections::HashSet<(usize, usize)> = worn_links(&r, &worn, k).into_iter().map(|(c, m, _)| (c, m)).collect();
                        let known = worn.known.lock().unwrap();
                        let mut heavy: Vec<(f32, usize, usize, u16, u8, u8)> = Vec::new();
                        for c in 0..r.n {
                            for s in 0..4 {
                                let Some(d) = isostate_core::traffic::other_end(r.w, r.h, c, s) else { continue };
                                let (tc, td) = (r.trans[k * r.n + c], r.trans[k * r.n + d]);
                                if r.traffic.mode(r.n, k, c, s) == isostate_core::traffic::CART && (tc & 3).min(td & 3) >= 2 && !drawn.contains(&(c, d)) {
                                    heavy.push((r.traffic.weight(r.n, k, c, s), c, d, known.count[c * 4 + s].max(known.bits[c * 4 + s].count_ones() as u16), tc, td));
                                }
                            }
                        }
                        heavy.sort_by(|a, b| b.0.total_cmp(&a.0));
                        for (wt, c, d, yrs, tc, td) in heavy.iter().take(12) {
                            println!("  {year}: {wt:.0} carted between {},{} and {},{}, {yrs} years of wear, trans {tc} and {td}", c % r.w, c / r.w, d % r.w, d / r.w);
                        }
                    }
                    let all = m.carted_drawn + m.carted_road_not_drawn + m.carted_track;
                    println!(
                        "{path} rule {weight} in {years} of {window} years, fading under {fade}, {year}: today {} links closing {}; drawn {} ({:.2} of today's) closing {} ({} with a cell of town ground), {} diagonals today's rule leaves out; of the year's carting (weight by length) {:.3} on drawn links, {:.3} on made roads not drawn, {:.3} on tracks",
                        m.today, m.today_closed, m.drawn, m.drawn as f64 / m.today.max(1) as f64, m.closed, m.closed_town, m.diagonals,
                        m.carted_drawn / all.max(1e-9), m.carted_road_not_drawn / all.max(1e-9), m.carted_track / all.max(1e-9)
                    );
                }
            }
        }
    }

    #[test]
    fn the_top_of_a_road_steps_where_a_ramp_ends_above_it_and_bends_where_two_cross() {
        // a road falling from 0.1 to 0 along its length; a ramp from 0.2 to 0.4 that begins 0.01
        // above it and rises to 0.12; a deck from 0.4 to 0.6 at 0.05, under the road at first
        let road = vec![(0.0, 0.1), (1.0, 0.0)];
        let ramp = vec![(0.2, 0.09), (0.4, 0.12)];
        let deck = vec![(0.4, 0.05), (0.6, 0.05)];
        let top = envelope(&[road, ramp, deck]);
        let at = |t: f32| {
            let i = top.partition_point(|p| p.0 < t).clamp(1, top.len() - 1);
            let ((t0, h0), (t1, h1)) = (top[i - 1], top[i]);
            h0 + (h1 - h0) * ((t - t0) / (t1 - t0)).clamp(0.0, 1.0)
        };
        // the road, and up onto the ramp at once where it begins, not sloping up to it
        assert!((at(0.1) - 0.09).abs() < 1e-5 && (at(0.199) - 0.0801).abs() < 1e-4, "{top:?}");
        assert!((at(0.2) - 0.09).abs() < 1e-5 && (at(0.3) - 0.105).abs() < 1e-5, "{top:?}");
        // down to the road at once where the ramp ends, the deck being under the road there
        assert!((at(0.401) - 0.0599).abs() < 1e-4 && (at(0.45) - 0.055).abs() < 1e-5, "{top:?}");
        // the road goes under the deck at 0.5, and the top bends there
        assert!(top.iter().any(|p| (p.0 - 0.5).abs() < 1e-5), "{top:?}");
        assert!((at(0.55) - 0.05).abs() < 1e-5 && (at(0.7) - 0.03).abs() < 1e-5, "{top:?}");
    }
}
