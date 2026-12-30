//! Shapes on the ground, in whole centimetres, so that two outlines that touch on one
//! machine touch on all of them.

use crate::maths;
use serde::{Deserialize, Serialize};

pub const CM_IN_M: f64 = 100.0;
pub const CM_IN_KM: f64 = 100_000.0;

/// A place on the flat sheet a region is laid out on: centimetres east and north of
/// the region's middle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Spot {
    pub x: i32,
    pub y: i32,
}

impl Spot {
    pub const fn new(x: i32, y: i32) -> Self { Self { x, y } }
    pub fn from_m(x: f64, y: f64) -> Self {
        Self { x: maths::whole(x * CM_IN_M), y: maths::whole(y * CM_IN_M) }
    }
    pub fn m(self) -> (f64, f64) { (self.x as f64 / CM_IN_M, self.y as f64 / CM_IN_M) }
    pub fn km(self) -> (f64, f64) { (self.x as f64 / CM_IN_KM, self.y as f64 / CM_IN_KM) }
    /// Metres, as the crow flies.
    pub fn far(self, o: Spot) -> f64 {
        maths::hypot((self.x as f64 - o.x as f64) / CM_IN_M, (self.y as f64 - o.y as f64) / CM_IN_M)
    }
    /// The spot this share of the way to another.
    pub fn toward(self, o: Spot, t: f64) -> Spot {
        Spot { x: maths::whole(maths::lerp(self.x as f64, o.x as f64, t)), y: maths::whole(maths::lerp(self.y as f64, o.y as f64, t)) }
    }
    /// So many metres away in a direction (0 is east, turning towards north).
    pub fn step(self, angle: f64, metres: f64) -> Spot {
        let (x, y) = self.m();
        Spot::from_m(x + maths::cos(angle) * metres, y + maths::sin(angle) * metres)
    }
    /// Twice the area of the triangle a-b-self, above nought when it turns left. Exact.
    pub fn side(self, a: Spot, b: Spot) -> i128 {
        (b.x as i128 - a.x as i128) * (self.y as i128 - a.y as i128)
            - (b.y as i128 - a.y as i128) * (self.x as i128 - a.x as i128)
    }
}

/// A box that holds something, for finding it quickly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Bounds { pub lo: Spot, pub hi: Spot }

impl Bounds {
    pub const EMPTY: Bounds = Bounds { lo: Spot::new(i32::MAX, i32::MAX), hi: Spot::new(i32::MIN, i32::MIN) };
    pub fn of(spots: &[Spot]) -> Self {
        spots.iter().fold(Self::EMPTY, |b, s| b.with(*s))
    }
    pub fn with(self, s: Spot) -> Self {
        Bounds {
            lo: Spot::new(self.lo.x.min(s.x), self.lo.y.min(s.y)),
            hi: Spot::new(self.hi.x.max(s.x), self.hi.y.max(s.y)),
        }
    }
    pub fn holds(&self, s: Spot) -> bool {
        s.x >= self.lo.x && s.x <= self.hi.x && s.y >= self.lo.y && s.y <= self.hi.y
    }
    pub fn meets(&self, o: &Bounds) -> bool {
        self.lo.x <= o.hi.x && o.lo.x <= self.hi.x && self.lo.y <= o.hi.y && o.lo.y <= self.hi.y
    }
    pub fn grown(self, metres: f64) -> Bounds {
        let d = libm::ceil(metres * CM_IN_M) as i32;
        Bounds {
            lo: Spot::new(self.lo.x.saturating_sub(d), self.lo.y.saturating_sub(d)),
            hi: Spot::new(self.hi.x.saturating_add(d), self.hi.y.saturating_add(d)),
        }
    }
}

/// An outline: its corners in order, turning left, the last joined to the first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ring(pub Vec<Spot>);

impl Ring {
    /// A rectangle round a middle, turned by an angle. Metres.
    pub fn rectangle(middle: Spot, along: f64, across: f64, angle: f64) -> Ring {
        let (c, s) = (maths::cos(angle), maths::sin(angle));
        let (mx, my) = middle.m();
        let at = |u: f64, v: f64| Spot::from_m(mx + u * c - v * s, my + u * s + v * c);
        let (a, b) = (along / 2.0, across / 2.0);
        Ring(vec![at(-a, -b), at(a, -b), at(a, b), at(-a, b)])
    }
    /// Twice the area in square centimetres; above nought when it turns left. Exact.
    pub fn twice_area(&self) -> i128 {
        let p = &self.0;
        let mut sum = 0i128;
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            sum += a.x as i128 * b.y as i128 - b.x as i128 * a.y as i128;
        }
        sum
    }
    pub fn area_m2(&self) -> f64 {
        self.twice_area().unsigned_abs() as f64 / 2.0 / (CM_IN_M * CM_IN_M)
    }
    pub fn bounds(&self) -> Bounds { Bounds::of(&self.0) }
    pub fn middle(&self) -> Spot {
        let n = self.0.len().max(1) as i64;
        let (x, y) = self.0.iter().fold((0i64, 0i64), |(x, y), s| (x + s.x as i64, y + s.y as i64));
        Spot::new((x / n) as i32, (y / n) as i32)
    }
    pub fn holds(&self, s: Spot) -> bool {
        let Some(mut a) = self.0.last().copied() else { return false };
        let mut inside = false;
        for b in self.0.iter().copied() {
            if (a.y > s.y) != (b.y > s.y) {
                let left = s.side(a, b);
                if (b.y > a.y) == (left > 0) { inside = !inside; }
            }
            a = b;
        }
        inside
    }
    pub fn round_m(&self) -> f64 {
        (0..self.0.len()).map(|i| self.0[i].far(self.0[(i + 1) % self.0.len()])).sum()
    }
    /// Do two outlines share any ground?
    pub fn overlaps(&self, o: &Ring) -> bool {
        if self.0.len() < 3 || o.0.len() < 3 || !self.bounds().meets(&o.bounds()) { return false; }
        for i in 0..self.0.len() {
            let (a, b) = (self.0[i], self.0[(i + 1) % self.0.len()]);
            for j in 0..o.0.len() {
                if cross(a, b, o.0[j], o.0[(j + 1) % o.0.len()]) { return true; }
            }
        }
        self.holds(o.0[0]) || o.holds(self.0[0])
    }
    /// Cuts an outline in two along the endless straight line through a and b. The
    /// first part lies to the left of it. Meant for outlines without deep bays.
    pub fn cut(&self, a: Spot, b: Spot) -> (Ring, Ring) {
        let (mut left, mut right) = (Vec::new(), Vec::new());
        for i in 0..self.0.len() {
            let (p, q) = (self.0[i], self.0[(i + 1) % self.0.len()]);
            let (sp, sq) = (p.side(a, b), q.side(a, b));
            if sp >= 0 { left.push(p); }
            if sp <= 0 { right.push(p); }
            if (sp > 0 && sq < 0) || (sp < 0 && sq > 0) {
                let t = sp.unsigned_abs() as f64 / (sp.unsigned_abs() + sq.unsigned_abs()) as f64;
                let m = p.toward(q, t);
                left.push(m);
                right.push(m);
            }
        }
        (Ring(left), Ring(right))
    }
}

/// Do two stretches cross or touch?
pub fn cross(a: Spot, b: Spot, c: Spot, d: Spot) -> bool {
    let (s1, s2) = (c.side(a, b).signum(), d.side(a, b).signum());
    let (s3, s4) = (a.side(c, d).signum(), b.side(c, d).signum());
    if s1 != s2 && s3 != s4 { return true; }
    let on = |p: Spot, a: Spot, b: Spot| p.side(a, b) == 0 && Bounds::of(&[a, b]).holds(p);
    on(c, a, b) || on(d, a, b) || on(a, c, d) || on(b, c, d)
}

/// A line over the ground: a street, a stream, a railway.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line(pub Vec<Spot>);

impl Line {
    pub fn length_m(&self) -> f64 { self.0.windows(2).map(|w| w[0].far(w[1])).sum() }
    pub fn bounds(&self) -> Bounds { Bounds::of(&self.0) }
    /// The spot so many metres along, and the direction there.
    pub fn at(&self, metres: f64) -> Option<(Spot, f64)> {
        let mut left = metres.max(0.0);
        let mut last = None;
        // Which way it goes is asked only of the stretch that was meant.
        let angle = |w: &[Spot]| maths::atan2(w[1].y as f64 - w[0].y as f64, w[1].x as f64 - w[0].x as f64);
        for w in self.0.windows(2) {
            let d = w[0].far(w[1]);
            if d <= 0.0 { continue; }
            if left <= d { return Some((w[0].toward(w[1], left / d), angle(w))); }
            left -= d;
            last = Some(w);
        }
        last.map(|w| (w[1], angle(w)))
    }
    /// The nearest spot on the line, how far along it lies and how far away.
    pub fn nearest(&self, s: Spot) -> Option<(Spot, f64, f64)> { self.nearest_within(s, f64::INFINITY) }

    /// The same, or None where the whole line lies farther away than so many metres.
    pub fn nearest_within(&self, s: Spot, most_m: f64) -> Option<(Spot, f64, f64)> {
        let mut near = Near::to(s, most_m);
        near.look_at(&self.0, 0);
        // How far along is asked only of the one that was found.
        near.best.map(|(at, t, q, far)| {
            let along = self.0.windows(2).take(at).fold(0.0, |along, w| along + long_m(w));
            (q, along + long_m(&self.0[at..at + 2]) * t, far)
        })
    }
    /// The strip of ground this wide along the line.
    pub fn strip(&self, wide_m: f64) -> Ring {
        let n = self.0.len();
        if n < 2 { return Ring::default(); }
        let (mut left, mut right) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for i in 0..n {
            let (a, b) = (self.0[i.saturating_sub(1)], self.0[(i + 1).min(n - 1)]);
            let angle = maths::atan2(b.y as f64 - a.y as f64, b.x as f64 - a.x as f64);
            left.push(self.0[i].step(angle + maths::PI / 2.0, wide_m / 2.0));
            right.push(self.0[i].step(angle - maths::PI / 2.0, wide_m / 2.0));
        }
        left.reverse();
        right.extend(left);
        Ring(right)
    }
}

/// The length of one stretch, as [`Line::nearest`] adds them up.
fn long_m(w: &[Spot]) -> f64 {
    let ((ax, ay), (bx, by)) = (w[0].m(), w[1].m());
    maths::sqrt((bx - ax) * (bx - ax) + (by - ay) * (by - ay))
}

/// Looking for the spot of a line that is nearest to another spot.
struct Near {
    s: Spot,
    most_m: f64,
    /// The stretch, the share of it, the spot, and how far away.
    best: Option<(usize, f64, Spot, f64)>,
    /// What lies in a box farther away than this, in square centimetres, is left out.
    most: f64,
}

impl Near {
    fn to(s: Spot, most_m: f64) -> Near { Near { s, most_m, best: None, most: Self::shade(most_m) } }

    /// A shade more than so many metres, so that no rounding can lose what was looked for.
    fn shade(far_m: f64) -> f64 { far_m * far_m * (CM_IN_M * CM_IN_M) * (1.0 + 1.0e-9) + 1.0 }

    /// Stretches that follow one another, the first of them being the `first` of the line.
    fn look_at(&mut self, line: &[Spot], first: usize) {
        let s = self.s;
        let (px, py) = s.m();
        for (i, w) in line.windows(2).enumerate() {
            let apart = |p: i32, a: i32, b: i32| (a.min(b) as i64 - p as i64).max(p as i64 - a.max(b) as i64).max(0) as f64;
            let (x, y) = (apart(s.x, w[0].x, w[1].x), apart(s.y, w[0].y, w[1].y));
            if x * x + y * y > self.most { continue; }
            let ((ax, ay), (bx, by)) = (w[0].m(), w[1].m());
            let (dx, dy) = (bx - ax, by - ay);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 { (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let q = w[0].toward(w[1], t);
            let far = q.far(s);
            if far <= self.most_m && self.best.is_none_or(|b| far < b.3) {
                self.best = Some((first + i, t, q, far));
                self.most = Self::shade(far);
            }
        }
    }
}

/// A line that is asked about many times, with a box round every sixteen of its stretches.
pub struct Boxed<'a> { line: &'a [Spot], boxes: Vec<Bounds>, along: std::cell::OnceCell<Vec<f64>> }

impl<'a> Boxed<'a> {
    const MANY: usize = 16;

    pub fn of(line: &'a Line) -> Boxed<'a> {
        let line = line.0.as_slice();
        let boxes = (0..line.len().saturating_sub(1)).step_by(Self::MANY).map(|n| Bounds::of(&line[n..(n + Self::MANY + 1).min(line.len())])).collect();
        Boxed { line, boxes, along: Default::default() }
    }

    fn away(b: &Bounds, s: Spot) -> f64 {
        let apart = |p: i32, lo: i32, hi: i32| (lo as i64 - p as i64).max(p as i64 - hi as i64).max(0) as f64;
        let (x, y) = (apart(s.x, b.lo.x, b.hi.x), apart(s.y, b.lo.y, b.hi.y));
        x * x + y * y
    }

    /// Metres that lie at least between the line and a spot.
    pub fn at_least(&self, s: Spot) -> f64 {
        maths::sqrt(self.boxes.iter().map(|b| Self::away(b, s)).fold(f64::INFINITY, f64::min)) / CM_IN_M
    }

    /// As [`Line::nearest_within`].
    pub fn nearest_within(&self, s: Spot, most_m: f64) -> Option<(Spot, f64, f64)> {
        let mut near = Near::to(s, most_m);
        for (n, b) in self.boxes.iter().enumerate() {
            if Self::away(b, s) > near.most { continue; }
            let from = n * Self::MANY;
            near.look_at(&self.line[from..(from + Self::MANY + 1).min(self.line.len())], from);
        }
        near.best.map(|(at, t, q, far)| {
            let along = self.along.get_or_init(|| {
                let mut sum = 0.0;
                let before = |w: &[Spot]| {
                    let along = sum;
                    sum += long_m(w);
                    along
                };
                self.line.windows(2).map(before).collect()
            });
            (q, along[at] + long_m(&self.line[at..at + 2]) * t, far)
        })
    }

    /// The boxes that meet another, in order, each with the stretches that lie in it.
    pub fn meeting(&self, other: Bounds) -> Vec<(Bounds, std::ops::Range<usize>)> {
        let last = self.line.len().saturating_sub(1);
        self.boxes.iter().enumerate().filter(|(_, b)| b.meets(&other)).map(|(n, b)| (*b, n * Self::MANY..((n + 1) * Self::MANY).min(last))).collect()
    }
}
