//! A flat piece of ground without bays, and the one thing that is ever done to it: a cut
//! along a straight line.
//!
//! Roads, tracts, fields, hedges, shores and the edge of a wood are all made this way. So
//! every spot of ground has one ink and lies in one piece. Nothing is laid over anything
//! else, and nothing can flicker.

use base::maths;

/// The most corners a piece may have. Cutting adds one at a time, and pieces get smaller
/// quicker than they get rounder.
const MOST: usize = 16;

/// Nearer than this to a line is on it.
const TOUCH_M: f64 = 0.002;

/// What made an edge of a piece. A fence stands on some of them and a wall on others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    /// A side of a triangle of the land: the ground goes on evenly.
    Net,
    /// The edge of the patch, and of the region.
    Patch,
    Region,
    /// Between two tracts.
    Tract,
    /// A cut of a tract into fields, by its place in the plan.
    Field(u16),
    Shore,
    Taken,
    /// Where one plain material ends and the next begins.
    Zone,
}

/// A value that changes evenly over flat ground: a height, a distance, a score.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Lean { pub east: f64, pub north: f64, pub level: f64 }

impl Lean {
    pub fn even(level: f64) -> Lean { Lean { east: 0.0, north: 0.0, level } }
    pub fn at(&self, p: [f64; 2]) -> f64 { self.east * p[0] + self.north * p[1] + self.level }
    pub fn steep(&self) -> f64 { maths::hypot(self.east, self.north) }
    pub fn plus(self, by: f64) -> Lean { Lean { level: self.level + by, ..self } }
    pub fn times(self, by: f64) -> Lean { Lean { east: self.east * by, north: self.north * by, level: self.level * by } }
    pub fn less(self, o: Lean) -> Lean { Lean { east: self.east - o.east, north: self.north - o.north, level: self.level - o.level } }
    /// Metres to the left of the line from a to b.
    pub fn left_of(a: [f64; 2], b: [f64; 2]) -> Option<Lean> {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let long = maths::hypot(dx, dy);
        if long < 1.0e-6 { return None; }
        let (east, north) = (-dy / long, dx / long);
        Some(Lean { east, north, level: -(east * a[0] + north * a[1]) })
    }
}

/// Three corners, and how to read a value between them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Flat { p: [f64; 2], b: [f64; 2], c: [f64; 2], det: f64 }

impl Flat {
    /// None for three corners in a line.
    pub fn of(p: [[f64; 2]; 3]) -> Option<Flat> {
        let b = [p[1][0] - p[0][0], p[1][1] - p[0][1]];
        let c = [p[2][0] - p[0][0], p[2][1] - p[0][1]];
        let det = b[0] * c[1] - c[0] * b[1];
        (det.abs() > 1.0e-6).then_some(Flat { p: p[0], b, c, det })
    }
    /// The value that is so much at each of the corners.
    pub fn lean(&self, v: [f64; 3]) -> Lean {
        let (vb, vc) = (v[1] - v[0], v[2] - v[0]);
        let east = (vb * self.c[1] - vc * self.b[1]) / self.det;
        let north = (vc * self.b[0] - vb * self.c[0]) / self.det;
        Lean { east, north, level: v[0] - east * self.p[0] - north * self.p[1] }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Poly {
    n: usize,
    at: [[f64; 2]; MOST],
    /// What made the edge from this corner to the next.
    side: [Side; MOST],
}

impl Poly {
    fn none() -> Poly { Poly { n: 0, at: [[0.0; 2]; MOST], side: [Side::Net; MOST] } }
    /// From corners turning left.
    pub fn of(corners: &[[f64; 2]]) -> Poly {
        let mut out = Poly::none();
        for c in corners { out.push(*c, Side::Net); }
        out
    }
    fn push(&mut self, at: [f64; 2], side: Side) {
        // A corner too many is left out. What is lost is a sliver between two edges that
        // nearly run on, and the ground below the ground shows there.
        if self.n == MOST { return; }
        self.at[self.n] = at;
        self.side[self.n] = side;
        self.n += 1;
    }
    pub fn corners(&self) -> &[[f64; 2]] { &self.at[..self.n] }
    pub fn edges(&self) -> impl Iterator<Item = ([f64; 2], [f64; 2], Side)> + '_ {
        (0..self.n).map(move |i| (self.at[i], self.at[(i + 1) % self.n], self.side[i]))
    }
    pub fn middle(&self) -> [f64; 2] {
        let n = self.n.max(1) as f64;
        let (x, y) = self.corners().iter().fold((0.0, 0.0), |(x, y), c| (x + c[0], y + c[1]));
        [x / n, y / n]
    }
    pub fn m2(&self) -> f64 {
        let twice: f64 = self.edges().map(|(a, b, _)| a[0] * b[1] - b[0] * a[1]).sum();
        twice / 2.0
    }
    /// Lowest and highest corner: west, south, east, north.
    pub fn around(&self) -> [f64; 4] {
        self.corners().iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, c| [b[0].min(c[0]), b[1].min(c[1]), b[2].max(c[0]), b[3].max(c[1])])
    }

    /// The part where a value is nought or more, and the part where it is less.
    pub fn cut(&self, line: &Lean, made: Side) -> (Option<Poly>, Option<Poly>) {
        let touch = line.steep() * TOUCH_M + 1.0e-12;
        let mut v = [0.0f64; MOST];
        let (mut over, mut under) = (false, false);
        for (i, c) in self.corners().iter().enumerate() {
            v[i] = line.at(*c);
            over |= v[i] > touch;
            under |= v[i] < -touch;
        }
        if !under { return (Some(*self), None); }
        if !over { return (None, Some(*self)); }
        let where_is = |x: f64| if x > touch { 1 } else if x < -touch { -1 } else { 0 };
        let (mut up, mut down) = (Poly::none(), Poly::none());
        for i in 0..self.n {
            let j = (i + 1) % self.n;
            let (a, side) = (self.at[i], self.side[i]);
            match (where_is(v[i]), where_is(v[j])) {
                (1, -1) => {
                    let x = between(a, self.at[j], v[i], v[j]);
                    up.push(a, side);
                    up.push(x, made);
                    down.push(x, side);
                }
                (-1, 1) => {
                    let x = between(a, self.at[j], v[i], v[j]);
                    down.push(a, side);
                    down.push(x, made);
                    up.push(x, side);
                }
                (1, _) => up.push(a, side),
                (-1, _) => down.push(a, side),
                (_, 1) => {
                    up.push(a, side);
                    down.push(a, made);
                }
                (_, -1) => {
                    down.push(a, side);
                    up.push(a, made);
                }
                _ => {
                    up.push(a, side);
                    down.push(a, side);
                }
            }
        }
        (up.sound(), down.sound())
    }

    fn sound(self) -> Option<Poly> { (self.n >= 3 && self.m2() > 1.0e-4).then_some(self) }

    /// Does a stretch pass through the inside of this piece?
    pub fn is_crossed(&self, a: [f64; 2], b: [f64; 2]) -> bool {
        let d = [b[0] - a[0], b[1] - a[1]];
        let long = maths::hypot(d[0], d[1]);
        if long < 1.0e-6 { return false; }
        let (mut from, mut to) = (0.0f64, 1.0f64);
        for (p, q, _) in self.edges() {
            let Some(l) = Lean::left_of(p, q) else { continue };
            // Metres inside this edge at the beginning of the stretch, and how it changes.
            let (at, by) = (l.at(a) - TOUCH_M, l.east * d[0] + l.north * d[1]);
            if by.abs() < 1.0e-9 {
                if at <= 0.0 { return false; }
                continue;
            }
            let t = -at / by;
            if by > 0.0 { from = from.max(t) } else { to = to.min(t) }
            if from >= to { return false; }
        }
        (to - from) * long > TOUCH_M
    }
}

/// Where a value passes nought between two corners. Reckoned from the same end whichever
/// piece asks, so that neighbours get the very same spot.
fn between(a: [f64; 2], b: [f64; 2], va: f64, vb: f64) -> [f64; 2] {
    let (a, b, va, vb) = if (a[0], a[1]) <= (b[0], b[1]) { (a, b, va, vb) } else { (b, a, vb, va) };
    let t = (va / (va - vb)).clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}
