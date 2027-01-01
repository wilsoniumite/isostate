//! What it costs somebody to have a part in what another begins, beside the coin that he puts in.
//!
//! Whoever hears of a venture asks whether his part would be worth the trouble: a day at the attorney's when he joins, and in every year the hours in which his part
//! is written out and proved. Both are hours, so they are worth in every year and every land what hours are worth there. Everybody asks it for his own home, so the well-off
//! home comes in where its neighbour stays out, and into a workshop of three pounds somebody puts one.
//!
//! One rule for all who go by it: the families that join (`people/stakes.rs`), the founder who reckons with them and says in which towns he lays out a list (`works/found.rs`),
//! and the firm that pays for the papers (`works/firm.rs`).

use crate::given::{JOINS, PART_PAPERS};
use base::*;
use board::Look;
use serde::{Deserialize, Serialize};

/// The hours of one part in pounds: once, and in every year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Part { pub once: f64, pub a_year: f64 }

impl Part {
    /// Where firms are cut into shares that are bought at a counter it takes fewer hours.
    pub fn of(look: &Look, town: TownId) -> Part {
        let hour = crate::saving::errand_boy(look) * fewer(look, town);
        Part { once: look.given(&JOINS) * hour, a_year: look.given(&PART_PAPERS) * hour }
    }

    /// The least that a home puts into something that earns so much a year of a pound, when it asks so much for waiting and for its fears: what that brings beyond what it asks
    /// has to pay for the hours. A day spent on joining is laid out like the coin, and as much is asked for it.
    pub fn least(&self, asks: f64, earns: f64) -> f64 { if earns > asks { (self.once * asks + self.a_year) / (earns - asks) } else { f64::INFINITY } }

    /// The same where nobody has said yet what it earns: of a thing that earns twice what is asked. Into such a thing people put half of what they would at the most.
    pub fn usual(&self, asks: f64) -> f64 { self.least(asks, asks / HALF_JOINS) }
}

/// Of what is asked for a year of a pound, beside what a thing earns, where half as much is put in as into one that earned without end.
pub const HALF_JOINS: f64 = 0.5;

fn fewer(look: &Look, town: TownId) -> f64 { look.board.effects.times(Some(town), "share.hours", None).max(0.0) }

/// Hours of a lawyer or an accountant that a firm wants in a year for each home that has a part in it.
pub fn papers_a_part(look: &Look, town: TownId) -> f64 { look.given(&PART_PAPERS) * fewer(look, town) }
