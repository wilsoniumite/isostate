//! How somebody who builds goes to market: for goods, for hands and for coin.
//!
//! A wall does not spoil. So builders are the buyers who can wait, and that is what keeps
//! them from driving a price: what is needed in a fortnight they pay for up to what a
//! week's delay would cost them, and what is needed in two months they take only when it is
//! cheap. A short good is thus spread over many weeks and many builders by itself, and a
//! cheap one is stocked. Even where nobody sells a thing they stand there and ask, so that
//! merchants and founders can read on the board that it is wanted.

use crate::bill::{CRUMB, UNIT};
use crate::given;
use crate::prices;
use base::*;
use board::{Look, Tray};
use books::Pledge;
use facts::{LoanKind, Ware};
use market::{Bid, Habit};

/// Whoever is buying, and where it goes.
pub struct Buyer<'a> {
    pub party: Party,
    pub town: TownId,
    pub purse: PurseId,
    pub yard: StoreId,
    pub habit: &'a Habit,
}

/// How much will be needed within two weeks, four, eight and sixteen, all told.
pub type Soon = [f64; 4];
pub const WEEKS_AHEAD: [f64; 4] = [2.0, 4.0, 8.0, 16.0];

/// A good that somebody who builds has to have.
#[derive(Clone, Copy, Debug)]
pub struct Need {
    pub good: GoodId,
    pub soon: Soon,
    /// What the stage at hand takes of it in all, or where several ask for it the one that takes
    /// least. A crumb is a crumb of that, and not of the last bit that is still to do.
    pub whole: f64,
    /// Weeks of the work at hand that hang on one measure of it: of nails for a floor many, of
    /// bricks for a wall hardly any.
    pub weeks_each: f64,
    /// Does the work stand still without it? What the machines use up holds up nothing, so
    /// nobody gives more for it than it costs.
    pub holds_up: bool,
}

/// So much of a good, and no less than the smallest amount that can be sold: half a gram
/// that is wanting would otherwise be bid for as nothing, week after week.
fn at_least_one(wants: f64) -> Amount {
    if wants <= UNIT * 1e-3 { return Amount::NONE; }
    Amount((wants / UNIT).ceil().min(i64::MAX as f64 / 4.0) as i64)
}

/// Bids for the goods that meet their buyers here today. `free` is the coin that is not
/// spoken for, `delay` what a week of standing still would cost.
pub fn goods<'a>(look: &Look, tray: &mut Tray, by: &Buyer, needs: impl IntoIterator<Item = &'a Need>, free: f64, delay: f64) {
    let mut today: Vec<(WareId, [f64; 4], f64, f64, bool)> = Vec::new();
    for Need { good, soon, whole, weeks_each, holds_up } in needs {
        let ware = look.facts.ware(Ware::Good(*good));
        if !look.meets(by.town, ware) { continue; }
        let has = look.books.has(by.yard, *good).to_f64();
        let mut wants = [0.0; 4];
        let mut before = 0.0;
        for (want, by_then) in wants.iter_mut().zip(soon) {
            let short = if by_then - has > whole * CRUMB { (by_then - has).max(before) } else { before };
            *want = short - before;
            before = short;
        }
        if before <= 0.0 { continue; }
        let seen = look.board.seen(by.town, ware);
        // Its cost has to be asked for only where nothing has ever been sold.
        let cost = if seen.last.is_none() && seen.slow.is_none() { cost::to_have(look, by.town, *good).map(Price::from_f64) } else { None };
        if let Some(p) = by.habit.expects(&seen, cost).filter(|p| p.0 > 0) { today.push((ware, wants, *weeks_each, p.to_f64(), *holds_up)); }
    }
    // A trowel costs next to nothing, and no part of the coin for the bricks of the same day is kept back for it.
    let kit = look.facts.find.kit.map(|kit| look.facts.ware(Ware::Good(kit)));
    let n = today.iter().filter(|t| Some(t.0) != kit).count() as f64;
    let holding = today.iter().filter(|t| t.4).count().max(1) as f64;
    for (ware, wants, weeks_each, usual, holds_up) in today {
        let most = most_for(look, usual, if holds_up { delay / holding } else { 0.0 }, weeks_each, wants[0]);
        let steps = [
            (Price::from_f64(most), at_least_one(wants[0])),
            (Price::from_f64(usual * (1.0 + look.given(&given::HAGGLES))), at_least_one(wants[1])),
            (Price::from_f64(usual * look.given(&given::CAN_WAIT)), at_least_one(wants[2])),
            (Price::from_f64(usual * look.given(&given::STOCKS_AT)), at_least_one(wants[3])),
        ];
        let bid = Bid { who: by.party, purse: by.purse, store: Some(by.yard), steps, spend: Coin::from_f64(free / (n + 1.0)), days: market::ONCE, pledge: None };
        if bid.spend.is_some() { tray.bid(by.town, ware, bid); }
    }
}

/// Once a week whoever builds looks at his yard. What holds up the work and will not last for the week he sends for to another town ([`cost::sends_for`]), for no more than he would give for it
/// at home: as much as the work takes until it can be here and a week longer.
pub fn sends(look: &Look, tray: &mut Tray, by: &Buyer, needs: &[Need], free: f64, delay: f64) {
    let weeks = |n: &Need, weeks: f64| n.soon[0] * weeks / WEEKS_AHEAD[0];
    let lacks: Vec<(&Need, f64)> = needs.iter().filter(|n| n.holds_up && !look.board.has_sent_for(by.party, n.good)).map(|n| (n, look.books.has(by.yard, n.good).to_f64()))
        .filter(|(n, has)| weeks(n, 1.0) - has > n.whole * CRUMB).collect();
    let many = lacks.len() as f64;
    for (n, has) in lacks {
        let seen = look.board.seen(by.town, look.facts.ware(Ware::Good(n.good)));
        let Some(usual) = by.habit.expects(&seen, None).map(Price::to_f64).or_else(|| cost::to_have(look, by.town, n.good)).filter(|p| *p > 0.0) else { continue };
        let most = most_for(look, usual, delay / many, n.weeks_each, n.soon[0] - has);
        let Some(there) = cost::sends_for(look, by.town, n.good, most) else { continue };
        let (much, spend) = (weeks(n, there.weeks + 1.0).min(n.whole) - has, Coin::from_f64(free / (many + 1.0)));
        if much > 0.0 && spend.is_some() { tray.order(there.order(by.party, by.purse, by.yard, by.town, n.good, most, much, spend)); }
    }
}

/// Bids for what somebody would rather build of than of what he has to take. It is a true bid: if
/// anybody comes with some he buys it.
pub fn wishes(look: &Look, tray: &mut Tray, by: &Buyer, rather: &[(GoodId, f64, f64)], free: f64) {
    for (good, n, each) in rather {
        let ware = look.facts.ware(Ware::Good(*good));
        if !look.meets(by.town, ware) || *each <= 0.0 { continue; }
        let none = (Price::default(), Amount::NONE);
        let bid = Bid { who: by.party, purse: by.purse, store: Some(by.yard), steps: [(Price::from_f64(*each), at_least_one(*n)), none, none, none], spend: Coin::from_f64(free.min(n * each)), days: market::ONCE, pledge: None };
        if bid.spend.is_some() { tray.bid(by.town, ware, bid); }
    }
}

/// The most one would give for a measure of what is needed now: the usual price and a little, and
/// on top of it what it costs to stand still for as long as the work would for want of it
/// (`weeks_each`). Whoever has all but the last load of timber goes on with what lies in the yard,
/// and only a day or two hang on that load. And for all that is wanting nobody gives more than a week
/// of standing still, since next week there is another market. Whoever has waited in vain for longer has
/// learnt that there is not: he counts each week he has waited (`delay` holds that already).
fn most_for(look: &Look, usual: f64, delay: f64, weeks_each: f64, wanting: f64) -> f64 {
    let easy = usual * (1.0 + look.given(&given::HAGGLES));
    if wanting > 0.0 { easy + delay * weeks_each.min(1.0 / wanting.max(UNIT)) } else { easy }
}

/// What an hour of a trade costs here if those do it who are at work beside it, or common hands: they need longer.
pub fn badly(look: &Look, town: TownId, trade: TradeId, wants: &[(TradeId, f64, f64)]) -> f64 {
    let who = wants.iter().map(|w| w.0).chain(prices::common(look, town).map(|c| c.0));
    cost::hiring::others(look, town, trade, who, look.given(&given::MAKESHIFT))
}

/// Bids for hands. `wants` holds hours a week still to be hired of each trade, and how many the
/// work takes in all; `free` is what can be paid in a week. When hands are cheap more are taken on and the work goes
/// faster, and when they are dear it goes on with fewer: so builders take up slack hands
/// and give way to a harvest.
pub fn hands(look: &Look, tray: &mut Tray, by: &Buyer, wants: &[(TradeId, f64, f64)], free: f64, delay: f64, luck: Chance) {
    let days = prices::WEEK_DAYS;
    let today: Vec<(TradeId, WareId, f64, f64)> = wants
        .iter()
        .map(|(t, h, takes)| (*t, look.facts.ware(Ware::Hours(*t)), *h, *takes))
        .filter(|(_, ware, h, _)| *h > 0.0 && look.meets(by.town, *ware))
        .collect();
    let n = today.len() as f64;
    for (trade, ware, week, takes) in today {
        let a_day = week / days;
        // An hour is worth to him what it is paid and what it costs to stand still for want of it.
        let worth = most_for(look, cost::hiring::comes_for(look, by.town, trade), delay / n, 1.0 / takes.max(week), week);
        // But no more than what those cost who would do it badly, and who are set to it where his trade comes for more than that (`project::make_shift`).
        let worth = worth.min(badly(look, by.town, trade, wants));
        let (most, usual) = cost::hiring::names(look, by.town, &cost::hiring::Lacks { trade, hours: a_day, worth }, cost::hiring::Names::List);
        if usual <= 0.0 { continue; }
        let steps = [
            (Price::from_f64(most), Amount::from_f64(a_day * 0.5)),
            (Price::from_f64(most.min(usual * (1.0 + look.given(&given::HAGGLES)))), Amount::from_f64(a_day * 0.5)),
            (Price::from_f64(usual * look.given(&given::CAN_WAIT)), Amount::from_f64(a_day * 0.4)),
            (Price::from_f64(usual * look.given(&given::STOCKS_AT)), Amount::from_f64(a_day * 0.6)),
        ];
        // Not all are let go on the same day.
        let long = look.given(&given::HIRED_DAYS) * luck.nth(trade.0 as i64).between(0.7, 1.3);
        let spend = Coin::from_f64(free / days / n);
        if spend.is_none() { continue; }
        tray.bid(by.town, ware, Bid { who: by.party, purse: by.purse, store: None, steps, spend, days: long as i32, pledge: None });
    }
}

/// Asks for a loan where loans meet today. `soon` is the coin wanted for the next quarter,
/// half year and year, all told; `top` the yearly return on what is still to be laid out,
/// above which the plan had better stop. Coin that is cheap is taken for longer ahead.
#[allow(clippy::too_many_arguments)]
pub fn coin(look: &Look, tray: &mut Tray, by: &Buyer, kind: LoanKind, pledge: Pledge, soon: [f64; 3], top: f64, days: i32) -> bool {
    let ware = look.facts.ware(Ware::Loan(kind));
    if soon[0] < 1.0 || top <= 0.0 || !look.meets(by.town, ware) { return false; }
    // And not for a sum that is not worth a lender's papers: whoever builds takes it for longer ahead.
    let least = cost::least_loan(look, by.town, kind);
    let soon = [soon[0].max(least), soon[1], soon[2]];
    let second = (soon[1] - soon[0]).max(0.0);
    let third = (soon[2] - soon[1].max(soon[0])).max(0.0);
    let steps = [
        (Price::from_f64(top), Amount::from_f64(soon[0])),
        (Price::from_f64(top * look.given(&given::COIN_LATER)), Amount::from_f64(second)),
        (Price::from_f64(top * look.given(&given::COIN_LAST)), Amount::from_f64(third)),
        (Price::default(), Amount::NONE),
    ];
    // What a loan costs is its interest, and no more of that than the plan bears.
    let spend: Coin = steps.iter().map(|(p, a)| p.of(*a)).sum();
    tray.bid(by.town, ware, Bid { who: by.party, purse: by.purse, store: None, steps, spend, days: days.max(30), pledge: Some(pledge) });
    true
}
