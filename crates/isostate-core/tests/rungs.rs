//! The rungs of the machines for tasks (step 4, stage 3; docs/rules/tasks.md,
//! "Rungs"): born asleep behind `tasks.rungs`.
//!
//! Off, the game is main's: the switch is left out of params.json, the rungs'
//! ideas are not laid (so `tree.causes` alone lays what stage 1 laid), and the
//! golden hashes (tests/golden_game.rs) hold. On, a use's quality is kept town
//! by town, its ladder (`[[use]]`'s `rungs`, data/tasks.toml) summed on the
//! town's know of each rung's idea (`ladder::ceiling`), and no use's `pace` or
//! `cap` is read. Every case here is played under the game's rules with
//! `tree.causes` set by name, since the switch is refused without it.
#![allow(non_snake_case)]

use isostate_core::ladder::{self, Known};
use isostate_core::sim::{self, Sim};
use isostate_core::*;

/// The rungs' 31 ideas of their own (their first rungs ride on each use's
/// own idea, laid by `tree.causes`; the pit's two machines' first ideas are
/// rung ideas too, docs/designs/pit-machines.md, laid only with the switch).
const RUNG_IDEAS: [&str; 31] = [
    "unit_drive", "fork_lift", "thyristor_drive", "tractor_tyres", "three_point_hitch", "four_wheel_drive", "satellite_steering", "face_conveyor", "power_loader", "powered_supports",
    "pit_haulage", "pit_minding", "self_propelled_combine", "corn_head", "rotary_combine", "punched_cards", "electric_typewriter", "desk_computer", "web", "rented_computing", "reasoning_models", "lean_line", "cnc",
    "flexible_cell", "cheaper_robot", "cobot", "pneumatic_tyre", "diesel_lorry", "articulated_lorry", "container", "routed_lorry",
];

/// The game's rules with `tree.causes` and `tasks.rungs` as given.
fn params(causes: bool, rungs: bool) -> Params {
    let mut P = default_params();
    P.tree.causes = causes;
    P.tasks.rungs = rungs;
    P
}

fn idea(C: &Content, name: &str) -> usize {
    C.tech_name.iter().position(|n| n == name).unwrap_or_else(|| panic!("no idea {name}"))
}

fn use_of(C: &Content, name: &str) -> usize {
    C.tasks.uses.iter().position(|u| u.name == name).unwrap_or_else(|| panic!("no use {name}"))
}

/// January 1750 on island 3 with six families, to 1760, under `params`.
fn at_start(causes: bool, rungs: bool) -> Sim {
    let mut P = params(causes, rungs);
    P.seed = 3;
    P.n_families = 6;
    P.end_year = Some(1760);
    sim::start(&P, default_content())
}

#[test]
fn off_the_switch_is_not_written_and_its_ideas_are_not_laid() {
    let P = default_params();
    assert!(P.tasks.enabled && !P.tasks.rungs);
    let json = serde_json::to_string(&P.tasks).unwrap();
    assert!(!json.contains("rungs"), "params.json names the sleeping switch");
    // causes alone lays what stage 1 laid: none of the rungs' ideas, no parents, no ladder
    for causes in [false, true] {
        let C = tree::content(&params(causes, false), default_content()).unwrap();
        assert!(!C.rungs);
        for n in RUNG_IDEAS {
            assert!(!C.tech_name.iter().any(|x| x == n), "{n} is laid with the switch off (causes {causes})");
        }
        assert!(C.tech_needs.iter().all(|v| v.is_empty()), "an idea has parents with the switch off");
        assert!(C.tasks.uses.iter().all(|u| u.rungs.is_empty()), "a use has a ladder with the switch off");
    }
    // and a run with it off keeps no quality by town
    let mut s = at_start(true, false);
    sim::run_year(&mut s).expect("money conserved");
    assert!(s.st.tasks.town_quality.is_empty());
}

#[test]
fn on_the_rungs_are_laid_with_their_parents_and_every_use_has_its_ladder() {
    let off = tree::content(&params(true, false), default_content()).unwrap();
    let C = tree::content(&params(true, true), default_content()).unwrap();
    assert!(C.rungs && C.causes);
    // the ideas of causes as they were, and the rungs' after them
    assert_eq!(&C.tech_name[..off.NT], &off.tech_name[..]);
    assert_eq!(C.NT, off.NT + RUNG_IDEAS.len());
    for n in RUNG_IDEAS {
        let t = idea(&C, n);
        assert!(C.tech_disc.row(t).iter().all(|&x| x == 0.0), "{n} has goods to wait on");
        assert!(abroad::history().idea.contains_key(n), "{n} has no year in history's table");
        assert_eq!(C.tech_target[t], abroad::history().idea[n], "{n}: the content's year is not history's");
    }
    let needs = |n: &str| -> Vec<String> { C.tech_needs[idea(&C, n)].iter().map(|&p| C.tech_name[p].clone()).collect() };
    assert_eq!(needs("routed_lorry"), ["articulated_lorry", "desk_computer"]);
    assert_eq!(needs("power_loader"), ["cutter", "face_conveyor"]);
    // a rung the page names no parent for waits on its own machine's idea
    assert_eq!(needs("container"), ["motor_vehicle"]);
    // every use's ladder: its first rung its own idea, its last the page's top
    let top = [("hoist", 1.0), ("electric_drive", 3.2), ("tractor", 4.6), ("cutter", 2.88), ("combine", 5.0), ("office_machines", 1.7), ("office_computing", 70.0), ("models", 30.0), ("moving_line", 2.7), ("automatic_machine", 5.0), ("robot", 8.0), ("lights_out_line", 1.0), ("lorry", 19.0), ("pit_haulage", 1.0), ("pit_minding", 1.0)];
    for (name, last) in top {
        let us = &C.tasks.uses[use_of(&C, name)];
        assert_eq!(us.rungs.first().map(|r| r.known), us.idea.map(Known::Idea), "{name}'s first rung is not its idea");
        assert_eq!(us.rungs.last().map(|r| r.ceiling), Some(last), "{name}");
        assert!(us.rungs.iter().all(|r| matches!(r.known, Known::Idea(_)) && !r.source.is_empty()), "{name}: a rung with no idea or no source");
    }
    assert_eq!(C.tasks.uses.iter().map(|u| u.rungs.len()).sum::<usize>(), 44);
    // the rungs are sought as their machines are: the tending machines' only with tending on
    let P = params(true, true);
    assert!(tasks::idea_sought(&C, &P, idea(&C, "pneumatic_tyre")));
    assert!(!tasks::idea_sought(&C, &P, idea(&C, "lean_line")));
}

/// A rung whose idea the content lacks is left out of its ladder, and so is
/// an idea whose parent it lacks, with its rung.
#[test]
fn a_rung_the_content_lacks_is_left_out() {
    let mut P = params(true, true);
    P.tree.leave_out = vec!["pneumatic_tyre".to_string()];
    let C = tree::content(&P, default_content()).unwrap();
    assert!(!C.tech_name.iter().any(|n| n == "pneumatic_tyre" || n == "tractor_tyres"));
    let ceilings = |name: &str| C.tasks.uses[use_of(&C, name)].rungs.iter().map(|r| r.ceiling).collect::<Vec<_>>();
    assert_eq!(ceilings("lorry"), [1.5, 6.3, 8.3, 12.3, 19.0]);
    assert_eq!(ceilings("tractor"), [1.3, 2.5, 4.5, 4.6]);
}

/// On, a use's `pace` and `cap` move nothing: two years with every use found
/// from the start, at a pace of 0 and of 1 and any cap, give the same prices,
/// wages and costs a unit, where off they do not.
#[test]
fn on_no_pace_and_no_cap_is_read() {
    let play = |rungs: bool, pace: f64, cap: f64| -> Sim {
        let mut s = at_start(true, rungs);
        let nu = s.content.tasks.uses.len();
        s.st.tasks.found = vec![1750; nu];
        s.st.tasks.quality = vec![1.0; nu];
        for u in &mut s.content.tasks.uses {
            u.pace = pace;
            u.cap = cap;
        }
        for _ in 0..2 {
            sim::run_year(&mut s).expect("money conserved");
        }
        s
    };
    for rungs in [true, false] {
        let a = play(rungs, 0.0, 1.0);
        for (pace, cap) in [(1.0, 1000.0), (0.5, 3.0)] {
            let b = play(rungs, pace, cap);
            let costs = |s: &Sim| format!("{:?}", s.st.tasks.cost);
            let same = a.st.price == b.st.price && a.st.wage == b.st.wage && costs(&a) == costs(&b);
            assert_eq!(same, rungs, "rungs {rungs}: pace {pace}, cap {cap}");
        }
    }
}

/// A town that knows no rung has a quality of 1, and one that knows every
/// rung in full has its ladder's last ceiling; in between the sum eases
/// each rung in.
#[test]
fn a_towns_quality_climbs_its_ladder_with_its_know() {
    let mut s = at_start(true, true);
    let nu = s.content.tasks.uses.len();
    s.st.tasks.found = vec![1750; nu];
    let town = (0..s.st.T_max).find(|&t| s.st.town_active[t]).expect("a town");
    let set = |s: &mut Sim, k: f64| {
        let C = &s.content;
        for us in &C.tasks.uses {
            for r in &us.rungs {
                if let Known::Idea(i) = r.known {
                    s.st.know[(town, i)] = k;
                }
            }
        }
        tasks::close_year(&mut s.st, &s.content, &s.params, 1750);
    };
    // (the record keeps a use only where its switch is on: the tending machines' is off)
    let kept = |s: &Sim, u: usize| s.content.tasks.uses[u].allowed(&s.params);
    set(&mut s, 0.0);
    for u in 0..nu {
        assert_eq!(tasks::quality_in(&s.st, &s.params, town, u), 1.0, "{}", s.content.tasks.uses[u].name);
        if kept(&s, u) {
            assert_eq!(record::use_known(&s.st, &s.content, &s.params, town, u), (0, 1.0), "{}", s.content.tasks.uses[u].name);
        }
    }
    set(&mut s, 1.0);
    for u in 0..nu {
        let us = &s.content.tasks.uses[u];
        let last = us.rungs.last().map_or(1.0, |r| r.ceiling);
        assert!((tasks::quality_in(&s.st, &s.params, town, u) - last).abs() < 1e-12, "{}", us.name);
        if kept(&s, u) {
            assert_eq!(record::use_known(&s.st, &s.content, &s.params, town, u), (us.rungs.len() as u8, last as f32), "{}", us.name);
        }
    }
    // the lorry with its first two rungs known: 1.5, then 2.5
    let lorry = use_of(&s.content, "lorry");
    set(&mut s, 0.0);
    let (a, b) = (idea(&s.content, "motor_vehicle"), idea(&s.content, "pneumatic_tyre"));
    s.st.know[(town, a)] = 1.0;
    s.st.know[(town, b)] = 0.5;
    tasks::close_year(&mut s.st, &s.content, &s.params, 1751);
    assert!((tasks::quality_in(&s.st, &s.params, town, lorry) - 2.0).abs() < 1e-12);
    // and the island's one quality is not moved by the years
    assert!(s.st.tasks.quality.iter().all(|&q| q == 1.0));
}

/// While know rises, rung by rung in any order, no use's quality ever falls.
#[test]
fn quality_never_falls_while_know_rises() {
    let C = tree::content(&params(true, true), default_content()).unwrap();
    let steps: Vec<f64> = (0..=10).map(|i| i as f64 / 10.0).collect();
    for us in &C.tasks.uses {
        let n = us.rungs.len();
        // each rung's know rising alone, with every other rung at each level
        for j in 0..n {
            for &other in &steps {
                let at = |x: f64| ladder::ceiling(&us.rungs, |i| if us.rungs[j].known == Known::Idea(i) { x } else { other });
                for w in steps.windows(2) {
                    assert!(at(w[1]) >= at(w[0]), "{}: quality fell as rung {} was learnt", us.name, j + 1);
                }
            }
        }
    }
}

#[test]
fn the_switch_is_refused_without_the_rule_or_causes_and_with_the_freeze() {
    let refused = |P: Params, word: &str| {
        let e = P.check().unwrap_err();
        assert!(e.contains(word), "{e}");
    };
    let mut P = params(true, true);
    P.tasks.enabled = false;
    refused(P, "tasks.enabled");
    refused(params(false, true), "tree.causes");
    let mut P = params(true, true);
    P.tasks.freeze_from = Some(1960);
    refused(P, "freeze_from");
    let e = default_params().with_json_overrides(r#"{"tasks": {"rungs": true}}"#).unwrap_err();
    assert!(e.contains("tree.causes"), "{e}");
    // and taken otherwise, and written while on
    let P = default_params().with_json_overrides(r#"{"tree": {"causes": true}, "tasks": {"rungs": true}}"#).unwrap();
    assert!(P.tasks.rungs);
    assert!(serde_json::to_string(&P.tasks).unwrap().contains("\"rungs\":true"));
    // fixed as the run begins: its ideas are laid on the content then
    assert!(edits::fixed_at_start("tasks.rungs"));
}

/// An idea with parents and no goods is found by the one chance once every
/// parent is known on the island, and never before.
#[test]
fn an_idea_with_parents_and_no_goods_is_found_once_they_are_known() {
    let mut s = at_start(true, true);
    let C = s.content.clone();
    let (tyre, motor, diesel, artic) = (idea(&C, "pneumatic_tyre"), idea(&C, "motor_vehicle"), idea(&C, "diesel_lorry"), idea(&C, "articulated_lorry"));
    let mut rng = rng::Rng::from_seed([7; 32]);
    let mut events = Vec::new();
    // the tyre waits on the motor vehicle, its own machine; the articulated lorry on the diesel lorry
    for t in [motor, diesel, tyre] {
        s.st.tech_year[t] = -1;
    }
    for year in 1750..1800 {
        let found = tech::discovery(&mut s.st, &C, &s.params, &mut rng, year, &mut events);
        assert!(!found.contains(&tyre), "the tyre was found before the motor vehicle was known");
    }
    s.st.tech_year[motor] = 1799;
    let mut first = [None; 2];
    for year in 1800..1900 {
        let found = tech::discovery(&mut s.st, &C, &s.params, &mut rng, year, &mut events);
        if found.contains(&tyre) {
            first[0] = Some(year);
        }
        assert!(!found.contains(&artic) && s.st.tech_year[artic] < 0, "the articulated lorry was found before the diesel lorry was known");
        if s.st.tech_year[diesel] >= 0 {
            first[1] = Some(year);
            break;
        }
    }
    assert!(first[0].is_some(), "the tyre was never found");
    // once the diesel lorry is known, the articulated lorry comes by the chance (0.18 a year)
    let from = first[1].expect("the diesel lorry was never found") + 1;
    let found = (from..from + 100).find(|&y| tech::discovery(&mut s.st, &C, &s.params, &mut rng, y, &mut events).contains(&artic));
    assert!(found.is_some(), "the articulated lorry was not found in a hundred years of its parent known");
}

/// The readers: a town's card says the rungs it knows and the next ceiling,
/// the ideas plate carries each use's ladder, and a pin on a use pins its
/// first rung's idea; off, none of it.
#[test]
fn the_card_the_plate_and_the_pin_read_the_rungs() {
    for rungs in [false, true] {
        let mut s = at_start(true, rungs);
        let nu = s.content.tasks.uses.len();
        s.st.tasks.found = vec![1750; nu];
        s.st.tasks.quality = vec![1.0; nu];
        sim::run_year(&mut s).expect("money conserved");
        let town = (0..s.st.T_max).find(|&t| s.st.town_active[t]).expect("a town");
        let card = inspect::town_ideas(&s, town, None).unwrap();
        let lorry = card.groups.iter().flat_map(|g| g.ideas.iter()).find(|i| i.kind == "use" && i.name == "lorry").expect("the lorry's row");
        assert_eq!(lorry.said.contains("rungs 0 of 6") && lorry.said.contains("Next rung: The motor vehicle, ceiling 1.5"), rungs, "{}", lorry.said);
        let plate = island_ideas::island_ideas(&s, None);
        let row = plate.use_row("lorry").expect("the lorry's row");
        assert_eq!(row.ladder.iter().map(|r| r.ceiling).collect::<Vec<_>>(), if rungs { vec![1.5, 2.5, 6.3, 8.3, 12.3, 19.0] } else { Vec::new() });
        let (pinned, _) = edits::idea_named(&s.content, "lorry").unwrap();
        let want = if rungs { edits::Idea::Tech(idea(&s.content, "motor_vehicle")) } else { edits::Idea::Use(use_of(&s.content, "lorry")) };
        assert_eq!(pinned, want);
    }
}
