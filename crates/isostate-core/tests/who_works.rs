//! Who works, by age (docs/rules/who-works.md): nobody is counted twice, the
//! university's students least of all.
//!
//! The run is played under the game's rules as they stand, with the switches
//! of the rules its case depends on set by name: the purse's (`state.enabled`,
//! on the default book) and the university's (`state.university`, founded by
//! the book after the first school act). Its case asks only that the island
//! has students by its last year; island 5 to 1935 under the rules of
//! 4 December 2026 (the people kept by age) has them.
#![allow(non_snake_case)]

use isostate_core::*;

fn params(seed: u64, end_year: i64) -> Params {
    let mut P = default_params();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(end_year);
    P.state.enabled = true;
    P.state.university = true;
    P
}

fn run(P: &Params) -> sim::RunResult {
    sim::run_with(P, Rules::Game.content(), false, true).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn nobody_is_counted_twice() {
    // every year: nobody counted works more than the people of an age; the
    // count's students are the university's
    let r = run(&params(5, 1935));
    let w = &r.state.who_works;
    let mut seen_students = false;
    for v in &w.years {
        for k in 0..4 {
            assert!(v.at_work[k] >= 0.0 && v.at_work[k] <= v.of_age[k], "{}: band {k} {} at work of {}", v.year, v.at_work[k], v.of_age[k]);
        }
        assert!(v.hands <= 0.6 * v.people, "{v:?}");
        seen_students |= v.students > 0.0;
    }
    assert!(seen_students, "no year had students");
    // the last year counted is the one after the run's; the last year's students
    // are the university's of that year
    let students: f64 = r.state.purse.uni.students.iter().sum();
    let last = w.years.last().unwrap();
    assert!(students > 0.0 && (last.students - students).abs() < 1e-6 * students, "{} counted, {} at the university", last.students, students);
    let staff: f64 = r.state.purse.uni.staff.iter().sum();
    assert!(staff > 0.0, "its staff are hired out of the hands");
}
