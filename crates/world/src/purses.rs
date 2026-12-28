//! Whose all the coin is, what of it lies still, and where that of the dead goes.
//!
//! **Every purse belongs to somebody who wants something with it** (`TREATIES.md`, *Whose a purse is*). Each part says for its own what they do with
//! what is over. Two things belong to no part, and are here:
//!
//! * once a week it is counted for the board how much coin each kind of owner has, how much of that has not gone out for a year, and how much of
//!   theirs lies at a bank ([`board::CoinLies`]). It is a watch and no rule: nothing in the game goes by it;
//! * what lies in the purse of somebody who is no more, a family that died out, a firm that was wound up, a site that is finished, belongs to nobody. A payment
//!   that came too late lay there for ever. It falls to the council of the town, and where there is none to the state, as what nobody inherited always did.

use crate::World;
use base::*;
use board::{Board, CoinLies, Lies, Look, ProjectState, Tray, Whose, WorksState};
use books::{A_YEAR, BookAct, Books, Terms, Why};

/// Who is asked once a week, and for how many months a purse of the dead has lain there before anybody opens the drawer: whoever winds up a house is given that time.
const WEEK: i32 = 7;
const MONTHS: usize = 2;

/// What kind of owner somebody is, for whoever asks where coin lies.
pub fn whose(board: &Board, who: Party) -> Whose {
    match who {
        Party::Nobody | Party::Hand => Whose::Nobody,
        _ if is_gone(board, who) => Whose::Nobody,
        Party::Group(_) => Whose::Families,
        Party::Farms(_) => Whose::Farms,
        Party::Works(w) => if board.works.get(w).is_some_and(|w| w.own.sits > 0.0 || w.own.shops > 0.0) { Whose::Shops } else { Whose::Works },
        Party::Firm(_) => Whose::Works,
        Party::Merchant(_) => Whose::Merchants,
        Party::Bank(_) => Whose::Banks,
        Party::Council(_) => Whose::Councils,
        Party::State => Whose::State,
        Party::Project(p) => {
            if board.menders.binary_search(&p).is_ok() { return Whose::Menders; }
            // A company stands on the board as built by itself.
            match board.projects.get(p) { Some(line) if line.for_whom == who => Whose::Lines, _ => Whose::Sites }
        }
    }
}

/// Has somebody died, or been wound up? Merchants see to that themselves, month after month, until nothing is left (`trade`).
pub(crate) fn is_gone(board: &Board, who: Party) -> bool {
    let town = |t: TownId| board.towns.get(t).is_some_and(|t| t.gone.is_some());
    match who {
        Party::Group(g) => board.groups.get(g).is_some_and(|g| g.gone.is_some()),
        Party::Works(w) => board.works.get(w).is_some_and(|w| w.state == WorksState::Gone),
        Party::Firm(f) => board.firms.get(f).is_some_and(|f| f.gone.is_some()),
        Party::Bank(b) => board.banks.get(b).is_some_and(|b| b.gone.is_some()),
        Party::Farms(t) | Party::Council(t) => town(t),
        Party::Project(p) => board.menders.binary_search(&p).is_err() && board.projects.get(p).is_some_and(|l| match l.state { ProjectState::GivenUp => true, ProjectState::Finished => l.for_whom != who, _ => false }),
        _ => false,
    }
}

/// Counted once a week, and at once where nobody has counted yet.
pub(crate) fn count(books: &Books, board: &mut Board, day: Day) {
    if day.0.rem_euclid(WEEK) != 0 && board.lies != CoinLies::default() { return; }
    let mut all = CoinLies::default();
    for (id, p) in books.purses() {
        if p.closed { continue; }
        let one: &mut Lies = &mut all.of[whose(board, p.owner) as usize];
        one.coin += p.coin;
        one.still += books.lay_still(id, A_YEAR);
        one.purses += p.coin.is_some() as u32;
    }
    for (_, d) in books.deals() {
        if d.ended.is_some() { continue; }
        match &d.terms {
            Terms::Savings { owed } => all.of[whose(board, d.to) as usize].at_bank += *owed,
            Terms::Loan { owed, .. } | Terms::Trust { owed, .. } => all.of[whose(board, d.from) as usize].owes += *owed,
            _ => {}
        }
    }
    board.lies = all;
}

/// What nobody inherited.
pub(crate) fn of_the_dead(world: &World) -> Tray {
    let mut tray = Tray::new();
    let look: Look = look!(world);
    if look.day.0.rem_euclid(WEEK) != 0 { return tray; }
    let stands = |t: TownId| look.board.towns.get(t).is_some_and(|t| t.gone.is_none());
    for (id, p) in look.books.purses() {
        if p.closed || !look.books.lay_still(id, MONTHS).is_some() || !is_gone(look.board, p.owner) { continue; }
        // Of a town that was given up, the next one.
        let town = if stands(p.home) { Some(p.home) } else {
            let was = look.board.towns.get(p.home).map(|t| t.middle);
            was.and_then(|was| look.board.towns_alive().min_by(|a, b| a.1.middle.far(was).total_cmp(&b.1.middle.far(was)).then(a.0.cmp(&b.0))).map(|t| t.0))
        };
        let heir = town.and_then(|t| look.books.purses_of(Party::Council(t)).first().copied()).or_else(|| look.books.purses_of(Party::State).first().copied());
        let Some(to) = heir else { continue };
        tray.book(p.owner, 0, BookAct::Pay { from: id, to, most: look.books.can_pay(id), why: Why::Inherited });
    }
    tray
}
