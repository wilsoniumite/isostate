//! Where somebody sends for a thing that his own town has not, because he stands still for want of it: a works, or a building site.

use base::*;
use board::{Look, LivesOn, Order};
use facts::Travels;

/// The best place to send to.
#[derive(Clone, Copy, Debug)]
pub struct Sends {
    pub from: TownId,
    /// Weeks until it can be here, as far as he can tell: as long as a letter goes there, and a cart comes back.
    pub weeks: f64,
}

/// The town in which by the last news some was left on the stalls, and in which it is had for least with the way paid; for no more than he `gives`. None where nobody has any left
/// for that, or where some is left for as little in his own town. What he knows of prices is what people in business hear.
pub fn sends_for(look: &Look, home: TownId, good: GoodId, gives: f64) -> Option<Sends> {
    if matches!(look.facts.goods[good].travels, Travels::Never | Travels::Pipe | Travels::Wire | Travels::Signal) { return None; }
    let ware = look.facts.find.good_ware[good];
    // Where some was left, the next shop's price if there is a shop in which nobody has bought yet, and else what they pay there: whoever has a half full shelf sells the rest of it as well.
    let left = |town: TownId| { let l = look.board.ware_heard(home, LivesOn::Business, town, ware); l.next.or(l.price).filter(|_| crate::town::left_over(&l) > 0.0).map(Price::to_f64) };
    let here = left(home).unwrap_or(f64::INFINITY);
    let (_, from) = look.board.towns_alive().map(|t| t.0).filter(|t| *t != home).filter_map(|town| Some((left(town)? + crate::carriage(look, town, home, good)?, town)))
        .filter(|(pounds, _)| *pounds <= gives.min(here)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))?;
    Some(Sends { from, weeks: 2.0 * look.board.news_takes(home, LivesOn::Business, from)? / 7.0 })
}

impl Sends {
    #[allow(clippy::too_many_arguments)]
    pub fn order(&self, who: Party, purse: PurseId, store: StoreId, home: TownId, good: GoodId, gives: f64, much: f64, spend: Coin) -> Order {
        Order { who, purse, store, home, from: self.from, good, most: Price::from_f64(gives), much: Amount::from_f64(much), spend, written: Day(0), due: Day(0) }
    }
}
