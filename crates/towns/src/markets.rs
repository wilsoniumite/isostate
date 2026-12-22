//! Where the market towns of an old country stand, and which land sells in which.
//!
//! Centuries of founding are gone through in one go, by the same sum that founds a town in
//! a game: a market is held where the walking and carting it saves the people round about
//! is worth more than the hands that keep it. The place that would save most comes first,
//! then the next with that one there, until no place is left that would keep its hands. So
//! nobody says how many towns there are. Rich land has them close together, and a moor has
//! one on each side of it.
//!
//! A market keeps many hands, because a price needs two who compete for the sale, in every
//! good there is. So towns are few and far apart, and between them lie villages by the
//! hundred. Only where nobody can reach a market at all is a small one, a post, enough.

use crate::given::*;
use crate::place::{Cause, Place};
use base::*;
use board::Market;
use facts::Catalogue;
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

/// What brings somebody to market and how much they send there: `[farm, works]`, since who
/// lives from the land has bread and firewood at home, and a miner buys all of it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Goes { pub trips: f64, pub tonnes: f64 }

pub(crate) fn goes(g: &Givens) -> [Goes; 2] {
    [Goes { trips: g.get(&MARKET_TRIPS), tonnes: g.get(&TONNES_A_HEAD) }, Goes { trips: g.get(&WORKS_TRIPS), tonnes: g.get(&WORKS_TONNES) }]
}

/// Hours a year that a head spends for each kilometre between it and its market, walking
/// there and home. An hour's walk is worth less than an hour's pay.
pub(crate) fn walk_hours_a_km(goes: Goes, g: &Givens) -> f64 { 2.0 * goes.trips / g.get(&WALKS_KMH) * g.get(&HOUR_WORTH) }

/// The same with the carting, before anything has a price.
fn hours_a_km(goes: Goes, g: &Givens) -> f64 { walk_hours_a_km(goes, g) + goes.tonnes * g.get(&CART_HOURS) }

/// How many goods a full market deals in: all that can be had by what is known there and
/// that somebody asks for, to live on or to make something of.
pub(crate) fn goods_traded(all: &Catalogue, knows: &dyn Fn(IdeaId) -> bool) -> usize {
    let known = |ideas: &[IdeaId]| ideas.iter().all(|i| knows(*i));
    // What a field, a herd or a wood gives. Whatever nothing in the facts makes grows by
    // itself.
    let mut had: Vec<bool> = all.goods.iter().map(|(id, _)| all.find.made_by[id].is_empty()).collect();
    for (_, c) in all.crops.iter() { for (g, _) in &c.gives { had[g.index()] = false; } }
    for (_, h) in all.herds.iter() { for (g, _) in h.gives.iter().chain(&h.killed) { had[g.index()] = false; } had[h.good.index()] = false; }
    for (_, c) in all.crops.iter().filter(|c| known(&c.1.knows)) { for (g, _) in &c.gives { had[g.index()] = true; } }
    for (_, h) in all.herds.iter().filter(|h| known(&h.1.knows)) { for (g, _) in h.gives.iter().chain(&h.killed) { had[g.index()] = true; } had[h.good.index()] = true; }

    let mut open: Vec<&facts::Recipe> = all
        .recipes
        .rows()
        .iter()
        .filter(|r| !r.forbidden && known(&r.knows) && r.plant.is_none_or(|b| known(&all.builds[b].knows)))
        .collect();
    let mut asked: Vec<bool> = all.goods.rows().iter().map(|g| !g.serves.is_empty()).collect();
    loop {
        let before = open.len();
        open.retain(|r| {
            let can = r.takes.iter().all(|t| had[t.0.index()]) && (r.heat_mj <= 0.0 || r.fuels.is_empty() || r.fuels.iter().any(|f| had[f.index()]));
            if !can { return true; }
            for (g, _) in &r.makes { had[g.index()] = true; }
            for (g, _) in r.takes.iter().chain(&r.wears) { asked[g.index()] = true; }
            for g in &r.fuels { asked[g.index()] = true; }
            false
        });
        if open.len() == before { break; }
    }
    had.iter().zip(&asked).filter(|(h, a)| **h && **a).count()
}

/// Hands that keep a full market which deals in so many goods.
pub(crate) fn full_hands(goods: usize, g: &Givens) -> f64 { goods as f64 * g.get(&HANDS_A_GOOD) + g.get(&HALL_HANDS) }

/// Hours a year that a market of a kind costs those who come to it: what its hands could
/// have done elsewhere. People who have it at their door keep a part of the hands busy
/// anyway, and so many keep them all.
pub(crate) fn keep_hours(what: Market, full_hands: f64, at_the_door: f64, g: &Givens) -> f64 {
    let (hands, feeds) = match what {
        Market::Town => (full_hands, g.get(&FEEDS_A_MARKET)),
        Market::Post => (g.get(&FIRST_HANDS), g.get(&FEEDS_A_POST)),
    };
    hands * g.get(&cost::YEAR_HOURS) * (1.0 - at_the_door / feeds.max(1.0)).max(0.0)
}

/// A post is enough where no other market is within reach. Everywhere else it takes a full
/// one to be worth going to.
pub(crate) fn least(next_km: f64, g: &Givens) -> Market { if next_km >= g.get(&FAR_KM) { Market::Post } else { Market::Town } }

/// A market of the old country: its tract, what kind it is, and how far the next one was
/// when it was held for the first time.
pub(crate) struct Chosen { pub tract: TractId, pub what: Market, pub next_km: f64 }

/// Which tracts can be walked to from one another without a boat: a number for each piece of
/// dry land, by the place in `tracts`.
fn on_one_shore(land: &Land, tracts: &[TractId]) -> Vec<u32> {
    let mut at = vec![usize::MAX; land.tracts.len()];
    for (i, t) in tracts.iter().enumerate() { at[t.index()] = i; }
    let mut shore = vec![u32::MAX; tracts.len()];
    for first in 0..tracts.len() {
        if shore[first] != u32::MAX { continue; }
        shore[first] = first as u32;
        let mut list = vec![first];
        while let Some(i) = list.pop() {
            for b in &land.tracts[tracts[i]].beside {
                let Some(o) = at.get(b.tract.index()).copied().filter(|o| *o != usize::MAX && shore[*o] == u32::MAX) else { continue };
                shore[o] = first as u32;
                list.push(o);
            }
        }
    }
    shore
}

/// `people` and `places` go by the place in `tracts`; `full` is the hands of a full market.
pub(crate) fn choose(land: &Land, tracts: &[TractId], people: &[f64], places: &[Place], full: f64, g: &Givens, chance: Chance) -> Vec<Chosen> {
    let at: Vec<(f64, f64)> = tracts.iter().map(|t| land.tracts[*t].middle.km()).collect();
    let around = Around::new(at.clone(), 5.0);
    // Nobody carts his corn over the sea to a market that is only near for a gull.
    let shore = on_one_shore(land, tracts);
    // They are country people, whatever they live from.
    let (each, winds, far) = (hours_a_km(goes(g)[0], g), g.get(&WINDS), g.get(&FAR_KM));
    let door: Vec<f64> = (0..tracts.len())
        .into_par_iter()
        .map(|i| {
            let mut sum = 0.0;
            around.within(at[i].0, at[i].1, g.get(&AT_THE_DOOR_KM), |j, _| if shore[j] == shore[i] { sum += people[j] });
            sum
        })
        .collect();
    let mut now = vec![far; tracts.len()];
    // What kind of market a place could have, if any, once it is known what it would save.
    let holds = |i: usize, saved: f64, now: &[f64]| [Market::Town, least(now[i], g)].into_iter().find(|m| saved >= keep_hours(*m, full, door[i], g));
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
        around.within(at[i].0, at[i].1, far / winds, |j, d| if shore[j] == shore[i] { sum += people[j] * (now[j] - d * winds).max(0.0) });
        sum * each * favour[i]
    };
    // What a market would save only shrinks as others are held. So the best by an old sum is
    // reckoned afresh, and if it is still best it is the best of all.
    let first: Vec<(i64, Reverse<usize>)> = (0..tracts.len()).into_par_iter().map(|i| (saves(i, &now) as i64, Reverse(i))).collect();
    let mut heap: BinaryHeap<(i64, Reverse<usize>)> = first.into_iter().filter(|f| holds(f.1.0, f.0 as f64, &now).is_some()).collect();
    let mut out = Vec::new();
    while let Some((_, Reverse(i))) = heap.pop() {
        let fresh = saves(i, &now);
        let Some(what) = holds(i, fresh, &now) else { continue };
        let fresh = (fresh as i64, Reverse(i));
        if heap.peek().is_some_and(|next| *next > fresh) {
            heap.push(fresh);
            continue;
        }
        out.push(Chosen { tract: tracts[i], what, next_km: now[i] / winds });
        around.within(at[i].0, at[i].1, far / winds, |j, d| if shore[j] == shore[i] { now[j] = now[j].min(d * winds) });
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

/// Why a market is held here: the cause that counts most; else the good soil round about, if
/// it is better than usual; else that the next market was too far away.
pub(crate) fn why(place: &Place, soil_here: f64, soil_usual: f64, next_km: f64, g: &Givens) -> Cause {
    match place.best(g) {
        Some((cause, worth)) if worth >= 0.12 => cause,
        _ if soil_here > soil_usual * 1.08 => Cause::Soil,
        _ => Cause::Far(next_km as f32),
    }
}
