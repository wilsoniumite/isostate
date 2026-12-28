//! How much there is of what the books hold, beside those who are there to need it: for whoever watches whether a long game stays well.
//!
//! What is gone through every day costs by its rows, also those that ended long ago, and what is kept every year weighs by them. In a country of 1854 there
//! were thirty-one purses for each family, works, firm and site, where a year after its beginning there had been two or three, and nobody had counted.
//! It depends on nothing but the country, so it says the same on every computer, however busy that is. Nothing in the game goes by it.

use crate::World;
use base::*;
use board::{Board, WorksState};

/// The rows of one of the three books.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rows {
    /// Every row there ever was: what is over is closed and never struck out.
    pub all: usize,
    /// Not closed.
    pub stand: usize,
    /// Of those that stand, the ones of somebody who died, was wound up or is finished; of a promise, on either side.
    pub gone: usize,
    /// And of these the ones in which there is nothing.
    pub empty: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub towns: usize,
    /// Everybody who may own something and is there today: families, works, firms, merchants and carriers, what is planned or being built, banks and towns.
    pub living: usize,
    pub purses: Rows,
    pub stores: Rows,
    pub promises: Rows,
}

impl World {
    /// Who has died, was wound up or is finished, or never was anybody: for whoever asks it of every row of a book. Of merchants trade is asked who is there, and not the board who
    /// has ended: one who was struck off the list and has a purse all the same is found by it.
    pub fn gone(&self) -> impl Fn(Party) -> bool + '_ {
        let merchants = self.parts.trade.there();
        move |who| match who {
            Party::Nobody => true,
            Party::Merchant(m) => merchants.binary_search(&m).is_err(),
            _ => self.board.gone_since(who).is_some(),
        }
    }

    /// Goes through the books once.
    pub fn counts(&self) -> Counts {
        let (books, gone) = (&self.books, self.gone());
        let [purses, stores, promises] = books.rows();
        let mut c = Counts { towns: self.board.towns_alive().count(), living: living(&self.board) + self.parts.trade.there().len(), ..Counts::default() };
        let mut add = |to: &mut Rows, gone: bool, empty: bool| {
            to.stand += 1;
            to.gone += usize::from(gone);
            to.empty += usize::from(gone && empty);
        };
        c.purses.all = purses;
        for (_, p) in books.purses() { add(&mut c.purses, gone(p.owner), !p.coin.is_some()); }
        c.stores.all = stores;
        for (_, s) in books.stores() { add(&mut c.stores, gone(s.owner), s.goods.iter().all(|g| !g.1.is_some())); }
        c.promises.all = promises;
        for (_, d) in books.deals() { add(&mut c.promises, gone(d.from) || gone(d.to), false); }
        c
    }
}

fn living(board: &Board) -> usize {
    let groups = board.groups.rows().iter().filter(|g| g.gone.is_none()).count();
    let works = board.works.rows().iter().filter(|w| !matches!(w.state, WorksState::Derelict | WorksState::Gone)).count();
    let firms = board.firms.rows().iter().filter(|f| f.gone.is_none()).count();
    let banks = board.banks.rows().iter().filter(|b| b.gone.is_none()).count();
    groups + works + firms + banks + board.projects_alive().count() + board.towns_alive().count()
}
