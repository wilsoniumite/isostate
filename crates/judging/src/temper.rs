//! What somebody is like, drawn once for life.

use crate::UNLIKE;
use base::*;
use market::Habit;
use serde::{Deserialize, Serialize};

/// One for one person, whether he saves, lets a house or founds a mill. Nothing that happens changes it:
/// what changes with what happens is a memory ([`crate::Lived`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Temper {
    /// How patient, and what somebody goes by when he reckons with a price.
    pub habit: Habit,
    /// How much of what he can spare he puts into one thing, beside what is usual: 1 is the middle.
    pub bold: f64,
}

impl Temper {
    /// `who` is the luck of that person alone, and `waits` what people like him ask for a year of
    /// waiting, on the middle: a council less than a family (`cost::patience_of`).
    pub fn draw(givens: &Givens, who: Chance, waits: f64) -> Temper {
        let unlike = givens.get(&UNLIKE);
        Temper { habit: Habit::draw(givens, who.why("habit"), waits, unlike), bold: who.why("bold").around(1.0, unlike) }
    }

    /// What he asks a year for coin that he is sure to see again.
    pub fn patience(&self) -> f64 { self.habit.patience }
}
