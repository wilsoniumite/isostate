//! The bench's markets (docs/designs/matter-market.md): the old rule keeps its numbers, and the textbook
//! rule keeps its books, gives the same run twice to the bit, and takes a cost that is not a number as no
//! price at all.

use isostate_matter::bench::{self, step_programme};
use isostate_matter::bench_market;

/// The old rule on s1-4types at 1900's capability, 40 rounds at the example's defaults (lambda 0.5, no
/// logit, by-products credited). The numbers were printed by `bench size s1-4types --rounds 40 --trace
/// FILE --explain` on main before the textbook rule was written, and must not move.
#[test]
fn the_old_rule_keeps_its_numbers() {
    let b = bench::build("s1-4types", &bench::island_world());
    let st = step_programme(&b, "1900", 1.0);
    assert_eq!((st.problem.demand.len(), st.problem.cap.len(), st.problem.cost.len()), (136, 33, 390));
    let sol = &st.solution;
    let mk = bench_market::run(&st.problem, &st.main, &sol.prices, sol.objective, 0.5, 0.0, true, 40);
    assert_eq!(mk.rounds, 40);
    assert_eq!(mk.blown, 18);
    assert_eq!(mk.to_1pct, None);
    // (round, weighted price error, largest price error, hours error), as the trace printed them
    let pinned = [
        (1, 9.653780e-1, 1.228618e2, 3.422196e-1),
        (10, 8.224558e-1, 8.276613e2, 9.993451e-1),
        (20, 9.865537e-1, 2.297090e2, 9.854456e-1),
        (35, 9.845403e-1, 9.845500e-1, 6.636305e18),
        (40, 9.958692e-1, 9.958783e-1, 8.186534e18),
    ];
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-6 * b.abs();
    for (r, w, m, h) in pinned {
        let t = mk.trace[r - 1];
        assert!(near(t.0, w) && near(t.1, m) && near(t.2, h), "round {r}: {t:?}, recorded ({w}, {m}, {h})");
    }
    // the demanded goods' prices at the end, as `--explain` printed them (iron, lead, zinc)
    let name = |k: usize| st.menu.goods[st.goods[k]].name.clone();
    for (good, price) in [("iron", 1.1772e-1), ("lead", 1.0615e-2), ("zinc", 3.5763e-3)] {
        let k = (0..st.goods.len()).find(|&k| name(k) == good).unwrap();
        assert!((mk.prices[k] - price).abs() <= 1e-4 * price, "{good}: {} against {price}", mk.prices[k]);
    }
}
