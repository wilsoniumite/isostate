//! The probe of joint products (docs/designs/matter-probe.md): each case's programme gives the answer
//! its module states, a short run of each case under both arms and both readings keeps the books to
//! 1e-9 in every month, and two runs are the same to the bit.

use isostate_matter::bench_cases;
use isostate_matter::bench_core::{self as core, Arm, Capacity, Flow, Settings};

#[test]
fn each_programme_gives_its_stated_answer() {
    for c in bench_cases::all() {
        bench_cases::check(&c).unwrap_or_else(|e| panic!("{e}"));
    }
}

#[test]
fn the_books_close_in_every_month() {
    for c in bench_cases::all() {
        let lp = bench_cases::check(&c).unwrap();
        let sh = core::Shape::of(&c.problem, &c.main);
        for cap in [Capacity::Demand(core::GROW_USE), Capacity::Demand(1.0), Capacity::Twice] {
            let k = core::capacity(&c.problem, &sh, cap, &lp.x);
            for arm in [Arm::A, Arm::B] {
                for flow in [Flow::Today, Flow::Offered] {
                    let s = Settings { months: 60, ..Settings::new(arm, flow) };
                    let r = core::run(&c.problem, &c.main, &c.loss, &k, &s);
                    assert_eq!(r.months.len(), 61);
                    for (t, m) in r.months.iter().enumerate().skip(1) {
                        assert!(m.books <= 1e-9, "{} {cap:?} {arm:?} {flow:?}: the books are out by {} in month {t}", c.name, m.books);
                        for g in 0..c.goods.len() {
                            let gap = m.made[g] - (m.sold[g] + m.thrown[g] + m.lost[g] + (m.stock[g] - r.months[t - 1].stock[g]));
                            assert!(gap.abs() <= 1e-9, "{} {arm:?} {flow:?}: {} out by {gap} in month {t}", c.name, c.goods[g]);
                            assert!(m.price[g] > 0.0 && m.price[g].is_finite());
                        }
                        // arm A throws nothing away
                        if arm == Arm::A {
                            assert!(m.thrown.iter().all(|&x| x == 0.0));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn two_runs_are_bit_identical() {
    for c in bench_cases::all() {
        let lp = bench_cases::check(&c).unwrap();
        let sh = core::Shape::of(&c.problem, &c.main);
        let k = core::capacity(&c.problem, &sh, Capacity::Demand(core::GROW_USE), &lp.x);
        for arm in [Arm::A, Arm::B] {
            let s = Settings { months: 120, ..Settings::new(arm, Flow::Offered) };
            let a = core::run(&c.problem, &c.main, &c.loss, &k, &s);
            let b = core::run(&c.problem, &c.main, &c.loss, &k, &s);
            let bits = |r: &core::Run| -> Vec<u64> { r.months.iter().flat_map(|m| m.price.iter().chain(&m.stock).chain(&m.q).chain(&m.hours).chain(&m.rent).chain(&m.thrown).map(|x| x.to_bits())).collect() };
            assert_eq!(bits(&a), bits(&b), "{} {arm:?}: two runs differ", c.name);
        }
    }
}

#[test]
fn the_rule_copies_the_core() {
    // a stock of nothing and a crumb are no glut; four months of sales take all, eight nothing
    assert_eq!(core::take_from(0.0, 1.0, 10.0), 1.0);
    assert_eq!(core::take_from(0.05, 0.0, 10.0), 1.0);
    assert_eq!(core::take_at(4.0, 1.0), 1.0);
    assert_eq!(core::take_at(6.0, 1.0), 0.5);
    assert_eq!(core::take_at(8.0, 1.0), 0.0);
    // the gap is one on bare shelves, nought at two months, toward minus one beyond
    assert_eq!(core::price_gap(0.0, 1.0), 1.0);
    assert_eq!(core::price_gap(2.0, 1.0), 0.0);
    assert_eq!(core::price_gap(4.0, 1.0), -0.5);
    // a works runs at half its capacity at a margin of 0.03, and the held margin inverts the use
    assert!((core::sigmoid((0.03 - core::TARGET_MARGIN) / core::BAND) - 0.5).abs() < 1e-15);
    for u in [0.1, 0.3, 0.5, 0.65, 0.9] {
        assert!((core::sigmoid((core::held_margin(u) - core::TARGET_MARGIN) / core::BAND) - u).abs() < 1e-12);
    }
    // a price moves at most 0.12 in logs a month, and never below its floor
    let (mut a, mut p) = (1.0, 1.0);
    core::mark(&mut a, &mut p, 1.0, 1.0, 0.05, 40.0, 0.0);
    assert!((p - 0.12f64.exp()).abs() < 1e-12 && (a - 0.11f64.exp()).abs() < 1e-12);
    let (mut a, mut p) = (0.051, 0.051);
    core::mark(&mut a, &mut p, -1.0, -1.0, 0.05, 40.0, 0.0);
    assert_eq!((a, p), (0.05, 0.05));
    // the whole-cost price of the refinery's petrol is its whole cost over its share
    let c = bench_cases::refinery();
    let base = core::whole_cost(&c.problem);
    assert!((base[1] - 1.5 / 0.45).abs() < 1e-12 && (base[2] - 5.0).abs() < 1e-12);
}
