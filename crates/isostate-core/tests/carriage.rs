//! Carriage in hands (docs/rules/carting.md): a load takes `carriage.hands`
//! hands over a unit of the path's cost and they are paid a wage, the carting
//! town's or the island's (`carriage.wage`). These tests hold the number to its
//! source and what it reckons on an island that runs. The runs are island 7
//! under the game's rules.
#![allow(non_snake_case)]

use isostate_core::*;

/// A day's wage a ton-mile (Bogart and others' 11.2 pence by wagon on a low
/// road, Clark's 10.3 pence a day), made hand-months a unit of weight (18.1
/// kg) over a cell (2 km) at 25 days a month: about 0.00096, the sources'
/// number; the game's is still the old coin over 1750's wage, 0.0033.
#[test]
fn the_hands_a_load_takes_are_a_days_wage_a_ton_mile() {
    let day_a_ton_mile = carriage::PENCE_A_TON_MILE / carriage::PENCE_A_DAY;
    assert!((day_a_ton_mile - 1.087).abs() < 1e-3);
    let tkm = 1.016_047 * 1.609_344;
    assert!((carriage::SOURCED - day_a_ton_mile / tkm / 25.0 * 0.0362).abs() < 1e-15);
    assert!(carriage::SOURCED > 0.00095 && carriage::SOURCED < 0.00097, "{}", carriage::SOURCED);
    assert_eq!(carriage::HANDS, 0.015 / 4.49);
    assert_eq!(test_params().carriage.hands, carriage::HANDS);
}

/// Island 7 run to 1754: it runs, the island's freight is its hands at the
/// island's wage, and a town's is its hands at its own wage of the month.
fn run_on(start: &str, wage: carriage::Wage) -> sim::RunResult {
    let mut P = test_params();
    landfall::set_start(&mut P, start).unwrap();
    P.seed = 7;
    P.end_year = Some(1754);
    P.carriage.wage = wage;
    sim::run_with(&P, test_content(), false, true).expect("the run finishes")
}

#[test]
fn the_freight_is_the_hands_at_a_wage_on_both_starts() {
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
    // (until 21 December 2026 the bands were on the first year's freight at the old
    // coin's hands, 0.011 to 0.020 settled and 0.015 to 0.040 at landfall; the same
    // bands on the wage itself are those over 0.015 / 4.49)
    // (landfall's from 4.5 until 21 December 2026: on the month's line, with works at their
    // trades' least sizes, the colony's warm-up ends at a wage of 4.20; a guard still)
    // (landfall's from 3.3 until 22 December 2026: with what the land grows priced at the
    // cost of its last load, the colony's warm-up ends at a wage of 1.71. Its fields' goods
    // no longer rise with thin shelves, and lift the wage with them, where land is to be
    // had for the taking; the settled island's still ends inside its band. A guard still)
    for (start, first) in [("settled", (3.3, 6.0)), ("landfall", (1.2, 12.0))] {
        let r = run_on(start, carriage::Wage::Town);
        let (st, P) = (&r.state, &r.params);
        let w = carriage::island_wage(st);
        assert!(w > 0.0);
        assert_eq!(longrun::freight(st, P), P.carriage.hands * w);
        // the first year carts at the 1750 wage, a guard on the wage and not a ruler of history
        let w0 = st.longrun.wage0;
        assert!(w0 > first.0 && w0 < first.1, "{start}: the first year's wage is {w0}");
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
    }
}
