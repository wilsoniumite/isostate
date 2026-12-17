//! The lorry (docs/rules/lorry.md): a use of `data/tasks.toml`
//! on the carting behind `tasks.lorry`, waiting on the motor vehicle, an idea of
//! the tree (`data/content.toml`); the lorry's saving had by the road under it
//! (`lorry.roads`); and from 1901 no made road unmade for want of traffic
//! (`lorry.keep`); and the lorries paid for out of the hauliers' till, never
//! beyond it (`lorry.till`).
//!
//! The island runs are played on island 5 to 1955 (island 7 until 14 December
//! 2026, when the planet's lowland became the game's: on it island 7 finds no
//! motor vehicle by 1955, island 5 finds it in 1934 and the lorry in 1935,
//! and 3 and 4 in 1945 and 1946), and to 2050 for the till,
//! under the game's rules with six families, with the switches their cases
//! lean on set by name (`tasks.enabled`, `tasks.land`, `tasks.lorry`,
//! `tasks.tending` off, `carting.enabled`, `lorry.roads`, `lorry.keep`,
//! `lorry.till`) and every other rule as the game has it. What they check holds
//! on any island's history (a run against another run, shares within their
//! bounds, money that adds up, no purse below nothing), but for two things:
//! that the island finds the lorry by 1955 (island 7 by 1935 until 4 December 2026, when
//! the people came to be kept by age and island 7 found the motor vehicle in
//! 1944, not 1928), and that with the till off some town
//! of island 6's ends a month below nothing by 2050, which the tests say if a
//! later rule stops them (island 7's did until 5 December 2026, when the
//! births rule and the trunk roads' level-carrying search met and its towns
//! had none; island 1's until 15 December 2026, when the land units' powers
//! came to be taken as `exp(y ln x)`; islands 2, 3, 6, 7 and 8 have them).
#![allow(non_snake_case)]

use isostate_core::lorry::{self, LorryParams};
use isostate_core::tasks::{self, TasksParams};
use isostate_core::transport::ROAD_MULT;
use isostate_core::*;

const TO: i64 = 1955;

fn params(lorry: bool) -> Params {
    let mut P = test_params();
    P.seed = 5;
    P.n_families = 6;
    P.end_year = Some(TO);
    P.carting.enabled = true;
    P.tasks = TasksParams { enabled: true, land: true, tending: false, lorry, ..TasksParams::game() };
    P.lorry = LorryParams { roads: true, keep: true, till: true, ..LorryParams::default() };
    P
}

/// The game's content as a run under `P` plays it (with the tree laid).
fn content(P: &Params) -> Content {
    isostate_core::tree::content(P, test_content()).expect("the game's tree lays")
}

/// The run to its last month: every series but the lorry's own (which only a run
/// with the lorry keeps), bit for bit, and the people and the households' purses.
fn print(s: &sim::Sim) -> String {
    let st = &s.st;
    let mut out = Vec::new();
    for (name, v) in st.series.names.iter().zip(&st.series.data) {
        if name != "lorry_share" {
            out.push(format!("{name}:{:?}", v.iter().map(|x| x.to_bits()).collect::<Vec<u64>>()));
        }
    }
    out.push(format!("{:?}", st.pop.iter().map(|x| x.to_bits()).collect::<Vec<u64>>()));
    out.push(format!("{:?}", st.hh_cash.iter().map(|x| x.to_bits()).collect::<Vec<u64>>()));
    out.join("
")
}
