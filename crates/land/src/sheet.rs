//! A piece of the planet laid flat, and its net made finer.
//!
//! Each round puts a new point on every side of every triangle, so one triangle becomes
//! four and the distance between points is halved. The planet's own points keep their
//! place and height. What is new follows four rules:
//!
//! * **Water still runs downhill.** The planet says where a drop goes from each of its
//!   points. A new point on such a fall line lies between the two in height, never above
//!   the upper or below the lower one. So every valley the planet cut is still a valley.
//! * **Hills are round, valleys are not.** Elsewhere a new point follows the lean of the
//!   land on both sides and not the straight line between.
//! * **Small hills follow rock and slope.** Hard bare rock on a steep slope is rough; clay
//!   under deep cover on a plain is smooth.
//! * **Chance goes by the point.** A new point is known by the two it lies between, and so
//!   back to the planet's own points. Two regions that overlap get the same hills.
//!
//! New points also lie a little to one side, most of all along a river on soft flat
//! ground, which is how rivers come to wind and why no row of points can be seen.

use crate::Finder;
use crate::finder::{lean, side_cm};
use crate::given::*;
use crate::shapes::{self, halfway, turn};
use base::*;
use facts::Catalogue;
use planet::{Net, Planet, Region, Water};
use rayon::prelude::*;

pub(crate) const NONE: u32 = u32::MAX;

/// The least fall between two points on a fall line, in metres. The planet's flats are
/// level; a drop still has to know which way to go.
const LEAST_FALL_M: f64 = 0.001;

#[derive(Default)]
pub(crate) struct Sheet {
    /// What a point is known by, on any region of this planet.
    pub key: Vec<Key>,
    pub at: Vec<Spot>,
    pub height: Vec<f64>,
    pub rock: Vec<RockId>,
    pub cover: Vec<f32>,
    pub soil: Vec<f32>,
    pub damp: Vec<f32>,
    /// `Dry`, `Sea` or `Lake`. Ice is ground here.
    pub water: Vec<Water>,
    /// Cubic metres a second leaving the point along `down`. Nought off the fall lines.
    pub flow: Vec<f32>,
    /// The next point along the planet's fall line. [`NONE`] off them and at their ends.
    pub down: Vec<u32>,
    /// Points of the planet at which a fall line ends or leaves the sheet: water can go
    /// from here without filling anything.
    pub ends: Vec<bool>,
    /// The planet's point whose sky this point has.
    pub sky: Vec<u32>,
    pub triangles: Vec<[u32; 3]>,
    /// Level of each of the planet's lakes.
    pub lakes: Vec<f64>,
}

/// A new point between two others.
struct Mid {
    key: Key,
    at: Spot,
    height: f64,
    rock: RockId,
    cover: f32,
    soil: f32,
    damp: f32,
    water: Water,
    flow: f32,
    sky: u32,
}

/// The points of a net that lie in a region or near it, and where.
pub(crate) fn choose(net: &Net, region: &Region, radius_km: f64, beyond_m: f64) -> Vec<(u32, Spot)> {
    let outline = &region.outline;
    if outline.0.len() < 3 { return Vec::new(); }
    let near = outline.bounds().grown(beyond_m);
    let corners = [near.lo, near.hi, Spot::new(near.lo.x, near.hi.y), Spot::new(near.hi.x, near.lo.y)];
    let far_km = corners.iter().map(|c| c.far(Spot::default()) / 1000.0).fold(0.0, f64::max);
    // Laying flat stretches a little, so look a little further than need be.
    let angle = far_km / radius_km.max(1.0) * 1.25;
    let least = if angle < maths::PI { maths::cos(angle) } else { -1.0 };
    let middle = region.middle.way().0;
    (0..net.points.len())
        .into_par_iter()
        .filter_map(|p| {
            let way = net.points[p];
            let dot: f64 = (0..3).map(|i| way.0[i] as f64 * middle[i] as f64).sum();
            if dot < least { return None; }
            let at = region.to_spot(way, radius_km)?;
            if !near.holds(at) { return None; }
            (outline.holds(at) || shapes::off_edge_m(outline, at) <= beyond_m).then_some((p as u32, at))
        })
        .collect()
}

/// The triangles between chosen points, turning left, by their places in the choice.
pub(crate) fn join(net: &Net, chosen: &[(u32, Spot)]) -> Vec<[u32; 3]> {
    let mut mine = vec![NONE; net.points.len()];
    for (i, (p, _)) in chosen.iter().enumerate() { mine[*p as usize] = i as u32; }
    let mine = &mine;
    chosen
        .par_iter()
        .enumerate()
        .flat_map_iter(|(i, &(p, at))| {
            let ring = net.around(p as usize);
            (0..ring.len()).filter_map(move |k| {
                // Each triangle is taken once, at the first of its three points.
                let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
                if a <= p || b <= p || a == b { return None; }
                let (ia, ib) = (mine[a as usize], mine[b as usize]);
                if ia == NONE || ib == NONE || !net.around(a as usize).contains(&b) { return None; }
                let side = turn(at, chosen[ia as usize].1, chosen[ib as usize].1);
                match side.signum() {
                    1 => Some([i as u32, ia, ib]),
                    -1 => Some([i as u32, ib, ia]),
                    _ => None,
                }
            })
        })
        .collect()
}

impl Sheet {
    /// The planet's own points round a region, laid flat.
    pub fn lay(planet: &Planet, region: &Region) -> Sheet {
        let (net, skin) = (&planet.net, &planet.skin);
        let chosen = choose(net, region, planet.settings.radius_km, BEYOND_KM.value * 1000.0);
        let mut mine = vec![NONE; net.points.len()];
        for (i, (p, _)) in chosen.iter().enumerate() { mine[*p as usize] = i as u32; }
        let of_planet = key_of("ground").and(planet.settings.seed);
        let mut s = Sheet { triangles: join(net, &chosen), lakes: planet.lakes.iter().map(|(_, l)| l.level_m as f64).collect(), ..Sheet::default() };
        for &(p, at) in &chosen {
            let p = p as usize;
            let water = match skin.water[p] {
                Water::Ice | Water::Dry => Water::Dry,
                Water::Lake(l) if l.index() >= s.lakes.len() => Water::Dry,
                w => w,
            };
            let level = s.level(water);
            let height = skin.height[p] as f64;
            s.key.push(of_planet.and(p as u64));
            s.at.push(at);
            // The bed of a lake or a sea lies under its surface.
            s.height.push(level.map_or(height, |l| height.min(l - 0.5)));
            s.rock.push(skin.rock[p]);
            s.cover.push(skin.cover_m[p]);
            s.soil.push(skin.soil[p]);
            s.damp.push(skin.wet[p]);
            s.water.push(water);
            s.flow.push(skin.flow[p]);
            let down = skin.down[p] as usize;
            s.down.push(if down == p || down >= mine.len() { NONE } else { mine[down] });
            s.sky.push(p as u32);
        }
        s.settle_falls();
        s.ends = s.down.iter().map(|d| *d == NONE).collect();
        s
    }

    /// The surface of a kind of water; None for dry ground.
    pub fn level(&self, water: Water) -> Option<f64> {
        match water {
            Water::Sea => Some(0.0),
            Water::Lake(l) => self.lakes.get(l.index()).copied(),
            Water::Dry | Water::Ice => None,
        }
    }
    pub fn is_wet(&self, v: usize) -> bool { self.water[v] != Water::Dry }
    /// Where a boat or a foot would stand: the water, or the ground.
    pub fn surface(&self, v: usize) -> f64 { self.level(self.water[v]).unwrap_or(self.height[v]) }
    /// Does a river run from this point to the next? Not through a lake or the sea, but
    /// out of a lake and into either.
    pub fn runs(&self, v: usize) -> bool {
        let d = self.down[v];
        d != NONE && self.flow[v] as f64 >= RIVER_FROM.value && !(self.is_wet(v) && self.is_wet(d as usize))
    }
    /// The mean distance between neighbours, in metres.
    pub fn side_m(&self) -> f64 { side_cm(&self.at, &self.triangles) as f64 / geo::CM_IN_M }

    /// Makes every fall line fall, from its end upward.
    fn settle_falls(&mut self) {
        let n = self.at.len();
        let mut starts = vec![0u32; n + 1];
        for d in &self.down { if *d != NONE { starts[*d as usize + 1] += 1; } }
        for i in 0..n { starts[i + 1] += starts[i]; }
        let mut next = starts.clone();
        let mut ups = vec![0u32; starts[n] as usize];
        for (v, d) in self.down.iter().enumerate() {
            if *d != NONE {
                let at = &mut next[*d as usize];
                ups[*at as usize] = v as u32;
                *at += 1;
            }
        }
        let mut line: Vec<u32> = (0..n as u32).filter(|v| self.down[*v as usize] == NONE).collect();
        let mut seen = vec![false; n];
        let mut i = 0;
        while i < line.len() {
            let d = line[i] as usize;
            i += 1;
            seen[d] = true;
            let least = self.surface(d) + LEAST_FALL_M;
            for k in starts[d]..starts[d + 1] {
                let u = ups[k as usize] as usize;
                if !self.is_wet(u) && self.height[u] < least { self.height[u] = least; }
                line.push(u as u32);
            }
        }
        // Falls that run in a circle end nowhere. A sound planet has none.
        for v in 0..n { if !seen[v] { self.down[v] = NONE; } }
    }

    /// How the land leans at each point: metres up for each metre east and north.
    fn leans(&self) -> Vec<[f64; 2]> {
        let mut sum = vec![[0.0f64; 3]; self.at.len()];
        for t in &self.triangles {
            let [a, b, c] = t.map(|c| self.at[c as usize]);
            let m2 = turn(a, b, c) as f64 / 20_000.0;
            let [x, y] = lean(&self.at, t, t.map(|c| self.height[c as usize]));
            for c in t {
                let s = &mut sum[*c as usize];
                s[0] += x * m2;
                s[1] += y * m2;
                s[2] += m2;
            }
        }
        sum.into_iter().map(|s| if s[2] > 0.0 { [s[0] / s[2], s[1] / s[2]] } else { [0.0, 0.0] }).collect()
    }

    /// One round: a new point on every side, four triangles for one.
    pub fn finer(&mut self, all: &Catalogue, chance: Chance) {
        let n = self.at.len();
        let leans = self.leans();
        // Every side by its two ends, with the places in the triangles where it is used.
        let mut sides: Vec<(u64, u32)> = self
            .triangles
            .par_iter()
            .enumerate()
            .flat_map_iter(|(t, &c)| {
                (0..3usize).map(move |k| {
                    let (a, b) = (c[k], c[(k + 1) % 3]);
                    (((a.min(b) as u64) << 32) | a.max(b) as u64, (t * 3 + k) as u32)
                })
            })
            .collect();
        sides.par_sort_unstable();
        let mut mid_of = vec![0u32; sides.len()];
        let mut ends: Vec<(u32, u32)> = Vec::with_capacity(sides.len() / 2 + n);
        let mut last = u64::MAX;
        for (side, slot) in &sides {
            if *side != last {
                ends.push(((*side >> 32) as u32, *side as u32));
                last = *side;
            }
            mid_of[*slot as usize] = ends.len() as u32 - 1;
        }
        drop(sides);

        let was: &Sheet = self;
        let mids: Vec<Mid> = ends.par_iter().map(|&(a, b)| was.between(a as usize, b as usize, &leans, all, chance)).collect();
        let mut at: Vec<Spot> = was.at.iter().copied().chain(mids.iter().map(|m| m.at)).collect();

        // A point moved to the side must not fold a triangle over or squeeze it thin.
        // Where one does, the points on that triangle go back to the middle of their sides.
        let mut straight = vec![false; mids.len()];
        loop {
            let bad: Vec<u32> = was
                .triangles
                .par_iter()
                .enumerate()
                .filter_map(|(t, c)| {
                    let whole = turn(at[c[0] as usize], at[c[1] as usize], at[c[2] as usize]);
                    let m = |k: usize| n as u32 + mid_of[t * 3 + k];
                    let thin = four(c, m(0), m(1), m(2))
                        .iter()
                        // An even quarter is the best there is; two fifths of that will do.
                        .any(|q| turn(at[q[0] as usize], at[q[1] as usize], at[q[2] as usize]) * 10 < whole);
                    thin.then_some(t as u32)
                })
                .collect();
            let mut changed = false;
            for t in bad {
                for k in 0..3 {
                    let m = mid_of[t as usize * 3 + k] as usize;
                    if !straight[m] {
                        straight[m] = true;
                        changed = true;
                        let (a, b) = ends[m];
                        at[n + m] = halfway(at[a as usize], at[b as usize]);
                    }
                }
            }
            if !changed { break; }
        }

        // Fall lines now go by way of the new points.
        let mut down = was.down.clone();
        down.resize(n + mids.len(), NONE);
        for (i, &(a, b)) in ends.iter().enumerate() {
            let m = (n + i) as u32;
            if was.down[a as usize] == b {
                down[a as usize] = m;
                down[n + i] = b;
            } else if was.down[b as usize] == a {
                down[b as usize] = m;
                down[n + i] = a;
            }
        }
        let triangles: Vec<[u32; 3]> = was
            .triangles
            .par_iter()
            .enumerate()
            .flat_map_iter(|(t, c)| {
                let m = |k: usize| n as u32 + mid_of[t * 3 + k];
                four(c, m(0), m(1), m(2))
            })
            .collect();

        self.at = at;
        self.down = down;
        self.triangles = triangles;
        for m in mids {
            self.key.push(m.key);
            self.height.push(m.height);
            self.rock.push(m.rock);
            self.cover.push(m.cover);
            self.soil.push(m.soil);
            self.damp.push(m.damp);
            self.water.push(m.water);
            self.flow.push(m.flow);
            self.ends.push(false);
            self.sky.push(m.sky);
        }
    }

    fn between(&self, a: usize, b: usize, leans: &[[f64; 2]], all: &Catalogue, chance: Chance) -> Mid {
        let key = Key(self.key[a].0.min(self.key[b].0)).and(self.key[a].0.max(self.key[b].0));
        let luck = chance.who(key);
        let ((ax, ay), (bx, by)) = (self.at[a].m(), self.at[b].m());
        let (dx, dy) = (bx - ax, by - ay);
        let long = maths::hypot(dx, dy).max(0.01);

        // Which way a drop goes along this side, if it is a fall line.
        let falls = if self.down[a] == b as u32 {
            Some((a, b))
        } else if self.down[b] == a as u32 {
            Some((b, a))
        } else {
            None
        };
        let river = falls.is_some_and(|(up, _)| self.runs(up));
        let wears = |v: usize| all.rocks.get(self.rock[v]).map_or(1.0, |r| r.wears.max(0.0));
        let hard = 1.0 / (1.0 + (wears(a) + wears(b)) / 2.0);
        let cover = (self.cover[a] as f64 + self.cover[b] as f64) / 2.0;
        // Twenty metres of clay and gravel hide most of what the rock below does.
        let bare = 20.0 / (20.0 + cover.max(0.0));

        // Where
        let slope = (self.height[a] - self.height[b]).abs() / long;
        let (along, aside) = if river {
            let soft = 1.0 - hard * bare;
            let flat = 1.0 - maths::ease(0.002, FLOOR_SLOPE.value, slope);
            (0.0, 0.05 + SWING.value * soft * flat)
        } else {
            (0.10, 0.14)
        };
        let u = 0.5 + along * luck.why("along").between(-1.0, 1.0);
        let v = aside * luck.why("aside").between(-1.0, 1.0);
        let at = Spot::from_m(ax + dx * u - dy * v, ay + dy * u + dx * v);

        // How high, and whether it is under water
        let (height, water) = match falls {
            Some((up, down)) => {
                let share = luck.why("fall").between(0.35, 0.65);
                match (self.water[up], self.water[down]) {
                    (w, x) if w != Water::Dry && w == x => ((self.height[up] + self.height[down]) / 2.0, w),
                    _ => (maths::lerp(self.surface(up), self.surface(down), share), Water::Dry),
                }
            }
            None => self.height_between(a, b, [dx, dy], long, hard * bare, leans, luck),
        };

        let either = |why: &str| if luck.why(why).happens(0.5) { a } else { b };
        let from = falls.map_or(a, |f| f.0);
        Mid {
            key,
            at,
            height,
            // Where two rocks meet, each new point falls to one or the other. Halved again
            // and again, the line between them becomes as ragged as a real one, and no
            // piece is ever cut off from the rest.
            rock: if self.rock[a] == self.rock[b] { self.rock[a] } else { self.rock[either("rock")] },
            cover: (cover * (1.0 + 0.25 * luck.why("cover").between(-1.0, 1.0))).max(0.0) as f32,
            soil: ((self.soil[a] + self.soil[b]) / 2.0).clamp(0.0, 1.0),
            // A stream keeps the ground beside it as wet as the wetter end.
            damp: if river { self.damp[a].max(self.damp[b]) } else { (self.damp[a] + self.damp[b]) / 2.0 },
            water,
            flow: if falls.is_some() { self.flow[from] } else { 0.0 },
            sky: self.sky[either("sky")],
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn height_between(&self, a: usize, b: usize, d: [f64; 2], long: f64, rough: f64, leans: &[[f64; 2]], luck: Chance) -> (f64, Water) {
        let up = |v: usize| leans[v][0] * d[0] + leans[v][1] * d[1];
        let (ua, ub) = (up(a), up(b));
        // The curve that leaves both ends at the lean they have, at its middle. Held to a
        // part of what the lean itself would give, so that a cliff does not throw up a peak.
        let bend = (ua - ub) / 8.0;
        let most = (ua.abs() + ub.abs()) * 0.1;
        let steep = (maths::hypot(leans[a][0], leans[a][1]) + maths::hypot(leans[b][0], leans[b][1])) / 2.0;
        let hills = long * (ROUGH.value * rough * steep + UNEVEN.value) * luck.why("hill").bell().clamp(-2.0, 2.0);
        let h = (self.height[a] + self.height[b]) / 2.0 + bend.clamp(-most, most) + hills;
        match (self.level(self.water[a]), self.level(self.water[b])) {
            (None, None) => (h, Water::Dry),
            // Under one and the same water it stays under.
            (Some(l), Some(_)) if self.water[a] == self.water[b] => (h.min(l - 0.3), self.water[a]),
            // Between two waters there is always a bank.
            (Some(l), Some(m)) => (h.max(l.max(m) + 0.5), Water::Dry),
            (Some(l), None) => if h < l { (h.min(l - 0.05), self.water[a]) } else { (h.max(l + 0.05), Water::Dry) },
            (None, Some(l)) => if h < l { (h.min(l - 0.05), self.water[b]) } else { (h.max(l + 0.05), Water::Dry) },
        }
    }

    /// Puts points and triangles in an order in which neighbours lie near each other in
    /// the computer too, and triangles in the order the finder wants.
    pub fn arrange(&mut self, box_cm: i32) {
        let frame = Finder::frame(&self.at, box_cm);
        let mut order: Vec<(usize, Key, u32)> = (0..self.at.len() as u32)
            .into_par_iter()
            .map(|v| (frame.box_of(&self.at, &[v, v, v]), self.key[v as usize], v))
            .collect();
        order.par_sort_unstable();
        let mut now = vec![NONE; order.len()];
        for (i, o) in order.iter().enumerate() { now[o.2 as usize] = i as u32; }
        fn pick<T: Copy + Send + Sync>(from: &mut Vec<T>, order: &[(usize, Key, u32)]) {
            *from = order.par_iter().map(|o| from[o.2 as usize]).collect();
        }
        pick(&mut self.key, &order);
        pick(&mut self.at, &order);
        pick(&mut self.height, &order);
        pick(&mut self.rock, &order);
        pick(&mut self.cover, &order);
        pick(&mut self.soil, &order);
        pick(&mut self.damp, &order);
        pick(&mut self.water, &order);
        pick(&mut self.flow, &order);
        pick(&mut self.down, &order);
        pick(&mut self.ends, &order);
        pick(&mut self.sky, &order);
        for d in &mut self.down { if *d != NONE { *d = now[*d as usize]; } }
        let mut triangles = std::mem::take(&mut self.triangles);
        for t in &mut triangles {
            *t = t.map(|c| now[c as usize]);
            // The smallest corner first. Turning keeps the way round.
            while t[0] > t[1] || t[0] > t[2] { t.rotate_left(1); }
        }
        self.triangles = in_boxes(&self.at, triangles, box_cm);
    }
}

/// Triangles in the order a finder over these points wants.
pub(crate) fn in_boxes(points: &[Spot], mut triangles: Vec<[u32; 3]>, box_cm: i32) -> Vec<[u32; 3]> {
    let frame = Finder::frame(points, box_cm);
    triangles.par_sort_by_cached_key(|t| (frame.box_of(points, t), *t));
    triangles
}

/// The four triangles that one becomes, with a new point on each side.
fn four(c: &[u32; 3], ab: u32, bc: u32, ca: u32) -> [[u32; 3]; 4] {
    [[c[0], ab, ca], [ab, c[1], bc], [ca, bc, c[2]], [ab, bc, ca]]
}
