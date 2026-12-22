//! Tables that hold still. A ranking keeps the order it was opened with, marks the rows that
//! have since risen or fallen, and is sorted anew when somebody asks (design page 18).

use base::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use ui::ElId;

/// By which column, and the largest first?
pub(crate) type By = (usize, bool);

#[derive(Default)]
pub(crate) struct Orders { all: RefCell<BTreeMap<ElId, Order>> }

struct Order { by: By, of: u64, rows: Vec<Key> }

/// The name of a table as `ui` knows it. `ui` holds the order of a table as well, so one that
/// is sorted otherwise, or is about another town, goes by another name.
pub(crate) fn name(table: ElId, of: u64, by: By) -> ElId { Key(table).and(of).and(by.0 as u64 * 2 + u64::from(by.1)).0 }

/// A row on its way into a table: its key, what it is sorted by, and all the rest.
pub(crate) struct Rank<R> { pub key: Key, pub by: f64, pub row: R }

impl Orders {
    /// Puts rows in the order they are to stand in. `of` says what the table is about: with
    /// another town in it, it is another table. Gives back each row and whether it has
    /// risen or fallen since.
    pub fn arrange<R>(&self, id: ElId, of: u64, by: By, mut rows: Vec<Rank<R>>) -> Vec<(R, i8)> {
        // Names sort the small first, numbers the large. What has no number stands last.
        rows.sort_by(|a, b| {
            let none = |x: f64| !x.is_finite();
            none(a.by).cmp(&none(b.by)).then_with(|| if by.1 { b.by.total_cmp(&a.by) } else { a.by.total_cmp(&b.by) }).then(a.key.cmp(&b.key))
        });
        let mut all = self.all.borrow_mut();
        let order = all.entry(id).or_insert_with(|| Order { by, of, rows: Vec::new() });
        if order.by != by || order.of != of {
            *order = Order { by, of, rows: Vec::new() };
        }
        let now: BTreeMap<Key, usize> = rows.iter().enumerate().map(|(n, r)| (r.key, n)).collect();
        order.rows.retain(|k| now.contains_key(k));
        let held: BTreeMap<Key, usize> = order.rows.iter().enumerate().map(|(n, k)| (*k, n)).collect();
        // Whoever is new stands at the foot, until the table is sorted again.
        for r in &rows {
            if !held.contains_key(&r.key) { order.rows.push(r.key); }
        }
        let place: BTreeMap<Key, usize> = order.rows.iter().enumerate().map(|(n, k)| (*k, n)).collect();
        // A step or two up or down is no news in a long table.
        let few = (rows.len() / 40).max(1);
        let mut out: Vec<(usize, R, i8)> = rows
            .into_iter()
            .enumerate()
            .map(|(rank, r)| {
                let stands = place[&r.key];
                let moved = if rank + few < stands { 1 } else if stands + few < rank { -1 } else { 0 };
                (stands, r.row, moved)
            })
            .collect();
        out.sort_by_key(|r| r.0);
        out.into_iter().map(|(_, r, moved)| (r, moved)).collect()
    }
    /// The next time it is drawn it is sorted afresh.
    pub fn forget(&self, id: ElId) { self.all.borrow_mut().remove(&id); }
    pub fn forget_all(&self) { self.all.borrow_mut().clear(); }
}
