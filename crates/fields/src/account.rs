//! What comes and goes on the land before it is in anybody's store, for whoever draws up the account of a
//! country's food (`iso-run food`). The books know a sack from the day it is carted home; what lies in ricks,
//! lofts and yards until then, what is sown out of them and what beasts eat of them, they do not.
//!
//! Counted in measures of each good since the world was last read or begun. It is not kept with a game, and
//! nothing that anybody decides hangs on it.

use crate::lay::Lay;
use crate::town::Load;

/// Which way something went. The names are what [`crate::Fields`] tells them by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    /// Cut on the great farm's fields and on the families', into their ricks.
    Reaped,
    ReapedOwn,
    /// Milk, eggs, wool, meat and beasts that came of the herds, and game.
    Herds,
    HerdsOwn,
    /// Sown: out of the ricks and lofts, which are in no book, and out of the great farm's store.
    SownStacks,
    SownStore,
    /// Out of the great farm's store into the families' lofts.
    Lent,
    /// Into the families' bins, for their beasts.
    Bin,
    /// Out of the great farm's store: for its beasts, for its teams, made up in the dairy, and what the dairy made
    /// before it went to the gate.
    Fed,
    Teams,
    Slops,
    Churned,
    MadeUp,
    /// The same on the families' side: what they churned, less what came of it.
    ChurnedOwn,
}

const MANY: usize = 14;
const NAMES: [&str; MANY] = ["reaped", "reaped.own", "herds", "herds.own", "sown.stacks", "sown.store", "lent", "bin", "fed", "teams", "slops", "churned", "made_up", "churned.own"];

#[derive(Clone, Debug, Default)]
pub struct Account {
    rows: [Vec<f64>; MANY],
    /// By crop: what has turned ripe ([`crate::grow::Side::turned`]).
    pub(crate) turned: Vec<[f64; 6]>,
}

impl Account {
    pub(crate) fn add(&mut self, way: Way, good: usize, n: f32) {
        let row = &mut self.rows[way as usize];
        if row.len() <= good { row.resize(good + 1, 0.0); }
        row[good] += f64::from(n);
    }
    /// What a load has more of than it had before.
    pub(crate) fn took(&mut self, lay: &Lay, way: Way, before: &Load, after: &Load) {
        for (g, n) in &after.0 { if let Some(k) = lay.good(*g) { self.add(way, k as usize, n - before.of(*g)); } }
    }
    /// Each way with the good it went by.
    pub(crate) fn told(&self) -> impl Iterator<Item = (&'static str, usize, f64)> + '_ {
        NAMES.iter().zip(&self.rows).flat_map(|(name, row)| row.iter().enumerate().filter(|x| *x.1 != 0.0).map(move |(k, n)| (*name, k, *n)))
    }
}
