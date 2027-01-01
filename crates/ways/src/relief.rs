//! The lie of the land for whoever has to look at much of it at once.
//!
//! The land knows its height at any spot from a net of some millions of triangles, and
//! finding the right one takes a while. A search for a railway looks at a hundred thousand
//! spots. So the net is read once from end to end, and its height, rock and water are
//! written down for spots a hundred and fifty metres apart. This is a copy to search on and
//! nothing more: the line that is found is laid on the land's own heights.
//!
//! The surface of the first day never changes, so this is worked out again from the land
//! whenever it is missing, and is never kept.

use base::geo::{self, Bounds, cross};
use base::*;
use land::{Land, Terrain, Wet};

const CELL_CM: i64 = 15_000;
pub(crate) const CELL_M: f64 = CELL_CM as f64 / geo::CM_IN_M;

/// What a spot is. Several can hold at once.
pub(crate) const SEA: u8 = 1;
pub(crate) const LAKE: u8 = 2;
pub(crate) const WET: u8 = SEA | LAKE;
/// Wet enough that it has to be drained before anything is laid on it.
pub(crate) const MARSH: u8 = 4;
/// Outside the region.
pub(crate) const BEYOND: u8 = 8;
/// A river comes near.
pub(crate) const STREAM: u8 = 16;

pub(crate) struct Relief {
    lo: Spot,
    pub wide: usize,
    pub tall: usize,
    /// Metres above the sea of what one sees: the ground, or the water over it.
    high: Vec<f32>,
    deep: Vec<u8>,
    rock: Vec<u8>,
    /// Loose ground over the rock, in quarters of a metre.
    cover: Vec<u8>,
    what: Vec<u8>,
    /// The tract of the first day.
    tract: Vec<TractId>,
    /// For each place near a river: the reach and which stretch of its line.
    streams: Vec<(u32, u32, u32)>,
}

impl std::fmt::Debug for Relief {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Relief {{ {} by {} }}", self.wide, self.tall)
    }
}

/// The ground at one spot.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Look {
    pub high: f64,
    /// Metres up for each metre east and north.
    pub leans: [f64; 2],
    pub deep: f64,
    pub cover: f64,
    pub rock: u8,
    pub what: u8,
}

/// Where a line goes over a river.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Over {
    pub reach: ReachId,
    /// How far along, 0 to 1.
    pub at: f64,
    /// How many times as long it is in the river as that is wide. Whoever comes to one aslant is in it for longer, and who goes along it
    /// until it bends away.
    pub slant: f64,
}

/// How much each corner of a triangle counts at a spot; None outside it.
fn weights([a, b, c]: [Spot; 3], s: Spot) -> Option<[f64; 3]> {
    let turn = |a: Spot, b: Spot, c: Spot| {
        (b.x as i64 - a.x as i64) * (c.y as i64 - a.y as i64) - (b.y as i64 - a.y as i64) * (c.x as i64 - a.x as i64)
    };
    let all = turn(a, b, c);
    let (u, v, w) = (turn(b, c, s), turn(c, a, s), turn(a, b, s));
    if all <= 0 || u < 0 || v < 0 || w < 0 { return None; }
    let all = all as f64;
    Some([u as f64 / all, v as f64 / all, w as f64 / all])
}

impl Relief {
    pub fn of(land: &Land) -> Relief {
        let t: &Terrain = &land.terrain;
        let around = if t.points.is_empty() { Bounds { lo: Spot::default(), hi: Spot::default() } } else { Bounds::of(&t.points) };
        let along = |lo: i32, hi: i32| ((hi as i64 - lo as i64) / CELL_CM + 1).max(2) as usize;
        let (wide, tall) = (along(around.lo.x, around.hi.x), along(around.lo.y, around.hi.y));
        let n = wide * tall;
        let mut r = Relief {
            lo: around.lo,
            wide,
            tall,
            high: vec![0.0; n],
            deep: vec![0; n],
            rock: vec![0; n],
            cover: vec![0; n],
            what: vec![BEYOND; n],
            tract: vec![Terrain::NOWHERE; n],
            streams: Vec::new(),
        };
        let marsh = land::DRAIN_FROM.value * 255.0;
        let half = CELL_CM / 2;
        for (k, corners) in t.triangles.iter().enumerate() {
            let p = corners.map(|c| t.points[c as usize]);
            let span = |of: fn(Spot) -> i32, lo: i32, most: usize| {
                let v = p.map(|s| of(s) as i64 - lo as i64 - half);
                let (a, b) = (v[0].min(v[1]).min(v[2]), v[0].max(v[1]).max(v[2]));
                // The middles that lie between the two ends.
                ((-(-a).div_euclid(CELL_CM)).max(0), b.div_euclid(CELL_CM).min(most as i64 - 1))
            };
            let (x0, x1) = span(|s| s.x, r.lo.x, wide);
            let (y0, y1) = span(|s| s.y, r.lo.y, tall);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let at = Spot::new((r.lo.x as i64 + x * CELL_CM + half) as i32, (r.lo.y as i64 + y * CELL_CM + half) as i32);
                    let Some(w) = weights(p, at) else { continue };
                    let blend = |of: &dyn Fn(usize) -> f64| (0..3).map(|i| w[i] * of(corners[i] as usize)).sum::<f64>();
                    let bed = blend(&|v| t.height_m[v] as f64);
                    let water = corners.iter().find_map(|c| match t.water[*c as usize] {
                        Wet::Sea if bed < 0.0 => Some((SEA, 0.0)),
                        Wet::Lake(l) => land.lakes.get(l).filter(|p| bed < p.level_m as f64).map(|p| (LAKE, p.level_m as f64)),
                        _ => None,
                    });
                    let (mut what, level) = water.unwrap_or((0, bed));
                    if t.tract.get(k).is_none_or(|t| *t == Terrain::NOWHERE) { what |= BEYOND; }
                    if blend(&|v| t.damp[v] as f64) > marsh { what |= MARSH; }
                    let top = if w[0] >= w[1] && w[0] >= w[2] { 0 } else if w[1] >= w[2] { 1 } else { 2 };
                    let i = y as usize * wide + x as usize;
                    r.high[i] = level as f32;
                    r.deep[i] = (level - bed).clamp(0.0, 255.0) as u8;
                    r.rock[i] = t.rock[corners[top] as usize].0.min(255) as u8;
                    r.cover[i] = (blend(&|v| t.cover_m[v] as f64) * 4.0).clamp(0.0, 255.0) as u8;
                    r.what[i] = what;
                    r.tract[i] = t.tract.get(k).copied().unwrap_or(Terrain::NOWHERE);
                }
            }
        }
        r.find_streams(land);
        r
    }

    fn find_streams(&mut self, land: &Land) {
        for (id, reach) in land.reaches.iter() {
            for (k, s) in reach.line.0.windows(2).enumerate() {
                // A little more than half the distance between two looks along a line, so that
                // no crossing can slip between them.
                let b = Bounds::of(s).grown(CELL_M * 0.3);
                let of = |v: i32, lo: i32, most: usize| (v as i64 - lo as i64).div_euclid(CELL_CM).clamp(0, most as i64 - 1) as usize;
                for y in of(b.lo.y, self.lo.y, self.tall)..=of(b.hi.y, self.lo.y, self.tall) {
                    for x in of(b.lo.x, self.lo.x, self.wide)..=of(b.hi.x, self.lo.x, self.wide) {
                        let i = y * self.wide + x;
                        self.what[i] |= STREAM;
                        self.streams.push((i as u32, id.0, k as u32));
                    }
                }
            }
        }
        self.streams.sort_unstable();
    }

    /// The row of a spot in every list; None off the sheet.
    #[inline]
    fn place(&self, x_cm: f64, y_cm: f64) -> Option<usize> {
        let (x, y) = ((x_cm - self.lo.x as f64) / CELL_CM as f64, (y_cm - self.lo.y as f64) / CELL_CM as f64);
        if !(x >= 0.0 && y >= 0.0) { return None; }
        let (x, y) = (x as usize, y as usize);
        (x < self.wide && y < self.tall).then(|| y * self.wide + x)
    }

    #[inline]
    pub fn what(&self, x_cm: f64, y_cm: f64) -> u8 { self.place(x_cm, y_cm).map_or(BEYOND, |i| self.what[i]) }

    /// Is there anything of this sort in the few squares that a short stretch can come through? Of a
    /// long one, or one that leaves the sheet, it only says that there may be.
    #[inline]
    pub fn may_be(&self, a: [f64; 2], b: [f64; 2], sort: u8) -> bool {
        let at = |v: f64, lo: i32| (v - lo as f64) / CELL_CM as f64;
        let (x, y) = ([at(a[0], self.lo.x), at(b[0], self.lo.x)], [at(a[1], self.lo.y), at(b[1], self.lo.y)]);
        let (x0, x1, y0, y1) = (x[0].min(x[1]), x[0].max(x[1]), y[0].min(y[1]), y[0].max(y[1]));
        if !(x0 >= 0.0 && y0 >= 0.0) { return true; }
        let (x0, x1, y0, y1) = (x0 as usize, x1 as usize, y0 as usize, y1 as usize);
        if x1 >= self.wide || y1 >= self.tall || (x1 - x0) * (y1 - y0) > 16 { return true; }
        (y0..=y1).any(|y| self.what[y * self.wide + x0..=y * self.wide + x1].iter().any(|w| w & sort != 0))
    }

    pub fn tract(&self, s: Spot) -> Option<TractId> {
        let id = self.tract[self.place(s.x as f64, s.y as f64)?];
        (id != Terrain::NOWHERE).then_some(id)
    }

    /// The four middles round a spot and how far between them it lies.
    #[inline]
    fn round(&self, x_cm: f64, y_cm: f64) -> (usize, f64, f64) {
        let part = |v: f64, lo: i32, most: usize| {
            let u = ((v - lo as f64) / CELL_CM as f64 - 0.5).clamp(0.0, (most - 1) as f64);
            let i = (u as usize).min(most - 2);
            (i, u - i as f64)
        };
        let (x, fx) = part(x_cm, self.lo.x, self.wide);
        let (y, fy) = part(y_cm, self.lo.y, self.tall);
        (y * self.wide + x, fx, fy)
    }

    #[inline]
    pub fn high(&self, x_cm: f64, y_cm: f64) -> f64 {
        let (i, fx, fy) = self.round(x_cm, y_cm);
        let h = |i: usize| self.high[i] as f64;
        maths::lerp(maths::lerp(h(i), h(i + 1), fx), maths::lerp(h(i + self.wide), h(i + self.wide + 1), fx), fy)
    }

    pub fn high_at(&self, s: Spot) -> f64 { self.high(s.x as f64, s.y as f64) }

    #[inline]
    pub fn look(&self, x_cm: f64, y_cm: f64) -> Look {
        let Some(at) = self.place(x_cm, y_cm) else { return Look { what: BEYOND, ..Look::default() } };
        let (i, fx, fy) = self.round(x_cm, y_cm);
        let h = |i: usize| self.high[i] as f64;
        let (a, b, c, d) = (h(i), h(i + 1), h(i + self.wide), h(i + self.wide + 1));
        Look {
            high: maths::lerp(maths::lerp(a, b, fx), maths::lerp(c, d, fx), fy),
            leans: [maths::lerp(b - a, d - c, fy) / CELL_M, maths::lerp(c - a, d - b, fx) / CELL_M],
            deep: self.deep[at] as f64,
            cover: self.cover[at] as f64 / 4.0,
            rock: self.rock[at],
            what: self.what[at],
        }
    }

    /// The rivers that a straight stretch goes over, in the order it meets them.
    pub fn rivers(&self, land: &Land, a: Spot, b: Spot, out: &mut Vec<Over>) {
        out.clear();
        if self.streams.is_empty() || a == b { return; }
        if !self.may_be([a.x as f64, a.y as f64], [b.x as f64, b.y as f64], STREAM) { return; }
        let far = a.far(b);
        let n = (far / (CELL_M / 2.0)).ceil().max(1.0) as usize;
        let mut last = usize::MAX;
        for k in 0..=n {
            let t = k as f64 / n as f64;
            let (x, y) = (maths::lerp(a.x as f64, b.x as f64, t), maths::lerp(a.y as f64, b.y as f64, t));
            let Some(i) = self.place(x, y) else { continue };
            if i == last || self.what[i] & STREAM == 0 { continue; }
            last = i;
            let from = self.streams.partition_point(|s| (s.0 as usize) < i);
            for (_, reach, stretch) in self.streams[from..].iter().take_while(|s| s.0 as usize == i) {
                let reach = ReachId(*reach);
                let line = &land.reaches[reach].line.0;
                let (p, q) = (line[*stretch as usize], line[*stretch as usize + 1]);
                if !cross(a, b, p, q) { continue; }
                let (sa, sb) = (a.side(p, q) as f64, b.side(p, q) as f64);
                let at = if sa == sb { 0.5 } else { (sa / (sa - sb)).clamp(0.0, 1.0) };
                // Two stretches of one river that touch where the line goes through count once.
                if out.iter().any(|o| o.reach == reach && (o.at - at).abs() * far < 2.0) { continue; }
                let (long, wide) = (p.far(q), land.reaches[reach].wide_m.max(0.1) as f64);
                let across = ((sa - sb) / (geo::CM_IN_M * geo::CM_IN_M) / (far * long).max(1e-6)).abs();
                out.push(Over { reach, at, slant: (1.0 / across.max(1e-6)).min(1.0 + long / wide) });
            }
        }
        out.sort_by(|p, q| p.at.total_cmp(&q.at).then(p.reach.cmp(&q.reach)));
    }

    /// The river in whose bed a spot lies.
    pub fn bed_at(&self, land: &Land, at: Spot) -> Option<ReachId> {
        let i = self.place(at.x as f64, at.y as f64).filter(|i| self.what[*i] & STREAM != 0)?;
        let from = self.streams.partition_point(|s| (s.0 as usize) < i);
        let (x, y) = at.m();
        let in_it = |(_, reach, stretch): &&(u32, u32, u32)| {
            let r = &land.reaches[ReachId(*reach)];
            let ((ax, ay), (bx, by)) = (r.line.0[*stretch as usize].m(), r.line.0[*stretch as usize + 1].m());
            let (dx, dy) = (bx - ax, by - ay);
            let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
            maths::hypot(x - ax - dx * t, y - ay - dy * t) < r.bed_m() as f64 / 2.0
        };
        self.streams[from..].iter().take_while(|s| s.0 as usize == i).find(in_it).map(|s| ReachId(s.1))
    }

    /// Dry places with the sea beside them.
    pub fn shore(&self) -> Vec<Spot> {
        let mut out = Vec::new();
        for y in 1..self.tall - 1 {
            for x in 1..self.wide - 1 {
                let i = y * self.wide + x;
                if self.what[i] & (WET | BEYOND) != 0 { continue; }
                let sea = |i: usize| self.what[i] & (SEA | BEYOND) == SEA;
                if sea(i - 1) || sea(i + 1) || sea(i - self.wide) || sea(i + self.wide) { out.push(self.middle(x, y)); }
            }
        }
        out
    }

    fn middle(&self, x: usize, y: usize) -> Spot {
        let at = |lo: i32, n: usize| (lo as i64 + n as i64 * CELL_CM + CELL_CM / 2) as i32;
        Spot::new(at(self.lo.x, x), at(self.lo.y, y))
    }

    /// Does a straight stretch keep to water of this sort? Its two ends may lie on the
    /// bank: so many metres of each are not looked at.
    pub fn afloat(&self, a: Spot, b: Spot, water: u8, ends_m: f64) -> bool {
        let far = a.far(b);
        let n = (far / CELL_M).ceil().max(1.0) as usize;
        (0..=n).all(|k| {
            let t = k as f64 / n as f64;
            if t * far < ends_m || (1.0 - t) * far < ends_m { return true; }
            let w = self.what(maths::lerp(a.x as f64, b.x as f64, t), maths::lerp(a.y as f64, b.y as f64, t));
            w & water != 0 && w & BEYOND == 0
        })
    }
}
