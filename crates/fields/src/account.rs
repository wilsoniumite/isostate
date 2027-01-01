//! What comes and goes on the land before it is in anybody's store, for whoever draws up the account of a
//! country's food (`iso-run food`). The books know a sack from the day it is carted home; what lies in ricks,
//! lofts and yards until then, what is sown out of them and what beasts eat of them, they do not.
//!
//! Counted in measures of each good since the world was last read or begun. It is not kept with a game, and
//! nothing that anybody decides hangs on it.

use crate::grow::Side;
use crate::lay::Lay;
use crate::tools::JOBS;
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
    /// What went bad in the farms' barns and in the families' larders and was still good for a pig: the books have it as spoiled.
    Bucket,
    /// Out of the ricks of both, when a river stood in them.
    Drowned,
}

const MANY: usize = 16;
const NAMES: [&str; MANY] = ["reaped", "reaped.own", "herds", "herds.own", "sown.stacks", "sown.store", "lent", "bin", "fed", "teams", "slops", "churned", "made_up", "churned.own", "bucket", "drowned"];

#[derive(Clone, Debug, Default)]
pub struct Account {
    rows: [Vec<f64>; MANY],
    /// By crop: what has turned ripe ([`crate::grow::Side::turned`]).
    pub(crate) turned: Vec<[f64; 6]>,
    /// By job, for the farm that hires and for the families: hours that it asks for by hand, those of them that teams and machines have done,
    /// hours that hands have given, whoever minds a team among them, and those asked for that nobody gave.
    pub(crate) work: [[[f64; 4]; 2]; JOBS],
    /// Of the two: hours that they had to give, and those of them that went into new ground.
    pub(crate) gave: [[f64; 2]; 2],
    /// By month, of the two: hours that hands have given, and those that were asked of them in vain in what has its season, the fallow among it.
    pub(crate) months: [[[f64; 2]; 2]; 12],
    /// By crop, of the two: hectares sown, and tonnes reaped.
    pub(crate) sown: Vec<[f64; 2]>,
    pub(crate) cut: Vec<[f64; 2]>,
}

impl Account {
    pub(crate) fn add(&mut self, way: Way, good: usize, n: f32) {
        let row = &mut self.rows[way as usize];
        if row.len() <= good { row.resize(good + 1, 0.0); }
        row[good] += f64::from(n);
    }
    /// What a day has sown and reaped, for one of the two.
    pub(crate) fn day(&mut self, lay: &Lay, side: usize, d: &Side) {
        for list in [&mut self.sown, &mut self.cut] { if list.len() < lay.crops.len() { list.resize(lay.crops.len(), [0.0; 2]); } }
        for (c, crop) in lay.crops.iter().enumerate() {
            if crop.seed.1 > 0.0 { self.sown[c][side] += f64::from(d.seed[c] / crop.seed.1); }
            self.cut[c][side] += f64::from(d.reaped[c]);
        }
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
