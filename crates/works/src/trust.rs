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
use board::{Look, TrustLine};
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
pub fn week(id: WorksId, w: &mut Workplace, look: &Look) {
    let who = Party::Works(id);
    let [owes, owed, soon, comes] = cost::both_ways(look, who, None);
    let lies = |s: &Shelf| w.store.map_or(0.0, |store| look.books.has(store, s.good).to_f64());
    // What it made is reckoned at what the making cost: whether anybody gives more is still to be seen.
    let each = |s: &Shelf| if s.made { w.lines.iter().filter(|l| l.main(look.facts) == s.good).map(|l| l.sum.each).fold(0.0, f64::max).min(s.ask.to_f64()) } else { s.usual };
    let stock: f64 = w.shelves.iter().map(|s| lies(s) * each(s)).sum();
    let coin = w.free(look);
    let loans: f64 = w.loans.iter().map(|d| crate::market_day::owed(look, *d)).sum();
    let behind = crate::market_day::unpaid(look, who);
    let a_month: f64 = w.shelves.iter().filter(|s| !s.made).map(|s| s.need * s.usual).sum::<f64>() * WEEKS_IN_MONTH;
    // Hands are paid every week, whoever pays or does not.
    let needs = w.wages() * WEEKS_IN_MONTH + behind + (soon - comes).max(0.0);
    let spares = if needs > 0.0 { (coin / needs).min(1.0) } else { 1.0 };
    let all = coin + stock + owed;
    let lets = (all * look.given(&cost::STANDS_OUT) * spares - owed).max(0.0);
    let days = look.given(&cost::TRUST_DAYS) * look.chance.who(w.key).why("how long it lets people wait").between(0.5, 1.5);
    let stands = w.stands() && !w.shut;
    let line = TrustLine {
        since: w.tab.line.since,
        a_month: Coin::from_f64(if stands { a_month } else { 0.0 }),
        worth: Coin::from_f64((all + w.standing() * look.given(&PLANT_SEEN) - owes - loans - behind).max(0.0)),
        days: days as i32,
        asks: w.mind.patience.max(0.0) as f32,
        lets: Coin::from_f64(lets),
    };
    w.tab = Tab { line, owes, owed, soon, comes, stock };
}
