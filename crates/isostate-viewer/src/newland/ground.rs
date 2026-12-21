//! The ground of the new land: the heights, the rivers and the valley floors
//! of `world::Ground`, made from the core's and not made up
//! (docs/probes/dx-land-view.md at v0.6.0, stage 1).
//!
//! - The heights are laid through the core's nodes at the ground's eight
//!   vertices to a cell, with none of the viewer's own coast or relief.
//! - The valley floors are the core's wet ground.
//! - The rivers are the core's lines at the core's widths, each with a bed in
//!   the heightfield no wider than the squares of the mesh its water lies in,
//!   and are drawn by today's ribbons (rivers.rs).
//! - Each lake has a sheet of water at its level, and is water to everything
//!   that asks the ground how high or how dry it is (`Laid`).
//! - The sea reads the same heights, so the tideways are water.
//!
//! Everything else (the lie of the land, roads, towns, railways) reads the
//! ground as before and takes what it finds.

use bevy::math::{Vec2, Vec3};

use super::NewLand;
use crate::meshkit::Builder;
use crate::rivers::River;
use crate::world::VRES;

/// How many times the relief is raised when the land is drawn: a hill of
/// 1,000 m stands 1.5 cells high. It stays at three until the heights the
/// viewer's rules are written in are metres. Everything that reads a height
/// as drawn was tuned at "about three times": the field system's hill and
/// margin, the conifers, the summer snow (in terrain.wesl twice and in
/// world.rs twice), the rock, the contour lines, the frost, and every rule of
/// the railways' profile. The critic of the land-view probe measured it: at
/// four or five every one of those thresholds moves (the railways' ruling
/// gradient of 0.085 is 1 in 35 at three times and 1 in 59 at five), and at
/// five the railways' profile breaks. So it is not a setting of the look yet.
/// The player's setting `relief` raises the hills further, over this, and every
/// one of those rules reads the height it was written for (`ruled`); the
/// railways read theirs in metres (`rise`).
pub const RELIEF: f32 = 3.0;

/// Metres to a cell's side.
pub const CELL_M: f32 = 2000.0;

/// The smallest stream drawn, in cubic metres a second of mean flow. The
/// core keeps lines from 0.3; at 1 the viewer draws some 1,800 km of river
/// on an island, twice what the old island had, and every house plot, lane
/// and road link asks the index of water about them each year.
pub const MIN_FLOW: f32 = 1.0;

/// How far above its level a lake's sheet is drawn, in the viewer's height
/// (some 40 cm above a hill lake): enough that it never lies in the plane of
/// the ground at its lip, and little enough that a lake in the lowland,
/// where the ground beside it stands a metre over its water, is not drawn
/// wider than it is.
const LAKE_LIFT: f32 = 0.0006;

/// How far under nought a spot at a lake's very edge is said to stand to
/// whoever asks (`Laid::asked`): below the sea floor's line and every rule's
/// "dry enough".
const LAKE_UNDER: f32 = 0.01;

/// The viewer's height (1 is a cell's side) for a height in metres: the
/// shore's stretch. One function, for the ground, the rivers' levels and the
/// lakes, so that the three agree.
///
/// Today's rules read heights in the viewer's units with the old island's
/// shore in them: the sea's floor is below -0.004, a beach reaches 0.022,
/// nothing is built or grown below 0.05 (the old land began at 0.06), and the
/// sea's colour runs from clear at no depth to dark at 1.1. The new land's
/// shore is real: half of it lies under 40 m and a tideway is mostly under
/// 1.4 m deep. So the first metre or two above the tide is stretched to clear
/// 0.05, and above that the relief is raised `RELIEF` times; and under the
/// sea the depth is stretched the way the sea's shader reads it (5 m of
/// tideway is 0.17 down, the deep sea 1.2). Every threshold written for the
/// old shore then goes on meaning what it meant. Its price is a shore drawn
/// as a bank some twenty times steeper than it is; the honest answer is the
/// thresholds in metres (the design's stage 3).
///
/// The player may draw the hills taller still (`relief`): what stands above
/// the shore's stretch (`SHORE_TOP`) is then raised `relief` times more, and
/// the shore and the sea's floor are drawn as they were (`taller`).
pub fn units(m: f32) -> f32 {
    taller(units_ruled(m))
}

/// `units` as every rule of the picture was written for: the relief raised `RELIEF` times and
/// no more (`relief` 1).
fn units_ruled(m: f32) -> f32 {
    if m >= 0.0 {
        RELIEF * m / CELL_M + 0.055 * (1.0 - (-m / 0.7).exp())
    } else {
        let d = -m;
        -(0.02 * (1.0 - (-d / 0.5).exp()) + 0.03 * d.min(10.0) + 0.006 * (d - 10.0).max(0.0))
    }
}

/// How high a rise of `m` metres is drawn: what `units` makes of a difference
/// of heights anywhere above the first few metres over the tide, where the
/// shore's stretch has run out. A rule about how far one thing stands over or
/// under another (how deep the ground may stand over a railway before it
/// tunnels, how high a line may stand on arches) is stated in metres and read
/// through this, so that it means the same whatever `RELIEF` and `relief`
/// are; and a gradient of 1 in N is `rise(CELL_M / N)` for each cell of length.
pub fn rise(m: f32) -> f32 {
    RELIEF * relief() * m / CELL_M
}

/// The height in metres that is drawn at `u`: `units` the other way.
pub fn metres(u: f32) -> f32 {
    let u = ruled(u);
    // `units` only ever rises, so its place is found by halving
    let (mut lo, mut hi) = if u >= 0.0 { (0.0, u * CELL_M / RELIEF) } else { (u / 0.006 - 60.0, 0.0) };
    for _ in 0..48 {
        let mid = 0.5 * (lo + hi);
        if units_ruled(mid) < u {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// The top of the shore's stretch in the viewer's heights (`units`): what the first metre and a
/// half over the tide is drawn up to. Above it the land is the hills, and `relief` raises it.
pub const SHORE_TOP: f32 = 0.055;

/// How many times taller than `RELIEF` the hills are drawn: the viewer's setting `relief`
/// (`--relief 1.5`, or the start page's Relief), 1 as the game comes. The rule of 10
/// December 2026: where what a player sees and the real economy pull apart, the core runs the
/// real thing and the viewer exaggerates it. The core keeps true metres; this raises only what
/// is drawn. Kept as an f32's bits; set once, before the ground is made (`set_relief`).
static RELIEF_DRAWN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3F80_0000);

/// The setting `relief` (`RELIEF_DRAWN`): 1 draws the land as the game has always drawn it.
pub fn relief() -> f32 {
    f32::from_bits(RELIEF_DRAWN.load(std::sync::atomic::Ordering::Relaxed))
}

/// The least and the most `relief` may be.
pub const RELIEF_RANGE: (f32, f32) = (1.0, 3.0);

/// Set `relief` for the rest of the run: before the ground is made, since everything drawn on
/// it is laid at the heights it had then.
pub fn set_relief(r: f32) {
    let r = r.clamp(RELIEF_RANGE.0, RELIEF_RANGE.1);
    RELIEF_DRAWN.store(r.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

/// A height as the rules wrote it (`relief` 1) as it is drawn at `relief`: the hills above the
/// shore's stretch raised `relief` times, the shore and everything under the tide as they were.
pub fn taller(h: f32) -> f32 {
    taller_at(h, relief())
}

/// `taller` at a relief of `r`.
pub fn taller_at(h: f32, r: f32) -> f32 {
    if r == 1.0 || h <= SHORE_TOP {
        h
    } else {
        SHORE_TOP + (h - SHORE_TOP) * r
    }
}

/// A height as drawn, as the rules read it: `taller` the other way. Every rule of the picture
/// that reads a height (the summer snow, the moor, the conifers, the field system's hill, the
/// rock, the contours, how far a works' yard may rise) was written for the land at `relief` 1,
/// and reads it through this, so that a taller picture is the same land and not another.
pub fn ruled(h: f32) -> f32 {
    ruled_at(h, relief())
}

/// `ruled` at a relief of `r`.
pub fn ruled_at(h: f32, r: f32) -> f32 {
    if r == 1.0 || h <= SHORE_TOP {
        h
    } else {
        SHORE_TOP + (h - SHORE_TOP) / r
    }
}

/// A rise, a depth or a slope that a rule was written for at `relief` 1, as it is drawn now: a
/// difference of heights above the shore's stretch is `relief` times as tall.
pub fn steeper(d: f32) -> f32 {
    d * relief()
}

/// Catmull-Rom weights for the four nodes about a spot `t` of the way from the second to the third.
fn weights(t: f32) -> [f32; 4] {
    let (t2, t3) = (t * t, t * t * t);
    [-0.5 * t3 + t2 - 0.5 * t, 1.5 * t3 - 2.5 * t2 + 1.0, -1.5 * t3 + 2.0 * t2 + 0.5 * t, 0.5 * t3 - 0.5 * t2]
}

impl NewLand {
    /// Metres above the sea at a spot in cells: a smooth surface through the
    /// nodes. A smooth surface overshoots where the ground breaks, and its
    /// overshoot downwards would dig a pit in a valley's floor between two
    /// nodes of it and drown a low shore under the hill behind. So a spot is
    /// never lower than the lowest of the nodes it lies between, and where
    /// every one of those is under the sea so is the spot: the shore runs
    /// between a dry node and a wet one and nowhere else. Upwards the surface
    /// is left to round the ridges.
    pub fn metres_at(&self, x: f32, y: f32) -> f32 {
        let (fx, fy) = (x * self.fine as f32 - 0.5, y * self.fine as f32 - 0.5);
        let (i, j) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - i, fy - j);
        let (wx, wy) = (weights(tx), weights(ty));
        let (i, j) = (i as isize, j as isize);
        let node = |a: isize, b: isize| self.height[(j + b).clamp(0, self.fh as isize - 1) as usize * self.fw + (i + a).clamp(0, self.fw as isize - 1) as usize];
        let mut sum = 0.0;
        for (b, wyb) in wy.iter().enumerate() {
            for (a, wxa) in wx.iter().enumerate() {
                sum += wxa * wyb * node(a as isize - 1, b as isize - 1);
            }
        }
        // the nodes the spot lies between: one, two or four of them
        let (ax, by) = (if tx > 1e-4 { 1 } else { 0 }, if ty > 1e-4 { 1 } else { 0 });
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for b in 0..=by {
            for a in 0..=ax {
                let h = node(a, b);
                lo = lo.min(h);
                hi = hi.max(h);
            }
        }
        let sum = sum.max(lo);
        if hi <= 0.0 { sum.min(hi) } else { sum }
    }

    /// How much a spot is of the nodes that `is` is true of, 0 to 1, read between the nodes.
    fn share_at(&self, x: f32, y: f32, is: impl Fn(usize) -> bool) -> f32 {
        let (fx, fy) = ((x * self.fine as f32 - 0.5).clamp(0.0, self.fw as f32 - 1.001), (y * self.fine as f32 - 0.5).clamp(0.0, self.fh as f32 - 1.001));
        let (i, j) = (fx.floor() as usize, fy.floor() as usize);
        let (tx, ty) = (fx - i as f32, fy - j as f32);
        let at = |i: usize, j: usize| is(j * self.fw + i) as u8 as f32;
        (at(i, j) * (1.0 - tx) + at(i + 1, j) * tx) * (1.0 - ty) + (at(i, j + 1) * (1.0 - tx) + at(i + 1, j + 1) * tx) * ty
    }

    /// A spot's value of `v`, read between the nodes.
    fn mean_at(&self, x: f32, y: f32, v: &[f32]) -> f32 {
        let (fx, fy) = ((x * self.fine as f32 - 0.5).clamp(0.0, self.fw as f32 - 1.001), (y * self.fine as f32 - 0.5).clamp(0.0, self.fh as f32 - 1.001));
        let (i, j) = (fx.floor() as usize, fy.floor() as usize);
        let (tx, ty) = (fx - i as f32, fy - j as f32);
        let at = |i: usize, j: usize| v[j * self.fw + i];
        (at(i, j) * (1.0 - tx) + at(i + 1, j) * tx) * (1.0 - ty) + (at(i, j + 1) * (1.0 - tx) + at(i + 1, j + 1) * tx) * ty
    }

    /// The level of lake `id` (its number plus 1, as the nodes have it), in metres.
    fn lake_level(&self, id: u8) -> f32 {
        self.lakes.get(id as usize - 1).map_or(0.0, |l| l.level)
    }

    /// The level of a lake that has a node beside node `n` (on any of its
    /// eight sides), in metres: the highest, if there are two. (The meeting
    /// places read it in the core now, `isostate_core::crossings::lake_beside`.)
    #[cfg(test)]
    pub fn lake_beside(&self, n: usize) -> Option<f32> {
        isostate_core::crossings::lake_beside(self, n)
    }
}

/// What the ground of the new land has besides the heights, the rivers and
/// the valley floors that every ground has (`world::Ground::laid`).
pub struct Laid {
    /// the vertex grid's size
    gw: usize,
    gh: usize,
    /// Per vertex: metres above the sea as laid through the nodes, before
    /// the rivers' beds were cut. Nothing reads it yet but the tests: it is
    /// what the thresholds will be written in when they are put into metres.
    pub metres: Vec<f32>,
    /// Per vertex: 1 on marsh as it is drawn, falling to 0 off it: the
    /// simulation's marsh, less what lies low by an open sea, where the
    /// waves would make it a beach (`marsh.rs`). The ground's mesh carries
    /// it to the shader, which paints the marsh (terrain.rs); the land's
    /// classes do not read it yet (the design's stage 3).
    pub marsh: Vec<f32>,
    /// Per square of the vertex grid (`gh - 1` rows of `gw - 1`): 0, or the
    /// lake whose sheet of water lies over it plus 1.
    pub sheet: Vec<u8>,
    /// the height each lake's sheet is drawn at
    pub surface: Vec<f32>,
    /// per vertex: how far the water of the nearest lake is, in cells (under nought on it)
    pub lake_dist: Vec<f32>,
    /// Per cell: the record calls it water (the sea or a lake), and it holds
    /// dry ground all the same: a lake's shore, the land behind a tideway.
    pub shore_cell: Vec<bool>,
    /// the sea's shore drawn smooth, finer than the mesh (`shore`): the ground's and the sea's
    /// shaders draw the water's edge from it (none with `ISOSTATE_OLD_SHORE`: `shore_unless_old`)
    pub sea_shore: super::shore::Shore,
}

impl Laid {
    /// The lake whose water stands over a spot where the ground is `h` high,
    /// if one does: the height its sheet is drawn at.
    pub fn lake_over(&self, h: f32, x: f32, z: f32) -> Option<f32> {
        let i = ((x * VRES as f32).max(0.0) as usize).min(self.gw - 2);
        let j = ((z * VRES as f32).max(0.0) as usize).min(self.gh - 2);
        match self.sheet[j * (self.gw - 1) + i] {
            0 => None,
            id => Some(self.surface[id as usize - 1]).filter(|&s| h < s),
        }
    }

    /// The ground as laid through the core's nodes at a spot, in metres, between the vertices.
    pub fn metres_grid_at(&self, x: f32, z: f32) -> f32 {
        crate::world::grid_at(&self.metres, self.gw, self.gh, x, z)
    }

    /// The vertex grid's size.
    pub fn dims(&self) -> (usize, usize) {
        (self.gw, self.gh)
    }

    /// Whether a lake's water stands over a spot where the ground is `h` high.
    #[cfg(test)]
    pub fn in_lake(&self, h: f32, x: f32, z: f32) -> bool {
        self.lake_over(h, x, z).is_some()
    }

    /// The height of a spot as it is told to whoever asks how high or how dry
    /// the ground is, given the ground's own height `h` there. On dry land it
    /// is the ground's. Under a lake's water it is the depth below the lake's
    /// surface, as a height under nought: a lake is water as the sea is, so
    /// every rule that keeps a tree, a field, a house or a works off ground
    /// that is not "dry enough" keeps it out of a lake without being told
    /// that there are lakes. And on the sea's side of its smooth shore
    /// (`sea_shore`), which is drawn as water however high the mesh is there,
    /// it is under the tide, a little deeper the further out: no tree or house
    /// stands in the water of an inlet the shore has widened.
    pub fn asked(&self, h: f32, x: f32, z: f32) -> f32 {
        let h = match self.lake_over(h, x, z) {
            Some(surface) => h - surface - LAKE_UNDER,
            None => h,
        };
        if self.sea_shore.w == 0 {
            return h;
        }
        let s = self.sea_shore.at(x, z);
        if s < 0.0 { h.min(0.1 * s) } else { h }
    }

    /// How far a spot is from the water of the nearest lake, in cells: under
    /// nought on the water, and large where no lake is near. It is read off
    /// the vertices, so it is good to half a vertex step (some 120 m), which
    /// is as near as the sheet's own shore is known.
    pub fn lake_dist_at(&self, x: f32, z: f32) -> f32 {
        crate::world::grid_at(&self.lake_dist, self.gw, self.gh, x, z)
    }

    /// The lakes' water: a square of the vertex grid at the lake's level
    /// wherever the sheet lies, so that the shore is where the ground comes up
    /// through it. Squares side by side in a row are drawn as one.
    pub fn sheets(&self, b: &mut Builder, colour: [f32; 4]) {
        let step = 1.0 / VRES as f32;
        let sw = self.gw - 1;
        for j in 0..self.gh - 1 {
            let mut i = 0;
            while i < sw {
                let id = self.sheet[j * sw + i];
                if id == 0 {
                    i += 1;
                    continue;
                }
                let i0 = i;
                while i < sw && self.sheet[j * sw + i] == id {
                    i += 1;
                }
                let y = self.surface[id as usize - 1];
                let (x0, x1, z0, z1) = (i0 as f32 * step, i as f32 * step, j as f32 * step, (j + 1) as f32 * step);
                b.quad(Vec3::new(x0, y, z1), Vec3::new(x1, y, z1), Vec3::new(x1, y, z0), Vec3::new(x0, y, z0), colour);
            }
        }
    }
}

/// The ground made from the new land.
pub struct Made {
    /// vertex heights as drawn, row-major
    pub hgt: Vec<f32>,
    pub rivers: Vec<River>,
    /// per vertex: 1 on a valley floor (the core's flood plain and marsh), falling to 0 off it
    pub floodplain: Vec<f32>,
    pub laid: Laid,
}

/// The core's lines as the viewer's rivers: from where each first carries
/// `MIN_FLOW`, at the core's width, its water at the core's level.
pub fn rivers(l: &NewLand, terrain: &[u8]) -> Vec<River> {
    let core = core_rivers(l);
    let mut out = core.clone();
    // each line with its bends as the core grew them (Lexi, 8 December 2026: "You needn't dampen
    // rivers, with Stella's rework of the generation it shouldn't be necessary to artificially
    // alter the look of rivers"; they had been drawn at 65% of their swing since Lexi 21). Where a
    // river's mouth, joined to the river it flows into (`join_mouths`), would have a way between
    // two neighbouring cells cross it a different number of times than the simulation's line
    // does, the line is the core's there: a road is drawn crossing water only where the simulation
    // has a crossing (newland::on_islands)
    let land: Vec<bool> = terrain.iter().map(|&t| t > 0).collect();
    // (the land's own list of them, by the core's rule (`crossings::meeting_places`) and kept:
    // worked out anew here as well, it was more than half a second of the start, Lexi 112)
    let middles = l.middles(terrain);
    let kept = keep_crossings(&mut out, &core, l.w, l.h, &land, middles);
    if kept > 0 {
        eprintln!("rivers: the core's line kept at {kept} ways between cells, where the joined mouths would have crossed them otherwise");
    }
    // last, a river that flows into another meets it where that one is drawn (as `keep_crossings`
    // has looked at them; this moves nothing unless its last round put a line back)
    join_mouths(&mut out);
    out
}

/// The core's lines as the viewer's rivers, as the core drew them.
fn core_rivers(l: &NewLand) -> Vec<River> {
    let mut out = Vec::new();
    for (n, line) in l.lines.iter().enumerate() {
        let Some(from) = line.flow.iter().position(|&q| q >= MIN_FLOW) else { continue };
        if line.pts.len() - from < 2 {
            continue;
        }
        let pts: Vec<Vec2> = line.pts[from..].to_vec();
        let half: Vec<f32> = line.width[from..].iter().map(|&m| 0.5 * m / CELL_M).collect();
        let mut level: Vec<f32> = line.level[from..].iter().map(|&m| units(m)).collect();
        // (the core's levels never rise downstream; the stretch keeps that, and this holds it)
        for i in 1..level.len() {
            level[i] = level[i].min(level[i - 1]);
        }
        let len: f32 = pts.windows(2).map(|p| p[0].distance(p[1])).sum();
        // (its depth at its mean flow, as much over its level as it is drawn)
        let depth = line.level[from..].iter().zip(&line.flow[from..]).map(|(&m, &q)| units(m + isostate_core::waters::depth_m(q)) - units(m)).collect();
        out.push(River { swing: vec![0.0; pts.len()], pts, half, level, mouth: line.end == super::End::Sea, coast: len, depth, line: Some(n) });
    }
    out
}

/// Wherever the straight way between two neighbouring land cells' meeting
/// places would meet the rivers drawn otherwise than it meets the core's lines
/// (a river crossed a different number of times), or meets two rivers at once
/// (where the way's course round a bend depends on how they lie along it), the
/// drawn lines are put back on the core's about there, with a short fade
/// either side, and the ways are looked at again. The lines are looked at
/// with the rivers' mouths joined (`join_mouths`), as they are drawn, and
/// where a river's mouth is put back, so is the river it flows into. The
/// number of ways it was done at.
pub fn keep_crossings(drawn: &mut [River], core: &[River], w: usize, h: usize, land: &[bool], middles: &[(f32, f32)]) -> usize {
    use std::collections::{BTreeMap, BTreeSet};
    let land_at = |c: usize| land.get(c).copied().unwrap_or(false);
    // the segments of every river by the cells they touch
    let buckets = |rivers: &[River]| {
        let mut b: Vec<Vec<(u32, u32)>> = vec![Vec::new(); w * h];
        for (r, rv) in rivers.iter().enumerate() {
            for (i, seg) in rv.pts.windows(2).enumerate() {
                let (lo, hi) = (seg[0].min(seg[1]), seg[0].max(seg[1]));
                for y in (lo.y.floor().max(0.0) as usize)..=(hi.y.floor().max(0.0) as usize).min(h - 1) {
                    for x in (lo.x.floor().max(0.0) as usize)..=(hi.x.floor().max(0.0) as usize).min(w - 1) {
                        b[y * w + x].push((r as u32, i as u32));
                    }
                }
            }
        }
        b
    };
    let crosses = |a: Vec2, b: Vec2, p: Vec2, q: Vec2| {
        let d = |u: Vec2, v: Vec2, t: Vec2| (v - u).perp_dot(t - u);
        (d(a, b, p) > 0.0) != (d(a, b, q) > 0.0) && (d(p, q, a) > 0.0) != (d(p, q, b) > 0.0)
    };
    // how many times each river crosses the way a-b, looking in the cells it runs through
    let counts = |rivers: &[River], bk: &[Vec<(u32, u32)>], cells: &[usize], a: Vec2, b: Vec2| {
        let mut seen = BTreeSet::new();
        let mut n: BTreeMap<u32, usize> = BTreeMap::new();
        for &c in cells {
            for &(r, i) in &bk[c] {
                if seen.insert((r, i)) {
                    let pts = &rivers[r as usize].pts;
                    if crosses(a, b, pts[i as usize], pts[i as usize + 1]) {
                        *n.entry(r).or_default() += 1;
                    }
                }
            }
        }
        n
    };
    let core_bk = buckets(core);
    let mut kept = 0;
    for _round in 0..4 {
        // the lines looked at as they are drawn: a river that flows into another meets it where
        // that one now runs, and the few points before its mouth move with it, so a mouth moved
        // onto the other bank of a way crosses it (`join_mouths`; on island 2 the way from cell
        // 5783 to 5902 crossed a stream's last length so, and the simulation has no crossing there)
        let into = join_mouths(drawn);
        let drawn_bk = buckets(drawn);
        let mut at: Vec<Vec<Vec2>> = vec![Vec::new(); drawn.len()];
        for a in (0..w * h).filter(|&c| land_at(c)) {
            let (x, y) = ((a % w) as isize, (a / w) as isize);
            for (dx, dy) in isostate_core::crossings::FORWARD {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx as usize >= w || ny as usize >= h {
                    continue;
                }
                let b = ny as usize * w + nx as usize;
                if !land_at(b) {
                    continue;
                }
                let cells = [a, b, y as usize * w + nx as usize, ny as usize * w + x as usize];
                let (pa, pb) = (Vec2::new(middles[a].0, middles[a].1), Vec2::new(middles[b].0, middles[b].1));
                let (d, c) = (counts(drawn, &drawn_bk, &cells, pa, pb), counts(core, &core_bk, &cells, pa, pb));
                if d != c || (c.len() >= 2 && d.keys().any(|r| drawn[*r as usize].pts != core[*r as usize].pts)) {
                    let mid = (pa + pb) * 0.5;
                    for &r in d.keys().chain(c.keys()) {
                        at[r as usize].push(mid);
                        // (and where its mouth is about there, the river it flows into with it: the
                        // two put back on the core's lines meet there, and joining moves neither)
                        if let Some(m) = into[r as usize] {
                            if drawn[r as usize].pts.last().is_some_and(|e| e.distance(mid) < 1.5) {
                                at[m].push(mid);
                            }
                        }
                    }
                }
            }
        }
        let mut fixed = false;
        for (r, mids) in at.into_iter().enumerate() {
            let (rv, orig) = (&mut drawn[r], &core[r]);
            if rv.pts.len() != orig.pts.len() {
                continue;
            }
            for mid in mids {
                let near: Vec<usize> = (0..rv.pts.len()).filter(|&i| orig.pts[i].distance(mid) < 1.5 || rv.pts[i].distance(mid) < 1.5).collect();
                let (Some(&first), Some(&last)) = (near.first(), near.last()) else { continue };
                if (first..=last).all(|i| rv.pts[i] == orig.pts[i]) {
                    continue;
                }
                let fade = 8;
                for i in first.saturating_sub(fade)..(last + fade + 1).min(rv.pts.len()) {
                    let k = if i < first { (first - i) as f32 / fade as f32 } else if i > last { (i - last) as f32 / fade as f32 } else { 0.0 };
                    rv.pts[i] = orig.pts[i] + (rv.pts[i] - orig.pts[i]) * k.clamp(0.0, 1.0);
                }
                kept += 1;
                fixed = true;
            }
        }
        if !fixed {
            break;
        }
    }
    kept
}

/// A river that flows into another ends where that one now runs: its last
/// point is moved onto the nearest point of the other's line as drawn, and
/// the few before it eased after it, so no gap or overlap of water is left
/// where they meet. Which river each flows into, so met (none for one that
/// reaches the sea or ends in a lake).
pub fn join_mouths(rivers: &mut [River]) -> Vec<Option<usize>> {
    let mut into = vec![None; rivers.len()];
    for i in 0..rivers.len() {
        if rivers[i].mouth {
            continue;
        }
        let Some(&end) = rivers[i].pts.last() else { continue };
        let mut best: Option<(f32, Vec2, usize)> = None;
        for (j, other) in rivers.iter().enumerate() {
            if j == i {
                continue;
            }
            for &q in &other.pts {
                let d = q.distance_squared(end);
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, q, j));
                }
            }
        }
        // (only a river that ends near another's line: one that ends in a lake is left as it is)
        let Some((d2, onto, j)) = best.filter(|b| b.0.sqrt() < 0.6) else { continue };
        into[i] = Some(j);
        let shift = onto - end;
        if d2 < 1e-10 {
            continue;
        }
        let pts = &mut rivers[i].pts;
        let n = pts.len();
        let ease = 6.min(n - 1);
        for back in 0..=ease {
            let w = 1.0 - back as f32 / (ease as f32 + 1.0);
            pts[n - 1 - back] += shift * w;
        }
    }
    into
}

/// Whether node `n` is the sea's (under the sea and under no lake).
fn sea_node(l: &NewLand, n: usize) -> bool {
    l.height[n] < 0.0 && l.lake[n] == 0
}

/// The narrow ways of the sea kept open as they are drawn (Lexi's note 69, on
/// her branch `contrib/lexi`: "the rendering of the edges between inlets and
/// land currently favours land too much for narrow water pathways, showing
/// land bridges where the game clearly still expects boats to pass through").
/// Where the sea goes on from one node to the next only corner to corner, with
/// land on the other two corners, the kernel draws the corner where they meet
/// as land, and the sea's way is shut by a bridge of it. Every such way that the
/// ground as drawn shuts is cut to a shallow channel, the vertices within three
/// quarters of a vertex of the line between the two nodes' middles lowered to
/// a metre under the tide. The ground round a land cell's middle is left as it
/// was, so where its roads meet stays dry. The number of ways so opened.
pub fn open_straits(l: &NewLand, hgt: &mut [f32], gw: usize, gh: usize, terrain: &[u8]) -> usize {
    let (fw, fh) = (l.fw as isize, l.fh as isize);
    let res = VRES as f32;
    let per_node = res / l.fine as f32;
    let floor = units(-1.0);
    let mut kept = vec![false; gw * gh];
    for (c, &(mx, my)) in l.middles(terrain).iter().enumerate() {
        if terrain[c] == 0 {
            continue;
        }
        let (vx, vy) = ((mx * res) as isize, (my * res) as isize);
        for y in vy.max(0)..=(vy + 1).min(gh as isize - 1) {
            for x in vx.max(0)..=(vx + 1).min(gw as isize - 1) {
                kept[y as usize * gw + x as usize] = true;
            }
        }
    }
    let sea = |i: isize, j: isize| i >= 0 && j >= 0 && i < fw && j < fh && sea_node(l, (j * fw + i) as usize);
    // the ground as drawn between vertices, in vertices
    let drawn = |hgt: &[f32], x: f32, y: f32| {
        let (x, y) = (x.clamp(0.0, (gw - 1) as f32), y.clamp(0.0, (gh - 1) as f32));
        let (i, j) = ((x as usize).min(gw - 2), (y as usize).min(gh - 2));
        let (tx, ty) = (x - i as f32, y - j as f32);
        let h = |a: usize, b: usize| hgt[b * gw + a];
        (h(i, j) * (1.0 - tx) + h(i + 1, j) * tx) * (1.0 - ty) + (h(i, j + 1) * (1.0 - tx) + h(i + 1, j + 1) * tx) * ty
    };
    let mut opened = 0;
    for j in 0..fh {
        for i in 0..fw {
            if !sea(i, j) {
                continue;
            }
            for dy in [-1, 1] {
                // the sea goes on corner to corner only: the two nodes beside the corner are land
                if !sea(i + 1, j + dy) || sea(i + 1, j) || sea(i, j + dy) {
                    continue;
                }
                let a = Vec2::new((i as f32 + 0.5) * per_node, (j as f32 + 0.5) * per_node);
                let b = Vec2::new((i as f32 + 1.5) * per_node, (j as f32 + dy as f32 + 0.5) * per_node);
                if (0..=16).all(|q| {
                    let p = a.lerp(b, q as f32 / 16.0);
                    drawn(hgt, p.x, p.y) < 0.0
                }) {
                    continue;
                }
                opened += 1;
                let (x0, x1) = ((a.x.min(b.x) - 1.0).floor().max(0.0) as usize, ((a.x.max(b.x) + 1.0).ceil() as usize).min(gw - 1));
                let (y0, y1) = ((a.y.min(b.y) - 1.0).floor().max(0.0) as usize, ((a.y.max(b.y) + 1.0).ceil() as usize).min(gh - 1));
                let ab = b - a;
                for vy in y0..=y1 {
                    for vx in x0..=x1 {
                        let p = Vec2::new(vx as f32, vy as f32);
                        let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
                        let k = vy * gw + vx;
                        // (a vertex either side of its line: the narrow water round it had its shores
                        // rounded first, `smooth_narrow_shores`)
                        if p.distance(a + ab * t) <= 0.75 && !kept[k] {
                            hgt[k] = hgt[k].min(floor);
                        }
                    }
                }
            }
        }
    }
    opened
}

/// How far under the tide the ground under the sea as drawn stands at least, in metres
/// (`level_under_drawn_sea`).
pub const UNDER_DRAWN_SEA: f32 = -0.4;
/// How high over the tide the ground may stand where the drawn shore crosses the mesh, in metres.
pub const AT_DRAWN_SHORE: f32 = 0.05;
/// How far under the tide a vertex under the drawn sea stands at the least, right by the shore, in
/// metres (it goes down to `UNDER_DRAWN_SEA` a vertex out).
pub const UNDER_AT_DRAWN_SHORE: f32 = -0.1;

/// The ground under the sea as it is drawn (Lexi 102: "The shape of the water is great but the
/// heightmap is wrong"). The shore is drawn from a field finer than the mesh (shore.rs). Where
/// narrow water goes from node to node corner-wise, the mesh's vertex at the corner, between two
/// dry nodes and two wet, stood a metre over the tide under the drawn water; the ground painted the
/// water there on the rise, and the water ran up and down along its course. Now every vertex under
/// the drawn sea is set at least `UNDER_DRAWN_SEA` under the tide, so the sea's level sheet lies
/// over it; and a vertex of the land beside one is kept low enough that, where the drawn shore
/// crosses the mesh between the two, the ground stands no more than `AT_DRAWN_SHORE` over the tide,
/// so the water the ground paints at the edge is level with the sea's. A shore over deep water may
/// rise steeply all the same: the deeper the water's vertex, the higher the land's may stand. Where
/// a land cell's roads meet stays dry: of the square of vertices it stands in, those under the drawn
/// sea go down only as far as leaves the meeting place at the building line (or as high as it was,
/// if lower), and the others are left as they were. With the shore drawn as before
/// (`ISOSTATE_OLD_SHORE`) nothing is changed. The number of vertices lowered.
pub fn level_under_drawn_sea(shore: &super::shore::Shore, l: &NewLand, terrain: &[u8], hgt: &mut [f32], gw: usize, gh: usize) -> usize {
    use rayon::prelude::*;
    if shore.w == 0 {
        return 0;
    }
    let res = VRES as f32;
    let sd: Vec<f32> = (0..gw * gh).into_par_iter().map(|k| shore.at((k % gw) as f32 / res, (k / gw) as f32 / res)).collect();
    let (under, line) = (units(UNDER_DRAWN_SEA), units(AT_DRAWN_SHORE));
    // where land cells' roads meet: the square of vertices each stands in, and how much of the
    // meeting place's height each vertex makes
    let mut keep = vec![false; gw * gh];
    let mut squares = Vec::new();
    for (c, &(mx, my)) in l.middles(terrain).iter().enumerate() {
        if terrain[c] == 0 {
            continue;
        }
        let (gx, gy) = (mx * res, my * res);
        let (vx, vy) = ((gx as usize).min(gw - 2), (gy as usize).min(gh - 2));
        let (fx, fy) = (gx - vx as f32, gy - vy as f32);
        let square = [(vy * gw + vx, (1.0 - fx) * (1.0 - fy)), (vy * gw + vx + 1, fx * (1.0 - fy)), ((vy + 1) * gw + vx, (1.0 - fx) * fy), ((vy + 1) * gw + vx + 1, fx * fy)];
        for &(k, _) in &square {
            keep[k] = true;
        }
        squares.push(square);
    }
    let mut lowered = 0;
    // (the ground as it came here, after the rivers' beds were cut: nothing below is raised over it)
    let entry = hgt.to_vec();
    // (Lexi 108) the vertices so lowered come up toward the tide the nearer the drawn shore they
    // lie, from `under` a vertex's width out to the tide at the shore: lowered all alike, the mesh
    // between one and the land vertex beside it fell under the tide well before the drawn shore,
    // and the ground there was drawn under the tide with no water over it, dry, some 18% of the
    // spots by the shore. A vertex under the drawn sea that was deeper is left as deep.
    // (Lexi 120) and from `UNDER_AT_DRAWN_SHORE` at the shore, not the tide: a vertex just off a
    // shore stood at the tide itself, and the triangles round it a hair over it or under, the
    // ground painting the water over it and the sea its own under it, two waters meeting along
    // the triangles' straight sides (a lone rock stood on a square of them)
    let width = 1.0 / res;
    let at_shore = units(UNDER_AT_DRAWN_SHORE);
    for k in 0..gw * gh {
        if sd[k] < 0.0 && hgt[k] > under && !keep[k] {
            hgt[k] = hgt[k].min(at_shore + (under - at_shore) * (-sd[k] / width).min(1.0));
            lowered += 1;
        }
    }
    // (a meeting place stays at the building line, or as high as it was if it was lower)
    for square in &squares {
        let wet: f32 = square.iter().filter(|&&(k, _)| sd[k] < 0.0).map(|&(_, w)| w).sum();
        if wet <= 1e-4 {
            continue;
        }
        let stood: f32 = square.iter().map(|&(k, w)| w * hgt[k]).sum();
        let dry: f32 = square.iter().filter(|&&(k, _)| sd[k] >= 0.0).map(|&(k, w)| w * hgt[k]).sum();
        let to = ((stood.min(0.05) - dry) / wet).max(under);
        for &(k, _) in square {
            if sd[k] < 0.0 && hgt[k] > to {
                hgt[k] = to;
                lowered += 1;
            }
        }
    }
    // the land beside the drawn sea: the shore lies at `f` of the way from a water vertex `m` to
    // this one, where the mesh stands at hgt[m] + f (hgt[k] - hgt[m]); that is kept to `line`, and
    // (Lexi 108) no lower than the tide where the land vertex stood high enough for it as it came
    // here: so the ground does not dip under the tide on the land's side of the drawn shore, dry,
    // where this levelling itself would have put it there. Nothing is raised over the height it
    // came with: not over the simulation's, nor out of a river's bed.
    // (Lexi 120) The vertices a meeting place stands among are kept to it too, as every land vertex
    // is, and then the nearest raised again as far as holds the meeting place where the levelling
    // above left it: kept whole, they stood over the tide out past the drawn shore, a square of
    // ground over the tide round a lone rock's round shore, painted as water.
    let held: Vec<f32> = squares.iter().map(|square| square.iter().map(|&(k, w)| w * hgt[k]).sum::<f32>().min(0.05)).collect();
    let was = hgt.to_vec();
    for k in 0..gw * gh {
        if sd[k] < 0.0 {
            continue;
        }
        let (i, j) = ((k % gw) as isize, (k / gw) as isize);
        let mut cap = f32::MAX;
        let mut floor = f32::MIN;
        for (di, dj) in [(-1isize, -1isize), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
            let (x, y) = (i + di, j + dj);
            if x < 0 || y < 0 || x >= gw as isize || y >= gh as isize {
                continue;
            }
            let m = y as usize * gw + x as usize;
            // (a water vertex held up for a meeting place asks nothing of its neighbours)
            if sd[m] >= 0.0 || was[m] >= line {
                continue;
            }
            let f = (-sd[m] / (sd[k] - sd[m])).max(1e-3);
            cap = cap.min(was[m] + (line - was[m]) / f);
            floor = floor.max(was[m] - was[m] / f);
        }
        if hgt[k] > cap {
            hgt[k] = cap;
            lowered += 1;
        }
        if hgt[k] < floor {
            hgt[k] = floor.min(cap.max(floor)).min(entry[k]);
        }
    }
    for (square, &to) in squares.iter().zip(&held) {
        let mut by_weight = square.to_vec();
        by_weight.sort_by(|a, b| b.1.total_cmp(&a.1));
        for &(k, w) in &by_weight {
            let stands: f32 = square.iter().map(|&(k, w)| w * hgt[k]).sum();
            if stands >= to - 1e-6 || w <= 1e-4 {
                break;
            }
            hgt[k] = (hgt[k] + (to - stands) / w).min(entry[k].max(hgt[k]));
        }
    }
    lowered
}

/// How far under the tide the sea's floor is smoothed, in metres: nothing shallower is touched,
/// so no shore moves.
pub const SMOOTH_BELOW: f32 = -2.0;

/// The sea's floor smoothed (Lexi 93: "The smoothing of the ground from the island to the absolute
/// ground of the ocean is a bit comical, smooth it out simply"). The core's nodes are 500 m apart,
/// and where its shelf ends the floor fell from one to the next to the deep: drawn, an underwater
/// cliff that followed the mesh's squares, a saw-toothed dark line round every coast. Every vertex
/// more than `SMOOTH_BELOW` under the tide takes the average of the floor round it, some two cells
/// across (the land counted as at the tide), no shallower than that; the shallows and the shore
/// are as the core has them.
pub fn smooth_sea_floor(metres: &[f32], hgt: &mut [f32], gw: usize, gh: usize) {
    const R: usize = 4;
    let deep: Vec<bool> = metres.iter().map(|&m| m < SMOOTH_BELOW).collect();
    if !deep.iter().any(|&d| d) {
        return;
    }
    // a box blur along each axis, twice, of the floor with the land at the tide
    let mut a: Vec<f32> = hgt.iter().map(|&h| h.min(0.0)).collect();
    let mut b = vec![0.0f32; a.len()];
    let blur = |from: &[f32], to: &mut [f32], along_x: bool| {
        let (n, m) = if along_x { (gh, gw) } else { (gw, gh) };
        for line in 0..n {
            let at = |i: usize| if along_x { line * gw + i } else { i * gw + line };
            let mut sum = 0.0;
            let mut count = 0usize;
            for i in 0..=R.min(m - 1) {
                sum += from[at(i)];
                count += 1;
            }
            for i in 0..m {
                to[at(i)] = sum / count as f32;
                if i + R + 1 < m {
                    sum += from[at(i + R + 1)];
                    count += 1;
                }
                if i >= R {
                    sum -= from[at(i - R)];
                    count -= 1;
                }
            }
        }
    };
    for _ in 0..2 {
        blur(&a, &mut b, true);
        blur(&b, &mut a, false);
    }
    let floor = units(SMOOTH_BELOW);
    for k in 0..hgt.len() {
        if deep[k] {
            hgt[k] = a[k].min(floor);
        }
    }
}

/// Which side of the tide the core's nodes about vertex `k` lie on: +1 all dry, -1 all under the
/// sea, 0 some of each, where the shore runs. (A vertex at a node's middle has that node about it;
/// one on a node's edge, the nodes that meet there.)
fn tide_side(l: &NewLand, k: usize, gw: usize) -> i8 {
    let per = VRES / l.fine.max(1);
    let about = |v: usize, most: usize| if v % per == per / 2 { (v / per, v / per) } else { ((v / per).saturating_sub(1).min(most - 1), (v / per).min(most - 1)) };
    let ((i0, i1), (j0, j1)) = (about(k % gw, l.fw), about(k / gw, l.fh));
    let hs = [(i0, j0), (i1, j0), (i0, j1), (i1, j1)].map(|(i, j)| l.height[j * l.fw + i]);
    if hs.iter().all(|&h| h > 0.0) {
        1
    } else if hs.iter().all(|&h| h <= 0.0) {
        -1
    } else {
        0
    }
}

/// A vertex's ground, eased from `was` to `h`, kept on the side of the tide its nodes are on
/// (`tide_side`), or on the shore the side it was drawn on: never pushed under it on the dry side,
/// nor raised over it on the wet (and never raised where it was lower already, as a river's bed
/// has it).
fn keep_side(h: f32, was: f32, side: i8) -> f32 {
    // (a vertex on the shore stays on the side of the tide it was drawn on: no land comes up and
    // no water spreads where the core has none, and the shore's line between vertices is all that
    // moves, which is what rounds its teeth)
    let side = if side == 0 { if was > 0.0 { 1 } else { -1 } } else { side };
    match side {
        1 => h.max(was.min(units(0.05))),
        _ => h.min(was.max(0.0)).min(0.0),
    }
}

/// The band about the tide where narrow water's shores are smoothed, in metres.
const NARROW_BAND: (f32, f32) = (-4.0, 3.0);

/// The shores of narrow water rounded (Lexi 97: "thin bits of water is very angular along the
/// edges"). The core's nodes are 500 m squares, and where the sea or a tideway is only a node or
/// two wide its banks are the squares' own steps, a saw edge either side of the water. Round every
/// node of the sea with land within two nodes on two opposite sides, the vertices whose ground
/// lies in `NARROW_BAND` of the tide are eased toward their neighbours, twice, with the vertex
/// itself weighted most: the teeth are rounded off and the water keeps its course. The squares
/// that land cells' meeting places stand in are left as they were, so where roads meet stays dry.
/// The number of vertices so eased.
pub fn smooth_narrow_shores(l: &NewLand, metres: &[f32], hgt: &mut [f32], gw: usize, gh: usize, terrain: &[u8]) -> usize {
    let (fw, fh) = (l.fw as isize, l.fh as isize);
    let per = VRES / l.fine.max(1);
    let land = |i: isize, j: isize| i >= 0 && j >= 0 && i < fw && j < fh && !sea_node(l, (j * fw + i) as usize);
    let near_land = |i: isize, j: isize, di: isize, dj: isize| (1..=2).any(|s| land(i + s * di, j + s * dj));
    let mut zone = vec![false; gw * gh];
    for j in 0..fh {
        for i in 0..fw {
            if !sea_node(l, (j * fw + i) as usize) {
                continue;
            }
            let narrow = [(1, 0), (0, 1), (1, 1), (1, -1)].iter().any(|&(di, dj)| near_land(i, j, di, dj) && near_land(i, j, -di, -dj));
            if !narrow {
                continue;
            }
            // the node's vertices and two more round them
            let (cx, cy) = (i as usize * per + per / 2, j as usize * per + per / 2);
            let r = per + 2;
            for y in cy.saturating_sub(r)..=(cy + r).min(gh - 1) {
                for x in cx.saturating_sub(r)..=(cx + r).min(gw - 1) {
                    zone[y * gw + x] = true;
                }
            }
        }
    }
    // where land cells' roads meet is not touched
    let res = VRES as f32;
    for (c, &(mx, my)) in l.middles(terrain).iter().enumerate() {
        if terrain[c] == 0 {
            continue;
        }
        let (vx, vy) = ((mx * res) as usize, (my * res) as usize);
        for y in vy..=(vy + 1).min(gh - 1) {
            for x in vx..=(vx + 1).min(gw - 1) {
                zone[y * gw + x] = false;
            }
        }
    }
    // (a node's middle keeps the core's height: the teeth are in the vertices between nodes)
    let middle = |k: usize| (k % gw) % per == per / 2 && (k / gw) % per == per / 2;
    let eased: Vec<usize> = (0..gw * gh).filter(|&k| zone[k] && !middle(k) && metres[k] > NARROW_BAND.0 && metres[k] < NARROW_BAND.1 && k % gw > 0 && k % gw < gw - 1 && k / gw > 0 && k / gw < gh - 1).collect();
    // a vertex whose nodes all lie on one side of the tide stays on it: only those between a
    // dry node and a wet one may cross, so the shore still runs where the core has it, and only
    // its teeth are rounded (+1 dry, -1 wet, 0 between)
    let side: Vec<i8> = eased.iter().map(|&k| tide_side(l, k, gw)).collect();
    for _ in 0..2 {
        let was: Vec<f32> = eased
            .iter()
            .zip(&side)
            .map(|(&k, &side)| {
                let n = [k - 1, k + 1, k - gw, k + gw];
                let d = [k - gw - 1, k - gw + 1, k + gw - 1, k + gw + 1];
                keep_side((4.0 * hgt[k] + 2.0 * n.iter().map(|&m| hgt[m]).sum::<f32>() + d.iter().map(|&m| hgt[m]).sum::<f32>()) / 16.0, hgt[k], side)
            })
            .collect();
        for (&k, v) in eased.iter().zip(was) {
            hgt[k] = v;
        }
    }
    eased.len()
}

/// A bed for each river: every vertex of the squares of the mesh that the
/// water at a point lies in is brought down to just under the water there.
/// The core cut the ground to the water at the node a line passes through
/// and nowhere between, so a ribbon laid at the river's level on a surface
/// through the nodes would be buried along a fifth of its length. The bed is
/// as narrow as the mesh can make it: one or two squares, 250 to 500 m.
fn bed(rivers: &[River], hgt: &mut [f32], gw: usize, gh: usize) {
    let res = VRES as f32;
    for rv in rivers {
        for (i, p) in rv.pts.iter().enumerate() {
            // the water and its wet bank (rivers::ribbons draws 0.011 of bank a side)
            let reach = rv.half[i] + 0.012;
            let (x0, x1) = (((p.x - reach) * res).floor().max(0.0) as usize, (((p.x + reach) * res).floor() as usize + 1).min(gw - 1));
            let (y0, y1) = (((p.y - reach) * res).floor().max(0.0) as usize, (((p.y + reach) * res).floor() as usize + 1).min(gh - 1));
            let floor = rv.level[i] + 0.003;
            for gy in y0..=y1 {
                for gx in x0..=x1 {
                    let k = gy * gw + gx;
                    if floor < hgt[k] {
                        hgt[k] = floor;
                    }
                }
            }
        }
    }
}

/// Which lake's sheet lies over each square of the vertex grid. A sheet lies
/// over the nodes of its lake, and over the half of each node beside them
/// that faces the lake, if that node stands no lower than the water: the
/// shore is then where the ground comes up through the sheet, between a node
/// of the lake and the dry node beside it. A node beside the lake that is
/// lower than its water is where the lake's river leaves it, and the sheet
/// stops short of it, or it would hang over the valley below.
fn sheets(l: &NewLand, gw: usize, gh: usize) -> Vec<u8> {
    let (sw, sh) = (gw - 1, gh - 1);
    let fine = l.fine as f32;
    let mut out = vec![0u8; sw * sh];
    for j in 0..sh {
        for i in 0..sw {
            // the square's middle, and the node it lies in
            let (x, y) = ((i as f32 + 0.5) / VRES as f32, (j as f32 + 0.5) / VRES as f32);
            let (ni, nj) = (((x * fine) as usize).min(l.fw - 1), ((y * fine) as usize).min(l.fh - 1));
            let n = nj * l.fw + ni;
            if l.lake[n] > 0 {
                out[j * sw + i] = l.lake[n];
                continue;
            }
            // the nodes this part of the node faces: across its side, across its end, across its corner
            let (sx, sy) = (if x * fine - ni as f32 >= 0.5 { 1isize } else { -1 }, if y * fine - nj as f32 >= 0.5 { 1isize } else { -1 });
            for (dx, dy) in [(sx, 0), (0, sy), (sx, sy)] {
                let (mi, mj) = (ni as isize + dx, nj as isize + dy);
                if mi < 0 || mj < 0 || mi as usize >= l.fw || mj as usize >= l.fh {
                    continue;
                }
                let id = l.lake[mj as usize * l.fw + mi as usize];
                if id > 0 && l.height[n] >= l.lake_level(id) - 0.5 {
                    out[j * sw + i] = id;
                }
            }
        }
    }
    out
}

/// How far each cell of a grid is from the nearest cell that `seed` is true
/// of, in steps: straight steps count 1 and diagonal ones the square root of 2.
fn chamfer(w: usize, h: usize, seed: &[bool]) -> Vec<f32> {
    let big = 1e9f32;
    let mut d: Vec<f32> = seed.iter().map(|&s| if s { 0.0 } else { big }).collect();
    let r2 = std::f32::consts::SQRT_2;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let mut m = d[i];
            if x > 0 {
                m = m.min(d[i - 1] + 1.0);
            }
            if y > 0 {
                m = m.min(d[i - w] + 1.0);
                if x > 0 {
                    m = m.min(d[i - w - 1] + r2);
                }
                if x + 1 < w {
                    m = m.min(d[i - w + 1] + r2);
                }
            }
            d[i] = m;
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            let mut m = d[i];
            if x + 1 < w {
                m = m.min(d[i + 1] + 1.0);
            }
            if y + 1 < h {
                m = m.min(d[i + w] + 1.0);
                if x + 1 < w {
                    m = m.min(d[i + w + 1] + r2);
                }
                if x > 0 {
                    m = m.min(d[i + w - 1] + r2);
                }
            }
            d[i] = m;
        }
    }
    d
}

/// The heights, the rivers, the valley floors and the lakes from the core's
/// land. `terrain` is the record's class of each cell (0 for water). For the one ground (`one`)
/// no river's bed is cut, as one_ground.rs cuts its own.
pub fn ground_as(l: &NewLand, terrain: &[u8], one: bool) -> Made {
    use rayon::prelude::*;
    let (gw, gh) = (l.w * VRES + 1, l.h * VRES + 1);
    let res = VRES as f32;
    let at = |k: usize| ((k % gw) as f32 / res, (k / gw) as f32 / res);
    let t0 = std::time::Instant::now();
    // the cells' meeting places, which the narrow shores, the rivers and the sea's shore all read,
    // before any of them (`NewLand::middles` keeps them, and two at once would wait on each other)
    l.middles(terrain);
    let metres: Vec<f32> = (0..gw * gh).into_par_iter().map(|k| l.metres_at(at(k).0, at(k).1)).collect();
    // the sea's shore wants only the ground as laid, so it is worked out beside all that comes
    // before the levelling under it, on a core of its own where there is one (Lexi 112)
    let (mut sea_shore, (floodplain, marsh, mut hgt, rivers, t_lay, t_bed)) = rayon::join(
        || super::shore::shore_unless_old(l, terrain, Some((&metres, gw, gh))),
        || {
            let floodplain: Vec<f32> = (0..gw * gh).into_par_iter().map(|k| l.share_at(at(k).0, at(k).1, |n| l.wet[n] > 0)).collect();
            // the marsh as drawn: all of it inland, and by the sea only where the sea is sheltered (marsh.rs)
            let drawn = super::marsh::marsh(l).drawn;
            let marsh: Vec<f32> = (0..gw * gh).into_par_iter().map(|k| l.mean_at(at(k).0, at(k).1, &drawn)).collect();
            let mut hgt: Vec<f32> = metres.iter().map(|&m| units(m)).collect();
            smooth_sea_floor(&metres, &mut hgt, gw, gh);
            let narrow = smooth_narrow_shores(l, &metres, &mut hgt, gw, gh, terrain);
            if narrow > 0 {
                eprintln!("water: the shores of narrow water smoothed at {narrow} vertices");
            }
            let t_lay = t0.elapsed();

            let t1 = std::time::Instant::now();
            let rivers = rivers(l, terrain);
            let white: Vec<bool> = rivers.iter().flat_map(|rv| crate::rivers::falls(rv, 0, rv.pts.len()).into_iter().map(move |(t, f)| crate::rivers::sheer(rv, t, f))).collect();
            let falls = white.iter().filter(|&&s| s).count();
            eprintln!("rivers: {} drawn, {falls} waterfalls, {} rapids", rivers.len(), white.len() - falls);
            // (and the largest lakes, where a picture of one is wanted: the cut's, cut.rs)
            let mut lakes: Vec<&super::Lake> = l.lakes.iter().collect();
            lakes.sort_by(|a, b| b.area_km2.total_cmp(&a.area_km2));
            eprintln!("lakes: {}; the largest {}", lakes.len(), lakes.iter().take(3).map(|k| format!("{:.0} km2 at {:.1},{:.1}", k.area_km2, k.x, k.y)).collect::<Vec<_>>().join(", "));
            // (the one ground cuts each river's channel itself, to the river's own width: one_ground.rs)
            if !one {
                bed(&rivers, &mut hgt, gw, gh);
            }
            let straits = open_straits(l, &mut hgt, gw, gh, terrain);
            if straits > 0 {
                eprintln!("water: {straits} narrow ways of the sea, corner to corner, kept open");
            }
            (floodplain, marsh, hgt, rivers, t_lay, t1.elapsed())
        },
    );
    // the ground under the sea as it is drawn, level with it
    let t1 = std::time::Instant::now();
    let levelled = level_under_drawn_sea(&sea_shore, l, terrain, &mut hgt, gw, gh);
    if levelled > 0 {
        eprintln!("water: the ground under the sea as drawn levelled at {levelled} vertices");
    }
    // and the ground as drawn, smoothed, which the shore is painted by (Lexi 120)
    sea_shore.set_rise(&hgt, gw, gh);
    let t_bed = t_bed + t1.elapsed();

    // the lakes: where each sheet lies and how high, and how far every vertex is from one's water
    let t2 = std::time::Instant::now();
    let sheet = sheets(l, gw, gh);
    let surface: Vec<f32> = l.lakes.iter().map(|lake| units(lake.level) + LAKE_LIFT).collect();
    let (sw, sh) = (gw - 1, gh - 1);
    let under: Vec<bool> = (0..gw * gh)
        .map(|k| {
            // a vertex is under a lake if a sheet lies over a square it is a corner of and stands above it
            let (i, j) = (k % gw, k / gw);
            let mut wet = false;
            for (di, dj) in [(0usize, 0usize), (1, 0), (0, 1), (1, 1)] {
                if i >= di && j >= dj && i - di < sw && j - dj < sh {
                    let id = sheet[(j - dj) * sw + i - di];
                    wet |= id > 0 && hgt[k] < surface[id as usize - 1];
                }
            }
            wet
        })
        .collect();
    // (a vertex on the water counts as half a step inside it)
    let lake_dist: Vec<f32> = chamfer(gw, gh, &under).iter().map(|&d| (d - 0.5) / res).collect();
    let t_lakes = t2.elapsed();

    // the cells the record calls water that hold dry ground: a tenth of the cell's vertices or more
    // stand above the building line and out of any lake
    let shore_cell: Vec<bool> = (0..l.w * l.h)
        .map(|c| {
            if terrain[c] != 0 {
                return false;
            }
            let (cx, cy) = (c % l.w, c / l.w);
            let mut dry = 0;
            for j in 0..VRES {
                for i in 0..VRES {
                    let k = (cy * VRES + j) * gw + cx * VRES + i;
                    dry += (hgt[k] >= 0.05 && !under[k]) as usize;
                }
            }
            dry * 10 >= VRES * VRES
        })
        .collect();

    if std::env::var_os("ISOSTATE_TIMING").is_some() {
        let points: usize = rivers.iter().map(|r| r.pts.len()).sum();
        let km: f32 = rivers.iter().map(|rv| rv.pts.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>()).sum::<f32>() * CELL_M / 1000.0;
        eprintln!(
            "timing the new land's ground: {gw} by {gh} vertices laid through {} by {} nodes in {:.1} ms; {} rivers of {points} points and {km:.0} km bedded in {:.1} ms; {} lakes under {} squares of sheet, and the distance to them, in {:.1} ms; {} cells of water hold dry shore",
            l.fw,
            l.fh,
            t_lay.as_secs_f64() * 1e3,
            rivers.len(),
            t_bed.as_secs_f64() * 1e3,
            l.lakes.len(),
            sheet.iter().filter(|&&s| s > 0).count(),
            t_lakes.as_secs_f64() * 1e3,
            shore_cell.iter().filter(|&&s| s).count()
        );
    }
    Made { hgt, rivers, floodplain, laid: Laid { gw, gh, metres, marsh, sheet, surface, lake_dist, shore_cell, sea_shore } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stretch_keeps_the_old_shore_s_thresholds_and_goes_back_again() {
        // the tide is nought, the first metres clear the building line, and the hills are raised three times
        assert_eq!(units(0.0), 0.0);
        assert!(units(0.3) < 0.022 && units(0.5) > 0.022, "the beach is the first third of a metre or so: {} and {}", units(0.3), units(0.5));
        assert!(units(1.4) < 0.05 && units(1.5) > 0.05, "nothing is built on the first metre and a half: {} and {}", units(1.4), units(1.5));
        assert!((units(1000.0) - (1.5 + 0.055)).abs() < 1e-4, "{}", units(1000.0));
        assert!((units(600.0) - units(400.0) - RELIEF * 200.0 / CELL_M).abs() < 1e-5);
        // and a rise is drawn the same height wherever it stands, from a few metres over the tide
        for base in [8.0f32, 40.0, 500.0] {
            assert!((units(base + 67.0) - units(base) - rise(67.0)).abs() < 1e-4, "a rise of 67 m from {base} m");
        }
        // under the sea: a tideway of a metre is under the sea floor's line, 5 m is 0.17 down, the deep 1.2
        assert!(units(-0.2) < -0.004 && units(-1.0) < -0.04);
        assert!((units(-5.0) + 0.17).abs() < 0.001 && (units(-165.0) + 1.25).abs() < 0.001, "{} and {}", units(-5.0), units(-165.0));
        // it only ever rises, and `metres` undoes it
        let mut last = units(-200.0);
        for i in -1999..=10000 {
            let m = i as f32 * 0.1;
            let u = units(m);
            assert!(u > last, "the stretch falls at {m} m");
            last = u;
            let back = metres(u);
            assert!((back - m).abs() < 0.02 + 2e-4 * m.abs(), "{m} m is drawn at {u} and read back as {back} m");
        }
    }

    /// The relief drawn (`relief`): at 1 every height is the one the game has always drawn, to
    /// the bit, so the picture is main's to the pixel; taller, the hills over the shore's stretch
    /// are raised and nothing else, and the rules read them back as they were written.
    #[test]
    fn relief_one_draws_every_height_as_before_and_taller_is_undone_by_the_rules() {
        // (the setting is never changed by a test: tests run side by side in one program)
        assert_eq!(relief(), 1.0);
        for i in -2000..=30000 {
            let m = i as f32 * 0.1;
            assert_eq!(units(m).to_bits(), units_ruled(m).to_bits(), "{m} m");
            assert_eq!(taller_at(units_ruled(m), 1.0).to_bits(), units_ruled(m).to_bits());
            assert_eq!(ruled_at(units_ruled(m), 1.0).to_bits(), units_ruled(m).to_bits());
            assert_eq!(rise(m).to_bits(), (RELIEF * m / CELL_M).to_bits(), "a rise of {m} m");
        }
        for r in [1.5f32, 2.0, 3.0] {
            // the sea's floor, the beach and the building line stay where they were
            for m in [-50.0f32, -1.0, 0.0, 0.3, 1.0, 1.45] {
                assert_eq!(taller_at(units_ruled(m), r), units_ruled(m), "{m} m at {r}");
            }
            // a hill of 1,000 m stands r times as high over the shore's top
            let hill = taller_at(units_ruled(1000.0), r);
            assert!((hill - SHORE_TOP - r * (units_ruled(1000.0) - SHORE_TOP)).abs() < 1e-5, "{hill} at {r}");
            // and every height drawn is read back by the rules as it was written
            for i in -200..=3000 {
                let u = units_ruled(i as f32);
                assert!((ruled_at(taller_at(u, r), r) - u).abs() < 1e-5, "{i} m at {r}");
            }
        }
    }
}

