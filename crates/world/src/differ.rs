//! Where two worlds that ought to be the same are not. For finding faults.
//!
//! Two runs of one beginning have to agree to the last number, whether one of them was put
//! away and taken up again on the way or went on more threads. [`World::fingerprint`] says
//! that they do not; this says which part it is and which figure of it.

use crate::World;
use base::leaves::{Difference, Differences, differences};
use rayon::prelude::*;

/// What one part of the world has that differs. `part` is what the parts call themselves, or
/// the ledger, or the page.
#[derive(Clone, Debug)]
pub struct Apart {
    pub part: &'static str,
    pub leaves: usize,
    pub first: Vec<Difference>,
}

type Laid<'w> = Box<dyn Fn() -> Differences + Send + Sync + 'w>;

/// Every part that differs, in the order in which a day goes through them, each with the
/// first so many places. Empty where the two are the same.
///
/// What lies in the ground and never changes is not looked at: whoever begins a region
/// anew on other threads compares [`crate::Ground::keep`].
pub(crate) fn differ(a: &World, b: &World, most: usize) -> Vec<Apart> {
    macro_rules! side_by_side {
        ($($name:literal: $($field:ident).+),* $(,)?) => {
            vec![$(($name, Box::new(move || differences(&a.$($field).+, &b.$($field).+, most)) as Laid)),*]
        };
    }
    let all: Vec<(&'static str, Laid)> = side_by_side![
        "seed": seed,
        "day": day,
        "givens": givens,
        "changed facts": changed,
        "land.tracts": land.tracts,
        "land.sites": land.sites,
        "land.streets": land.streets,
        "land.reaches": land.reaches,
        "land.lakes": land.lakes,
        "land.beds": land.beds,
        "land.heaps": land.heaps,
        "land.shaped": land.shaped,
        "ways": ways,
        "books": books,
        "figures": figures,
        "coin": coin,
        "heaps": heaps,
        "ledger": ledger,
        "people": parts.people,
        "works": parts.works,
        "fields": parts.fields,
        "trade": parts.trade,
        "building": parts.building,
        "towns": parts.towns,
        "banks": parts.banks,
        "state": parts.state,
        "knowing": parts.knowing,
        "board": board,
        "calls": calls,
        "happenings before the first day": before,
    ];
    let mut out: Vec<Apart> = all
        .into_par_iter()
        .with_max_len(1)
        .map(|(part, laid)| {
            let d = laid();
            Apart { part, leaves: d.leaves, first: d.first }
        })
        .filter(|apart| apart.leaves > 0)
        .collect();
    let trays = differences(&crate::kept::laying(a), &crate::kept::laying(b), most);
    if trays.leaves > 0 {
        out.push(Apart { part: "trays for tomorrow", leaves: trays.leaves, first: trays.first });
    }
    out
}
