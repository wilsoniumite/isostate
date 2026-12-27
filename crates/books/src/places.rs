//! Purses and stores that nobody uses, and places in the lists that can be had again.
//!
//! Whoever goes to a fair, hires himself out for a harvest or opens a desk in another town gets a purse and a store there, and seldom comes back for good. In a
//! game of a hundred years each household had 21 purses and nine in ten of them were empty. So what has lain empty for a year away from home, with no promise that
//! names it, is closed; whoever comes there again gets a new one, as he did the first time.
//!
//! And as a promise that has ended gives its place to a new one after a while ([`crate::RESTS`]), so does a purse that is closed: a country of a hundred years had opened two and a
//! half million of them, and each was looked at every morning. Here the rest is long. A list for shares lies open for some weeks, a mender's order for some months, and each
//! has the number of a purse written on it; none for [`RESTS_LONG`]. Whoever remembers somebody for years writes down who it is, and looks up his purse on the day.
//!
//! The purse that somebody has had longest is his first and stands at the head of his list, in the order of the numbers. So nobody is given a place before that of his first.

use crate::index::take_out;
use crate::{Books, Pledge, Terms};
use base::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound::{Excluded, Unbounded};

/// Days for which the number of a purse or a store that is closed belongs to nobody else.
pub const RESTS_LONG: i32 = 730;
/// Days after which an empty one away from home is closed.
const UNUSED: i32 = 365;

/// Of one of the two lists.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "Id: Serialize + Ord", deserialize = "Id: Deserialize<'de> + Ord"))]
pub(crate) struct Places<Id> {
    /// Those away from home in which nothing lies, and since when.
    idle: BTreeMap<Id, Day>,
    /// Those that are closed, by the day; and those that have been for long enough.
    rests: BTreeSet<(Day, Id)>,
    free: BTreeSet<Id>,
}

impl<Id> Default for Places<Id> {
    fn default() -> Self { Places { idle: BTreeMap::new(), rests: BTreeSet::new(), free: BTreeSet::new() } }
}

impl<Id: Copy + Ord> Places<Id> {
    pub fn closed(&mut self, id: Id, day: Day) {
        self.idle.remove(&id);
        self.rests.insert((day, id));
    }
    /// A place for somebody whose first is this one, if he has any.
    pub fn take(&mut self, first: Option<Id>, today: Day) -> Option<Id> {
        while let Some((day, id)) = self.rests.first().copied().filter(|r| today - r.0 >= RESTS_LONG) {
            self.rests.remove(&(day, id));
            self.free.insert(id);
        }
        let id = match first {
            Some(first) => self.free.range((Excluded(first), Unbounded)).next().copied()?,
            None => self.free.first().copied()?,
        };
        self.free.remove(&id);
        Some(id)
    }
    /// Is this one empty again today, and has it been for a year?
    fn unused(&mut self, id: Id, empty: bool, today: Day) -> bool {
        if !empty {
            self.idle.remove(&id);
            return false;
        }
        today - *self.idle.entry(id).or_insert(today) >= UNUSED
    }
}

/// Whoever is asked by his name each time he wants a purse in another town, and gets a new one if he has none there. All others know their one purse by its number.
fn looks_up(who: Party) -> bool { matches!(who, Party::Group(_) | Party::Merchant(_) | Party::Firm(_) | Party::Bank(_)) }

/// Once a month: closes what nobody has used for a year.
pub(crate) fn tidy(b: &mut Books, day: Day) {
    let (mut named, mut pledged) = (vec![false; b.purses.len()], vec![false; b.stores.len()]);
    let mark = |list: &mut Vec<bool>, at: usize| if let Some(x) = list.get_mut(at) { *x = true; };
    for d in b.deals.rows().iter().filter(|d| d.ended.is_none()) {
        for p in [d.from_purse, d.to_purse] { mark(&mut named, p.index()); }
        if let Terms::Loan { against: Pledge::Goods(s), .. } = d.terms { mark(&mut pledged, s.index()); }
    }
    for till in b.paper.rows().iter().filter_map(|p| p.till) { mark(&mut named, till.index()); }

    let empty = |b: &Books, s: StoreId| b.stores[s].goods.is_empty() && !pledged[s.index()];
    let mut over: (Vec<PurseId>, Vec<StoreId>) = Default::default();
    for (id, p) in b.purses.iter().filter(|(_, p)| !p.closed && looks_up(p.owner)) {
        let Some(of) = b.index.of(p.owner) else { continue };
        if of.purses.first() == Some(&id) { continue; }
        // A purse and the store beside it are one desk, and go together.
        let store = of.stores.iter().copied().find(|s| b.stores[*s].town == p.home);
        let unused = p.coin.is_none() && !named[id.index()] && store.is_none_or(|s| of.stores.first() != Some(&s) && empty(b, s));
        if b.places.0.unused(id, unused, day) {
            over.0.push(id);
            over.1.extend(store);
        }
    }
    for (id, s) in b.stores.iter().filter(|(_, s)| !s.closed && looks_up(s.owner)) {
        let Some(of) = b.index.of(s.owner) else { continue };
        if of.stores.first() == Some(&id) || of.purses.iter().any(|p| b.purses[*p].home == s.town) { continue; }
        if b.places.1.unused(id, empty(b, id), day) { over.1.push(id); }
    }
    for id in over.0 {
        b.purses[id].closed = true;
        take_out(&mut b.index.of_mut(b.purses[id].owner).purses, id);
        b.places.0.closed(id, day);
    }
    for id in over.1 {
        b.stores[id].closed = true;
        take_out(&mut b.index.of_mut(b.stores[id].owner).stores, id);
        b.places.1.closed(id, day);
    }
}
