//! Does everything add up? Asked on the first day and on the last of every month, and never switched off.
//!
//! Every purse and every good is the books' to check, every tract and site the land's, and
//! every part looks through its own memory. What nobody else looks at is checked here: the
//! ways, and the page of the board that the world writes. A region in which something does
//! not add up stops there and says what, because every day after it would be about another
//! world.

use crate::{Stopped, World};
use base::*;
use board::{WareLine, WorksState};
use books::{Pledge, Terms};
use rayon::prelude::*;

/// No more than so many faults of one kind are told. After that they say nothing new.
const TOLD: usize = 20;

/// Loans on one kind of thing: how many there are and pounds that are owed on them, and of those the ones whose debtor does not have the thing any more.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pledged { pub loans: usize, pub owed: f64, pub bare: usize, pub bare_owed: f64 }

impl World {
    /// Does whoever owes a loan still have what it was lent on? Of a family with a loan on a field any field of its own will do, for the lender may take each of them. None for what
    /// nobody can lose: taxes, a promise, a line and what is still being built.
    fn has_still(&self, who: Party, on: Pledge) -> Option<(&'static str, bool)> {
        let (land, board) = (&self.land, &self.board);
        let holds = |t: TractId| land.tracts.get(t).is_some_and(|t| t.held.iter().any(|h| h.holder == who && h.m2 > 0));
        Some(match on {
            Pledge::Houses(street) => ("houses", land.streets.get(street).is_some_and(|s| s.gone.is_none() && s.houses.iter().any(|h| h.owner == who && h.count > 0))),
            Pledge::Ground(tract) => ("ground", holds(tract) || matches!(who, Party::Group(g) if board.holds(g).is_some_and(|h| h.owned > 0.0))),
            Pledge::Works(id) => ("works", board.works.get(id).is_some_and(|w| w.state != WorksState::Gone && (who == Party::Works(id) || who == Party::Firm(w.firm)))),
            Pledge::Goods(store) => ("goods", self.books.get_store(store).is_some_and(|s| s.owner == who && !s.closed)),
            Pledge::Taxes | Pledge::Promise(_) | Pledge::Link(_) | Pledge::Project(_) => return None,
        })
    }

    /// All loans of those who are there, by what they were lent on. A count and no fault: the game goes on, and the lender finds out when he comes for it.
    pub fn pledged(&self) -> [(&'static str, Pledged); 4] {
        let mut out = ["houses", "ground", "works", "goods"].map(|k| (k, Pledged::default()));
        let gone = self.gone();
        for (_, d) in self.books.deals() {
            let Terms::Loan { owed, against, .. } = d.terms else { continue };
            if !owed.is_some() || gone(d.from) { continue; }
            let Some((what, has)) = self.has_still(d.from, against) else { continue };
            let Some((_, p)) = out.iter_mut().find(|x| x.0 == what) else { continue };
            (p.loans, p.owed) = (p.loans + 1, p.owed + owed.to_f64());
            if !has { (p.bare, p.bare_owed) = (p.bare + 1, p.bare_owed + owed.to_f64()); }
        }
        out
    }

    pub(crate) fn month(&self) -> Result<(), (Stopped, bool)> {
        let look = look!(self);
        let books = || {
            let _step = watch!("the month's check/books");
            self.books.check(&self.facts)
        };
        let land = || {
            let _step = watch!("the month's check/land");
            self.land.check()
        };
        let parts = || {
            let _step = watch!("the month's check/parts");
            self.parts.check(&look)
        };
        let ((faults, land), (parts, (ways, wares))) =
            rayon::join(|| rayon::join(books, land), || rayon::join(parts, || rayon::join(|| self.ways_hold(), || self.lines_hold())));
        if faults.is_empty() && land.is_empty() && parts.is_empty() && ways.is_empty() && wares.is_empty() {
            return Ok(());
        }
        let only_notes = faults.is_empty() && land.is_empty() && ways.is_empty() && wares.is_empty();
        let others = land.into_iter().chain(ways).chain(wares).chain(parts).collect();
        Err((Stopped { day: self.day, faults, others }, only_notes))
    }

    /// From now on it goes on where all coin and goods, the land, the ways and the prices are in order and only what some part keeps in its own notes is not. For whoever plays: a trading house
    /// that remembered a ton and a half of scrap copper too many ended a game of 135 years (30 December 2026). Whoever tries things wants it to stop there, and finds what is wrong.
    pub fn goes_on(&mut self) { self.bench.goes_on = true; }
    /// What was let pass since this was last asked, and on which day.
    pub fn let_pass(&mut self) -> Vec<String> { std::mem::take(&mut self.bench.slips) }

    pub(crate) fn lets_pass(&mut self, (why, only_notes): (Stopped, bool)) -> Result<(), Stopped> {
        if !(self.bench.goes_on && only_notes) { return Err(why); }
        self.bench.slips.extend(why.others);
        Ok(())
    }

    /// A way that stands runs from one point that is there to another, and what is noted of
    /// it is a number.
    fn ways_hold(&self) -> Vec<String> {
        let there = |node: NodeId| self.ways.nodes.get(node).is_some_and(|n| n.gone.is_none());
        let mut out: Vec<String> = self
            .ways
            .links
            .rows()
            .par_iter()
            .enumerate()
            .with_min_len(512)
            .filter(|(_, l)| l.closed.is_none())
            .filter_map(|(id, l)| {
                if !l.ends.iter().all(|n| there(*n)) {
                    return Some(format!("ways: link {id} hangs on a point that is not there"));
                }
                let numbers = [l.sound, l.tonnes[0], l.tonnes[1], l.people[0], l.people[1], l.felt];
                let sound = numbers.iter().all(|x| x.is_finite() && *x >= 0.0) && l.length_m.is_finite() && l.length_m >= 0.0;
                (!sound).then(|| format!("ways: link {id} holds a number that is none: {numbers:?} over {} m", l.length_m))
            })
            .collect();
        out.truncate(TOLD);
        out
    }

    fn lines_hold(&self) -> Vec<String> {
        let b = &self.board;
        let mut out = Vec::new();
        for (what, rows) in [("wares", b.wares.rows()), ("costs", b.costs.rows())] {
            if rows < b.towns.len() {
                out.push(format!("world: the page of {what} has {rows} rows for {} towns", b.towns.len()));
            }
        }
        let below = |l: &WareLine| {
            l.stored.0 < 0 || [l.sold, l.unmet, l.short, l.offered, l.made, l.used, l.came, l.went].iter().any(|a| *a < ByMonth::NONE)
                || [l.price, l.slow, l.year_ago, l.next, l.turned_away].iter().flatten().any(|p| p.0 < 0)
        };
        let wide = b.wares.columns().max(1);
        for (n, line) in b.wares.cells().iter().enumerate().filter(|(_, l)| below(l)).take(TOLD) {
            out.push(format!("world: ware {} in town {} has a figure below nought: {line:?}", n % wide, n / wide));
        }
        out
    }
}
