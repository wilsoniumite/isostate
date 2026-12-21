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

fn params(rules: Rules, seed: u64, end_year: i64, gauges_on: bool) -> Params {
    let mut P = rules.params();
    isostate_core::params::small(&mut P);
    P.seed = seed;
    P.end_year = Some(end_year);
    P.accounts.enabled = true;
    P.gauges.enabled = gauges_on;
    P
}

fn run(rules: Rules, P: &Params) -> RunResult {
    // run_with checks every month that money only changed by what was issued
    sim::run_with(P, rules.content(), false, true).expect("money is conserved every month")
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
    let mut P = params(Rules::Game, 7, 1752, true);
    P.accounts.enabled = false;
    let r = run(Rules::Game, &P);
    assert!(!r.state.gauges.on && r.state.gauges.years.is_empty());
    assert!(r.state.series.names.iter().all(|n| !n.starts_with("gauge_")));
}

#[test]
fn the_gauges_go_into_the_run_file_the_facts_and_the_live_view() {
    let r = run(Rules::Game, &params(Rules::Game, 7, 1760, true));
    let h = header(&record::pack(&r.state, &r.content, &r.params, &r.events, &r.rec, "x", false));
    assert_eq!(h["gauges"]["years"].as_array().unwrap().len(), 11);
    // each series holds the year's figure in all twelve of its months
    let s = r.state.series.get("gauge_spend_work");
    assert!(s.iter().all(|v| v.is_finite()));
    assert!(s[..12].iter().all(|&v| v == s[0]));
    assert_eq!(gauges::year_series(&r.state, 1760).len(), SERIES.len());
    assert_eq!(gauges::gauge_year(&r.state).unwrap().year, 1760);
}

/// The wage card's figures (docs/rules/tasks.md, "What holds the wage"): each town's
/// shares of spending, wages, rent and the rest, add to one; the towns' work by class adds
/// to the region's; and the five classes' work, less what machines did, with the minders,
/// is the works' hands, month by month as the market hired them, from the second year.
#[test]
fn the_wage_card_adds_up() {
    let mut P = test_params();
    P.end_year = Some(1752);
    let mut s = sim::start(&P, tree::content(&P, test_content()).expect("the game's tree lays"));
    let mut hired = Vec::new();
    while s.year <= s.end_year {
        let mut months = 0.0;
        for month in 0..12 {
            sim::run_month(&mut s, month).expect("money is conserved every month");
            months += s.st.month_stats.firm_labor_by_town.iter().sum::<f64>();
        }
        hired.push((s.year, months / 12.0));
        sim::end_year(&mut s);
    }
    let st = &s.st;
    for (year, hands) in hired {
        let t = st.tasks.years.iter().find(|y| y.year == year).expect("the year's work by class");
        // (with the works whose method names no class)
        let classes: f64 = (0..tasks::K).map(|k| t.hands[k]).sum::<f64>() + t.minders + t.town_unsplit.iter().sum::<f64>();
        // (the first year's means take in the warm-up's months too: docs/BACKLOG.md)
        if year > s.content.start_year {
            assert!((classes - hands).abs() <= 1e-6 * hands.max(1.0), "{year}: the classes' hands {classes} against the works' {hands}");
        }
        for k in 0..tasks::K {
            let towns: f64 = t.town_work.iter().map(|r| r[k]).sum();
            assert!((towns - t.work[k]).abs() <= 1e-9 * t.work[k].max(1.0), "{year}: class {k}'s towns {towns} against the region's {}", t.work[k]);
        }
        let g = st.gauges.years.iter().find(|y| y.year == year).expect("the year's gauges");
        assert!((g.spend_work + g.spend_rent + g.spend_rest - 1.0).abs() < 1e-6, "{year}: the region's shares");
        let mut split = 0;
        for tg in &g.towns {
            if let (Some(rent), Some(rest)) = (tg.spend_rent, tg.spend_rest) {
                if tg.spend_work.is_finite() {
                    assert!((tg.spend_work + rent + rest - 1.0).abs() < 1e-6, "{year}: town {}'s shares {} {rent} {rest}", tg.town, tg.spend_work);
                    split += 1;
                }
            }
        }
        assert!(split > 0, "{year}: no town's spending was split");
    }
}
