//! Strewing points over the ball and joining them.
//!
//! *Strewing.* The ball is parted into cells of one size, in belts, and one point falls
//! anywhere in each. That is even in number and has no pattern, but some points nearly
//! touch. So they push each other away a few times, until each has room.
//!
//! *Joining.* Points are kept on whole numbers, 2²⁴ to the planet's radius, which an
//! `f32` holds exactly. The net is the skin that a cloth drawn tight round those points
//! would take: every flat piece of it is a triangle with no other point outside it. For
//! points on a ball that is the Delaunay net, and here it is worked out in whole numbers
//! without any rounding, so no machine can see it differently. Each point finds its own
//! ring of neighbours by itself, and rings found apart agree because the question asked
//! of any four points has one answer.

use super::arrow::*;
use crate::{Net, Way};
use base::{Chance, maths};
use rayon::prelude::*;

/// Whole numbers to the planet's radius.
const FINE: f64 = 16_777_216.0;
/// How many points one thread takes at a time. Has no say in the result.
pub(crate) const LOT: usize = 4096;
/// Rounds of pushing. After six the closest pair stands at about two thirds of the usual.
const ROUNDS: usize = 6;

/// The cells: belts from south to north, each parted into about square pieces.
pub(super) struct Belts {
    count: usize,
    /// Radians from one edge of a belt to the other.
    tall: f64,
    wide: Vec<u32>,
    /// The first cell of each belt, and one more.
    first: Vec<u32>,
    /// Cosine of latitude at the edge of a belt nearer its pole.
    narrow: Vec<f64>,
}

impl Belts {
    fn for_points(points: f64) -> Belts {
        let side = (4.0 * maths::PI / points.max(16.0)).sqrt();
        let count = ((maths::PI / side + 0.5) as usize).max(4);
        let tall = maths::PI / count as f64;
        let (mut wide, mut first, mut narrow) = (Vec::with_capacity(count), vec![0u32], Vec::with_capacity(count));
        for b in 0..count {
            let (south, north) = (b as f64 * tall - maths::PI / 2.0, (b + 1) as f64 * tall - maths::PI / 2.0);
            let w = ((maths::TAU * maths::cos((south + north) / 2.0) / tall + 0.5) as u32).max(3);
            wide.push(w);
            first.push(first[b] + w);
            narrow.push(maths::cos(south).min(maths::cos(north)).max(0.0));
        }
        Belts { count, tall, wide, first, narrow }
    }

    fn cells(&self) -> usize { self.first[self.count] as usize }

    /// The belt of a point, and how far round it lies, 0 to 1.
    fn home(&self, p: Arrow) -> (usize, f64) {
        let lat = maths::asin(p[2] / long(p));
        let b = (((lat + maths::PI / 2.0) / self.tall) as usize).min(self.count - 1);
        let turn = (maths::atan2(p[1], p[0]) / maths::TAU + 0.5).clamp(0.0, 1.0 - 1e-15);
        (b, turn)
    }

    fn cell(&self, (b, turn): (usize, f64)) -> u32 {
        self.first[b] + ((turn * self.wide[b] as f64) as u32).min(self.wide[b] - 1)
    }

    /// Runs of cells that together hold everything within `belts` belts' height of a
    /// place, and somewhat more.
    fn near(&self, (b, turn): (usize, f64), belts: usize, mut each: impl FnMut(usize, usize)) {
        let half = maths::sin((belts as f64 * self.tall / 2.0).min(maths::PI / 2.0));
        for c in b.saturating_sub(belts)..=(b + belts).min(self.count - 1) {
            let (first, wide) = (self.first[c] as i64, self.wide[c] as i64);
            // Two places on these belts that far apart differ in longitude by twice the
            // arcsine of this at the most. The series lies a little above the arcsine.
            let s = half / self.narrow[b].min(self.narrow[c]).max(1e-12);
            if s < 0.7 {
                let reach = 2.0 * s * (1.0 + 0.25 * s * s) / maths::TAU * wide as f64;
                let at = turn * wide as f64;
                let (from, to) = ((at - reach).floor() as i64, (at + reach).floor() as i64);
                if to - from + 1 < wide {
                    let mut run = |a: i64, z: i64| each((first + a) as usize, (first + z) as usize);
                    if from < 0 {
                        run(from + wide, wide);
                        run(0, to + 1);
                    } else if to >= wide {
                        run(from, wide);
                        run(0, to - wide + 1);
                    } else {
                        run(from, to + 1);
                    }
                    continue;
                }
            }
            each(first as usize, (first + wide) as usize);
        }
    }
}

/// Points in the order of their cells.
struct Sorted {
    at: Vec<Arrow>,
    home: Vec<(usize, f64)>,
    /// Where each cell begins, and one more.
    starts: Vec<u32>,
}

fn sort(belts: &Belts, points: Vec<Arrow>) -> Sorted {
    let homes: Vec<(usize, f64)> = points.par_iter().with_min_len(LOT).map(|p| belts.home(*p)).collect();
    let cells: Vec<u32> = homes.par_iter().with_min_len(LOT).map(|h| belts.cell(*h)).collect();
    let mut starts = vec![0u32; belts.cells() + 1];
    for c in &cells { starts[*c as usize + 1] += 1; }
    for c in 0..belts.cells() { starts[c + 1] += starts[c]; }
    let mut next = starts.clone();
    let mut at = vec![[0.0; 3]; points.len()];
    let mut home = vec![(0, 0.0); points.len()];
    for (i, c) in cells.iter().enumerate() {
        let slot = &mut next[*c as usize];
        at[*slot as usize] = points[i];
        home[*slot as usize] = homes[i];
        *slot += 1;
    }
    Sorted { at, home, starts }
}

/// Strews and joins. See the top of the file.
pub(super) fn strew(radius_km: f64, spacing_km: f64, chance: Chance) -> Net {
    // Each point of an even net of triangles has this share of the square on a side.
    let spacing = (spacing_km / radius_km).clamp(1e-4, 0.5);
    let belts = Belts::for_points(4.0 * maths::PI / (spacing * spacing * 3f64.sqrt() / 2.0));
    let chance = chance.why("strew");

    let mut points: Vec<Arrow> = Vec::with_capacity(belts.cells());
    (0..belts.count)
        .into_par_iter()
        .map(|b| {
            let south = maths::sin(b as f64 * belts.tall - maths::PI / 2.0);
            let north = maths::sin((b + 1) as f64 * belts.tall - maths::PI / 2.0);
            let wide = belts.wide[b];
            (0..wide)
                .map(|i| {
                    let luck = chance.nth((belts.first[b] + i) as i64);
                    let z = luck.nth(0).between(south, north).clamp(-1.0, 1.0);
                    let lon = ((i as f64 + luck.nth(1).unit()) / wide as f64 - 0.5) * maths::TAU;
                    let c = (1.0 - z * z).max(0.0).sqrt();
                    [c * maths::cos(lon), c * maths::sin(lon), z]
                })
                .collect::<Vec<Arrow>>()
        })
        .collect::<Vec<_>>()
        .into_iter()
        .for_each(|belt| points.extend(belt));

    // Each pushes the others within one and a half spacings, the harder the nearer.
    let reach = 1.5 * spacing;
    for _ in 0..ROUNDS {
        let s = sort(&belts, points);
        points = (0..s.at.len())
            .into_par_iter()
            .with_min_len(LOT)
            .map(|i| {
                let me = s.at[i];
                let mut push = [0.0; 3];
                belts.near(s.home[i], 2, |from, to| {
                    let (a, z) = (s.starts[from] as usize, s.starts[to] as usize);
                    for (j, other) in s.at[a..z].iter().enumerate() {
                        if a + j == i { continue; }
                        let d = sub(me, *other);
                        let d2 = dot(d, d);
                        if d2 < reach * reach && d2 > 0.0 {
                            let l = d2.sqrt();
                            push = add(push, times(d, (1.0 - l / reach) / l));
                        }
                    }
                });
                unit(add(me, times(along_ground(me, push), 0.3 * spacing)))
            })
            .collect();
    }

    // On to whole numbers, and into the order they keep for good: belt by belt, so that
    // what lies near on the ball lies near in memory.
    let s = sort(&belts, points);
    let whole: Vec<[i32; 3]> = s
        .at
        .par_iter()
        .with_min_len(LOT)
        .map(|p| {
            let u = unit(*p);
            let on = |x: f64| (x * FINE + if x < 0.0 { -0.5 } else { 0.5 }) as i32;
            [on(u[0]), on(u[1]), on(u[2])]
        })
        .collect();
    join(&belts, &s, &whole, radius_km)
}

struct Lot { counts: Vec<u32>, links: Vec<u32>, areas: Vec<f32> }

fn join(belts: &Belts, s: &Sorted, whole: &[[i32; 3]], radius_km: f64) -> Net {
    let n = whole.len();
    let lots: Vec<Lot> = (0..n.div_ceil(LOT))
        .into_par_iter()
        .map(|lot| {
            let mut out = Lot { counts: Vec::with_capacity(LOT), links: Vec::with_capacity(LOT * 7), areas: Vec::with_capacity(LOT) };
            let mut bench = Bench::default();
            for p in lot * LOT..((lot + 1) * LOT).min(n) {
                let mut belts_far = 2;
                loop {
                    bench.fill(p, whole, s, belts, belts_far);
                    let half = belts_far as f64 * belts.tall / 2.0 * 0.999;
                    let everything = belts_far >= belts.count;
                    if bench.ring(p, if half < 1.5 { maths::cos(half) } else { 0.0 }, everything) { break; }
                    // A gap in the points so wide that somebody further off might count.
                    belts_far += 1;
                    if belts_far > belts.count { break; }
                }
                out.counts.push(bench.ring.len() as u32);
                out.links.extend(bench.ring.iter().map(|i| bench.ids[*i]));
                out.areas.push((bench.area() * radius_km * radius_km) as f32);
            }
            out
        })
        .collect();

    let mut net = Net {
        points: whole.par_iter().with_min_len(LOT).map(|w| Way([w[0] as f32 / FINE as f32, w[1] as f32 / FINE as f32, w[2] as f32 / FINE as f32])).collect(),
        starts: Vec::with_capacity(n + 1),
        links: Vec::with_capacity(lots.iter().map(|l| l.links.len()).sum()),
        area_km2: Vec::with_capacity(n),
    };
    net.starts.push(0);
    let mut at = 0u32;
    for lot in lots {
        for c in lot.counts {
            at += c;
            net.starts.push(at);
        }
        net.links.extend(lot.links);
        net.area_km2.extend(lot.areas);
    }
    net
}

/// Working room for one point and those round it.
#[derive(Default)]
struct Bench {
    me: [i64; 3],
    ids: Vec<u32>,
    /// The others as seen from this point.
    off: Vec<[i64; 3]>,
    /// Places in `ids`, in order round the point, turning left.
    ring: Vec<usize>,
    mids: Vec<Arrow>,
}

#[inline]
fn cross_whole(a: [i64; 3], b: [i64; 3]) -> [i64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
#[inline]
fn dot_whole(a: [i64; 3], b: [i64; 3]) -> i128 {
    a[0] as i128 * b[0] as i128 + a[1] as i128 * b[1] as i128 + a[2] as i128 * b[2] as i128
}

impl Bench {
    fn fill(&mut self, p: usize, whole: &[[i32; 3]], s: &Sorted, belts: &Belts, far: usize) {
        self.ids.clear();
        self.off.clear();
        let me = whole[p];
        self.me = [me[0] as i64, me[1] as i64, me[2] as i64];
        belts.near(s.home[p], far, |from, to| {
            for q in s.starts[from] as usize..s.starts[to] as usize {
                if q != p {
                    let w = whole[q];
                    self.ids.push(q as u32);
                    self.off.push([(w[0] - me[0]) as i64, (w[1] - me[1]) as i64, (w[2] - me[2]) as i64]);
                }
            }
        });
    }

    /// Finds the ring of neighbours: from one, the next to the left is the point that
    /// leaves nobody outside the flat piece through the three. False when a circle
    /// reaches beyond what was gathered, unless that was everything.
    fn ring(&mut self, p: usize, least_cos: f64, everything: bool) -> bool {
        self.ring.clear();
        // The nearest point of all is always a neighbour.
        let Some(start) = (0..self.ids.len()).min_by_key(|i| (dot_whole(self.off[*i], self.off[*i]), self.ids[*i])) else {
            return everything;
        };
        let mut q = start;
        loop {
            self.ring.push(q);
            let Some(r) = self.next(p, q) else {
                if everything { return true; }
                return false;
            };
            if !everything && !self.within(q, r, least_cos) { return false; }
            // Back at the beginning, or, had the first been no neighbour after all, at
            // the first that was.
            if let Some(i) = self.ring.iter().position(|x| *x == r) {
                self.ring.drain(..i);
                return true;
            }
            q = r;
        }
    }

    fn next(&self, p: usize, q: usize) -> Option<usize> {
        let dq = self.off[q];
        let left = cross_whole(self.me, dq);
        let mut best: Option<(usize, [i64; 3])> = None;
        for (i, d) in self.off.iter().enumerate() {
            if i == q || dot_whole(left, *d) <= 0 { continue; }
            let better = match &best {
                None => true,
                Some((b, out)) => {
                    let side = dot_whole(*out, *d);
                    side > 0 || side == 0 && self.settles(p, q, *b, i)
                }
            };
            if better { best = Some((i, cross_whole(dq, *d))); }
        }
        best.map(|b| b.0)
    }

    /// Four points on one circle could be parted in two ways. The point with the lowest
    /// number decides: the parting line starts from it. So all four agree. True when
    /// `new` is to take the place of `old`.
    fn settles(&self, p: usize, q: usize, old: usize, new: usize) -> bool {
        let id = |i: usize| self.ids[i] as usize;
        let lowest = p.min(id(q)).min(id(old)).min(id(new));
        // Is the new one met before the old when turning left from q?
        let before = dot_whole(cross_whole(self.off[new], self.off[old]), self.me) > 0;
        if lowest == p { before } else if lowest == id(q) { !before } else { lowest == id(new) }
    }

    /// Is the circle through this point, q and r small enough to have been searched?
    fn within(&self, q: usize, r: usize, least_cos: f64) -> bool {
        let out = cross_whole(self.off[q], self.off[r]);
        let (o, m) = (out.map(|x| x as f64), self.me.map(|x| x as f64));
        let d = dot(o, m);
        d > 0.0 && d * d >= least_cos * least_cos * dot(o, o) * dot(m, m)
    }

    /// The area nearer to this point than to any other, on a ball of radius 1.
    fn area(&mut self) -> f64 {
        let m = unit(self.me.map(|x| x as f64));
        self.mids.clear();
        for (i, q) in self.ring.iter().enumerate() {
            let r = self.ring[(i + 1) % self.ring.len()];
            // The middle of the circle through three points lies square over their plane.
            let out = cross_whole(self.off[*q], self.off[r]).map(|x| x as f64);
            let d = dot(out, m);
            if d.abs() > 0.0 { self.mids.push(sub(times(out, 1.0 / d), m)); }
        }
        let k = self.mids.len();
        let twice: f64 = (0..k).map(|i| dot(m, cross(self.mids[i], self.mids[(i + 1) % k]))).sum();
        twice / 2.0
    }
}

/// A point near a direction, from nothing but how the points are ordered: so many lie
/// south of it, and so many from there round its belt.
pub(super) fn guess(net: &Net, to: Arrow) -> usize {
    let n = net.points.len();
    let u = unit(to);
    let last = n as i64 - 1;
    let first = ((n as f64 * (1.0 + u[2]) / 2.0) as i64).clamp(0, last);
    let there = of(net.points[first as usize]);
    let mut turn = maths::atan2(u[1], u[0]) - maths::atan2(there[1], there[0]);
    if turn > maths::PI { turn -= maths::TAU; }
    if turn < -maths::PI { turn += maths::TAU; }
    let side = (4.0 * maths::PI / n as f64).sqrt();
    let along = turn * (1.0 - u[2] * u[2]).max(0.0).sqrt() / side;
    (first + along as i64).clamp(0, last) as usize
}
