//! What can be tried without a country: a few goods, a purse, and a plan that somebody has made.

use crate::begin;
use crate::project::Project;
use base::*;
use board::{Board, Look, Plan, ProjectWhat};
use books::Books;
use facts::{Catalogue, Ware};
use land::Land;
use ways::Ways;

#[derive(Default)]
pub struct Small { pub facts: Catalogue, pub givens: Givens, pub board: Board, pub books: Books, pub land: Land, pub ways: Ways }

impl Small {
    pub fn look(&self, day: i32) -> Look<'_> { Look { day: Day(day), facts: &self.facts, givens: &self.givens, board: &self.board, books: &self.books, land: &self.land, ways: &self.ways, chance: Chance::new(1) } }

    /// Loans and one good, each with its weekday in the first town.
    pub fn with_days(loans: u8, good: u8) -> (Small, GoodId) {
        let mut small = Small::default();
        for kind in Ware::LOANS { small.facts.wares.add(Ware::Loan(kind)); }
        for kind in Ware::GROUNDS { small.facts.wares.add(Ware::Ground(kind)); }
        let id = GoodId(0);
        let ware = small.facts.wares.add(Ware::Good(id));
        small.facts.find.good_ware.add(ware);
        let mut today = board::Today::default();
        today.weekdays = vec![small.facts.wares.rows().iter().map(|w| match w { Ware::Loan(_) => loans, Ware::Good(_) => good, _ => 0 }).collect()];
        small.board.today = std::sync::Arc::new(today);
        (small, id)
    }

    /// Something that a council has asked for, with a purse and a yard.
    pub fn plan(&mut self, day: i32, key: u64) -> Project {
        let (me, town) = (Party::Project(ProjectId(1)), TownId(0));
        let (purse, yard) = (self.books.open_purse(me, town), self.books.open_store(me, town));
        let plan = Plan { for_whom: Party::Council(town), purse: PurseId(7), town, what: ProjectWhat::Public { build: BuildId(0), size: 1.0 }, plot: None, cost: Coin::NONE, a_year: ByYear::NONE, own: Coin::NONE, why: Said::new("building.why.by_hand") };
        let mut p = begin::by_hand(&self.look(day), ProjectId(1), Key(key), plan, Vec::new());
        (p.purse, p.yard, p.fresh) = (Some(purse), Some(yard), false);
        p
    }
}
