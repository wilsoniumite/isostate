//! Where a dam could stand, and what would lie behind it (design page 4: "A narrow valley, and a
//! stream to fill it").
//!
//! A lake is as large as its valley makes it: one walks up the stream from the dam and out to both
//! sides until the ground is as high as the water will stand. A dam is good where the valley is narrow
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

#[derive(Clone, Debug)]
pub struct Lake {
    pub edge: Ring,
    pub level_m: f32,
    pub m3: f64,
    /// The outline of the dam itself, how long it is, and where one comes to it.
    pub dam: Ring,
    pub wide_m: f64,
    pub gate: Spot,
}

/// Metres between two looks up the valley, and between two looks to the side.
const UP_M: f64 = 60.0;
const ASIDE_M: f64 = 20.0;
/// A valley wider than this on one side holds no lake behind one dam.
const WIDE_M: f64 = 1500.0;

/// The lake behind a dam so high on a stretch of river, so many metres along its line as
/// it is written, or near the lower end. None where the valley is open at the side or falls too little.
pub fn lake(land: &Land, reach: ReachId, at_m: Option<f64>, high_m: f64) -> Option<Lake> {
    let r = land.reaches.get(reach)?;
    let long = r.line.length_m();
    let falls = runs_down(land, &r.line)?;
    let down = |m: f64| r.line.at(if falls { m } else { long - m });
    let dam_m = at_m.map_or(long * 0.9, |m| if falls { m } else { long - m }).clamp(0.0, long);
    let (foot, angle) = down(dam_m)?;
    let level = land.height(foot) as f64 + high_m;

    let (mut left, mut right) = (Vec::new(), Vec::new());
    let mut m3 = 0.0;
    let mut ends: Option<(Spot, Spot)> = None;
    let mut up = 0.0;
    while up <= dam_m {
        let (bed, angle) = down(dam_m - up)?;
        if land.height(bed) as f64 >= level { break; }
        // Square metres of water across, left and right of the bed.
        let (a, ma) = shore(land, bed, angle + maths::PI / 2.0, level)?;
        let (b, mb) = shore(land, bed, angle - maths::PI / 2.0, level)?;
        ends.get_or_insert((a, b));
        m3 += (ma + mb) * UP_M;
        left.push(a);
        right.push(b);
        up += UP_M;
    }
    if left.len() < 2 || m3 <= 0.0 { return None; }
    right.reverse();
    left.extend(right);
    let mut edge = Ring(left);
    if edge.twice_area() < 0 { edge.0.reverse(); }
    // The bank stands just below its lake, so that neither takes the other's ground.
    let thick = high_m * 4.0 + 8.0;
    let below = if falls { angle } else { angle + maths::PI };
    // From one side of the valley to the other, whichever of them the river keeps to.
    let (a, b) = ends?;
    let wide_at_dam = a.far(b);
    let middle = a.toward(b, 0.5).step(below, thick / 2.0 + 2.0);
    let dam = Ring::rectangle(middle, wide_at_dam + 20.0, thick, below + maths::PI / 2.0);
    let gate = middle.step(below, thick / 2.0);
    Some(Lake { edge, level_m: level as f32, m3, dam, wide_m: wide_at_dam, gate })
}

/// The line may be written from either end; water says which is down.
fn runs_down(land: &Land, line: &Line) -> Option<bool> { Some(land.height(*line.0.first()?) >= land.height(*line.0.last()?)) }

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

/// What somebody wants of a dam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DamFor {
    /// Cubic metres kept for the dry months.
    Water { m3: f64 },
    /// A fall: pounds a year for each kilowatt, all the year round, and the most that anybody would take.
    Power { a_kw: f64, most_kw: f64 },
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

/// Every so many metres along a river a place is looked at; the likeliest few are measured.
const EVERY_M: f64 = 300.0;
const LIKELY: usize = 5;
const HEIGHTS_M: [f64; 7] = [5.0, 8.0, 12.0, 18.0, 27.0, 40.0, 60.0];

/// The best place for a dam within reach of a spot, for whoever pays: pounds for a cubic metre of
/// bank are his to say. `above`: only on that stretch and on what runs into it, for whoever wants
/// the water to come down past him. None where no valley will do.
pub fn best_dam(look: &Look, town: TownId, near: Spot, within_m: f64, above: Option<ReachId>, wants: DamFor, who: Party) -> Option<DamSite> {
    let land = look.land;
    let bank = crate::ground(look, town, &GroundWork { fill_m3: 1.0, carried_m: 200.0, ..GroundWork::default() }).coin.max(1e-6);
    let runs_past = |mut id: ReachId| {
        let Some(to) = above else { return true };
        for _ in 0..land.reaches.len() {
            if id == to { return true; }
            match land.reaches.get(id).and_then(|r| r.down) { Some(d) => id = d, None => return false }
        }
        false
    };
    // How narrow each place is beside the valley behind it, by a wall of a dozen metres.
    let mut likely: Vec<(f64, ReachId, f64)> = Vec::new();
    for (id, r) in land.reaches.iter() {
        if r.tidal || r.salt || r.line.0.len() < 2 { continue; }
        let Some((_, _, far)) = r.line.nearest_within(near, within_m) else { continue };
        if far > within_m || !runs_past(id) { continue; }
        // A stream that would not fill it is no use.
        if let DamFor::Water { m3 } = wants { if a_year_m3(r) * look.given(&LAKE_FILLS) < m3 { continue; } }
        let long = r.line.length_m();
        let Some(falls) = runs_down(land, &r.line) else { continue };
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
                DamFor::Power { .. } => a_year_m3(r) / wide,
            };
            likely.push((score, id, here));
        }
    }
    likely.sort_by(|a, b| b.0.total_cmp(&a.0).then((a.1, a.2.to_bits()).cmp(&(b.1, b.2.to_bits()))));
    likely.truncate(LIKELY);

    let mut best: Option<(f64, DamSite)> = None;
    for (_, reach, along_m) in likely {
        let r = &land.reaches[reach];
        for high_m in HEIGHTS_M {
            let Some(l) = lake(land, reach, Some(along_m), high_m) else { break };
            // A bank with slopes of one in two, a road on top; the abutments are steep, so its mean
            // height is some two thirds of the most.
            let earth = l.wide_m * high_m * high_m * 2.0 * 0.6 * bank;
            let kw = dam_kw(look, r, high_m, l.m3);
            // What a pound of earth gives, before anybody asks who lives there: only a place that is
            // better than the best so far is walked with the deeds in hand.
            let gives = |drowned: f64| match wants {
                DamFor::Water { m3 } => (l.m3 >= m3).then(|| m3 / (earth + drowned)),
                DamFor::Power { a_kw, most_kw } => { let worth = kw.min(most_kw) * a_kw / look.given(&WAITING).max(0.01); (worth > earth + drowned).then(|| worth - earth - drowned) }
            };
            let Some(before) = gives(0.0) else { continue };
            if best.as_ref().is_some_and(|b| before <= b.0) { continue; }
            let clears = GroundWork { clears: land.clears(&l.edge).into_iter().chain(land.clears(&l.dam)).collect(), ..GroundWork::default() };
            let Some(drowned) = crate::clearing_for(look, town, &clears, who, false) else { continue };
            let Some(after) = gives(drowned) else { continue };
            if best.as_ref().is_some_and(|b| after <= b.0) { continue; }
            best = Some((after, DamSite { reach, along_m, high_m, lake: l, kw, drowned }));
        }
    }
    best.map(|b| b.1)
}

/// The place of a dam that somebody has drawn: its river, how far along it stands, and how high the
/// water will be over the bed there. None where no river runs by it.
pub fn dam_at(land: &Land, dam: &Ring, level_m: f32) -> Option<(ReachId, f64, f64)> {
    const LOOKS_M: f64 = 4.0;
    let around = dam.bounds();
    // Where each river goes under the wall, from where to where along its line.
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
    let (reach, from, to) = land.reaches.iter().filter(|(_, r)| r.line.bounds().meets(&around)).filter_map(|(id, r)| under(r).map(|(a, b)| (id, a, b))).max_by(|a, b| (a.2 - a.1).total_cmp(&(b.2 - b.1)).then(b.0.cmp(&a.0)))?;
    let r = &land.reaches[reach];
    // The wall of water stands a step above the upper side of the bank.
    let foot = if runs_down(land, &r.line)? { from - LOOKS_M } else { to + LOOKS_M }.clamp(0.0, r.line.length_m());
    let high = level_m as f64 - land.height(r.line.at(foot)?.0) as f64;
    (high > 0.5).then_some((reach, foot, high))
}
