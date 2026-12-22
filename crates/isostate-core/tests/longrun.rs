//! An island that can last three centuries
//! (docs/rules/longrun.md): the bounds on prices and the wage ride on a
//! chained cost of living the simulation keeps for itself, and the freight is
//! hands at the island's wage (docs/rules/carting.md).
//!
//! The runs here are short islands under the game's rules. The Engel curve's
//! observer keeps the chain the anchor is checked against. Nothing here leans on how a later rule shapes an island's history.
#![allow(non_snake_case)]

use isostate_core::longrun::{self, LongrunParams, WAGE_HI, WAGE_LO};
use isostate_core::*;

fn params(seed: u64) -> Params {
    let mut P = test_params();
    P.seed = seed;
    P.longrun = LongrunParams::default();
    P
}

#[test]
fn on_the_bounds_ride_on_the_anchor_and_the_wage_scale() {
    let P = test_params();
    let C = test_content();
    let mut st = State::default();
    // before the warm-up ends nothing has moved
    assert_eq!(longrun::ceiling(&st, &P, &C, 0), P.price_ceiling * C.base_price[0]);
    st.longrun.levels = vec![1.0];
    // a cost of living of half, and a wage of three times, 1750's
    st.longrun.anchor = 0.5;
    st.longrun.wage_scale = 3.0;
    let g = 0;
    assert_eq!(longrun::ceiling(&st, &P, &C, g), P.price_ceiling * C.base_price[g] * 3.0);
    assert_eq!(longrun::floor(&st, &P, &C, g), P.price_floor * C.base_price[g] * 0.5);
    assert_eq!(longrun::wage_bounds(&st, &P), (WAGE_LO * 0.5, WAGE_HI * 3.0));
    // the ceilings ride on the higher of the two
    st.longrun.wage_scale = 0.25;
    assert_eq!(longrun::ceiling(&st, &P, &C, g), P.price_ceiling * C.base_price[g] * 0.5);
    assert_eq!(longrun::wage_bounds(&st, &P).1, WAGE_HI * 0.5);
}

/// The anchor's chain is the observer's chained cost of living, made again:
/// at every year's end the two agree, and the anchor is the mean of the last
/// five years' levels (the end of the warm-up's 1 among them at first).
#[test]
fn the_chain_is_the_observers_and_the_anchor_its_mean_of_five_years() {
    let P = params(3);
    let mut sim = sim::start(&P, test_content());
    let mut levels = vec![1.0];
    for _ in 0..12 {
        sim::run_year(&mut sim).expect("money is conserved every month");
        let lr = &sim.st.longrun;
        let e = sim.st.engel.chain;
        assert!((lr.chain - e).abs() <= 1e-12 * e, "{}: the anchor's chain {} and the observer's {e}", sim.year - 1, lr.chain);
        levels.push(lr.chain);
        let last: Vec<f64> = levels.iter().rev().take(5).copied().collect();
        let mean = last.iter().sum::<f64>() / last.len() as f64;
        assert!((lr.anchor - mean).abs() <= 1e-12, "{}: anchor {} for a mean of {mean}", sim.year - 1, lr.anchor);
        assert_eq!(lr.years.len() as i64, sim.year - 1750);
        assert!(lr.wage_scale > 0.2 && lr.wage_scale < 5.0, "{}: wage scale {}", sim.year - 1, lr.wage_scale);
    }
    // the chain moved, so the anchor did
    assert!(sim.st.longrun.anchor != 1.0);
}

/// The freight rides on no cost of living and waits for no year: in every
/// year it is the hands a load takes at the island's wage (until 21 December
/// 2026 it was a coin, fixed until `freight_from`, 1900 on the settled start).
#[test]
fn the_freight_is_hands_at_the_wage_in_every_year() {
    let P = params(5);
    let mut sim = sim::start(&P, test_content());
    for _ in 0..6 {
        let w = carriage::island_wage(&sim.st);
        assert!(w > 0.0, "{}", sim.year);
        assert_eq!(longrun::freight(&sim.st, &P), P.carriage.hands * w, "{}", sim.year);
        sim::run_year(&mut sim).expect("money is conserved every month");
    }
}
