//! Entry's sparse weighing (src/entry.rs, docs/rules/works.md) chooses what
//! the full weighing chooses, to the bit. With the check on, every entry of a
//! run weighs each town's methods both ways, on copies of the firms' random
//! stream, and the run stops where the two differ: in a proposal, in any
//! method's return on any site, in a method the bound passed over that the
//! full weighing would have proposed, or in where the stream is left. A short
//! game on the small content (`test_params()`) from each start; any rule that
//! changes its history changes only which cases the check meets, never what
//! it holds. Every method of the small content has a share of its labour in
//! the tasks' classes, which the bound leaves to the full weighing, so every
//! other method's shares are taken away, as for a method the tasks' file does
//! not name (in the game's content some are not), so that the check meets the
//! bound and the full weighing of the tasks' methods alike.
#![allow(non_snake_case)]

use isostate_core::*;

fn checked(start: &str, end_year: i64) -> entry::Counts {
    let mut P = test_params();
    landfall::set_start(&mut P, start).unwrap();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(end_year);
    entry::set_check(true);
    let _ = entry::take_counts();
    let mut C = test_content();
    for (m, shares) in C.tasks.method.iter_mut().enumerate() {
        if m % 2 == 0 {
            *shares = Default::default();
        }
    }
    sim::run_with(&P, C, false, true).expect("the run finishes");
    entry::set_check(false);
    entry::take_counts()
}

#[test]
fn the_sparse_weighing_chooses_what_the_full_one_chooses() {
    let mut bounded = 0;
    for (start, end) in [("settled", 1760), ("landfall", 1770)] {
        let c = checked(start, end);
        assert!(c.weighed > 0 && c.proposed > 0, "{start}: {c:?}");
        assert_eq!(c.drawn, c.bounded + c.no_room + c.weighed, "{start}: {c:?}");
        bounded += c.bounded;
    }
    assert!(bounded > 0, "the bound passed nothing over, so the check did not meet it");
}
