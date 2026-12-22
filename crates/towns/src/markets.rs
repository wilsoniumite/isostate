//! Where the market towns of an old country stand, and which land sells in which.
//!
//! Centuries of founding are gone through in one go, by the same sum that founds a town in
//! a game: a market is held where the walking and carting it saves the people round about
//! is worth more than the hands that keep it. The place that would save most comes first,
//! then the next with that one there, until no place is left that would keep its hands. So
//! nobody says how many towns there are. Rich land has them close together, and a moor has
//! one on each side of it.

use crate::given::*;
use crate::place::{Cause, Place};
use base::*;
use land::Land;
use rayon::prelude::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Tracts by where they lie, in boxes a few kilometres wide, to find what is near.
pub(crate) struct Around { lo: (f64, f64), step: f64, wide: i64, tall: i64, boxes: Vec<Vec<u32>>, at: Vec<(f64, f64)> }

impl Around {
    pub fn new(at: Vec<(f64, f64)>, step: f64) -> Around {
        let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        for (x, y) in &at {
            lo = (lo.0.min(*x), lo.1.min(*y));
            hi = (hi.0.max(*x), hi.1.max(*y));
        }
        if at.is_empty() { (lo, hi) = ((0.0, 0.0), (0.0, 0.0)); }
        let wide = ((hi.0 - lo.0) / step) as i64 + 1;
        let tall = ((hi.1 - lo.1) / step) as i64 + 1;
        let mut boxes = vec![Vec::new(); (wide * tall) as usize];
        for (i, (x, y)) in at.iter().enumerate() {
            boxes[(((y - lo.1) / step) as i64 * wide + ((x - lo.0) / step) as i64) as usize].push(i as u32);
        }
        Around { lo, step, wide, tall, boxes, at }
    }
    /// Everything within so many kilometres, with how far it is.
    pub fn within(&self, x: f64, y: f64, km: f64, mut f: impl FnMut(usize, f64)) {
        let cell = |v: f64, lo: f64, n: i64| (((v - lo) / self.step).floor() as i64).clamp(0, n - 1);
        for by in cell(y - km, self.lo.1, self.tall)..=cell(y + km, self.lo.1, self.tall) {
            for bx in cell(x - km, self.lo.0, self.wide)..=cell(x + km, self.lo.0, self.wide) {
                for i in &self.boxes[(by * self.wide + bx) as usize] {
                    let (ox, oy) = self.at[*i as usize];
                    let d = maths::hypot(ox - x, oy - y);
                    if d <= km { f(*i as usize, d); }
                }
            }
        }
    }
}

/// Hours a year that a head in the country spends for each kilometre between it and its
/// market, walking there and sending carts. An hour's walk is worth less than an hour's
/// pay.
pub(crate) fn hours_a_km(g: &Givens) -> f64 {
    2.0 * g.get(&MARKET_TRIPS) / g.get(&WALKS_KMH) * g.get(&HOUR_WORTH) + g.get(&TONNES_A_HEAD) * g.get(&CART_HOURS)
}

/// Hours a year of the hands that keep a market.
pub(crate) fn keep_hours(g: &Givens) -> f64 { g.get(&MARKET_HANDS) * g.get(&cost::YEAR_HOURS) }

/// A market of the old country: its tract, and how far the next one was when it was held
/// for the first time.
pub(crate) struct Chosen { pub tract: TractId, pub next_km: f64 }

/// `people` and `places` go by the place in `tracts`.
pub(crate) fn choose(land: &Land, tracts: &[TractId], people: &[f64], places: &[Place], g: &Givens, chance: Chance) -> Vec<Chosen> {
    let at: Vec<(f64, f64)> = tracts.iter().map(|t| land.tracts[*t].middle.km()).collect();
    let around = Around::new(at.clone(), 5.0);
    let (each, winds, far) = (hours_a_km(g), g.get(&WINDS), g.get(&FAR_KM));
    let keep = keep_hours(g);
    let mut now = vec![far; tracts.len()];
    // People do not all see the same worth in a place, and old chances count.
    let favour: Vec<f64> = tracts
        .iter()
        .zip(places)
        .map(|(t, p)| {
            let t = &land.tracts[*t];
            let level = 1.0 - 0.7 * maths::ease(0.04, 0.2, t.slope as f64);
            (1.0 + p.pull(g)) * level * chance.who(t.key).why("a good place for a market").around(1.0, 0.08)
        })
        .collect();
    let saves = |i: usize, now: &[f64]| -> f64 {
        let mut sum = 0.0;
        around.within(at[i].0, at[i].1, far / winds, |j, d| sum += people[j] * (now[j] - d * winds).max(0.0));
        sum * each * favour[i]
    };
    // What a market would save only shrinks as others are held. So the best by an old sum is
    // reckoned afresh, and if it is still best it is the best of all.
    let first: Vec<(i64, Reverse<usize>)> = (0..tracts.len()).into_par_iter().map(|i| (saves(i, &now) as i64, Reverse(i))).collect();
    let mut heap: BinaryHeap<(i64, Reverse<usize>)> = first.into_iter().filter(|f| f.0 as f64 >= keep).collect();
    let mut out = Vec::new();
    while let Some((_, Reverse(i))) = heap.pop() {
        let fresh = saves(i, &now);
        if fresh < keep { continue; }
        let fresh = (fresh as i64, Reverse(i));
        if heap.peek().is_some_and(|next| *next > fresh) {
            heap.push(fresh);
            continue;
        }
        out.push(Chosen { tract: tracts[i], next_km: now[i] / winds });
        around.within(at[i].0, at[i].1, far / winds, |j, d| now[j] = now[j].min(d * winds));
    }
    out
}

/// Which market is nearest to each tract, over the ground as it is: hills and rivers count,
/// so the borders fall along them. By the place of the market in the list.
pub(crate) fn areas(land: &Land, markets: &[TractId], open: &dyn Fn(TractId) -> bool) -> Vec<Option<(u32, f32)>> {
    let mut near: Vec<Option<(u32, f32)>> = vec![None; land.tracts.len()];
    // Metres, whole ones.
    let mut heap: BinaryHeap<Reverse<(i64, u32, TractId)>> = markets.iter().enumerate().map(|(i, t)| Reverse((0, i as u32, *t))).collect();
    while let Some(Reverse((far, who, id))) = heap.pop() {
        if near[id.index()].is_some() { continue; }
        near[id.index()] = Some((who, far as f32 / 1000.0));
        let t = &land.tracts[id];
        for b in &t.beside {
            if near.get(b.tract.index()).is_none_or(|n| n.is_some()) || !open(b.tract) { continue; }
            let o = &land.tracts[b.tract];
            let climb = (o.height_m as f64 - t.height_m as f64).abs();
            // A river that nobody can wade is an hour's wait for the ferry.
            let river = b.over.map_or(0.0, |r| {
                let r = &land.reaches[r];
                if r.wide_m < 10.0 { 200.0 } else if r.deep_m < 1.5 { 800.0 } else { 3000.0 }
            });
            let step = t.middle.far(o.middle) * (1.0 + 4.0 * (t.slope + o.slope) as f64 / 2.0) + climb * 10.0 + river;
            heap.push(Reverse((far + (step as i64).max(1), who, b.tract)));
        }
    }
    near
}

/// Why a town stands here: the cause that counts most; else the good soil round about, if
/// it is better than usual; else that the next market was too far away.
pub(crate) fn why(place: &Place, soil_here: f64, soil_usual: f64, next_km: f64, g: &Givens) -> Cause {
    match place.best(g) {
        Some((cause, worth)) if worth >= 0.12 => cause,
        _ if soil_here > soil_usual * 1.08 => Cause::Soil,
        _ => Cause::Far(next_km as f32),
    }
}
