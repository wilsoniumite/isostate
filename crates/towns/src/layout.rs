//! Where a street goes.
//!
//! The high street is the old road, and the market place is where it widens. Lanes leave it a
//! little crooked, and follow a hedge where there is one. Rows and grids are straight, because
//! one owner lays them all out at once; curves and closes come when the houses have gardens and
//! people have wheels.
//!
//! Whatever the plan, a street keeps off water, walls and other streets' gardens, does not climb
//! if it can help it, and ends in the next street if it comes to one. Two streets side by side
//! lie as far apart as their plots are deep, so that every house has the ground that the books
//! say it has. That one rule makes the blocks of a town.

use crate::given::*;
use base::geo::Bounds;
use base::*;
use land::{Land, SiteUse, Street, StreetPlan, Wet};

/// A street that lies there already.
#[derive(Clone, Debug)]
pub(crate) struct Laid { pub line: Line, pub half_m: f64, pub deep_m: f64, pub around: Bounds }

impl Laid {
    pub fn new(line: Line, half_m: f64, deep_m: f64) -> Laid {
        let around = line.bounds();
        Laid { line, half_m, deep_m, around }
    }
    pub fn of(s: &Street) -> Laid { Laid::new(s.line.clone(), s.half_m as f64, s.deep_m as f64) }
    /// From the middle of its paving to the end of its plots.
    pub fn reach(&self) -> f64 { self.half_m + self.deep_m }
    /// The spot of its line nearest to one that lies on its paving or its plots. None for one
    /// that does not: beyond its two ends it has no plots.
    fn under(&self, s: Spot) -> Option<Spot> {
        let reach = self.reach();
        if !self.around.grown(reach).holds(s) { return None; }
        let (on, _, far) = self.line.nearest_within(s, reach)?;
        let p = &self.line.0;
        let n = p.len();
        let end = if on.far(p[0]) < 0.5 { Some((p[1], p[0])) } else if on.far(p[n - 1]) < 0.5 { Some((p[n - 2], p[n - 1])) } else { None };
        end.is_none_or(|(before, end)| far < 0.5 || far * maths::cos(angle_to(before, end) - angle_to(end, s)) < 1.0).then_some(on)
    }
}

/// The ground a new street has to fit into: the land, the streets that are there, outlines
/// that nobody has staked out yet and that are to be kept open all the same, and railways and
/// canals, which only a road crosses.
#[derive(Clone, Copy)]
pub(crate) struct Room<'a> { pub land: &'a Land, pub day: Day, pub laid: &'a [Laid], pub kept: &'a [Ring], pub barriers: &'a [Laid], pub near: Option<&'a Drawer> }

/// For finding the streets near a place among the thousands of a city.
#[derive(Default)]
pub(crate) struct Drawer { squares: std::collections::BTreeMap<(i32, i32), Vec<u32>> }

impl Drawer {
    /// Centimetres a side.
    const SIDE: i32 = 25_000;
    fn squares(b: &Bounds) -> impl Iterator<Item = (i32, i32)> {
        let at = |v: i32| v.div_euclid(Self::SIDE);
        let (x, y) = (at(b.lo.x)..=at(b.hi.x), at(b.lo.y)..=at(b.hi.y));
        x.flat_map(move |i| y.clone().map(move |j| (i, j)))
    }
    pub fn put(&mut self, l: &Laid, n: usize) { for s in Self::squares(&l.around.grown(l.reach())) { self.squares.entry(s).or_default().push(n as u32); } }
    fn meeting(&self, around: &Bounds) -> Vec<usize> {
        let mut out: Vec<usize> = Self::squares(around).filter_map(|s| self.squares.get(&s)).flatten().map(|n| *n as usize).collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// The railways and canals about a place, as something that a street does not cross.
pub(crate) fn barriers(look: &board::Look, around: &Bounds) -> Vec<Laid> {
    /// A strip on either side that nobody sells.
    const BESIDE_M: f64 = 3.0;
    look.ways
        .links_in(around, look.day)
        .into_iter()
        .filter_map(|id| {
            let l = &look.ways.links[id];
            let k = look.facts.way_kinds.get(l.kind)?;
            let bars = matches!(k.medium, facts::Medium::Rail | facts::Medium::Canal) && k.wide_m > 5.0 || k.wide_m > 20.0 && k.medium == facts::Medium::Road;
            bars.then(|| Laid::new(l.line.clone(), k.wide_m / 2.0 + BESIDE_M, 0.0))
        })
        .collect()
}

/// What is wanted of a new street.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wanted {
    pub plan: StreetPlan,
    pub long_m: f64,
    pub half_m: f64,
    pub deep_m: f64,
    /// The least front that is of any use: one house of those that are to stand there.
    pub front_m: f64,
}

/// A line on which a street can lie.
#[derive(Clone, Debug)]
pub(crate) struct Fitted {
    pub line: Line,
    /// The usual slope along it.
    pub climb: f64,
    /// Metres of front on both sides together behind which there is ground for plots.
    pub front_m: f64,
}

/// Metres between two looks at the ground.
const LOOK_M: f64 = 12.0;
/// A brook no wider than this from bank to bank is led under the paving.
const LED_UNDER_M: f32 = 9.0;

fn wet(land: &Land, at: Spot) -> Wet { land.wet(at).unwrap_or(Wet::Sea) }
fn dry(land: &Land, at: Spot) -> bool { wet(land, at) == Wet::Dry }
/// Dry ground, or a brook that a street goes over without a bridge.
fn passable(land: &Land, at: Spot) -> bool {
    match wet(land, at) { Wet::Dry => true, Wet::River(r) => land.reaches[r].bed_m() <= LED_UNDER_M, _ => false }
}

/// From -PI to PI.
fn angle_between(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(maths::TAU);
    if d > maths::PI { d - maths::TAU } else { d }
}
pub(crate) fn angle_to(from: Spot, to: Spot) -> f64 { maths::atan2(to.y as f64 - from.y as f64, to.x as f64 - from.x as f64) }
const QUARTER: f64 = maths::PI / 2.0;

/// The old road out of a town: always on towards where it leads, and round what is steep.
/// Nothing if it cannot go on for so far as `least_m`.
pub(crate) fn road(land: &Land, from: Spot, toward: f64, long_m: f64, least_m: f64, luck: Chance) -> Option<Line> {
    const STEP_M: f64 = 40.0;
    let mut line = vec![from];
    let (mut at, mut heading, mut gone) = (from, toward, 0.0);
    let mut i = 0i64;
    while gone < long_m {
        let high = land.height(at) as f64;
        let mut best: Option<(f64, f64, Spot)> = None;
        for turn in [-0.52, -0.35, -0.17, 0.0, 0.17, 0.35, 0.52] {
            let h = heading + turn;
            let to = at.step(h, STEP_M);
            // Not along the very edge of the water: its houses would stand in it.
            let edge = [QUARTER, -QUARTER].iter().filter(|s| !dry(land, to.step(h + **s, 30.0))).count() as f64;
            if !passable(land, to) || !passable(land, at.step(h, STEP_M / 2.0)) { continue; }
            let climb = (land.height(to) as f64 - high).abs() / STEP_M;
            let off = angle_between(h, toward).abs();
            let whim = luck.why("a bend in the road").nth(i * 16 + (turn * 10.0) as i64).between(0.0, 0.12);
            let worth = climb * 6.0 + off * 0.5 + whim + edge * 0.6;
            if best.is_none_or(|b| worth < b.0) { best = Some((worth, h, to)); }
        }
        let Some((_, h, to)) = best else { break };
        heading = h;
        at = to;
        gone += STEP_M;
        i += 1;
        line.push(to);
    }
    (gone >= least_m).then_some(Line(line))
}

/// Along the water in front of a town: the bank of a river, or the shore. `half_m` is half the
/// width of the quay, so that its edge is the water's.
pub(crate) fn quay(land: &Land, at: Spot, long_m: f64, half_m: f64) -> Option<Line> {
    let (wet, _) = land.boats_within(at, 400.0)?;
    let least = STREET_LEAST_M.value;
    let off_m = half_m + 2.0;
    if let Wet::River(id) = wet {
        let r = &land.reaches[id];
        let (on, along, _) = r.line.nearest(at)?;
        let whole = r.line.length_m();
        let (from, to) = ((along - long_m / 2.0).max(0.0), (along + long_m / 2.0).min(whole));
        // On the town's side of the river.
        let (_, angle) = r.line.at(along)?;
        let left = at.side(on, on.step(angle, 100.0)) > 0;
        let side = if left { QUARTER } else { -QUARTER };
        let mut line = Vec::new();
        let mut m = from;
        while m <= to {
            if let Some((s, a)) = r.line.at(m) {
                let bank = s.step(a + side, r.bed_m() as f64 / 2.0 + off_m);
                if dry(land, bank) { line.push(bank); } else if line.len() > 2 { break } else { line.clear() }
            }
            m += 30.0;
        }
        let line = eased(Line(line));
        return (line.length_m() >= least).then_some(line);
    }
    // A shore has no line to go by: walk along it with one foot nearly in the water.
    let (edge, angle) = crate::place::shore_from(land, at, 500.0)?;
    let inland = angle + maths::PI;
    let start = close_to_water(land, edge.step(inland, off_m * 2.0), inland, off_m)?;
    let mut halves: [Vec<Spot>; 2] = [Vec::new(), Vec::new()];
    for (h, turn) in [(0, QUARTER), (1, -QUARTER)] {
        let mut s = start;
        for _ in 0..(long_m / 2.0 / 30.0) as usize {
            let Some(next) = close_to_water(land, s.step(inland + turn, 30.0), inland, off_m) else { break };
            if next.far(s) > 55.0 { break; }
            halves[h].push(next);
            s = next;
        }
    }
    let [left, right] = halves;
    let mut line: Vec<Spot> = left.into_iter().rev().collect();
    line.push(start);
    line.extend(right);
    let line = eased(Line(line));
    (line.length_m() >= least).then_some(line)
}

/// The spot nearest to the water that is so far from it, coming from inland.
fn close_to_water(land: &Land, from: Spot, inland: f64, off_m: f64) -> Option<Spot> {
    const STEP_M: f64 = 6.0;
    let clear = |s: Spot| dry(land, s) && dry(land, s.step(inland + maths::PI, off_m));
    let mut s = from;
    for _ in 0..14 {
        if clear(s) { break; }
        s = s.step(inland, STEP_M);
    }
    if !clear(s) { return None; }
    for _ in 0..14 {
        let out = s.step(inland + maths::PI, STEP_M);
        if !clear(out) { break; }
        s = out;
    }
    Some(s)
}

/// Each spot between its neighbours drawn half way to the line between them: a mason lays a
/// quay straighter than the shore.
fn eased(line: Line) -> Line {
    let p = &line.0;
    let n = p.len();
    Line((0..n).map(|i| if i == 0 || i + 1 == n { p[i] } else { p[i].toward(p[i - 1].toward(p[i + 1], 0.5), 0.6) }).collect())
}

/// The edge of a piece of land, from the corner nearest to a spot, going the way that is
/// wanted: an old hedge, a stream, the foot of a hill.
fn hedge(land: &Land, at: Spot, heading: f64, long_m: f64) -> Option<Line> {
    let ring = &land.tracts[land.tract_at(at)?].edge.0;
    let n = ring.len();
    let i = (0..n).min_by(|a, b| ring[*a].far(at).total_cmp(&ring[*b].far(at)).then(a.cmp(b)))?;
    if ring[i].far(at) > 60.0 { return None; }
    let way = |to: Spot| angle_between(angle_to(at, to), heading).abs();
    let (on, back) = (ring[(i + 1) % n], ring[(i + n - 1) % n]);
    let forth = way(on) <= way(back);
    if way(if forth { on } else { back }) > 0.7 { return None; }
    let mut line = vec![at];
    let mut gone = 0.0;
    let mut k = i;
    for _ in 0..n {
        k = if forth { (k + 1) % n } else { (k + n - 1) % n };
        let last = line[line.len() - 1];
        let step = last.far(ring[k]);
        if step < 8.0 { continue; }
        // Where the hedge turns a sharp corner the lane does not.
        if angle_between(angle_to(last, ring[k]), heading).abs() > 1.0 { return None; }
        if gone + step >= long_m {
            line.push(last.toward(ring[k], ((long_m - gone) / step).clamp(0.0, 1.0)));
            return Some(Line(line));
        }
        gone += step;
        line.push(ring[k]);
    }
    None
}

fn shape(land: &Land, plan: StreetPlan, from: Spot, heading: f64, long_m: f64, luck: Chance) -> Option<Line> {
    let mut line = vec![from];
    let mut at = from;
    match plan {
        StreetPlan::OldRoad | StreetPlan::Quay | StreetPlan::Market => return road(land, from, heading, long_m, STREET_LEAST_M.value, luck),
        StreetPlan::Lane => {
            if let Some(l) = hedge(land, from, heading, long_m) { return Some(l); }
            const STEP_M: f64 = 32.0;
            let mut h = heading;
            for i in 0..(long_m / STEP_M).round().max(2.0) as i64 {
                h = heading + angle_between(h, heading) * 0.75 + luck.why("a crook in the lane").nth(i).between(-0.2, 0.2);
                at = at.step(h, STEP_M);
                line.push(at);
            }
        }
        StreetPlan::Row | StreetPlan::Grid => line.push(from.step(heading, long_m)),
        StreetPlan::Curve | StreetPlan::Close => {
            const STEP_M: f64 = 18.0;
            let round_m = luck.why("how round").between(130.0, 420.0);
            let left = luck.why("which way round").happens(0.5);
            let turn = if left { STEP_M / round_m } else { -STEP_M / round_m };
            let mut h = heading;
            // It leaves the other street straight, and swings back towards its end.
            let steps = (long_m / STEP_M).round().max(3.0) as i64;
            for i in 0..steps {
                if i > 0 { h += if i * 3 > steps * 2 { -turn } else { turn }; }
                at = at.step(h, STEP_M);
                line.push(at);
            }
        }
    }
    Some(Line(line))
}

impl<'a> Room<'a> {
    /// The streets whose lines or plots may come into a box.
    fn laid_in(&self, around: &Bounds) -> Vec<(usize, &'a Laid)> {
        let laid = self.laid;
        let list = self.near.map_or_else(|| (0..laid.len()).collect(), |d| d.meeting(around));
        list.into_iter().map(|i| (i, &laid[i])).filter(|(_, l)| l.around.grown(l.reach()).meets(around)).collect()
    }
    fn sites(&self, reach: &Bounds) -> Vec<&Ring> {
        let staked = self.land.sites_in(reach, self.day).into_iter().map(|s| &self.land.sites[s]).filter(|s| !matches!(s.what, SiteUse::Way(_) | SiteUse::Park)).map(|s| &s.edge);
        staked.chain(self.kept.iter().filter(|r| r.bounds().meets(reach))).collect()
    }

    /// The best place for a street that leaves one that is there, or goes on from its end.
    /// `worth` says how much better one spot is than another, in pounds a room a year or
    /// whatever the asker reckons in; `climbs` what a slope of one in one takes off it.
    pub fn branch(&self, parent: usize, wanted: &Wanted, worth: &dyn Fn(Spot) -> f64, climbs: f64, luck: Chance) -> Option<(f64, Fitted)> {
        let from = &self.laid[parent];
        let whole = from.line.length_m();
        let reach = wanted.half_m + wanted.deep_m;
        let around = from.around.grown(wanted.long_m + reach + 160.0);
        let near = self.laid_in(&around);
        // Where others leave it already, by which side. The next one leaves just as far on as
        // two rows of plots need, so that blocks are full and rows lie evenly.
        let mut starts: Vec<(f64, f64)> = Vec::new();
        for (i, l) in &near {
            if *i == parent { continue; }
            for (end, next) in [(l.line.0.first(), l.line.0.get(1)), (l.line.0.last(), l.line.0.iter().rev().nth(1))] {
                let (Some(end), Some(next)) = (end, next) else { continue };
                let Some((on, m, far)) = from.line.nearest(*end) else { continue };
                if far > 1.5 { continue; }
                let Some((_, angle)) = from.line.at(m) else { continue };
                let side = if angle_between(angle_to(on, *next), angle) > 0.0 { 1.0 } else { -1.0 };
                for step in [-1.0, 1.0] { starts.push((m + step * (reach + l.reach() + 0.5), side)); }
            }
        }
        // And wherever else there may be room.
        let step = (reach * 0.5).max(14.0);
        let mut m = step * luck.why("where the first one leaves").between(0.2, 1.0);
        while m < whole {
            for side in [1.0, -1.0] { starts.push((m, side)); }
            m += step;
        }
        let mut ways: Vec<(Spot, f64)> = starts
            .into_iter()
            .filter(|(m, _)| *m > 0.0 && *m < whole)
            .filter_map(|(m, side)| from.line.at(m).map(|(s, angle)| (s, angle + side * QUARTER)))
            .collect();
        // On from either end, as the town grows outward along its roads.
        if let (Some((a, ha)), Some((b, hb))) = (from.line.at(0.0), from.line.at(whole)) {
            ways.push((a, ha + maths::PI));
            ways.push((b, hb));
        }
        // The best placed first: once one of them has room, those further off need not be walked.
        /// A crook may bring a lane so much nearer than it set out to be, in the measure of `worth`
        /// at `SHIFTS_M` metres.
        const SHIFTS_M: f64 = 25.0;
        let begins = |s: Spot, heading: f64| s.step(heading, from.reach() + 20.0);
        let mut ways: Vec<(f64, usize, Spot, f64)> = ways.into_iter().enumerate().map(|(i, (s, h))| (worth(begins(s, h)), i, s, h)).collect();
        ways.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut best: Option<(f64, Fitted)> = None;
        for (hoped, i, s, heading) in ways {
            if let Some((good, _)) = &best {
                let there = begins(s, heading);
                let shift = worth(there.step(heading, -SHIFTS_M)).max(worth(there.step(heading, SHIFTS_M))) - hoped;
                if *good >= hoped + shift.max(0.0) { break; }
            }
            // Most have no room at all, and that is seen a few steps from the corner.
            let stub = s.step(heading, from.reach().max(40.0));
            if !passable(self.land, stub) { continue; }
            let shut = |(k, l): &(usize, &Laid)| *k != parent && l.under(stub).is_some_and(|on| angle_between(angle_to(stub, on), heading).abs() > 0.9);
            if near.iter().any(shut) { continue; }
            let luck = luck.why("one way to lay it").nth(i as i64);
            let bend = if matches!(wanted.plan, StreetPlan::Lane) { luck.why("at an angle").between(-0.22, 0.22) } else { 0.0 };
            let Some(line) = shape(self.land, wanted.plan, s, heading + bend, wanted.long_m, luck) else { continue };
            let Some(fitted) = self.fit(&near, parent, line, wanted) else { continue };
            // A street that is mostly other people's gardens is worth nobody's while.
            let long = fitted.line.length_m();
            if fitted.front_m < (0.8 * long).max(36.0).max(wanted.front_m) { continue; }
            // Judged where its first houses stand, or a short one would always look better.
            let Some((there, _)) = fitted.line.at((from.reach() + 20.0).min(long * 0.8)) else { continue };
            let good = worth(there) - fitted.climb * climbs;
            if best.as_ref().is_none_or(|b| good > b.0) { best = Some((good, fitted)); }
        }
        best
    }

    /// May a street lie on this line? The same looks as for any other. `leaves` is the street it
    /// goes on from, if it goes on from one.
    pub fn may_lie(&self, leaves: Option<usize>, line: Line, wanted: &Wanted) -> Option<Fitted> {
        let around = line.bounds().grown(wanted.half_m + wanted.deep_m + 100.0);
        let near = self.laid_in(&around);
        self.fit(&near, leaves.unwrap_or(usize::MAX), line, wanted)
    }

    /// Goes along a line and cuts it off where it can go no further. None if too little is left.
    fn fit(&self, near: &[(usize, &Laid)], parent: usize, line: Line, w: &Wanted) -> Option<Fitted> {
        let land = self.land;
        let long = line.length_m();
        let own = w.half_m + w.deep_m;
        let around = line.bounds().grown(own);
        let near: Vec<(usize, &Laid)> = near.iter().copied().filter(|(_, l)| l.around.meets(&around.grown(l.reach()))).collect();
        // It leaves its own street at a corner, and so it does every other that ends or passes
        // where it begins: there it may be close to them.
        let begins = *line.0.first()?;
        let corners: Vec<bool> = near.iter().map(|(i, l)| *i == parent || l.line.nearest_within(begins, 2.0).is_some()).collect();
        let sites = self.sites(&around.grown(90.0));
        // A yard has to lie clear of the paving. Plots give way to it.
        let yard = |s: Spot, heading: f64| sites.iter().any(|r| r.holds(s) || [QUARTER, -QUARTER].iter().any(|q| r.holds(s.step(heading + q, w.half_m + 1.0))));
        let clear = |s: Spot, heading: f64| passable(land, s) && [QUARTER, -QUARTER].iter().all(|q| passable(land, s.step(heading + q, w.half_m + 1.0))) && !yard(s, heading);
        let mut out: Vec<Spot> = vec![*line.0.first()?];
        let (mut climbed, mut last_high) = (0.0, land.height(out[0]) as f64);
        let (mut corner, mut gone) = (1usize, 0.0);
        let mut m = LOOK_M;
        let mut met: Option<Spot> = None;
        let mut upto = 0.0;
        while m <= long + 0.5 * LOOK_M {
            let at_m = m.min(long);
            let (s, heading) = line.at(at_m)?;
            // A road goes over a railway or under it, where it meets it squarely. A lane stops.
            let last = out[out.len() - 1];
            let bars = |b: &Laid| {
                let near = b.around.grown(w.half_m + b.half_m);
                if !near.holds(s) && !near.holds(last) { return false; }
                let Some((_, along, far)) = b.line.nearest(s) else { return false };
                let across = b.line.at(along).map_or(0.0, |x| maths::sin(x.1 - heading).abs());
                let crossed = b.line.0.windows(2).any(|x| base::geo::cross(last, s, x[0], x[1]));
                (far < w.half_m + b.half_m || crossed) && !(w.plan == StreetPlan::OldRoad && across > 0.6)
            };
            if self.barriers.iter().any(bars) { break; }
            let mut shut = false;
            for ((_, l), corner) in near.iter().zip(&corners) {
                let (on, far) = if *corner {
                    // At its own corner it may be close, and it goes away from there.
                    let keeps = (own + l.reach()).min(at_m * 0.6);
                    let Some((on, _, far)) = l.line.nearest_within(s, keeps) else { continue };
                    (on, far)
                } else {
                    match l.under(s) {
                        Some(on) => (on, s.far(on)),
                        None => {
                            // Not on another's plots itself, but its own would be.
                            let beside = |d: f64| l.under(s.step(heading + QUARTER, d)).is_some();
                            if ![0.45, 0.96, -0.45, -0.96].iter().any(|k| beside(k * own)) { continue; }
                            shut = true;
                            continue;
                        }
                    }
                };
                // Straight at another street: go on to it and end there. Beside it: stop.
                if !*corner && (far < 1.0 || angle_between(angle_to(s, on), heading).abs() < 0.9) {
                    let steps = (far / 8.0).ceil().max(1.0) as i32;
                    if (1..steps).all(|k| clear(s.toward(on, k as f64 / steps as f64), angle_to(s, on))) { met = Some(on); }
                }
                shut = true;
            }
            if shut { break; }
            // Where it goes along a quay or a shore one of its sides is water.
            let good = if w.plan == StreetPlan::Quay { dry(land, s) && !yard(s, heading) } else { clear(s, heading) };
            if !good { break; }
            let high = land.height(s) as f64;
            climbed += (high - last_high).abs();
            last_high = high;
            // Corners of the line that were passed on the way
            while corner < line.0.len() {
                let step = line.0[corner - 1].far(line.0[corner]);
                if gone + step > at_m + 0.01 { break; }
                gone += step;
                out.push(line.0[corner]);
                corner += 1;
            }
            upto = at_m;
            if at_m >= long { break; }
            m += LOOK_M;
        }
        // Up to the last good look, and not only to the last corner before it.
        if let Some((s, _)) = line.at(upto) { out.push(s); }
        out.extend(met);
        out.dedup();
        let line = Line(out);
        let kept = line.length_m();
        if line.0.len() < 2 || kept < STREET_LEAST_M.value.min(long * 0.8) { return None; }
        let front_m = self.front(&near, &sites, &line, w);
        Some(Fitted { line, climb: climbed / kept.max(1.0), front_m })
    }

    /// Metres of front with ground behind them for plots.
    fn front(&self, near: &[(usize, &Laid)], sites: &[&Ring], line: &Line, w: &Wanted) -> f64 {
        /// Steeper than this from the paving to the back wall nobody builds.
        const STEEP: f64 = 0.35;
        let long = line.length_m();
        let looks = (long / LOOK_M).round().max(1.0) as i32;
        let each = long / looks as f64;
        let deep = w.half_m + w.deep_m * 0.45;
        let mut front = 0.0;
        for k in 0..looks {
            let Some((s, angle)) = line.at((k as f64 + 0.5) * each) else { continue };
            for side in [QUARTER, -QUARTER] {
                let q = s.step(angle + side, deep);
                if !dry(self.land, q) || ((self.land.height(q) - self.land.height(s)).abs() as f64) > STEEP * deep { continue; }
                if sites.iter().any(|r| r.holds(q)) { continue; }
                if self.barriers.iter().any(|b| b.around.grown(b.half_m).holds(q) && b.line.nearest_within(q, b.half_m + 2.0).is_some()) { continue; }
                let taken = |(_, l): &(usize, &Laid)| l.around.grown(l.reach()).holds(q) && l.line.nearest_within(q, l.half_m + l.deep_m * 0.45).is_some();
                if near.iter().any(taken) { continue; }
                front += each;
            }
        }
        front
    }

    /// A piece of ground beside a street with its long side to the paving, its middle so far
    /// along the street. None where something else has it, or it is wet or steep.
    pub fn beside(&self, street: usize, at_m: f64, side: f64, along: f64, deep: f64) -> Option<(Ring, Spot)> {
        const FROM_PAVING_M: f64 = 1.0;
        let own = self.laid.get(street)?;
        let (on, angle) = own.line.at(at_m)?;
        let to = angle + side * QUARTER;
        let middle = on.step(to, own.half_m + FROM_PAVING_M + deep / 2.0);
        let ring = Ring::rectangle(middle, along, deep, angle);
        self.is_open(&ring).then(|| (ring, on.step(to, own.half_m + FROM_PAVING_M)))
    }

    /// Is all of an outline dry, about level, and nobody's plot, paving or yard?
    pub fn is_open(&self, ring: &Ring) -> bool {
        let n = ring.0.len();
        let middle = ring.middle();
        let around = ring.bounds();
        let mut looks: Vec<Spot> = vec![middle];
        for i in 0..n {
            let (a, b) = (ring.0[i], ring.0[(i + 1) % n]);
            let steps = (a.far(b) / 20.0).ceil().max(1.0) as i32;
            for k in 0..steps {
                let s = a.toward(b, k as f64 / steps as f64);
                looks.push(s);
                looks.push(s.toward(middle, 0.5));
            }
        }
        if looks.iter().any(|s| !dry(self.land, *s)) { return false; }
        let high = looks.iter().map(|s| self.land.height(*s) as f64).fold((f64::MAX, f64::MIN), |a, h| (a.0.min(h), a.1.max(h)));
        let wide = maths::sqrt(ring.area_m2()).max(1.0);
        if high.1 - high.0 > 0.16 * wide + 1.0 { return false; }
        let taken = |l: &Laid| looks.iter().any(|s| l.line.nearest_within(*s, l.half_m + 0.5).is_some());
        if self.laid_in(&around).into_iter().map(|l| l.1).chain(self.barriers).any(taken) { return false; }
        self.sites(&around).iter().all(|r| looks.iter().all(|s| !r.holds(*s)) && r.0.iter().all(|s| !ring.holds(*s)))
    }

    /// How many metres of other streets' front an outline takes away: `(street, metres)`.
    pub fn takes_front(&self, ring: &Ring) -> Vec<(usize, f64)> {
        let around = ring.bounds();
        let mut out = Vec::new();
        for (i, l) in self.laid_in(&around) {
            let long = l.line.length_m();
            let looks = (long / LOOK_M).round().max(1.0) as i32;
            let each = long / looks as f64;
            let hits = (0..looks).filter_map(|k| l.line.at((k as f64 + 0.5) * each)).flat_map(|(s, a)| [QUARTER, -QUARTER].map(|q| s.step(a + q, l.half_m + l.deep_m * 0.45))).filter(|s| ring.holds(*s)).count();
            if hits > 0 { out.push((i, hits as f64 * each)); }
        }
        out
    }
}

/// So much of a line, from one distance along it to another.
pub(crate) fn part(line: &Line, from: f64, to: f64) -> Line {
    let mut out: Vec<Spot> = line.at(from).map(|a| a.0).into_iter().collect();
    let mut along = 0.0;
    for w in line.0.windows(2) {
        along += w[0].far(w[1]);
        if along > from + 1.0 && along < to - 1.0 { out.push(w[1]); }
        if along >= to { break; }
    }
    out.extend(line.at(to).map(|a| a.0));
    out.dedup();
    Line(out)
}

/// The stretch of a road that goes on from where a street ends, away from the town.
pub(crate) fn onward(road: &Line, from: Spot, middle: Spot, long_m: f64) -> Option<Line> {
    let (on, along, far) = road.nearest(from)?;
    if far > 60.0 { return None; }
    let whole = road.length_m();
    let ends = [(1.0, (along + long_m).min(whole)), (-1.0, (along - long_m).max(0.0))];
    let mut best: Option<(f64, Line)> = None;
    for (way, to) in ends {
        if (to - along).abs() < STREET_LEAST_M.value { continue; }
        let mut line = vec![on];
        let mut m = along;
        while (to - m) * way > 1.0 {
            m = if (to - m).abs() <= 40.0 { to } else { m + 40.0 * way };
            line.push(road.at(m)?.0);
        }
        let out = line[line.len() - 1].far(middle) - on.far(middle);
        if out > 0.0 && best.as_ref().is_none_or(|b| out > b.0) { best = Some((out, Line(line))); }
    }
    best.map(|b| b.1)
}

/// The ground that a street and its plots take, by tract, in whole square metres.
pub(crate) fn ground_under(land: &Land, line: &Line, half_m: f64, deep_m: f64, sides: u32) -> Vec<(TractId, i64)> {
    let long = line.length_m();
    let mut looks: Vec<(TractId, f64)> = Vec::new();
    let mut m = LOOK_M / 2.0;
    while m < long.max(LOOK_M) {
        if let Some((s, angle)) = line.at(m.min(long)) {
            for side in [1.0, -1.0] {
                let Some(t) = land.tract_at(s.step(angle + side * QUARTER, half_m + deep_m / 2.0)) else { continue };
                match looks.iter_mut().find(|l| l.0 == t) {
                    Some(l) => l.1 += 1.0,
                    None => looks.push((t, 1.0)),
                }
            }
        }
        m += LOOK_M;
    }
    looks.sort_by_key(|l| l.0);
    let whole = (long * (deep_m + half_m) * sides as f64) as i64;
    let shares = share_out(whole, &looks.iter().map(|l| l.1).collect::<Vec<_>>());
    looks.into_iter().zip(shares).map(|(l, m2)| (l.0, m2)).filter(|x| x.1 > 0).collect()
}
