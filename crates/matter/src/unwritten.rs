//! The facts as if nothing in them were still unwritten.
//!
//! An entry that names a thing nobody has written loses the piece that needs it, or goes
//! (`TREATIES.md`, 22). So a fault in the facts, a furnace that needs its own iron, can hide
//! behind a gap, or be taken for one. For whoever looks for such faults, every good that is
//! named and has no entry is supposed here to lie about for the taking. Nothing is said of
//! what it is or how it is made: only the page of findings ever sees it, and no game.

use crate::Physics;
use facts::load::is_free;
use facts::raw::{self, Bill};
use std::collections::BTreeSet;

/// The family of what is only supposed.
const SUPPOSED: &str = "supposed";

/// The same physics with every unwritten good at hand, and what those are.
pub(crate) fn supposed(physics: &Physics) -> (Physics, Vec<String>) {
    let mut physics = physics.clone();
    let there: BTreeSet<&str> = physics.facts.good.iter().map(|g| g.key.as_str()).collect();
    let missing: Vec<String> = named(&physics.facts).into_iter().filter(|key| !is_free(key) && !there.contains(key.as_str())).collect();
    for key in &missing {
        physics.facts.good.push(raw::Good { key: key.clone(), family: SUPPOSED.to_string(), weight_kg: 1000.0, bulk_m3: 1.0, ..Default::default() });
        physics.facts.recipe.push(raw::Recipe {
            key: format!("{key}.{SUPPOSED}"),
            makes: Bill::from([(key.clone(), 1.0)]),
            // So that what comes out weighs no more than what goes in.
            takes: Bill::from([("air".to_string(), 1.0)]),
            hours: raw::Work { hauling: 1.0, ..Default::default() },
            at_home: true,
            ..Default::default()
        });
    }
    (physics, missing)
}

/// Every key that stands where a good belongs.
fn named(file: &raw::File) -> BTreeSet<String> {
    let mut all: BTreeSet<String> = BTreeSet::new();
    let mut bill = |bill: &Bill| all.extend(bill.keys().cloned());
    for r in &file.recipe {
        [&r.makes, &r.takes, &r.wears].into_iter().chain(r.instead.values().map(|i| &i.takes)).for_each(&mut bill);
    }
    for part in file.build.iter().flat_map(|b| &b.parts) {
        [&part.goods].into_iter().chain(part.instead.values().map(|i| &i.takes)).for_each(&mut bill);
    }
    file.material.iter().for_each(|m| bill(&m.with));
    file.good.iter().for_each(|g| bill(&g.uses));
    file.helper.iter().for_each(|h| bill(&h.burns));
    all.extend(file.recipe.iter().flat_map(|r| r.fuels.iter().cloned()));
    all.extend(file.good.iter().flat_map(|g| g.needs_at_home.iter().cloned()));
    all.extend(file.idea.iter().flat_map(|i| i.in_use.iter().flatten().cloned()));
    all
}
