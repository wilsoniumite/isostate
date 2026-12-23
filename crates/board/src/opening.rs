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
    /// Its own streets with the houses along them, as they have come about by the first day.
    /// They are drawn before any part opens, so that nobody stakes out a yard across one.
    pub streets: Vec<FirstStreet>,
    /// Ground among them that has long been taken for what a town has in common.
    pub kept: Vec<OldYard>,
    /// How far from the market place nineteen rooms in twenty lie.
    pub reach_m: f64,
    /// From bank to bank, where its streets go on over a river. They have stood for as long as the
    /// streets beyond, and `building` puts them there with the roads of the old country.
    pub bridges: Vec<Line>,
}

/// One street of an old town. Its houses have no owner yet.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FirstStreet {
    pub line: Line,
    pub plan: land::StreetPlan,
    pub half_m: f32,
    pub deep_m: f32,
    /// What a room there saves its people in journeys, in hours a year.
    pub saves: f32,
    pub laid: i32,
    pub houses: Vec<land::Houses>,
}

/// A yard for a church, a market hall or the like.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OldYard { pub what: BuildId, pub built: i32, pub edge: Ring, pub gate: Spot }

impl FirstTown {
    /// Would a yard lie on one of its streets, their plots or another yard?
    pub fn stands_on(&self, edge: &Ring) -> bool {
        let around = edge.bounds();
        self.kept.iter().any(|k| k.edge.overlaps(edge))
            || self.streets.iter().any(|s| {
                let wide = (s.half_m + s.deep_m) as f64;
                s.line.bounds().grown(wide).meets(&around) && s.line.strip(2.0 * wide).overlaps(edge)
            })
    }
}
