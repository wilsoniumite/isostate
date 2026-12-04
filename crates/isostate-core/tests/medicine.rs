//! Medicine as three ideas (docs/rules/medicine.md), with the people played
//! (`people.played`) and `people.medicine` set by name: the ideas are laid
//! only while the people are played; a town's hazards read what it knows of
//! them and its food, and nothing of the year, so the same knowledge and food
//! give the same hazards in any year and any town; `R0` and so the births are
//! read with nothing known; and the switch can be thrown in a running island.
//!
//! The island is island 7 under the game's rules with six families, played to
//! 1760 with the people played and medicine as ideas. No test leans on its
//! history: each sets the knowledge it reads by hand.
#![allow(non_snake_case)]

use isostate_core::ages::{self, AgesParams};
use isostate_core::*;

fn params(medicine: bool) -> Params {
    let mut P = default_params();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(1770);
    P.people.played = true;
    P.people.medicine = medicine;
    P
}

/// Island 7 played to the start of 1760.
fn island() -> sim::Sim {
    let mut sim = sim::start(&params(true), default_content());
    while sim.year < 1760 {
        sim::run_year(&mut sim).unwrap_or_else(|e| panic!("{}: {e}", sim.year));
    }
    sim
}

/// The content's ideas of medicine, by their place.
fn cures(C: &Content) -> Vec<usize> {
    (0..C.NT).filter(|&t| ages::is_cure(C, t)).collect()
}

#[test]
fn the_ideas_are_laid_only_while_the_people_are_played() {
    let off = tree::content(&default_params(), default_content()).unwrap();
    let mut P = default_params();
    P.people.played = true;
    let on = tree::content(&P, default_content()).unwrap();
    assert!(cures(&off).is_empty(), "the game's content holds an idea of medicine");
    let names: Vec<&str> = cures(&on).iter().map(|&t| on.tech_name[t].as_str()).collect();
    assert_eq!(names, ["germ_theory", "antibiotics", "modern_medicine"]);
    // each found on one good
    for &t in &cures(&on) {
        assert_eq!(on.tech_disc.row(t).iter().filter(|&&x| x > 0.0).count(), 1, "{}", on.tech_name[t]);
    }
    // and nothing else of the content moves: the same goods, methods and other ideas, in the same places
    assert_eq!((on.G, on.M, on.NT), (off.G, off.M, off.NT + 3));
    assert_eq!(on.tech_name[..off.NT], off.tech_name[..]);
    for t in 0..off.NT {
        assert_eq!(on.tech_disc.row(t), off.tech_disc.row(t), "{}", off.tech_name[t]);
    }
}

/// Life at birth of a people at single years of age living at hazards `h`
/// (each year at its fifth's), counted as a life table counts it: its
/// stationary people's deaths a head, less the half year of the year one dies.
fn life(h: &[f64; ages::GROUPS]) -> f64 {
    let n = ages::stationary(h);
    let deaths: f64 = n.iter().enumerate().map(|(a, v)| v * h[(a / ages::WIDTH).min(ages::GROUPS - 1)]).sum();
    1.0 / deaths - 0.5
}

#[test]
fn at_full_food_the_ideas_step_life_near_the_chain_of_tables() {
    // the strengths are read from one chain of life tables (docs/rules/medicine.md):
    // Farr's healthy districts (49.0), England and Wales 1930-32 (60.3), 1950-52
    // (68.5) and 2017-19 (81.3). A fed, uncrowded town that knows the first k
    // ideas whole lives near the k-th table's life; PROFILE's one shape within
    // each broad group keeps each a year or two under (the gaps are printed).
    let P = params(true);
    let C = tree::content(&P, default_content()).unwrap();
    let ap = AgesParams { hazard: ages::READ_HAZARD, food: ages::READ_FOOD, ..P.ages.clone() };
    let full = P.people.y_still * P.ages.food_full;
    let chain = [49.0, 60.25, 68.47, 81.27];
    let cures = cures(&C);
    let mut last = 0.0;
    for (k, table) in chain.iter().enumerate() {
        let known: Vec<([f64; 3], f64)> = cures[..k].iter().map(|&t| (C.tech_medicine[t], 1.0)).collect();
        let l = life(&ages::hazards(&ap, P.people.y_still, full, 0.0, &known));
        println!("{k} known: life {l:.2}, the table's {table:.2}, gap {:+.2}", l - table);
        assert!((l - table).abs() < 2.0 && l > last, "{k} known: life {l}, the table's {table}");
        last = l;
    }
}

#[test]
fn the_same_knowledge_and_food_give_the_same_hazards() {
    let sim = island();
    let (C, P) = (&sim.content, &sim.params);
    let mut st = sim.st.clone();
    let act: Vec<usize> = (0..st.T_max).filter(|&t| st.town_active[t]).collect();
    let (a, b) = (act[0], act[act.len() - 1]);
    assert_ne!(a, b);
    let cures = cures(C);
    for (k, &t) in cures.iter().enumerate() {
        st.know[(a, t)] = 0.3 * (k + 1) as f64;
        st.know[(b, t)] = 0.3 * (k + 1) as f64;
    }
    let ap = AgesParams { hazard: ages::READ_HAZARD, food: ages::READ_FOOD, ..P.ages.clone() };
    let h = |st: &state::State, P: &Params, t: usize, year: i64| ages::hazards(&ap, P.people.y_still, 4.0, 0.001, &ages::medicine(st, C, P, t, year));
    // two towns, a lifetime apart, the same knowledge and food: the same hazards, to the bit
    assert_eq!(h(&st, P, a, 1760), h(&st, P, b, 2040));
    // where the calendar's medicine was read, the year moved them
    let calendar = params(false);
    assert_ne!(h(&st, &calendar, a, 1760), h(&st, &calendar, b, 2040));
    // other knowledge, other hazards: more known, fewer deaths in every group
    let more = h(&st, P, a, 1760);
    for &t in &cures {
        st.know[(a, t)] = 0.0;
    }
    let none = h(&st, P, a, 2040);
    assert!(more.iter().zip(&none).all(|(m, n)| m < n), "{more:?} {none:?}");
    // nothing known is no medicine, whatever the year: the calendar is read nowhere
    assert_eq!(none, ages::hazards(&ap, P.people.y_still, 4.0, 0.001, ages::NOTHING));
}

#[test]
fn the_played_year_reads_what_each_town_knows_and_births_read_nothing_of_it() {
    // the year's step on two copies of the island, at four times its incomes so that
    // food is near full: on one every town knows the three ideas whole, on the other none
    let sim = island();
    let (C, P) = (&sim.content, &sim.params);
    let y: Vec<f64> = sim.st.y_ratio.iter().map(|v| 4.0 * v).collect();
    let (mut known, mut none) = (sim.st.clone(), sim.st.clone());
    for t in 0..known.T_max {
        for &k in &cures(C) {
            known.know[(t, k)] = 1.0;
            none.know[(t, k)] = 0.0;
        }
    }
    ages::year(&mut known, C, P, &y, sim.year);
    ages::year(&mut none, C, P, &y, sim.year);
    let (k, n) = (known.ages.now.clone().unwrap(), none.ages.now.clone().unwrap());
    let dead = |s: &ages::YearSums| s.deaths.iter().sum::<f64>();
    assert!(dead(&k) < 0.9 * dead(&n), "known {} dead, none {}", dead(&k), dead(&n));
    // R0, and so the births, are read with nothing known (docs/rules/births.md)
    assert_eq!(k.births, n.births);
}

#[test]
fn medicine_can_be_thrown_in_a_running_island() {
    assert!(!edits::fixed_at_start("people.medicine"));
    let mut sim = island();
    sim.params.people.medicine = false;
    sim::run_year(&mut sim).unwrap_or_else(|e| panic!("thrown off, {}: {e}", sim.year));
    sim.params.people.medicine = true;
    sim::run_year(&mut sim).unwrap_or_else(|e| panic!("thrown on, {}: {e}", sim.year));
    assert!(sim.st.pop.iter().all(|p| p.is_finite()));
}
