//! What is told of those who went home without: how much more would have been bought, and what they would have given for it.
//!
//! Two questions, and each is asked of those who can answer it.
//!
//! * **How much more would go?** All that would have been bought beyond what was, if there had been enough at one price
//!   ([`Told::at`]): what the last source asks before the price climbs, and for what stands on a shelf what it costs to make.
//!   That goes for everybody who has the coin, also for whoever fills his larder, and for a merchant who sells it again: whoever makes
//!   it has a customer in each of them. And it goes for him whether or not somebody still has a dear one. As long as only bare shelves counted, one copied book at two
//!   thousand pounds told a printer who could make one for eighty that nobody wanted any.
//! * **What would they give?** That is asked of those alone who need it this week and can pay. A weaver who is short of a week's yarn would
//!   give six times its price, and asks in the same breath for ten weeks' yarn if it were cheap. When both were counted together
//!   the ten weeks hid the one, no spinner ever heard of it, and the loom stood still beside people who had nothing to do.

use crate::{Bid, Trade};
use crate::meet::{costs, up_to, within};
use base::*;

/// How much of all that was wanted in vain has to be wanted at a price before it is told as what
/// people would give.
pub const IN_EARNEST: f64 = 0.1;

/// What somebody has come for, as far as it matters to whoever hears that he went home without.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum For {
    /// He uses it up, and needs it this week.
    TheWeek,
    /// The same, but it is only to lie in his own house or yard until he needs it ([`crate::TO_KEEP`]).
    HisStore,
    /// He needs it this week, and never again when he has it ([`crate::ONCE`]).
    OneOrder,
    /// To sow it or to breed from it, so that he has more of the same ([`crate::TO_SOW`]).
    Seed,
    /// To sell it again ([`crate::TO_SELL`]).
    Sale,
}

/// What came of one market for those who went home without.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Told {
    /// What was needed this week, would have been bought at what the thing went for on this day, and was not to be had; where nobody brought any, at the price `at`. That
    /// is another question: whether there is any to be had, and whether he who has it may ask more. That it would be bought if it were cheaper is no reason to make it dearer.
    pub unmet: Amount,
    /// The same with those who would have laid it in or sold it again: all who stood before bare shelves.
    pub bare: Amount,
    /// How much more would have been bought at the price `at`, by everybody; and of that what was only to lie in somebody's own store or is wanted once, and what
    /// merchants would have sold again. Without such a price it is all that was asked for, each step of a list at its own.
    pub short: Amount,
    pub to_keep: Amount,
    pub to_carry: Amount,
    pub at: Option<Price>,
    /// The price at which a tenth of that would still have been bought: by those who use it and need it this week, or where none of them went without, by those who
    /// would have laid it in. The very highest offer says nothing. A builder whose house waits for
    /// one nail would give a thousand pounds for it, and whoever took that for the price of nails
    /// would found a works on it, reckon its walls by it, and offer more for the next nail.
    pub offered: Option<Price>,
    /// The same with those who would sow it or breed from it: whoever brings it from elsewhere sells to them as well. Whoever raises it himself goes by
    /// `offered`, or he takes his own bid of last week for what the thing is worth, and bids more.
    pub or_sown: Option<Price>,
}

/// What a stall says at the end of its day, before anybody has asked those who got nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stall {
    /// What it went for, if all of it is gone at that ([`crate::Meeting::paid`]), and what the last source that was needed asks.
    pub paid: Option<Price>,
    pub asked: Option<Price>,
    /// The cheapest that is still to be had.
    pub still: Option<Price>,
    /// What it costs to make here, for whatever is sold at the price on a door.
    pub costs: Option<Price>,
}

/// What each of so many bids got, and what it costs him, today or later.
pub fn had(bids: usize, trades: &[Trade], had: &mut Vec<(Amount, Coin)>) {
    had.clear();
    had.resize(bids, (Amount::NONE, Coin::NONE));
    for t in trades { let h = &mut had[t.bid]; (h.0, h.1) = (h.0 + t.amount, h.1 + t.price.of(t.amount)); }
}

/// Hears those who went home without. `had` says what each bid got and what that costs him, today or later, and `purse` what each could pay in all, with
/// what he would be trusted for.
pub fn told(bids: &[Bid], had: &[(Amount, Coin)], stall: Stall, comes: impl Fn(&Bid) -> For, purse: impl Fn(usize) -> Coin) -> Told {
    let Stall { paid, asked, still, costs: cost } = stall;
    // Nobody goes without at a price at which there is some left.
    let gone = |at: &Price| still.is_none_or(|s| s > *at);
    // What it costs to make, and not what the last one went for: that may have been a splinter for a penny, or one that somebody had to be rid of.
    let at = cost.filter(|c| c.0 > 0).or(asked).or(still);
    let (day, lacks) = (paid.filter(gone), at.is_none_or(|at| gone(&at)));
    let mut out = Told { at, ..Told::default() };
    // What each still wanted, step by step, as far as his coin goes at what he would give for it.
    let mut offers: [Vec<(i64, i64)>; 3] = Default::default();
    for (n, bid) in bids.iter().enumerate() {
        let ((got, spent), purse, why) = (had[n], purse(n).0, comes(bid));
        let beyond = |price: Price| (within(up_to(bid, price.0), purse, price.0.max(1)) - got.0).max(0);
        let (mut his, mut left, mut coin) = (0i64, got.0, (purse - spent.0).max(0));
        for (most, more) in bid.steps.iter().filter(|s| s.0.0 > 0 && s.1.0 > 0) {
            let rest = more.0 - left.min(more.0);
            left -= left.min(more.0);
            let some = within(rest, coin, most.0);
            coin = (coin - costs(some, most.0)).max(0);
            if some <= 0 { continue; }
            his = his.saturating_add(some);
            match why { For::TheWeek | For::OneOrder => offers[0].push((most.0, some)), For::HisStore => offers[1].push((most.0, some)), For::Seed => offers[2].push((most.0, some)), For::Sale => {} }
        }
        let short = if lacks { at.map_or(his, beyond) } else { 0 };
        let bare = if still.or(paid).is_none() { short } else { day.map_or(0, beyond) };
        out.bare.0 = out.bare.0.saturating_add(bare);
        if matches!(why, For::TheWeek | For::OneOrder | For::Seed) { out.unmet.0 = out.unmet.0.saturating_add(bare); }
        out.short.0 = out.short.0.saturating_add(short);
        match why { For::HisStore | For::OneOrder => out.to_keep.0 = out.to_keep.0.saturating_add(short), For::Sale => out.to_carry.0 = out.to_carry.0.saturating_add(short), _ => {} }
    }
    let [mut week, mut store, seed] = offers;
    // Whoever only lays it in says what it is worth where nobody else has gone without.
    let users = if week.is_empty() { &mut store } else { &mut week };
    out.offered = in_earnest(users, at);
    if !seed.is_empty() { users.extend(seed); }
    out.or_sown = in_earnest(users, at);
    out
}

/// The price at which a tenth of these offers would still buy: of those that go as far as `at`, if any does.
fn in_earnest(offers: &mut [(i64, i64)], at: Option<Price>) -> Option<Price> {
    offers.sort_unstable_by(|a, b| b.cmp(a));
    let dear = at.map_or(0, |at| offers.partition_point(|o| o.0 >= at.0));
    let offers = if dear > 0 { &offers[..dear] } else { &offers[..] };
    let all: f64 = offers.iter().map(|o| o.1 as f64).sum();
    let mut so_far = 0.0;
    offers.iter().find(|o| { so_far += o.1 as f64; so_far >= all * IN_EARNEST }).map(|o| Price(o.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meet::tests::{ask, bid};
    use crate::{Ask, NO_TRUST, OnTrust, TO_KEEP, TO_SELL, TO_SOW};

    fn hears(asks: &[Ask], bids: &[Bid], costs: f64) -> Told {
        let m = crate::posted(asks, bids, OnTrust::default(), Chance::new(7));
        let mut got = Vec::new();
        had(bids.len(), &m.trades, &mut got);
        told(bids, &got, Stall { paid: m.paid, asked: m.asked, still: m.still, costs: Some(Price::from_f64(costs)) }, Bid::comes_for, |n| bids[n].spend)
    }

    /// A copied book stands on a shelf at two thousand pounds. A printer who can make one for eighty hears how many would be bought at that, and nothing of
    /// whoever would not give so much either; and nobody has run short of what is still to be had at what it went for.
    #[test]
    fn a_dear_one_on_the_shelf_hides_nobody() {
        let bids = [bid(1, [(100.0, 3.0), (90.0, 4.0)], 1000.0, NO_TRUST), bid(2, [(70.0, 50.0), (0.0, 0.0)], 9000.0, NO_TRUST), bid(3, [(3000.0, 1.0), (0.0, 0.0)], 2100.0, NO_TRUST)];
        let t = hears(&[ask(1, 2.0, 2000.0)], &bids, 80.0);
        assert!((t.short.to_f64() - 7.0).abs() < 1e-6 && t.unmet.is_none(), "{t:?}");
        assert_eq!(t.at, Some(Price::from_f64(80.0)));
        // And where there is some left at what it costs nobody lacks any.
        assert!(hears(&[ask(1, 200.0, 80.0)], &bids, 80.0).short.is_none());
    }

    /// A clothier needs a tonne of yarn this week and has the coin to give six hundred for it. That he and a neighbour would lay in forty more at a hundred says how much could be
    /// sold, and nothing of what the one tonne is worth; nor does a merchant's hope, nor whoever would give a thousand and has not a penny.
    #[test]
    fn whoever_lays_it_in_does_not_hide_who_needs_it() {
        let two = |who, price, much, coin, days| bid(who, [(price, much), (0.0, 0.0)], coin, days);
        let bids = [two(1, 600.0, 1.0, 700.0, NO_TRUST), two(1, 100.0, 20.0, 9000.0, TO_KEEP), two(2, 100.0, 20.0, 9000.0, TO_KEEP), two(3, 900.0, 5.0, 9000.0, TO_KEEP | TO_SELL), two(4, 1000.0, 1.0, 0.0, NO_TRUST)];
        let t = hears(&[], &bids, 50.0);
        assert_eq!(t.offered, Some(Price::from_f64(600.0)));
        assert_eq!([t.short, t.to_keep, t.to_carry].map(|a| a.to_f64().round()), [46.0, 40.0, 5.0]);
        assert_eq!(hears(&[], &bids[1..3], 50.0).offered, Some(Price::from_f64(100.0)));
    }

    /// A merchant, a herdsman who wants one to breed from, and a butcher all went home without a beast. What the butcher would have given is what it is worth
    /// to anybody who uses it; the herdsman's offer counts for whoever would bring him one, and the merchant's for nobody.
    #[test]
    fn who_would_breed_from_it_does_not_say_what_it_is_worth() {
        let bids = [bid(1, [(900.0, 1.0), (0.0, 0.0)], 5000.0, TO_SELL), bid(2, [(400.0, 1.0), (0.0, 0.0)], 5000.0, TO_SOW), bid(3, [(5.0, 1.0), (0.0, 0.0)], 50.0, NO_TRUST)];
        let says = |bids: &[Bid]| { let t = hears(&[], bids, 1.0); [t.or_sown, t.offered].map(|p| p.map_or(0.0, Price::to_f64)) };
        assert_eq!(says(&bids), [400.0, 5.0]);
        assert_eq!(says(&bids[..2]), [400.0, 0.0]);
    }

    /// A bargeman who has the only boat in town asks ten times what one costs for it and wants three more himself. Nobody has any at that price, and nobody
    /// sells to himself: the town hears that three would be bought of whoever builds one, and what he would give.
    #[test]
    fn nobody_sells_to_himself() {
        let his = bid(1, [(1500.0, 3.0), (0.0, 0.0)], 9000.0, NO_TRUST);
        let own = Ask { who: his.who, ..ask(1, 0.5, 7000.0) };
        let t = hears(&[own], &[his], 700.0);
        assert_eq!([t.short.to_f64(), t.unmet.to_f64()], [3.0, 0.0]);
        // And a splinter of one that somebody else has sold says nothing of what a boat costs.
        let t = hears(&[own, ask(2, 0.001, 10.0)], &[his], 700.0);
        assert!((t.short.to_f64() - 2.999).abs() < 1e-9 && t.offered == Some(Price::from_f64(1500.0)), "{t:?}");
    }
}
