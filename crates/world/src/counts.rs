//! How much there is of what the books hold, beside those who are there to need it: for whoever watches whether a long game stays well.
//!
//! What is gone through every day costs by its rows, also those that ended long ago, and what is kept every year weighs by them. In a country of 1854 there
//! were thirty-one purses for each family, works, firm and site, where a year after its beginning there had been two or three, and nobody had counted.
//! It depends on nothing but the country, so it says the same on every computer, however busy that is. Nothing in the game goes by it.

use crate::World;
use base::*;
use board::{Board, ProjectState, ProjectWhat, WorksState};
use facts::RoomKind;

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

    /// Measures of each good that families have eaten, burnt, worn out and had done for them since this world was woken: what they live on, whether they
    /// bought it or grew it, and nothing of what goes into their benches and their fields. Whoever wants it of a year takes off what it was at the beginning.
    pub fn used_at_home(&self) -> Vec<f64> { self.facts.goods.ids().map(|g| self.bench.homes.get(g.index()).map_or(0.0, |n| Amount(*n).to_f64())).collect() }

    pub(crate) fn note_homes(&mut self, used: impl IntoIterator<Item = (GoodId, i64)>) {
        self.bench.homes.resize(self.facts.goods.len(), 0);
        for (good, much) in used { self.bench.homes[good.index()] += much; }
    }

    /// A song and a haircut are had as they are sold, and nobody writes that down a second time.
    pub(crate) fn note_served(&mut self) {
        let served = |ware: WareId| if let facts::Ware::Good(g) = self.facts.wares[ware] { (self.facts.goods[g].spoils_a_day > 0.5).then_some(g) } else { None };
        let had: Vec<(GoodId, i64)> = self.bench.trades.iter().filter(|t| matches!(t.buyer, Party::Group(_))).filter_map(|t| Some((served(t.ware)?, t.amount.0))).collect();
        self.note_homes(had);
    }

    /// Goes through the books once.
    pub fn counts(&self) -> Counts {
        let (books, gone) = (&self.books, self.gone());
        let [purses, stores, promises] = books.rows();
        let mut c = Counts { towns: self.board.towns_alive().count(), living: living(&self.board) + self.parts.trade.there().len(), ..Counts::default() };
        let add = |to: &mut Rows, gone: bool, empty: bool| {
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

/// Who sleeps in the streets of the towns, what a room lets for there and in the lanes on their land, and what became of the rows of houses that somebody had built to let.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dwelling {
    /// People whose work is in the streets of a town, wherever they sleep.
    pub work_there: f64,
    /// People who sleep in the streets: those of them who have their work there, those who have it out on the land, and those who are bound to neither.
    pub sleep_there: [f64; 3],
    /// Those in the streets of the largest town.
    pub largest: f64,
    /// Rooms in the streets and in the lanes, and pounds a year for one of them, on the mean of the rooms.
    pub rooms: [f64; 2],
    pub rents: [f64; 2],
    /// Pounds a year for which the usual room in the streets of a town has to let if building one at its edge is to pay.
    pub has_to_bring: f64,
    /// Of the rooms in the streets, those in houses that need a mason and a joiner: whoever can lay sods or logs puts up the others by himself (`own_hands` in the facts).
    pub of_masons: f64,
    /// Rooms that were finished since the first day in the streets and in the lanes, and rooms in rows that were given up after their first walls stood.
    pub finished: [f64; 2],
    pub given_up: [f64; 2],
    /// Of a thousand people who sleep in the streets, how many died in the last year, and of a thousand on the land.
    pub died: [f64; 2],
}

impl World {
    pub fn dwelling(&self) -> Dwelling {
        let (board, facts) = (&self.board, self.facts());
        let mut d = Dwelling::default();
        for (_, g) in board.groups_alive() {
            let heads = f64::from(g.women + g.men + g.children);
            let [town, land] = g.works_at.map(f64::from);
            // Which of the families of a group sleep in the streets nobody has written down. Those who work there have most reason to.
            let inside = f64::from(g.inside).clamp(0.0, 1.0);
            let first = inside.min(town);
            let farmers = (inside - first) * land / (1.0 - town).max(1e-9);
            d.work_there += heads * town;
            for (x, n) in d.sleep_there.iter_mut().zip([first, farmers, (inside - first - farmers).max(0.0)]) { *x += heads * n; }
        }
        let kinds = [RoomKind::Home, RoomKind::Lane];
        let mut heads = [0.0f64; 2];
        for (id, t) in board.towns_alive() {
            if let Some(l) = board.living.get(id) {
                let [streets, all] = [l.in_streets[1], l.in_a_year[1]].map(|n| n.to_f64().0);
                (d.died, heads) = ([d.died[0] + streets, d.died[1] + (all - streets).max(0.0)], [heads[0] + f64::from(t.people), heads[1] + f64::from(t.country)]);
            }
            d.largest = d.largest.max(f64::from(t.people));
            let rooms = [t.rooms.saturating_sub(t.lane_rooms), t.lane_rooms].map(f64::from);
            for (n, kind) in kinds.into_iter().enumerate() {
                let line = &board.wares[(id, facts.ware(facts::Ware::Room(kind)))];
                let rent = line.slow.or(line.price).map_or(0.0, |p| p.to_f64() * 12.0);
                (d.rooms[n], d.rents[n]) = (d.rooms[n] + rooms[n], d.rents[n] + rent * rooms[n]);
            }
        }
        for (died, heads) in d.died.iter_mut().zip(heads) { *died *= 1000.0 / heads.max(1.0); }
        for (rent, rooms) in d.rents.iter_mut().zip(d.rooms) { *rent /= rooms.max(1.0); }
        for (_, s) in self.land.streets.iter().filter(|(id, s)| s.gone.is_none() && board.rooms_of(*id) == RoomKind::Home) {
            d.of_masons += s.houses.iter().filter(|h| !facts.builds[h.build].own_hands).map(|h| cost::rooms_in(facts, h.build, h.storeys) * f64::from(h.count)).sum::<f64>();
        }
        let pays = self.rooms_pay();
        d.has_to_bring = pays.iter().map(|x| x.1.pays_from * x.1.rooms).sum::<f64>() / pays.iter().map(|x| x.1.rooms).sum::<f64>().max(1.0);
        for (_, p) in board.projects.iter() {
            let ProjectWhat::Homes { build, count, storeys, street, .. } = p.what else { continue };
            let lane = usize::from(street.is_some_and(|s| board.rooms_of(s) == RoomKind::Lane));
            let rooms = cost::rooms_in(facts, build, storeys) * f64::from(count);
            match p.state {
                ProjectState::Finished => d.finished[lane] += rooms,
                ProjectState::GivenUp if p.has_walls() => d.given_up[lane] += rooms,
                _ => {}
            }
        }
        d
    }
}

fn living(board: &Board) -> usize {
    let groups = board.groups.rows().iter().filter(|g| g.gone.is_none()).count();
    let works = board.works.rows().iter().filter(|w| !matches!(w.state, WorksState::Derelict | WorksState::Gone)).count();
    let firms = board.firms.rows().iter().filter(|f| f.gone.is_none()).count();
    let banks = board.banks.rows().iter().filter(|b| b.gone.is_none()).count();
    groups + works + firms + banks + board.projects_alive().count() + board.towns_alive().count()
}
