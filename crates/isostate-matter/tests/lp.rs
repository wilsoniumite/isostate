//! The linear programme tells the truth (lp.rs): an answer is called Optimal only when it passes the check
//! against the problem as given (feasible, no price or rent below nought, no activity in profit, the hours
//! equal to the value of the demand less the rents); a joint output's prices are the ones the books give;
//! the 1750 programme takes the two source readings once held for the solver's sake; and with plant on the
//! books balance on the menu each year was solved on.

use isostate_matter::era::{Before, Carry, EraCtx};
use isostate_matter::lp::{self, Check, Problem, Status};
use isostate_matter::principles::{self, Settings};
use isostate_matter::{era, history, solve, worlds, Data};

/// One activity makes a unit of good 0 and two of good 1 for 3 hours; another makes a unit of good 1 alone
/// for 1 hour. (Good 0 is the main product, good 1 the by-product.)
fn joint(d0: f64, d1: f64) -> Problem {
    Problem { cols: vec![vec![(0, 1.0), (1, 2.0)], vec![(1, 1.0)]], site_cols: vec![vec![], vec![]], cost: vec![3.0, 1.0], demand: vec![d0, d1], cap: vec![] }
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{what}: {a} against {b}");
}

#[test]
fn a_joint_output_s_prices_are_the_books_own() {
    // more of the by-product wanted than the joint activity gives: the by-product's own activity is the
    // margin, so its price is 1 hour, and the main product's is what the joint activity's books leave,
    // 3 - 2 x 1 = 1. One joint run and three of the by-product's own: 3 + 3 = 6 hours = 1 x 1 + 5 x 1.
    for sol in [lp::solve(&joint(1.0, 5.0)), lp::dense(&joint(1.0, 5.0))] {
        assert_eq!(sol.status, Status::Optimal);
        close(sol.x[0], 1.0, "the joint activity");
        close(sol.x[1], 3.0, "the by-product's own");
        close(sol.prices[1], 1.0, "the by-product's price");
        close(sol.prices[0], 1.0, "the main product's price");
        close(sol.objective, 6.0, "hours");
        assert!(sol.check.passes(), "{:?}", sol.check);
    }
    // less of the by-product wanted than the joint activity gives: the surplus is thrown away, so the
    // by-product is free (price nought, never below) and the main product carries the whole 3 hours
    let sol = lp::solve(&joint(1.0, 1.0));
    assert_eq!(sol.status, Status::Optimal);
    close(sol.x[0], 1.0, "the joint activity");
    close(sol.x[1], 0.0, "the by-product's own");
    assert!(sol.prices[1] >= 0.0 && sol.prices[1] <= 1e-12, "the by-product in surplus: {}", sol.prices[1]);
    close(sol.prices[0], 3.0, "the main product's price");
    close(sol.objective, 3.0, "hours");
}

#[test]
fn the_check_finds_what_is_wrong() {
    let p = joint(1.0, 5.0);
    // the true answer passes
    let c = lp::check(&p, &[1.0, 3.0], &[1.0, 1.0], &[]);
    assert!(c.passes(), "{c:?}");
    // a negative price (the old fault: an "optimal" with 36 of them)
    let c = lp::check(&p, &[1.0, 3.0], &[3.0, -0.5], &[]);
    assert!(!c.passes() && c.sign > 0.1, "{c:?}");
    // a demand left short (the old fault: x clipped to nought and called optimal)
    let c = lp::check(&p, &[0.0, 0.0], &[1.0, 1.0], &[]);
    assert!(!c.passes() && c.primal >= 1.0 - 1e-12, "{c:?}");
    // an activity in profit at the prices (the books)
    let c = lp::check(&p, &[1.0, 3.0], &[2.0, 1.0], &[]);
    assert!(!c.passes() && c.dual > 0.1, "{c:?}");
    // feasible and dual feasible but not at the optimum: the hours exceed the demand's value
    let c = lp::check(&p, &[5.0, 0.0], &[1.0, 1.0], &[]);
    assert!(!c.passes() && c.gap > 0.1, "{c:?}");
    assert_eq!(Check::default(), Check { primal: 0.0, sign: 0.0, dual: 0.0, gap: 0.0 });
}

#[test]
fn a_basis_short_of_the_optimum_is_never_called_optimal() {
    // the 1750 programme of a metre of viaduct (the menu of tests/principles.rs), its simplex stopped after a
    // few pivots: the basis it stopped at is solved and checked, and reported as stopped, its check failing;
    // let run, the same simplex ends Optimal and its check passes
    let d = Data::earth();
    let (m, _) = principles::build(&d, &Settings::default());
    let allowed = m.allowed(&principles::step("1750"));
    let mut demand = vec![0.0; m.goods.len()];
    demand[m.good("prod:viaduct:30").unwrap()] = 1.0;
    let (p, _, _, _) = isostate_matter::sites_lp::menu_problem(&m, &allowed, &demand);
    let short = lp::dense_limited(&p, 150);
    assert_eq!(short.status, Status::IterationLimit);
    assert!(!short.check.passes(), "a basis 150 pivots in passes the check: {:?}", short.check);
    let full = lp::solve(&p);
    assert_eq!(full.status, Status::Optimal);
    assert!(full.check.passes(), "{:?}", full.check);
    // whatever a solver says, Optimal is said only of an answer that passes
    for sol in [lp::dense(&p), isostate_matter::sites_lp::solve(&p).0, full] {
        if sol.status == Status::Optimal {
            assert!(lp::check(&p, &sol.x, &sol.prices, &sol.rents).passes());
        }
    }
}

#[test]
fn the_1750_programme_takes_both_corrections() {
    // the readings held back for the solver's sake (lignite's H 0.86, the coal measures' ironstone's
    // siderite 0.69) are in the data
    let d = Data::earth();
    let lig = &d.mins.list[d.mins.by_name["lignite (dry and ash-free)"]];
    assert!(lig.formula.starts_with("CH0.86O"), "lignite {}", lig.formula);
    let iron = d.deposits.iter().find(|t| t.name == "ironstone of the coal measures").unwrap();
    assert_eq!(iron.minerals, vec![("siderite".to_string(), 0.69)]);
    // the programme of tests/principles.rs that failed with them: Optimal by the check, no price below
    // nought, the books balanced, the hours at or below the recursion's (the programme may credit by-products)
    // and within a factor of two of it
    let (m, _) = principles::build(&d, &Settings::default());
    let cap = principles::step("1750");
    let allowed = m.allowed(&cap);
    let g = m.good("prod:viaduct:30").unwrap();
    let mut demand = vec![0.0; m.goods.len()];
    demand[g] = 1.0;
    let (sol, rows) = solve::activity(&m, &allowed, &demand, true);
    assert_eq!(sol.status, Status::Optimal, "{:?}", sol.check);
    assert!(sol.prices.iter().all(|&p| p >= 0.0) && sol.rents.iter().all(|&r| r >= 0.0));
    let (pmax, active) = solve::books(&m, &allowed, &sol.prices, &sol.rents, &sol.x, &rows);
    assert!(pmax < 1e-9 && active < 1e-9, "books {pmax:e} {active:e}");
    let rec = principles::prices(&m, &Settings::default(), &cap).p[g];
    assert!(sol.objective <= rec * (1.0 + 1e-6) && sol.objective >= 0.5 * rec, "{} hours against the recursion's {rec}", sol.objective);
    // and history's own programme for 1750 (the year's basket, the capacities of 1750, the sparse simplex)
    let e = worlds::setup(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None);
    let (sol, _, _, books) = history::check_lp(&e.m, &e.top, 1750);
    assert_eq!(sol.status, Status::Optimal, "{:?}", sol.check);
    assert!(sol.check.passes() && sol.prices.iter().all(|&p| p >= 0.0), "{:?}", sol.check);
    assert!(books.0 < 1e-9 && books.1 < 1e-9, "books {books:?}");
}

#[test]
fn with_plant_on_the_books_balance_on_the_year_s_menu() {
    // plant on, the crate's own bills (data/plant.toml), every other switch off: a year solved on its year's
    // menu has its books, read on that menu (history::Solve::books), balanced as with plant off. (Read on the
    // menu the run was given instead, the plant rows' extra hours and inputs are missing and the books missed
    // by 1.0.)
    let mut s = Settings::default();
    s.era.plant = true;
    let e = worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, &s);
    let opts = history::Opts { era: s.era.clone(), ..history::Opts::default() };
    for year in [1850, 1950] {
        let cap = history::capability_with(year, &e.top, &opts.era);
        let before = Before::at_step(&e.m, &e.pr, &cap);
        let carry = Carry::default();
        let cx = EraCtx { year, at_step: false, cap: &cap, d: &e.d, pr: &e.pr, s: &opts.era, before: &before, carry: &carry };
        let ym = era::menu_at(&e.m, &cx);
        let v = history::solve_year(&ym, &e.top, year, &opts);
        assert!(v.books.0 < 1e-9 && v.books.1 < 1e-9, "{year}: books {:?}", v.books);
        assert_eq!(v.books, history::books_recursion(&ym, &v.allowed, &v.p, &v.rent));
        assert!(v.short < 1e-2, "{year}: short {}", v.short);
    }
}
