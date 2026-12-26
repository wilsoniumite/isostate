//! Many runs at once.
//!
//! Two thirds of all that is entered on a day are runs: a meal, a harvest, a batch of nails. A run
//! touches one store, and beside it only sums. So whatever happens in a store in which there is
//! nothing but runs today is no business of any other store, and all of them can be written at the
//! same time, each store's runs in the order of the day. What comes out is the same to the grain.

use crate::act::run_in;
use crate::{Books, Store};
use base::*;
use rayon::prelude::*;
use std::borrow::Cow;

/// Runs that one thread writes before it looks for more, if no store has more of them.
const TOGETHER: usize = 256;

/// What a run takes and gives.
pub struct Batch<'a> { pub takes: &'a [(GoodId, Amount)], pub gives: Cow<'a, [(GoodId, Amount)]> }

impl Books {
    /// Carries out these runs. Each is named by its store and by a number of the caller's, and they
    /// have to be in the order of the stores, those of one store in the order in which they come.
    /// Every store has to be there and open, and nothing else may happen in it on the same day.
    ///
    /// `what` says what a run takes and gives. `saw` hears which share of it could be done, or None
    /// where it was refused, and may take notes; each thread has a sheet of its own for them.
    pub fn run_together<'a, N: Default + Send>(
        &mut self,
        runs: &[(StoreId, u32)],
        what: impl Fn(u32, StoreId, &Store, &mut N) -> Batch<'a> + Sync,
        saw: impl Fn(u32, &Store, &Batch, f64, &mut N) + Sync,
    ) -> (Vec<Option<f64>>, Vec<N>) {
        // Each piece of the list with the row of stores it is about.
        let mut pieces: Vec<(usize, &mut [Store], &[(StoreId, u32)])> = Vec::new();
        let (mut rows, mut before, mut rest) = (self.stores.rows_mut(), 0, runs);
        while let Some((from, _)) = rest.first().copied() {
            let mut many = TOGETHER.min(rest.len());
            let last = rest[many - 1].0;
            while many < rest.len() && rest[many].0 == last { many += 1; }
            let (these, after) = rest.split_at(many);
            let theirs = std::mem::take(&mut rows).split_at_mut(from.index() - before).1;
            let (mine, others) = theirs.split_at_mut(last.index() + 1 - from.index());
            pieces.push((from.index(), mine, these));
            (rows, before, rest) = (others, last.index() + 1, after);
        }

        let known = self.tally.goods.len();
        let one = |(from, stores, runs): (usize, &mut [Store], &[(StoreId, u32)])| {
            let (mut sums, mut notes) = (vec![[0i64; 2]; known], N::default());
            let shares: Vec<Option<f64>> = runs
                .iter()
                .map(|(id, which)| {
                    let store = &mut stores[id.index() - from];
                    let batch = what(*which, *id, store, &mut notes);
                    if batch.takes.iter().chain(&*batch.gives).any(|g| g.0.index() >= known) { return None; }
                    let share = run_in(&mut store.goods, batch.takes, &batch.gives, |good, went, came| {
                        sums[good.index()][0] += went.0;
                        sums[good.index()][1] += came.0;
                    });
                    saw(*which, store, &batch, share, &mut notes);
                    Some(share)
                })
                .collect();
            (shares, sums, notes)
        };
        let done: Vec<(Vec<Option<f64>>, Vec<[i64; 2]>, N)> = pieces.into_par_iter().with_max_len(1).map(one).collect();

        let (mut shares, mut notes) = (Vec::with_capacity(runs.len()), Vec::with_capacity(done.len()));
        for (s, sums, n) in done {
            shares.extend(s);
            notes.push(n);
            for (through, [went, came]) in self.tally.goods.rows_mut().iter_mut().zip(sums) {
                through.went.0 += went;
                through.came.0 += came;
            }
        }
        (shares, notes)
    }
}
