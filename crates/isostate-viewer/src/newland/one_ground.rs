//! The one ground: the viewer's half of docs/designs/water-ground.md (its stage 1), on by default
//! since 4 December 2026 on the new land; `ISOSTATE_ONE_GROUND=0` (or `off`) draws today's ground,
//! the ribbons and the lakes' sheets, instead.
//!
//! Today the water is drawn three ways (the rivers as ribbons, the lakes as sheets of the mesh's
//! squares, the sea by its smooth shore), and the ground under a river is a trench as wide as the
//! mesh's squares. Here every water is one field and the ground is one function of it:
//!
//! 1. **The water as one field.** Each river is its line with its width (`River`), each lake a
//!    smooth shore round the core's nodes under it, made as the sea's is (`LakeShore`), and the sea
//!    its smooth shore (`shore.rs`). Each gives a signed distance from its water's edge, in cells (less
//!    than nought in the water), and the three are joined by a smooth minimum, so that a river
//!    meets the sea, a lake or another river with a rounded join and no seam (`Water::at`). Near
//!    the sea a river that reaches it widens into a funnel (`FLARE`). The water's level is the
//!    level of the water nearest, blended across a join.
//! 2. **The ground as one function of it** (`Water::ground`): the ground as laid today with no
//!    river's bed cut in it, and then, by the field, a channel under each river and lake, a bank
//!    that comes up from the water's edge, and beyond the bank the ground as laid. The sea's own
//!    ground is left as today's careful shore has it.
//! 3. **A mesh fitted to the water's edges** (`OneGround::build`): the 250 m squares of today's
//!    mesh, and wherever the water's edge or the bank's top runs through one, that square cut along
//!    those lines (found on a raster sixteen times finer, so a river's banks lie where its width
//!    puts them, at any angle) and its pieces cut into triangles. Every vertex stands at the
//!    function's height.
//! 4. **One answer to whoever asks**: the ground's height anywhere is the mesh's own surface
//!    (`OneGround::height`), and whether a spot is under water and how deep is the mesh's own
//!    water (`OneGround::water`); `world::height_at`, `world::water_dist` and
//!    `terrain::mesh_height` read these when the setting is on, so the drawn ground and the asked
//!    ground are one thing.
//!
//! The water drawn is the mesh's own triangles in the water, at the water's level (`water_mesh`),
//! save where the sea's shader draws the sea: rivers, lakes and their joins with the sea as one
//! mesh in the sea's own material, each vertex carrying the depth its colour reads and the water's
//! span, so that a river comes into a lake or the sea in one colour (terrain.rs `spawn_sea`,
//! sea.wesl); the ground under it is painted as a bed and its banks as wet earth and reeds
//! (terrain.wesl `beds_and_banks`), and far off a river narrower than a pixel or so is its thread
//! (`far_river`). The rivers' ribbons and the lakes' sheets are not drawn. What it does not do yet,
//! and why, is in the design page.

use std::collections::HashMap;

use bevy::math::{Vec2, Vec3};
use rayon::prelude::*;

use super::shore::Shore;
use super::{Laid, NewLand};
use crate::fields::smoothstep;
use crate::rivers::River;
use crate::world::VRES;

/// Whether the one ground is drawn: always, unless `ISOSTATE_ONE_GROUND` is `0` or `off`.
pub fn wanted() -> bool {
    std::env::var("ISOSTATE_ONE_GROUND").map_or(true, |v| v != "0" && v != "off")
}

/// The raster the water's edges are found on: this many spots along a square's side (16 to a
/// 250 m square, some 16 m apart).
pub const SUB: usize = 16;
/// The narrowest a river is drawn, as half its width in cells: 12 m, so 24 m across. The core's
/// streams begin at 11 m; under 24 m the raster above cannot hold both banks apart everywhere.
pub const MIN_HALF: f32 = 0.006;
/// The bank's top, where the squares are cut a second time, in cells (60 m); the bank reaches
/// three times as far, to the valley's foot (180 m), where the ground is as it was laid.
pub const BANK: f32 = 0.03;
/// How steeply a bank may rise from the water, in the drawn height a cell along (1.5 is 1 in 2
/// in the land's real metres, drawn at three times the relief).
pub const SLOPE: f32 = 1.5;
/// The smooth minimum's reach, in cells: how round a join of two waters is (40 m).
pub const K: f32 = 0.02;
/// How far over its water the ground at the water's edge stands, in the drawn height (some 20 cm).
pub const EDGE: f32 = 0.0003;
/// How deep a river's channel is cut under its water at its middle, in the drawn height.
pub const DEPTH: f32 = 0.004;
/// How far over the tide a river's channel on the land's side of the sea's shore is cut at the
/// lowest, in the drawn height, where the ground as laid stands over it: under the tide the sea
/// would show through inland.
pub const FLOOR: f32 = 0.0002;
/// How far over its level the water is drawn (a lake's sheet was drawn so).
pub const LIFT: f32 = 0.0006;
/// How much deeper than a river's channel a lake is at its middle, in the drawn height (some 8 m),
/// and how far in from its shore it comes to that, in cells (500 m).
pub const LAKE_DEEP: f32 = 0.012;
pub const LAKE_REACH: f32 = 0.25;
/// How many times deeper the inland water's colour reads than its depth drawn: as the lakes' was
/// (terrain.rs `LAKE_DEPTH_SCALE`), since four metres of fresh water are drawn some twenty times
/// shallower than four metres of sea, and its shallows and its deep go by the sea's depths.
pub const COLOUR_DEPTH: f32 = 20.0;
/// The depth a river's water reads, across all its width, going over to its own depth read as a
/// lake's across a join with one: a river narrower than a square has no vertex in its middle (the
/// square is cut along its two edges only), so its own depth is nought from bank to bank and would
/// read as the pale shallows of a beach. This is the shelf's blue going on to the deep, near the
/// blue the rivers were drawn in before; a wider river reads a little deeper (`RIVER_TONE_WIDE`
/// for each cell of its half width).
pub const RIVER_TONE: f32 = 0.26;
/// How far in from its shore a lake's water comes to read at least as deep as a river's
/// (`RIVER_TONE`), in cells (200 m): its pale shallows are a rim along the shore. Picked by hand.
pub const LAKE_RIM: f32 = 0.1;
pub const RIVER_TONE_WIDE: f32 = 1.5;
/// What a lake's water carries for its width (`water_mesh`): wider than any river, so it is still
/// water, with foam and froth, and never fades into a thread.
pub const LAKE_SPAN: f32 = 1.0;
/// How much wider a river that reaches the sea is drawn where it meets it, and over how far
/// from the sea's shore that widening fades, in cells: a funnel, not a ribbon that stops.
pub const FLARE: f32 = 1.5;
pub const FLARE_REACH: f32 = 0.25;
/// The lines the squares are cut along: the water's edge, the bank's top, and the valley's foot.
pub const CUTS: [f32; 3] = [0.0, BANK, 3.0 * BANK];
/// How far the cut lines may stray from the raster's line when they are thinned, in cells (4 m).
const TOL: f32 = 0.002;
/// Twice the area, in square cells, under which a triangle turned over is a sliver to leave out (one
/// square metre, where a square is 62,500 m²; those found on the eight islands are 0.2 to 0.4 m²).
const SLIVER: f32 = 5e-7;
/// As far as a distance is told: past it, nothing of the water is near.
const FAR: f32 = 0.5;

/// How far from its water's edge a river's floods reach, in cells, as far as the ground lies low
/// enough: all of its depth over its level to the first (100 m), and less and less of it to none
/// at the second (500 m), so that where a valley's floor lies lower than its river the floods
/// fade out across it and do not stop at a line (`Sample::depth`). The second is as far as the
/// field is true to a river (`BUCKET`): past it a spot's bucket may not hold the river, and the
/// floods would stop along the buckets' sides.
pub const FLOOD_REACH: [f32; 2] = [0.05, BUCKET];

/// How deep a river's floods must stand over the ground for it to be under them, as the rules read
/// heights: a tenth of a metre (`newland::rise`), so that their edge lies where their depth fades
/// through it (`FLOOD_REACH`) and not along the mesh's squares. terrain.wesl has the same.
pub const FLOOD_EDGE: f32 = 0.00015;

/// Which water a spot is nearest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    River,
    Lake,
    Sea,
}

/// What the water's field says at a spot.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    /// the signed distance from the water's edge, all waters joined, in cells (under nought in the water)
    pub w: f32,
    /// the same, of the rivers and lakes alone
    pub inland: f32,
    /// the sea's smooth shore's distance alone
    pub sea: f32,
    /// the water's level there (that of the nearest water, blended across a join), drawn height
    pub level: f32,
    /// the nearest water
    pub kind: Kind,
    /// half the nearest river's width where it is nearest, in cells (as drawn: at least `MIN_HALF`)
    pub half: f32,
    /// how much of the spot is the rivers' and lakes', not the sea's: 1 away from the sea
    pub inland_share: f32,
    /// the nearest lake's smooth shore's distance alone (under nought in a lake)
    pub lake: f32,
    /// the nearest river's edge's distance alone
    pub river: f32,
    /// how deep the nearest river is at its mean flow there (`River::depth`), as much as the
    /// spot's water is the river's, as its level is, and as far as its floods reach
    /// (`FLOOD_REACH`): nought by a lake or the sea, whose waters keep no seasons here, and far
    /// from any river
    pub depth: f32,
}

impl Sample {
    /// The water's span at a spot (`OneGround::span`): the nearest river's half width, going over
    /// to `LAKE_SPAN` across a join with a lake as the smooth minimum rounds it.
    pub fn span(&self) -> f32 {
        lerp(self.half, LAKE_SPAN, smoothstep(-K, K, self.river - self.lake))
    }
}

#[derive(Clone, Copy, Debug)]
struct Seg {
    a: Vec2,
    b: Vec2,
    half: (f32, f32),
    level: (f32, f32),
    depth: (f32, f32),
    mouth: bool,
    /// its river's line (`River::line`) and one, or nought
    line: u32,
}

/// The water as one field, and the ground as one function of it.
pub struct Water {
    /// the rivers' lengths in buckets a quarter of a cell across
    segs: Vec<Seg>,
    buckets: Vec<Vec<u32>>,
    bw: usize,
    bh: usize,
    sea: Shore,
    /// each lake's smooth shore, and per cell of the map the lakes whose shores reach it
    lakes: Vec<LakeShore>,
    lakes_by_cell: Vec<Vec<u8>>,
    map_w: usize,
    /// each lake's level, drawn height
    lake_level: Vec<f32>,
    /// the ground as laid with no river's bed cut, at every vertex of the regular grid
    pub base: Vec<f32>,
    gw: usize,
    gh: usize,
}

const BUCKET: f32 = 0.25;

/// The smooth minimum of two distances (a polynomial one): `K` round where they meet.
fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// A lake's smooth shore: as the sea's (`shore.rs`), the core's nodes under the lake read as -1
/// and the rest as +1 straight across from node to node, smoothed over some 250 m, and each spot
/// of a grid sixteen to a cell given its distance from where that field is nought, in cells. So a
/// lake is the shape the core gives it, rounded, and not the squares of the mesh it lies over nor
/// the ground's own contour at its level, which wanders where the ground is nearly flat.
pub struct LakeShore {
    id: u8,
    /// the grid's first spot, in spots, and its size
    x0: usize,
    z0: usize,
    w: usize,
    h: usize,
    sd: Vec<f32>,
}

impl LakeShore {
    const PER: usize = 16;

    fn new(l: &NewLand, id: u8) -> Option<LakeShore> {
        let nodes: Vec<usize> = (0..l.lake.len()).filter(|&n| l.lake[n] == id).collect();
        if nodes.is_empty() {
            return None;
        }
        let per = Self::PER as f32;
        let fine = l.fine as f32;
        // the grid: the lake's nodes and `FAR` round them
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for &n in &nodes {
            let p = Vec2::new(((n % l.fw) as f32 + 0.5) / fine, ((n / l.fw) as f32 + 0.5) / fine);
            lo = lo.min(p);
            hi = hi.max(p);
        }
        let (lo, hi) = ((lo - Vec2::splat(FAR + 0.3)).max(Vec2::ZERO), (hi + Vec2::splat(FAR + 0.3)).min(Vec2::new(l.w as f32, l.h as f32)));
        let (x0, z0) = ((lo.x * per) as usize, (lo.y * per) as usize);
        let (w, h) = ((hi.x * per) as usize - x0 + 1, (hi.y * per) as usize - z0 + 1);
        // the field straight across from node to node
        let level = l.lakes.get(id as usize - 1).map_or(0.0, |lk| lk.level);
        let node = |i: isize, j: isize| -> f32 {
            let (i, j) = (i.clamp(0, l.fw as isize - 1) as usize, j.clamp(0, l.fh as isize - 1) as usize);
            if l.lake[j * l.fw + i] == id { -1.0 } else { shore_reach(l, id, level, i, j) }
        };
        let mut f: Vec<f32> = (0..w * h)
            .map(|k| {
                let (x, z) = (((x0 + k % w) as f32 + 0.5) / per, ((z0 + k / w) as f32 + 0.5) / per);
                let (fx, fz) = (x * fine - 0.5, z * fine - 0.5);
                let (i, j) = (fx.floor(), fz.floor());
                let (tx, tz) = (fx - i, fz - j);
                let (i, j) = (i as isize, j as isize);
                (node(i, j) * (1.0 - tx) + node(i + 1, j) * tx) * (1.0 - tz) + (node(i, j + 1) * (1.0 - tx) + node(i + 1, j + 1) * tx) * tz
            })
            .collect();
        // smoothed: a box of two spots each way, twice over (some 250 m in all); but held within
        // half of the straight field, so that every node of the lake is in it and every dry node
        // out of it, however thin an arm of it or a spit of land between two arms
        let raw = f.clone();
        let mut g = vec![0.0f32; w * h];
        for _ in 0..2 {
            for along_x in [true, false] {
                box_blur(&f, &mut g, w, h, along_x, 2);
                std::mem::swap(&mut f, &mut g);
            }
        }
        // (where a dry node reads under 1, `shore_reach`, the field near it is held on its own side
        // of nought, so the node itself stays dry)
        let deep = nodes.iter().any(|&n| {
            let (i, j) = ((n % l.fw) as isize, (n / l.fw) as isize);
            [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)].iter().any(|&(di, dj)| {
                let (x, y) = (i + di, j + dj);
                x >= 0 && y >= 0 && (x as usize) < l.fw && (y as usize) < l.fh && l.lake[y as usize * l.fw + x as usize] != id && shore_reach(l, id, level, x as usize, y as usize) < 1.0
            })
        });
        for (f, r) in f.iter_mut().zip(&raw) {
            *f = f.clamp(r - 0.5, r + 0.5);
            if deep && *r > 0.0 {
                *f = f.max(0.5 * r.min(0.1));
            }
        }
        // each spot's distance from where the field is nought: seeded beside the line where it
        // changes sign, then carried on by a chamfer both ways
        let step = 1.0 / per;
        let mut d = vec![f32::MAX; w * h];
        for k in 0..w * h {
            let (i, j) = (k % w, k / w);
            for (ni, nj) in [(i + 1, j), (i, j + 1)] {
                if ni >= w || nj >= h {
                    continue;
                }
                let m = nj * w + ni;
                if (f[k] < 0.0) != (f[m] < 0.0) {
                    let t = f[k] / (f[k] - f[m]);
                    d[k] = d[k].min(t * step);
                    d[m] = d[m].min((1.0 - t) * step);
                }
            }
        }
        let diag = step * std::f32::consts::SQRT_2;
        for pass in 0..2 {
            let order: Box<dyn Iterator<Item = usize>> = if pass == 0 { Box::new(0..w * h) } else { Box::new((0..w * h).rev()) };
            for k in order {
                let (i, j) = (k % w, k / w);
                let back: [(isize, isize, f32); 4] = if pass == 0 { [(-1, 0, step), (0, -1, step), (-1, -1, diag), (1, -1, diag)] } else { [(1, 0, step), (0, 1, step), (1, 1, diag), (-1, 1, diag)] };
                for (di, dj, c) in back {
                    let (ni, nj) = (i as isize + di, j as isize + dj);
                    if ni < 0 || nj < 0 || ni >= w as isize || nj >= h as isize {
                        continue;
                    }
                    let m = nj as usize * w + ni as usize;
                    if d[m] + c < d[k] {
                        d[k] = d[m] + c;
                    }
                }
            }
        }
        let sd = (0..w * h).map(|k| if f[k] < 0.0 { -d[k] } else { d[k] }.clamp(-FAR, FAR)).collect();
        Some(LakeShore { id, x0, z0, w, h, sd })
    }

    /// From a spot near the lake (within some 600 m of its shore), the spot well inside its water
    /// that is reached going straight down its field; none if the spot is not near it.
    fn into_water(&self, p: Vec2) -> Option<Vec2> {
        let d = self.at(p.x, p.y);
        if !(-0.03..0.3).contains(&d) {
            return None;
        }
        let e = 0.01;
        let mut q = p;
        for _ in 0..40 {
            if self.at(q.x, q.y) < -0.03 {
                return Some(q);
            }
            let g = Vec2::new(self.at(q.x + e, q.y) - self.at(q.x - e, q.y), self.at(q.x, q.y + e) - self.at(q.x, q.y - e));
            q -= g.normalize_or_zero() * 0.02;
        }
        None
    }

    /// The distance at a spot of the map in cells, between the grid's spots; `FAR` off its grid.
    fn at(&self, x: f32, z: f32) -> f32 {
        let per = Self::PER as f32;
        let (fx, fz) = (x * per - 0.5 - self.x0 as f32, z * per - 0.5 - self.z0 as f32);
        if fx < 0.0 || fz < 0.0 || fx >= (self.w - 1) as f32 || fz >= (self.h - 1) as f32 {
            return FAR;
        }
        let (i, j) = (fx as usize, fz as usize);
        let (tx, tz) = (fx - i as f32, fz - j as f32);
        let k = j * self.w + i;
        let s = &self.sd;
        (s[k] * (1.0 - tx) + s[k + 1] * tx) * (1.0 - tz) + (s[k + self.w] * (1.0 - tx) + s[k + self.w + 1] * tx) * tz
    }
}

/// What a dry node `(i, j)` beside lake `id` (its water at `level` m) reads in the lake's field: 1,
/// so that the shore runs halfway between it and the lake's nodes, unless the ground falls from it
/// to the lake's bed so far that it crosses the water's level nearer to it than halfway; then the
/// ground's share of that fall over the water, so that the shore runs about where the ground meets
/// the water (never under a twentieth, so that the node itself stays dry). A deep pit with a low
/// rim, as the planet's sea in a hollow kept as a lake is (55 m deep in one node with its rim at
/// 5.7 m), was drawn as a small round lake in a dry pit below its own water; a lake of the islands,
/// its bed a few metres down and its shore rising more than that, reads 1 as before. A node lower
/// than the water is where the lake's river leaves it: 1, so the water does not follow it down.
fn shore_reach(l: &NewLand, id: u8, level: f32, i: usize, j: usize) -> f32 {
    let h = l.height[j * l.fw + i];
    if h < level {
        return 1.0;
    }
    let mut bed = f32::MAX;
    for dj in -1..=1isize {
        for di in -1..=1isize {
            let (x, y) = (i as isize + di, j as isize + dj);
            if x >= 0 && y >= 0 && (x as usize) < l.fw && (y as usize) < l.fh {
                let n = y as usize * l.fw + x as usize;
                if l.lake[n] == id {
                    bed = bed.min(l.height[n]);
                }
            }
        }
    }
    if bed >= level {
        return 1.0;
    }
    ((h - level) / (level - bed)).clamp(0.05, 1.0)
}

/// A box blur of radius `r` spots along one axis, from `from` into `to` (as shore.rs's).
fn box_blur(from: &[f32], to: &mut [f32], w: usize, h: usize, along_x: bool, r: usize) {
    let (n, m) = if along_x { (h, w) } else { (w, h) };
    for line in 0..n {
        let at = |i: usize| if along_x { line * w + i } else { i * w + line };
        let (mut sum, mut count) = (0.0f32, 0usize);
        for i in 0..=r.min(m - 1) {
            sum += from[at(i)];
            count += 1;
        }
        for i in 0..m {
            to[at(i)] = sum / count as f32;
            if i + r + 1 < m {
                sum += from[at(i + r + 1)];
                count += 1;
            }
            if i >= r {
                sum -= from[at(i - r)];
                count -= 1;
            }
        }
    }
}

impl Water {
    /// The water of the new land as one field: the rivers as drawn today (`rivers`, from the
    /// core's lines), each lake's smooth shore round the core's nodes under it (`LakeShore`), the
    /// sea's smooth shore from `laid`, and `base`, the ground as laid with no river's bed cut, on
    /// the regular grid.
    pub fn new(l: &NewLand, rivers: &[River], laid: &Laid, base: Vec<f32>) -> Water {
        let (map_w, map_h) = (l.w, l.h);
        let lakes: Vec<LakeShore> = (1..=l.lakes.len().min(255)).filter_map(|id| LakeShore::new(l, id as u8)).collect();
        let (bw, bh) = ((map_w as f32 / BUCKET).ceil() as usize + 1, (map_h as f32 / BUCKET).ceil() as usize + 1);
        let mut buckets = vec![Vec::new(); bw * bh];
        let mut segs = Vec::new();
        for rv in rivers {
            // a river that leaves a lake begins at the core's outlet, the node beside the lake, and
            // one that ends in a lake ends at its last node; the lake's shore, rounded, can stand
            // back from either: the river is carried on, straight, into the lake's water
            let (mut pts, mut half, mut level) = (rv.pts.clone(), rv.half.clone(), rv.level.clone());
            let mut depth = if rv.depth.len() == pts.len() { rv.depth.clone() } else { vec![0.0; pts.len()] };
            if pts.len() >= 2 {
                for head in [true, false] {
                    let end = if head { 0 } else { pts.len() - 1 };
                    if let Some(q) = lakes.iter().find_map(|lk| lk.into_water(pts[end])) {
                        if head {
                            pts.insert(0, q);
                            half.insert(0, half[0]);
                            level.insert(0, level[0]);
                            depth.insert(0, depth[0]);
                        } else {
                            pts.push(q);
                            half.push(half[end]);
                            level.push(level[end]);
                            depth.push(depth[end]);
                        }
                    }
                }
            }
            for i in 0..pts.len().saturating_sub(1) {
                if level[i] < -0.005 && level[i + 1] < -0.005 {
                    continue;
                }
                let (a, b) = (pts[i], pts[i + 1]);
                // (each length is in every bucket within a quarter of a cell of its water, so the
                // field is true to that distance from it, which the banks and the cuts need)
                let reach = half[i].max(half[i + 1]).max(MIN_HALF) * (1.0 + if rv.mouth { FLARE } else { 0.0 }) + BUCKET;
                let (lo, hi) = (a.min(b) - Vec2::splat(reach), a.max(b) + Vec2::splat(reach));
                let id = segs.len() as u32;
                let line = rv.line.map_or(0, |n| n as u32 + 1);
                segs.push(Seg { a, b, half: (half[i], half[i + 1]), level: (level[i].max(0.0), level[i + 1].max(0.0)), depth: (depth[i], depth[i + 1]), mouth: rv.mouth, line });
                for by in ((lo.y / BUCKET).floor().max(0.0) as usize)..=((hi.y / BUCKET).floor().max(0.0) as usize).min(bh - 1) {
                    for bx in ((lo.x / BUCKET).floor().max(0.0) as usize)..=((hi.x / BUCKET).floor().max(0.0) as usize).min(bw - 1) {
                        buckets[by * bw + bx].push(id);
                    }
                }
            }
        }
        let lake_level = laid.surface.iter().map(|s| s - 0.0006).collect();
        let mut lakes_by_cell = vec![Vec::new(); map_w * map_h];
        for (k, lk) in lakes.iter().enumerate() {
            let per = LakeShore::PER;
            for cz in lk.z0 / per..((lk.z0 + lk.h) / per + 1).min(map_h) {
                for cx in lk.x0 / per..((lk.x0 + lk.w) / per + 1).min(map_w) {
                    lakes_by_cell[cz * map_w + cx].push(k as u8);
                }
            }
        }
        Water { segs, buckets, bw, bh, sea: laid.sea_shore.clone(), lakes, lakes_by_cell, map_w, lake_level, base, gw: laid.dims().0, gh: laid.dims().1 }
    }

    /// The ground as laid, between the grid's vertices (as the regular mesh's squares are read today).
    pub fn base_at(&self, x: f32, z: f32) -> f32 {
        crate::world::grid_at(&self.base, self.gw, self.gh, x, z)
    }

    /// How steeply the ground as laid rises at a spot, in drawn height a cell.
    fn base_slope(&self, x: f32, z: f32) -> f32 {
        let e = 0.5 / VRES as f32;
        let dx = self.base_at(x + e, z) - self.base_at(x - e, z);
        let dz = self.base_at(x, z + e) - self.base_at(x, z - e);
        (dx * dx + dz * dz).sqrt() / (2.0 * e)
    }

    /// The nearest river's water: its signed distance, its level and its half width there.
    fn river(&self, p: Vec2) -> (f32, f32, f32, f32) {
        let (bx, by) = ((p.x / BUCKET).floor() as isize, (p.y / BUCKET).floor() as isize);
        let mut best = (FAR, 0.0, MIN_HALF, 0.0);
        if bx < 0 || by < 0 || bx as usize >= self.bw || by as usize >= self.bh {
            return best;
        }
        for &id in &self.buckets[by as usize * self.bw + bx as usize] {
            let s = &self.segs[id as usize];
            let ab = s.b - s.a;
            let t = ((p - s.a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
            let q = s.a + ab * t;
            let along = p.distance(q);
            if along - MIN_HALF * (1.0 + FLARE) - 0.2 > best.0 {
                continue;
            }
            let mut half = lerp(s.half.0, s.half.1, t).max(MIN_HALF);
            if s.mouth {
                // a funnel where the river meets the sea
                let from_sea = self.sea_at(q.x, q.y).max(0.0);
                half *= 1.0 + FLARE * (1.0 - smoothstep(0.0, FLARE_REACH, from_sea));
            }
            let d = along - half;
            if d < best.0 {
                best = (d, lerp(s.level.0, s.level.1, t), half, lerp(s.depth.0, s.depth.1, t));
            }
        }
        best
    }

    /// Each cell of the map's river whose floods reach it: of the rivers drawn within a quarter of
    /// a cell of it, the deepest (`River::depth`), by its line and one (`River::line`); nought
    /// where none is near or none keeps a line. No flood reaches further than that
    /// (`FLOOD_REACH`), so every spot a river's floods reach is in a cell that names a river. A
    /// cell's ground goes under its river's water in the river's own months
    /// (`conditions::Field::floods`), and a cell where two rivers meet under the greater's.
    pub fn cell_rivers(&self) -> Vec<u32> {
        let (w, h) = (self.map_w, self.lakes_by_cell.len() / self.map_w.max(1));
        let per = (1.0 / BUCKET).round() as usize;
        (0..w * h)
            .map(|c| {
                let (cx, cz) = (c % w, c / w);
                let mut own = (0.0f32, 0u32);
                for by in cz * per..((cz + 1) * per).min(self.bh) {
                    for bx in cx * per..((cx + 1) * per).min(self.bw) {
                        for &id in &self.buckets[by * self.bw + bx] {
                            let s = &self.segs[id as usize];
                            let d = s.depth.0.max(s.depth.1);
                            if s.line > 0 && d > own.0 {
                                own = (d, s.line);
                            }
                        }
                    }
                }
                own.1
            })
            .collect()
    }

    /// The sea's smooth shore's distance (or, with the old shore, the ground as laid at the tide).
    pub fn sea_at(&self, x: f32, z: f32) -> f32 {
        if self.sea.w > 0 {
            self.sea.at(x, z)
        } else {
            (self.base_at(x, z) / self.base_slope(x, z).max(0.1)).clamp(-FAR, FAR)
        }
    }

    /// Whether a spot is inside a lake's smooth shore.
    pub fn in_lake(&self, x: f32, z: f32) -> bool {
        self.lake(x, z).0 < 0.0
    }

    /// The nearest lake's water: its signed distance from the lake's smooth shore, and its level.
    fn lake(&self, x: f32, z: f32) -> (f32, f32) {
        let mut best = (FAR, 0.0);
        if x < 0.0 || z < 0.0 || x as usize >= self.map_w || z as usize * self.map_w >= self.lakes_by_cell.len() {
            return best;
        }
        for &k in &self.lakes_by_cell[z as usize * self.map_w + x as usize] {
            let lk = &self.lakes[k as usize];
            let d = lk.at(x, z);
            if d < best.0 {
                best = (d, self.lake_level.get(lk.id as usize - 1).copied().unwrap_or(0.0));
            }
        }
        best
    }

    /// What the water's field says at a spot of the map, in cells.
    pub fn at(&self, x: f32, z: f32) -> Sample {
        let (dr, lr, half, depth) = self.river(Vec2::new(x, z));
        let (dl, ll) = self.lake(x, z);
        let ds = self.sea_at(x, z);
        let inland = smin(dr, dl, K);
        let w = smin(inland, ds, K);
        // the level: each water's, weighted by how near its edge the spot is against the nearest's
        let m = dr.min(dl).min(ds);
        let tau = 0.5 * K;
        let (er, el, es) = ((-(dr - m) / tau).exp(), (-(dl - m) / tau).exp(), (-(ds - m) / tau).exp());
        let sum = er + el + es;
        let level = (er * lr + el * ll) / sum;
        let kind = if dr <= dl && dr <= ds { Kind::River } else if dl <= ds { Kind::Lake } else { Kind::Sea };
        let depth = depth * er / sum * (1.0 - smoothstep(FLOOD_REACH[0], FLOOD_REACH[1], dr));
        Sample { w, inland, sea: ds, level, kind, half, inland_share: (er + el) / sum, lake: dl, river: dr, depth }
    }

    /// The one ground's height at a spot, from the field there (`s`) and the ground as laid.
    ///
    /// It only ever cuts: nowhere does it stand over the ground as laid through the core's nodes,
    /// and on the land's side of the sea's shore it cuts no lower than just over the tide.
    /// Where a river's line runs over land lower than its water, the ground is left low and the
    /// water's edge stands a little over it; raising the land to its river is the core's to do,
    /// by its nodes (the design's stage 4), not the viewer's by its own.
    pub fn ground(&self, x: f32, z: f32, s: &Sample) -> f32 {
        let b = self.base_at(x, z);
        let l = s.level;
        // on the land's side of the sea's shore never under the tide, where the sea would show
        // through: a river's channel by its mouth is cut no deeper than the sea's level
        let floor = if s.sea > 0.0 { b.min(FLOOR * smoothstep(0.0, 0.05, s.sea)) } else { f32::MIN };
        let cut = if s.w < 0.0 {
            // a channel under the water: from the edge down to the bed, as wide as the water is
            let hw = if s.kind == Kind::River { s.half } else { 0.02 };
            let sm = smoothstep(0.0, hw.max(0.004), -s.w);
            // (a lake deepens toward its middle, so that it reads as deep water and not as a
            // sheet over the fields: stage 1)
            // (a channel's depth and a lake's are the land's, and drawn as much taller as it is:
            // `newland::relief`; the water's edge over the ground is a size of its own)
            let prof = l + EDGE - (EDGE + super::steeper(DEPTH)) * sm - super::steeper(LAKE_DEEP) * smoothstep(0.0, LAKE_REACH, -s.lake);
            let channel = lerp(prof, prof.min(b), sm);
            // the sea's own ground as today's shore has it, a join between the two blended
            lerp(b, channel, s.inland_share).min(prof)
        } else {
            // a bank from the water's edge, no steeper than `SLOPE`, and the ground as laid from
            // the valley's foot (the third cut) on: the bank mends only where the river's line and
            // the ground as laid disagree at the water, and leaves the core's heights beyond it be
            let lb = l + EDGE + (b - l - EDGE).clamp(0.0, super::steeper(SLOPE) * s.w);
            let bank = lerp(lb, b, smoothstep(0.0, CUTS[2], s.w));
            lerp(b, bank, s.inland_share)
        };
        cut.min(b).max(floor)
    }
}

/// What a triangle of the one ground is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lies {
    Land,
    /// under water the one ground draws (a river or a lake, or the join of one with the sea)
    Water,
    /// under the sea, which the sea's own shader draws
    Sea,
}

/// The one ground as a mesh: the regular grid's vertices first (vertex `k` of the grid is vertex
/// `k` here), then the points where the squares were cut; and its triangles, square by square.
pub struct OneGround {
    pub gw: usize,
    pub gh: usize,
    /// x, the ground's height, z
    pub verts: Vec<Vec3>,
    /// the water's level at each vertex (drawn height)
    pub level: Vec<f32>,
    /// at each vertex, the distance from the rivers' and lakes' edge (the field's `inland`, in
    /// cells, under nought in their water), for the paint of the beds and the banks (terrain.wesl)
    pub inland: Vec<f32>,
    /// at each vertex, the half width of the river nearest (as drawn, flared at a mouth), or
    /// `LAKE_SPAN` where a lake is nearest: whether the water there is a river's or still
    pub span: Vec<f32>,
    /// at each vertex, how deep the river nearest is at its mean flow (`Sample::depth`): its
    /// floods stand that times its stage over its level (`flood_over`, terrain.wesl `floods`)
    pub depth: Vec<f32>,
    pub tris: Vec<[u32; 3]>,
    pub lies: Vec<Lies>,
    /// per square of the grid, where its triangles begin in `tris` (and one past the last)
    pub(crate) start: Vec<u32>,
    pub water: Water,
    /// what building it came to: squares cut, loops of a cut line left out, faces that would not
    /// part into triangles by their ears, the squares a turned over sliver was left out of (where
    /// a neighbour of it lies over that square metre), milliseconds
    pub cut_squares: usize,
    pub loops: usize,
    pub fans: usize,
    pub slivers: Vec<usize>,
    pub ms: f64,
}

/// A point of a square as it is cut: a vertex of the grid, or where a cut line crosses an edge of
/// the raster (its spot and direction, and which cut), which a square beside it finds the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Key {
    Grid(u32),
    Cross(u64, u8),
}

struct Piece {
    pts: Vec<(Key, Vec2)>,
    tris: Vec<[u32; 3]>,
    lies: Vec<Lies>,
    loops: usize,
    fans: usize,
    /// the squares beside it its cut lines run into, by side (0 north, 1 east, 2 south, 3 west)
    touches: [bool; 4],
}

impl OneGround {
    /// The one ground of the new land `l`, from the rivers as drawn today, the lakes' sheets and
    /// the sea's shore of `laid`, and `base`, the ground as laid with no river's bed cut.
    pub fn build(l: &NewLand, rivers: &[River], laid: &Laid, base: Vec<f32>) -> OneGround {
        let t0 = std::time::Instant::now();
        let (gw, gh) = (l.w * VRES + 1, l.h * VRES + 1);
        let water = Water::new(l, rivers, laid, base);
        let (sw, sh) = (gw - 1, gh - 1);
        let res = VRES as f32;
        // which squares a cut line may run through: those whose middle lies within reach of one
        let reach = CUTS[CUTS.len() - 1] + 0.75 / res + 0.02;
        let mut cut: Vec<bool> = (0..sw * sh)
            .into_par_iter()
            .map(|s| {
                let w = water.at(((s % sw) as f32 + 0.5) / res, ((s / sw) as f32 + 0.5) / res).w;
                w < reach && w > -(0.75 / res + 0.02)
            })
            .collect();
        // each square in pieces; a square a cut line runs into from one cut beside it is cut too
        let mut pieces: Vec<Option<Piece>> = (0..sw * sh).map(|_| None).collect();
        loop {
            let todo: Vec<usize> = (0..sw * sh).filter(|&s| cut[s] && pieces[s].is_none()).collect();
            if todo.is_empty() {
                break;
            }
            let made: Vec<(usize, Piece)> = todo.par_iter().map(|&s| (s, cut_square(&water, s % sw, s / sw, gw))).collect();
            for (s, p) in made {
                let (i, j) = (s % sw, s / sw);
                for (side, (di, dj)) in [(0isize, -1isize), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
                    let (ni, nj) = (i as isize + di, j as isize + dj);
                    if p.touches[side] && ni >= 0 && nj >= 0 && (ni as usize) < sw && (nj as usize) < sh {
                        cut[nj as usize * sw + ni as usize] = true;
                    }
                }
                pieces[s] = Some(p);
            }
        }
        // the vertices: the grid's, then each crossing once
        let mut verts: Vec<Vec3> = (0..gw * gh).map(|k| Vec3::new((k % gw) as f32 / res, 0.0, (k / gw) as f32 / res)).collect();
        let mut crossing: HashMap<Key, u32> = HashMap::new();
        let (mut tris, mut lies, mut start) = (Vec::with_capacity(2 * sw * sh), Vec::with_capacity(2 * sw * sh), Vec::with_capacity(sw * sh + 1));
        let (mut cut_squares, mut loops, mut fans, mut slivers) = (0, 0, 0, Vec::new());
        // the squares not cut lie wholly on one side of every cut line: one look at their middles
        let whole: Vec<Lies> = (0..sw * sh)
            .into_par_iter()
            .map(|s| {
                if cut[s] {
                    return Lies::Land;
                }
                let (x0, z0) = ((s % sw) as f32 / res, (s / sw) as f32 / res);
                match lies_of(&water.at(x0 + 0.5 / res, z0 + 0.5 / res)) {
                    // (the sea's only if all of it is, as for the faces cut below)
                    Lies::Sea if [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].iter().any(|&(a, b)| water.sea_at(x0 + a / res, z0 + b / res) >= 0.0) => Lies::Water,
                    what => what,
                }
            })
            .collect();
        for s in 0..sw * sh {
            start.push(tris.len() as u32);
            let (i, j) = (s % sw, s / sw);
            match &pieces[s] {
                None => {
                    let a = (j * gw + i) as u32;
                    let (b, c) = (a + 1, a + gw as u32);
                    let d = c + 1;
                    tris.push([a, c, b]);
                    tris.push([b, c, d]);
                    lies.push(whole[s]);
                    lies.push(whole[s]);
                }
                Some(p) => {
                    cut_squares += 1;
                    loops += p.loops;
                    fans += p.fans;
                    // (only the points a triangle uses: those the thinning left out are no vertices)
                    let mut index: Vec<Option<u32>> = vec![None; p.pts.len()];
                    for (t, &li) in p.tris.iter().zip(&p.lies) {
                        let mut tri = [0u32; 3];
                        for (c, &v) in t.iter().enumerate() {
                            let v = v as usize;
                            tri[c] = *index[v].get_or_insert_with(|| match p.pts[v] {
                                (Key::Grid(k), _) => k,
                                (key, at) => *crossing.entry(key).or_insert_with(|| {
                                    verts.push(Vec3::new(at.x, 0.0, at.y));
                                    (verts.len() - 1) as u32
                                }),
                            });
                        }
                        // (a crossing two squares share is placed once, by the first; where three
                        // cut lines meet, a sliver of the second's, under a square metre, can lie
                        // turned over on its neighbour: it is left out, and the neighbour covers
                        // that square metre; one to five on each of the eight islands)
                        let [a, b, c] = tri.map(|v| Vec2::new(verts[v as usize].x, verts[v as usize].z));
                        if (b - a).perp_dot(c - a) > 0.0 && (b - a).perp_dot(c - a) < SLIVER {
                            slivers.push(s);
                            continue;
                        }
                        tris.push(tri);
                        lies.push(li);
                    }
                }
            }
        }
        start.push(tris.len() as u32);
        // every vertex at the one function's height, with its water's level
        let at: Vec<[f32; 5]> = verts
            .par_iter()
            .map(|v| {
                let s = water.at(v.x, v.z);
                [water.ground(v.x, v.z, &s), s.level, s.inland, s.span(), s.depth]
            })
            .collect();
        for (v, a) in verts.iter_mut().zip(&at) {
            v.y = a[0];
        }
        let of = |k: usize| at.iter().map(|a| a[k]).collect();
        let (level, inland, span, depth) = (of(1), of(2), of(3), of(4));
        OneGround { gw, gh, verts, level, inland, span, depth, tris, lies, start, water, cut_squares, loops, fans, slivers, ms: t0.elapsed().as_secs_f64() * 1e3 }
    }

    /// The squares whose triangles do not cover them once, each with how much of it they cover
    /// (the sum of their areas over the square's) and how many of them face down: a square so is a
    /// hole in the ground or ground drawn twice. None, if the cutting is sound.
    pub fn faults(&self) -> Vec<(usize, f32, usize)> {
        let sw = self.gw - 1;
        let whole = 1.0 / (VRES * VRES) as f32;
        (0..sw * (self.gh - 1))
            .filter_map(|s| {
                let (mut sum, mut down) = (0.0f32, 0);
                for t in self.start[s] as usize..self.start[s + 1] as usize {
                    let [a, b, c] = self.tris[t].map(|v| Vec2::new(self.verts[v as usize].x, self.verts[v as usize].z));
                    let area = (b - a).perp_dot(c - a);
                    down += (area > 0.0) as usize;
                    sum += area.abs() * 0.5;
                }
                ((sum / whole - 1.0).abs() > 1e-3 || down > 0).then_some((s, sum / whole, down))
            })
            .collect()
    }

    /// The triangle a spot lies in, and its weights at the triangle's three corners.
    pub fn locate(&self, x: f32, z: f32) -> (usize, [f32; 3]) {
        let res = VRES as f32;
        let (sw, sh) = (self.gw - 1, self.gh - 1);
        let (x, z) = (x.clamp(0.0, sw as f32 / res), z.clamp(0.0, sh as f32 / res));
        let (i, j) = (((x * res) as usize).min(sw - 1), ((z * res) as usize).min(sh - 1));
        let s = j * sw + i;
        let p = Vec2::new(x, z);
        let mut best = (usize::MAX, [0.0; 3], f32::MIN);
        for t in self.start[s] as usize..self.start[s + 1] as usize {
            let [a, b, c] = self.tris[t].map(|v| Vec2::new(self.verts[v as usize].x, self.verts[v as usize].z));
            let area = (b - a).perp_dot(c - a);
            if area.abs() < 1e-14 {
                continue;
            }
            let wa = (b - p).perp_dot(c - p) / area;
            let wb = (c - p).perp_dot(a - p) / area;
            let wc = 1.0 - wa - wb;
            // the triangle the spot is most inside of (a spot on an edge is in both)
            let inside = wa.min(wb).min(wc);
            if inside > best.2 {
                best = (t, [wa, wb, wc], inside);
                if inside >= 0.0 {
                    break;
                }
            }
        }
        (best.0, best.1)
    }

    fn interpolate(&self, t: usize, w: [f32; 3], of: impl Fn(usize) -> f32) -> f32 {
        let [a, b, c] = self.tris[t];
        w[0] * of(a as usize) + w[1] * of(b as usize) + w[2] * of(c as usize)
    }

    /// The ground's height at a spot: the mesh's own surface, as it is drawn.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let (t, w) = self.locate(x, z);
        if t == usize::MAX {
            return self.water.base_at(x, z);
        }
        self.interpolate(t, w, |v| self.verts[v].y)
    }

    /// How far the nearest river's floods stand over the ground at a spot at a stage of `stage`
    /// (`isostate_core::waters::stage`), drawn height, less `FLOOD_EDGE`: its depth that many
    /// times over its level (`depth`), less how far the ground stands over that level, as the mesh
    /// has them; under nought where the spot is not under them. Ground lower than the river's
    /// level is counted at it: it is under the floods while they are over the level, and not while
    /// the river is low. terrain.wesl `river_flood` paints the same.
    pub fn flood_over(&self, x: f32, z: f32, stage: f32) -> f32 {
        let (t, w) = self.locate(x, z);
        if t == usize::MAX {
            return f32::MIN;
        }
        let (level, depth, ground) = (self.interpolate(t, w, |v| self.level[v]), self.interpolate(t, w, |v| self.depth[v]), self.interpolate(t, w, |v| self.verts[v].y));
        depth * stage - (ground - level).max(0.0) - super::steeper(FLOOD_EDGE)
    }

    /// The water drawn over a spot, if any: its level as drawn (drawn height), and whether it is
    /// the sea's. Read from the mesh's own triangles, as they are drawn: a spot is in the water
    /// where its triangle is.
    pub fn water(&self, x: f32, z: f32) -> Option<(f32, Lies)> {
        let (t, w) = self.locate(x, z);
        if t == usize::MAX {
            return None;
        }
        match self.lies[t] {
            Lies::Land => None,
            Lies::Sea => Some((0.0, Lies::Sea)),
            Lies::Water if self.water.sea_at(x, z) < 0.0 => Some((0.0, Lies::Sea)),
            Lies::Water => Some((self.interpolate(t, w, |v| self.level[v]) + LIFT, Lies::Water)),
        }
    }

    /// A lake's water over a spot, if one is drawn there: its surface (drawn height).
    pub fn lake_top(&self, x: f32, z: f32) -> Option<f32> {
        match self.water(x, z) {
            Some((level, Lies::Water)) if self.water.in_lake(x, z) => Some(level),
            _ => None,
        }
    }

    /// The ground's heights at the regular grid's vertices, for whatever reads the grid.
    pub fn grid_heights(&self) -> Vec<f32> {
        self.verts[..self.gw * self.gh].iter().map(|v| v.y).collect()
    }

    /// Each vertex's normal: the triangles about it, each by its area.
    pub fn normals(&self) -> Vec<Vec3> {
        let mut n = vec![Vec3::ZERO; self.verts.len()];
        for t in &self.tris {
            let [a, b, c] = t.map(|v| self.verts[v as usize]);
            let mut f = (c - a).cross(b - a);
            if f.y < 0.0 {
                f = -f;
            }
            for v in t {
                n[*v as usize] += f;
            }
        }
        n.into_iter().map(|v| v.try_normalize().unwrap_or(Vec3::Y)).collect()
    }

    /// The squares of a chunk, from `(i0, j0)` to `(i1, j1)` of the grid, not including the far ends:
    /// the triangles' vertices, each once, and the triangles over them.
    pub fn chunk(&self, i0: usize, j0: usize, i1: usize, j1: usize) -> (Vec<u32>, Vec<u32>) {
        let sw = self.gw - 1;
        let mut map: HashMap<u32, u32> = HashMap::new();
        let (mut used, mut idx) = (Vec::new(), Vec::new());
        for j in j0..j1 {
            for i in i0..i1 {
                let s = j * sw + i;
                for t in self.start[s] as usize..self.start[s + 1] as usize {
                    for v in self.tris[t] {
                        let local = *map.entry(v).or_insert_with(|| {
                            used.push(v);
                            (used.len() - 1) as u32
                        });
                        idx.push(local);
                    }
                }
            }
        }
        (used, idx)
    }

    /// The ground as laid on the regular grid's vertices and read between them as the sea's
    /// shader reads its heights (bilinear): the ground the sea's colour is read from.
    fn grid_height(&self, x: f32, z: f32) -> f32 {
        let res = VRES as f32;
        let (fx, fz) = ((x * res).clamp(0.0, (self.gw - 1) as f32 - 0.001), (z * res).clamp(0.0, (self.gh - 1) as f32 - 0.001));
        let (i, j) = (fx as usize, fz as usize);
        let (tx, tz) = (fx - i as f32, fz - j as f32);
        let k = j * self.gw + i;
        let v = |k: usize| self.verts[k].y;
        lerp(lerp(v(k), v(k + 1), tx), lerp(v(k + self.gw), v(k + self.gw + 1), tx), tz)
    }

    /// The depth the water's colour is read from at a spot of it (sea.wesl, `own_depth`): in a
    /// lake its own depth over the ground drawn, `COLOUR_DEPTH` times, as a lake's was, from nought
    /// at its edge (where the ground stands `EDGE` over its level); in a river `RIVER_TONE` (or its
    /// own depth so read, where that is deeper), the two going over into each other across a join
    /// as the span does; and toward the sea's shore, over a funnel's reach, the depth the sea's
    /// shader reads there, so that a river comes into the sea in the sea's colour and the two have
    /// no seam. Over that reach a river reads no deeper for its width: it widens there into its
    /// funnel, over the sea's shallows, and read the darker the nearer it came to them.
    fn colour_depth(&self, p: Vec3, level: f32, sea: f32, span: f32) -> f32 {
        let inland = smoothstep(0.0, FLARE_REACH, sea.max(0.0));
        // (a lake reads as deep as a river does once `LAKE_RIM` in from its shore, however shallow
        // its bed: read by its own depth alone, a shallow lake was the pale shallows and froth from
        // shore to shore, a swimming pool, Stella's note of 12 December 2026)
        let rim = smoothstep(0.0, LAKE_RIM, -self.water.lake(p.x, p.z).0);
        let lake = own_depth(level, p.y).max(RIVER_TONE * rim);
        let river = lake.max(RIVER_TONE + RIVER_TONE_WIDE * span.min(0.15) * inland);
        let own = lerp(river, lake, smoothstep(0.15, LAKE_SPAN, span));
        let sea_reads = (-self.grid_height(p.x, p.z)).max(0.0);
        lerp(sea_reads, own, inland)
    }

    /// The water the one ground draws, the rivers, the lakes and their joins as one mesh in the
    /// sea's own material (terrain.rs `spawn_sea`), every triangle of it at its level and cut where
    /// the sea's shore runs, the sea's side left to the sea. Each vertex carries (`uv`) the depth
    /// its colour reads (`colour_depth`) and the water's span there (`span`), from which the
    /// shader tells a river from still water and how near it is to fading into its thread.
    pub fn water_mesh(&self) -> WaterMesh {
        let mut m = WaterMesh::default();
        let sea: Vec<f32> = self.verts.par_iter().map(|v| self.water.sea_at(v.x, v.z)).collect();
        // a corner of the water: where it is, its level, the sea's shore's distance there, and
        // what it carries (the depth its colour reads, its span)
        type Corner = (Vec3, f32, f32, Vec2);
        for (t, tri) in self.tris.iter().enumerate() {
            if self.lies[t] != Lies::Water {
                continue;
            }
            let c: [Corner; 3] = tri.map(|v| {
                let v = v as usize;
                (self.verts[v], self.level[v], sea[v], Vec2::new(self.colour_depth(self.verts[v], self.level[v], sea[v], self.span[v]), by_sea(self.span[v], sea[v])))
            });
            let long = (0..3).map(|e| Vec2::new(c[e].0.x - c[(e + 1) % 3].0.x, c[e].0.z - c[(e + 1) % 3].0.z).length()).fold(0.0, f32::max);
            // near the sea's shore the triangle is cut into pieces about 30 m across first, so
            // that the shore, which bends between the corners, is followed (`n` to a side)
            let n = if c.iter().any(|k| k.2 < long + 0.01) { ((long / 0.015).ceil() as usize).clamp(1, 8) } else { 1 };
            let at = |i: usize, j: usize| -> Corner {
                if n == 1 {
                    return c[if i == 1 { 1 } else if j == 1 { 2 } else { 0 }];
                }
                let (u, v) = (i as f32 / n as f32, j as f32 / n as f32);
                let w0 = 1.0 - u - v;
                let p = c[0].0 * w0 + c[1].0 * u + c[2].0 * v;
                let level = c[0].1 * w0 + c[1].1 * u + c[2].1 * v;
                let s = self.water.sea_at(p.x, p.z);
                let span = c[0].3.y * w0 + c[1].3.y * u + c[2].3.y * v;
                (p, level, s, Vec2::new(self.colour_depth(p, level, s, span), by_sea(span, s)))
            };
            for j in 0..n {
                for i in 0..n - j {
                    let mut pieces = vec![[at(i, j), at(i + 1, j), at(i, j + 1)]];
                    if i + j + 1 < n {
                        pieces.push([at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]);
                    }
                    for piece in pieces {
                        // the part of it on the land's side of the sea's shore, in turn round it
                        let mut keep: Vec<(Vec3, f32, Vec2)> = Vec::with_capacity(5);
                        for e in 0..3 {
                            let (a, d) = (piece[e], piece[(e + 1) % 3]);
                            if a.2 >= 0.0 {
                                keep.push((a.0, a.1, a.3));
                            }
                            if (a.2 < 0.0) != (d.2 < 0.0) {
                                let f = a.2 / (a.2 - d.2);
                                keep.push((a.0.lerp(d.0, f), lerp(a.1, d.1, f), a.3.lerp(d.3, f)));
                            }
                        }
                        if keep.len() < 3 {
                            continue;
                        }
                        let first = m.pos.len() as u32;
                        for &(p, level, uv) in &keep {
                            m.pos.push([p.x, level + LIFT, p.z]);
                            m.uv.push(uv.to_array());
                        }
                        for k in 1..keep.len() as u32 - 1 {
                            // (wound as the ground's triangles are, which face up)
                            m.idx.extend_from_slice(&[first, first + k, first + k + 1]);
                        }
                    }
                }
            }
        }
        m
    }

    /// The river nearest a spot as the far view draws it (terrain.rs `river_far`): how far the
    /// spot is from its middle and its half width, in cells. A river carried into a lake's water
    /// is the lake's there, which is drawn as water however far off.
    pub fn far_river(&self, x: f32, z: f32) -> (f32, f32) {
        if self.water.in_lake(x, z) {
            return (FAR, 0.0);
        }
        let (d, _, half, _) = self.water.river(Vec2::new(x, z));
        (d + half, half)
    }
}

/// The one ground's water as a mesh: each vertex where it is, the depth its colour reads and its
/// span (`OneGround::water_mesh`), and its triangles.
#[derive(Default)]
pub struct WaterMesh {
    pub pos: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    pub idx: Vec<u32>,
}

/// The water's own depth over the ground drawn, as its colour reads it (`colour_depth`):
/// `COLOUR_DEPTH` times how far the ground lies under the water, which stands `EDGE` under the
/// ground at its edge. Where the ground is within a few metres of the tide the depth is read in
/// metres and drawn as a depth inland is (`ground::rise`), not taken from the drawn heights: those
/// are stretched some twenty times in the first metres either side of the tide
/// (`ground::units`), so water standing by the sea's level over a bed under it (a river's last
/// reach, a lake that was a pocket of the sea) read twenty times its depth twenty times over: the
/// open sea's darkest blue, in a step against the pale shallows it runs into.
fn own_depth(level: f32, ground: f32) -> f32 {
    use super::ground::{metres, rise, units};
    // (above this the stretch has run out, and the drawn heights' difference is the depth's rise)
    // (drawn taller, `relief`, the water is as much deeper as drawn, and its colour reads the depth
    // it has at relief 1)
    if ground >= units(8.0) {
        return (level + EDGE - ground).max(0.0) * COLOUR_DEPTH / super::relief();
    }
    rise(metres(level + EDGE) - metres(ground)).max(0.0) * COLOUR_DEPTH / super::relief()
}

/// How deep the ground lies under the one ground's water, as the ground's shader is given it for
/// the bed it paints (terrain.wesl `beds_and_banks`, which reads it `COLOUR_DEPTH` times deeper as
/// the water's colour does): the same depth the water's colour reads (`own_depth`), so that the
/// bed under a river's last reach is not painted as the deep sea's under water that reads shallow.
pub fn bed_depth(level: f32, ground: f32) -> f32 {
    own_depth(level, ground) / COLOUR_DEPTH
}

/// The span the water's shader is given (`water_mesh`), from the span at a spot and the sea's
/// shore's distance there: going over to `LAKE_SPAN` over a funnel's reach as a river comes into
/// the sea, so that by the shore its water froths and rolls as the sea's does beside it.
fn by_sea(span: f32, sea: f32) -> f32 {
    lerp(LAKE_SPAN, span, smoothstep(0.0, FLARE_REACH, sea.max(0.0)))
}

/// What a spot is under, from its field.
fn lies_of(s: &Sample) -> Lies {
    if s.w >= 0.0 {
        Lies::Land
    } else if s.sea < 0.0 && s.kind == Kind::Sea {
        Lies::Sea
    } else {
        Lies::Water
    }
}

/// Square (i, j) of the grid, cut along the water's edge, the bank's top and the valley's foot
/// (`CUTS`), and cut into triangles.
fn cut_square(water: &Water, i: usize, j: usize, gw: usize) -> Piece {
    let n = SUB;
    let fine = (VRES * SUB) as f32;
    let row = (gw - 1) * SUB + 1;
    // the raster's spots, and the field at each
    let (gx0, gy0) = (i * SUB, j * SUB);
    let mut val = vec![0.0f32; (n + 1) * (n + 1)];
    for b in 0..=n {
        for a in 0..=n {
            val[b * (n + 1) + a] = water.at((gx0 + a) as f32 / fine, (gy0 + b) as f32 / fine).w;
        }
    }
    // (the square is cut in its own raster's measure, 0 to `n` along each side, so that a point on
    // its edge is exactly on it; the map's measure is only for the vertices at the end)
    let spot = |a: usize, b: usize| Vec2::new(a as f32, b as f32);
    let nf = n as f32;
    // the boundary's points: the corners, and every point where a cut line crosses the square's edge
    let mut pts: Vec<(Key, Vec2)> = Vec::new();
    let mut at_key: HashMap<Key, usize> = HashMap::new();
    let corner = |a: usize, b: usize| Key::Grid(((j + b) * gw + i + a) as u32);
    for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
        at_key.insert(corner(a, b), pts.len());
        pts.push((corner(a, b), spot(a * n, b * n)));
    }
    let mut chains: Vec<Vec<usize>> = Vec::new();
    let mut loops = 0;
    for (ci, &level) in CUTS.iter().enumerate() {
        let v = |a: usize, b: usize| {
            let x = val[b * (n + 1) + a] - level;
            if x == 0.0 { 1e-7 } else { x }
        };
        // where the line crosses the raster's edge from (a, b) along `dir` (0 east, 1 south)
        let mut cross = |a: usize, b: usize, dir: u8, pts: &mut Vec<(Key, Vec2)>| -> usize {
            let id = (((gy0 + b) * row + gx0 + a) as u64) * 2 + dir as u64;
            let key = Key::Cross(id, ci as u8);
            if let Some(&k) = at_key.get(&key) {
                return k;
            }
            let (a2, b2) = if dir == 0 { (a + 1, b) } else { (a, b + 1) };
            let (va, vb) = (v(a, b), v(a2, b2));
            let f = va / (va - vb);
            let p = spot(a, b).lerp(spot(a2, b2), f);
            at_key.insert(key, pts.len());
            pts.push((key, p));
            pts.len() - 1
        };
        // marching squares: each little square's pieces of the line, as pairs of crossings
        let mut segs: Vec<(usize, usize)> = Vec::new();
        for b in 0..n {
            for a in 0..n {
                let (s0, s1, s2, s3) = (v(a, b) < 0.0, v(a + 1, b) < 0.0, v(a + 1, b + 1) < 0.0, v(a, b + 1) < 0.0);
                let case = s0 as u8 | (s1 as u8) << 1 | (s2 as u8) << 2 | (s3 as u8) << 3;
                if case == 0 || case == 15 {
                    continue;
                }
                // the four edges: north (a,b)-(a+1,b), east (a+1,b)-(a+1,b+1), south (a,b+1)-(a+1,b+1), west (a,b)-(a,b+1)
                let mut e = |k: u8, pts: &mut Vec<(Key, Vec2)>| match k {
                    0 => cross(a, b, 0, pts),
                    1 => cross(a + 1, b, 1, pts),
                    2 => cross(a, b + 1, 0, pts),
                    _ => cross(a, b, 1, pts),
                };
                let centre = v(a, b) + v(a + 1, b) + v(a + 1, b + 1) + v(a, b + 1) < 0.0;
                let pairs: &[(u8, u8)] = match case {
                    1 | 14 => &[(3, 0)],
                    2 | 13 => &[(0, 1)],
                    3 | 12 => &[(3, 1)],
                    4 | 11 => &[(1, 2)],
                    6 | 9 => &[(0, 2)],
                    7 | 8 => &[(3, 2)],
                    5 => if centre { &[(3, 2), (0, 1)] } else { &[(3, 0), (1, 2)] },
                    _ => if centre { &[(3, 0), (1, 2)] } else { &[(3, 2), (0, 1)] },
                };
                for &(p, q) in pairs {
                    let (x, y) = (e(p, &mut pts), e(q, &mut pts));
                    segs.push((x, y));
                }
            }
        }
        // the pieces joined into lines: each from the square's edge to its edge; a line closed
        // inside the square (an islet, a pool) is left out
        let mut by: HashMap<usize, Vec<usize>> = HashMap::new();
        for (s, &(x, y)) in segs.iter().enumerate() {
            by.entry(x).or_default().push(s);
            by.entry(y).or_default().push(s);
        }
        let mut used = vec![false; segs.len()];
        let on_edge = |p: Vec2| p.x == 0.0 || p.y == 0.0 || p.x == nf || p.y == nf;
        let mut starts: Vec<usize> = by.keys().copied().filter(|&k| by[&k].len() == 1 && on_edge(pts[k].1)).collect();
        starts.sort_unstable();
        for s0 in starts {
            if by[&s0].iter().all(|&s| used[s]) {
                continue;
            }
            let mut chain = vec![s0];
            let mut here = s0;
            while let Some(&s) = by[&here].iter().find(|&&s| !used[s]) {
                used[s] = true;
                here = if segs[s].0 == here { segs[s].1 } else { segs[s].0 };
                chain.push(here);
            }
            chains.push(thin(&chain, &pts));
        }
        loops += (0..segs.len()).any(|s| !used[s]) as usize;
    }
    // which squares beside it a line runs into
    let mut touches = [false; 4];
    for c in &chains {
        for &k in [c[0], c[c.len() - 1]].iter() {
            let p = pts[k].1;
            touches[0] |= p.y == 0.0;
            touches[1] |= p.x == nf;
            touches[2] |= p.y == nf;
            touches[3] |= p.x == 0.0;
        }
    }
    // the faces: the square's edge, all its points in turn round it, split by each line
    let perimeter = |p: Vec2| {
        if p.y == 0.0 {
            p.x
        } else if p.x == nf {
            nf + p.y
        } else if p.y == nf {
            3.0 * nf - p.x
        } else {
            4.0 * nf - p.y
        }
    };
    let mut ring: Vec<usize> = (0..4).chain(chains.iter().flat_map(|c| [c[0], c[c.len() - 1]])).collect();
    ring.sort_by(|&a, &b| perimeter(pts[a].1).total_cmp(&perimeter(pts[b].1)));
    ring.dedup();
    let mut faces: Vec<Vec<usize>> = vec![ring];
    for c in &chains {
        let (a, b) = (c[0], c[c.len() - 1]);
        if a == b {
            continue;
        }
        // a spot on the line, inside the face it parts
        let probe = if c.len() >= 3 { pts[c[c.len() / 2]].1 } else { 0.5 * (pts[a].1 + pts[b].1) };
        let holds = |f: &Vec<usize>| f.contains(&a) && f.contains(&b);
        let Some(f) = faces.iter().position(|f| holds(f) && inside(&pts, f, probe)).or_else(|| {
            // (a line that runs so near the face's edge that the spot on it reads as outside: the
            // one face with both its ends, if there is one)
            let with: Vec<usize> = (0..faces.len()).filter(|&f| holds(&faces[f])).collect();
            (with.len() == 1).then(|| with[0])
        }) else {
            continue;
        };
        let face = faces.swap_remove(f);
        let (ia, ib) = (face.iter().position(|&x| x == a).unwrap(), face.iter().position(|&x| x == b).unwrap());
        let m = face.len();
        // from a round to b, then back along the line; and from b round to a, then along it
        let mut one: Vec<usize> = Vec::new();
        let mut k = ia;
        while k != ib {
            one.push(face[k]);
            k = (k + 1) % m;
        }
        one.extend(c.iter().rev().copied());
        one.pop();
        let mut two: Vec<usize> = Vec::new();
        let mut k = ib;
        while k != ia {
            two.push(face[k]);
            k = (k + 1) % m;
        }
        two.extend(c.iter().copied());
        two.pop();
        faces.push(one);
        faces.push(two);
    }
    // each face into triangles, by its ears; each is land, water or the sea's, by the field in it
    let (mut tris, mut lies, mut fans) = (Vec::new(), Vec::new(), 0);
    for f in faces {
        if f.len() < 3 {
            continue;
        }
        let (ts, fan) = ears(&pts, &f);
        fans += fan as usize;
        if ts.is_empty() {
            continue;
        }
        // what the field says in the middle of each of its triangles, the largest share by area
        // (one look at one triangle can fall on the wrong side of a thinned edge, in a sliver)
        let mut votes = [0.0f32; 3];
        for t in &ts {
            let [a, b, c] = t.map(|v| pts[v as usize].1);
            let mid = (a + b + c) / 3.0;
            let area = 0.5 * (b - a).perp_dot(c - a).abs() + 1e-9;
            votes[lies_of(&water.at((gx0 as f32 + mid.x) / fine, (gy0 as f32 + mid.y) / fine)) as usize] += area;
        }
        let most = (0..3).max_by(|&a, &b| votes[a].total_cmp(&votes[b])).unwrap();
        let mut what = [Lies::Land, Lies::Water, Lies::Sea][most];
        // a face of water is the sea's only if all of it is: one that runs from the sea up a
        // river is the river's, and the sea's shore is cut out of it where it is drawn
        if what == Lies::Sea && f.iter().any(|&v| water.sea_at((gx0 as f32 + pts[v as usize].1.x) / fine, (gy0 as f32 + pts[v as usize].1.y) / fine) >= 0.0) {
            what = Lies::Water;
        }
        for t in ts {
            tris.push(t);
            lies.push(what);
        }
    }
    let pts = pts.into_iter().map(|(key, p)| (key, Vec2::new((gx0 as f32 + p.x) / fine, (gy0 as f32 + p.y) / fine))).collect();
    Piece { pts, tris, lies, loops, fans, touches }
}

/// Whether a spot lies inside a face (a polygon of points of `pts`).
fn inside(pts: &[(Key, Vec2)], f: &[usize], p: Vec2) -> bool {
    let mut odd = false;
    for k in 0..f.len() {
        let (a, b) = (pts[f[k]].1, pts[f[(k + 1) % f.len()]].1);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
            odd = !odd;
        }
    }
    odd
}

/// A line thinned: its points kept only where leaving them out would move it more than `TOL`.
fn thin(chain: &[usize], pts: &[(Key, Vec2)]) -> Vec<usize> {
    if chain.len() <= 2 {
        return chain.to_vec();
    }
    let mut keep = vec![false; chain.len()];
    keep[0] = true;
    keep[chain.len() - 1] = true;
    let mut stack = vec![(0, chain.len() - 1)];
    while let Some((s, e)) = stack.pop() {
        let (a, b) = (pts[chain[s]].1, pts[chain[e]].1);
        let ab = b - a;
        let mut far = (0.0f32, s);
        for k in s + 1..e {
            let p = pts[chain[k]].1;
            let t = ((p - a).dot(ab) / ab.length_squared().max(1e-14)).clamp(0.0, 1.0);
            let d = p.distance(a + ab * t);
            if d > far.0 {
                far = (d, k);
            }
        }
        if far.0 > TOL * (VRES * SUB) as f32 {
            keep[far.1] = true;
            stack.push((s, far.1));
            stack.push((far.1, e));
        }
    }
    chain.iter().zip(keep).filter(|(_, k)| *k).map(|(&c, _)| c).collect()
}

/// A face (a simple polygon) cut into triangles by its ears; and whether it had to be fanned from a
/// corner because no ear could be found (a face so thin its points lie nearly in a line).
fn ears(pts: &[(Key, Vec2)], f: &[usize]) -> (Vec<[u32; 3]>, bool) {
    let p = |k: usize| pts[k].1;
    let area: f32 = (0..f.len()).map(|k| p(f[k]).perp_dot(p(f[(k + 1) % f.len()]))).sum();
    let mut ring: Vec<usize> = if area < 0.0 { f.iter().rev().copied().collect() } else { f.to_vec() };
    let mut out = Vec::new();
    let mut guard = 0;
    while ring.len() > 3 {
        let m = ring.len();
        let mut found = None;
        for k in 0..m {
            let (a, b, c) = (p(ring[(k + m - 1) % m]), p(ring[k]), p(ring[(k + 1) % m]));
            if (b - a).perp_dot(c - b) <= 1e-14 {
                continue;
            }
            let blocked = ring.iter().enumerate().any(|(q, &v)| {
                if q == k || q == (k + m - 1) % m || q == (k + 1) % m {
                    return false;
                }
                // (a point strictly inside the ear, or on the cut it would make across the face)
                let x = p(v);
                if x == a || x == b || x == c {
                    return false;
                }
                let (u, w, y) = ((b - a).perp_dot(x - a), (c - b).perp_dot(x - b), (a - c).perp_dot(x - c));
                u > 0.0 && w > 0.0 && y >= 0.0
            });
            if !blocked {
                found = Some(k);
                break;
            }
        }
        let Some(k) = found else { break };
        out.push([ring[(k + m - 1) % m] as u32, ring[k] as u32, ring[(k + 1) % m] as u32]);
        ring.remove(k);
        guard += 1;
        if guard > 10_000 {
            break;
        }
    }
    let fanned = ring.len() > 3;
    if ring.len() == 3 {
        out.push([ring[0] as u32, ring[1] as u32, ring[2] as u32]);
    } else if fanned {
        for k in 1..ring.len() - 1 {
            out.push([ring[0] as u32, ring[k] as u32, ring[k + 1] as u32]);
        }
    }
    // (the ground's triangles wind as the regular mesh's do: the way that faces up in its frame; a
    // triangle a fan turned over is turned back, so that it is never a hole)
    let out = out
        .into_iter()
        .map(|[a, b, c]| if (p(b as usize) - p(a as usize)).perp_dot(p(c as usize) - p(a as usize)) >= 0.0 { [a, c, b] } else { [a, b, c] })
        .collect();
    (out, fanned)
}
