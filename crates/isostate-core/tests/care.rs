//! Care (docs/rules/care.md): a need for work of presence in
//! the towns, served by one good made by one method, which no machine of the
//! tasks' rule takes, which is never kept, and which the island finds about
//! 1911.
//!
//! The island runs are played on island 7 to 1935 under the game's rules with
//! six families, with the switches their cases lean on set by name
//! (`care.enabled`, `engel.enabled`, `engel.lean`, `accounts.enabled`, and
//! `tasks.tending` off) and every other rule as the game has it, the people kept
//! by age among them. What they
//! check holds on any island's history (one run against another, books that add
//! up, a stock that is never more than a month's making), but for one thing:
//! that island 7 finds care and buys it by 1935, which the tests say if a later
//! rule stops it.
#![allow(non_snake_case)]

use isostate_core::accounts::{GOODS_FIELDS, KG, KM, METHOD_FIELDS};
use isostate_core::care::{self, CareParams};
use isostate_core::content::Begins;
use isostate_core::tasks;
use isostate_core::*;

const TO: i64 = 1935;

/// The island maker's island 7, whose land is frozen: when care is found, how
/// many hands it takes and what share of its price they are paid are one
/// island's history (docs/rules/README.md, "Where a test is played").
fn params(care_on: bool) -> Params {
    let mut P = test_params();
    isostate_core::params::test_island_land(&mut P);
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(TO);
    P.engel.enabled = true;
    P.engel.lean = true;
    P.accounts.enabled = true;
    P.tasks.tending = false;
    P.care = CareParams { enabled: care_on, ..CareParams::game() };
    P
}

/// The game's content as a run under `P` plays it (with the tree laid).
fn content(P: &Params) -> Content {
    isostate_core::tree::content(P, test_content()).expect("the game's tree lays")
}

fn run(P: &Params) -> sim::RunResult {
    // run_with checks every month that money only changed by what was issued
    sim::run_with(P, test_content(), false, true).expect("money is conserved every month")
}

/// The want gives care room in the richer set: the other needs give it in
/// proportion, the set still adds up to what it did, and no share falls below
/// nothing; with no want the set is what it was, to the bit.
#[test]
fn the_want_makes_room_in_proportion() {
    let C = content(&params(true));
    let s = care::need(&C).unwrap();
    let rich = C.shares_lean.clone();
    let sum = |v: &[f64]| v.iter().sum::<f64>();
    for w in [0.0, 0.01, 0.1, 0.3, 0.5, 1.0] {
        let row = care::with_care(&rich, s, w);
        assert!((sum(&row) - sum(&rich)).abs() < 1e-12, "adds up at a want of {w}");
        assert!(row.iter().all(|&v| v >= 0.0));
        assert!((row[s] - w).abs() < 1e-15);
        for k in (0..rich.len()).filter(|&k| k != s) {
            assert!((row[k] - rich[k] * (1.0 - w)).abs() < 1e-15);
        }
    }
    let same = care::with_care(&rich, s, 0.0);
    assert!(same.iter().zip(&rich).all(|(a, b)| a.to_bits() == b.to_bits()));
}
