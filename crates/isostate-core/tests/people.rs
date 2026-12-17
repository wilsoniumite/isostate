//! People (docs/rules/people.md): the population rule has the
//! shape its page says, money is conserved and runs are deterministic with the
//! rules on, no town is founded on a district too small to keep a market, and a
//! town whose market area is a handful of cells all the same does not run away.
//! With the rules off, tests/golden.rs covers that nothing changed.
#![allow(non_snake_case)]

use isostate_core::peopling::{self, PeopleParams};
use isostate_core::*;

/// The people's rule with every other rule off (the port's rules with people
/// on, until 3 December 2026), at the bare living people was tuned to on the
/// port's island (`y_still` 1.5; the game's is 1.3, set where its own island
/// stands in 1750, docs/rules/people.md, "The numbers"). The histories below
/// (Kelrigg, the hemmed-in sites) are the port's island's under it, so they
/// are kept on it, and on the shelves as they were when the histories were
/// written (docs/rules/shelves.md has its own tests, in tests/shelves.rs).
/// Since 4 December 2026 the people are kept by age under it (S6).
fn params(end_year: i64) -> Params {
    let mut P = test_params();
    P.people = PeopleParams { y_still: 1.5, shelves_go: false, ..PeopleParams::game() };
    P.end_year = Some(end_year);
    P
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// Straight-line distance between two cells, in cells.
fn apart(st: &State, a: usize, b: usize) -> f64 {
    let W = st.world.W;
    ((a / W) as f64 - (b / W) as f64).hypot((a % W) as f64 - (b % W) as f64)
}

#[test]
fn on_in_the_game() {
    // (until 3 December 2026 the port's rules had it off)
    assert!(test_params().people.enabled && !PeopleParams::default().enabled);
    assert_eq!(PeopleParams::game(), PeopleParams { enabled: true, shelves_go: true, far_cost: true, ..PeopleParams::default() });
}

#[test]
fn crowding_and_dearth_take_their_toll() {
    let pp = PeopleParams::game();
    // a village costs nothing, a great town where everyone lives on town ground nearly all of town_deaths
    assert_eq!(peopling::crowding_term(&pp, 0.0, 5000.0), 0.0);
    let small = peopling::crowding_term(&pp, 2000.0, 20_000.0);
    let great = peopling::crowding_term(&pp, 60_000.0, 80_000.0);
    assert!(small > 0.0 && small < great && great < pp.town_deaths, "{small} {great}");
    // dearth: none when the worst month fed everyone, complete at dearth_full
    assert_eq!(peopling::dearth_depth(&pp, 1.3), 0.0);
    assert_eq!(peopling::dearth_depth(&pp, pp.dearth_full - 0.1), 1.0);
    let half = peopling::dearth_depth(&pp, 0.5 * (pp.dearth_from + pp.dearth_full));
    assert!((half - 0.5).abs() < 1e-12);
}

#[test]
fn the_probes_district_is_refused() {
    // dx-growth: a town with a catchment of 4 cells and 363 people brought seed 10 down
    let pp = PeopleParams::game();
    assert!(!peopling::district_ok(&pp, 4, 363.0, 0.01));
    // either safeguard alone is enough to refuse, and so is taking too much of one town
    assert!(!peopling::district_ok(&pp, pp.found_cells - 1, 50_000.0, 0.01));
    assert!(!peopling::district_ok(&pp, 500, pp.found_people - 1.0, 0.01));
    assert!(!peopling::district_ok(&pp, 500, 50_000.0, pp.donor_max + 0.01));
    assert!(peopling::district_ok(&pp, pp.found_cells, pp.found_people, pp.donor_max));
}

#[test]
fn people_conserve_money_and_runs_are_deterministic() {
    // six families too, as the game is played; run_year checks the money stock every month
    let mut P = params(1809);
    P.n_families = 6;
    let run = || sim::run_with(&P, test_content(), false, true).expect("money is conserved every month");
    let (a, b) = std::thread::scope(|s| {
        let h = s.spawn(run);
        (run(), h.join().unwrap())
    });
    let st = &a.state;
    let drift = econ::money_total(st) - (st.money_start + st.issued);
    assert!(drift.abs() <= 1e-9 * econ::money_total(st), "money drifted by {drift:e}");
    for (x, y) in a.state.series.data.iter().zip(&b.state.series.data) {
        assert_eq!(bits(x), bits(y), "the same parameters give the same run");
    }
    assert_eq!(bits(&a.state.pop), bits(&b.state.pop));
    assert_eq!(a.state.town_name, b.state.town_name);
    assert_eq!(a.state.pp_foundings, b.state.pp_foundings);

    // towns were founded, each on a district that can keep a market, well apart
    let pp = &P.people;
    assert!(!st.pp_foundings.is_empty(), "sixty years and no town");
    assert!(st.pp_foundings.len() <= 60, "at most one a year");
    for f in &st.pp_foundings {
        assert!(f.cells >= pp.found_cells && f.people >= pp.found_people, "{f:?}");
        assert!(f.saving >= pp.found_saving, "{f:?}");
        for t in 0..st.T_max {
            if st.town_active[t] && t != f.town && st.town_founded[t] <= f.year {
                let d = apart(st, st.town_node[t], st.town_node[f.town]);
                assert!(d > pp.found_spacing, "{} stands {d:.1} cells from {}", st.town_name[f.town], st.town_name[t]);
            }
        }
    }
    // a founding leaves its givers alone for donor_rest years, so foundings are paced
    let mut years: Vec<i64> = st.pp_foundings.iter().map(|f| f.year).collect();
    years.dedup();
    assert_eq!(years.len(), st.pp_foundings.len(), "one town a year at most");
    // every town still has a market area and people in it
    for t in 0..st.T_max {
        if st.town_active[t] {
            assert!(st.town_cells[t].len() >= pp.found_cells, "{} is left with {} cells", st.town_name[t], st.town_cells[t].len());
            assert!(st.pop[t] > 500.0 && st.pop[t].is_finite(), "{} has {} people", st.town_name[t], st.pop[t]);
        }
    }
    // the towns do not all grow at one rate
    let g: Vec<f64> = (0..st.T_max).filter(|&t| st.town_active[t]).map(|t| st.pp_growth[t]).collect();
    let (lo, hi) = (g.iter().cloned().fold(f64::INFINITY, f64::min), g.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
    assert!(hi > lo && hi.is_finite() && lo.is_finite(), "rates from {lo} to {hi}");
}

#[test]
fn with_the_rules_on_the_run_differs_and_with_them_off_it_does_not() {
    // the same seed to 1765, three ways, with every other rule off (`params::every_rule_off`), as under the port's rules until 3 December 2026
    let mut off = isostate_core::params::every_rule_off(&test_params());
    off.end_year = Some(1765);
    let mut off_other_numbers = off.clone();
    off_other_numbers.people.y_still = 2.0;
    off_other_numbers.people.found_saving = 0.001;
    let on = Params { people: params(1765).people, ..off.clone() };
    let run = |P: &Params| sim::run_with(P, test_content(), false, true).unwrap();
    let (a, b, c) = std::thread::scope(|s| {
        let (hb, hc) = (s.spawn(|| run(&off_other_numbers)), s.spawn(|| run(&on)));
        (run(&off), hb.join().unwrap(), hc.join().unwrap())
    });
    // off: the numbers are not read, and the mechanism's state stays empty
    for (x, y) in a.state.series.data.iter().zip(&b.state.series.data) {
        assert_eq!(bits(x), bits(y), "a switched-off mechanism's numbers change nothing");
    }
    assert!(b.state.pp_growth.is_empty() && b.state.pp_foundings.is_empty() && b.state.pp_gave.is_empty());
    assert!(b.state.pp_rng.is_none() && b.state.pp_emigrants == 0.0);
    // on: fewer towns in the first rush, and a population that is not the capped path
    let towns = |r: &RunResult| (0..r.state.T_max).filter(|&t| r.state.town_active[t]).count();
    let people = |r: &RunResult| r.state.pop.iter().sum::<f64>();
    assert!(towns(&c) < towns(&a), "{} towns with the rules, {} without", towns(&c), towns(&a));
    assert!((people(&c) / people(&a) - 1.0).abs() > 0.01, "{} against {}", people(&c), people(&a));
    assert!(!c.state.pp_foundings.is_empty());
}
