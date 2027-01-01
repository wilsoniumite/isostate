//! On trust: what a works lets its customers have before they have paid, and what it has so itself (design page 11).
//!
//! Once a week a master looks into his book: what others owe him and when it comes in, what he owes and when he has to find it.
//! From that follow the two things that the rest of the works asks.
//!
//! * **What he can still lay out.** Coin that has to be paid away within the month is his no more
//!   ([`Tab::bound`]). Whoever forgot that would buy new hides with the tanner's money.
//! * **How much more he can let stand out.** He keeps about half of what he owns in other people's shops, as houses of his time did,
//!   and less while he is short of coin for his own hands and lenders: then he sells to whoever pays today.
//!
//! What he buys on trust costs more, so he pays with coin as far as he has some to spare. How much anybody lets him have is
//! their affair (`cost::buyer`).

use crate::given::*;
use crate::memory::*;
use base::*;
use board::{Look, TrustLine, Tray};
use serde::{Deserialize, Serialize};

/// What a works has in its book of debts, by the last look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tab {
    /// As it stands on the board.
    pub line: TrustLine,
    /// Pounds that it owes for goods, and that others owe it for goods.
    pub owes: f64,
    pub owed: f64,
    /// Of those two, what falls due within a month or is behind already.
    pub soon: f64,
    pub comes: f64,
    /// What lies on its shelves, in pounds.
    pub stock: f64,
}

impl Tab {
    /// Coin in the purse that belongs to others before the month is over.
    pub fn bound(&self) -> f64 { (self.soon - self.comes).max(0.0) }
    /// What it would owe if all who owe it anything had paid.
    pub fn net(&self) -> f64 { (self.owes - self.owed).max(0.0) }
}

/// Once a week, on the day on which the master does his writing.
pub fn week(id: WorksId, w: &mut Workplace, look: &Look, tray: &mut Tray) {
    // What it made is worth no more than it cost to make, for whether anybody gives more is still to be seen; and no more than it
    // fetches, whatever he asks for it. What he will not have sold in a year counts for nothing either: a dead works with 728 tonnes of
    // diesel, for which it asked 1,400 pounds a tonne and got nothing, was bought by the state for a third of all the coin there was.
    let lies = |s: &Shelf| {
        let all = w.store.map_or(0.0, |store| look.books.has(store, s.good).to_f64());
        if s.made { all.min((s.flow + s.need) * rate::WEEKS_IN_YEAR) } else { all }
    };
    let costs = |s: &Shelf| w.lines.iter().filter(|l| l.main(look.facts) == s.good).map(|l| l.sum.each).reduce(f64::max).unwrap_or(f64::INFINITY);
    let each = |s: &Shelf| if s.made { costs(s).min(s.ask.to_f64()).min(cost::fetches(look, w.town, s.good)) } else { s.usual };
    let stock: f64 = w.shelves.iter().map(|s| lies(s) * each(s)).sum();
    let a_month = ByWeek::of(w.shelves.iter().filter(|s| !s.made).map(|s| s.need * s.usual).sum::<f64>()).a_month();
    let (line, [owes, owed, soon, comes]) = cost::stand(look, Party::Works(id), cost::InHand {
        key: w.key,
        since: w.tab.line.since,
        town: w.town,
        coin: w.free(look),
        stock,
        plant: w.standing() * look.given(&PLANT_SEEN),
        a_month: if w.stands() && !w.is_shut() { a_month } else { ByMonth::NONE },
        keeps: 0.0,
        patience: w.mind.patience,
        slate: 0,
    });
    w.tab = Tab { line, owes, owed, soon, comes, stock };
    for act in cost::pays_late(look, Party::Works(id), w.free(look) - w.wages()) { tray.book(Party::Works(id), 0, act); }
}
