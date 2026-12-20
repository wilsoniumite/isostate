//! The bench's markets (docs/designs/matter-market.md at v0.6.0): the old rule keeps its numbers, and the textbook
//! rule keeps its books, gives the same run twice to the bit, and takes a cost that is not a number as no
//! price at all.

use isostate_matter::bench::{self, step_programme};
use isostate_matter::bench_market::{self, Smoothing, Start};
use isostate_matter::lp::Problem;

/// A small joint product by hand: a mine on a site of 15 units of ore a year, a smelter that makes a
/// unit of copper and a unit of sulphur from two of ore, an acid works that takes the sulphur, and
/// copper and acid from abroad, dear. 10 of copper and 3 of acid are wanted. Goods: ore, copper,
/// sulphur, acid.
fn joint_case(smelter_hours: f64) -> (Problem, Vec<usize>) {
    let p = Problem {
        cols: vec![vec![(0, 1.0)], vec![(0, -2.0), (1, 1.0), (2, 1.0)], vec![(2, -1.0), (3, 1.0)], vec![(1, 1.0)], vec![(3, 1.0)]],
        site_cols: vec![vec![(0, 1.0)], vec![], vec![], vec![], vec![]],
        cost: vec![1.0, smelter_hours, 0.5, 100.0, 50.0],
        demand: vec![0.0, 10.0, 0.0, 3.0],
        cap: vec![15.0],
    };
    (p, vec![0, 1, 3, 1, 3])
}

fn same_bits(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

/// The old rule on s1-4types at 1900's capability, 40 rounds at the example's defaults (lambda 0.5, no
/// logit, by-products credited). The numbers were printed by `bench size s1-4types --rounds 40 --trace
/// FILE --explain` on main before the textbook rule was written, and must not move. Pinned again on 14
/// December 2026 when the source check corrected chalcopyrite's selenium (minerals.csv, Se 0.00033 to
/// 0.00023 on each sulfur site, USGS PP 1802-Q): rounds 1 to 40 moved in the sixth figure or less. Pinned
/// again on 15 December 2026, when the 1993 grade-tonnage data's types were read again (deposits.toml: the
/// first four types are porphyry copper, volcanogenic massive sulfide, sediment-hosted copper and copper belt,
/// and the first three took new grades): the menu fell from 302 goods to 281, the programme from 136 goods by
/// 393 columns to 124 by 370, and every pinned number moved; the old rule's code did not change, and the old
/// table's binary prints the old pins to the last figure. Pinned again on 20 December 2026, when matter's hand
/// rows were read from sources (the bloomery from Cleere's smelt, the colliers from Devereaux, spinning from
/// Jefferson's trials): the old rule's code did not change; blown rounds fell from 18 to 16 and every pinned
/// number moved, printed by the test itself.
#[test]
fn the_old_rule_keeps_its_numbers() {
    let b = bench::build("s1-4types", &bench::island_world());
    let st = step_programme(&b, "1900", 1.0);
    assert_eq!((st.problem.demand.len(), st.problem.cap.len(), st.problem.cost.len()), (124, 33, 370));
    let sol = &st.solution;
    let mk = bench_market::run(&st.problem, &st.main, &sol.prices, sol.objective, 0.5, 0.0, true, 40);
    assert_eq!(mk.rounds, 40);
    assert_eq!(mk.blown, 16);
    assert_eq!(mk.to_1pct, None);
    // (round, weighted price error, largest price error, hours error), as the trace printed them
    let pinned = [
        (1, 9.917169e-1, 3.532029e2, 6.364004e-1),
        (10, 8.078831e-1, 5.973244e2, 9.992074e-1),
        (20, 9.145416e-1, 1.046687e2, 9.992031e-1),
        (35, 9.557567e-1, 9.557592e-1, 4.280913e18),
        (40, 9.454385e-1, 9.454407e-1, 3.119205e18),
    ];
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-6 * b.abs();
    for (r, w, m, h) in pinned {
        let t = mk.trace[r - 1];
        assert!(near(t.0, w) && near(t.1, m) && near(t.2, h), "round {r}: {t:?}, recorded ({w}, {m}, {h})");
    }
    // the demanded goods' prices at the end, as `--explain` printed them (iron, lead, zinc)
    let name = |k: usize| st.menu.goods[st.goods[k]].name.clone();
    for (good, price) in [("iron", 6.4166e0), ("lead", 1.2009e-2), ("zinc", 3.5964e-3)] {
        let k = (0..st.goods.len()).find(|&k| name(k) == good).unwrap();
        assert!((mk.prices[k] - price).abs() <= 1e-4 * price, "{good}: {} against {price}", mk.prices[k]);
    }
}

/// The textbook rule keeps its books in every round, to 1e-9: for each good, what was made equals what
/// the rows took, plus the final demand met, plus what was thrown away, none of them negative; for each
/// row, its revenue equals its inputs, hours and rents plus its profit or loss. On the hand case from
/// cold and from the programme's answer, and on s1-4types at 1900 from cold, at both smoothings.
#[test]
fn the_textbook_rule_keeps_its_books() {
    let (p, main) = joint_case(1.0);
    let sol = isostate_matter::lp::solve(&p);
    let b = bench::build("s1-4types", &bench::island_world());
    let st = step_programme(&b, "1900", 1.0);
    for sm in [Smoothing::game(), Smoothing::small()] {
        for (pr, mn, start, s) in [(&p, &main, Start::cold(&p), None), (&p, &main, Start::programme(&sol), Some(&sol)),
            (&st.problem, &st.main, Start::cold(&st.problem), Some(&st.solution))] {
            let scale = vec![bench_market::COLD_SCALE; pr.cost.len()];
            let r = bench_market::textbook(pr, mn, &start, &scale, &sm, s, 600);
            assert!(r.books_goods <= 1e-9, "goods' books off by {:e}", r.books_goods);
            assert!(r.books_rows <= 1e-9, "rows' books off by {:e}", r.books_rows);
            assert!(r.least_term >= -1e-9, "a term of the goods' books is negative: {:e}", r.least_term);
        }
    }
}

/// The programme's answer is where the textbook rule rests when its supply scale is the programme's own
/// activity: every running row breaks even, every priced good is made as fast as it is asked for, and
/// every full site's rent is what its row can bid. So both faults are mended: a joint row is paid for all
/// it makes, and a full site's rent is its own row's, not the importer's. (Never a start the bench
/// measures from: there the scale is never the programme's.) On the hand case and on s1-4types at 1900.
#[test]
fn the_programme_is_where_the_textbook_rule_rests() {
    let (p, main) = joint_case(1.0);
    let sol = isostate_matter::lp::solve(&p);
    let b = bench::build("s1-4types", &bench::island_world());
    let st = step_programme(&b, "1900", 1.0);
    for (pr, mn, s) in [(&p, &main, &sol), (&st.problem, &st.main, &st.solution)] {
        for sm in [Smoothing::game(), Smoothing::small(), Smoothing::middle()] {
            let r = bench_market::textbook(pr, mn, &Start::programme(s), &s.x, &sm, Some(s), 120);
            let worst = r.trace.iter().fold(0.0f64, |a, m| a.max(m.price).max(m.hours).max(m.quantity));
            let first = r.trace[0];
            assert!(first.price.max(first.hours).max(first.quantity).max(first.rent) < 1e-12, "{sm:?}: the first month left the answer: {first:?}");
            // (rounding in the programme's duals, a part in 10^12, grows by a part in 10^6 in ten years at
            // the game's speeds, which sit on the edge of their stability: see the module's head)
            assert!(worst < 1e-4, "{sm:?}: the rule left the programme's answer by {worst:e}");
        }
    }
}

/// Two runs of the textbook rule are the same to the bit.
#[test]
fn the_textbook_rule_runs_the_same_twice() {
    let b = bench::build("s1-4types", &bench::island_world());
    let st = step_programme(&b, "1900", 1.0);
    let scale = vec![bench_market::COLD_SCALE; st.problem.cost.len()];
    let run = || bench_market::textbook(&st.problem, &st.main, &Start::cold(&st.problem), &scale, &Smoothing::game(), Some(&st.solution), 400);
    let (a, c) = (run(), run());
    assert_eq!(a.rounds, c.rounds);
    assert!(same_bits(&a.prices, &c.prices) && same_bits(&a.rents, &c.rents) && same_bits(&a.hands, &c.hands) && same_bits(&a.activity, &c.activity));
    let t = |r: &bench_market::Textbook| r.trace.iter().flat_map(|m| [m.price, m.hours, m.quantity, m.joint_value, m.rent]).collect::<Vec<f64>>();
    assert!(same_bits(&t(&a), &t(&c)));
}

/// A cost that is not a number is no price: the row does not run and its good is never free, in the
/// textbook rule and in the old one. The smelter's hours are NaN; copper then comes from abroad only.
#[test]
fn a_nan_cost_is_no_price() {
    let (p, main) = joint_case(f64::NAN);
    let scale = vec![bench_market::COLD_SCALE; p.cost.len()];
    for sm in [Smoothing::game(), Smoothing::small()] {
        let r = bench_market::textbook(&p, &main, &Start::cold(&p), &scale, &sm, None, 600);
        assert_eq!(r.activity[1], 0.0, "the smelter ran");
        assert_eq!(r.hands[1], 0.0, "the smelter has hands");
        assert!(r.prices[1] > bench_market::PRICE_FLOOR && r.prices[1].is_finite(), "copper's price {}", r.prices[1]);
        assert!(r.prices.iter().all(|x| x.is_finite()) && r.activity.iter().all(|x| x.is_finite()));
    }
    // the old rule, measured against made-up prices (the measures read them; the market never sees them)
    let lp_prices = vec![1.0, 100.0, 1.0, 50.0];
    let mk = bench_market::run(&p, &main, &lp_prices, 1000.0, 0.5, 0.0, true, 200);
    assert!(mk.prices[1] > 1e-3 && mk.prices[1].is_finite(), "copper's price under the old rule {}", mk.prices[1]);
}
