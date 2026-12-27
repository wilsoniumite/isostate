//! Which part of a region is an old country and which is empty.
//!
//! The two should meet where nature parts the land: at a sea, else a range of hills, else a
//! great river, else where the sky turns poorer (design page 15). One rule does all four.
//! Think of water rising round the heart of the best farmland: it takes the lowest rim
//! first, fills the next hollow, and stands still before every barrier. Every barrier is
//! reckoned in metres of a hill that would part people as much. The border is laid where
//! the step up to the next hollow is highest, among all places that leave about half of
//! the land on either side.

use crate::feeds::Feeds;
use crate::given::*;
use base::*;
use land::{Land, Wet};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

/// Tracts of the old country, by their ids.
pub(crate) fn old_half(land: &Land, feeds: &[Feeds], g: &Givens, chance: Chance) -> Vec<bool> {
    let n = land.tracts.len();
    let mut old = vec![false; n];
    let Some(heart) = heart(land, feeds, chance) else { return old };
    let home_m = land.tracts[heart].height_m as f64;
    let home_sky = feeds[heart.index()].sky.max(1e-6);
    let lakes: Vec<bool> = land
        .tracts
        .rows()
        .iter()
        .map(|t| t.is_water() && land.under(t.middle).is_some_and(|u| matches!(u.wet, Wet::Lake(_))))
        .collect();

    // How hard it is to come into a tract, in centimetres of hill: whole numbers, so that
    // the order is the same everywhere.
    let into = |to: TractId, over: Option<ReachId>| -> i64 {
        let t = &land.tracts[to];
        let water = if !t.is_water() { 0.0 } else if lakes[to.index()] { g.get(&SEA_PARTS) / 10.0 } else { g.get(&SEA_PARTS) };
        let climb = (t.height_m as f64 - home_m).max(0.0);
        let river = over.map_or(0.0, |r| land.reaches[r].wide_m as f64 * g.get(&RIVER_PARTS));
        let sky = g.get(&SKY_PARTS) * (1.0 - feeds[to.index()].sky / home_sky).clamp(0.0, 1.0);
        whole_number((water.max(climb).max(river).max(sky)) * 100.0)
    };

    let whole: i64 = land.in_use().filter(|(_, t)| !t.is_water()).map(|(_, t)| t.area_m2).sum();
    let mut met = vec![false; n];
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0i64, land.tracts[heart].key, heart)));
    met[heart.index()] = true;
    // In the order in which they were taken: how high the water stood, and how much land it
    // had covered by then.
    let mut taken: Vec<(TractId, i64, i64)> = Vec::new();
    let (mut high, mut covered) = (0i64, 0i64);
    while let Some(Reverse((level, _, id))) = heap.pop() {
        high = high.max(level);
        let t = &land.tracts[id];
        if !t.is_water() { covered += t.area_m2; }
        taken.push((id, high, covered));
        for b in &t.beside {
            if met.get(b.tract.index()).copied().unwrap_or(true) { continue; }
            if !land.tracts[b.tract].into.is_empty() { continue; }
            met[b.tract.index()] = true;
            heap.push(Reverse((into(b.tract, b.over).max(high), land.tracts[b.tract].key, b.tract)));
        }
    }

    // The highest step between a third and two thirds, the nearer to a half the better.
    let share = |c: i64| c as f64 / whole.max(1) as f64;
    let mut best: Option<(f64, usize)> = None;
    for i in 0..taken.len().saturating_sub(1) {
        let s = share(taken[i].2);
        if !(0.35..=0.65).contains(&s) { continue; }
        let step_m = (taken[i + 1].1 - taken[i].1) as f64 / 100.0;
        let worth = step_m * (1.0 - 2.0 * (s - 0.5).abs());
        if best.is_none_or(|b| worth > b.0) { best = Some((worth, i)); }
    }
    // Lower than this it is no barrier, and the land is simply full up to its half.
    let end = match best {
        Some((worth, i)) if worth >= g.get(&LEAST_BARRIER_M) => i,
        _ => taken.iter().position(|t| share(t.2) >= 0.5).unwrap_or(taken.len().saturating_sub(1)),
    };
    for (id, _, _) in &taken[..=end.min(taken.len() - 1)] { old[id.index()] = true; }
    fill(land, &mut old, whole);
    for (id, t) in land.tracts.iter() {
        if t.is_water() || !t.into.is_empty() { old[id.index()] = false; }
    }
    old
}

/// The old country where somebody has said on which land it lies ([`board::Beginning::old_land`]): all to which one can walk from
/// that spot, however large it is, and the islands that lie nearer to it than to any other land larger
/// than themselves.
pub(crate) fn from_sea_to_sea(land: &Land, at: Spot) -> Vec<bool> {
    let dry = |t: TractId| land.tracts[t].into.is_empty() && !land.tracts[t].is_water();
    let mut old = vec![false; land.tracts.len()];
    // A spot in a lake or a little way out at sea means the ground nearest to it.
    let nearest = || land.in_use().filter(|(id, _)| dry(*id)).min_by(|a, b| a.1.middle.far(at).total_cmp(&b.1.middle.far(at)).then(a.0.cmp(&b.0))).map(|t| t.0);
    let Some(first) = land.tract_at(at).filter(|t| dry(*t)).or_else(nearest) else { return old };
    let isle = crate::plan::isles(land, &dry);
    // Every land by the first of its tracts, with its ground and with those of its tracts that lie by the sea.
    let mut lands: BTreeMap<TractId, (i64, Vec<TractId>)> = BTreeMap::new();
    for (id, t) in land.in_use() {
        let Some(l) = isle[id.index()] else { continue };
        let l = lands.entry(l).or_default();
        l.0 += t.area_m2;
        if t.by_sea { l.1.push(id); }
    }
    let Some(home) = isle[first.index()] else { return old };
    let whole: i64 = lands.values().map(|l| l.0).sum();
    let apart = |a: &[TractId], b: &[TractId]| a.iter().flat_map(|x| b.iter().map(|y| land.tracts[*x].middle.far(land.tracts[*y].middle))).fold(f64::INFINITY, f64::min);
    let joins = |id: TractId, (m2, coast): &(i64, Vec<TractId>)| {
        // More than a twentieth of the land is no island off a coast.
        if id == home || *m2 * 20 > whole { return id == home; }
        let to_home = apart(coast, &lands[&home].1);
        lands.iter().all(|(o, l)| *o == id || *o == home || l.0 <= *m2 || apart(coast, &l.1) > to_home)
    };
    let of_it: Vec<TractId> = lands.iter().filter(|(id, l)| joins(**id, l)).map(|l| *l.0).collect();
    for (id, l) in isle.iter().enumerate() { old[id] = l.is_some_and(|l| of_it.contains(&l)); }
    old
}

/// Hills inside the old country were passed by because they are high. They belong to it all
/// the same: whatever is shut in by it and small is taken in.
fn fill(land: &Land, old: &mut [bool], whole: i64) {
    let n = old.len();
    let mut met = old.to_vec();
    for first in 0..n {
        if met[first] || !land.tracts[TractId::new(first)].into.is_empty() { continue; }
        met[first] = true;
        let mut list = vec![TractId::new(first)];
        let mut dry = 0i64;
        let mut i = 0;
        while i < list.len() {
            let t = &land.tracts[list[i]];
            i += 1;
            if !t.is_water() { dry += t.area_m2; }
            for b in &t.beside {
                if !met.get(b.tract.index()).copied().unwrap_or(true) {
                    met[b.tract.index()] = true;
                    list.push(b.tract);
                }
            }
        }
        // A twentieth of the land is a hill country and not a new world.
        if dry * 20 <= whole { for t in list { old[t.index()] = true; } }
    }
}

/// The middle of the best farmland: a tenth of the region's width, looked at from every
/// tenth. Two regions alike in soil may still begin in different places.
fn heart(land: &Land, feeds: &[Feeds], chance: Chance) -> Option<TractId> {
    let around = land.region.outline.bounds();
    const STEPS: i64 = 24;
    let wide = (around.hi.x as i64 - around.lo.x as i64).max(1);
    let tall = (around.hi.y as i64 - around.lo.y as i64).max(1);
    let cell = |s: Spot| {
        let x = ((s.x as i64 - around.lo.x as i64) * STEPS / wide).clamp(0, STEPS - 1);
        let y = ((s.y as i64 - around.lo.y as i64) * STEPS / tall).clamp(0, STEPS - 1);
        (y * STEPS + x) as usize
    };
    let mut sums = vec![0.0f64; (STEPS * STEPS) as usize];
    for (id, t) in land.in_use() { sums[cell(t.middle)] += feeds[id.index()].people; }
    let mut best: Option<(f64, i64, i64)> = None;
    for y in 0..STEPS {
        for x in 0..STEPS {
            let mut sum = 0.0;
            for (dy, dx) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dy, dx))) {
                let (x, y) = (x + dx, y + dy);
                if (0..STEPS).contains(&x) && (0..STEPS).contains(&y) { sum += sums[(y * STEPS + x) as usize]; }
            }
            let worth = sum * chance.why("the heart of the old country").nth(y * STEPS + x).around(1.0, 0.1);
            if sum > 0.0 && best.is_none_or(|b| worth > b.0) { best = Some((worth, x, y)); }
        }
    }
    let (_, x, y) = best?;
    let best_within = |boxes: i64| {
        land.in_use()
            .filter(|(_, t)| {
                let at = cell(t.middle) as i64;
                (at % STEPS - x).abs() <= boxes && (at / STEPS - y).abs() <= boxes && !t.is_water()
            })
            .max_by(|a, b| feeds[a.0.index()].people.total_cmp(&feeds[b.0.index()].people).then(b.0.cmp(&a.0)))
            .map(|t| t.0)
    };
    // In a small region a tract is wider than a box, and the box in the middle can be one in
    // which no tract has its own middle. Then the best of those round it, for whose sake it was
    // chosen. Without that nobody lived there at all.
    best_within(0).or_else(|| best_within(1))
}

fn whole_number(x: f64) -> i64 { (x + 0.5).floor() as i64 }
