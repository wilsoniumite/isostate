//! The chronicle of the region (design page 18): the first year beside the last, one graph,
//! the great events, and the player's edits among them.

use crate::{At, Figure, Item, MeasureId, Record, Sight, WHOLE};
use base::*;
use board::{LivesOn, What};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Chronicle {
    pub from: Day,
    pub to: Day,
    pub beside: Vec<Beside>,
    /// The people of the region.
    pub line: Vec<(Day, Option<f32>)>,
    /// The great ones of every decade and everything done by hand, oldest first.
    pub items: Vec<Item>,
}

/// One figure in the first year and in the last.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Beside { pub measure: MeasureId, pub at: At, pub first: Option<f32>, pub last: Option<f32> }

impl Beside {
    pub fn figure(&self) -> Figure { Figure { measure: self.measure, at: self.at } }
}

/// What a reader would ask of a country three hundred years apart: how many, how well, how
/// long, on how much land and with what. In pounds of the first year where it is pounds: a rent of 1750 and one of 1850 are of two kinds of money.
const ASKED: [&str; 14] = [
    "all_people", "people", "real_wage", "lives_to", "schooled", "hungry", "output_head_steady", "land_farmed", "feeds", "ideas_used", "works_hands", "power", "km_roads", "km_rails",
];

impl Record {
    /// The region's story on one page: its first year beside its last, or, until two years are over,
    /// its first month beside its last. None before there are two.
    pub fn chronicle(&self, sight: &Sight) -> Option<Chronicle> {
        let (from, to) = (self.first()?, self.last()?);
        if to - from < 28 { return None; }
        let by_months = self.years.len() < 2;
        let ends = |f: Figure| {
            let line: Vec<Option<f32>> = if by_months { self.line(f).into_iter().map(|p| p.1).collect() } else { self.yearly(f).into_iter().map(|y| y.1).collect() };
            let (first, last) = (line.first().copied().flatten(), line.last().copied().flatten());
            Beside { measure: f.measure, at: f.at, first, last }
        };
        let asked = ASKED.iter().filter_map(|key| Figure::of(key, At::Region));
        let farmers = Figure::of("group_share", At::Living(WHOLE, LivesOn::Land as u8));
        let beside = asked.chain(farmers).map(ends).filter(|b| b.first.is_some() || b.last.is_some()).collect();
        let mut items = self.greats(sight);
        // Between the great ones what the player did, for that is part of the history too.
        let before = Day(from.0 - calendar::DAYS_IN_YEAR);
        items.extend(self.news(sight, before, to).into_iter().filter(|i| i.what == What::ByHand && !i.great));
        items.sort_by_key(|i| i.day);
        Some(Chronicle { from, to, beside, line: Figure::of("all_people", At::Region).map_or(Vec::new(), |f| self.drawn(&[f], None)), items })
    }
}
