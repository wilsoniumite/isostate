//! How much of what beasts eat and engines burn a farm keeps back from the market.
//!
//! By the sum that everybody goes by ([`judging::keeps`]): how often it has run short here and for how long,
//! what a week without it costs, and what it costs to have it lying. A team that stands is a week of digging by
//! hand, and a cow without her corn gives no milk; so much more than its price the feed is worth. In a dear year
//! a farm keeps less for them, and people eat it. The corn that people are to eat until the harvest is another
//! question, and stands in [`crate::sell`]: that is not kept for fear, but sold week by week.

use crate::lay::Lay;
use crate::prices;
use crate::town::TownFarm;
use base::*;
use board::Look;
use facts::Ware;
use judging::{Costs, Of, REMEMBERS, keeps_at};

/// Once a week: how the market of the town stood in what beasts eat and engines burn.
pub(crate) fn lived(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm) {
    let mut goods: Vec<GoodId> = lay.corn.iter().map(|(k, _)| lay.goods[*k as usize]).chain(lay.helpers.iter().flat_map(|h| h.burns.iter().map(|b| b.0))).chain(tf.turns.map(|t| t.0)).collect();
    goods.sort_unstable();
    goods.dedup();
    let years = look.given(&REMEMBERS);
    for good in goods {
        let Some(line) = prices::line(look, town, look.facts.ware(Ware::Good(good))) else { continue };
        let Some(usual) = line.slow.map(Price::to_f64) else { continue };
        let (had, dear) = cost::runs_short(line, usual);
        tf.lived.lives(look.givens, look.day, years, Of::Good(good), had, dear);
    }
}

/// Weeks for which a farm has something lying, the week that comes among them. `hurt` is what a week's use is worth to it,
/// beside what that costs today.
pub(crate) fn weeks(look: &Look, town: TownId, tf: &TownFarm, good: GoodId, hurt: f64) -> f64 {
    let Some(line) = prices::line(look, town, look.facts.ware(Ware::Good(good))) else { return 1.0 };
    let Some(now) = line.price.or(line.slow).map(Price::to_f64).filter(|p| *p > 0.0) else { return 1.0 };
    let usual = line.slow.map_or(now, Price::to_f64).max(1e-12);
    let lacks = look.board.reckons_in_trade(look.givens, town, Of::Good(good), &tf.lived.short_of(Of::Good(good)).copied().unwrap_or_default());
    let costs = Costs { waits: prices::patience(look, tf.key), wastes: cost::wastes(look, town, good, usual) };
    1.0 + keeps_at(&lacks, hurt * now / usual, costs, now / usual)
}

/// The same for the corn of the beasts, of which the cheapest is fed first; `bears` is what a dry tonne is worth in them.
pub(crate) fn for_beasts(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, bears: f64) -> f64 {
    let each = |k: u16, dry: f32| tf.prices[k as usize] as f64 / dry as f64;
    let Some(&(k, dry)) = lay.corn.iter().filter(|(k, _)| tf.prices[*k as usize] > 0.0).min_by(|a, b| each(a.0, a.1).total_cmp(&each(b.0, b.1)).then(a.0.cmp(&b.0))) else { return 1.0 };
    weeks(look, town, tf, lay.goods[k as usize], bears / each(k, dry))
}
