//! How a region stands on its first day (design page 15).
//!
//! `towns` draws the plan; every part then opens to it with a guess of its own; and
//! `world` lets the region live for some years before 1750 until prices, stocks and
//! people have settled on what the region's own rules make of them.

use base::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Start { #[default] HalfSettled, Settled, NewLand }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Beginning {
    pub start: Start,
    /// How full the old country is beside England in 1750, at 1.
    pub full: f64,
    /// People may come by sea.
    pub settlers: bool,
    pub seed: u64,
    /// Years lived before the first day, unseen.
    pub years_before: i32,
}

impl Default for Beginning {
    fn default() -> Self {
        Self { start: Start::HalfSettled, full: 1.0, settlers: false, seed: 1, years_before: 20 }
    }
}

/// What the parts are told when the old country is laid out.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Opening {
    pub beginning: Beginning,
    /// Tracts of the old country. Everything else is empty.
    pub old_country: Vec<TractId>,
    pub towns: Vec<FirstTown>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FirstTown {
    pub at: Spot,
    pub name: String,
    pub why: Said,
    pub what: crate::Market,
    /// In the town itself, and on the land that sells there.
    pub people: u32,
    pub country_people: u32,
    pub tracts: Vec<TractId>,
}
