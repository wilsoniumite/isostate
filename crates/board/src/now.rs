//! Who is that now?
//!
//! A name stays in the lists of others long after whoever bore it has gone: a family has moved in with another, a market has ended, a road was cut in two. Who has
//! ended says so on the board, and here is the one place that says who goes on instead of him, followed to the end:
//!
//! | Who or what is no more | Who goes on |
//! |---|---|
//! | a family | the family it went over into |
//! | a works | its firm |
//! | a building site | whoever had it built |
//! | a bank | the bank that took it over |
//! | the farms of a town, and the town | the town in whose market the village sells that it has become; where that sells nowhere, the nearest |
//! | the council of a town that has ended | that of the same town, or where it has none that of the nearest that has one |
//! | a merchant house, a carrier, a firm, a company | nobody |
//! | a way | what took its place ([`Ways::now`]); cut in two it keeps its name, and the second half is new |
//! | a piece of land that was cut | its pieces ([`Land::pieces`]); whoever can have only one of them has the largest |
//! | a site, a street, a village | nobody |
//!
//! Whoever keeps a name for longer than a day asks here, and does not follow it by himself. Only the part to which somebody belongs may be ahead of the board: `people`,
//! `banks` and `towns` know this morning who went this morning. By the evening both have to say the same.

use crate::pages::{Board, WorksState};
use crate::Look;
use base::*;

impl Board {
    /// Since when somebody is no more, if he is not: a family that died out or moved in with another, a works that was given up, a house of merchants, a
    /// building site that is finished. What he had and owed is seen to from that day on (`world::over`).
    pub fn gone_since(&self, who: Party) -> Option<Day> {
        let ended = || self.over.binary_search_by_key(&who, |o| o.0).ok().map(|n| self.over[n].1);
        match who {
            Party::Group(id) => self.groups.get(id)?.gone,
            Party::Works(id) => self.works.get(id).filter(|w| w.state == WorksState::Gone).map(|w| w.since),
            Party::Firm(id) => self.firms.get(id)?.gone,
            Party::Bank(id) => self.banks.get(id)?.gone,
            Party::Farms(town) => self.towns.get(town)?.gone,
            Party::Council(town) => self.towns.get(town)?.gone.or_else(ended),
            // A company and a menders' yard are entered as what they themselves have built.
            Party::Project(id) => ended().or_else(|| self.projects.get(id).filter(|p| p.is_over() && p.for_whom != who).map(|p| p.ready)),
            Party::Merchant(_) => ended(),
            Party::Nobody | Party::State | Party::Hand => None,
        }
    }
    /// Who goes on in the place of somebody who is no more, if anybody does.
    fn next_of(&self, who: Party, has_purse: &dyn Fn(Party) -> bool) -> Option<Party> {
        self.gone_since(who)?;
        match who {
            Party::Group(id) => self.groups.get(id)?.heir.map(Party::Group),
            Party::Works(id) => self.works.get(id).map(|w| Party::Firm(w.firm)),
            Party::Bank(id) => self.banks.get(id)?.into.map(Party::Bank),
            Party::Project(id) => self.projects.get(id).map(|p| p.for_whom).filter(|to| *to != who && *to != Party::Nobody),
            Party::Farms(town) => self.next_town(town, |_| true).map(Party::Farms),
            // One that can pay for nobody any more while its town stands has left nobody.
            Party::Council(town) if self.towns.get(town)?.gone.is_some() => self.next_town(town, |t| self.has_council(t, has_purse)).map(Party::Council),
            _ => None,
        }
    }

    /// The last one in whose name somebody goes on, as far as anybody knows: himself while he is there; and also himself, or the last who followed him, where that one is no
    /// more and nobody came after him. Of a council the books have to say whether it has a purse.
    pub fn last_of(&self, who: Party, has_purse: &dyn Fn(Party) -> bool) -> Party {
        let mut last = who;
        while let Some(next) = self.next_of(last, has_purse) { last = next; }
        last
    }

    pub fn has_council(&self, town: TownId, has_purse: &dyn Fn(Party) -> bool) -> bool {
        self.towns.get(town).is_some_and(|t| t.gone.is_none()) && self.councils.get(town).is_some_and(|c| c.stands) && has_purse(Party::Council(town))
    }
    /// The town to which most goes that has belonged to one that ended: where its people, who live in a village again, go to market today, if that will do; else the nearest that does.
    pub fn next_town(&self, town: TownId, will_do: impl Fn(TownId) -> bool) -> Option<TownId> {
        let at = self.towns.get(town)?.middle;
        let will_do = |t: TownId| t != town && will_do(t);
        let market = self.villages.iter().find(|(_, v)| v.at == at).and_then(|(_, v)| v.town);
        market.filter(|t| self.towns.get(*t).is_some_and(|t| t.gone.is_none()) && will_do(*t)).or_else(|| self.nearest_town(at, will_do))
    }
    /// Of the towns that stand and will do the nearest as the crow flies.
    pub fn nearest_town(&self, at: Spot, will_do: impl Fn(TownId) -> bool) -> Option<TownId> {
        self.towns_alive().filter(|(t, _)| will_do(*t)).min_by(|a, b| a.1.middle.far(at).total_cmp(&b.1.middle.far(at)).then(a.0.cmp(&b.0))).map(|t| t.0)
    }
}

impl Look<'_> {
    /// Since when somebody or something is no more, if it is not. A piece of land that was cut is no more, and its pieces are.
    pub fn gone_since(&self, name: Name) -> Option<Day> {
        match name {
            Name::Party(who) => self.board.gone_since(who),
            Name::Town(id) => self.board.towns.get(id)?.gone,
            Name::Village(id) => self.board.villages.get(id)?.gone,
            Name::Tract(id) => self.land.tracts.get(*self.land.tracts.get(id)?.into.first()?).map(|t| t.since),
            Name::Site(id) => self.land.sites.get(id)?.gone,
            Name::Street(id) => self.land.streets.get(id)?.gone,
            Name::Link(id) => self.ways.links.get(id)?.closed,
        }
    }

    /// [`Board::last_of`], with the books at hand.
    pub fn last_of(&self, who: Party) -> Party { self.board.last_of(who, &|p| !self.books.purses_of(p).is_empty()) }
    /// Who somebody is today: himself, or whoever goes on in his place. None where nobody does.
    pub fn who_now(&self, who: Party) -> Option<Party> { Some(self.last_of(who)).filter(|last| self.board.gone_since(*last).is_none()) }
    /// The same of a town.
    pub fn town_now(&self, town: TownId) -> Option<TownId> {
        if self.board.towns.get(town).is_none_or(|t| t.gone.is_none()) { return Some(town); }
        self.board.next_town(town, |_| true)
    }
    /// And of whatever has a name.
    pub fn now(&self, name: Name) -> Option<Name> {
        match name {
            Name::Party(who) => self.who_now(who).map(Name::Party),
            Name::Town(id) => self.town_now(id).map(Name::Town),
            Name::Tract(id) => self.land.largest_piece(id).map(Name::Tract),
            Name::Link(id) => self.ways.now(id).map(Name::Link),
            Name::Village(_) | Name::Site(_) | Name::Street(_) => Some(name).filter(|n| self.gone_since(*n).is_none()),
        }
    }
}
