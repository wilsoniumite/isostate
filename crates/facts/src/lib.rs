//! What can be made of what, who wants it and what is known. One more good, idea,
//! law or kind of way is one more entry in the files under `facts/`; no rule in the
//! program knows any of them by name.
//!
//! Two shapes of the same thing live here:
//!
//! * [`raw`] is how the files are written: everything by its key, in plain words.
//! * [`Catalogue`] is how the world reads it: everything by its id, checked, with
//!   the recipes that nature and properties gave already worked out by `matter`.
//!
//! Between the two stands [`standing()`]: an entry may name something that nobody has
//! written, and then the smallest piece that needs it goes.
//!
//! This part does not know prices, places, days or what anybody has heard of.

pub mod catalogue;
mod given;
pub mod load;
pub mod raw;
mod standing;
pub mod stuffs;

pub use catalogue::*;
pub use given::{GIVENS, GROUND_HOURS, HAND_KW, LEARNING, ROOM, YEAR_HOURS};
pub use load::{Trouble, load, load_from};
pub use standing::{Standing, standing};
pub use stuffs::{How, Old, Stuffs};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What belongs to the planet and not to the physics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Here {
    /// Beside Earth at 1.
    pub gravity: f64,
    /// Weight of the air beside Earth at 1: wind on tall things.
    pub air: f64,
    /// How common elements are beside Earth, by sign. Absent means 1.
    pub common: BTreeMap<String, f64>,
}

impl Default for Here {
    fn default() -> Self {
        Self { gravity: 1.0, air: 1.0, common: BTreeMap::new() }
    }
}
