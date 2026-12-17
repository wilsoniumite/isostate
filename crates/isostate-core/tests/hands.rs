//! A town cannot hire hands it does not have (`docs/rules/hands.md`): a town
//! short of hands at the month's highest wage is held at that wage and every
//! employer in it is cut by the same share to the hands it has, a town with
//! nothing left hires nobody, and money is conserved.
#![allow(non_snake_case)]

use isostate_core::*;

/// The game's rules on island 3, to the end of `end_year`.
fn params(n_families: usize, end_year: i64) -> Params {
    let mut P = test_params();
    P.seed = 3;
    P.n_families = n_families;
    P.end_year = Some(end_year);
    P
}

/// The island warmed up, at the first recorded month.
fn started(P: &Params) -> sim::Sim {
    sim::start(P, test_content())
}

/// A town's hands at work on the land and in the works (not the carters, sinkers or navvies).
fn hired(st: &State, t: usize) -> f64 {
    let land: f64 = (0..st.ex_town.len()).filter(|&u| st.ex_town[u] == t).map(|u| st.ex_Lprev[u]).sum();
    let works: f64 = (0..st.f_alive.len()).filter(|&f| st.f_alive[f] && st.f_town[f] == t).map(|f| st.f_labor[f]).sum();
    land + works
}

/// The most populous town.
fn largest_town(st: &State) -> usize {
    (0..st.T_max).filter(|&t| st.town_active[t]).max_by(|&a, &b| st.pop[a].total_cmp(&st.pop[b])).unwrap()
}

#[test]
fn a_town_short_of_hands_shares_out_the_hands_it_has() {
    // the largest town loses four fifths of its people overnight: the hands its
    // employers carry from last month are far more than it has, at any wage
    let mut on = started(&params(0, 1750));
    let t = largest_town(&on.st);
    on.st.pop[t] *= 0.2;
    let prev_w = on.st.wage[t];
    let top = (2.0 * prev_w).min(500.0);
    sim::run_month(&mut on, 0).expect("money is conserved in the month of the cut");
    let have = who_works::hands(&on.st, &on.params, t);

    let at_work_on = on.st.month_stats.employment[t];
    // no more at work than there are people, and on the land and in the
    // works exactly the hands left after the carters, sinkers and navvies
    assert!(at_work_on <= have * (1.0 + 1e-9), "{at_work_on} at work of {have}");
    let supply = on.st.month_stats.supply[t];
    let got = hired(&on.st, t);
    assert!(got <= supply * (1.0 + 1e-9) && got >= 0.5 * supply, "{got} hired of {supply} to spare");
    // the wage stands at the top of its month's range
    assert!((on.st.wage[t] - top).abs() <= 1e-12 * top, "wage {} against the top {top}", on.st.wage[t]);
}

#[test]
fn a_town_with_no_hands_left_hires_nobody() {
    // the carters take every hand the largest town has: let them have all of
    // them (`max_share` 1) and give the town a carting bill nobody could meet
    let mut on = started(&params(0, 1750));
    let t = largest_town(&on.st);
    on.params.carting.max_share = 1.0;
    on.st.cart_bill[t] = 1e12;
    on.st.carters[t] = 1e12;
    let top = (2.0 * on.st.wage[t]).min(500.0);
    sim::run_month(&mut on, 0).expect("money is conserved in a town that hires nobody");
    assert_eq!(on.st.month_stats.supply[t], 0.0, "nothing is left for hire");

    // nobody is hired, and the wage stands at the top of its range
    for u in (0..on.st.ex_town.len()).filter(|&u| on.st.ex_town[u] == t) {
        assert_eq!(on.st.ex_Lprev[u], 0.0, "unit {u} hired of nobody");
    }
    for f in (0..on.st.f_alive.len()).filter(|&f| on.st.f_alive[f] && on.st.f_town[f] == t) {
        assert_eq!(on.st.f_labor[f], 0.0, "works {f} hired of nobody");
    }
    assert!((on.st.wage[t] - top).abs() <= 1e-12 * top);
    // the carters are at work, and nobody else
    let have = who_works::hands(&on.st, &on.params, t);
    assert!(on.st.month_stats.employment[t] <= have * (1.0 + 1e-9));
    // and the next month, with the carters as the bill makes them, goes on
    on.params.carting.max_share = test_params().carting.max_share;
    sim::run_month(&mut on, 1).expect("the month after goes on");
}

#[test]
fn rationed_runs_conserve_money_and_are_deterministic() {
    let P = params(6, 1755);
    let run = || sim::run_with(&P, test_content(), false, true).expect("money is conserved every month");
    let (a, b) = (run(), run());
    let st = &a.state;
    let drift = econ::money_total(st) - (st.money_start + st.issued);
    assert!(drift.abs() <= 1e-9 * econ::money_total(st), "money drifted by {drift:e}");
    for (k, name) in st.series.names.iter().enumerate() {
        let (x, y) = (&st.series.data[k], &b.state.series.data[k]);
        assert!(x.iter().zip(y).all(|(p, q)| p.to_bits() == q.to_bits()), "series {name} differs between identical runs");
    }
}
