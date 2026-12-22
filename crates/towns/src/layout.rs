//! Where a street goes.
//!
//! The high street is the old road. Lanes leave it a little crooked, and follow a hedge
//! where there is one. Rows and grids are straight, because one owner lays them all out
//! at once; curves and closes come when the houses have gardens and people have wheels.
//! Whatever the plan, a street keeps off water, walls and other streets' gardens, does not
//! climb if it can help it, and ends in the next street if it comes to one.

use crate::given::*;
use base::geo::Bounds;
use base::*;
use land::{Land, SiteUse, StreetPlan, Wet};

/// A street that lies there already.
#[derive(Clone, Debug)]
pub(crate) struct Laid { pub line: Line, pub deep_m: f64, pub around: Bounds }

impl Laid {
    pub fn new(line: Line, deep_m: f64) -> Laid {
        let around = line.bounds();
        Laid { line, deep_m, around }
    }
}

/// Metres between two looks at the ground.
const LOOK_M: f64 = 20.0;

fn dry(land: &Land, at: Spot) -> bool { land.under(at).is_some_and(|u| u.wet == Wet::Dry) }

/// The old road out of a town: always on towards where it leads, and round what is steep.
pub(crate) fn road(land: &Land, from: Spot, toward: f64, long_m: f64, luck: Chance) -> Option<Line> {
    const STEP_M: f64 = 40.0;
    let mut line = vec![from];
    let (mut at, mut heading, mut gone) = (from, toward, 0.0);
    let mut i = 0i64;
    while gone < long_m {
        let high = land.height(at) as f64;
        let mut best: Option<(f64, f64, Spot)> = None;
        for turn in [-0.35, -0.17, 0.0, 0.17, 0.35] {
            let h = heading + turn;
            let to = at.step(h, STEP_M);
            if !dry(land, to) { continue; }
            let climb = (land.height(to) as f64 - high).abs() / STEP_M;
            let off = angle_between(h, toward).abs();
            let whim = luck.why("a bend in the road").nth(i * 8 + (turn * 10.0) as i64).between(0.0, 0.12);
            let worth = climb * 6.0 + off * 0.5 + whim;
            if best.is_none_or(|b| worth < b.0) { best = Some((worth, h, to)); }
        }
        let Some((_, h, to)) = best else { break };
        heading = h;
        at = to;
        gone += STEP_M;
        i += 1;
        line.push(to);
    }
    (gone >= STREET_LEAST_M.value).then_some(Line(line))
}

/// From -PI to PI.
fn angle_between(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(maths::TAU);
    if d > maths::PI { d - maths::TAU } else { d }
}

/// Along the water in front of a town: the bank of a river, or the shore.
pub(crate) fn quay(land: &Land, at: Spot, long_m: f64) -> Option<Line> {
    let (wet, far) = land.boats_from(at)?;
    if far > 500.0 { return None; }
    const OFF_M: f64 = 10.0;
    if let Wet::River(id) = wet {
        let r = &land.reaches[id];
        let (on, along, _) = r.line.nearest(at)?;
        let whole = r.line.length_m();
        let (from, to) = ((along - long_m / 2.0).max(0.0), (along + long_m / 2.0).min(whole));
        // On the town's side of the river.
        let (_, angle) = r.line.at(along)?;
        let left = at.side(on, on.step(angle, 100.0)) > 0;
        let side = if left { maths::PI / 2.0 } else { -maths::PI / 2.0 };
        let mut line = Vec::new();
        let mut m = from;
        while m <= to {
            if let Some((s, a)) = r.line.at(m) {
                let bank = s.step(a + side, r.wide_m as f64 / 2.0 + OFF_M);
                if dry(land, bank) { line.push(bank); } else if line.len() > 2 { break } else { line.clear() }
            }
            m += 30.0;
        }
        let line = Line(line);
        return (line.length_m() >= STREET_LEAST_M.value).then_some(line);
    }
    // A shore has no line to go by: walk along it with one foot nearly in the water.
    let (edge, angle) = crate::place::shore_from(land, at, 600.0)?;
    let inland = angle + maths::PI;
    let start = close_to_water(land, edge.step(inland, OFF_M * 2.0), inland)?;
    let mut halves: [Vec<Spot>; 2] = [Vec::new(), Vec::new()];
    for (h, turn) in [(0, maths::PI / 2.0), (1, -maths::PI / 2.0)] {
        let mut s = start;
        for _ in 0..(long_m / 2.0 / 30.0) as usize {
            let Some(next) = close_to_water(land, s.step(inland + turn, 30.0), inland) else { break };
            if next.far(s) > 75.0 { break; }
            halves[h].push(next);
            s = next;
        }
    }
    let [left, right] = halves;
    let mut line: Vec<Spot> = left.into_iter().rev().collect();
    line.push(start);
    line.extend(right);
    let line = Line(line);
    (line.length_m() >= STREET_LEAST_M.value).then_some(line)
}

/// The last dry spot before the water, coming from inland.
fn close_to_water(land: &Land, from: Spot, inland: f64) -> Option<Spot> {
    const STEP_M: f64 = 10.0;
    let mut s = from;
    for _ in 0..8 {
        if dry(land, s) { break; }
        s = s.step(inland, STEP_M);
    }
    if !dry(land, s) { return None; }
    for _ in 0..8 {
        let out = s.step(inland + maths::PI, STEP_M);
        if !dry(land, out.step(inland + maths::PI, STEP_M)) { break; }
        s = out;
    }
    Some(s)
}

/// The edge of a piece of land, from the corner nearest to a spot, going the way that is
/// wanted: an old hedge, a stream, the foot of a hill.
fn hedge(land: &Land, at: Spot, heading: f64, long_m: f64) -> Option<Line> {
    let ring = &land.tracts[land.tract_at(at)?].edge.0;
    let n = ring.len();
    let i = (0..n).min_by(|a, b| ring[*a].far(at).total_cmp(&ring[*b].far(at)).then(a.cmp(b)))?;
    if ring[i].far(at) > 60.0 { return None; }
    let way = |to: Spot| angle_between(maths::atan2(to.y as f64 - at.y as f64, to.x as f64 - at.x as f64), heading).abs();
    let (on, back) = (ring[(i + 1) % n], ring[(i + n - 1) % n]);
    let forth = way(on) <= way(back);
    if way(if forth { on } else { back }) > 0.9 { return None; }
    let mut line = vec![at];
    let mut gone = 0.0;
    let mut k = i;
    for _ in 0..n {
        k = if forth { (k + 1) % n } else { (k + n - 1) % n };
        let last = line[line.len() - 1];
        let step = last.far(ring[k]);
        if step < 8.0 { continue; }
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
    const STEP_M: f64 = 40.0;
    let steps = (long_m / STEP_M).round().max(2.0) as i64;
    let mut line = vec![from];
    let mut at = from;
    match plan {
        StreetPlan::OldRoad | StreetPlan::Quay => return road(land, from, heading, long_m, luck),
        StreetPlan::Lane => {
            if let Some(l) = hedge(land, from, heading, long_m) { return Some(l); }
            let mut h = heading;
            for i in 0..steps {
                h = heading + angle_between(h, heading) * 0.6 + luck.why("a crook in the lane").nth(i).between(-0.28, 0.28);
                at = at.step(h, STEP_M);
                line.push(at);
            }
        }
        StreetPlan::Row | StreetPlan::Grid => {
            for i in 1..=steps { line.push(from.step(heading, STEP_M * i as f64)); }
        }
        StreetPlan::Curve | StreetPlan::Close => {
            let round_m = luck.why("how round").between(110.0, 320.0);
            let left = luck.why("which way round").happens(0.5);
            let turn = if left { STEP_M / round_m } else { -STEP_M / round_m };
            let mut h = heading;
            for _ in 0..steps {
                at = at.step(h, STEP_M);
                h += turn;
                line.push(at);
            }
        }
    }
    Some(Line(line))
}

/// What is wanted of a new street.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wanted { pub plan: StreetPlan, pub long_m: f64, pub deep_m: f64 }

/// The best place for a street that leaves one that is there, or goes on from its end.
/// `worth` says how much better one spot is than another, in pounds a room a year or
/// whatever the asker reckons in; `climbs` what a slope of one in one takes off it.
pub(crate) fn branch(land: &Land, day: Day, laid: &[Laid], parent: usize, wanted: &Wanted, worth: &dyn Fn(Spot) -> f64, climbs: f64, luck: Chance) -> Option<Line> {
    let from = &laid[parent];
    let whole = from.line.length_m();
    let gap = 2.0 * wanted.deep_m + 12.0;
    let mut starts: Vec<(Spot, f64)> = Vec::new();
    let mut m = gap * luck.why("where the first one leaves").between(0.3, 0.9);
    while m < whole {
        if let Some((s, angle)) = from.line.at(m) {
            for side in [1.0, -1.0] { starts.push((s, angle + side * maths::PI / 2.0)); }
        }
        m += gap;
    }
    // On from either end, as the town grows outward along its roads.
    if let (Some((a, ha)), Some((b, hb))) = (from.line.at(0.0), from.line.at(whole)) {
        starts.push((a, ha + maths::PI));
        starts.push((b, hb));
    }
    let mut best: Option<(f64, Line)> = None;
    for (i, (s, heading)) in starts.into_iter().enumerate() {
        let luck = luck.why("one way to lay it").nth(i as i64);
        let bend = if matches!(wanted.plan, StreetPlan::Lane) { luck.why("at an angle").between(-0.4, 0.4) } else { 0.0 };
        let Some(line) = shape(land, wanted.plan, s, heading + bend, wanted.long_m, luck) else { continue };
        let Some((line, climb)) = fit(land, day, laid, parent, line, wanted.deep_m) else { continue };
        let Some((middle, _)) = line.at(line.length_m() / 2.0) else { continue };
        let good = worth(middle) - climb * climbs;
        if best.as_ref().is_none_or(|b| good > b.0) { best = Some((good, line)); }
    }
    best.map(|b| b.1)
}

/// Goes along a line and cuts it off where it can go no further. None if too little is
/// left. With the usual slope along it.
fn fit(land: &Land, day: Day, laid: &[Laid], parent: usize, line: Line, deep_m: f64) -> Option<(Line, f64)> {
    let long = line.length_m();
    let reach = line.bounds().grown(deep_m);
    let sites: Vec<SiteId> = land
        .sites_in(&reach, day)
        .into_iter()
        .filter(|s| !matches!(land.sites[*s].what, SiteUse::Way(_) | SiteUse::Park))
        .collect();
    let near: Vec<(usize, &Laid)> = laid.iter().enumerate().filter(|(_, l)| l.around.meets(&reach.grown(l.deep_m))).collect();
    let mut out: Vec<Spot> = vec![*line.0.first()?];
    let (mut climbed, mut last_high) = (0.0, land.height(out[0]) as f64);
    let (mut corner, mut gone) = (1usize, 0.0);
    let mut m = LOOK_M;
    let mut met: Option<Spot> = None;
    while m <= long + 0.5 * LOOK_M {
        let at_m = m.min(long);
        let (s, heading) = line.at(at_m)?;
        if !dry(land, s) || sites.iter().any(|id| land.sites[*id].edge.holds(s)) { break; }
        let mut shut = false;
        for (i, l) in &near {
            let keeps = (deep_m + l.deep_m) * 0.75;
            // It leaves its own street at a corner, so there it may be close.
            let keeps = if *i == parent { keeps.min(at_m * 0.7) } else { keeps };
            if !l.around.grown(keeps).holds(s) { continue; }
            let Some((on, _, far)) = l.line.nearest(s) else { continue };
            if far >= keeps { continue; }
            let to = maths::atan2(on.y as f64 - s.y as f64, on.x as f64 - s.x as f64);
            // Straight at another street: go on to it and end there. Beside it: stop.
            if *i != parent && (far < 1.0 || angle_between(to, heading).abs() < 0.8) { met = Some(on); }
            shut = true;
        }
        if shut { break; }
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
        if at_m >= long { break; }
        m += LOOK_M;
    }
    out.extend(met);
    out.dedup();
    let line = Line(out);
    let kept = line.length_m();
    (line.0.len() >= 2 && kept >= STREET_LEAST_M.value.min(long * 0.8)).then(|| (line, climbed / kept.max(1.0)))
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

/// May a street lie on this line? The same looks as for any other. `leaves` is the street it
/// goes on from, if it goes on from one.
pub(crate) fn may_lie(land: &Land, day: Day, laid: &[Laid], leaves: Option<usize>, line: Line, deep_m: f64) -> Option<Line> {
    fit(land, day, laid, leaves.unwrap_or(usize::MAX), line, deep_m).map(|f| f.0)
}

/// The ground that a street and its plots take, by tract, in whole square metres.
pub(crate) fn ground_under(land: &Land, line: &Line, deep_m: f64, sides: u32) -> Vec<(TractId, i64)> {
    let long = line.length_m();
    let mut looks: Vec<(TractId, f64)> = Vec::new();
    let mut m = LOOK_M / 2.0;
    while m < long.max(LOOK_M) {
        if let Some((s, angle)) = line.at(m.min(long)) {
            for side in [1.0, -1.0] {
                let Some(t) = land.tract_at(s.step(angle + side * maths::PI / 2.0, deep_m / 2.0)) else { continue };
                match looks.iter_mut().find(|l| l.0 == t) {
                    Some(l) => l.1 += 1.0,
                    None => looks.push((t, 1.0)),
                }
            }
        }
        m += LOOK_M;
    }
    looks.sort_by_key(|l| l.0);
    let whole = (long * deep_m * sides as f64) as i64;
    let shares = share_out(whole, &looks.iter().map(|l| l.1).collect::<Vec<_>>());
    looks.into_iter().zip(shares).map(|(l, m2)| (l.0, m2)).filter(|x| x.1 > 0).collect()
}

/// Metres of plots on both sides, or on one where the other is water.
pub(crate) fn sides(plan: StreetPlan) -> u32 { if plan == StreetPlan::Quay { 1 } else { 2 } }
