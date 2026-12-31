//! Where a dam could stand, and what would lie behind it (design page 4: "A narrow valley, and a
//! stream to fill it").
//!
//! A lake is as large as its valley makes it: the water rises behind the wall until it stands
//! everywhere against ground that is as high as itself. A dam is good where the valley is narrow
//! at the wall and wide behind it, and nobody has to know that beforehand: whoever wants one looks at the
//! streams within reach, tries the narrowest places at several heights, and takes the one where all it
//! costs is least for what it gives. The land that will be drowned is bought first, so it is part of
//! that sum, and farms, roads and houses in a valley are the reason why the lake is made in the next.
//!
//! A town asks for water in the dry months, a power company for a fall, farmers for the water that
//! the river does not have when the fields want it. All of them ask here ([`best_dam`]).

use crate::given::*;
use base::*;
use board::Look;
use land::{GroundWork, Land};
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct Lake {
    pub edge: Ring,
    pub level_m: f32,
    pub m3: f64,
    /// The outline of the dam itself, how long it is, and where one comes to it.
    pub dam: Ring,
    pub wide_m: f64,
    pub gate: Spot,
    /// What the dam takes to fill its valley.
    pub bank_m3: f64,
}

impl Lake {
    /// What this valley takes beyond the usual dam of that size, whose bank or concrete is in the
    /// bill of the build: the wider the valley, the more.
    pub fn beyond_the_bill(&self, look: &Look, size: f64) -> GroundWork {
        let usual = look.given(&DAM_HAS_M3) * maths::pow(size.max(0.0), 2.0 / 3.0);
        GroundWork { fill_m3: (self.bank_m3 - usual).max(0.0), carried_m: CARRIED_M, ..GroundWork::default() }
    }
}

/// How far the earth for a dam is carted.
const CARRIED_M: f64 = 200.0;

/// Metres between two looks at the ground, when a cut across a valley is measured.
const ASIDE_M: f64 = 20.0;
/// A valley wider than this on one side holds no lake behind one dam.
const WIDE_M: f64 = 1500.0;
/// The mesh of squares on which the water is let rise, and the most of them: some ten square
/// kilometres. What is not full by then is no valley.
const SQUARE_M: f64 = 20.0;
const SQUARES: usize = 25_000;

/// The lake behind a dam so high on a stretch of river, so many metres along its line as
/// it is written, or near the lower end. None where the valley is open at the side or falls too little.
///
/// The water rises from the foot of the wall over everything that is lower than its level and can
/// be reached from there without going round the wall.
pub fn lake(land: &Land, reach: ReachId, at_m: Option<f64>, high_m: f64) -> Option<Lake> {
    let r = land.reaches.get(reach)?;
    let long = r.line.length_m();
    let falls = runs_down(land, &r.line)?;
    let (foot, angle) = r.line.at(at_m.unwrap_or(if falls { long * 0.9 } else { long * 0.1 }).clamp(0.0, long))?;
    let below = if falls { angle } else { angle + maths::PI };
    let level = land.height(foot) as f64 + high_m;

    // Squares by how far they lie across the valley and how far up it; the first row lies along the wall.
    let (up, across) = (below + maths::PI, below + maths::PI / 2.0);
    let spot = |(u, v): (i32, i32)| foot.step(across, u as f64 * SQUARE_M).step(up, (v as f64 + 0.5) * SQUARE_M);
    let deep = |c: (i32, i32)| level - land.height(spot(c)) as f64;
    // Row after row up the valley, a place for each square that is not too far aside: a flood asks of every square five times over whether it is wet already.
    const ASIDE: i32 = (WIDE_M / SQUARE_M) as i32 + 2;
    const ROW: usize = 2 * ASIDE as usize + 1;
    let place = |c: (i32, i32)| c.1 as usize * ROW + (c.0 + ASIDE) as usize;
    let mut is_wet: Vec<bool> = Vec::new();
    let mut wet: Vec<(i32, i32)> = Vec::new();
    let mut open = vec![(0, 0)];
    let mut m3 = 0.0;
    while let Some(c) = open.pop() {
        if is_wet.get(place(c)).is_some_and(|w| *w) { continue; }
        let d = deep(c);
        if d <= 0.0 { continue; }
        if land.tract_at(spot(c)).is_none() || c.0.unsigned_abs() as f64 * SQUARE_M > WIDE_M { return None; }
        if is_wet.len() <= place(c) { is_wet.resize((c.1 as usize + 1) * ROW, false); }
        is_wet[place(c)] = true;
        wet.push(c);
        if wet.len() > SQUARES { return None; }
        m3 += d * SQUARE_M * SQUARE_M;
        for (u, v) in [(c.0 + 1, c.1), (c.0 - 1, c.1), (c.0, c.1 + 1), (c.0, c.1 - 1)] { if v >= 0 { open.push((u, v)); } }
    }
    if wet.len() < 3 { return None; }
    wet.sort_unstable();
    let wet: BTreeSet<(i32, i32)> = wet.into_iter().collect();
    // Along the wall it has to be one piece: a second hollow there would let the water out.
    let row: Vec<i32> = wet.iter().filter(|c| c.1 == 0).map(|c| c.0).collect();
    let (first, last) = (*row.first()?, *row.last()?);
    if (last - first) as usize + 1 != row.len() { return None; }

    let edge = shore_of(&wet, |u, v| foot.step(across, (u as f64 - 0.5) * SQUARE_M).step(up, v as f64 * SQUARE_M + 1.0))?;
    // The bank stands just below its lake, so that neither takes the other's ground.
    let thick = high_m * 4.0 + 8.0;
    let wide_m = (last - first + 1) as f64 * SQUARE_M;
    let middle = foot.step(across, (first + last) as f64 / 2.0 * SQUARE_M).step(below, thick / 2.0 + 2.0);
    let dam = Ring::rectangle(middle, wide_m + 20.0, thick, below + maths::PI / 2.0);
    let gate = middle.step(below, thick / 2.0);
    // A bank with slopes of one in two, a road on top; the abutments are steep, so its mean height is some
    // two thirds of the most.
    let bank_m3 = wide_m * high_m * high_m * 2.0 * 0.6;
    Some(Lake { edge, level_m: level as f32, m3, dam, wide_m, gate, bank_m3 })
}

/// The outline of a lake from its squares, with the corners taken off. Islands in it are not told of.
fn shore_of(wet: &BTreeSet<(i32, i32)>, corner: impl Fn(i32, i32) -> Spot) -> Option<Ring> {
    // Every side of a square that has no water behind it, from corner to corner with the lake on
    // the left. From the first corner of the lowest square one comes round the whole of it.
    let is = |u: i32, v: i32| wet.contains(&(u, v));
    let mut next: BTreeMap<(i32, i32), Vec<(i32, i32)>> = BTreeMap::new();
    for &(u, v) in wet {
        if !is(u, v - 1) { next.entry((u, v)).or_default().push((u + 1, v)); }
        if !is(u + 1, v) { next.entry((u + 1, v)).or_default().push((u + 1, v + 1)); }
        if !is(u, v + 1) { next.entry((u + 1, v + 1)).or_default().push((u, v + 1)); }
        if !is(u - 1, v) { next.entry((u, v + 1)).or_default().push((u, v)); }
    }
    let begin = *wet.first()?;
    let (mut at, mut from) = (begin, (begin.0, begin.1 + 1));
    let mut round: Vec<(i32, i32)> = Vec::new();
    for _ in 0..wet.len() * 4 + 4 {
        round.push(at);
        let ways = next.get(&at)?;
        // Where two corners of the lake touch, keep to the left: the outline must not cross itself.
        let came = (at.0 - from.0, at.1 - from.1);
        let turns = |to: &(i32, i32)| { let go = (to.0 - at.0, to.1 - at.1); came.0 * go.1 - came.1 * go.0 };
        let to = *ways.iter().max_by_key(|w| (turns(w), **w))?;
        (from, at) = (at, to);
        if at == begin { break; }
    }
    if at != begin || round.len() < 4 { return None; }
    // The middle of every side, and then of every second one: a shore has no steps.
    let n = round.len();
    let mut ring: Vec<Spot> = (0..n).map(|i| { let (p, q) = (round[i], round[(i + 1) % n]); corner(p.0, p.1).toward(corner(q.0, q.1), 0.5) }).collect();
    if ring.len() > 24 { ring = ring.chunks(2).map(|c| c[0].toward(c[c.len() - 1], 0.5)).collect(); }
    let mut ring = Ring(ring);
    if ring.twice_area() < 0 { ring.0.reverse(); }
    Some(ring)
}

/// From the bed of a stream out to where the ground is as high as the water; and the
/// square metres of water in a cut across that half of the valley.
fn shore(land: &Land, bed: Spot, angle: f64, level: f64) -> Option<(Spot, f64)> {
    let (mut m, mut m2) = (0.0, 0.0);
    while m < WIDE_M {
        let deep = level - land.height(bed.step(angle, m)) as f64;
        if deep <= 0.0 { return Some((bed.step(angle, m), m2)); }
        m2 += deep * ASIDE_M;
        m += ASIDE_M;
    }
    None
}

/// The line may be written from either end; water says which is down.
fn runs_down(land: &Land, line: &Line) -> Option<bool> { Some(land.height(*line.0.first()?) >= land.height(*line.0.last()?)) }

/// What somebody wants of a dam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DamFor {
    /// Cubic metres kept for the dry months.
    Water { m3: f64 },
    /// A fall: pounds a year for each kilowatt, all the year round, and the most that anybody would take; and what the power station itself costs.
    Power { a_kw: f64, most_kw: f64, plant: Plant },
}

/// The bill of a power station with the usual wall in it, by its size: a part grows with that, and another like the skin of a thing.
/// Whoever looks for a valley without it takes the one with most water, behind a lake that drowns half a county, and finds afterwards
/// that the current costs four times what a smaller one would have asked.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plant { pub kw_of_one: f64, pub by_size: f64, pub by_skin: f64 }

impl Plant {
    /// Out of two bills, for size 1 and for a tenth of that.
    pub fn of(kw_of_one: f64, one: f64, tenth: f64) -> Plant {
        let skin = maths::pow(0.1, 2.0 / 3.0);
        let by_skin = ((tenth - 0.1 * one) / (skin - 0.1)).clamp(0.0, one);
        Plant { kw_of_one, by_size: one - by_skin, by_skin }
    }
    fn size(&self, kw: f64) -> f64 { if self.kw_of_one > 0.0 { kw / self.kw_of_one } else { 0.0 } }
    fn costs(&self, kw: f64) -> f64 { let size = self.size(kw); self.by_size * size + self.by_skin * maths::pow(size, 2.0 / 3.0) }
}

/// A place for a dam.
#[derive(Clone, Debug)]
pub struct DamSite {
    pub reach: ReachId,
    /// Metres along the line of the river as it is written.
    pub along_m: f64,
    pub high_m: f64,
    pub lake: Lake,
    /// Kilowatts at the shaft, all the year round, with what the lake evens out.
    pub kw: f64,
    /// Pounds for the land that is drowned, and everybody who has to go from it.
    pub drowned: f64,
}

/// Cubic metres that a year brings down a stretch.
fn a_year_m3(r: &land::Reach) -> f64 { r.flow.iter().map(|f| *f as f64).sum::<f64>() / 12.0 * 86_400.0 * calendar::DAYS_IN_YEAR as f64 }

/// Kilowatts at the shaft of all the water of a stretch falling so far, day and night, if the
/// lake is large enough to even it out; else of what the dry months bring.
pub fn dam_kw(look: &Look, r: &land::Reach, high_m: f64, m3: f64) -> f64 {
    let mean = r.flow.iter().map(|f| *f as f64).sum::<f64>() / 12.0;
    let low = r.flow.iter().copied().fold(f32::INFINITY, f32::min) as f64;
    // Half of a year's water evens out nearly everything.
    let evens = (m3 / (a_year_m3(r) * 0.3).max(1.0)).min(1.0);
    9.81 * look.facts.gravity.max(0.01) * (low + (mean - low).max(0.0) * evens) * high_m * look.given(&TURBINE)
}

/// Does the water of a stretch come by another, or by itself?
pub fn runs_past(land: &Land, mut from: ReachId, to: ReachId) -> bool {
    for _ in 0..land.reaches.len() {
        if from == to { return true; }
        match land.reaches.get(from).and_then(|r| r.down) { Some(d) => from = d, None => return false }
    }
    false
}

/// Every so many metres along a river a place is looked at; the likeliest few are measured.
const EVERY_M: f64 = 300.0;
const LIKELY: usize = 5;
/// For a fall more of them: a narrow valley says little of how much land goes under.
const LIKELY_FALLS: usize = 12;
const HEIGHTS_M: [f64; 7] = [5.0, 8.0, 12.0, 18.0, 27.0, 40.0, 60.0];

/// The best place for a dam within reach of a spot, for whoever pays: pounds for a cubic metre of
/// bank are his to say. `above`: only on that stretch and on what runs into it, for whoever wants
/// the water to come down past him. None where no valley will do.
pub fn best_dam(look: &Look, town: TownId, near: Spot, within_m: f64, above: Option<ReachId>, wants: DamFor, who: Party) -> Option<DamSite> {
    let land = look.land;
    let bank = crate::ground(look, town, &GroundWork { fill_m3: 1.0, carried_m: CARRIED_M, ..GroundWork::default() }).coin.max(1e-6);
    let waits = look.given(&WAITING).max(0.01);
    // How narrow each place is beside the valley behind it, by a wall of a dozen metres.
    let along = |(id, r): (usize, &land::Reach)| {
        let (id, mut likely) = (ReachId::new(id), Vec::<(f64, ReachId, f64)>::new());
        if r.tidal || r.salt || r.line.0.len() < 2 { return likely; }
        let Some((_, _, far)) = r.line.nearest_within(near, within_m) else { return likely };
        if far > within_m || above.is_some_and(|to| !runs_past(land, id, to)) { return likely; }
        // A stream that would not fill it is no use.
        if let DamFor::Water { m3 } = wants { if a_year_m3(r) * look.given(&LAKE_FILLS) < m3 { return likely; } }
        let long = r.line.length_m();
        let Some(falls) = runs_down(land, &r.line) else { return likely };
        let mut m = EVERY_M;
        while m < long - 50.0 {
            let here = m;
            m += EVERY_M;
            let Some((spot, angle)) = r.line.at(here) else { continue };
            if spot.far(near) > within_m { continue; }
            const TRIED_M: f64 = 12.0;
            let level = land.height(spot) as f64 + TRIED_M;
            let across = |at: Spot, angle: f64| Some((shore(land, at, angle + maths::PI / 2.0, level)?, shore(land, at, angle - maths::PI / 2.0, level)?));
            let Some((a, b)) = across(spot, angle) else { continue };
            let wide = a.0.far(b.0).max(20.0);
            let behind: f64 = [150.0, 400.0]
                .iter()
                .filter_map(|up| r.line.at(if falls { here - up } else { here + up }))
                .filter(|(s, _)| (land.height(*s) as f64) < level)
                .filter_map(|(s, angle)| across(s, angle))
                .map(|(a, b)| a.1 + b.1)
                .sum();
            if behind <= 0.0 { continue; }
            let score = match wants {
                DamFor::Water { .. } => behind / wide,
                DamFor::Power { a_kw, plant, .. } => {
                    // The water of the river over such a wall, less the wall, the station and the fields that go under as far up as the river takes to rise
                    // to its height.
                    let kw = dam_kw(look, r, TRIED_M, a_year_m3(r) * 0.15);
                    let far = (TRIED_M / (r.fall_m as f64 / long.max(1.0)).max(1.0e-4)).min(10_000.0);
                    let field = land.tract_at(spot).and_then(|t| look.board.tracts.get(t)).map_or(0.0, |t| t.rent.at_least_none().to_f64().0 / 10_000.0) / waits;
                    kw * a_kw / waits - plant.costs(kw) - wide * TRIED_M * TRIED_M * 1.2 * bank - wide * far / 2.0 * field
                }
            };
            likely.push((score, id, here));
        }
        likely
    };
    // Few ever look for a dam, and on such a day everybody else has long been done with his work: one search took sixty thousandths of a second while fifteen threads of sixteen rested.
    let mut likely: Vec<(f64, ReachId, f64)> = land.reaches.rows().par_iter().enumerate().with_min_len(16).flat_map_iter(along).collect();
    likely.sort_by(|a, b| b.0.total_cmp(&a.0).then((a.1, a.2.to_bits()).cmp(&(b.1, b.2.to_bits()))));
    likely.truncate(if matches!(wants, DamFor::Power { .. }) { LIKELY_FALLS } else { LIKELY });

    // Every place by itself, and of them the best, the likelier one where two are alike. A place that cannot be better than another has the deeds of its valley read in vain.
    let at_one = |(_, reach, along_m): (f64, ReachId, f64)| {
        let mut best: Option<(f64, DamSite)> = None;
        let r = &land.reaches[reach];
        for high_m in HEIGHTS_M {
            let Some(l) = lake(land, reach, Some(along_m), high_m) else { break };
            let earth = l.bank_m3 * bank;
            let kw = dam_kw(look, r, high_m, l.m3);
            // What a pound of earth gives, before anybody asks who lives there: only a place that is
            // better than the best so far is walked with the deeds in hand.
            let gives = |drowned: f64| match wants {
                DamFor::Water { m3 } => (l.m3 >= m3).then(|| m3 / (earth + drowned)),
                DamFor::Power { a_kw, most_kw, plant } => {
                    // The usual wall is in the bill of the station; here is what this valley takes beyond it.
                    let costs = plant.costs(kw) + l.beyond_the_bill(look, plant.size(kw)).fill_m3 * bank + drowned;
                    Some(kw.min(most_kw) * a_kw / waits - costs).filter(|left| *left > 0.0)
                }
            };
            let Some(before) = gives(0.0) else { continue };
            // Whoever wants so much water has it behind this wall. A higher one here takes more earth and drowns all of this and more, so it is dearer
            // for the same water; and to let it rise over a whole valley is what takes long. For a fall every metre more is worth something.
            let enough = matches!(wants, DamFor::Water { .. });
            if best.as_ref().is_some_and(|b| before <= b.0) { if enough { break } else { continue } }
            let clears = GroundWork { clears: land.clears(&l.edge).into_iter().chain(land.clears(&l.dam)).collect(), ..GroundWork::default() };
            let Some(drowned) = crate::clearing_for(look, town, &clears, who, false) else { continue };
            let Some(after) = gives(drowned) else { continue };
            if best.as_ref().is_none_or(|b| after > b.0) { best = Some((after, DamSite { reach, along_m, high_m, lake: l, kw, drowned })); }
            if enough { break; }
        }
        best
    };
    let found: Vec<Option<(f64, DamSite)>> = likely.into_par_iter().with_max_len(1).map(at_one).collect();
    found.into_iter().flatten().reduce(|best, one| if one.0 > best.0 { one } else { best }).map(|b| b.1)
}

/// The place of a dam that somebody has drawn: its river, how far along it stands, and how high the
/// water will be over the bed there. None where no river runs by it.
pub fn dam_at(land: &Land, dam: &Ring, level_m: f32) -> Option<(ReachId, f64, f64)> {
    let (reach, from, to) = goes_under(land, dam)?;
    let r = &land.reaches[reach];
    // The wall of water stands a step above the upper side of the bank.
    let foot = if runs_down(land, &r.line)? { from - LOOKS_M } else { to + LOOKS_M }.clamp(0.0, r.line.length_m());
    let high = level_m as f64 - land.height(r.line.at(foot)?.0) as f64;
    (high > 0.5).then_some((reach, foot, high))
}

/// Every so many metres somebody looks along a river for the wall.
const LOOKS_M: f64 = 4.0;

/// The river that goes under a wall, and from where to where along its line.
fn goes_under(land: &Land, dam: &Ring) -> Option<(ReachId, f64, f64)> {
    let around = dam.bounds();
    let under = |r: &land::Reach| {
        let long = r.line.length_m();
        let mut found: Option<(f64, f64)> = None;
        let mut m = 0.0;
        while m <= long {
            if r.line.at(m).is_some_and(|(s, _)| dam.holds(s)) { found = Some(found.map_or((m, m), |f| (f.0, m))); }
            m += LOOKS_M;
        }
        found
    };
    land.reaches.iter().filter(|(_, r)| r.line.bounds().meets(&around)).filter_map(|(id, r)| under(r).map(|(a, b)| (id, a, b))).max_by(|a, b| (a.2 - a.1).total_cmp(&(b.2 - b.1)).then(b.0.cmp(&a.0)))
}

/// The river behind a wall that stands, and how deep its lake is over the bed: that is how far the water falls. The ground beside the wall says nothing of
/// it any more, for it was heaped up with it. Asked there every power dam of sixty metres had a fall of one, and burnt oil.
pub fn fall_behind(land: &Land, dam: &Ring, lake: &Ring, level_m: f32) -> Option<(ReachId, f64)> {
    let (reach, from, to) = goes_under(land, dam)?;
    let line = &land.reaches[reach].line;
    let long = line.length_m();
    let (mut m, step) = if runs_down(land, line)? { (from, -LOOKS_M) } else { (to, LOOKS_M) };
    let mut bed = f64::INFINITY;
    // Up the river until the lake ends. Between the wall and the water there is the foot of the bank.
    let mut wet = false;
    while (0.0..=long).contains(&m) {
        let Some((at, _)) = line.at(m) else { break };
        if lake.holds(at) { (wet, bed) = (true, bed.min(land.height(at) as f64)); } else if wet { break; }
        m += step;
    }
    Some((reach, level_m as f64 - bed)).filter(|f| f.1 > 0.5 && f.1.is_finite())
}
