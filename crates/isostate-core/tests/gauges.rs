//! The gauges (docs/rules/gauges.md): they change nothing in
//! the run they read, their reckoning adds up, and they need the books. With
//! the switch off the golden test (tests/golden.rs) covers the port.
//!
//! The runs here are played under the game's rules as they stand; nothing in
//! them leans on one island's history beyond its being an island that runs,
//! so no newer rule's switch needs to be set by name.
#![allow(non_snake_case)]

use isostate_core::gauges::{self, SERIES};
use isostate_core::*;

fn params(rules: Rules, seed: u64, families: usize, end_year: i64, gauges_on: bool) -> Params {
    let mut P = rules.params();
    isostate_core::params::small(&mut P);
    P.seed = seed;
    P.n_families = families;
    P.end_year = Some(end_year);
    P.accounts.enabled = true;
    P.gauges.enabled = gauges_on;
    P
}

fn run(rules: Rules, P: &Params) -> RunResult {
    // run_with checks every month that money only changed by what was issued
    sim::run_with(P, rules.content(), false, true).expect("money is conserved every month")
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

fn header(blob: &[u8]) -> serde_json::Value {
    let n = u32::from_le_bytes(blob[..4].try_into().unwrap()) as usize;
    serde_json::from_slice(&blob[4..4 + n]).unwrap()
}

/// On under the game's rules; switched off, nothing is kept or said (until
/// 3 December 2026, the port's run).
#[test]
fn switched_off_nothing_is_kept() {
    assert!(test_params().gauges.enabled);
    let r = run(Rules::Game, &{
        let mut P = test_params();
        P.end_year = Some(1752);
        P.gauges.enabled = false;
        P
    });
    assert!(!r.state.gauges.on && r.state.gauges.years.is_empty());
    assert!(r.state.series.names.iter().all(|n| !n.starts_with("gauge_")));
    let h = header(&record::pack(&r.state, &r.content, &r.params, &r.events, &r.rec, "x", false));
    assert!(h.get("gauges").is_none());
    assert!(!serde_json::to_string(&r.params).unwrap().contains("\"gauges\""), "params.json does not mention the gauges while they are off");
}

#[test]
fn without_the_books_the_gauges_do_nothing() {
    let mut P = params(Rules::Game, 7, 0, 1752, true);
    P.accounts.enabled = false;
    let r = run(Rules::Game, &P);
    assert!(!r.state.gauges.on && r.state.gauges.years.is_empty());
    assert!(r.state.series.names.iter().all(|n| !n.starts_with("gauge_")));
}

#[test]
fn the_gauges_go_into_the_run_file_the_facts_and_the_live_view() {
    let r = run(Rules::Game, &params(Rules::Game, 7, 6, 1760, true));
    let h = header(&record::pack(&r.state, &r.content, &r.params, &r.events, &r.rec, "x", false));
    assert_eq!(h["gauges"]["years"].as_array().unwrap().len(), 11);
    // each series holds the year's figure in all twelve of its months
    let s = r.state.series.get("gauge_spend_work");
    assert!(s.iter().all(|v| v.is_finite()));
    assert!(s[..12].iter().all(|&v| v == s[0]));
    assert_eq!(gauges::year_series(&r.state, 1760).len(), SERIES.len());
    assert_eq!(gauges::gauge_year(&r.state).unwrap().year, 1760);
}
