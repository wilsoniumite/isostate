//! Finding things: what belongs to whom, and what falls due on which day.
//!
//! Everything here follows from the tables and can be made again from them. For two
//! histories to be the same it must come out the same whether it grew day by day or was
//! made again after a game was read, so every list is in the order of the ids, and what is
//! left over from earlier (a day entered for a promise that has since changed) is harmless:
//! whoever opens the calendar asks the promise itself whether it is due.

use crate::{Deal, Leased, Purse, Store, Terms};
use base::*;
use std::collections::{BTreeMap, BTreeSet};

/// Kinds of [`Party`].
const KINDS: usize = 11;

/// Which kind somebody is, and where in the list of that kind.
pub(crate) fn place(who: Party) -> (usize, usize) {
    match who {
        Party::Nobody => (0, 0),
        Party::Group(id) => (1, id.index()),
        Party::Farms(town) => (2, town.index()),
        Party::Works(id) => (3, id.index()),
        Party::Firm(id) => (4, id.index()),
        Party::Merchant(id) => (5, id.index()),
        Party::Bank(id) => (6, id.index()),
        Party::Council(town) => (7, town.index()),
        Party::State => (8, 0),
        Party::Project(id) => (9, id.index()),
        Party::Hand => (10, 0),
    }
}

/// What one party has in the books. Open purses and stores, and promises that stand.
#[derive(Clone, Debug, Default)]
pub(crate) struct Of {
    pub purses: Vec<PurseId>,
    pub stores: Vec<StoreId>,
    pub owes: Vec<DealId>,
    pub owed: Vec<DealId>,
    /// Of those owed to them, the savings books. A landlord has a thousand leases, and is asked before
    /// each payment what the bank keeps for him.
    pub saves: Vec<DealId>,
    /// Of what they owe and of what is owed to them, goods had on trust. Before each market everybody is asked for these alone, and a mill
    /// owes wages to a hundred hands beside.
    pub on_trust: [Vec<DealId>; 2],
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Index {
    by: [Vec<Of>; KINDS],
    /// When to look at which promise next.
    pub due: BTreeMap<Day, Vec<DealId>>,
    /// Places of promises that have ended, by the day they did.
    pub resting: BTreeSet<(Day, DealId)>,
    /// Every savings book that stands.
    pub savings: Vec<DealId>,
    /// The leases of rooms in each street.
    pub rooms: BTreeMap<StreetId, Vec<DealId>>,
}

impl Index {
    pub fn build(purses: &Table<PurseId, Purse>, stores: &Table<StoreId, Store>, deals: &Table<DealId, Deal>, morning: Day) -> Index {
        let mut index = Index::default();
        for (id, p) in purses.iter().filter(|(_, p)| !p.closed) {
            index.of_mut(p.owner).purses.push(id);
        }
        for (id, s) in stores.iter().filter(|(_, s)| !s.closed) {
            index.of_mut(s.owner).stores.push(id);
        }
        for (id, d) in deals.iter() {
            match d.ended {
                Some(day) => { index.resting.insert((day, id)); }
                None => {
                    index.link(id, d);
                    index.enter(id, d.when(morning));
                }
            }
        }
        index
    }

    pub fn of(&self, who: Party) -> Option<&Of> {
        let (kind, at) = place(who);
        self.by[kind].get(at)
    }
    pub fn of_mut(&mut self, who: Party) -> &mut Of {
        let (kind, at) = place(who);
        let list = &mut self.by[kind];
        if list.len() <= at {
            list.resize_with(at + 1, Of::default);
        }
        &mut list[at]
    }

    /// A promise stands from now on between the two it names.
    pub fn link(&mut self, id: DealId, deal: &Deal) {
        put_in(&mut self.of_mut(deal.from).owes, id);
        put_in(&mut self.of_mut(deal.to).owed, id);
        if matches!(deal.terms, Terms::Savings { .. }) {
            put_in(&mut self.savings, id);
            put_in(&mut self.of_mut(deal.to).saves, id);
        }
        if matches!(deal.terms, Terms::Trust { .. }) {
            put_in(&mut self.of_mut(deal.from).on_trust[0], id);
            put_in(&mut self.of_mut(deal.to).on_trust[1], id);
        }
        if let Terms::Lease { what: Leased::Rooms { street, .. }, .. } = deal.terms { put_in(self.rooms.entry(street).or_default(), id); }
    }
    pub fn unlink(&mut self, id: DealId, deal: &Deal) {
        take_out(&mut self.of_mut(deal.from).owes, id);
        take_out(&mut self.of_mut(deal.to).owed, id);
        if matches!(deal.terms, Terms::Savings { .. }) {
            take_out(&mut self.savings, id);
            take_out(&mut self.of_mut(deal.to).saves, id);
        }
        if matches!(deal.terms, Terms::Trust { .. }) {
            take_out(&mut self.of_mut(deal.from).on_trust[0], id);
            take_out(&mut self.of_mut(deal.to).on_trust[1], id);
        }
        if let Terms::Lease { what: Leased::Rooms { street, .. }, .. } = deal.terms && let Some(list) = self.rooms.get_mut(&street) { take_out(list, id); }
    }

    pub fn enter(&mut self, id: DealId, on: Option<Day>) {
        if let Some(day) = on {
            self.due.entry(day).or_default().push(id);
        }
    }

    /// A place that has rested long enough, the one that ended first.
    pub fn free_place(&mut self, today: Day) -> Option<DealId> {
        let (ended, id) = *self.resting.first()?;
        if today - ended >= crate::RESTS {
            self.resting.pop_first();
            return Some(id);
        }
        None
    }
}

pub(crate) fn put_in<T: Ord + Copy>(list: &mut Vec<T>, id: T) {
    if let Err(at) = list.binary_search(&id) {
        list.insert(at, id);
    }
}

pub(crate) fn take_out<T: Ord + Copy>(list: &mut Vec<T>, id: T) {
    if let Ok(at) = list.binary_search(&id) {
        list.remove(at);
    }
}
