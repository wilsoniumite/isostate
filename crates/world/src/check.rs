//! Does everything add up? Asked on the last day of every month, and never switched off.
//!
//! Every purse and every good is the books' to check, every tract and site the land's, and
//! every part looks through its own memory. What nobody else looks at is checked here: the
//! ways, and the page of the board that the world writes. A region in which something does
//! not add up stops there and says what, because every day after it would be about another
//! world.

use crate::{Stopped, World};
use base::*;
use board::WareLine;
use rayon::prelude::*;

/// No more than so many faults of one kind are told. After that they say nothing new.
const TOLD: usize = 20;

impl World {
    pub(crate) fn month(&self) -> Result<(), Stopped> {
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
        let others = land.into_iter().chain(ways).chain(wares).chain(parts).collect();
        Err(Stopped { day: self.day, faults, others })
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
            [l.sold, l.unmet, l.short, l.offered, l.stored, l.made, l.used, l.came, l.went].iter().any(|a| a.0 < 0)
                || [l.price, l.slow, l.year_ago, l.next, l.turned_away].iter().flatten().any(|p| p.0 < 0)
        };
        let wide = b.wares.columns().max(1);
        for (n, line) in b.wares.cells().iter().enumerate().filter(|(_, l)| below(l)).take(TOLD) {
            out.push(format!("world: ware {} in town {} has a figure below nought: {line:?}", n % wide, n / wide));
        }
        out
    }
}
