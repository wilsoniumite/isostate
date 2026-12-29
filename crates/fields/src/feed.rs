//! How much of what beasts eat and engines burn a farm keeps back from the market.
//!
//! By the sum that everybody goes by ([`judging::keeps`]): how often it has run short here and for how long,
//! what a week without it costs, and what it costs to have it lying. A team that stands is a week of digging by
//! hand, and a cow without her corn gives no milk; so much more than its price the feed is worth. In a dear year
//! a farm keeps less for them, and people eat it. The corn that people are to eat until the harvest is another
//! question, and stands in [`crate::sell`]: that is not kept for fear, but sold week by week.

use crate::given::*;
use crate::grow::THIN;
use crate::lay::{HerdLay, Lay};
use crate::plot::DAYS;
use crate::prices;
use crate::town::TownFarm;
use base::*;
use board::Look;
use facts::Ware;
use judging::{Costs, Of, REMEMBERS, keeps_at};

/// What whoever keeps a grown beast of a kind would lose with it in a year if it got no corn, in pounds, and what its corn costs him in
/// that time. `beast` is what one is worth, alive or under the knife, and `gives` and `young` what one gives in a year and what its young bring,
/// when it is well fed. On grass alone it gives less and has fewer young, and if that is too little for it it grows thin and dies
/// ([`crate::grow`]).
pub(crate) fn without_corn(look: &Look, herd: &HerdLay, eats_t: f64, corn_t: f64, beast: f64, gives: f64, young: f64) -> [f64; 2] {
    let grass = herd.grass as f64;
    let dies = 1.0 - maths::exp(-(THIN as f64 - grass).max(0.0) * look.given(&STARVES) * DAYS as f64);
    [beast * dies + young * (1.0 - grass * grass) + gives * (1.0 - GIVES_THIN) * (1.0 - grass), eats_t * (1.0 - grass) * corn_t]
}
/// What a beast still gives that gets nothing at all.
pub(crate) const GIVES_THIN: f64 = 0.3;

/// Once a week: how the market of the town stood in what beasts eat and engines burn.
pub(crate) fn lived(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm) {
    let mut goods: Vec<GoodId> = lay.corn.iter().map(|(k, _)| lay.goods[*k as usize]).chain(lay.helpers.iter().flat_map(|h| h.burns.iter().map(|b| b.0))).chain(tf.turns.map(|t| t.0)).collect();
    goods.sort_unstable();
    goods.dedup();
    let years = look.given(&REMEMBERS);
    for good in goods {
        let Some(line) = prices::line(look, town, look.facts.ware(Ware::Good(good))) else { continue };
        let Some(usual) = line.long.or(line.slow).map(Price::to_f64) else { continue };
        let (had, dear) = cost::runs_short(line, usual);
        tf.lived.lives(look.givens, look.day, years, Of::Good(good), had, dear);
    }
}

/// Weeks for which a farm has something lying, the week that comes among them. `hurt` is what a week's use is worth to it,
/// beside what that costs today.
pub(crate) fn weeks(look: &Look, town: TownId, tf: &TownFarm, good: GoodId, hurt: f64) -> f64 {
    let Some(line) = prices::line(look, town, look.facts.ware(Ware::Good(good))) else { return 1.0 };
    let Some(now) = line.price.or(line.slow).map(Price::to_f64).filter(|p| *p > 0.0) else { return 1.0 };
    let usual = line.long.or(line.slow).map_or(now, Price::to_f64).max(1e-12);
    let lacks = look.board.reckons_in_trade(look.givens, town, Of::Good(good), &tf.lived.short_of(Of::Good(good)).copied().unwrap_or_default());
    let costs = Costs { waits: prices::patience(look, tf.key), wastes: cost::wastes(look, town, good, usual) };
    1.0 + keeps_at(&lacks, hurt * now / usual, costs, now / usual)
}

/// Dry tonnes of each kind of corn for beasts that there are for the month that comes: in the barn, in the ricks, and on offer in the town.
pub(crate) fn to_be_had(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm) -> Vec<f32> {
    let has = |g: GoodId| tf.store.map_or(0.0, |s| look.books.has(s, g).to_f64());
    lay.corn.iter().map(|(k, dry)| {
        let good = lay.goods[*k as usize];
        let offered = prices::line(look, town, look.facts.ware(Ware::Good(good))).map_or(0.0, |l| l.offered.to_f64());
        ((has(good) + tf.to_come(lay, *k)[0]).max(offered) * *dry as f64) as f32
    }).collect()
}

/// What went bad in a store since yesterday of all that people eat is still good enough for a pig: how much corn that spares, in dry tonnes, up to so many. `then` is told of each thing, as a place in
/// `Lay::goods`, how much of it that was, and whether it still lies there and has to be taken out: what is left of a milk that nobody bought goes too. Not so in a larder (`unsold` is no): there the milk of the week that was
/// fetched yesterday still lies this morning, and is drunk.
///
/// Nobody has to say when an apple is for the pig. It lies there to be eaten or sold for as long as it is sound, and on the morning on which it is not it goes into the bucket. Until 29 December 2026
/// farms went by a list of what rots within five weeks and fed that on the day after the market, whatever was left of it, so a cabbage that would have kept for a month was gone in a week; and fruit,
/// which keeps a little longer, stood neither there nor among the feed that keeps over the winter. Two apples in five rotted, and no beast had one.
pub(crate) fn gone_bad(look: &Look, lay: &Lay, tf: &TownFarm, store: StoreId, most: f32, unsold: bool, mut then: impl FnMut(usize, GoodId, f32, bool)) -> f32 {
    let yesterday = (look.day.of_week() + 6) % 7;
    let mut dry = 0.0;
    for (k, each) in &lay.slops {
        let good = lay.goods[*k as usize];
        let there = look.books.has(store, good).to_f64() as f32;
        let sours = books::sours(look.facts.goods[good].spoils_a_day);
        if there <= 0.0 || dry >= most || sours && !unsold { continue; }
        let met = tf.meets.get(*k as usize).is_some_and(|m| i64::from(*m) == i64::from(yesterday));
        let a_day = look.facts.goods[good].spoils_a_day;
        let gone = there * books::gone_bad(a_day, met) as f32;
        let left = if met && sours { there } else { 0.0 };
        let room = (most - dry) / each / TO_THE_TROUGH;
        let (gone, left) = (gone.min(room), left.min((room - gone).max(0.0)));
        dry += (gone + left) * TO_THE_TROUGH * each;
        if gone > 0.0 { then(*k as usize, good, gone * TO_THE_TROUGH, false); }
        if left > 0.0 { then(*k as usize, good, left * TO_THE_TROUGH, true); }
    }
    dry
}
/// Of what has gone bad the part that a pig can still eat.
const TO_THE_TROUGH: f32 = 0.9;

/// Pounds that a dry tonne of corn costs whoever has beasts to feed: the last tonne of what they eat in a month, when the cheapest
/// is fed first and each kind only as far as there is any. The cheapest kind of all stood for all of it once. So with a few sacks of bran in the town
/// at two pounds a tonne seventy thousand pigs were worth their feed, and ate wheat at thirty while people starved beside them.
pub(crate) fn last_of_it(lay: &Lay, tf: &TownFarm, price: impl Fn(u16) -> f64) -> f64 {
    let mut order: Vec<(f64, f64)> = lay.corn.iter().enumerate().map(|(n, (k, dry))| (price(*k) / *dry as f64, tf.fodder.get(n).copied().unwrap_or(0.0) as f64)).filter(|x| x.0 > 0.0).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let Some(first) = order.first().map(|x| x.0) else { return f64::INFINITY };
    let (mut lacks, mut last) = (tf.corn_a_day as f64 * 30.4, first);
    for (costs, there) in order.into_iter().filter(|x| x.1 > 0.0) {
        last = costs;
        lacks -= there;
        if lacks <= 0.0 { break; }
    }
    last
}

/// The same for the corn of the beasts, of which the cheapest is fed first; `bears` is what a dry tonne is worth in them.
pub(crate) fn for_beasts(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, bears: f64) -> f64 {
    let each = |k: u16, dry: f32| tf.worth(k) / dry as f64;
    let Some(&(k, dry)) = lay.corn.iter().filter(|(k, _)| tf.worth(*k) > 0.0).min_by(|a, b| each(a.0, a.1).total_cmp(&each(b.0, b.1)).then(a.0.cmp(&b.0))) else { return 1.0 };
    weeks(look, town, tf, lay.goods[k as usize], bears / each(k, dry))
}
