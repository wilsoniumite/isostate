//! News, and the lives of towns, told from the record alone (design page 18).

use crate::{Record, Sight, papers, story};
use base::*;
use board::{Thing, What};
use serde::{Deserialize, Serialize};

/// One headline with a sentence or two under it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub day: Day,
    pub what: What,
    pub head: Said,
    pub body: Option<Said>,
    pub to: Option<Thing>,
    pub at: Option<Spot>,
    /// The figure that earned it a place.
    pub earned: Said,
    /// Large enough to slide in at the edge; and to be kept by a history.
    pub slides: bool,
    pub great: bool,
}

/// The past of one thing: a line and the points at which it turned.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Story { pub of: Thing, pub line: Vec<(Day, Option<f32>)>, pub turns: Vec<Turn> }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Turn {
    pub day: Day,
    pub said: Said,
    /// What had changed, where the record shows it. Empty when it does not: then the
    /// story says that it does not know.
    pub because: Vec<Said>,
}

impl Record {
    /// What happened after one day and up to another and was worth a headline, oldest
    /// first. Ask again from the last day asked for and nothing comes twice.
    ///
    /// `slides` compares a thing with the ten years before it and never changes. `great`
    /// compares it with its own decade, so while a decade lasts a greater thing can still
    /// take its place.
    pub fn news(&self, sight: &Sight, from: Day, to: Day) -> Vec<Item> { papers::news(self, sight, from, to) }
    /// The few of each decade that a history would keep, for the ticks on the timeline.
    pub fn greats(&self, sight: &Sight) -> Vec<Item> { papers::greats(self, sight) }
    /// What sold where, what carriage cost and when buyers began to do without: the
    /// story of a town, a works, a good or the region.
    ///
    /// Takes some hundredths of a second: ask once, and not for every picture.
    pub fn story(&self, sight: &Sight, of: Thing) -> Story { story::story(self, sight, of) }
}
