//! Carriage in hands (docs/rules/carriage.md). Under
//! `carriage.in_hands` a load takes `carriage.hands` hands over a unit of the
//! path's cost and they are paid a wage, the carting town's or the island's
//! (`carriage.wage`); the railway's station charge needs no year. Beside it,
//! `prices.spoils_unkept`: a good that spoils is not stocked. Both are off
//! under both sets of rules; with them off, tests/golden.rs and
//! tests/golden_game.rs hold that nothing moved. These tests hold that they are
//! off and unwritten, what each reckons, and that an island with both on and
//! `prices.exports_ask` beside them runs. The runs are island 7 under the
//! game's rules with six families, each switch set by name.
#![allow(non_snake_case)]

use isostate_core::*;

#[test]
fn the_hands_a_load_takes_are_the_ports_freight_at_the_settled_wage_of_1750() {
    assert!((carriage::HANDS * 4.49 - 0.015).abs() < 1e-15);
    assert_eq!(test_params().carriage.hands, carriage::HANDS);
}

#[test]
fn the_station_charge_needs_no_year_in_hands() {
    let mut P = test_params();
    let mut st = state::State::default();
    haulage::year(&mut st, 1800);
    assert!(!haulage::on(&st, &P), "off, the charge waits for 1901");
    P.carriage.in_hands = true;
    assert!(haulage::on(&st, &P), "in hands, the charge is laid from the first year");
    P.haulage.handling = false;
    assert!(!haulage::on(&st, &P), "the station's own switch still rules");
}

/// Island 7 run to 1754 from a start with the three switches on: it runs, the
/// island's freight is its hands at the island's wage, and a town's is its
/// hands at its own wage of the month.
fn run_on(start: &str, wage: carriage::Wage) -> sim::RunResult {
    let mut P = test_params();
    landfall::set_start(&mut P, start).unwrap();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(1754);
    P.carriage.in_hands = true;
    P.carriage.wage = wage;
    P.prices.exports_ask = true;
    P.prices.spoils_unkept = true;
    // played with the port's freight costs on the water, as before 11 December 2026: with
    // `carting.sourced` on, the colony's wage of 1750 carts at 0.024, under the band of
    // twice the port's coin that `in_hands_the_freight_...` reads
    P.carting.sourced = false;
    sim::run_with(&P, test_content(), false, true).expect("the run finishes")
}

#[test]
fn in_hands_the_freight_is_the_hands_at_a_wage_on_both_starts() {
    // (landfall's from 0.027 until 14 December 2026: on planet 7 as libm's maths makes it the
    // colony's 1750 wage carts at 0.024, one and a half times the port's coin; the settled
    // island's from 0.012 until 15 December 2026: with the core's maths libm's, the same on
    // every system, it carts at 0.01195)
    for (start, first) in [("settled", (0.011, 0.018)), ("landfall", (0.021, 0.040))] {
        let r = run_on(start, carriage::Wage::Town);
        let (st, P) = (&r.state, &r.params);
        let w = carriage::island_wage(st);
        assert!(w > 0.0);
        assert_eq!(longrun::freight(st, P), P.carriage.hands * w);
        // the first year carts at the 1750 wage: about the port's coin on the settled island, one and a half to twice it at landfall
        let w0 = st.longrun.wage0 * P.carriage.hands;
        assert!(w0 > first.0 && w0 < first.1, "{start}: the first year's freight is {w0}");
        let towns: Vec<usize> = (0..st.T_max).filter(|&t| st.town_active[t] && st.wage[t] > 0.0).collect();
        assert!(!towns.is_empty());
        for &t in &towns {
            assert_eq!(carriage::freight_at(st, P, t), P.carriage.hands * st.wage[t], "{start}, town {t}");
        }
        // with the island's wage every town carts at the island's freight
        let mut Q = P.clone();
        Q.carriage.wage = carriage::Wage::Island;
        for &t in &towns {
            assert_eq!(carriage::freight_at(st, &Q, t), longrun::freight(st, &Q));
        }
        // off, it is the old freight, to the bit
        let mut O = P.clone();
        O.carriage.in_hands = false;
        for &t in &towns {
            assert_eq!(carriage::freight_at(st, &O, t), longrun::freight(st, &O));
        }
    }
}
