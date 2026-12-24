//! Who hears whom, how much and how late (design page 22).
//!
//! Nobody in the region knows everything. People know what goes on in their own town, and hear of the
//! others from somebody: a carter, a cousin, a paper, a wire. `knowing` reckons once a month for each
//! town from whom it hears, and this is the page it writes that on. Whatever is told from town to town
//! goes by it.

use base::*;
use serde::{Deserialize, Serialize};

/// What brings most of the news from a town.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum By {
    /// People who go to and fro.
    #[default]
    Road,
    /// Carters and merchants, with the goods.
    Trade,
    /// Those who came from there to stay.
    Movers,
}

/// A town of which another hears.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ear {
    pub town: TownId,
    pub by: By,
    /// How much talk of it there is, by everything that brings any.
    pub talk: f64,
}

/// Of whom a town hears. Written by `knowing`, each town on a day of its own every month.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HearLine {
    pub day: Day,
    /// Those it hears most of, the most first. The rest it hears of through the ones between.
    pub from: Vec<Ear>,
}
