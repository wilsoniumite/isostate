//! Dams and the lakes behind them. A lake is as large as its valley makes it: one walks up
//! the stream from the dam and out to both sides until the ground is as high as the water
//! will stand.

use crate::names::Named;
use crate::project::Also;
use crate::{begin, given, ground};
use base::*;
use board::Look;
use facts::BuildKind;
use land::{GroundWork, Land, Plot, SiteUse};
use ways::LinePlan;

pub struct Lake {
    pub edge: Ring,
    pub level_m: f32,
    pub m3: f64,
    /// The outline of the dam itself, and where one comes to it.
    pub dam: Ring,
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
    let (first, last) = (r.line.0.first()?, r.line.0.last()?);
    // The line may be written from either end; water says which is down.
    let falls = land.height(*first) >= land.height(*last);
    let down = |m: f64| r.line.at(if falls { m } else { long - m });
    let dam_m = at_m.map_or(long * 0.9, |m| if falls { m } else { long - m }).clamp(0.0, long);
    let (foot, angle) = down(dam_m)?;
    let level = land.height(foot) as f64 + high_m;

    let (mut left, mut right) = (Vec::new(), Vec::new());
    let mut m3 = 0.0;
    let mut wide_at_dam = 0.0;
    let mut up = 0.0;
    while up <= dam_m {
        let (bed, angle) = down(dam_m - up)?;
        if land.height(bed) as f64 >= level { break; }
        // Square metres of water across, left and right of the bed.
        let (a, ma) = shore(land, bed, angle + maths::PI / 2.0, level)?;
        let (b, mb) = shore(land, bed, angle - maths::PI / 2.0, level)?;
        if up == 0.0 { wide_at_dam = a.far(b); }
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
    let middle = foot.step(below, thick / 2.0 + 2.0);
    let dam = Ring::rectangle(middle, wide_at_dam + 20.0, thick, below + maths::PI / 2.0);
    let gate = middle.step(below, thick / 2.0);
    Some(Lake { edge, level_m: level as f32, m3, dam, gate })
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

/// How much of a build a dam is: a lake is counted by what it holds, a power dam by its
/// river and its fall.
pub fn dam_size(look: &Look, build: BuildId, reach: ReachId, high_m: f64) -> Option<f64> {
    let b = look.facts.builds.get(build)?;
    let size = if b.kind == BuildKind::Public {
        lake(look.land, reach, None, high_m)?.m3 / 1_000_000.0
    } else {
        // Size 1 is ten megawatts. A cubic metre a second falling a metre gives 9.8 kW, and
        // turbines keep some nine tenths of it; gravity is the planet's own.
        let r = look.land.reaches.get(reach)?;
        let flow = r.flow.iter().map(|f| *f as f64).sum::<f64>() / 12.0;
        flow * high_m * 9.81 * look.facts.gravity.max(0.01) * 0.9 / 10_000.0
    };
    (size > 0.0).then_some(size)
}

/// Cubic metres a second that a lake adds at the top of a canal while the streams are low.
pub fn gives_m3_s(look: &Look, size: f64) -> f32 { (size * 1_000_000.0 / (look.given(&given::DRY_DAYS).max(1.0) * 86_400.0)) as f32 }

pub enum Feeds { NotNeeded, Lake(Box<Also>), Dry }

/// A canal that climbs over a hill loses two lockfuls to the valleys with every boat, and
/// in the dry months no stream up there makes it good. So it needs a lake above its top.
pub fn feeder(look: &Look, town: TownId, plan: &LinePlan, tonnes_a_day: f64) -> Feeds {
    // What the streams up there let pass by themselves. Without locks none is needed.
    let short = match look.ways.water_for(plan) {
        Some(passes) if passes < tonnes_a_day => tonnes_a_day - passes,
        _ => return Feeds::NotNeeded,
    };
    let top = plan.level_m.iter().copied().fold(f32::MIN, f32::max);
    let Some(build) = Named::of(look.facts).reservoir else { return Feeds::Dry };
    let Some(size) = look.facts.builds.get(build).map(|b| b.sizes) else { return Feeds::Dry };
    let boat = look.facts.way_kinds[plan.kind].carriers.iter().map(|c| c.carries_t).fold(1.0, f64::max);
    let needs = 2.0 * look.given(&given::LOCKFUL_M3) * (short / boat).max(1.0) * look.given(&given::DRY_DAYS);
    let summit = plan.level_m.iter().position(|l| *l == top).and_then(|i| plan.line.0.get(i)).copied().unwrap_or_default();

    // The nearest streams that run higher than the summit.
    let mut near: Vec<(f64, ReachId, f64)> = Vec::new();
    for (id, r) in look.land.reaches.iter() {
        let Some((spot, along, far)) = r.line.nearest(summit) else { continue };
        if far < 12_000.0 && look.land.height(spot) > top { near.push((far, id, along)); }
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (_, reach, along) in near.into_iter().take(6) {
        for high in [4.0, 6.0, 9.0, 13.0, 18.0, 25.0] {
            let Some(l) = lake(look.land, reach, Some(along), high) else { break };
            if l.m3 < needs { continue; }
            let work = look.land.ground_work(&l.dam, 0.0, look.facts);
            // Its earth is in the bill of the dam; here only who stands there.
            let work = GroundWork { clears: work.clears, level_m: work.level_m, ..GroundWork::default() };
            if ground::price(look, town, &[work.clone(), begin::drowned(look, &l.edge)], Party::Nobody).is_none() { break; }
            let Some(tract) = look.land.tract_at(l.gate) else { break };
            let plot = Plot { edge: l.dam, gate: l.gate, tract, work, to_boats_m: None, to_river_m: Some(0.0) };
            let also = Also { build, size: (l.m3 / 1_000_000.0).max(size[0]), plot, what: SiteUse::Reservoir, end: None, town, lake: Some((l.edge, l.level_m)) };
            return Feeds::Lake(Box::new(also));
        }
    }
    Feeds::Dry
}
