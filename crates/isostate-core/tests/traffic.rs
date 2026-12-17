//! The traffic record (docs/rules/traffic.md) only watches, and walks the
//! same paths with the same weights as the roads' wear.
#![allow(non_snake_case)]
use isostate_core::*;

/// Island 7 under the game's rules with six families, to `end`, with the
/// traffic record on or off. It leans on no history of the island: only on the
/// two runs being the same run, and on the roads' wear being laid as it is.
fn island(on: bool, end: i64) -> Sim {
    let rules = Rules::Game;
    let mut P = rules.params();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(end);
    P.traffic.enabled = on;
    let mut sim = sim::start(&P, rules.content());
    while sim.year <= sim.end_year {
        sim::run_year(&mut sim).unwrap();
    }
    sim
}
