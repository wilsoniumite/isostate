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

/// Of what lies in a town of something that goes bad, and hangs ripe on its fields, the part that is more than people will eat of it in time ([`cost::days_to_keep`]), beside what it is worth in the trough.
/// Everybody with a heap of it sees what the others have, and goes by the same figure: the farms, and the families for what lies in their larders ([`crate::held`]). None where nobody has
/// corn that it would save.
pub(crate) fn too_much(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, k: u16, dry: f32) -> f64 {
    let good = lay.goods[k as usize];
    let (Some(line), Some(lies)) = (prices::line(look, town, look.facts.ware(Ware::Good(good))), tf.lies.get(k as usize)) else { return 0.0 };
    let corn = last_of_it(lay, tf, |c| tf.worth(c));
    if !corn.is_finite() || corn <= 0.0 { return 0.0; }
    // Of milk there is more tomorrow.
    let until = if lies.every > 0.0 { lies.until * 7.0 } else { 0.0 };
    let days = cost::days_to_keep(look.facts.goods[good].spoils_a_day, tf.price(k), corn * dry as f64, until);
    let goes = tf.goes.get(k as usize).map_or(0.0, |x| x.max(0.0) as f64);
    // Plums are eaten in the month in which they fall, so it is this month that counts, where more goes in it than in others.
    let a_day = (line.used.to_f64() / 30.0 / prices::known_for(look, tf)).max(goes / DAYS as f64);
    let there = if lies.weeks.is_finite() { lies.weeks * 7.0 * goes / DAYS as f64 } else { line.stored.to_f64() };
    if there <= 0.0 { 0.0 } else { (1.0 - a_day * days / there).clamp(0.0, 1.0) }
}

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
