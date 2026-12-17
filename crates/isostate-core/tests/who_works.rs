//! Who works, by age (docs/rules/who-works.md): nobody is counted twice, the
//! university's students least of all.
//!
//! The run is played under the game's rules as they stand, with the switches
//! of the rules its case depends on set by name: the purse's (`state.enabled`,
//! on the default book) and the university's (`state.university`, founded by
//! the book after the first school act). Its case asks only that the island
//! has students by its last year; island 5 to 1935 under the rules of
//! 4 December 2026 (the people kept by age) has them.
#![allow(non_snake_case)]

use isostate_core::*;

fn params(seed: u64, end_year: i64) -> Params {
    let mut P = test_params();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(end_year);
    P.state.enabled = true;
    P.state.university = true;
    P
}

fn run(P: &Params) -> sim::RunResult {
    sim::run_with(P, test_content(), false, true).unwrap_or_else(|e| panic!("{e}"))
}
