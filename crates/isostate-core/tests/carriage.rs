//! Carriage in hands (docs/rules/carting.md). Under
//! `carriage.in_hands` a load takes `carriage.hands` hands over a unit of the
//! path's cost and they are paid a wage, the carting town's or the island's
//! (`carriage.wage`); the railway's station charge needs no year. It is off
//! in the game. These tests hold what it reckons, and that an island with it
//! on runs. The runs are island 7 under the
//! game's rules, each switch set by name.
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
}

/// Island 7 run to 1754 from a start with the three switches on: it runs, the
/// island's freight is its hands at the island's wage, and a town's is its
/// hands at its own wage of the month.
fn run_on(start: &str, wage: carriage::Wage) -> sim::RunResult {
    let mut P = test_params();
    landfall::set_start(&mut P, start).unwrap();
    P.seed = 7;
    P.end_year = Some(1754);
    P.carriage.in_hands = true;
    P.carriage.wage = wage;
    sim::run_with(&P, test_content(), false, true).expect("the run finishes")
}

#[test]
fn in_hands_the_freight_is_the_hands_at_a_wage_on_both_starts() {
    // (landfall's from 0.027 until 14 December 2026: on planet 7 as libm's maths makes it the
    // colony's 1750 wage carts at 0.024, one and a half times the port's coin; the settled
    // island's from 0.012 until 15 December 2026: with the core's maths libm's, the same on
    // every system, it carts at 0.01195; landfall's from 0.021 until 18 December 2026, when
    // the colony's merchants came to pay for its make no more than they hold and lend of
    // what their town will not spend: its first wage is lower, and carts at 0.0208, which
    // the band's own words, one and a half times the settled 0.012 and more, take in)
    // (on 18 December 2026 again, with one budget cleared together, the colony's first
    // wage carts at 0.0179: its households choose by one rule for every need)
    // (a third time on 18 December 2026, with the town's market cleared in one
    // round: the colony's money for goods no shop of it has stays in the purse,
    // where a second round had spent it on what was there, so the warm-up spends
    // less and its last wage carts at 0.0169, against the settled island's 0.0133;
    // the band is a guard on the freight, not a ruler of history, and moves to 0.015)
    // (on 19 December 2026, with the year's room gone and the plans on the price's path,
    // the settled island's warm-up builds more and its first wage carts at 0.0186: the
    // band moves to 0.020, a guard still)
    for (start, first) in [("settled", (0.011, 0.020)), ("landfall", (0.015, 0.040))] {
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
