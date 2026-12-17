//! Railways under the game's rules (docs/rules/railways.md):
//! the promoters of `ways.rs` build branches where the port's stop, no cell of
//! line is paid for twice, the news stays readable, money is conserved and a
//! run is deterministic. With the switch off the golden test (tests/golden.rs)
//! covers that nothing changed.
#![allow(non_snake_case)]

use std::sync::OnceLock;

use isostate_core::ways::{SERVES_TOWN, SERVES_TRUNK};
use isostate_core::*;

/// The year the runs here stop: far enough into the railway age for the rush to
/// be over and the branches to have begun.
const END: i64 = 1865;

/// Island 4 (3 until 14 December 2026: on the planets with the lowland, planet
/// 3's first line opens in 1851 and 6 of its 9 towns have track in 1865, and
/// planet 2 has no railway by 1865; planet 4's first opens in 1827, 35 by 1850,
/// and all 8 of its towns have track in 1865, with 7 trunks and 40 district
/// branches).
fn params(on: bool) -> Params {
    let mut P = test_params();
    P.seed = 4;
    P.end_year = Some(END);
    P.railways.enabled = on;
    P
}

fn run(on: bool) -> RunResult {
    // run_with checks every month that money only changed by what was issued
    sim::run_with(&params(on), test_content(), false, true).expect("money is conserved every month")
}

/// One run with the railways on, shared by the tests below.
fn railways() -> &'static RunResult {
    static RUN: OnceLock<RunResult> = OnceLock::new();
    RUN.get_or_init(|| run(true))
}

fn km(st: &State) -> f64 {
    2.0 * st.rail.iter().filter(|&&r| r > 0).count() as f64
}
