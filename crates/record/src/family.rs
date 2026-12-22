//! Which tract was cut from which. A tract that was not there yet in 1800 answers with the
//! figure of the piece it was cut from, and one that has been cut since with its children's.

use base::*;
use land::Land;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Family {
    /// Every tract that came of another, by its own number. Numbers are given in the order
    /// of time, so the days ascend as well, and the children of one cut stand together.
    born: Arc<Vec<Born>>,
    /// Every tract that was cut: where its children stand in the list, and how many.
    cut: Arc<BTreeMap<TractId, (u32, u32)>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Born { child: TractId, parent: TractId, since: Day }

const EVER: Day = Day(i32::MAX);

impl Family {
    pub fn take(&mut self, land: &Land) {
        // Whatever stands after the last child that is known already.
        let from = self.born.last().map_or(0, |b| b.child.index() + 1);
        let new: Vec<Born> = land
            .tracts
            .rows()
            .iter()
            .enumerate()
            .skip(from)
            .filter_map(|(i, t)| t.from.map(|parent| Born { child: TractId::new(i), parent, since: t.since }))
            .collect();
        if new.is_empty() { return; }
        let first = self.born.len();
        let cut = Arc::make_mut(&mut self.cut);
        for (i, b) in new.iter().enumerate() { cut.entry(b.parent).or_insert(((first + i) as u32, 0)).1 += 1; }
        Arc::make_mut(&mut self.born).extend(new);
    }
    pub fn until(&self, day: Day) -> Family {
        let n = self.born.partition_point(|b| b.since <= day);
        if n == self.born.len() { return self.clone(); }
        let cut = self.cut.iter().filter(|c| (c.1.0 as usize) < n).map(|(t, c)| (*t, *c)).collect();
        Family { born: Arc::new(self.born[..n].to_vec()), cut: Arc::new(cut) }
    }
    fn birth(&self, tract: TractId) -> Option<Born> { self.born.binary_search_by_key(&tract, |b| b.child).ok().map(|i| self.born[i]) }
    /// The piece of land it was part of on a day.
    pub fn as_of(&self, tract: TractId, day: Day) -> TractId {
        let mut id = tract;
        while let Some(b) = self.birth(id).filter(|b| b.since > day) { id = b.parent; }
        id
    }
    /// The pieces a tract consisted of on a day: itself, until it was cut.
    pub fn pieces(&self, tract: TractId, day: Day) -> Vec<TractId> {
        let (mut open, mut out) = (vec![tract], Vec::new());
        while let Some(t) = open.pop() {
            let children = self.cut.get(&t).map_or(&[][..], |c| &self.born[c.0 as usize..(c.0 + c.1) as usize]);
            let when = children.first().map_or(EVER, |b| b.since);
            if when > day { out.push(t); } else { open.extend(children.iter().map(|b| b.child)); }
        }
        out.sort_unstable();
        out
    }
}
