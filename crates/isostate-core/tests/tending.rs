//! Machines that tend (docs/rules/tending.md): the moving
//! line, the automatic machine, the robot and the line that runs itself, four
//! uses of `data/tasks.toml` behind `tasks.tending`, each waiting on an idea of
//! the tree (`data/content.toml`).
//!
//! The island runs are played on island 7 to 1950 under the game's rules with
//! six families, with the switches their cases lean on set by name
//! (`tasks.enabled`, `tasks.land`, `tasks.office_machines`, `tasks.tending`)
//! and every other rule as the game has it. What they check holds on any
//! island's history (a run against another run, shares within their bounds,
//! money that adds up), but for one thing: that island 7 finds the moving line
//! by 1950, which the test says if a later rule stops it. (To 1935 until 14
//! December 2026, when the planet came to be made in libm's maths: planet 7
//! now finds the moving line in 1948.)
#![allow(non_snake_case)]

use isostate_core::tasks::{self, TasksParams};
use isostate_core::*;

const TO: i64 = 1950;

/// The four uses and the ideas they wait on, in the file's order.
const USES: [(&str, &str, f64, Option<&str>); 4] = [
    ("moving_line", "moving_line", 0.35, Some("electric_drive")),
    ("automatic_machine", "automatic_machine", 0.7, None),
    ("robot", "industrial_robot", 0.9, Some("office_computing")),
    ("lights_out_line", "lights_out_line", 1.0, Some("models")),
];

fn params(tending: bool) -> Params {
    let mut P = test_params();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(TO);
    // the lorry (docs/rules/lorry.md), after the four in the file, off by name: these runs are played without it
    P.tasks = TasksParams { enabled: true, land: true, office_machines: true, tending, lorry: false, ..TasksParams::game() };
    P
}

/// The game's content as a run under `P` plays it (with the tree laid).
fn content(P: &Params) -> Content {
    isostate_core::tree::content(P, test_content()).expect("the game's tree lays")
}

fn use_of(C: &Content, name: &str) -> usize {
    C.tasks.uses.iter().position(|u| u.name == name).unwrap_or_else(|| panic!("no use {name:?} in the table"))
}

fn idea_of(C: &Content, name: &str) -> usize {
    C.tech_name.iter().position(|n| n == name).unwrap_or_else(|| panic!("no idea {name:?} in the content"))
}

/// The later machines that tend reaching the land, the pits and the carts
/// (`tasks.tending_wide`, docs/rules/tending.md, "Where the hands go"): off
/// under both sets of rules and left out of their files while off; the robot
/// and the line that runs itself name every land sector and the carters in
/// their `wide`, the moving line and the automatic machine nothing; and a use
/// reaches its `wide` places only while this switch and its own (`tending`)
/// are both on, so with either off it reaches what its `on` names, the works,
/// and nothing more. (That the island with `tasks.tending` off is the same
/// island with this switch on or off, to the last digit, is shown by a sweep in
/// the page, "Where the hands go": the robot is found after 1978, so a run to
/// show it would take a run to 1980 at the least.)
#[test]
fn tending_wide_stands_behind_both_switches() {
    let off = test_params();
    assert!(!off.tasks.tending_wide, "the wider reach stands off under the game's rules");
    assert!(!serde_json::to_string(&off).unwrap().contains("tending_wide"), "a run with the switch off writes the file it wrote before the switch");
    let mut wide_only = off.clone();
    wide_only.tasks.tending_wide = true;
    let mut tending_only = off.clone();
    tending_only.tasks.tending = true;
    let mut both = tending_only.clone();
    both.tasks.tending_wide = true;
    let C = content(&both);
    let land = |us: &tasks::Use, P: &Params| (0..C.NS).filter(|&s| us.on_land(s, P)).count();
    for (name, _, _, _) in USES {
        let us = &C.tasks.uses[use_of(&C, name)];
        let wide = matches!(name, "robot" | "lights_out_line");
        assert_eq!(us.wide_sector.iter().filter(|&&b| b).count(), if wide { C.NS } else { 0 }, "{name}: every land sector or none");
        assert_eq!(us.wide_carting, wide, "{name}: the carters or not");
        for P in [&off, &wide_only, &tending_only] {
            assert!(land(us, P) == 0 && !us.on_carts(P) && !us.on_any_land(P), "{name}: reaches past the works with a switch off");
        }
        assert_eq!(land(us, &both), if wide { C.NS } else { 0 }, "{name} with both switches on");
        assert_eq!(us.on_carts(&both), wide, "{name} on the carts with both switches on");
    }
    // every other use reaches what its `on` names, whatever the switch
    for us in C.tasks.uses.iter().filter(|u| u.switch.as_deref() != Some("tending")) {
        assert!(us.wide_sector.iter().all(|&b| !b) && !us.wide_carting, "{} has a `wide`", us.name);
        assert_eq!((0..C.NS).map(|s| us.on_land(s, &both)).collect::<Vec<_>>(), us.on_sector, "{}", us.name);
        assert_eq!(us.on_carts(&both), us.on_carting, "{}", us.name);
    }
}
