//! The state's ways (docs/rules/highways.md): from 1909 the
//! treasury betters the ways between the large towns into trunk roads with
//! their fords bridged (`highways.trunk`), and from 1920 bypasses a town on
//! one or widens its high street where what they save pays (`highways.bypass`).
//!
//! Played on island 5 under the game's rules with six families and the books
//! kept, with the two switches set by name, and the rules the case leans on
//! set by name too: the traffic record (`traffic.enabled`), the lorry
//! (`tasks.lorry`, `lorry.roads`, `lorry.keep`), haulage (`haulage.handling`,
//! `haulage.wear`), the crossings and the state's purse, all as the game has
//! them on 26 November 2026. What it checks holds on any island's history
//! (a run against another run, the books, the money, what a works leaves),
//! but for one thing: that the island has a trunk road open by 1965. Island 7
//! had 148 km in 1930 under these rules on 26 November 2026, and its first in
//! the 1940s once the people were kept by age, 4 December 2026; on 14 December
//! 2026, when the planets came to be made in libm's maths, planet 7's first
//! came in 1991, and the case moved to island 3, whose first came in 1934.
//! The same day the planet's lowland became the game's (docs/designs/globe.md,
//! "The lowland made the game's"), and under these rules islands 1, 2, 3, 4
//! and 7 had no trunk road by 1965 (3 and 4 find the motor vehicle in 1945,
//! 1, 2 and 7 not by then); island 5 finds it in 1934 and opens its first
//! trunk road in 1942, so the case moved to island 5.
#![allow(non_snake_case)]

use isostate_core::highways::{self, HighwayParams, NOT};
use isostate_core::*;

/// Island 3 to `end`, with the state's ways on or off and every rule its case leans on set by name.
fn island(on: bool, end: i64) -> Sim {
    let rules = Rules::Game;
    let mut P = rules.params();
    isostate_core::params::small(&mut P);
    P.seed = 5;
    P.n_families = 6;
    P.end_year = Some(end);
    P.accounts.enabled = true;
    P.traffic.enabled = true;
    P.tasks.lorry = true;
    P.lorry = lorry::LorryParams::game();
    P.haulage = haulage::HaulageParams::game();
    P.crossings.enabled = true;
    P.state.enabled = true;
    P.highways = if on { HighwayParams::game() } else { HighwayParams::default() };
    sim::start(&P, rules.content())
}
