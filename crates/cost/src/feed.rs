//! What a beast eats, and what draws a cart: one list for the farms, the carriers and whoever reckons
//! what a beast costs. It follows from the facts. `fodder` on a good says that it is nothing but feed, and `draught` on a
//! herd that it can be put before a cart.

use crate::given::*;
use base::*;
use facts::Catalogue;

/// Goods that do for one another in a manger, each with the dry tonnes that one measure of it counts for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feed {
    /// Hay, clover and straw: they fill a beast as grass does.
    pub rough: Vec<(GoodId, f64)>,
    /// Corn, beans, roots and cake: whatever people could eat too, and what is sold as feed.
    pub corn: Vec<(GoodId, f64)>,
}

/// Whatever lies in a barn over the winter and is eaten by beasts.
pub fn feed(all: &Catalogue, givens: &Givens) -> Feed {
    let mut out = Feed::default();
    for (id, g) in all.goods.iter() {
        let Some(f) = g.fodder else { continue };
        if f.rough > 0.0 { out.rough.push((id, f.rough * g.weight_t)); }
        if f.corn > 0.0 { out.corn.push((id, f.corn * g.weight_t)); }
    }
    let (heavy, roots, soon) = (givens.get(&HEAVY_T_HA), givens.get(&ROOTS_DRY), givens.get(&SPOILS_SOON));
    for (_, c) in all.crops.iter() {
        let Some(&(id, _)) = c.gives.first() else { continue };
        let g = &all.goods[id];
        // What stands for years, vines and fruit trees, is not grown for the trough.
        let eaten = g.family == "food" && g.weight_t > 0.0 && c.waits_years <= 0.0 && g.spoils_a_day < soon;
        if !eaten || g.fodder.is_some() || out.corn.iter().any(|f| f.0 == id) { continue; }
        // What weighs many tonnes a hectare is mostly water.
        let dry = if c.yields_t_ha > heavy { roots } else { 1.0 };
        out.corn.push((id, dry * g.weight_t));
    }
    out
}

impl Feed {
    /// So much of a feed as it is really bought: most of what costs least of all that does as well, and some of the others, since no two farmers and no
    /// two carters have the same in the bin (`price` of a measure; nothing for what is not to be had). What is no feed is bought as it is asked for.
    pub fn by_price(&self, givens: &Givens, good: GoodId, much: f64, price: impl Fn(GoodId) -> Option<f64>) -> Vec<(GoodId, f64)> {
        let of = |list: &'_ [(GoodId, f64)]| list.iter().find(|f| f.0 == good).map(|f| f.1);
        let (list, own) = match (of(&self.rough), of(&self.corn)) { (Some(own), _) => (&self.rough, own), (_, Some(own)) => (&self.corn, own), _ => return vec![(good, much)] };
        let there: Vec<(GoodId, f64, f64)> = list.iter().filter_map(|(g, dry)| Some((*g, *dry, price(*g).filter(|p| *p > 0.0)? / dry.max(1e-9)))).collect();
        let least = there.iter().map(|x| x.2).fold(f64::INFINITY, f64::min);
        if !least.is_finite() { return vec![(good, much)]; }
        let part = |each: f64| maths::pow(least / each, givens.get(&FEEDS_BY_PRICE));
        let all: f64 = there.iter().map(|x| part(x.2)).sum();
        there.into_iter().map(|(g, dry, each)| (g, much * own / dry * part(each) / all)).collect()
    }
}

/// A beast that can be put before a cart, beside the one that the facts name there.
#[derive(Clone, Debug, PartialEq)]
pub struct Puller {
    pub good: GoodId,
    /// The beasts of which one can be made in a winter: an ox of a steer.
    pub from: Option<GoodId>,
    /// Dry tonnes that one eats in a day.
    pub eats: f64,
    /// How many of them draw what one horse draws, and how many times as fast they go, and for how many times as long in a day.
    pub many: f64,
    pub pace: f64,
    pub hours: f64,
    /// Corn and hay that one of them eats in a day beside what a horse does.
    pub corn: f64,
    pub rough: f64,
    /// What the butcher makes of it in the end.
    pub killed: Vec<(GoodId, f64)>,
}

impl Puller {
    /// Which part of a horse's day of work one of them does.
    pub fn does(&self) -> f64 { self.pace * self.hours / self.many.max(1e-9) }
}

/// Every beast that draws, the strongest day's work first: that is a horse.
pub fn pullers(all: &Catalogue) -> Vec<Puller> {
    let mut herds: Vec<(&facts::Herd, facts::Draught)> = all.herds.rows().iter().filter_map(|h| Some((h, h.draught?))).collect();
    let day = |d: &facts::Draught| d.pull * d.pace * d.hours;
    herds.sort_by(|a, b| day(&b.1).total_cmp(&day(&a.1)).then(a.0.good.cmp(&b.0.good)));
    herds.dedup_by_key(|h| h.0.good);
    let Some(&(first, best)) = herds.first() else { return Vec::new() };
    let part = |x: f64, y: f64| if y > 0.0 { x / y } else { 0.0 };
    // As it is fed when it works.
    let grass = |h: &facts::Herd| h.draught.map(|d| d.grass).filter(|g| *g > 0.0).unwrap_or(h.grass);
    herds.iter().map(|(h, d)| Puller {
        good: h.good,
        from: h.broken_from,
        eats: h.eats_t / 365.0,
        many: best.pull / d.pull.max(1e-6),
        pace: d.pace / best.pace.max(1e-6),
        hours: d.hours / best.hours.max(1e-6),
        corn: part(h.eats_t * (1.0 - grass(h)), first.eats_t * (1.0 - grass(first))),
        rough: part(h.eats_t * grass(h), first.eats_t * grass(first)),
        killed: h.killed.clone(),
    }).collect()
}
