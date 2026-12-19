//! Medicine as three ideas (docs/rules/people.md): a town's hazards read
//! what it knows of them and its food, and nothing of the year, so the same
//! knowledge and food give the same hazards in any year and any town; and
//! `R0`, the old way's births, is read with nothing known (the schooled way's
//! answer to the town's deaths, `births::low`).
//!
//! The island is island 7 under the game's rules, played to
//! 1760 with the people played and medicine as ideas. No test leans on its
//! history: each sets the knowledge it reads by hand.
#![allow(non_snake_case)]

use isostate_core::ages;
use isostate_core::*;

fn params() -> Params {
    let mut P = test_params();
    P.seed = 7;
    P.end_year = Some(1770);
    P
}

/// Island 7 played to the start of 1760.
fn island() -> sim::Sim {
    let mut sim = sim::start(&params(), test_content());
    while sim.year < 1760 {
        sim::run_year(&mut sim).unwrap_or_else(|e| panic!("{}: {e}", sim.year));
    }
    sim
}

/// The content's ideas of medicine, by their place.
fn cures(C: &Content) -> Vec<usize> {
    (0..C.NT).filter(|&t| ages::is_cure(C, t)).collect()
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
    // the strengths are read from one chain of life tables (docs/rules/people.md):
    // Farr's healthy districts (49.0), England and Wales 1930-32 (60.3), 1950-52
    // (68.5) and 2017-19 (81.3). A fed, uncrowded town that knows the first k
    // ideas whole lives near the k-th table's life; PROFILE's one shape within
    // each broad group keeps each a year or two under (the gaps are printed).
    let P = params();
    let C = tree::content(&P, test_content()).unwrap();
    let ap = P.ages.clone();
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
    let ap = P.ages.clone();
    let h = |st: &state::State, P: &Params, t: usize| ages::hazards(&ap, P.people.y_still, 4.0, 0.001, &ages::medicine(st, C, P, t));
    // two towns, the same knowledge and food: the same hazards, to the bit
    assert_eq!(h(&st, P, a), h(&st, P, b));
    // other knowledge, other hazards: more known, fewer deaths in every group
    let more = h(&st, P, a);
    for &t in &cures {
        st.know[(a, t)] = 0.0;
    }
    let none = h(&st, P, a);
    assert!(more.iter().zip(&none).all(|(m, n)| m < n), "{more:?} {none:?}");
    // nothing known is no medicine
    assert_eq!(none, ages::hazards(&ap, P.people.y_still, 4.0, 0.001, ages::NOTHING));
}

#[test]
fn the_played_year_reads_what_each_town_knows_and_the_old_ways_births_read_nothing_of_it() {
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
    // R0, the old way's births, is read with nothing known (docs/rules/births.md): in 1760
    // no woman has gone down the ramp, so the births are the same. (The schooled way's
    // answer to the town's deaths, `births::low`; its own tests are in births.rs.)
    let schooled = (0..sim.st.T_max).filter_map(|t| sim.st.ages.cohorts(t)).flat_map(|c| c.each().filter(|&(a, _, n, x)| (15..45).contains(&a) && n > 0.0 && x.school > ages::births::RAMP.0).collect::<Vec<_>>()).count();
    assert_eq!(schooled, 0, "women down the ramp in 1760");
    assert_eq!(k.births, n.births);
}


#[test]
fn in_the_game_each_idea_of_medicine_waits_on_the_ideas_it_waited_on_and_on_no_goods() {
    // the Matter world lays each on its parents (crates/isostate-matter/data/choices.toml,
    // [[idea]]) and history's year (docs/designs/schedule.md), and replaces the tree's thresholds, totals in the
    // thirty goods' units, with none; a parent the content lacked would leave the idea out without a word
    let P = Rules::Game.params();
    let C = tree::content(&P, Rules::Game.content()).unwrap();
    // (each list in the order of its names)
    let want = [("germ_theory", ["gasworks", "sheet_glass"], 1865), ("antibiotics", ["coal_power_station", "germ_theory"], 1935), ("modern_medicine", ["antibiotics", "make_vacuum_tube"], 1962)];
    assert_eq!(cures(&C).len(), want.len(), "the game has every idea of medicine");
    for (name, parents, year) in want {
        let t = C.tech_name.iter().position(|n| n == name).unwrap_or_else(|| panic!("{name} is laid"));
        assert_eq!(C.tech_target[t], year, "{name}: history's year");
        assert!(ages::is_cure(&C, t), "{name} carries its strengths");
        let mut has: Vec<&str> = C.tech_needs[t].iter().map(|&p| C.tech_name[p].as_str()).collect();
        has.sort();
        assert_eq!(has, parents, "{name}'s parents");
        assert!((0..C.G).all(|g| C.tech_disc[(t, g)] == 0.0), "{name} waits on no total of goods");
        assert!(C.tech_uses[t].is_empty(), "{name} waits on no goods in use");
    }
    // and the tests' thirty goods keep the tree's own
    let C = tree::content(&params(), test_content()).unwrap();
    assert!(cures(&C).iter().all(|&t| C.tech_needs[t].is_empty() && (0..C.G).any(|g| C.tech_disc[(t, g)] > 0.0)));
}
