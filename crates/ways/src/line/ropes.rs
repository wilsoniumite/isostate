//! Wagons on a rope, up a slope that is too steep for a train (design page 8).
//!
//! A pit lies on a hill, a quay under one. The line that leads there with the slopes of a railway winds
//! round the hill for miles, or goes into it. Instead the wagons can be hung on a rope at the
//! foot and wound up the straight way by an engine at the top. That takes an engine house, a rope
//! that wears out in a year or two, two hands who mind it, and the time in which a train is taken apart
//! and put together again. So it is held against the best line without one, by what both cost to build
//! and to use, and only where one of its ends lies well above or below the country round it.

use super::bill::Bill;
use super::{height_there, look_for_from};
use crate::given::*;
use crate::kept::in_cm;
use crate::relief::{BEYOND, WET};
use crate::{LineAsk, LinePlan, LinePrices, Piece, PieceWhat, Ways};
use base::*;
use facts::Catalogue;
use land::{Clears, GroundWork, Land, SiteUse};
use std::collections::BTreeMap;

/// Ways round from the end in which one looks for a foot of the slope, and how far off it may lie.
const ROUND: usize = 24;
const FAR_M: [f64; 7] = [120.0, 200.0, 320.0, 500.0, 750.0, 1100.0, 1600.0];
/// A rise that is not worth an engine.
const LEAST_RISE_M: f64 = 30.0;
/// So many of the best are gone on from with the finder.
const TRIED: usize = 2;
/// How closely the ground under the slope is looked at.
const LOOKS_M: f64 = 25.0;

/// The straight way from an end of the line to the other end of the rope.
struct Slope {
    /// Which end of the line it begins at.
    end: usize,
    foot: Spot,
    /// Heights from there to the foot, evenly spread.
    high: Vec<f64>,
    work: GroundWork,
    guess: f64,
    /// What it costs with all who will use it, and at least what is still to come.
    seems: f64,
}

/// Pounds to build a line and to use it for as long as it lasts.
fn whole(ask: &LineAsk, plan: &LinePlan) -> f64 {
    let ropes = plan.pieces.iter().filter(|p| p.what == PieceWhat::Rope).count() as f64;
    plan.guess + ask.use_km * (plan.length_m / 1000.0 + ropes * ROPE_KM.value) + ask.use_m_up * (plan.climb_m[0] + plan.climb_m[1]) as f64 / 2.0
}

/// The best line with a rope at one of its ends, if there is one that is better than the best without.
pub(super) fn with_rope(w: &Ways, land: &Land, all: &Catalogue, ask: &LineAsk, prices: &dyn LinePrices, plain: Option<&LinePlan>) -> Option<LinePlan> {
    let _step = watch!("is there a slope for a rope");
    let kind = all.way_kinds.get(ask.kind)?;
    let rope = kind.rope.filter(|r| ask.known.contains(r))?;
    if !ask.via.is_empty() { return None; }
    let bill = Bill::new(all, ask, prices)?;
    let relief = w.relief(land);
    let ends = [ask.from, ask.to];
    let highs = ends.map(|e| height_there(w, land, relief, e));
    let far = ends[0].far(ends[1]);
    let to_beat = plain.map_or(f64::INFINITY, |p| whole(ask, p));
    // The least that a metre costs, and the least that the rest of the line can come to. Where the line
    // without a rope goes most of the way over old rails, the other may do so too.
    let own = plain.is_none_or(|p| p.length_m >= 0.8 * far);
    let metre = bill.metre * if own { 0.95 } else { 0.1 };
    let least = |from: Spot, high: f64, to: usize| from.far(ends[to]).max((high - highs[to]).abs() / bill.steepest) * (bill.run + metre) + bill.hauled(high - highs[to]);
    // In flat country, or where the best line without one is hardly dearer than there, nobody looks.
    if to_beat - least(ends[0], highs[0], 1) < prices.crossing(rope, FAR_M[0]) { return None; }

    let mut slopes: Vec<Slope> = Vec::new();
    for end in 0..2 {
        for i in 0..ROUND {
            for metres in FAR_M {
                if metres > far * 0.8 { continue; }
                let foot = ends[end].step(maths::TAU * i as f64 / ROUND as f64, metres);
                if relief.what(foot.x as f64, foot.y as f64) & (BEYOND | WET) != 0 { continue; }
                let high = land.height(foot) as f64;
                let rise = (high - highs[end]).abs();
                if rise < LEAST_RISE_M || rise > metres * ROPE_STEEPEST.value || rise < metres * bill.steepest * 1.5 { continue; }
                let built = prices.crossing(rope, metres);
                if !built.is_finite() { continue; }
                let uses = bill.run * (metres + ROPE_KM.value * 1000.0) + bill.hauled(rise);
                let rest = least(foot, high, 1 - end);
                if built + metres * bill.metre + uses + rest >= to_beat { continue; }
                let Some((work, earth, high)) = under(land, relief, &bill, ends[end], foot, [highs[end], high]) else { continue };
                let guess = built + metres * bill.metre + earth;
                let seems = guess + uses + rest;
                if seems < to_beat && guess <= ask.most { slopes.push(Slope { end, foot, high, work, guess, seems }); }
            }
        }
    }
    slopes.sort_by(|a, b| a.seems.total_cmp(&b.seems).then(a.foot.cmp(&b.foot)));
    let mut best: Option<(f64, LinePlan)> = None;
    let mut tried: Vec<Spot> = Vec::new();
    for s in slopes {
        if tried.len() >= TRIED || s.seems >= best.as_ref().map_or(to_beat, |b| b.0) { break; }
        // Two feet close beside one another are one.
        if tried.iter().any(|t| t.far(s.foot) < 150.0) { continue; }
        tried.push(s.foot);
        let (from, other) = (ends[s.end], ends[1 - s.end]);
        let long = from.far(s.foot);
        let heading = [(s.foot.x as f64 - from.x as f64) / geo::CM_IN_M / long, (s.foot.y as f64 - from.y as f64) / geo::CM_IN_M / long];
        let on = LineAsk { from: s.foot, to: other, most: ask.most - s.guess, ..ask.clone() };
        let _step = watch!("a line with a rope");
        let Some(rest) = look_for_from(w, land, all, &on, prices, Some((heading, long))) else { continue };
        // One that begins somewhere else, because an old line leads on, does not meet the rope.
        if rest.line.0.first().is_none_or(|f| f.far(s.foot) > 1.0) { continue; }
        let plan = joined(from, &s, rest);
        let plan = if s.end == 0 { plan } else { turned(plan) };
        let cost = whole(ask, &plan);
        if cost < best.as_ref().map_or(to_beat, |b| b.0) { best = Some((cost, plan)); }
    }
    best.map(|b| b.1)
}

/// The heights of a slope, which keeps to the ground as far as a rope can: it goes up and never down again,
/// and nowhere steeper than wagons are wound.
fn heights(land: &Land, from: Spot, to: Spot, ends: [f64; 2], n: usize) -> Vec<f64> {
    let each = from.far(to) / n as f64;
    let up = ends[1] > ends[0];
    let sign = if up { 1.0 } else { -1.0 };
    let ground: Vec<f64> = (0..=n).map(|i| if i == 0 { ends[0] } else if i == n { ends[1] } else { land.height(from.toward(to, i as f64 / n as f64)) as f64 }).collect();
    // The mean of what lies round about, as the navvies leave it.
    let mut out: Vec<f64> = (0..=n).map(|i| if i == 0 || i == n { ground[i] } else { (ground[i - 1] + 2.0 * ground[i] + ground[i + 1]) / 4.0 }).collect();
    let most = each * ROPE_STEEPEST.value * 1.2;
    for i in 1..n { out[i] = out[i - 1] + (sign * (out[i] - out[i - 1])).clamp(0.0, most) * sign; }
    for i in (1..n).rev() { out[i] = out[i + 1] - (sign * (out[i + 1] - out[i])).clamp(0.0, most) * sign; }
    out
}

/// The earth under a slope, whose ground it takes, and pounds for both; and its heights. None where it
/// would go through walls or water, or so high over the ground or deep in it that it is no slope any more.
fn under(land: &Land, relief: &crate::relief::Relief, bill: &Bill, from: Spot, to: Spot, high: [f64; 2]) -> Option<(GroundWork, f64, Vec<f64>)> {
    let long = from.far(to);
    let n = (long / LOOKS_M).ceil().max(2.0) as usize;
    let each = long / n as f64;
    let level = heights(land, from, to, high, n);
    let mut work = GroundWork::default();
    let mut cut: BTreeMap<RockId, f64> = BTreeMap::new();
    let (mut pounds, mut dug) = (0.0, 0.0);
    for i in 0..n {
        let t = (i as f64 + 0.5) / n as f64;
        let at = from.toward(to, t);
        let look = relief.look(at.x as f64, at.y as f64);
        if look.what & (BEYOND | WET) != 0 { return None; }
        let off = (level[i] + level[i + 1]) / 2.0 - land.height(at) as f64;
        if off.abs() > bill.kind.deepest_cut_m { return None; }
        // The gate stands in the wall of its own yard.
        let price = match bill.ground(at) { Some(p) => p, None if at.far(from) < 40.0 => 0.0, None => return None };
        let e = bill.earth(off, 0.0, look.cover);
        for (rock, m3) in [(bill.soft_rock, e.soft), (RockId(look.rock as u32), e.hard)] { if m3 > 0.0 { *cut.entry(rock).or_default() += m3 * each; } }
        dug += (e.soft + e.hard) * each;
        work.fill_m3 += e.bank * each;
        pounds += each * (bill.earth_price(&e, look.rock, 0.0) + e.wide * price);
    }
    if !pounds.is_finite() { return None; }
    work.cut_m3 = cut.into_iter().collect();
    work.carried_m = long / 3.0;
    work.over_t = (dug - work.fill_m3).abs() * land::FILL_T_M3.value;
    work.level_m = ((high[0] + high[1]) / 2.0) as f32;
    if bill.fill.is_finite() { pounds += (work.fill_m3 - dug).max(0.0) * bill.fill; }
    // Two ways may cross, and whoever asks for the line has the yard at its end.
    work.clears = land.clears(&Line(vec![from, to]).strip(bill.wide));
    let own = |s: &SiteId| land.sites[*s].gate.far(from) <= 40.0 || land.sites[*s].edge.holds(from);
    work.clears.retain(|c| !matches!(c, Clears::Site(s) if own(s) || matches!(land.sites[*s].what, SiteUse::Way(_))));
    Some((work, pounds, level))
}

/// The slope and the line that goes on from its other end, as one.
fn joined(from: Spot, s: &Slope, rest: LinePlan) -> LinePlan {
    let long = from.far(s.foot);
    let n = s.high.len() - 1;
    let mut line: Vec<Spot> = (0..n).map(|i| from.toward(s.foot, i as f64 / n as f64)).collect();
    let mut level_m: Vec<f32> = (0..n).map(|i| in_cm(s.high[i])).collect();
    line.extend(rest.line.0);
    level_m.extend(rest.level_m);
    let mut pieces = vec![Piece { what: PieceWhat::Rope, from_m: 0.0, to_m: long as f32, high_m: (s.high[n] - s.high[0]).abs() as f32, material: None }];
    pieces.extend(rest.pieces.into_iter().map(|p| Piece { from_m: p.from_m + long as f32, to_m: p.to_m + long as f32, ..p }));
    let rise = (s.high[n] - s.high[0]) as f32;
    LinePlan {
        line: Line(line),
        level_m,
        pieces,
        length_m: rest.length_m + long,
        climb_m: [rest.climb_m[0] + rise.max(0.0), rest.climb_m[1] + (-rise).max(0.0)],
        work: both(&s.work, rest.work),
        guess: rest.guess + s.guess,
        ..rest
    }
}

fn both(a: &GroundWork, b: GroundWork) -> GroundWork {
    let mut cut: BTreeMap<RockId, f64> = BTreeMap::new();
    for (rock, m3) in a.cut_m3.iter().chain(&b.cut_m3) { *cut.entry(*rock).or_default() += m3; }
    let fill_m3 = a.fill_m3 + b.fill_m3;
    let mut clears = b.clears;
    for c in &a.clears {
        let same = clears.iter_mut().find(|x| match (&**x, c) {
            (Clears::Field { tract, what, holder, .. }, Clears::Field { tract: t, what: w, holder: h, .. }) => tract == t && what == w && holder == h,
            (Clears::Houses { street, .. }, Clears::Houses { street: s, .. }) => street == s,
            (Clears::Site(x), Clears::Site(y)) => x == y,
            _ => false,
        });
        match (same, c) {
            (Some(Clears::Field { m2, .. }), Clears::Field { m2: more, .. }) => *m2 += more,
            (Some(Clears::Houses { count, .. }), Clears::Houses { count: more, .. }) => *count = (*count).max(*more),
            (Some(_), _) => {}
            (None, _) => clears.push(*c),
        }
    }
    GroundWork {
        cut_m3: cut.into_iter().collect(),
        fill_m3,
        carried_m: if fill_m3 > 0.0 { (a.carried_m * a.fill_m3 + b.carried_m * b.fill_m3) / fill_m3 } else { 0.0 },
        over_t: a.over_t + b.over_t,
        clears,
        ..b
    }
}

/// The same line from its other end.
fn turned(mut p: LinePlan) -> LinePlan {
    let long = p.length_m as f32;
    p.line.0.reverse();
    p.level_m.reverse();
    p.pieces.reverse();
    for x in &mut p.pieces { (x.from_m, x.to_m) = ((long - x.to_m).max(0.0), long - x.from_m); }
    p.climb_m.reverse();
    p
}
