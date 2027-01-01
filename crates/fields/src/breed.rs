//! To breed or to sell: what a grown young beast is worth in the herd it was born in, and what at the market.
//!
//! One sum for every beast, so nothing here names a horse. Whoever has a mare whose foal is grown can keep it, to have more foals of it
//! in the years to come, or sell it. Kept, it gives what it gives living, and young that are grown after some years; and he
//! knows that his neighbours are doing the same sum. When a horse costs ten times what it takes to rear one, everybody rears, and by the
//! time his own foals draw a plough there are more of them. So he does not count on today's price for them but on what is left of it
//! by then: what is above the cost of rearing goes as fast as the herds round about are growing. Sold, it brings
//! today's price today. At a price far above its cost it is sold, and at one that hardly pays the hay it is kept, or not reared.
//!
//! What it costs to rear one is hay, corn and hours for the years in which it grows, the wait for them, and the keep of its mother as far as
//! she does not earn that herself. No two farmers have the same grass and the same patience, so some sell while others keep.
//!
//! It used to be asked only how many beasts the grass would feed. Horses paid best at ten times their cost, so everybody meant to
//! have ten times as many, kept every foal for that, and nobody ever sold one.

use crate::given::*;
use crate::lay::Lay;
use crate::plot::NONE;
use crate::prices;
use crate::town::TownFarm;
use base::*;
use board::Look;
use serde::{Deserialize, Serialize};

/// Pounds for one grown beast of a kind, as it is counted at the market: for what one of 1750 was ([`TownFarm::meat`]), as its price is. As the farmers of a town see it, and all
/// nought until they have reckoned once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Breed {
    /// What it costs to have one reared, and what one will bring that is born today.
    pub costs: f32,
    pub hopes: f32,
    /// What one is worth to breed from.
    pub worth: f32,
    /// Of those that grow up, the part that is sold though there is grass for more.
    pub sells: f32,
}

impl Breed {
    /// Is one worth more to breed from than it costs at the market, for more farmers than not?
    pub fn buys(&self) -> bool { self.sells < 0.5 }
}

/// Once a week. `winter` is the part of the year without grass where most beasts stand, and `hay` what the herds would give for a
/// dry tonne of hay.
pub fn week(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, winter: f64, hay: f64) {
    let (wage, own, live) = (tf.wage as f64, prices::patience(look, tf.key), look.given(&YOUNG_LIVE));
    // Hay at no more than the herds would give for it, and grass at what it leaves on the ground.
    let hay_t = lay.ids.hay.map_or(0.0, |k| tf.price(k)).min(hay.max(0.0));
    let grass_t = winter * hay_t + (1.0 - winter) * look.given(&GRASS_IS_HAY) * hay_t;
    let corn_t = crate::feed::last_of_it(lay, tf, |k| tf.worth(k));
    let corn_t = if corn_t.is_finite() { corn_t } else { 0.0 };
    for (h, herd) in lay.herds.iter().enumerate() {
        let sum = |list: &[(u16, f32)]| list.iter().map(|(k, n)| tf.price(*k) * *n as f64).sum::<f64>();
        // Of corn as much as is worth it ([`crate::feed::without_corn`]), and what it loses without the rest costs no more.
        let corn = corn_t * if herd.shed { 1.0 } else { tf.feeds[h] as f64 };
        let feed = |dry: f64| dry * (herd.grass as f64 * grass_t + (1.0 - herd.grass as f64) * corn);
        let years = look.facts.herds[herd.id].grown_years.max(0.1);
        let killed = (sum(&herd.killed) - herd.weight as f64 * look.given(&KILL_HOURS) * wage).max(0.0);
        // Young that are grown in a year for each old one. What one eats and gives living is shared among as many of 1750 as it counts for when it is sold.
        let born = (herd.born as f64 * live).max(1e-6);
        let counts = tf.meat[h].max(1e-3) as f64;
        let rears = (feed((herd.brood / herd.born.max(1e-6) * herd.own) as f64) + herd.hours as f64 * look.given(&REAR_HOURS) * years * wage) / counts;
        let living = (sum(&herd.gives) * tf.gives[h] as f64 - herd.hours as f64 * wage - feed(herd.own as f64)) / counts;
        let costs = (rears * maths::exp(own * years / 2.0) + (-living).max(0.0) / born).max(killed);
        let price = prices::now(look, lay, town, tf, herd.good);
        // How fast the herds round about grow, with as many of their young sold as today, and by how much the price will fall for that. If
        // everybody sells it does not fall, and then somebody keeps one: so there are always some who do either.
        let falls = (herd.born as f64 * live * (1.0 - tf.breed[h].sells as f64) - 1.0 / herd.life as f64).max(0.0) / look.given(&BEASTS_BEND).max(0.05);
        let hopes = |after: f64| costs + (price - costs) * maths::exp(-falls * after);
        // In the herd: what it gives living and its young, and the butcher at the end.
        let life = herd.life as f64;
        let (each_year, less_each_year) = (maths::annuity(own, life), maths::annuity(own + falls, life));
        let grown = maths::exp(-own * years) * (costs * each_year + (price - costs) * maths::exp(-falls * years) * less_each_year) - rears * each_year;
        let share = if herd.calf.is_empty() { 1.0 } else { tf.rears[h] as f64 };
        let young = born * (share * grown.max(0.0) + (1.0 - share) * sum(&herd.calf) * each_year);
        let worth = (living * each_year + young + killed * maths::discount(own, life)).max(killed);
        let differ = look.given(&BREEDERS_DIFFER);
        let sells = if price <= 0.0 { 0.0 } else if worth <= 0.0 { 1.0 } else { maths::ease(-differ, differ, maths::ln(price / worth)) };
        let b = &mut tf.breed[h];
        let first = b.costs <= 0.0;
        for (x, now) in [(&mut b.costs, costs), (&mut b.hopes, hopes(years).max(killed)), (&mut b.worth, worth), (&mut b.sells, sells)] {
            *x = if first { now as f32 } else { *x + (now as f32 - *x) * prices::A_WEEK };
        }
    }
}

/// Steers that learn to go under the yoke, for whatever draws and is not born for it alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Yoke {
    pub from: u16,
    pub into: u16,
    /// How many are learning, and how many more would be put to it this week if there are so many to be had.
    pub learns: f32,
    pub wants: f32,
}

/// Once a week, when the farms know what teams they lack: where an ox fetches more than a steer and the hours it takes to break him, or
/// where the farms want oxen for themselves, some of the steers that would have been sold are put to it.
///
/// Whoever lacks an ox asks for the same one every week, so what was asked for in vain on one market day is wanted once. What was sold is wanted again in each
/// of the weeks until a steer that begins today is an ox. Those that stand there already or are learning are for both. As long as
/// every week's want was put under the yoke anew, a carrier who lacked a hundred had seventeen hundred broken in for him.
pub fn yokes(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm) {
    for herd in lay.herds.iter().filter(|h| h.broken != NONE) {
        let good = lay.goods[herd.good as usize];
        let price = prices::now(look, lay, town, tf, herd.good);
        let takes = breaking(look, lay, town, tf, herd);
        // For themselves the farms buy a part of what they lack each week, but it is all of it that is wanted by the end of the winter.
        let has = tf.store.map_or(0.0, |s| look.books.has(s, good).to_f64());
        let own = tf.wants.iter().find(|w| w.good == good && w.worth as f64 > takes).map_or(0.0, |w| (w.amount as f64 - has) / crate::teams::TEAMS_A_WEEK as f64);
        let a_week = |l: &board::WareLine| [l.sold.to_f64(), l.lacking_at(l.short, price)].map(|n| n.a_week());
        let [sells, lacks] = prices::line(look, town, look.facts.ware(facts::Ware::Good(good))).filter(|_| price > takes).map_or([ByWeek::NONE; 2], |l| a_week(&l));
        let unsold = (has - tf.hold[herd.good as usize] as f64).max(0.0);
        let sold = (sells.over(look.given(&YOKE_DAYS)) + lacks.0 - unsold).max(0.0);
        let at = tf.yokes.iter().position(|y| y.into == herd.good).unwrap_or_else(|| { tf.yokes.push(Yoke { from: herd.broken, into: herd.good, ..Yoke::default() }); tf.yokes.len() - 1 });
        let y = &mut tf.yokes[at];
        y.wants = ((own + sold) as f32 - y.learns).max(0.0);
    }
}

/// Pounds for an ox that a farmer makes himself: a steer, the winter in which he learns it, and the hours beside him.
pub fn breaking(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, herd: &crate::lay::HerdLay) -> f64 {
    let counts = lay.herds.iter().position(|h| h.good == herd.broken).map_or(1.0, |h| tf.meat[h] as f64);
    prices::now(look, lay, town, tf, herd.broken) * counts * maths::exp(prices::patience(look, tf.key) * look.given(&YOKE_DAYS) / rate::YEAR) + look.given(&YOKE_HOURS) * tf.wage as f64
}

/// Grown beasts of a kind that the farms of a town part with in a year: all that grow up where the grass is full, and else as many as are sold though there is grass for more. Of these they put
/// under the yoke what they want.
pub fn steers(look: &Look, lay: &Lay, tf: &TownFarm, k: u16) -> f64 {
    lay.herds.iter().enumerate().filter(|(_, h)| h.good == k).map(|(h, herd)| {
        let grown = tf.heads[h] as f64 * (herd.born * tf.rears[h]) as f64 * look.given(&YOUNG_LIVE);
        let parts_with = if tf.short[h] > tf.pens[h] { tf.breed[h].sells as f64 } else { 1.0 };
        (grown - (tf.heads[h] / herd.life.max(1.0)) as f64).max(0.0) * parts_with
    }).sum()
}

/// Of so many beasts of a kind that have lived out their years, those that walk to market with the others and those that go under the knife at home, both in beasts of 1750. At a fair nobody
/// can tell the age of a beast: so none goes there that has drawn a plough, and none while the farms of the town look for more to breed from (`looks`), or they would have it back.
pub fn past_it(lay: &Lay, tf: &TownFarm, h: usize, old: f32, looks: bool) -> [f32; 2] {
    let old = old * tf.meat[h];
    if looks || lay.draws[h] { [0.0, old] } else { [old, 0.0] }
}

/// What is made of a live beast at home: the farmer's own knife. For less than that nobody sells one.
pub fn under_the_knife(look: &Look, lay: &Lay, tf: &TownFarm, k: u16) -> f64 {
    let killed = |h: &crate::lay::HerdLay| h.killed.iter().map(|(g, n)| tf.price(*g) * *n as f64).sum::<f64>() - h.weight as f64 * look.given(&KILL_HOURS) * tf.wage as f64;
    lay.herds.iter().filter(|h| h.good == k).map(killed).fold(0.0, f64::max)
}
