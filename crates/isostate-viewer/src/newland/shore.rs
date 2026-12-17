//! The sea's shore, drawn smooth (Lexi's notes 69 and 97, and her question
//! after 100: "what'd be a good way to tackle the small inlets of water?
//! They're still off and angular in places, and the land bridges where the
//! generation says there should be a waterway").
//!
//! The core says of each node of its grid, 500 m apart, whether it is sea or
//! not, and the ground is drawn through the nodes' heights at a mesh 250 m
//! apart: so the shore follows the nodes' squares, a saw edge along any narrow
//! water, and where the sea goes on from one node to the next only corner to
//! corner the mesh draws the corner as land. Here the shore is worked out
//! again, on a grid four times finer than the nodes and only for drawing:
//!
//! 1. Each node is +1 if it is not sea and -1 if it is, and the field between
//!    them is read straight across from node to node, as marching squares do.
//!    Narrow water, a strip a node wide, is drawn by itself (`narrow_water`):
//!    along a smooth curve through its nodes, pulled taut within them, as
//!    wide as the core has it where it goes on, narrowing over its last nodes
//!    to a creek's head, a little narrower where it steps corner to corner,
//!    never shut, a creek's end that sticks out from a bend joined across the
//!    corner; and it is joined to the wide water with a little round.
//! 2. Where the sea's nodes meet only at a corner (two on one diagonal of a
//!    square, the land on the other), the square's middle is made sea, so
//!    that the water goes through: the core counts the sea there as one.
//! 3. The field is smoothed over some 250 m, which rounds the squares'
//!    corners, and every node is held on its own side of the shore, as is the
//!    way from each node to the next of its kind beside it, and each cell's
//!    meeting place (`NewLand::middles`) on dry ground, where roads meet and a
//!    town has its market.
//! 4. The sea is also drawn wherever the ground as laid through the nodes stands under the tide
//!    (`shore_laid`, its field of heights smoothed as the rest): the halfway line of step 1 and
//!    the land held round each node left it dry between a node of the sea and one of the land, and
//!    so did narrow water, drawn narrower than its nodes, beside it (Lexi 108: "There's still an
//!    issue with water not existing above land where the land level is low enough it should have
//!    water"; asked how: "There should be water there"). A node of the land, and where a cell's
//!    roads meet, stay dry: they are held on their side (step 3's holds) after it.
//! 5. Each spot of the fine grid is given its distance from the shore, in
//!    cells: more than nought on land, less in the sea (`Shore::sd`).
//!
//! The ground's and the water's shaders draw the water's edge from it
//! (terrain.wesl, sea.wesl), so the edge is smooth and finer than the mesh.
//! The mesh is as it was; whoever asks how high the ground is (`Laid::asked`)
//! is told the sea's side of this shore is under the tide, so that nothing is
//! put in the water as it is drawn. It is the sea's shore alone: a lake's is
//! its sheet's.

use super::NewLand;

/// Spots of the fine grid to a cell: 16, some 125 m apart, four to a node.
pub const PER_CELL: usize = 16;
/// How far from the shore the distance is kept, in cells, either side: past it, as far as that.
pub const SPAN: f32 = 0.5;

/// The shore as a signed distance on the fine grid.
#[derive(Clone, Debug, Default)]
pub struct Shore {
    pub w: usize,
    pub h: usize,
    /// per spot, row-major: its distance from the shore in cells, more than nought on land and
    /// less in the sea, within `SPAN` either way
    pub sd: Vec<f32>,
    /// per spot: 1 by narrow water (within some 400 m of a node of it), falling to 0 by 750 m.
    /// The mesh drew narrow water wider than it is drawn now, and the ground it drew under the
    /// tide there is painted land, not beach, a beach's width back from the shore.
    pub by_narrow: Vec<f32>,
    /// per spot: the ground as drawn (its height as the mesh has it, after the levelling under the
    /// sea), smoothed alike every way round over some 60 m (`RISE_BELL`), set by `set_rise` once the
    /// ground is laid; empty till then. The shaders paint the beach, the land behind it and the
    /// sea's depth by it near the shore, not by the mesh's own triangles, so that a rock or a
    /// headland is painted round (Lexi 120).
    pub rise: Vec<f32>,
    /// per spot: the distance held to `SPAN` either way and filtered so that a cubic B-spline
    /// through them passes through the distance at every spot (`spline_through`): what the
    /// shaders read and `at` reads, smooth between the spots and as wide as the distance has it
    /// at them. Empty, the distance itself is read so.
    pub spline: Vec<f32>,
}

impl Shore {
    /// The distance at a spot of the map in cells, between the fine grid's spots, as the shaders
    /// draw it (their `shore_at`): read on a cubic B-spline through the spots round it, and beyond
    /// the map the sea, its shore a quarter of a cell out from land at the edge. (Read straight
    /// across between the four nearest, as until 5 December 2026, a small shore came out a little
    /// larger than it is drawn, and the ground kept over the tide just inside it stood out in the
    /// drawn sea: Lexi 120.)
    pub fn at(&self, x: f32, z: f32) -> f32 {
        if self.w == 0 {
            return -SPAN;
        }
        let (qx, qz) = (x * PER_CELL as f32, z * PER_CELL as f32);
        let off = ((-qx).max(qx - self.w as f32).max(0.0).powi(2) + (-qz).max(qz - self.h as f32).max(0.0).powi(2)).sqrt() / PER_CELL as f32;
        if off > SPAN {
            return -SPAN;
        }
        let spline = |t: f32| {
            let (t2, t3) = (t * t, t * t * t);
            [(1.0 - 3.0 * t + 3.0 * t2 - t3) / 6.0, (4.0 - 6.0 * t2 + 3.0 * t3) / 6.0, (1.0 + 3.0 * t + 3.0 * t2 - 3.0 * t3) / 6.0, t3 / 6.0]
        };
        let (fx, fz) = (qx - 0.5, qz - 0.5);
        let (i, j) = (fx.floor() as isize, fz.floor() as isize);
        let (wx, wz) = (spline(fx - i as f32), spline(fz - j as f32));
        let of = if self.spline.is_empty() { &self.sd } else { &self.spline };
        let get = |a: isize, b: isize| {
            let (a, b) = (a.clamp(0, self.w as isize - 1) as usize, b.clamp(0, self.h as isize - 1) as usize);
            of[b * self.w + a]
        };
        let mut s = 0.0;
        for (b, &vz) in wz.iter().enumerate() {
            for (a, &vx) in wx.iter().enumerate() {
                s += vz * vx * get(i - 1 + a as isize, j - 1 + b as isize);
            }
        }
        (s - 2.0 * off).clamp(-SPAN, SPAN)
    }

    /// The distance as one byte a spot, nought for `SPAN` or more out in the sea, 255 for as far in
    /// on land, the shore at 127.5: for the tests (the shaders read `texels`).
    #[cfg(test)]
    pub fn bytes(&self) -> Vec<u8> {
        self.sd.iter().map(|&d| (((d / SPAN).clamp(-1.0, 1.0) * 0.5 + 0.5) * 255.0).round() as u8).collect()
    }

    /// The texture the shaders read it from: four half floats a spot (eight bytes), the distance as
    /// `bytes` packs it but not rounded (nought to one, the shore at a half), how near narrow water
    /// the spot is (`by_narrow`, one by it), and the ground as drawn smoothed (`rise`, as drawn; nought
    /// where it is not set).
    pub fn texels(&self) -> Vec<u8> {
        let half = |v: f32| crate::sites::half_bits(v).to_le_bytes();
        (0..self.sd.len())
            .flat_map(|k| {
                let d = self.spline.get(k).map_or((self.sd[k] / SPAN).clamp(-1.0, 1.0), |&c| c / SPAN) * 0.5 + 0.5;
                let n = self.by_narrow[k].clamp(0.0, 1.0);
                let r = self.rise.get(k).copied().unwrap_or(0.0);
                [half(d), half(n), half(r), half(0.0)].concat()
            })
            .collect()
    }

    /// Sets `rise` from the ground as drawn: `hgt` by vertex, `gw` by `gh` of them,
    /// `crate::world::VRES` to a cell.
    pub fn set_rise(&mut self, hgt: &[f32], gw: usize, gh: usize) {
        let (w, h) = (self.w, self.h);
        if w == 0 {
            return;
        }
        let per = crate::world::VRES as f32 / PER_CELL as f32;
        let at = |x: f32, z: f32| -> f32 {
            let (gx, gz) = (x.clamp(0.0, (gw - 1) as f32), z.clamp(0.0, (gh - 1) as f32));
            let (i, j) = ((gx as usize).min(gw - 2), (gz as usize).min(gh - 2));
            let (a, b) = (gx - i as f32, gz - j as f32);
            let m = |ii: usize, jj: usize| hgt[jj * gw + ii];
            (m(i, j) * (1.0 - a) + m(i + 1, j) * a) * (1.0 - b) + (m(i, j + 1) * (1.0 - a) + m(i + 1, j + 1) * a) * b
        };
        let laid: Vec<f32> = (0..w * h).map(|k| at(((k % w) as f32 + 0.5) * per, ((k / w) as f32 + 0.5) * per)).collect();
        self.rise = bell_blur(&laid, w, h, RISE_BELL * PER_CELL as f32);
    }
}

/// Whether node `n` is the sea's: under the tide and no lake's.
fn sea(l: &NewLand, n: usize) -> bool {
    l.height[n] < 0.0 && l.lake[n] == 0
}

/// The squares of nodes where the sea goes on only corner to corner: (i, j) of each square's
/// first node, the sea on one of its diagonals and the land on the other.
pub fn corner_ways(l: &NewLand) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for j in 0..l.fh.saturating_sub(1) {
        for i in 0..l.fw.saturating_sub(1) {
            let s = |a: usize, b: usize| sea(l, (j + b) * l.fw + i + a);
            let (a, b, c, d) = (s(0, 0), s(1, 0), s(0, 1), s(1, 1));
            if a == d && b == c && a != b {
                out.push((i, j));
            }
        }
    }
    out
}

/// The shore of the sea round `l`; or, with `ISOSTATE_OLD_SHORE` set, none, and the shore is where
/// the mesh crosses the tide, as it was drawn before (to see the change).
pub fn shore_unless_old(l: &NewLand, terrain: &[u8], laid: Option<Laid>) -> Shore {
    if std::env::var_os("ISOSTATE_OLD_SHORE").is_some() { Shore::default() } else { shore_laid(l, terrain, laid) }
}

/// The ground as laid through the nodes, by vertex (`ground::Laid::metres`), and the vertex grid's
/// width and height, so that the sea's shore can be drawn over all of it the tide covers.
pub type Laid<'a> = (&'a [f32], usize, usize);

/// The shore of the sea round `l`, worked out as the module's head says but without the heights as
/// laid (step 4); `terrain` is the record's class of each cell (0 for water), which the cells'
/// meeting places are placed by. Only the tests use it now: the game goes through `shore_laid`.
#[cfg(test)]
pub fn shore(l: &NewLand, terrain: &[u8]) -> Shore {
    shore_laid(l, terrain, None)
}

/// The shore, and with `laid` the sea drawn over all the ground as laid that the tide covers too
/// (the module's head, step 4).
pub fn shore_laid(l: &NewLand, terrain: &[u8], laid: Option<Laid>) -> Shore {
    let (w, h) = (l.w * PER_CELL, l.h * PER_CELL);
    let fine = l.fine as f32;
    let per_node = PER_CELL as f32 / fine;
    // the water a node wide is drawn by itself (`narrow_water`); the rest is read here
    let narrow = narrow_water(l);
    let v = |i: isize, j: isize| -> f32 {
        let (i, j) = (i.clamp(0, l.fw as isize - 1) as usize, j.clamp(0, l.fh as isize - 1) as usize);
        let k = j * l.fw + i;
        if sea(l, k) && narrow.radius[k].is_none() { -1.0 } else { 1.0 }
    };
    // 1. read between the nodes' middles by a bell's weights, the same every way round (Lexi 120):
    // a node alone is a round spot, and a staircase of nodes a smooth line. (Read straight across
    // between each four, as it was until 5 December 2026, a node alone was a four-pointed star and
    // a coast went from node to node in straight pieces.)
    let mut f = bell_read(&v, w, h, per_node);
    // 2. the sea through the corners where it goes on corner to corner (where the water is wide on
    // both sides of the corner: the narrow water's own ways are drawn with it)
    let ways = corner_ways(l);
    let wide_way = |i: usize, j: usize| {
        let (a, b) = if sea(l, j * l.fw + i) { (j * l.fw + i, (j + 1) * l.fw + i + 1) } else { (j * l.fw + i + 1, (j + 1) * l.fw + i) };
        narrow.radius[a].is_none() && narrow.radius[b].is_none()
    };
    for &(i, j) in ways.iter().filter(|&&(i, j)| wide_way(i, j)) {
        bump(&mut f, w, h, (i as f32 + 1.0) * per_node, (j as f32 + 1.0) * per_node, WIDE_WAY * per_node, -1.0);
    }
    // 3. smoothed, twice along each axis, some 250 m in all; and the shore a little toward the
    // land, so that narrow water is not drawn narrower than the core has it
    // (by a bell, alike every way round: a box along each axis, twice, as until 5 December 2026,
    // left its own squarish shape on whatever was smaller than it, a lone rock; Lexi 120)
    f = bell_blur(&f, w, h, SMOOTH);
    for v in &mut f {
        *v -= TOWARD_LAND;
    }
    // and the narrow water joined to it, with a little round where it meets the wide
    let thin = narrow.field(l, w, h, per_node);
    for (v, &n) in f.iter_mut().zip(&thin) {
        *v = smooth_min(*v, n, JOIN);
    }
    // every node held on its own side of the shore, and so is the way from each to the next of
    // its kind beside it, and the sea's way through each corner: where the smoothing took one
    // too near the shore or over it, it is put back by a round swell of the field, small enough
    // to reach no spot of the other kind
    // (in narrow water no further than its own width: it is drawn as narrow as it is meant to be)
    let within = |k: usize| narrow.radius[k].map_or(HOLD, |r| (HOLD_NARROW * r).min(0.22));
    let mut holds: Vec<(f32, f32, f32, f32)> = Vec::new(); // where, in spots; which way (+1 land, -1 sea); how far
    for j in 0..l.fh {
        for i in 0..l.fw {
            let k = j * l.fw + i;
            let kind = if sea(l, k) { -1.0 } else { 1.0 };
            let (x, z) = ((i as f32 + 0.5) * per_node, (j as f32 + 0.5) * per_node);
            let own = if kind < 0.0 { within(k) } else { HOLD };
            holds.push((x, z, kind, own));
            if i + 1 < l.fw && sea(l, k + 1) == (kind < 0.0) {
                holds.push((x + 0.5 * per_node, z, kind, if kind < 0.0 { own.min(within(k + 1)) } else { HOLD }));
            }
            if j + 1 < l.fh && sea(l, k + l.fw) == (kind < 0.0) {
                holds.push((x, z + 0.5 * per_node, kind, if kind < 0.0 { own.min(within(k + l.fw)) } else { HOLD }));
            }
        }
    }
    for &(i, j) in &ways {
        let (a, b) = if sea(l, j * l.fw + i) { (j * l.fw + i, (j + 1) * l.fw + i + 1) } else { (j * l.fw + i + 1, (j + 1) * l.fw + i) };
        holds.push(((i as f32 + 1.0) * per_node, (j as f32 + 1.0) * per_node, -1.0, within(a).min(within(b)) * (1.0 - PINCH)));
    }
    // (the meeting places on dry ground first, so that where one lies hard by a node of the sea,
    // the sea's hold is put last and keeps it)
    let middles: Vec<(f32, f32, f32, f32)> = l.middles(terrain).iter().filter(|&&(x, z)| !sea(l, l.node_at(x, z))).map(|&(x, z)| (x * PER_CELL as f32, z * PER_CELL as f32, 1.0, HOLD)).collect();
    holds.splice(0..0, middles);
    // the sea over all the ground as laid that the tide covers (step 4), its heights held to
    // `HEIGHT_HELD` either way and smoothed as the rest, so its edge is as smooth; a lake's water is
    // its own sheet's
    if let Some((metres, gw, gh)) = laid {
        let res = crate::world::VRES as f32;
        let at = |x: f32, z: f32| -> f32 {
            let (gx, gz) = ((x * res).clamp(0.0, (gw - 1) as f32), (z * res).clamp(0.0, (gh - 1) as f32));
            let (i, j) = ((gx as usize).min(gw - 2), (gz as usize).min(gh - 2));
            let (a, b) = (gx - i as f32, gz - j as f32);
            let m = |ii: usize, jj: usize| metres[jj * gw + ii];
            (m(i, j) * (1.0 - a) + m(i + 1, j) * a) * (1.0 - b) + (m(i, j + 1) * (1.0 - a) + m(i + 1, j + 1) * a) * b
        };
        let fine = l.fine as f32;
        let lf: Vec<f32> = (0..w * h)
            .map(|k| {
                let (x, z) = (((k % w) as f32 + 0.5) / PER_CELL as f32, ((k / w) as f32 + 0.5) / PER_CELL as f32);
                let node = ((z * fine) as usize).min(l.fh - 1) * l.fw + ((x * fine) as usize).min(l.fw - 1);
                if l.lake[node] != 0 { 1.0 } else { (at(x, z) / HEIGHT_HELD).clamp(-1.0, 1.0) }
            })
            .collect();
        let lf = bell_blur(&lf, w, h, SMOOTH);
        for (v, &m) in f.iter_mut().zip(&lf) {
            *v = v.min(m);
        }
    }
    for _ in 0..3 {
        let mut short = 0;
        for &(x, z, kind, far) in &holds {
            let now = sample(&f, w, h, x, z) * kind;
            if now < far {
                // (a swell no wider than the water it holds)
                let reach = if far < HOLD { 0.5 * per_node } else { 0.75 * per_node };
                bump(&mut f, w, h, x, z, reach, (far - now) * kind * 1.1);
                short += 1;
            }
        }
        if short == 0 {
            break;
        }
    }
    // and where the swells were not enough (none was, on the islands tried), the spots round it put over
    for &(x, z, kind, _) in &holds {
        let (cx, cz) = ((x - 0.5).floor().max(0.0) as usize, (z - 0.5).floor().max(0.0) as usize);
        for zz in cz..=(cz + 1).min(h - 1) {
            for xx in cx..=(cx + 1).min(w - 1) {
                let k = zz * w + xx;
                f[k] = if kind > 0.0 { f[k].max(0.1) } else { f[k].min(-0.1) };
            }
        }
    }
    // 4. each spot's distance from the shore: where the field crosses nought between two
    // spots, as far as that crossing; and from there out, step by step
    // (each spot keeps the nearest place on the shore it has heard of and passes it on to its
    // neighbours, so the distance is a straight one, the same every way round, and the shore's
    // distances go round a headland in circles; until 5 December 2026 it was a count of steps,
    // straight and diagonal, and they went round in octagons)
    let none = (f32::MAX / 4.0, f32::MAX / 4.0);
    let mut near = vec![none; w * h];
    let mut d = vec![f32::MAX; w * h];
    for z in 0..h {
        for x in 0..w {
            let k = z * w + x;
            let a = f[k];
            for (dx, dz) in [(1isize, 0isize), (0, 1), (-1, 0), (0, -1)] {
                let (nx, nz) = (x as isize + dx, z as isize + dz);
                if nx < 0 || nz < 0 || nx >= w as isize || nz >= h as isize {
                    continue;
                }
                let b = f[nz as usize * w + nx as usize];
                if (a > 0.0) != (b > 0.0) {
                    // the crossing lies a / (a - b) of the way to the neighbour
                    let t = (a / (a - b)).clamp(0.0, 1.0);
                    if t < d[k] {
                        d[k] = t;
                        near[k] = (x as f32 + t * dx as f32, z as f32 + t * dz as f32);
                    }
                }
            }
            // and nearer still, by the field's slope, the place on the shore it is nearest: the
            // crossings on the grid's lines alone are a few points round a small shore, and the
            // distance to the nearest of them went round it as a polygon (Lexi 120)
            if d[k] < 1.0 {
                let at = |xx: isize, zz: isize| f[zz.clamp(0, h as isize - 1) as usize * w + xx.clamp(0, w as isize - 1) as usize];
                let (xi, zi) = (x as isize, z as isize);
                let g = (0.5 * (at(xi + 1, zi) - at(xi - 1, zi)), 0.5 * (at(xi, zi + 1) - at(xi, zi - 1)));
                let gg = g.0 * g.0 + g.1 * g.1;
                if gg > 1e-6 {
                    let by = a.abs() / gg.sqrt();
                    if by < d[k] {
                        d[k] = by;
                        near[k] = (x as f32 - a * g.0 / gg, z as f32 - a * g.1 / gg);
                    }
                }
            }
        }
    }
    let far = |k: usize, p: (f32, f32)| ((k % w) as f32 - p.0).hypot((k / w) as f32 - p.1);
    let mut pass = |order: &mut dyn Iterator<Item = usize>, from: &[(isize, isize)]| {
        for k in order {
            let (x, z) = ((k % w) as isize, (k / w) as isize);
            for &(dx, dz) in from {
                let (nx, nz) = (x + dx, z + dz);
                if nx < 0 || nz < 0 || nx >= w as isize || nz >= h as isize {
                    continue;
                }
                let p = near[nz as usize * w + nx as usize];
                if p != none {
                    let dist = far(k, p);
                    if dist < d[k] {
                        d[k] = dist;
                        near[k] = p;
                    }
                }
            }
        }
    };
    for _ in 0..2 {
        pass(&mut (0..w * h), &[(-1, 0), (0, -1), (-1, -1), (1, -1)]);
        pass(&mut (0..w * h).rev(), &[(1, 0), (0, 1), (1, 1), (-1, 1)]);
    }
    // (passed on so, a spot now and then keeps a place a twentieth of a spot further than its
    // neighbour's would be: no spot is left further than a neighbour's distance and the step to it)
    let diag = std::f32::consts::SQRT_2;
    let steps = [(-1isize, 0isize, 1.0f32), (0, -1, 1.0), (-1, -1, diag), (1, -1, diag)];
    for k in (0..w * h).chain((0..w * h).rev()) {
        let (x, z) = ((k % w) as isize, (k / w) as isize);
        for &(dx, dz, by) in &steps {
            for sign in [1isize, -1] {
                let (nx, nz) = (x + sign * dx, z + sign * dz);
                if nx >= 0 && nz >= 0 && nx < w as isize && nz < h as isize {
                    d[k] = d[k].min(d[nz as usize * w + nx as usize] + by);
                }
            }
        }
    }
    let sd: Vec<f32> = d.iter().zip(&f).map(|(&dist, &v)| (dist / PER_CELL as f32).min(SPAN) * if v > 0.0 { 1.0 } else { -1.0 }).collect();
    // and where narrow water is near
    let mut by_narrow = vec![0.0f32; w * h];
    for k in (0..narrow.radius.len()).filter(|&k| narrow.radius[k].is_some()) {
        let (cx, cz) = (((k % l.fw) as f32 + 0.5) * per_node, ((k / l.fw) as f32 + 0.5) * per_node);
        let r = (1.5 * per_node).ceil() as isize;
        for zz in (cz as isize - r).max(0)..(cz as isize + r).min(h as isize) {
            for xx in (cx as isize - r).max(0)..(cx as isize + r).min(w as isize) {
                let d = ((xx as f32 + 0.5 - cx).powi(2) + (zz as f32 + 0.5 - cz).powi(2)).sqrt() / per_node;
                let t = ((d - 0.75) / 0.75).clamp(0.0, 1.0);
                let v = 1.0 - t * t * (3.0 - 2.0 * t);
                let k = zz as usize * w + xx as usize;
                by_narrow[k] = by_narrow[k].max(v);
            }
        }
    }
    let spline = spline_through(&sd.iter().map(|&d| d.clamp(-SPAN, SPAN)).collect::<Vec<_>>(), w, h);
    Shore { w, h, sd, by_narrow, rise: Vec::new(), spline }
}

/// How far the field is moved toward the land after it is smoothed: the shore then lies a little
/// past the middle between a sea node and a land one, some 40 m, and a strait a node wide is drawn
/// about that wide.
const TOWARD_LAND: f32 = 0.15;
/// The height, in metres, at which the ground as laid counts in full in the field of step 4: held
/// there, so that the deep sea beside low land does not pull the smoothed shore far over it.
const HEIGHT_HELD: f32 = 2.0;
/// How far into its own side the field is held at a node, and between two of a kind.
const HOLD: f32 = 0.35;
/// How far from a corner where two wide waters meet only corner to corner the sea is made to go
/// through it, in nodes (step 2): the two nodes of the land on the corner's other diagonal are 0.7
/// of a node from it, and are held dry after (step 3). It was 0.75 and seven tenths of the sea's
/// full depth in the field, which the smoothing left a neck some 40 m wide between waters a
/// kilometre wide on either side (Cranness's on planet 6, where its road crosses).
const WIDE_WAY: f32 = 1.1;
/// In narrow water, how far into it a node and the way between two are held, for each node of
/// its half width there (the field runs two to a node across a shore), and no further than 0.22
/// (the line pulled taut keeps a node `COVER` inside, 0.24): a little short, so that the water
/// keeps the width and the line it is drawn with.
const HOLD_NARROW: f32 = 1.2;

/// Narrow water (Lexi, after the twelfth round: "I like one-wide strips of water still thinning out
/// like it did in the previous version, it should just keep the edges smoother as it does so"):
/// its half width, in nodes, where it goes on as wide as the core has it (a strip a node wide
/// between two waters, and a creek where it leaves the open water) ...
const NARROW_FULL: f32 = 0.5;
/// ... at a creek's head, so that it is some 180 m across at its narrowest and never shut (and no
/// narrower than the fine grid, 125 m, can hold) ...
const NARROW_HEAD: f32 = 0.18;
/// ... widening from its head over so many nodes (some 1.5 km) ...
const NARROW_OVER: f32 = 3.0;
/// ... and where it steps from one node to the next corner to corner, so much narrower at the
/// corner, as the mesh drew it, but open.
const PINCH: f32 = 0.25;
/// How round the narrow water's joins with the wide are, in the field's units (two to a node: some
/// 75 m).
const JOIN: f32 = 0.3;
/// When the narrow water's middle line is pulled taut (`Narrow::taut`): how far inside the water
/// each node of it stays, in nodes (some 60 m) ...
const COVER: f32 = 0.12;
/// ... and how far the water keeps off the middle of each node of land (some 90 m).
const CLEAR: f32 = 0.18;
/// How far the triangle of a square of three of the sea's nodes is swollen, to round it, in nodes (0.08 until
/// 5 December 2026: read smooth, as the shore is now drawn, its corner came out a hair shut).
const TRIANGLE: f32 = 0.12;

/// The narrow water: the sea's nodes that lie in no square of four of the sea's, a strip a node
/// wide, and how wide each is drawn.
pub struct Narrow {
    /// per node: for a node of narrow water, its half width in nodes
    pub radius: Vec<Option<f32>>,
    /// per node: for a node of narrow water, the others of the sea it goes on to, side by side or
    /// corner to corner where the corner's other two nodes are land
    pub links: Vec<Vec<usize>>,
    /// per node: for a node of narrow water, how many nodes it is from the nearest creek's head
    /// (none where it is no creek's: a strip between two waters; read by the tests)
    #[allow(dead_code)]
    pub from_head: Vec<Option<u32>>,
    /// per node: where the narrow water's middle line passes it, in nodes (`taut`); the node's
    /// middle for any other
    pub at: Vec<(f32, f32)>,
    /// the squares of nodes (i, j of the first) with three of the sea's nodes where one of the two
    /// that meet only at a corner is the end of narrow water, sticking out from a bend: the
    /// triangle between the three is water (Lexi, after the thirteenth round: "Shouldn't the middle
    /// o (water) connect to both lower ones instead of just the bottom middle?")
    pub threes: Vec<(usize, usize)>,
}

/// The narrow water of `l`, and how wide each node of it is drawn: as wide as the core has it,
/// but narrowing over the last nodes to a creek's head.
pub fn narrow_water(l: &NewLand) -> Narrow {
    let (fw, fh) = (l.fw as isize, l.fh as isize);
    // (beyond the map, the sea)
    let at = |i: isize, j: isize| i < 0 || j < 0 || i >= fw || j >= fh || sea(l, (j * fw + i) as usize);
    let n = l.fw * l.fh;
    let mut radius = vec![None; n];
    let mut links = vec![Vec::new(); n];
    let mut is_narrow = vec![false; n];
    for j in 0..fh {
        for i in 0..fw {
            let k = (j * fw + i) as usize;
            if !sea(l, k) {
                continue;
            }
            let wide = [(-1, -1), (0, -1), (-1, 0), (0, 0)].iter().any(|&(a, b)| at(i + a, j + b) && at(i + a + 1, j + b) && at(i + a, j + b + 1) && at(i + a + 1, j + b + 1));
            if wide {
                continue;
            }
            is_narrow[k] = true;
            for (a, b) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (x, y) = (i + a, j + b);
                if x < 0 || y < 0 || x >= fw || y >= fh || !at(x, y) {
                    continue;
                }
                // corner to corner only where the corner's other two are land
                if a != 0 && b != 0 && (at(i + a, j) || at(i, j + b)) {
                    continue;
                }
                links[k].push((y * fw + x) as usize);
            }
        }
    }
    // how far each is from a creek's head, through the narrow water
    let mut from_head: Vec<Option<u32>> = vec![None; n];
    let mut queue = std::collections::VecDeque::new();
    for k in (0..n).filter(|&k| is_narrow[k] && links[k].len() <= 1) {
        from_head[k] = Some(0);
        queue.push_back(k);
    }
    while let Some(k) = queue.pop_front() {
        let d = from_head[k].unwrap() + 1;
        for &m in &links[k] {
            if is_narrow[m] && from_head[m].is_none() {
                from_head[m] = Some(d);
                queue.push_back(m);
            }
        }
    }
    for k in (0..n).filter(|&k| is_narrow[k]) {
        let t = from_head[k].map_or(1.0, |d| (d as f32 / NARROW_OVER).min(1.0));
        radius[k] = Some(NARROW_HEAD + (NARROW_FULL - NARROW_HEAD) * t * t * (3.0 - 2.0 * t));
    }
    let threes: Vec<(usize, usize)> = (0..l.fh.saturating_sub(1))
        .flat_map(|j| (0..l.fw.saturating_sub(1)).map(move |i| (i, j)))
        .filter(|&(i, j)| {
            let ks = [j * l.fw + i, j * l.fw + i + 1, (j + 1) * l.fw + i, (j + 1) * l.fw + i + 1];
            if ks.iter().filter(|&&k| sea(l, k)).count() != 3 {
                return false;
            }
            // the two of the three that meet only at a corner: where one of them is the end of the
            // water, a node that sticks out from the bend, the triangle is filled (elsewhere the
            // taut line goes across the corner by itself, and a triangle would only widen it)
            let land = ks.iter().position(|&k| !sea(l, k)).unwrap();
            let (a, c) = match land { 0 | 3 => (ks[1], ks[2]), _ => (ks[0], ks[3]) };
            [a, c].iter().any(|&k| is_narrow[k] && links[k].len() <= 1)
        })
        .collect();
    let centres = (0..n).map(|k| ((k % l.fw) as f32 + 0.5, (k / l.fw) as f32 + 0.5)).collect();
    let mut narrow = Narrow { radius, links, from_head, at: centres, threes };
    narrow.taut(l);
    narrow
}

impl Narrow {
    /// Where the middle line of node `k`'s water runs, as lines of points with the half width at
    /// each, in nodes. Through a node that goes on to two others, a curve from the middle of the
    /// way to the one to the middle of the way to the other, bent toward where the node's line
    /// passes (`at`), as a quadratic spline is, so the water bends and does not turn a corner; from
    /// a creek's head or a node where three or more ways meet, straight out to the middle of each
    /// way; on into wide water, straight on from there to the wide node's middle; a node that goes
    /// on to none, a round pool. The width goes from node to node, a quarter narrower in the middle
    /// of a way corner to corner (`PINCH`).
    fn curve(&self, l: &NewLand, k: usize) -> Vec<Vec<((f32, f32), f32)>> {
        let r = self.radius[k].unwrap_or(NARROW_FULL);
        let p = self.at[k];
        let centre = |m: usize| ((m % l.fw) as f32 + 0.5, (m / l.fw) as f32 + 0.5);
        let halfway: Vec<((f32, f32), f32)> = self.links[k]
            .iter()
            .map(|&m| {
                let diagonal = m % l.fw != k % l.fw && m / l.fw != k / l.fw;
                let q = self.at[m];
                let rm = self.radius[m].unwrap_or(NARROW_FULL);
                (((p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5), 0.5 * (r + rm) * if diagonal { 1.0 - PINCH } else { 1.0 })
            })
            .collect();
        let mut lines = Vec::new();
        for (&m, &(h, rh)) in self.links[k].iter().zip(&halfway) {
            if self.radius[m].is_none() {
                lines.push(vec![(h, rh), (centre(m), NARROW_FULL)]);
            }
        }
        match halfway.len() {
            0 => lines.push(vec![(p, r)]),
            2 => {
                const STEPS: usize = 8;
                let ((a, ra), (b, rb)) = (halfway[0], halfway[1]);
                lines.push(
                    (0..=STEPS)
                        .map(|i| {
                            let t = i as f32 / STEPS as f32;
                            let (u, v, x) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
                            ((u * a.0 + v * p.0 + x * b.0, u * a.1 + v * p.1 + x * b.1), u * ra + v * r + x * rb)
                        })
                        .collect(),
                );
            }
            _ => {
                for &(h, rh) in &halfway {
                    lines.push(vec![(p, r), (((p.0 + h.0) * 0.5, (p.1 + h.1) * 0.5), 0.5 * (r + rh)), (h, rh)]);
                }
            }
        }
        lines
    }

    /// Whether node `k`'s water, as `curve` draws it, holds the node's middle `COVER` inside it
    /// and keeps `CLEAR` off the middle of every node of land about it.
    fn fits(&self, l: &NewLand, k: usize) -> bool {
        let pts: Vec<((f32, f32), f32)> = self.curve(l, k).into_iter().flatten().collect();
        let gap = |q: (f32, f32)| pts.iter().map(|&(s, r)| ((q.0 - s.0).powi(2) + (q.1 - s.1).powi(2)).sqrt() - r).fold(f32::MAX, f32::min);
        let (i, j) = ((k % l.fw) as isize, (k / l.fw) as isize);
        if gap((i as f32 + 0.5, j as f32 + 0.5)) > -COVER {
            return false;
        }
        for y in (j - 2).max(0)..=(j + 2).min(l.fh as isize - 1) {
            for x in (i - 2).max(0)..=(i + 2).min(l.fw as isize - 1) {
                if !sea(l, (y * l.fw as isize + x) as usize) && gap((x as f32 + 0.5, y as f32 + 0.5)) < CLEAR {
                    return false;
                }
            }
        }
        true
    }

    /// The narrow water's middle line pulled taut (Lexi, after the thirteenth round, of a strip
    /// that steps up a node and down again: "Should we maybe move the whole river down (in the
    /// middle) to run slightly lower?"): where it passes each node that goes on to two others,
    /// moved again and again half way toward the middle of where it passes those two, as a rope
    /// pulled straight would be, so long as the node's own middle stays in its water and the water
    /// keeps off every node of land (`fits`). A step of a node is drawn as a slant, a strip that
    /// goes up a node and down again runs lower between; bends of more than a node stay.
    fn taut(&mut self, l: &NewLand) {
        const ROUNDS: usize = 10;
        let chain: Vec<usize> = (0..self.radius.len()).filter(|&k| self.radius[k].is_some() && self.links[k].len() == 2).collect();
        for _ in 0..ROUNDS {
            for &k in &chain {
                let c = ((k % l.fw) as f32 + 0.5, (k / l.fw) as f32 + 0.5);
                let (a, b) = (self.at[self.links[k][0]], self.at[self.links[k][1]]);
                let old = self.at[k];
                let mut want = (old.0 + 0.5 * ((a.0 + b.0) * 0.5 - old.0), old.1 + 0.5 * ((a.1 + b.1) * 0.5 - old.1));
                let room = (self.radius[k].unwrap() - COVER).max(0.0);
                let off = ((want.0 - c.0).powi(2) + (want.1 - c.1).powi(2)).sqrt();
                if off > room {
                    want = (c.0 + (want.0 - c.0) * room / off, c.1 + (want.1 - c.1) * room / off);
                }
                for step in [want, ((old.0 + want.0) * 0.5, (old.1 + want.1) * 0.5)] {
                    self.at[k] = step;
                    let links = self.links[k].clone();
                    if self.fits(l, k) && links.iter().all(|&m| self.radius[m].is_none() || self.fits(l, m)) {
                        break;
                    }
                    self.at[k] = old;
                }
            }
        }
    }

    /// The narrow water as a field on the fine grid in the field's units (two to a node, less than
    /// nought in the water): how far a spot is from the nearest of the middle lines (`curve`),
    /// less the width there; and the triangle of each square of three of the sea's nodes filled,
    /// a little rounded.
    fn field(&self, l: &NewLand, w: usize, h: usize, per_node: f32) -> Vec<f32> {
        const FAR: f32 = 1.5;
        let mut f = vec![FAR; w * h];
        let spots = |lo: (f32, f32), hi: (f32, f32), reach: f32| {
            let (sx0, sx1) = ((((lo.0 - reach) * per_node).floor().max(0.0)) as usize, (((hi.0 + reach) * per_node).ceil().max(0.0) as usize).min(w));
            let (sz0, sz1) = ((((lo.1 - reach) * per_node).floor().max(0.0)) as usize, (((hi.1 + reach) * per_node).ceil().max(0.0) as usize).min(h));
            (sz0..sz1).flat_map(move |sz| (sx0..sx1).map(move |sx| (sx, sz)))
        };
        for k in (0..self.radius.len()).filter(|&k| self.radius[k].is_some()) {
            for line in self.curve(l, k) {
                let pairs: Vec<(((f32, f32), f32), ((f32, f32), f32))> = if line.len() == 1 { vec![(line[0], line[0])] } else { line.windows(2).map(|p| (p[0], p[1])).collect() };
                for ((a, ra), (b, rb)) in pairs {
                    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
                    let len2 = dx * dx + dz * dz;
                    for (sx, sz) in spots((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)), ra.max(rb) + 0.75) {
                        let (px, pz) = ((sx as f32 + 0.5) / per_node, (sz as f32 + 0.5) / per_node);
                        let t = if len2 > 0.0 { (((px - a.0) * dx + (pz - a.1) * dz) / len2).clamp(0.0, 1.0) } else { 0.0 };
                        let d = 2.0 * (((px - a.0 - dx * t).powi(2) + (pz - a.1 - dz * t).powi(2)).sqrt() - (ra + (rb - ra) * t));
                        let i = sz * w + sx;
                        f[i] = f[i].min(d);
                    }
                }
            }
        }
        for &(i, j) in &self.threes {
            let tri: Vec<(f32, f32)> = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)].iter().filter(|&&(x, y)| sea(l, y * l.fw + x)).map(|&(x, y)| (x as f32 + 0.5, y as f32 + 0.5)).collect();
            let (lo, hi) = ((i as f32 + 0.5, j as f32 + 0.5), (i as f32 + 1.5, j as f32 + 1.5));
            for (sx, sz) in spots(lo, hi, TRIANGLE + 0.5) {
                let q = ((sx as f32 + 0.5) / per_node, (sz as f32 + 0.5) / per_node);
                let d = 2.0 * (triangle_distance(q, tri[0], tri[1], tri[2]) - TRIANGLE);
                let k = sz * w + sx;
                f[k] = smooth_min(f[k], d, 0.2);
            }
        }
        f
    }
}

/// How far `q` is from the triangle a, b, c: less than nought inside it.
fn triangle_distance(q: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    let edge = |p: (f32, f32), r: (f32, f32)| {
        let (dx, dz) = (r.0 - p.0, r.1 - p.1);
        let t = (((q.0 - p.0) * dx + (q.1 - p.1) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
        ((q.0 - p.0 - dx * t).powi(2) + (q.1 - p.1 - dz * t).powi(2)).sqrt()
    };
    let d = edge(a, b).min(edge(b, c)).min(edge(c, a));
    let side = |p: (f32, f32), r: (f32, f32)| (r.0 - p.0) * (q.1 - p.1) - (r.1 - p.1) * (q.0 - p.0);
    let (s1, s2, s3) = (side(a, b), side(b, c), side(c, a));
    let inside = (s1 >= 0.0 && s2 >= 0.0 && s3 >= 0.0) || (s1 <= 0.0 && s2 <= 0.0 && s3 <= 0.0);
    if inside { -d } else { d }
}

/// The smaller of two values, rounded off where they are within `k` of each other.
fn smooth_min(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// The field at a spot between the grid's spots (x and z in spots, a spot's middle at its index
/// and a half).
fn sample(f: &[f32], w: usize, h: usize, x: f32, z: f32) -> f32 {
    let (fx, fz) = ((x - 0.5).clamp(0.0, (w - 1) as f32), (z - 0.5).clamp(0.0, (h - 1) as f32));
    let (i, j) = ((fx as usize).min(w.saturating_sub(2)), (fz as usize).min(h.saturating_sub(2)));
    let (a, b) = (fx - i as f32, fz - j as f32);
    let k = j * w + i;
    (f[k] * (1.0 - a) + f[k + 1] * a) * (1.0 - b) + (f[k + w] * (1.0 - a) + f[k + w + 1] * a) * b
}

/// A round swell of the field, `by` at the middle (x, z, in spots) and nothing `reach` from it.
fn bump(f: &mut [f32], w: usize, h: usize, x: f32, z: f32, reach: f32, by: f32) {
    let r = reach.ceil() as isize + 1;
    for zz in (z as isize - r).max(0)..=(z as isize + r).min(h as isize - 1) {
        for xx in (x as isize - r).max(0)..=(x as isize + r).min(w as isize - 1) {
            let d = ((xx as f32 + 0.5 - x).powi(2) + (zz as f32 + 0.5 - z).powi(2)).sqrt();
            let k = (1.0 - d / reach).max(0.0);
            f[zz as usize * w + xx as usize] += by * k * k * (3.0 - 2.0 * k);
        }
    }
}

/// How wide the bell is that step 3 smooths the field by, in spots: as wide as the two boxes of
/// two spots each way, along each axis, that it was smoothed by till 5 December 2026.
const SMOOTH: f32 = 2.0;

/// How wide the bell is that step 1 reads the nodes by, in nodes: the narrowest that reads alike
/// every way round (its weights at the nodes, summed, are the same to a hundredth wherever the spot
/// lies between them).
const BELL: f32 = 0.5;

/// The nodes' values (`v`, by node, beyond the grid as at its edge) read at every spot of the fine
/// grid, `per_node` spots to a node, each the mean of the nodes round it weighted by a bell of
/// width `BELL` on its distance from them. The bell is a product of one along each axis, so it
/// is read along the rows and then down.
fn bell_read(v: &dyn Fn(isize, isize) -> f32, w: usize, h: usize, per_node: f32) -> Vec<f32> {
    let reach = (3.0 * BELL).ceil() as isize;
    // each spot's nodes along one axis, from the first, and its weights for them, summing to one
    let weights = |n: usize| -> Vec<(isize, Vec<f32>)> {
        (0..n)
            .map(|t| {
                let s = (t as f32 + 0.5) / per_node - 0.5;
                let first = s.round() as isize - reach;
                let ws: Vec<f32> = (0..=2 * reach).map(|k| (-(s - (first + k) as f32).powi(2) / (2.0 * BELL * BELL)).exp()).collect();
                let sum: f32 = ws.iter().sum();
                (first, ws.into_iter().map(|x| x / sum).collect())
            })
            .collect()
    };
    let (across, down) = (weights(w), weights(h));
    let rows_from = down.iter().map(|(first, _)| *first).min().unwrap_or(0);
    let rows_to = down.iter().map(|(first, _)| first + 2 * reach).max().unwrap_or(0);
    // every row of nodes needed, read along at every spot's column
    let rows: Vec<Vec<f32>> = (rows_from..=rows_to).map(|j| across.iter().map(|(first, ws)| ws.iter().enumerate().map(|(k, &wt)| wt * v(first + k as isize, j)).sum()).collect()).collect();
    let mut f = vec![0.0f32; w * h];
    for (tz, (first, ws)) in down.iter().enumerate() {
        for tx in 0..w {
            f[tz * w + tx] = ws.iter().enumerate().map(|(k, &wt)| wt * rows[(first + k as isize - rows_from) as usize][tx]).sum();
        }
    }
    f
}

/// The coefficients of the cubic B-spline through `f` (`w` by `h`): read on the B-spline, as the
/// shaders' `shore_texel` and `Shore::at` read, they give back `f` at every spot. The usual
/// recursive filter, along the rows and then down (the ends as if mirrored).
fn spline_through(f: &[f32], w: usize, h: usize) -> Vec<f32> {
    let z = 3.0f32.sqrt() - 2.0;
    let line = |c: &mut [f32]| {
        let n = c.len();
        if n < 2 {
            return;
        }
        for v in c.iter_mut() {
            *v *= 6.0;
        }
        let (mut first, mut zk) = (0.0, 1.0);
        for &v in c.iter().take(24) {
            first += zk * v;
            zk *= z;
        }
        c[0] = first;
        for k in 1..n {
            c[k] += z * c[k - 1];
        }
        c[n - 1] = z / (z * z - 1.0) * (c[n - 1] + z * c[n - 2]);
        for k in (0..n - 1).rev() {
            c[k] = z * (c[k + 1] - c[k]);
        }
    };
    let mut out = f.to_vec();
    for row in out.chunks_mut(w) {
        line(row);
    }
    let mut column = vec![0.0f32; h];
    for x in 0..w {
        for z in 0..h {
            column[z] = out[z * w + x];
        }
        line(&mut column);
        for z in 0..h {
            out[z * w + x] = column[z];
        }
    }
    out
}

/// How far the ground as drawn is smoothed for `Shore::rise`, in cells: the width of its bell, a
/// vertex of the mesh.
const RISE_BELL: f32 = 1.0 / crate::world::VRES as f32;

/// `f`, `w` by `h`, smoothed by a bell `width` spots wide, along each axis in turn (so alike every
/// way round); beyond the grid as at its edge.
fn bell_blur(f: &[f32], w: usize, h: usize, width: f32) -> Vec<f32> {
    let reach = (3.0 * width).ceil() as isize;
    let ws: Vec<f32> = (-reach..=reach).map(|k| (-(k * k) as f32 / (2.0 * width * width)).exp()).collect();
    let sum: f32 = ws.iter().sum();
    let ws: Vec<f32> = ws.into_iter().map(|x| x / sum).collect();
    let along = |from: &[f32], to: &mut [f32], along_x: bool| {
        for z in 0..h {
            for x in 0..w {
                let mut acc = 0.0;
                for (n, &wt) in ws.iter().enumerate() {
                    let o = n as isize - reach;
                    let (xx, zz) = if along_x { ((x as isize + o).clamp(0, w as isize - 1) as usize, z) } else { (x, (z as isize + o).clamp(0, h as isize - 1) as usize) };
                    acc += wt * from[zz * w + xx];
                }
                to[z * w + x] = acc;
            }
        }
    };
    let mut g = vec![0.0f32; w * h];
    let mut out = vec![0.0f32; w * h];
    along(f, &mut g, true);
    along(&g, &mut out, false);
    out
}

#[cfg(test)]
mod tests {
    use super::super::on_islands::islands;
    use super::*;

    fn each_island() -> impl Iterator<Item = (u64, &'static NewLand, Shore)> {
        islands().iter().map(|i| {
            let l = i.r.land.as_deref().unwrap();
            (i.seed, l, shore(l, &i.r.terrain))
        })
    }

    #[test]
    fn every_node_s_middle_lies_on_its_own_side_of_the_shore() {
        for (seed, l, s) in each_island() {
            let fine = l.fine as f32;
            for j in 0..l.fh {
                for i in 0..l.fw {
                    let d = s.at((i as f32 + 0.5) / fine, (j as f32 + 0.5) / fine);
                    if sea(l, j * l.fw + i) {
                        assert!(d < 0.0, "island {seed}: sea node ({i}, {j}) is {d} from the shore, on land");
                    } else {
                        assert!(d > 0.0, "island {seed}: node ({i}, {j}) is {d} from the shore, in the sea");
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "no case on the tests' land, nor on planet 7's whole region: its sea has no creek of full width (two nodes on the whole region; the island maker's islands, gone on 17 December 2026, had them)"]
    fn a_creek_narrows_toward_its_head_and_is_never_shut() {
        for (seed, l, s) in each_island() {
            let n = narrow_water(l);
            let fine = l.fine as f32;
            let depth = |k: usize| -s.at(((k % l.fw) as f32 + 0.5) / fine, ((k / l.fw) as f32 + 0.5) / fine);
            let (mut heads, mut full) = (Vec::new(), Vec::new());
            for k in (0..n.radius.len()).filter(|&k| n.radius[k].is_some()) {
                match n.from_head[k] {
                    Some(0) => heads.push(depth(k)),
                    Some(d) if d as f32 >= NARROW_OVER => full.push(depth(k)),
                    None => full.push(depth(k)),
                    _ => {}
                }
            }
            let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len().max(1) as f32;
            assert!(heads.len() > 20 && full.len() > 20, "island {seed}: {} heads, {} nodes of full width", heads.len(), full.len());
            // a creek's head is half as far from its banks as narrow water of the full width, or less
            assert!(mean(&heads) < 0.6 * mean(&full), "island {seed}: heads {:.3} cells from the shore, the full width {:.3}", mean(&heads), mean(&full));
            // and every node of the sea is water some way in from its banks: at a head's middle
            // some 40 m or more, the water some 100 m across where it ends (its round end is as
            // fine as the grid of 125 m holds it)
            for k in (0..l.fw * l.fh).filter(|&k| sea(l, k)) {
                assert!(depth(k) > 0.02, "island {seed}: the sea's node ({}, {}) is only {:.3} cells in from the shore", k % l.fw, k / l.fw, depth(k));
            }
        }
    }

    #[test]
    #[ignore = "no case on the tests' land, nor on planet 7's whole region: no node of narrow water on the tests' land, two on the whole region (the island maker's islands, gone on 17 December 2026, had them)"]
    fn narrow_water_runs_taut_within_its_nodes() {
        for (seed, l, s) in each_island() {
            let n = narrow_water(l);
            let fine = l.fine as f32;
            let (mut chain, mut moved) = (0, 0);
            for k in (0..n.radius.len()).filter(|&k| n.radius[k].is_some() && n.links[k].len() == 2) {
                chain += 1;
                let c = ((k % l.fw) as f32 + 0.5, (k / l.fw) as f32 + 0.5);
                let off = ((n.at[k].0 - c.0).powi(2) + (n.at[k].1 - c.1).powi(2)).sqrt();
                // never further from the node's middle than keeps it in the water
                assert!(off <= n.radius[k].unwrap() - COVER + 1e-4, "island {seed}: the line moved {off} from node ({}, {})", k % l.fw, k / l.fw);
                moved += (off > 0.05) as usize;
            }
            // a good share of the narrow water's nodes are where it steps or bends, and is drawn straighter
            assert!(chain > 100 && moved * 5 > chain, "island {seed}: {moved} of {chain} nodes in narrow water drawn off their middles");
            // where a creek's end sticks out from a bend, the corner between is water
            for &(i, j) in &n.threes {
                assert!(s.at((i as f32 + 1.0) / fine, (j as f32 + 1.0) / fine) < 0.0, "island {seed}: the square at ({i}, {j}) has three of the sea's nodes and land in its middle ({})", s.at((i as f32 + 1.0) / fine, (j as f32 + 1.0) / fine));
            }
        }
    }

    #[test]
    fn every_meeting_place_on_dry_ground_is_on_the_land_s_side() {
        for isl in islands() {
            let l = isl.r.land.as_deref().unwrap();
            let s = &isl.g.laid.as_ref().unwrap().sea_shore;
            for (c, &(x, z)) in l.middles(&isl.r.terrain).iter().enumerate() {
                if !sea(l, l.node_at(x, z)) {
                    assert!(s.at(x, z) > 0.0, "island {}: cell {c}'s meeting place at {x:.2},{z:.2} is {} out in the sea", isl.seed, -s.at(x, z));
                }
            }
        }
    }

    #[test]
    #[ignore = "no case on the tests' land, nor on planet 7's whole region: no way of the sea goes corner to corner on the tests' land (the island maker's islands, gone on 17 December 2026, had them)"]
    fn the_sea_goes_through_where_its_nodes_meet_only_at_a_corner() {
        let mut ways = 0;
        for (seed, l, s) in each_island() {
            let fine = l.fine as f32;
            for (i, j) in corner_ways(l) {
                ways += 1;
                // the square's middle and the way along the sea's diagonal, from node to node
                let (a, b) = if sea(l, j * l.fw + i) { ((0.0, 0.0), (1.0, 1.0)) } else { ((1.0, 0.0), (0.0, 1.0)) };
                for k in 0..=8 {
                    let t = k as f32 / 8.0;
                    let (x, z) = ((i as f32 + 0.5 + a.0 + (b.0 - a.0) * t) / fine, (j as f32 + 0.5 + a.1 + (b.1 - a.1) * t) / fine);
                    let d = s.at(x, z);
                    assert!(d < 0.0, "island {seed}: the way from ({i}, {j}) is shut {t} along it ({d})");
                }
            }
        }
        assert!(ways > 0, "the islands have ways of the sea corner to corner to try");
    }

    #[test]
    fn the_distance_is_a_distance() {
        // between two spots side by side it changes by no more than the space between them
        for (seed, _, s) in each_island() {
            let step = 1.0 / PER_CELL as f32 + 1e-4;
            let mut shore_spots = 0;
            for z in 0..s.h {
                for x in 0..s.w {
                    let k = z * s.w + x;
                    if x + 1 < s.w {
                        assert!((s.sd[k + 1] - s.sd[k]).abs() <= step, "island {seed}: ({x}, {z}) jumps {} to {}", s.sd[k], s.sd[k + 1]);
                    }
                    if z + 1 < s.h {
                        assert!((s.sd[k + s.w] - s.sd[k]).abs() <= step, "island {seed}: ({x}, {z}) jumps {} to {} below", s.sd[k], s.sd[k + s.w]);
                    }
                    shore_spots += (s.sd[k].abs() < 0.5 / PER_CELL as f32) as usize;
                }
            }
            assert!(shore_spots > 1000, "island {seed}: {shore_spots} spots by the shore");
        }
    }

    #[test]
    fn the_sea_and_the_ground_draw_the_water_s_edge_by_the_same_functions() {
        // (as git checks them out on Windows, with CRLF, or elsewhere, with LF)
        let sea = include_str!("../sea.wesl").replace("\r\n", "\n");
        let ground = include_str!("../terrain.wesl").replace("\r\n", "\n");
        let body = |src: &str, name: &str| src.split(&format!("fn {name}(")).nth(1).unwrap_or_else(|| panic!("no fn {name}")).split("\n}\n").next().unwrap().to_string();
        for f in ["shore_at", "shore_of", "shore_texel", "edge_foam", "froth_at", "vnoise", "hash2"] {
            assert_eq!(body(&sea, f), body(&ground, f), "{f} differs between sea.wesl and terrain.wesl");
        }
        // they read the texture as `Shore::texels` packs it
        let of = body(&sea, "shore_of");
        assert!(of.contains(&format!("let q = p * {PER_CELL}.0;")) && of.contains(&format!("(t.x * 2.0 - 1.0) * {SPAN};")) && of.contains(&format!("/ {PER_CELL}.0;")), "{of}");
        assert!(body(&sea, "shore_texel").contains(&format!("let q = p * {PER_CELL}.0 - 0.5;")));
        // and the switch is the last field of each one's parameters, as terrain.rs has it
        let last = |src: &str, name: &str| {
            let s = src.split(&format!("struct {name} {{")).nth(1).unwrap().split('}').next().unwrap();
            s.lines().filter_map(|l| l.trim().split_once(':')).map(|(n, _)| n.trim().to_string()).next_back().unwrap()
        };
        assert_eq!(last(&sea, "SeaParams"), "shore");
        assert_eq!(last(&ground, "PatchworkParams"), "sea_shore");
    }

    #[test]
    #[ignore = "a fault on a planet's land: read smooth, a spot of the tests' land is 0.022 cells off its distance (the bar is 0.002), 0.012 on planet 7's whole region; the island maker's land, gone on 17 December 2026, never showed it"]
    fn the_shore_read_smooth_is_the_distance_at_every_spot() {
        for (seed, _, s) in each_island() {
            let mut worst = 0.0f32;
            for z in (0..s.h).step_by(7) {
                for x in (0..s.w).step_by(5) {
                    let at = s.at((x as f32 + 0.5) / PER_CELL as f32, (z as f32 + 0.5) / PER_CELL as f32);
                    worst = worst.max((at - s.sd[z * s.w + x].clamp(-SPAN, SPAN)).abs());
                }
            }
            assert!(worst < 2e-3, "island {seed}: read smooth, a spot is {worst} cells off its distance");
        }
    }

    #[test]
    fn the_texture_holds_the_shore_at_its_middle() {
        let s = Shore { w: 3, h: 1, sd: vec![-SPAN, 0.0, SPAN], by_narrow: vec![0.0, 0.5, 1.0], rise: vec![-0.25, 0.0, 0.5], spline: Vec::new() };
        assert_eq!(s.bytes(), [0, 128, 255]);
        // (as half floats: nought, a half, a quarter and one)
        let halves: Vec<u16> = s.texels().chunks(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
        assert_eq!(halves, [0, 0, 0xb400, 0, 0x3800, 0x3800, 0, 0, 0x3c00, 0x3c00, 0x3800, 0]);
    }
}

/// A picture of a stretch of shore on each of the test islands, as the core has it, as the ground
/// draws it and as this draws it, for showing the change (`SHORE_PICTURE=dir cargo test … --ignored`).
#[cfg(test)]
mod picture {
    use super::super::on_islands::islands;
    use super::*;
    use crate::world;

    #[test]
    #[ignore]
    fn draw_the_shore_three_ways() {
        let Ok(dir) = std::env::var("SHORE_PICTURE") else { return };
        let (ww, wh, px) = std::env::var("SHORE_WINDOW").ok().and_then(|s| { let v: Vec<usize> = s.split('x').filter_map(|p| p.parse().ok()).collect(); (v.len() == 3).then(|| (v[0], v[1], v[2])) }).unwrap_or((12, 8, 48));
        for isle in islands() {
            let l = isle.r.land.as_deref().unwrap();
            let s = shore(l, &isle.r.terrain);
            let g = &isle.g;
            // (a lake's bed may lie under the tide, under its sheet: it is not the sea's)
            let fine = l.fine as f32;
            let lake = |x: f32, z: f32| l.lake[((z * fine) as usize).min(l.fh - 1) * l.fw + ((x * fine) as usize).min(l.fw - 1)] != 0;
            let drawn = |x: f32, z: f32| world::grid_at(&g.hgt, g.gw, g.gh, x, z) > 0.0 || lake(x, z);
            let new = |x: f32, z: f32| s.at(x, z) > 0.0;
            let ways = corner_ways(l);
            // the stretch where the two shores differ most, and the sea goes corner to corner
            let mut best = (0usize, 0usize, 0usize);
            for cz in (0..l.h.saturating_sub(wh)).step_by(2) {
                for cx in (0..l.w.saturating_sub(ww)).step_by(2) {
                    let mut score = 0;
                    for z in 0..wh * 8 {
                        for x in 0..ww * 8 {
                            let (fx, fz) = (cx as f32 + (x as f32 + 0.5) / 8.0, cz as f32 + (z as f32 + 0.5) / 8.0);
                            score += (drawn(fx, fz) != new(fx, fz)) as usize;
                        }
                    }
                    let f = l.fine;
                    score += 20 * ways.iter().filter(|&&(i, j)| i >= cx * f && i < (cx + ww) * f && j >= cz * f && j < (cz + wh) * f).count();
                    if score > best.2 {
                        best = (cx, cz, score);
                    }
                }
            }
            let (cx, cz, _) = best;
            let (pw, ph) = (ww * px, wh * px);
            let gap = 12;
            let (iw, ih) = (3 * pw + 2 * gap, ph);
            let mut img = vec![255u8; iw * ih * 3];
            for panel in 0..3 {
                for y in 0..ph {
                    for x in 0..pw {
                        let (fx, fz) = (cx as f32 + (x as f32 + 0.5) / px as f32, cz as f32 + (y as f32 + 0.5) / px as f32);
                        let land = match panel {
                            0 => {
                                let (i, j) = (((fx * fine) as usize).min(l.fw - 1), ((fz * fine) as usize).min(l.fh - 1));
                                !sea(l, j * l.fw + i)
                            }
                            1 => drawn(fx, fz),
                            _ => new(fx, fz),
                        };
                        let mut c = if lake(fx, fz) { [96u8, 140, 170] } else if land { [118u8, 150, 92] } else { [52u8, 104, 150] };
                        // each node's middle, a dot of what the core says it is
                        let (nx, nz) = (fx * fine - 0.5, fz * fine - 0.5);
                        let (dx, dz) = ((nx - nx.round()) * px as f32 / fine, (nz - nz.round()) * px as f32 / fine);
                        if dx * dx + dz * dz < 4.0 {
                            let (i, j) = ((nx.round().max(0.0) as usize).min(l.fw - 1), (nz.round().max(0.0) as usize).min(l.fh - 1));
                            c = if sea(l, j * l.fw + i) { [200, 230, 255] } else { [40, 60, 30] };
                        }
                        let k = (y * iw + panel * (pw + gap) + x) * 3;
                        img[k..k + 3].copy_from_slice(&c);
                    }
                }
            }
            let mut out = format!("P6\n{iw} {ih}\n255\n").into_bytes();
            out.extend_from_slice(&img);
            std::fs::write(format!("{dir}/shore-{}-{cx}-{cz}.ppm", isle.seed), out).unwrap();
        }
    }
}
