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

use crate::carting;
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
pub(crate) fn walk_hours_a_km(goes: Goes, g: &Givens) -> f64 { 2.0 * goes.trips / g.get(&cost::WALKS_KMH) * g.get(&cost::HOUR_WALKING) }

/// The same with the carting.
fn hours_a_km(all: &Catalogue, goes: Goes, g: &Givens) -> f64 { walk_hours_a_km(goes, g) + goes.tonnes * carting::first(all, g).km }

/// How many trades a full market has a shop or a stall for: the ways of life of those who sell there, and not the
/// things that lie on their counters. A mercer sold hundreds of goods, and a smith makes nails, hinges and
/// ploughs. So all goods are gone through that can be had by what is known there and that somebody asks
/// for, to live on or to make something of; and those that one and the same craft makes in the same sort of
/// workshop, of the same sort of stuff, are one trade: a nailer is not a locksmith, though both are smiths. What
/// nobody makes in the town, corn, wool and ore, has a dealer for each sort.
pub(crate) fn trades_kept(all: &Catalogue, knows: &dyn Fn(IdeaId) -> bool) -> usize {
    let mut by: Vec<Craft> = vec![None; all.goods.len()];
    let traded = goods_traded(all, knows, &mut by);
    let mut trades: Vec<(Craft, &str)> = traded.iter().map(|g| (by[g.index()], all.goods[*g].family.as_str())).collect();
    trades.sort_unstable();
    trades.dedup();
    trades.len()
}

/// Who has most of the work in a thing, and in what sort of workshop. None for what grows.
type Craft = Option<(Option<TradeId>, Option<BuildId>)>;

/// All goods that can be had by what is known in a place and that somebody asks for; and into `by` whose craft
/// each of them is.
fn goods_traded(all: &Catalogue, knows: &dyn Fn(IdeaId) -> bool, by: &mut [Craft]) -> Vec<GoodId> {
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
            let most = r.hours.iter().max_by(|a, b| a.hours.total_cmp(&b.hours).then(b.trade.cmp(&a.trade))).map(|h| h.trade);
            for (g, _) in &r.makes {
                had[g.index()] = true;
                if by[g.index()].is_none() { by[g.index()] = Some((most, r.plant)); }
            }
            for (g, _) in r.takes.iter().chain(&r.wears) { asked[g.index()] = true; }
            for g in &r.fuels { asked[g.index()] = true; }
            false
        });
        if open.len() == before { break; }
    }
    all.goods.ids().filter(|g| had[g.index()] && asked[g.index()]).collect()
}

/// Hands that keep a full market with so many trades.
pub(crate) fn full_hands(trades: usize, g: &Givens) -> f64 { trades as f64 * g.get(&HANDS_A_TRADE) + g.get(&HALL_HANDS) }

/// Hours a year that a market of a kind costs those who come to it: what its hands could
/// have done elsewhere, in a `year` of so many. People who have it at their door keep a part of the hands busy
/// anyway, and so many keep them all.
pub(crate) fn keep_hours(what: Market, full_hands: f64, at_the_door: f64, year: f64, g: &Givens) -> f64 {
    let (hands, feeds) = match what {
        Market::Town => (full_hands, g.get(&FEEDS_A_MARKET)),
        Market::Post => (g.get(&FIRST_HANDS), g.get(&FEEDS_A_POST)),
    };
    hands * year * (1.0 - at_the_door / feeds.max(1.0)).max(0.0)
}

/// A post is enough where no other market is within reach. Everywhere else it takes a full
/// one to be worth going to.
pub(crate) fn least(next_km: f64, g: &Givens) -> Market { if next_km >= g.get(&FAR_KM) { Market::Post } else { Market::Town } }

/// A market of the old country: its tract, what kind it is, and how far the next one was
/// when it was held for the first time.
pub(crate) struct Chosen { pub tract: TractId, pub what: Market, pub next_km: f64 }

/// What a step from one tract to the next is to somebody with a cart, in metres of level road,
/// and how many metres of way it is. He goes round a steep hill if he can. A river is waded or
/// crossed on a ferry, as `ways` has it for everybody, and so is a strait: on open water there is
/// always a boat for whoever waits for it. This is the one measure of how far a market is, in
/// the plan of the old country, for whoever would found one and for one that asks whether it
/// is still needed. With another measure on one of these days a market is begun and given up
/// for no reason but the measuring.
fn step(land: &Land, from: TractId, b: &land::Beside) -> (f64, f64) {
    let (t, o) = (&land.tracts[from], &land.tracts[b.tract]);
    let (afloat, sails) = (t.is_water(), o.is_water());
    let long = t.middle.far(o.middle);
    if afloat && sails { return (long, long); }
    let wait = if sails { ways::FERRY_KM.value } else if afloat { 0.0 } else { b.over.map_or(0.0, |r| ways::wade_km(&land.reaches[r])) } * 1000.0;
    let climb = (o.height_m as f64 - t.height_m as f64).abs();
    (long * (1.0 + 4.0 * (t.slope + o.slope) as f64 / 2.0) + climb * 10.0 + wait, long + wait)
}

/// Goes from a tract over the country round it as carts and boats would, the nearest first, and
/// says of each how many kilometres that is by road. It goes on beyond a tract only if `on`
/// says so. This is how far a market lies that has no road yet: round the hill or over the
/// bay, like those that have.
pub(crate) fn walk_out(land: &Land, from: TractId, far_km: f64, mut on: impl FnMut(TractId, f64) -> bool) {
    // Metres of effort, whole ones, and metres of way.
    let mut heap: BinaryHeap<Reverse<(i64, TractId, i64)>> = BinaryHeap::from([Reverse((0, from, 0))]);
    let mut least = vec![i64::MAX; land.tracts.len()];
    least[from.index()] = 0;
    let far_m = (far_km * 1000.0) as i64;
    while let Some(Reverse((effort, id, way))) = heap.pop() {
        if least[id.index()] < effort { continue; }
        if !on(id, way as f64 / 1000.0) { continue; }
        for b in &land.tracts[id].beside {
            let Some(o) = land.tracts.get(b.tract) else { continue };
            if !o.into.is_empty() { continue; }
            let (more, long) = step(land, id, b);
            let (effort, way) = (effort + (more as i64).max(1), way + long as i64);
            if way > far_m || least[b.tract.index()] <= effort { continue; }
            least[b.tract.index()] = effort;
            heap.push(Reverse((effort, b.tract, way)));
        }
    }
}

/// The two nearest markets of every tract over the ground, each with the kilometres there.
pub(crate) type Walks = Vec<[Option<(TownId, f32)>; 2]>;

/// The same walk outward, from all markets at once.
pub(crate) fn walks(land: &Land, markets: &[(TownId, TractId)]) -> Walks {
    let mut two: Walks = vec![[None; 2]; land.tracts.len()];
    let mut heap: BinaryHeap<Reverse<(i64, TownId, TractId, i64)>> = markets.iter().map(|(town, t)| Reverse((0, *town, *t, 0))).collect();
    while let Some(Reverse((effort, town, id, way))) = heap.pop() {
        match &mut two[id.index()] {
            [Some(a), second @ None] if a.0 != town => *second = Some((town, way as f32 / 1000.0)),
            [first @ None, _] => *first = Some((town, way as f32 / 1000.0)),
            _ => continue,
        }
        for b in &land.tracts[id].beside {
            let Some(o) = land.tracts.get(b.tract) else { continue };
            let full = match two[b.tract.index()] { [Some(a), None] => a.0 == town, [Some(_), Some(_)] => true, _ => false };
            if full || !o.into.is_empty() { continue; }
            let (more, long) = step(land, id, b);
            heap.push(Reverse((effort + (more as i64).max(1), town, b.tract, way + long as i64)));
        }
    }
    two
}

/// What a market at one place would do for the old country.
struct Would { saved: f64, at_the_door: f64, reaches: Vec<(TractId, f32)> }

/// `people` and `places` go by the place in `tracts`; `full` is the hands of a full market.
pub(crate) fn choose(land: &Land, all: &Catalogue, tracts: &[TractId], people: &[f64], places: &[Place], full: f64, g: &Givens, chance: Chance) -> Vec<Chosen> {
    let at: Vec<(f64, f64)> = tracts.iter().map(|t| land.tracts[*t].middle.km()).collect();
    let around = Around::new(at.clone(), 5.0);
    let mut lives = vec![0.0f64; land.tracts.len()];
    for (t, p) in tracts.iter().zip(people) { lives[t.index()] = *p; }
    // They are country people, whatever they live from.
    let (each, far, door_m) = (hours_a_km(all, goes(g)[0], g), g.get(&FAR_KM), g.get(&AT_THE_DOOR_KM) * 1000.0);
    // By tract, with the wild ones and the water between: the way to market leads over them too.
    let mut now = vec![far as f32; land.tracts.len()];
    // Of two places that would save as much, people take the ford or the harbour, and old
    // chances count. That says which place it is, and not whether a market pays there: later
    // years will ask that afresh, and they see only what is saved.
    let favour: Vec<f64> = tracts
        .iter()
        .zip(places)
        .map(|(t, p)| {
            let t = &land.tracts[*t];
            let level = 1.0 - 0.7 * maths::ease(0.04, 0.2, t.slope as f64);
            (1.0 + p.pull(g)) * level * chance.who(t.key).why("a good place for a market").around(1.0, 0.08)
        })
        .collect();
    let would = |i: usize, now: &[f32]| -> Would {
        let mut w = Would { saved: 0.0, at_the_door: 0.0, reaches: Vec::new() };
        let middle = land.tracts[tracts[i]].middle;
        walk_out(land, tracts[i], far, |t, km| {
            // Another market is nearer to all that lie beyond.
            if km as f32 >= now[t.index()] { return false; }
            w.saved += lives[t.index()] * (now[t.index()] as f64 - km);
            if land.tracts[t].middle.far(middle) <= door_m { w.at_the_door += lives[t.index()]; }
            w.reaches.push((t, km as f32));
            true
        });
        w.saved *= each;
        w
    };
    // What kind of market a place could have, if any.
    let holds = |i: usize, w: &Would, now: &[f32]| [Market::Town, least(now[tracts[i].index()] as f64, g)].into_iter().find(|m| w.saved > 0.0 && w.saved >= keep_hours(*m, full, w.at_the_door, cost::usual_year(g).all().0, g));

    // First a glance at each: hardly any road is straighter than this.
    const STRAIGHT: f64 = 1.1;
    let glance = |i: usize| {
        let mut sum = 0.0;
        around.within(at[i].0, at[i].1, far / STRAIGHT, |j, d| sum += people[j] * (far - d * STRAIGHT));
        (sum * each * favour[i]) as i64
    };
    // What a market would save only shrinks as others are held. So the best by an old sum is
    // walked over afresh, a few at a time, and if it is still best it is the best of all. With
    // each stands how many markets there were when it was last looked at.
    let mut heap: BinaryHeap<(i64, Reverse<usize>, usize)> = (0..tracts.len()).into_par_iter().map(|i| (glance(i), Reverse(i), usize::MAX)).collect::<Vec<_>>().into();
    let mut out: Vec<Chosen> = Vec::new();
    const TOGETHER: usize = 64;
    loop {
        let mut look: Vec<usize> = Vec::new();
        while look.len() < TOGETHER && heap.peek().is_some_and(|x| x.2 != out.len()) { look.extend(heap.pop().map(|x| x.1.0)); }
        if !look.is_empty() {
            let seen: Vec<Option<i64>> = look.par_iter().map(|i| { let w = would(*i, &now); holds(*i, &w, &now).map(|_| (w.saved * favour[*i]) as i64) }).collect();
            for (i, saved) in look.into_iter().zip(seen) { if let Some(s) = saved { heap.push((s, Reverse(i), out.len())); } }
            continue;
        }
        let Some((_, Reverse(i), _)) = heap.pop() else { break };
        let w = would(i, &now);
        let Some(what) = holds(i, &w, &now) else { continue };
        out.push(Chosen { tract: tracts[i], what, next_km: now[tracts[i].index()] as f64 / g.get(&WINDS) });
        for (t, km) in w.reaches { now[t.index()] = km; }
    }
    out
}

/// Which market is nearest to each tract, over the ground as it is: hills, rivers and straits
/// count, so the borders fall along them. By the place of the market in the list.
pub(crate) fn areas(land: &Land, markets: &[TractId], open: &dyn Fn(TractId) -> bool) -> Vec<Option<(u32, f32)>> {
    let mut near: Vec<Option<(u32, f32)>> = vec![None; land.tracts.len()];
    // Metres, whole ones.
    let mut heap: BinaryHeap<Reverse<(i64, u32, TractId)>> = markets.iter().enumerate().map(|(i, t)| Reverse((0, i as u32, *t))).collect();
    while let Some(Reverse((far, who, id))) = heap.pop() {
        if near[id.index()].is_some() { continue; }
        near[id.index()] = Some((who, far as f32 / 1000.0));
        for b in &land.tracts[id].beside {
            if near.get(b.tract.index()).is_none_or(|n| n.is_some()) || !open(b.tract) { continue; }
            heap.push(Reverse((far + (step(land, id, b).0 as i64).max(1), who, b.tract)));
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
