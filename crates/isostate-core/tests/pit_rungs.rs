//! The pit's own machines and the face's ladder read again
//! (docs/designs/pit-machines.md; docs/rules/tasks.md, "Rungs"): born asleep
//! behind `tasks.rungs`.
//!
//! Off, nothing is laid: neither the pit's haulage nor its minding, nor their
//! ideas, and the collieries keep the line they share with the woods, so that
//! the game's golden hashes (tests/golden_game.rs) hold. On, both uses are
//! laid with their ladders and parents, the colliery's own line stands in place
//! of the shared one for the collieries alone, and each use is sized as its
//! comment in data/tasks.toml says. Every case is played under the game's
//! rules with `tree.causes` set by name (the switch is refused without it).
#![allow(non_snake_case)]

use isostate_core::ladder::Known;
use isostate_core::*;

/// The pit's two uses, each waiting on a rung idea of its own name.
const PIT_USES: [&str; 2] = ["pit_haulage", "pit_minding"];

/// The game's rules with `tree.causes` and `tasks.rungs` as given.
fn params(causes: bool, rungs: bool) -> Params {
    let mut P = test_params();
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

fn sector(C: &Content, name: &str) -> usize {
    C.sector_name.iter().position(|n| n == name).unwrap_or_else(|| panic!("no sector {name}"))
}

/// The line the pits share with the woods, and the colliery's own.
const SHARED: [f64; 5] = [0.60, 0.30, 0.0, 0.10, 0.0];
const COLLIERY: [f64; 5] = [0.72, 0.19, 0.03, 0.04, 0.02];
