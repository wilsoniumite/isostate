//! What the dead leave behind. A family dies out, a works is given up, a town is no more: what
//! they had, what they owed and the ground they held belongs to somebody all the same.
//!
//! Each part hands on what its own people leave, on the day it happens: a family to its nearest, a
//! works to its firm, the farms of a town to those of the next. But coin is always on its way to
//! somebody: a rent that falls due next week, a share in a brewery, half a house that the builders
//! bring back. What comes to somebody who is no more lies there, and nobody would ever look. So
//! once a month a court goes through the books.
//!
//! | Who is no more | Whose it is |
//! |---|---|
//! | a family | the family it went over into, wherever that has gone since |
//! | a works | the firm that had it |
//! | the farms or the council of a town | those of the nearest town that is still there |
//! | anybody else, and whoever has left nobody | lenders first, as far as the coin goes; then the council, and where there is none the government |
//!
//! No public purse takes over what the dead owed. Their lenders get what there is, and lose the
//! rest: the bank finds that nobody pays, and lets go of it (`banks`).

use crate::slips::NO_ANSWER;
use base::*;
use board::{Look, Tray, WorksState};
use books::{BookAct, Terms};
use land::GroundAct;
use std::collections::BTreeSet;
use ways::WayAct;

/// Days that each part has for handing on what its own leave, before a court asks.
const GRACE: i32 = 10;

/// Goes through the books for those who are no more.
pub(crate) fn today(look: &Look, tray: &mut Tray) {
    if !look.turn(key_of("what the dead leave"), 30, "a court sits") { return; }
    let gone = |who: &Party| is_gone(look, *who);
    let purses = look.books.purses().filter(|(_, p)| p.coin.is_some()).map(|(_, p)| p.owner);
    let stores = look.books.stores().filter(|(_, s)| !s.goods.is_empty()).map(|(_, s)| s.owner);
    let deals = look.books.deals().flat_map(|(_, d)| [d.from, d.to]);
    let sites = look.land.sites.iter().filter(|(_, s)| s.gone.is_none()).map(|(_, s)| s.holder);
    let houses = look.land.streets.iter().filter(|(_, s)| s.gone.is_none()).flat_map(|(_, s)| s.houses.iter().map(|h| h.owner));
    let left: BTreeSet<Party> = purses.chain(stores).chain(deals).chain(sites).chain(houses).filter(gone).collect();
    for who in left {
        match heir(look, who) {
            Some(to) => pass_on(tray, who, to, home_of(look, to)),
            None => falls_to_all(look, tray, who),
        }
    }
}

fn is_gone(look: &Look, who: Party) -> bool {
    let long = |day: Option<Day>| day.is_some_and(|d| look.day - d > GRACE);
    let b = look.board;
    match who {
        Party::Group(id) => b.groups.get(id).is_some_and(|g| long(g.gone)),
        Party::Works(id) => b.works.get(id).is_some_and(|w| w.state == WorksState::Gone && long(Some(w.since))),
        Party::Firm(id) => b.firms.get(id).is_some_and(|f| long(f.gone)),
        Party::Farms(town) | Party::Council(town) => b.towns.get(town).is_some_and(|t| long(t.gone)),
        // Banks and merchants wind up their own.
        _ => false,
    }
}

/// Whoever of their own kind takes over everything, debts and all.
fn heir(look: &Look, who: Party) -> Option<Party> {
    let to = match who {
        Party::Group(id) => Party::Group(look.board.groups[id].heir?),
        Party::Works(id) => Party::Firm(look.board.works[id].firm),
        Party::Farms(town) => Party::Farms(nearest(look, town, |_| true)?),
        Party::Council(town) => Party::Council(nearest(look, town, |t| has_council(look, t))?),
        _ => return None,
    };
    // Nobody inherits who is no more himself, however lately, or who has no purse to put it in.
    let stands = match to {
        Party::Group(id) => look.board.groups.get(id).is_some_and(|g| g.gone.is_none()),
        Party::Firm(id) => look.board.firms.get(id).is_some_and(|f| f.gone.is_none()),
        _ => true,
    };
    (stands && !look.books.purses_of(to).is_empty()).then_some(to)
}

/// Nobody is left of them. The lenders have what there is, and what is over belongs to all.
fn falls_to_all(look: &Look, tray: &mut Tray, who: Party) {
    let owed = |d: &DealId| match look.books.deal(*d).terms { Terms::Loan { owed, .. } | Terms::Trust { owed, .. } if owed.is_some() => Some(owed), _ => None };
    let debts: Vec<(DealId, Coin)> = look.books.owes(who).into_iter().filter_map(|d| Some((d, owed(&d)?))).collect();
    if !debts.is_empty() {
        let coin: Coin = look.books.purses_of(who).into_iter().map(|p| look.books.can_pay(p)).sum();
        let all: Coin = debts.iter().map(|d| d.1).sum();
        if !coin.is_some() { return; }
        // It lies in one purse, so that every lender can be paid from it.
        let Some(purse) = look.books.purses_of(who).first().copied() else { return };
        for p in look.books.purses_of(who).into_iter().skip(1) { tray.book(who, NO_ANSWER, BookAct::Pay { from: p, to: purse, most: look.books.can_pay(p), why: books::Why::Moved }); }
        let shares = share_out(coin.min(all).0, &debts.iter().map(|d| d.1.to_f64()).collect::<Vec<_>>());
        for ((deal, _), share) in debts.iter().zip(shares) {
            if share > 0 { tray.book(who, NO_ANSWER, BookAct::Settle { deal: *deal, coin: Coin(share) }); }
        }
        return;
    }
    let Some((to, home)) = public(look, who) else { return };
    // Their rooms are let to others, and whoever they had hired looks for other work.
    for d in look.books.owes(who) {
        if matches!(look.books.deal(d).terms, Terms::Lease { .. } | Terms::Job { .. } | Terms::Dues { .. } | Terms::Supply { .. }) { tray.book(who, NO_ANSWER, BookAct::End { deal: d }); }
    }
    pass_on(tray, who, to, home);
}

fn pass_on(tray: &mut Tray, from: Party, to: Party, home: TownId) {
    tray.book(from, NO_ANSWER, BookAct::PassOn { from, to, home });
    tray.ground(from, NO_ANSWER, GroundAct::PassOn { from, to });
    tray.way(from, NO_ANSWER, WayAct::PassOn { from, to });
}

/// The council nearest to where they had their own, or the government.
fn public(look: &Look, who: Party) -> Option<(Party, TownId)> {
    let town = match who {
        Party::Group(id) => look.board.groups[id].town,
        Party::Works(id) => look.board.works[id].town,
        Party::Firm(id) => look.board.firms[id].home,
        Party::Farms(town) | Party::Council(town) => town,
        _ => return None,
    };
    if has_council(look, town) { return Some((Party::Council(town), town)); }
    let council = nearest(look, town, |t| has_council(look, t)).map(|t| (Party::Council(t), t));
    council.or_else(|| { let seat = look.board.treasury.seat?; (!look.books.purses_of(Party::State).is_empty()).then_some((Party::State, seat)) })
}

fn has_council(look: &Look, town: TownId) -> bool {
    look.board.towns.get(town).is_some_and(|t| t.gone.is_none()) && look.board.councils.get(town).is_some_and(|c| c.stands) && !look.books.purses_of(Party::Council(town)).is_empty()
}

fn nearest(look: &Look, town: TownId, will_do: impl Fn(TownId) -> bool) -> Option<TownId> {
    let at = look.board.towns.get(town)?.middle;
    look.board.towns_alive().filter(|(t, _)| *t != town && will_do(*t)).min_by(|a, b| a.1.middle.far(at).total_cmp(&b.1.middle.far(at)).then(a.0.cmp(&b.0))).map(|t| t.0)
}

fn home_of(look: &Look, who: Party) -> TownId {
    match who {
        Party::Group(id) => look.board.groups[id].town,
        Party::Firm(id) => look.board.firms[id].home,
        Party::Farms(town) | Party::Council(town) => town,
        _ => look.books.purses_of(who).first().map_or(TownId(0), |p| look.books.purse(*p).home),
    }
}
