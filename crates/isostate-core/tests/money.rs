//! New money issued on the island's true total
//! (docs/rules/money.md). Under the rule the money as it stands is the money
//! the island began with grown at `money.growth`, a twelfth of it a month,
//! from the first month of the warm-up: its level as well as its rate, on
//! every island alike and whatever it began with.
#![allow(non_snake_case)]

use isostate_core::*;

fn params(seed: u64) -> Params {
    let mut P = test_params();
    P.seed = seed;
    // the settled island, whose people are the same on every island: on the half-settled start,
    // the game's since 20 December 2026, they are the old country's towns' share of them
    landfall::set_start(&mut P, "settled").unwrap();
    P
}

/// The money at the top of every recorded month from January 1750, and at the
/// end of the last, for `years` years; `scale` multiplies every purse the
/// island begins with, before the warm-up.
fn money_by_month(P: &Params, years: i64, scale: f64) -> (f64, Vec<f64>) {
    let C = test_content();
    let (mut st, rngs) = init_state(P, &C);
    if scale != 1.0 {
        for v in [&mut st.hh_cash, &mut st.lord_cash, &mut st.merch_cash, &mut st.f_cash] {
            v.iter_mut().for_each(|x| *x *= scale);
        }
    }
    let m_init = econ::money_total(&st);
    let mut sim = sim::start_from(P, C, st, rngs);
    let mut money = vec![econ::money_total(&sim.st)];
    for _ in 0..years {
        for month in 0..12 {
            sim::run_month(&mut sim, month).expect("money is conserved every month");
            money.push(sim.st.money_now);
        }
        sim::end_year(&mut sim);
    }
    (m_init, money)
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}

#[test]
fn the_level_of_money_is_what_the_island_began_with_grown_at_the_rate() {
    // every month from the first of the warm-up: the money is the money the
    // island began with times (1 + growth / 12) to the power of the months gone
    let years = 6;
    let P = params(3);
    let g = P.money.growth / 12.0;
    let (m_init, money) = money_by_month(&P, years, 1.0);
    let warm = 12 * P.warmup_years as i32;
    for (k, &m) in money.iter().enumerate() {
        let want = m_init * (1.0 + g).powi(warm + k as i32);
        assert!(rel(m, want) < 1e-9, "month {k} of the record: money {m:.6e}, the rule says {want:.6e}");
    }
}

#[test]
fn the_rate_is_1_764_per_cent_a_year_on_every_island() {
    let P = params(1);
    let (_, money) = money_by_month(&P, 4, 1.0);
    let want = (1.0 + 0.0175 / 12.0f64).powi(12) - 1.0;
    assert!((want - 0.01764).abs() < 5e-6, "0.0175 issued monthly is 1.764 per cent a year ({want})");
    for y in 0..4 {
        let rate = money[12 * (y + 1)] / money[12 * y] - 1.0;
        assert!((rate - want).abs() < 1e-9, "year {y}: {rate}");
    }
    // the same growth on two islands, month for month: nothing but the rule moves the total
    // (the same money, until 21 December 2026: each island began with the same purses for the
    // same people while every trade opened in every town. A trade too small for a works of
    // its least size now opens with none, `sim::seed_firms`, and an opening works begins
    // with six months of its sales, so two islands begin a thousandth apart)
    let (_, other) = money_by_month(&params(2), 4, 1.0);
    assert!(rel(money[0], other[0]) < 0.01, "the two islands begin with {:.9e} and {:.9e}", money[0], other[0]);
    for (k, (a, b)) in money.iter().zip(&other).enumerate() {
        assert!(rel(*a / money[0], *b / other[0]) < 1e-9, "month {k}: {a:.9e} on island 1 and {b:.9e} on island 2");
    }
}

#[test]
fn twice_the_money_at_the_start_is_twice_the_money_in_every_month() {
    // the critic's test of the level as well as the rate (docs/designs/rules-pass.md at v0.6.0,
    // 10.9): an island that begins with every purse doubled has, under the
    // rule, exactly twice the money in every month after, whatever its prices
    // and wages then do. Whether anything real moves with the level is
    // section 7, task 1, after the freight follows the wage; this holds the
    // money's side.
    let P = params(4);
    let (a0, one) = money_by_month(&P, 4, 1.0);
    let (b0, two) = money_by_month(&P, 4, 2.0);
    assert!(rel(b0, 2.0 * a0) < 1e-12, "every purse doubled: {b0:.9e} against {a0:.9e}");
    for (k, (a, b)) in one.iter().zip(&two).enumerate() {
        assert!(rel(*b, 2.0 * a) < 1e-9, "month {k}: {b:.9e} against twice {a:.9e}");
    }
}

/// Money that only grows cannot go below nothing (tr-money.md, section 2):
/// every month's issue is a share of a positive total. The machines' extreme
/// setting is the case: once island 7's machines become fifty times better,
/// a month's income for the households can be larger than the money, and
/// the port's count then issues less than nothing; in November 1845 the
/// money was below nothing and the check stopped the island. (It was March to
/// October 1766 before towns stopped hiring hands they do not have,
/// docs/rules/hands.md, which slowed the road and did not close it. The
/// shelves going with the district, docs/rules/prices.md, give the island
/// another history, in which the port's count has not gone below nothing
/// by 1846, so the case is played with that rule off. So are the two mends
/// of 13 November, no stock markup on services (docs/rules/prices.md, "Goods
/// that spoil") and land priced on the rent it paid (docs/rules/harvest.md,
/// "What must stay true"), and the works' two mends (docs/rules/works.md, parts
/// G and H), which give it other histories again, and the production tree,
/// docs/rules/tree.md, under which the port's count no longer takes the money
/// below nothing by 1846. The case was the old island's, which went on 17
/// December 2026; it is played on the tests' land.)
fn extreme() -> Params {
    let mut P = params(7);
    P.machines.quality_b = 2.0;
    P.machines.quality_cap = 50.0;
    P.machines.quality_Q0 = 0.0;
    P.tree = Default::default();
    isostate_core::params::test_land_on(&mut P);
    P.end_year = Some(1846);
    P
}

#[test]
fn the_issue_is_never_below_nothing() {
    // under the rule the money grows every month, at the machines' extreme too: this
    // half holds on any island's history. (Until 4 December 2026 the test held the
    // port's half below with it, and was held back whole when that case went.)
    let P = extreme();
    let (_, money) = money_by_month(&P, 1846 - 1750 + 1, 1.0);
    assert!(money.windows(2).all(|w| w[1] > w[0]), "the money grows every month");
}

// ---------------------------------------------------------------- nobody pays with money they lack

/// An island of the tests' rules as it stands before its first month, with the
/// merchants of town 0 holding `cash` and its landlords and households `lent` each.
fn purses(cash: f64, lent: f64) -> (State, Content, Params) {
    let P = params(3);
    let C = test_content();
    let (mut st, _) = init_state(&P, &C);
    st.merch_cash[0] = cash;
    st.lord_cash[0] = lent;
    st.hh_cash[0] = lent;
    (st, C, P)
}

#[test]
fn a_purse_pays_what_it_holds_and_borrows_the_rest_against_its_stock() {
    use isostate_core::money::{self, Holder};
    let (mut st, C, P) = purses(10.0, 1e9);
    let merchants = Holder::Merchants(0);
    let worth = money::limit(&st, &C, merchants);
    assert!(worth > 100.0 && worth < 1e9, "the merchants' shelves are worth {worth}");
    let before = econ::money_total(&st);
    // ten in hand, fifteen borrowed: all of it paid, and the purse at nothing
    assert_eq!(money::pay(&mut st, &C, &P, merchants, 25.0), 25.0);
    assert_eq!(st.merch_cash[0], 0.0);
    assert!((money::owed(&st, merchants) - 15.0).abs() < 1e-12);
    assert!((st.lord_cash[0] + st.hh_cash[0] - (2e9 - 15.0)).abs() < 1e-3, "the lenders gave what was lent");
    // the debt is booked against each lender, and the money only moved
    assert_eq!(st.debts.len(), 2);
    assert!(st.debts.iter().all(|d| d.borrower == merchants && d.owed > 0.0));
    assert!((econ::money_total(&st) + 25.0 - before).abs() < 1e-9);
    // no more than the shelves are worth may be owed: the rest is refused
    let paid = money::pay(&mut st, &C, &P, merchants, 10.0 * worth);
    assert!((money::owed(&st, merchants) - worth).abs() < 1e-9 * worth, "owes {} on shelves worth {worth}", money::owed(&st, merchants));
    assert!(paid < 10.0 * worth && st.merch_cash[0] == 0.0);
    // the next income pays the debt back first, to each lender by what it is owed
    let (l0, h0) = (st.lord_cash[0], st.hh_cash[0]);
    st.merch_cash[0] = 5.0;
    assert_eq!(money::settle(&mut st, &C, &P, merchants), 0.0);
    assert_eq!(st.merch_cash[0], 0.0);
    assert!((st.lord_cash[0] + st.hh_cash[0] - l0 - h0 - 5.0).abs() < 1e-3);
    // and a purse below nothing borrows to stand at nothing, to the last digit
    st.merch_cash[0] = 0.0;
    money::write_off(&mut st, merchants);
    st.merch_cash[0] = -3.0;
    assert_eq!(money::settle(&mut st, &C, &P, merchants), 0.0);
    assert_eq!(st.merch_cash[0], 0.0);
    assert!((money::owed(&st, merchants) - 3.0).abs() < 1e-12);
}

#[test]
fn a_purse_that_may_not_borrow_pays_no_more_than_it_holds() {
    use isostate_core::money::{self, Holder};
    let (mut st, C, P) = purses(0.0, 7.0);
    for h in [Holder::Households(0), Holder::Landlords(0)] {
        assert_eq!(money::pay(&mut st, &C, &P, h, 10.0), 7.0);
        assert_eq!(money::cash(&st, h), 0.0);
        assert_eq!(money::owed(&st, h), 0.0);
    }
    // merchants whose town's lenders hold nothing pay nothing they lack
    assert_eq!(money::pay(&mut st, &C, &P, Holder::Merchants(0), 1.0), 0.0);
    assert!(st.debts.is_empty());
}

#[test]
fn a_lender_lends_only_what_it_will_not_spend() {
    use isostate_core::money::{self, Holder};
    let (mut st, C, P) = purses(0.0, 1e6);
    let (lords, hh) = (Holder::Landlords(0), Holder::Households(0));
    // what each would spend next month, by its own rule of spending, it keeps
    let keep = |st: &State, h| money::spends(st, &P, h);
    let spare = money::spare(&st, &P, lords) + money::spare(&st, &P, hh);
    assert!(spare > 0.0 && spare < 2e6, "the lenders may lend {spare} of 2e6");
    assert!((money::spare(&st, &P, hh) - (1e6 - keep(&st, hh))).abs() < 1e-6);
    let paid = money::pay(&mut st, &C, &P, Holder::Merchants(0), 1e12);
    assert!(paid <= spare * (1.0 + 1e-12), "lent {paid} where {spare} was spare");
    for h in [lords, hh] {
        assert!(money::cash(&st, h) >= keep(&st, h) * (1.0 - 1e-9), "{h:?} lent what it means to spend");
    }
    // a landlord with a loss of the month still to come keeps what meets it
    let (mut st, _, P) = purses(0.0, 1e6);
    let before = money::spare(&st, &P, lords);
    st.lord_income[0] = -1000.0;
    assert!((money::spare(&st, &P, lords) - (before - 1000.0).max(0.0)).abs() < 1e-6);
}

#[test]
fn a_closed_works_debts_are_struck_out_and_no_money_moves() {
    use isostate_core::money::{self, Holder};
    let (mut st, C, P) = purses(0.0, 1e9);
    let f = (0..st.F_count).find(|&f| st.f_alive[f] && st.f_K[f] > 0.0).expect("a works stands");
    let works = Holder::Works(f);
    st.f_cash[f] = -2.0;
    assert_eq!(money::settle(&mut st, &C, &P, works), 0.0, "its plant is worth {}", money::limit(&st, &C, works));
    assert_eq!(st.f_cash[f], 0.0);
    let before = econ::money_total(&st);
    assert!((money::write_off(&mut st, works) - 2.0).abs() < 1e-12);
    assert_eq!(econ::money_total(&st), before);
    assert_eq!(money::owed(&st, works), 0.0);
}

#[test]
fn a_good_nobody_can_make_or_holds_has_no_price_and_nobody_asks_for_it() {
    let P = params(3);
    let C = test_content();
    let (st, rngs) = init_state(&P, &C);
    let mut sim = sim::start_from(&P, C, st, rngs);
    sim.st.watch_markets = true;
    let mut none = 0;
    for month in 0..12 {
        sim::run_month(&mut sim, month).expect("a month");
        let (st, G) = (&sim.st, sim.content.G);
        for t in (0..st.town_active.len()).filter(|&t| st.town_active[t]) {
            for g in 0..G {
                if !isostate_core::prices::has_price(st, t, g) {
                    none += 1;
                    assert_eq!(st.month_requests[(t, g)], 0.0, "{} asked for in town {t}", sim.content.good_name[g]);
                    assert_eq!(st.inv[(t, g)], 0.0);
                }
            }
        }
    }
    assert!(none > 0, "the tests' island has goods nobody can make in its first year");
}
