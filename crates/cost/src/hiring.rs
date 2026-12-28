//! What is offered for an hour of somebody's work: one rule for whoever hires, be it a works, a builder, a carrier, a bank, a hall or a house with servants
//! (`TREATIES.md`, *What is bid for a hand*). Whom he has already stands in [`crate::roll`].
//!
//! * He begins with **what hands come for** here ([`comes_for`]): what those ask who stand there without work, or else what has been paid in these years. Never what was paid
//!   last week, for that was perhaps his own bid.
//! * He ends at **what an hour is worth to him**: what a run leaves over, what standing still costs, what a loan brings, what lies in the chest for it. Each
//!   employer works that out for himself and hands it in, and nobody gives more.
//! * And it is worth no more than **the hours in which others would do it** in their way ([`others`]): where a fitter is not to be had for twice what a smith has, two smiths
//!   are set to it, who are half as good.
//! * Between the two he goes **up while nobody comes**. Whoever is one of many who hire says at once how much he would take at which price, up to what it is worth to him: all pay
//!   what the last one needed asks, so an honest list costs him nothing. Whoever is alone in the market names one price, and a little more in each week
//!   in which he had the coin and nobody came; a list of what he would give for the first would be the price of all.
//! * And he comes **down when many offer**: where more hours stand there unsold than he lacks he gives what they ask, and a
//!   little for the choice among them, whatever he has bid before. As long as every employer had a rule of his own for the way up and none had one for
//!   the way down, a wage that had once been bid up stood for ninety-six years.

use crate::given::*;
use crate::town::{hired_in_earnest, left_over, line};
use base::*;
use board::{Look, Tray};
use market::Bid;

/// Hours a day that somebody lacks of a trade, and what one of them is worth to him at the most, in pounds.
#[derive(Clone, Copy, Debug)]
pub struct Lacks {
    pub trade: TradeId,
    pub hours: f64,
    pub worth: f64,
}

/// How he goes to market: with a list, as one of many, or with one price, which he has now named in vain for so many weeks.
#[derive(Clone, Copy, Debug)]
pub enum Names {
    List,
    OnePrice { vain: f64 },
}

/// Pounds for an hour for which hands of a trade come in a town.
pub fn comes_for(look: &Look, town: TownId, trade: TradeId) -> f64 {
    let hand = crate::page::of(look).hand;
    let seen = line(look, town, look.facts.find.trade_ware[trade]);
    let stands = seen.filter(|l| left_over(l) >= hand).and_then(|l| l.next);
    let paid = || seen.filter(|l| hired_in_earnest(l, hand)).and_then(|l| l.slow);
    stands.or_else(paid).map(Price::to_f64).filter(|p| *p > 0.0).unwrap_or_else(|| crate::wage(look, town, trade))
}

/// What an hour of a trade costs if those of others do it, of whom an hour is good for a `part` of his: the least of them. No end where there are no others.
pub fn others(look: &Look, town: TownId, trade: TradeId, who: impl IntoIterator<Item = TradeId>, part: f64) -> f64 {
    who.into_iter().filter(|t| *t != trade).map(|t| comes_for(look, town, t)).fold(f64::INFINITY, f64::min) / part.max(0.05)
}

/// The most that he names for an hour this week, and what he takes for the usual.
pub fn names(look: &Look, town: TownId, lacks: &Lacks, how: Names) -> (f64, f64) {
    let usual = comes_for(look, town, lacks.trade);
    let many = line(look, town, look.facts.find.trade_ware[lacks.trade]).is_some_and(|l| left_over(l) >= lacks.hours);
    let easy = usual * (1.0 + look.given(&FOR_THE_CHOICE));
    let up = match how {
        _ if many => easy,
        Names::List => lacks.worth,
        Names::OnePrice { vain } => easy * maths::pow(1.0 + look.given(&KEENER), vain.max(0.0)),
    };
    (up.min(lacks.worth), usual)
}

/// The weeks for which a price has been named in vain, after one more market. `had_coin` says whether he could have paid whoever had come: if not, more of what is not there
/// would have brought nobody either. Whoever finds somebody goes half of the way back.
pub fn in_vain(was: f64, came: bool, had_coin: bool) -> f64 {
    if came { (was * 0.5 - 0.25).max(0.0) } else if had_coin { was + 1.0 } else { was }
}

/// On the evening on which a country is laid out that has long stood: he has had so many hours a day of a trade in his pay for a while, hired for so many days as on any
/// other day. For this one evening nobody bids against anybody: `first_day` (`standing.rs`) brings all of them together with those who have always done such work, at what an
/// hour costs there, and the bargains are of all ages. Each part says only how many hours its work takes.
pub fn as_ever(look: &Look, tray: &mut Tray, (who, purse, town): (Party, PurseId, TownId), trade: TradeId, hours: f64, days: f64) {
    let (wage, hours, none) = (Price::from_f64(crate::wage(look, town, trade)), Amount::from_f64(hours), (Price::default(), Amount::NONE));
    if !hours.is_some() { return; }
    tray.bid(town, look.facts.find.trade_ware[trade], Bid { who, purse, store: None, steps: [(wage, hours), none, none, none], spend: wage.of(hours), days: days as i32, pledge: None });
}
