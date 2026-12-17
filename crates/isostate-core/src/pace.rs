//! PACE: works whose plant comes in over a year (see
//! `docs/rules/pace.md` and `docs/probes/tr-timber.md`).
//!
//! Under the port a works that orders plant asks the merchants each month for
//! a quarter of what is still to come (`econ::step_month`, the orders for
//! capacity), so most of a mill's timber and bricks are asked for in the first
//! three or four months after the year's review. After 1900 the households
//! have left timber and bricks, and the works' orders for plant are nearly all
//! of both markets; a year's orders for a mill trade can be a whole year of the
//! woods' cut, asked for in a season. That is the timber-and-brick cycle the
//! trace found: timber's and bricks' prices swing fivefold every four or five
//! years after 1900.
//!
//! From 1750, the recorded run's first year, a works asks each month for
//! `1 / months` of what is still to come: with `months` 12 half the plant is
//! in by the eighth month, a third is still to come after a year, and the
//! mean wait is a year, where the port's is four months. Each year's orders
//! are spread over the next two or three, so the waves of the four-to-five-year
//! cycle overlap and the merchants never see a whole year's orders in a season.
//! (The check found that it is the year's mean wait that cures: plant brought
//! in evenly within one year does little for timber, and evenly over two does
//! what this does; docs/probes/tr-timber.md, "The check".) Nothing else is
//! touched: the size of each order, the year's room, the review, the price rule
//! and the woods are as they were.
//!
//! On under the game's rules since its check (26 November 2026), from 1901 at
//! first, and from 1750 since each works is reviewed in its own month
//! (src/by_month.rs). The warm-up asks for the port's quarter.

use serde::{Deserialize, Serialize};

use crate::params::Params;
use crate::state::State;

/// The share of what is still to come that a works asks for in a month of the
/// warm-up (and the share the machines' plant is asked for in, `tasks`).
pub const PORT_SHARE: f64 = 0.25;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PaceParams {
    /// Over how many months a works asks for its plant: each month it asks for
    /// one part in `months` of what is still to come.
    pub months: f64,
}

impl crate::params::Rule for PaceParams {}

impl Default for PaceParams {
    /// The game's.
    fn default() -> PaceParams {
        PaceParams { months: 12.0 }
    }
}

/// The first year whose months are paced: the year the recorded run opens,
/// each works being reviewed in its own month (src/by_month.rs). The
/// warm-up, whose months carry no year, is never paced. (With the review by
/// month and pace off, timber's and bricks' price swing from 1800 was larger
/// than the game's with pace, on the gate's eight areas and islands 17 to 32
/// on both starts, so pace stays, as the time to build from 1750;
/// docs/rules/pace.md.)
pub const FROM: i64 = 1750;

/// The share of what is still to come of its plant that a works asks the
/// merchants for this month: the port's quarter in the warm-up, or one part
/// in `months` once the rule acts.
pub fn share(st: &State, P: &Params) -> f64 {
    let p = &P.pace;
    if st.engel.year_now >= FROM && p.months >= 1.0 { 1.0 / p.months } else { PORT_SHARE }
}
