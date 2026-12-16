//! Entry's sparse weighing (src/entry.rs, docs/rules/entry.md) chooses what
//! the full weighing chooses, to the bit. With the check on, every entry of a
//! run weighs each town's methods both ways, on copies of the firms' random
//! stream, and the run stops where the two differ: in a proposal, in any
//! method's return on any site, in a method the bound passed over that the
//! full weighing would have proposed, or in where the stream is left. These
//! runs play the game's rules as they stand (`default_params()`), with six
//! families, from both starts; any rule that changes their history changes
//! only which cases the check meets, never what it holds. Under the game's
//! rules every method of today's content has a share of its labour in the
//! tasks' classes, which the bound leaves to the full weighing, so one run
//! plays with the tasks' rule off (`tasks.enabled`) to meet the bound.
#![allow(non_snake_case)]

use isostate_core::*;

fn checked_run(start: &str, seed: u64, end_year: i64, tasks: bool) -> entry::Counts {
    checked_recipes(start, seed, end_year, tasks, false)
}

fn checked_recipes(start: &str, seed: u64, end_year: i64, tasks: bool, fixed: bool) -> entry::Counts {
    let mut P = default_params();
    P.tasks.enabled = tasks;
    landfall::set_start(&mut P, start).unwrap();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(end_year);
    entry::set_check(true);
    let _ = entry::take_counts();
    let mut C = default_content();
    if fixed {
        C = tree::content(&P, C).unwrap();
        C.m_fixed_inputs.fill(true);
    }
    sim::run_with(&P, C, false, true).expect("the run finishes");
    entry::set_check(false);
    entry::take_counts()
}

#[test]
fn the_bound_holds_when_no_site_can_save_on_materials() {
    let c = checked_recipes("landfall", 17, 1790, false, true);
    assert!(c.bounded > 0 && c.weighed > 0 && c.proposed > 0, "{c:?}");
    assert_eq!(c.drawn, c.bounded + c.no_room + c.weighed, "{c:?}");
}

#[test]
fn the_sparse_weighing_chooses_what_the_full_one_does_settled() {
    let c = checked_run("settled", 7, 1850, true);
    // the check met methods weighed site by site, and proposed
    assert!(c.weighed > 0 && c.proposed > 0, "{c:?}");
    assert_eq!(c.drawn, c.bounded + c.no_room + c.weighed, "{c:?}");
}

#[test]
fn the_sparse_weighing_chooses_what_the_full_one_does_landfall() {
    let c = checked_run("landfall", 17, 1900, true);
    assert!(c.weighed > 0 && c.proposed > 0, "{c:?}");
    assert_eq!(c.drawn, c.bounded + c.no_room + c.weighed, "{c:?}");
}

#[test]
fn the_bound_passes_over_only_what_the_full_weighing_refuses() {
    // the tasks' rule off: the bound weighs today's methods
    let c = checked_run("landfall", 17, 1850, false);
    // the check met methods passed over by the bound as well
    assert!(c.bounded > 0 && c.weighed > 0 && c.proposed > 0, "{c:?}");
    assert_eq!(c.drawn, c.bounded + c.no_room + c.weighed, "{c:?}");
}
