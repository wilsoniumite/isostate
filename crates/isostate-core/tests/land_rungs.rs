//! The land's rungs (step 4, stage 4; docs/rules/machines.md, "The land's
//! rungs"): born asleep behind `machines.rungs`.
//!
//! Off, the game is main's: the switch is left out of params.json and the
//! golden hashes (tests/golden_game.rs) hold. On, the land machines' ceiling is
//! the content's ladder (`[land_machines]`), each rung eased in by a town's
//! know of its idea (`ladder::ceiling`), and the ramp (`ramp`, `ramp_top`,
//! `ramp_from`), `quality_cap` and `State::machine_cap_lift` are not read.
//!
//! The game's ladder as read from history has three rungs all at 4 (its later
//! rungs add nothing the tractor, the combine and the cutter do not carry), so
//! the cases that need a ladder that climbs lay one of their own,
//! `TEST_RUNGS`: the design's 4, 6 and 9, numbers of this file and no
//! history's.
#![allow(non_snake_case)]

use isostate_core::ladder::{self, RawRung};
use isostate_core::machines;
use isostate_core::sim::{self, Sim};
use isostate_core::*;

/// The design's ladder before its sources were read, for these tests only.
fn test_rungs(C: &Content) -> Vec<ladder::Rung> {
    let rung = |idea: &str, ceiling: f64| RawRung { idea: idea.to_string(), ceiling, source: "this test".to_string() };
    ladder::resolve(&[rung("", 4.0), rung("electrical_works", 6.0), rung("motor_vehicle", 9.0)], &C.tech_name, "the test's ladder").unwrap()
}

fn idea(C: &Content, name: &str) -> usize {
    C.tech_name.iter().position(|n| n == name).unwrap_or_else(|| panic!("no idea {name}"))
}

/// January 1750 under the game's rules (island 3, six families), the
/// switch as given, and the first active town.
fn at_start(rungs: bool) -> (Sim, usize) {
    let mut P = default_params();
    P.seed = 3;
    P.n_families = 6;
    P.end_year = Some(1760);
    P.machines.rungs = rungs;
    let s = sim::start(&P, default_content());
    let town = (0..s.st.T_max).find(|&t| s.st.town_active[t]).expect("a town");
    (s, town)
}

#[test]
fn off_the_switch_is_not_written_and_the_ceiling_is_the_ramps() {
    let P = default_params();
    assert!(P.machines.enabled && !P.machines.rungs);
    let json = serde_json::to_string(&P).unwrap();
    assert!(!json.contains("rungs"), "params.json names the sleeping switch");
    assert_eq!(serde_json::to_string(&Params::from_json_str(&json).unwrap()).unwrap(), json);
    // off, the ceiling is quality_cap and the ramp's lift, in every town
    let (mut s, town) = at_start(false);
    s.st.machine_cap_lift = 2.5;
    let want = P.machines.quality_cap + 2.5;
    for t in 0..s.st.T_max {
        assert_eq!(machines::ceiling(&s.st, &s.content, &s.params, t), want);
    }
    assert_eq!(machines::island_quality(&s.st, &s.content, &s.params), machines::quality(&s.st, &s.content, &s.params, town));
    // the content's ladder is read all the same, as written
    let C = &s.content;
    let read: Vec<(&str, f64)> = C.land_rungs.iter().map(|r| (r.idea.as_str(), r.ceiling)).collect();
    assert_eq!(read, [("", 4.0), ("electrical_works", 4.0), ("motor_vehicle", 4.0)]);
    assert!(C.land_rungs.iter().all(|r| !r.source.is_empty()), "a rung with no source");
    assert_eq!(C.land_learns_on, "steel");
}

/// On, the ramp's settings and `quality_cap` move nothing: not the ceiling,
/// not two years of the island with the steel curve far above any ceiling,
/// where off they do.
#[test]
fn on_the_ramp_and_quality_cap_are_not_read() {
    let play = |rungs: bool, ramp: f64, top: f64, cap: f64| -> Sim {
        let (mut s, _) = at_start(rungs);
        // the machines learn at once, so that the ceiling binds from the start
        s.params.machines.quality_Q0 = 1e-9;
        let crucible = isostate_core::content::method_index(&s.content, "crucible_steel");
        s.st.method_Q[crucible] += 1.0;
        s.params.machines.ramp = ramp;
        s.params.machines.ramp_top = top;
        s.params.machines.ramp_from = 1750;
        s.params.machines.quality_cap = cap;
        for _ in 0..2 {
            sim::run_year(&mut s).expect("money conserved");
        }
        s
    };
    for rungs in [true, false] {
        let a = play(rungs, 0.0, 9.0, 4.0);
        for (ramp, top, cap) in [(1.0, 9.0, 4.0), (1.0, 30.0, 4.0), (0.0, 2.0, 7.0)] {
            let b = play(rungs, ramp, top, cap);
            let same = a.st.price == b.st.price && a.st.wage == b.st.wage && a.st.machine_stock == b.st.machine_stock;
            assert_eq!(same, rungs, "rungs {rungs}: ramp {ramp}, top {top}, quality_cap {cap}");
        }
    }
    // and at a year's turn nothing is written for the ramp
    let (mut s, _) = at_start(true);
    s.params.machines.ramp = 1.0;
    s.params.machines.ramp_from = 1750;
    machines::close_year(&mut s.st, &s.params, 1950);
    assert_eq!(s.st.machine_cap_lift, 0.0);
}

/// A town that knows neither idea has the first rung's ceiling, one that knows
/// both in full the top rung's, and in between the sum eases each rung in.
#[test]
fn a_towns_ceiling_climbs_its_ladder_with_its_know() {
    let (mut s, town) = at_start(true);
    s.content.land_rungs = test_rungs(&s.content);
    let (elec, motor) = (idea(&s.content, "electrical_works"), idea(&s.content, "motor_vehicle"));
    let at = |s: &mut Sim, e: f64, m: f64| {
        s.st.know[(town, elec)] = e;
        s.st.know[(town, motor)] = m;
        machines::ceiling(&s.st, &s.content, &s.params, town)
    };
    assert_eq!(at(&mut s, 0.0, 0.0), 4.0);
    assert_eq!(at(&mut s, 1.0, 0.0), 6.0);
    assert_eq!(at(&mut s, 1.0, 1.0), 9.0);
    assert_eq!(at(&mut s, 0.5, 0.0), 5.0);
    assert_eq!(at(&mut s, 1.0, 0.5), 7.5);
    // the steel curve stays under it: with steel enough for any ceiling, the
    // quality is the town's ceiling
    s.st.method_Q.iter_mut().for_each(|q| *q = 1e15);
    at(&mut s, 1.0, 0.0);
    assert_eq!(machines::quality(&s.st, &s.content, &s.params, town), 6.0);
    // and the game's own ladder, as read: 4 whatever the town knows
    let (mut g, _) = at_start(true);
    for (e, m) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)] {
        g.st.know[(town, elec)] = e;
        g.st.know[(town, motor)] = m;
        assert_eq!(machines::ceiling(&g.st, &g.content, &g.params, town), 4.0);
    }
}

/// While know rises, in any order of the two ideas, the ceiling never falls;
/// and a ladder that falls is refused as the content is read.
#[test]
fn the_ceiling_never_falls_while_know_rises() {
    let (s, _) = at_start(true);
    let rungs = test_rungs(&s.content);
    let (elec, motor) = (idea(&s.content, "electrical_works"), idea(&s.content, "motor_vehicle"));
    let steps: Vec<f64> = (0..=20).map(|i| i as f64 / 20.0).collect();
    let at = |e: f64, m: f64| ladder::ceiling(&rungs, |k| if k == elec { e } else if k == motor { m } else { 0.0 });
    for &fixed in &steps {
        for w in steps.windows(2) {
            // the motor vehicle's know rising at any know of electrical works, and the other way about
            assert!(at(fixed, w[1]) >= at(fixed, w[0]), "the ceiling fell as the motor vehicle's know rose");
            assert!(at(w[1], fixed) >= at(w[0], fixed), "the ceiling fell as electrical works' know rose");
        }
    }
    let falls = [RawRung { idea: String::new(), ceiling: 4.0, source: "t".into() }, RawRung { idea: "motor_vehicle".into(), ceiling: 3.0, source: "t".into() }];
    assert!(ladder::resolve(&falls, &s.content.tech_name, "a test").is_err());
    // an idea the content does not have is known nowhere
    let absent = [RawRung { idea: String::new(), ceiling: 4.0, source: "t".into() }, RawRung { idea: "no_such_idea".into(), ceiling: 8.0, source: "t".into() }];
    let r = ladder::resolve(&absent, &s.content.tech_name, "a test").unwrap();
    assert_eq!(ladder::ceiling(&r, |_| 1.0), 4.0);
}

#[test]
fn the_switch_is_refused_with_the_machines_off_and_under_the_stand_in() {
    let mut P = default_params();
    P.machines.enabled = false;
    P.machines.rungs = true;
    let e = P.check().unwrap_err();
    assert!(e.contains("machines.enabled"), "{e}");
    let e = default_params().with_json_overrides(r#"{"machines": {"enabled": false, "rungs": true}}"#).unwrap_err();
    assert!(e.contains("machines.enabled"), "{e}");
    let mut P = default_params();
    P.machines.rungs = true;
    P.longrun.standin_growth = true;
    let e = P.check().unwrap_err();
    assert!(e.contains("standin_growth"), "{e}");
    // and taken otherwise, and written while on
    let P = default_params().with_json_overrides(r#"{"machines": {"rungs": true}}"#).unwrap();
    assert!(P.machines.rungs);
    assert!(serde_json::to_string(&P).unwrap().contains("\"rungs\":true"));
}
