//! The people kept by town and age (docs/rules/played.md): a town's people
//! are the sum of its rows, exactly, in every town at the start and at every
//! year's end of a run to 1900, from both starts, and no month's money check
//! fails on the way; an edit by hand scales every age; and with the game's
//! people off (`people.enabled`) no rows are kept.
//!
//! The runs are played on island 7 under the game's rules with six families.
//! They lean on no island's history: whatever the island does, its people
//! must be its rows' sum.
#![allow(non_snake_case)]

use isostate_core::edits::{self, Edit};
use isostate_core::*;

fn params(start: &str, people: bool, end_year: i64) -> Params {
    let mut P = default_params();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(end_year);
    landfall::set_start(&mut P, start).unwrap();
    P.people.enabled = people;
    P
}

/// Every town's people against its rows' sum, to the bit.
fn the_people_are_the_rows(sim: &sim::Sim, when: &str) {
    let st = &sim.st;
    assert_eq!(st.ages.len(), st.T_max, "{when}: a row for every town");
    for t in 0..st.T_max {
        assert_eq!(st.pop[t].to_bits(), st.ages.people(t).to_bits(), "{when}: town {t} has {} people and {} in its rows", st.pop[t], st.ages.people(t));
    }
}

fn the_rows_make_the_people_to_1900(start: &str) {
    let mut sim = sim::start(&params(start, true, 1900), default_content());
    the_people_are_the_rows(&sim, "after the warm-up");
    assert_eq!(sim.st.ages.cohorts(0).unwrap().width(), 1, "single years");
    let mut years = 0;
    while sim.year <= sim.end_year {
        sim::run_year(&mut sim).unwrap_or_else(|e| panic!("{start}, {}: {e}", sim.year));
        the_people_are_the_rows(&sim, &format!("{start}, the end of {}", sim.year - 1));
        years += 1;
    }
    assert_eq!(years, 151);
    let st = &sim.st;
    let island: f64 = (0..st.T_max).map(|t| st.pop[t]).sum();
    assert!(island > 0.0, "{start}: {island} people");
    // the year's figures are kept one a year
    assert_eq!(st.ages.years.len(), 151);
    // every age holds people from the first year on both starts, so life at birth is read in
    // every year, and is a life (docs/rules/ages.md, "Life at birth")
    for v in &st.ages.years {
        assert!(v.groups.iter().all(|&n| n > 0.0) && v.life > 20.0 && v.life < 90.0, "{start}, {}: life {}", v.year, v.life);
    }
}

#[test]
fn the_people_are_the_rows_sum_every_year_to_1900_on_the_settled_island() {
    the_rows_make_the_people_to_1900("settled");
}

#[test]
fn the_people_are_the_rows_sum_every_year_to_1900_from_landfall() {
    the_rows_make_the_people_to_1900("landfall");
}

#[test]
fn the_rows_are_made_before_the_warm_up() {
    // made where the people are first set: a stationary people at a bare
    // living on both starts (docs/rules/landfall.md, "Their ages, with the
    // people played"), landfall's carrying the schooling a living abroad buys
    let mut P = params("settled", true, 1750);
    let (st, _) = sim::init_state(&P, &default_content());
    assert_eq!(st.ages.len(), st.T_max);
    for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
        assert_eq!(st.pop[t].to_bits(), st.ages.people(t).to_bits());
        let r = st.ages.row(t).unwrap();
        // fewer in each older fifth, from five on (the first fifth's hazards are the heaviest)
        for f in 1..ages::GROUPS - 2 {
            assert!(r[f + 1] < r[f], "town {t}, fifth {f}: {r:?}");
        }
    }
    let settled = st.ages.row((0..st.T_max).find(|&t| st.town_active[t]).unwrap()).unwrap();
    let settled_n: f64 = settled.iter().sum();
    landfall::set_start(&mut P, "landfall").unwrap();
    let (st, _) = sim::init_state(&P, &default_content());
    let t = (0..st.T_max).find(|&t| st.town_active[t]).unwrap();
    let r = st.ages.row(t).unwrap();
    for f in 0..ages::GROUPS {
        assert!((r[f] / st.pop[t] - settled[f] / settled_n).abs() < 1e-12, "fifth {f}: {r:?}");
    }
    // nobody's age group is empty, so life at birth can be read from the first year
    assert!(r.iter().all(|&v| v > 0.0), "{r:?}");
    let c = st.ages.cohorts(t).unwrap();
    let abroad = ages::births::school_line(immigration::abroad(&P, 1750));
    for (age, _, _, carried) in c.each() {
        assert_eq!(carried.school, if age >= ages::SCHOOLED_AT { abroad } else { 0.0 }, "age {age}");
    }
    // with the game's people off, no rows are kept, before the warm-up or after it
    let off = params("settled", false, 1750);
    let (st, _) = sim::init_state(&off, &default_content());
    assert!(st.ages.is_empty());
    let sim = sim::start(&off, default_content());
    assert!(sim.st.ages.is_empty());
}

#[test]
fn an_edit_by_hand_scales_every_age() {
    let mut sim = sim::start(&params("settled", true, 1760), default_content());
    for _ in 0..3 {
        sim::run_year(&mut sim).unwrap();
    }
    let t = (0..sim.st.T_max).filter(|&t| sim.st.town_active[t]).max_by(|&a, &b| sim.st.pop[a].total_cmp(&sim.st.pop[b])).unwrap();
    let before = sim.st.ages.row(t).unwrap();
    edits::carry_out(&mut sim, &Edit::People { town: t, factor: 0.5 }).unwrap();
    let after = sim.st.ages.row(t).unwrap();
    for f in 0..ages::GROUPS {
        assert!((after[f] - 0.5 * before[f]).abs() <= 1e-9 * before[f], "fifth {f}");
    }
    the_people_are_the_rows(&sim, "after the edit");
    sim::run_year(&mut sim).unwrap();
    the_people_are_the_rows(&sim, "a year after the edit");
}

#[test]
fn the_rows_are_taken_up_when_the_people_are_thrown_on_in_a_running_island() {
    // begun with the game's people off, no rows are kept; thrown on at a year's turn,
    // every town is given the stationary shape at a bare living, and from then on its
    // people are its rows (docs/rules/played.md, "Thrown in a running island")
    let mut sim = sim::start(&params("settled", false, 1770), default_content());
    for _ in 0..3 {
        sim::run_year(&mut sim).unwrap();
    }
    assert!(sim.st.ages.is_empty());
    sim.params.people.enabled = true;
    for _ in 0..3 {
        sim::run_year(&mut sim).unwrap_or_else(|e| panic!("thrown on, {}: {e}", sim.year));
        the_people_are_the_rows(&sim, &format!("thrown on, the end of {}", sim.year - 1));
    }
    // thrown off, the port's rule moves the people and leaves the rows; thrown on again,
    // every age is scaled to the people the port's rule left
    sim.params.people.enabled = false;
    sim::run_year(&mut sim).unwrap();
    sim.params.people.enabled = true;
    sim::run_year(&mut sim).unwrap_or_else(|e| panic!("thrown on again, {}: {e}", sim.year));
    the_people_are_the_rows(&sim, "thrown on again");
}
