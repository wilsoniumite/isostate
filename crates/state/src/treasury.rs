//! The government's own purse: how high the taxes are, what is borrowed when they come too
//! late, what is cut when they cannot be enough, its house and its clerks, and the mint.
//!
//! Every quarter, on a day drawn for it, it holds what the laws promise against what the
//! taxes are laid on, and moves the four rates in step half of the way to where they would
//! be enough. Half, because the figures are of last year. That is all that steers it, so a
//! new pension is felt by whoever pays within a year and not in a week.

use crate::{
    State,
    chores::{self, Reach},
    build,
    given::*,
    hall,
    laws::InForce,
    roads::Mending,
    services,
    slips::{Asked, NO_ANSWER},
    sums::{self, MONTH, QUARTER},
};
use base::*;
use board::{Happening, Look, Thing, Tray, What};
use books::{BookAct, Pledge, Terms, Why};
use facts::{LoanKind, Task, Ware};
use market::Bid;

pub(crate) fn today(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    s.hall.fade();
    let me = look.chance.who(s.hall.key);
    if s.hall.town.is_none_or(|t| look.board.towns.get(t).is_none_or(|l| l.gone.is_some())) { take_seat(s, look, tray); }
    if look.day.is_turn_of(me, MONTH, "looks whether it can stand") { stand(s, look, tray, force); }
    if look.day.is_turn_of(me, MONTH, "is trusted to judge") {
        // Trust in a court comes and goes more slowly than its judges, and goes too where there is
        // no government left to pay them.
        let sits = if s.stands { chores::met(look, &s.hall, "court", force, &reach(s, look, force)) } else { 0.0 };
        s.court += (sits - s.court) * (MONTH as f64 / (look.given(&COURT_YEARS).max(0.1) * calendar::DAYS_IN_YEAR as f64)).min(1.0);
    }
    if !s.stands { return; }
    s.hall.ask_for_purse(look, tray);
    if look.day.is_turn_of(me, QUARTER, "sets the taxes") { set_taxes(s, look, force); }
    if look.day.is_turn_of(me, MONTH, "sees to its house") { keep_house(s, look, tray, force); }
    if look.day.is_turn_of(me, calendar::DAYS_IN_YEAR, "thinks of building") {
        if let Some(t) = s.hall.town { s.hall.places.iter_mut().for_each(|p| build::look_after(p, look, t)); }
        let reach = reach(s, look, force);
        build::think(&mut s.hall, look, force, &reach);
    }
    s.hall.to_market(look, tray);
    s.hall.work(look, tray, &[]);
    borrow(s, look, tray);
    mint(s, look, tray);
}

/// The largest town, if it has none or its own is gone. Papers and coin go along.
fn take_seat(s: &mut State, look: &Look, tray: &mut Tray) {
    let Some((t, _)) = look.board.towns_alive().max_by(|a, b| a.1.people.cmp(&b.1.people).then(b.0.cmp(&a.0))) else { return };
    let had = s.hall.town.replace(t);
    // Whom it had hired stays behind. Its old houses are nobody's concern any more.
    for p in s.hall.posts.drain(..) { tray.book(Party::State, NO_ANSWER, BookAct::End { deal: p.deal }); }
    s.hall.hands.clear();
    s.hall.goods.clear();
    if s.hall.purse.is_some() { tray.book(Party::State, NO_ANSWER, BookAct::Rehome { owner: Party::State, home: t }); }
    if had.is_some() {
        tray.tell(Happening {
            day: look.day,
            what: What::LawChanged,
            of: vec![Thing::Town(t)],
            at: look.board.towns.get(t).map(|l| l.middle),
            said: Said::new("state.seat.moves").with(Arg::Town(t)),
            because: Some(Said::new("state.because.seat_gone")),
            weight: 2.0,
        });
    }
}

/// New land begins without a government. One comes when the taxes of the law would keep a
/// chamber of clerks, and goes when they would not keep half of one.
fn stand(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    let Some(town) = s.hall.town else { return };
    let Some(clerk) = hall::a_year_of(look, town, Task::Clerking) else { return };
    let least = clerk * look.given(&LEAST_CLERKS);
    // Before the first round of counting is over nobody can say.
    if s.sums.heads() <= 0.0 { return; }
    let could = sums::most(look, &sums::laid(&s.sums, force, &s.wide));
    let stands = could > if s.stands { least / 2.0 } else { least };
    if stands == s.stands { return; }
    s.stands = stands;
    if !stands {
        for p in s.hall.posts.drain(..) { tray.book(Party::State, NO_ANSWER, BookAct::End { deal: p.deal }); }
        s.hall.chores.clear();
        s.level = 0.0;
    }
    tray.tell(Happening {
        day: look.day,
        what: What::LawChanged,
        of: vec![Thing::Town(town)],
        at: look.board.towns.get(town).map(|l| l.middle),
        said: Said::new(if stands { "state.begins" } else { "state.ends" }).with(Arg::Town(town)),
        because: Some(Said::new(if stands { "state.because.can_pay" } else { "state.because.cannot_pay" })),
        weight: 3.0,
    });
}

/// Pounds that go out in a year, but for silver, which comes back as coin.
fn goes_out(s: &State, look: &Look) -> f64 {
    let silver = look.facts.good(services::SILVER).map_or(0.0, |g| s.hall.spent.of(Why::Bought(look.facts.find.good_ware[g])));
    (s.hall.spent.sum() - silver).max(0.0)
}

/// Pounds a year that it has to find: what the laws promise, what it owes the towns for
/// what the law asks of them, its own house, and its debts, less what the firms it owns
/// bring in.
pub(crate) fn needs(s: &State, look: &Look, force: &InForce) -> f64 {
    let p = sums::promised(look, &s.sums, force, &s.wide);
    let grants: f64 = s.councils.rows().iter().filter(|c| c.stands).map(|c| c.grant).sum();
    let house = s.hall.need + s.hall.mending(look) + build::saving(&s.hall, look);
    (p.pensions + p.relief + p.care + p.grants + grants + house + s.hall.debts(look.books) - s.hall.took.of(Why::Share)).max(0.0)
}

/// The government of an old country on the evening on which it is laid out: its taxes are as high as they
/// have to be, its clerks and judges are at their desks, and in its chest lies coin for the months that it
/// keeps in hand, for pensions and relief as well as for its own house.
pub(crate) fn as_ever(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    if !s.stands { return; }
    s.hall.forget_ruins(look);
    let reach = reach(s, look, force);
    let could = sums::most(look, &sums::laid(&s.sums, force, &s.wide));
    chores::plan(&mut s.hall, look, force, &reach, &Mending::default(), could);
    let has = s.hall.as_ever(look, tray);
    let laid = sums::laid(&s.sums, force, &s.wide);
    let needs = needs(s, look, force);
    s.level = sums::level(look, &laid, needs);
    s.able = if needs > 0.0 { (could / needs).min(1.0) } else { 1.0 };
    s.hall.took.add(Why::Tax, needs.min(could));
    let more = Coin::from_f64(needs.min(could) / 12.0 * look.given(&IN_HAND) - has);
    if let (Some(purse), true) = (s.hall.purse, more.is_some()) { tray.book(Party::State, crate::slips::NO_ANSWER, BookAct::Coin { purse, coin: more }); }
}

fn set_taxes(s: &mut State, look: &Look, force: &InForce) {
    // Before the first round of counting is over there is nothing to go by.
    if s.sums.heads() <= 0.0 { return; }
    let needs = needs(s, look, force);
    let laid = sums::laid(&s.sums, force, &s.wide);
    // The chest is filled up, or run down, within about a year.
    let chest = needs / 12.0 * look.given(&IN_HAND) - s.hall.at_hand(look);
    let wants = sums::level(look, &laid, needs + chest);
    s.level += (wants - s.level) * look.given(&MOVES);
    // What cannot be had at any height is not paid out: everybody it was promised to gets
    // the same share of it.
    let could = sums::most(look, &laid);
    s.able = if needs > 0.0 { (could / needs).min(1.0) } else { 1.0 };
}

fn reach(s: &State, look: &Look, force: &InForce) -> Reach {
    Reach {
        people: s.sums.heads(),
        income: s.sums.towns.rows().iter().map(|t| t.income).sum(),
        dues: chores::dues(look, s.sums.heads(), force),
        ..Reach::default()
    }
}

fn keep_house(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    s.hall.forget_ruins(look);
    s.hall.forget_lost(look);
    let reach = reach(s, look, force);
    // Its own house comes out of the same taxes as everything else, and first: without
    // clerks nothing comes in at all.
    let could = sums::most(look, &sums::laid(&s.sums, force, &s.wide));
    chores::plan(&mut s.hall, look, force, &reach, &Mending::default(), could);
    build::start(&mut s.hall, look, tray, force, &reach, 0.0);
    // What it holds ready for the towns is not for its own clerks.
    s.hall.laid_by = look.board.towns_alive().filter_map(|(t, _)| s.councils.get(t)).map(|c| c.claim).sum();

    let short = s.able < 0.98;
    if short != s.short {
        s.short = short;
        if short { tell_short(look, tray, None, 0); }
    }
}

/// Borrows when the chest runs low, against the taxes; pays back when it is full. The
/// lenders decide whether they trust it.
fn borrow(s: &mut State, look: &Look, tray: &mut Tray) {
    let (Some(town), Some(purse)) = (s.hall.town, s.hall.purse) else { return };
    let month = goes_out(s, look) / 12.0;
    // What is held for the schools of the law is not there to pay lenders with.
    let coin = s.hall.at_hand(look);
    let hand = look.given(&IN_HAND);
    if coin > month * (hand + 2.0) {
        // One loan at a time, the oldest first, and not every day.
        if !look.day.is_turn_of(look.chance.who(s.hall.key), MONTH, "pays back") { return; }
        if let Some(d) = s.hall.loans(look.books).first() {
            if let Terms::Loan { owed, .. } = look.books.deal(*d).terms {
                let back = Coin::from_f64(coin - month * (hand + 1.0)).min(owed);
                if back.is_some() { tray.book(Party::State, NO_ANSWER, BookAct::Settle { deal: *d, coin: back }); }
            }
        }
        return;
    }
    let ware = look.facts.ware(Ware::Loan(LoanKind::Safe));
    if month <= 0.0 || coin > month || !look.meets(town, ware) { return; }
    // What brings the chest back to where it should be. It takes less when it is dear.
    let lacks = month * hand - coin;
    tray.bid(town, ware, Bid {
        who: Party::State,
        purse,
        store: None,
        steps: market::steps(Price::from_f64(look.given(&cost::PUBLIC_WAITS)), Amount::from_f64(lacks), 1.0),
        spend: Coin::from_f64(lacks),
        days: (look.given(&PAYS_BACK) * calendar::DAYS_IN_YEAR as f64) as i32,
        pledge: Some(Pledge::Taxes),
    });
}

/// The mint buys silver at its seat at a price that never changes, because a pound is so
/// many grams of it. So coin grows as long as digging silver costs less than a pound a
/// pound, and stops by itself when it costs more.
fn mint(s: &mut State, look: &Look, tray: &mut Tray) {
    let (Some(town), Some(purse), Some(store)) = (s.hall.town, s.hall.purse, s.hall.store) else { return };
    let Some(silver) = look.facts.good(services::SILVER) else { return };
    // What was bought yesterday is struck today, and comes out as coin tomorrow.
    let lies = look.books.has(store, silver);
    if lies.is_some() {
        let tag = s.slips.write(look.day, Asked::Silver(lies));
        tray.book(Party::State, tag, BookAct::Run { store, takes: vec![(silver, lies)], gives: Vec::new(), why: Why::UsedUp });
    }
    let ware = look.facts.find.good_ware[silver];
    if !look.meets(town, ware) { return; }
    let pays = Price::from_f64(coin_in(look, silver) * (1.0 - look.given(&MINT_KEEPS)));
    // It pays out of the chest and has it back in two days, so it can buy with all of it
    // but what the wages of the week need.
    let spend = Coin::from_f64(s.hall.coin(look) - goes_out(s, look) / 52.0).at_least_none();
    if spend.is_none() || pays.0 <= 0 { return; }
    let much = pays.buys(spend);
    let none = (Price(0), Amount::NONE);
    tray.bid(town, ware, Bid { who: Party::State, purse, store: Some(store), steps: [(pays, much), none, none, none], spend, days: 0, pledge: None });
}

/// Pounds struck from one measure of silver.
fn coin_in(look: &Look, silver: GoodId) -> f64 { look.given(&MINT_PRICE) * look.facts.goods[silver].weight_t }

/// The silver is melted: now there is that much more coin in the region.
pub(crate) fn struck(s: &State, look: &Look, tray: &mut Tray, silver: Amount, share: f64) {
    let (Some(purse), Some(good)) = (s.hall.purse, look.facts.good(services::SILVER)) else { return };
    let coin = Coin::from_f64(coin_in(look, good) * silver.to_f64() * share);
    if coin.is_some() { tray.book(Party::State, NO_ANSWER, BookAct::Coin { purse, coin }); }
}

/// Told once when the money ends, and not again until it has been enough in between.
pub(crate) fn tell_short(look: &Look, tray: &mut Tray, town: Option<TownId>, cut: u16) {
    let mut said = Said::new(if town.is_some() { "state.short.town" } else { "state.short" });
    if let Some(t) = town { said = said.with(Arg::Town(t)).with(Arg::Number(cut as f64, Unit::Count)); }
    tray.tell(Happening {
        day: look.day,
        what: What::TreasuryShort,
        of: vec![town.map_or(Thing::Region, Thing::Town)],
        at: town.and_then(|t| look.board.towns.get(t)).map(|l| l.middle),
        said,
        because: Some(Said::new("state.because.no_rate_enough")),
        weight: if town.is_some() { 0.6 } else { 2.0 },
    });
}
