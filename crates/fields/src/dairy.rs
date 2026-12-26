//! What the farms make of their own goods in their own kitchens because it would not keep: butter
//! and cheese (design pages 5 and 7).
//!
//! Milk is sour in two days. Within an hour or two of a town it is sold by the can, and from
//! farther away it can only come as something that keeps. So a farmer reckons his milk at whatever
//! it brings more as: sweet milk less what sours on the way, or butter and cheese less the salt, the
//! fire and the dairymaid's hours, and the whey goes to the pigs. That is why there are cows at all
//! beyond the last mile round a town, and why a hill country sells cheese.
//!
//! No rule names milk. Whatever a living beast gives day by day, that spoils within days and is what
//! most of a kitchen recipe is made of, is made up at the farm in the same way. What a field gives
//! all at once in its week goes to those who have a press or a pan for it.

use crate::given::*;
use crate::lay::Lay;
use crate::plot::*;
use crate::prices;
use crate::town::*;
use crate::week::Rows;
use base::*;
use board::Look;
use facts::{Catalogue, Recipe};

/// Something that a farm makes of what would spoil.
#[derive(Clone, Debug)]
pub struct Churn {
    pub recipe: RecipeId,
    /// What it is made of, as a place in `Lay::goods`, and how much of that goes into a run.
    pub from: u16,
    pub each: f32,
    pub gives: Vec<(u16, f32)>,
    /// Salt, casks and the fuel under the pan. What `lasts` is eked out where nobody sells any.
    pub takes: Vec<(GoodId, f32, bool)>,
    /// Hours of hands in a run.
    pub hours: f32,
}

/// Is this a recipe that a farm would work at for itself? Then what it is made of.
pub(crate) fn made_at_the_farm(all: &Catalogue, r: &Recipe, soon: f64) -> Option<GoodId> {
    if !r.at_home || r.forbidden || r.plant.is_some() || r.power_kwh > 0.0 || r.electric_kwh > 0.0 || r.makes.is_empty() { return None; }
    let weight = |t: &&(GoodId, f64)| all.goods[t.0].weight_t * t.1;
    let main = r.takes.iter().max_by(|a, b| weight(a).total_cmp(&weight(b)).then(b.0.cmp(&a.0)))?;
    let whole: f64 = r.takes.iter().map(|t| weight(&t)).sum();
    let ours = all.herds.rows().iter().flat_map(|h| &h.gives).any(|g| g.0 == main.0);
    let keeps = r.makes.iter().map(|m| all.goods[m.0].spoils_a_day).fold(f64::INFINITY, f64::min);
    (ours && weight(&main) > 0.8 * whole && all.goods[main.0].spoils_a_day > soon && keeps < 0.25 * soon).then_some(main.0)
}

pub(crate) fn learn(lay: &mut Lay, look: &Look, mut put: impl FnMut(&mut Lay, GoodId) -> u16) {
    let all = look.facts;
    let soon = look.given(&SPOILS_SOON);
    for (id, r) in all.recipes.iter() {
        let Some(from) = made_at_the_farm(all, r, soon) else { continue };
        let each = r.takes.iter().find(|t| t.0 == from).map_or(0.0, |t| t.1);
        let mut takes: Vec<(GoodId, f32, bool)> = r.takes.iter().filter(|t| t.0 != from).map(|(g, n)| (*g, *n as f32, false)).collect();
        takes.extend(r.wears.iter().map(|(g, n)| (*g, *n as f32, true)));
        // Whatever the farm has lying about that burns.
        let fire = all.good("firewood").or_else(|| r.fuels.first().copied());
        if let Some((g, burns)) = fire.and_then(|g| Some((g, all.goods[g].burns?))).filter(|_| r.heat_mj > 0.0) { takes.push((g, (r.heat_mj / burns.mj.max(1e-9)) as f32, true)); }
        let gives = r.makes.iter().map(|(g, n)| (put(lay, *g), *n as f32)).collect();
        let from = put(lay, from);
        lay.churns.push(Churn { recipe: id, from, each: each as f32, gives, takes, hours: r.hours.iter().map(|h| h.hours).sum::<f64>() as f32 });
    }
}

/// Pounds that a measure of what would spoil brings when it is made up at the farm, where each good
/// of the land leaves so much (`sells`) and an hour costs so much. None where this is not known, or
/// something that has to go into it is not to be had.
pub(crate) fn worth(look: &Look, town: TownId, c: &Churn, sells: &dyn Fn(u16) -> f64, hour: f64) -> Option<f64> {
    let r = &look.facts.recipes[c.recipe];
    if !prices::knows(look, town, &r.knows) { return None; }
    let mut sum: f64 = c.gives.iter().map(|(k, n)| sells(*k) * *n as f64).sum();
    for (g, n, eked) in &c.takes {
        match cost::to_have(look, town, *g) {
            Some(p) => sum -= p * *n as f64,
            None if *eked => {}
            None => return None,
        }
    }
    sum -= c.hours as f64 * hour;
    (sum > 0.0).then(|| sum / c.each.max(1e-6) as f64)
}

/// Once a week: how large a part of each good the farms of a town make up themselves, by where the
/// beasts stand that give it; and what the dairies send for.
pub(crate) fn plan(look: &Look, rows: &Rows, town: TownId, tf: &mut TownFarm, list: &[u32]) {
    let lay = rows.lay;
    for (n, c) in lay.churns.iter().enumerate() {
        let from = c.from as usize;
        let good = &look.facts.goods[lay.goods[from]];
        // What it leaves on a tract that is so far away: as `net`, less what spoils on the way.
        let (mut all, mut made) = (0.0f64, 0.0f64);
        for i in list.iter().map(|i| *i as usize) {
            let gives: f64 = rows.lives[i].herds.iter().filter(|h| h.kind != NONE).map(|h| h.heads as f64 * lay.herds[h.kind as usize].gives.iter().filter(|g| g.0 == c.from).map(|g| g.1 as f64).sum::<f64>()).sum();
            if gives <= 0.0 { continue; }
            all += gives;
            let road = rows.farms[i].road;
            let share = 1.0 - tf.stays(from);
            let days = (1.0 + road.km as f64 / look.given(&CART_KM_DAY)) * share;
            let sweet = tf.price(c.from) * tf.fetches[from] as f64 * maths::exp(-good.spoils_a_day * days) - road.tonne as f64 * good.weight_t * share;
            let sells = |k: u16| crate::week::net(look, lay, tf, k, road.tonne) * tf.fetches[k as usize] as f64;
            if worth(look, town, c, &sells, tf.wage as f64).is_some_and(|w| w > sweet) { made += gives; }
        }
        let share = if all > 0.0 { (made / all) as f32 } else { 0.0 };
        let sells = |k: u16| crate::week::net(look, lay, tf, k, tf.road);
        tf.made_worth[n] = worth(look, town, c, &sells, tf.wage as f64).unwrap_or(0.0) as f32;
        tf.churned[n] = if tf.churned[n] <= 0.0 { share } else { tf.churned[n] + (share - tf.churned[n]) * prices::A_WEEK };
        // Salt and casks for some weeks to come.
        let a_day: f32 = lay.herds.iter().enumerate().map(|(h, k)| tf.heads[h] * tf.gives[h] * k.gives.iter().filter(|g| g.0 == c.from).map(|g| g.1).sum::<f32>()).sum::<f32>() / DAYS as f32;
        let runs = a_day * tf.churned[n] / c.each.max(1e-6);
        if runs <= 0.0 { continue; }
        for (g, n, _) in &c.takes {
            // What the farms have themselves is in the barn already.
            if lay.good(*g).is_some() { continue; }
            let Some(price) = cost::to_have(look, town, *g) else { continue };
            tf.wants.push(Want { good: *g, amount: runs * n * SALT_DAYS, worth: (price * 1.35) as f32, day: 0, sows: false });
        }
    }
}
/// Days for which a dairy has salt in the house.
const SALT_DAYS: f32 = 60.0;

/// The same in the kitchen of a family that keeps a cow: as large a part of the milk as on the farms
/// round it. Nobody weighs the salt there, and what is made without enough of it is eaten within the
/// month, or thrown to the pig. Gives the hours of it.
pub(crate) fn at_home(lay: &Lay, tf: &TownFarm, comes: &mut [f32]) -> f32 {
    let mut hours = 0.0;
    for (n, c) in lay.churns.iter().enumerate() {
        let runs = comes[c.from as usize] * tf.churned.get(n).copied().unwrap_or(0.0) / c.each.max(1e-6);
        if runs <= 1e-9 { continue; }
        let left = &mut comes[c.from as usize];
        *left = (*left - runs * c.each).max(0.0);
        for (k, n) in &c.gives { comes[*k as usize] += runs * n * KEEPS_UNSALTED; }
        hours += runs * c.hours;
    }
    hours
}
/// What is left of butter and cheese that were not made to be sold.
const KEEPS_UNSALTED: f32 = 0.85;

/// Today's milk that is not sold sweet goes into the pan and the churn. Takes it out of what
/// `comes` in, and puts in what is made of it; what has to go into it comes out of the barn. Gives
/// the hours of it.
pub(crate) fn churn(look: &Look, lay: &Lay, tf: &TownFarm, store: StoreId, comes: &mut [f32], used: &mut Load) -> f32 {
    let mut hours = 0.0;
    for (n, c) in lay.churns.iter().enumerate() {
        let share = tf.churned.get(n).copied().unwrap_or(0.0);
        let most = comes[c.from as usize] * share / c.each.max(1e-6);
        if most <= 1e-9 { continue; }
        // Without salt it does not keep, so as much is made as there is salt for.
        let has = |used: &Load, g: GoodId| (look.books.has(store, g).to_f64() as f32 - used.of(g)).max(0.0);
        let runs = c.takes.iter().filter(|t| !t.2).map(|(g, n, _)| has(used, *g) / n.max(1e-9)).fold(most, f32::min);
        if runs <= 0.0 { continue; }
        for (g, n, _) in &c.takes {
            let takes = (n * runs).min(has(used, *g));
            used.add(*g, takes);
        }
        let left = &mut comes[c.from as usize];
        *left = (*left - runs * c.each).max(0.0);
        for (k, n) in &c.gives { comes[*k as usize] += runs * n; }
        hours += runs * c.hours;
    }
    hours
}
