//! What a beast eats, and what draws a cart: one list for the farms, the carriers and whoever reckons
//! what a beast costs. It follows from the facts. `fodder` on a good says that it is nothing but feed, and `draught` on a
//! herd that it can be put before a cart.

use crate::given::*;
use base::*;
use board::Look;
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

/// Whatever people eat and nobody can keep until there is more of it, with the dry tonnes of corn that a measure of it still saves in the sty when it has gone bad: sour milk, windfalls, wilted
/// cabbages, soft potatoes, stale bread. As much as of the sound roots that beasts are fed; of all else by what there is to live on in it beside their corn, the middle one of all kinds, for a
/// groundnut is half fat, and beside that milk would count for little.
pub fn scraps(all: &Catalogue, givens: &Givens) -> Vec<(GoodId, f64)> {
    let (corn, food) = (feed(all, givens).corn, crate::food_in(all));
    let mut kinds: Vec<f64> = corn.iter().map(|(g, dry)| food[g.index()] / dry).filter(|n| *n > 0.0).collect();
    kinds.sort_by(f64::total_cmp);
    let Some(middle) = kinds.get(kinds.len() / 2).copied() else { return Vec::new() };
    let year = rate::YEAR;
    let rots = |id: GoodId, g: &facts::Good| food[id.index()] > 0.0 && g.travels != facts::Travels::OnFoot && maths::exp(-g.spoils_a_day * year) < 0.5;
    all.goods.iter().filter(|(id, g)| rots(*id, g)).map(|(id, _)| (id, corn.iter().find(|c| c.0 == id).map_or(food[id.index()] / middle, |c| c.1))).collect()
}

/// Days' use of something that goes bad that are worth keeping, where a measure is worth so much to whoever eats it and so much for something else: dried, sold for less, or in the trough.
/// More comes in `until` days. The last of it has to be as likely sound when its turn comes as the one is less than the other; and as some of it rots in the meantime, there lies more
/// of it than those days would take.
///
/// One rule for whoever has food that goes bad: a farm with more than its town will buy, a family with more than it will eat, whoever dries it of an evening. What is beyond this
/// goes where it is worth the less, and nobody waits until it is worth nothing.
pub fn days_to_keep(spoils_a_day: f64, worth: f64, instead: f64, until: f64) -> f64 {
    if instead <= 0.0 { return f64::INFINITY; }
    if worth <= instead { return 0.0; }
    if spoils_a_day <= 1e-9 { return until; }
    let days = (maths::ln(worth / instead) / spoils_a_day).min(until.max(0.0));
    (maths::exp(spoils_a_day * days) - 1.0) / spoils_a_day
}

/// How many beasts of 1750 one grown beast of a herd counts for when it is sold, as well as they are bred in a town. Of an ox or a horse nobody buys the weight.
pub fn counts_for(look: &Look, town: TownId, herd: &facts::Herd) -> f64 { if herd.draught.is_some() { 1.0 } else { look.board.effects.times(Some(town), "herd.meat", Some(&herd.name)) } }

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
        eats: h.eats_t / rate::YEAR,
        many: best.pull / d.pull.max(1e-6),
        pace: d.pace / best.pace.max(1e-6),
        hours: d.hours / best.hours.max(1e-6),
        corn: part(h.eats_t * (1.0 - grass(h)), first.eats_t * (1.0 - grass(first))),
        rough: part(h.eats_t * grass(h), first.eats_t * grass(first)),
        killed: h.killed.clone(),
    }).collect()
}
