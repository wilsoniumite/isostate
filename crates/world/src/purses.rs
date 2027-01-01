//! Whose all the coin is, and what of it lies still.
//!
//! **Every purse belongs to somebody who wants something with it** (`TREATIES.md`, *Whose a purse is*). Each part says for its own what they do with
//! what is over, and what somebody leaves who is no more is seen to in [`crate::over`]. Here it is counted once a week for the board how much coin each kind of
//! owner has, how much of that has not gone out for a year, and how much of theirs lies at a bank ([`board::CoinLies`]). It is a watch and no rule: nothing in the
//! game goes by it.

use base::*;
use board::{Board, CoinLies, Lies, Whose};
use books::{A_YEAR, Books, Terms};

const WEEK: i32 = 7;

/// What kind of owner somebody is, for whoever asks where coin lies.
pub fn whose(board: &Board, who: Party) -> Whose {
    match who {
        Party::Nobody | Party::Hand => Whose::Nobody,
        _ if board.gone_since(who).is_some() => Whose::Nobody,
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

impl crate::World {
    /// For a trial, and no rule of the game: between two days every purse has `times` what lies in it, notes and all, and what is made out of nothing
    /// is metal. Below one as much metal goes as there is. Nobody is told. How many pounds more there are.
    pub fn every_purse(&mut self, times: f64) -> Coin {
        let all: Vec<(PurseId, Coin)> = self.books.purses().filter(|(_, p)| !p.closed && p.coin.0 > 0).map(|(id, p)| (id, Coin((p.coin.0 as f64 * (times - 1.0)).round() as i64))).collect();
        all.into_iter().filter(|x| x.1.0 != 0).map(|(purse, coin)| match self.books.act(books::BookAct::Coin { purse, coin }, self.day) { books::BookDone::Paid(c) => c, _ => Coin::NONE }).sum()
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
