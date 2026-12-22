//! When things come in. Everybody in trade knows that wheat comes in August and must last
//! until the next, that ice comes in January, and that nails come all the time.
//!
//! Nobody tells them which goods are harvested. They remember in which month how much of
//! each good was made, and that is the season of it.

use crate::common::{WEEKS_IN_YEAR, line};
use crate::given::*;
use base::*;
use board::Look;
use facts::{Catalogue, Ware};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Seasons {
    /// How much of each good was made in each month of the year, in the whole region, the
    /// last years counting most.
    made: Table<GoodId, [f32; 12]>,
    /// How many weeks' use has to be lying ready today, so that nobody runs out before
    /// enough of it is made again.
    ahead: Table<GoodId, f32>,
    /// The same on the day of the year on which it is most.
    peak: Table<GoodId, f32>,
}

/// A new year is mixed with those before it: this much of the new one.
const NEW_YEAR: f32 = 1.0 / 3.0;

impl Seasons {
    /// Before anybody remembers a year, by when the crops are reaped.
    pub fn first(all: &Catalogue, south: bool) -> Seasons {
        let n = all.goods.len();
        let mut s = Seasons { made: Table::filled(n, [0.0; 12]), ahead: Table::filled(n, 0.0), peak: Table::filled(n, 0.0) };
        for (_, crop) in all.crops.iter() {
            let month = (crop.reaped.0 as usize + if south { 6 } else { 0 }) % 12;
            for (good, amount) in &crop.gives {
                if let Some(row) = s.made.get_mut(*good) {
                    // Reaped in one month, and threshed into the next.
                    row[month] += *amount as f32 * 2.0;
                    row[(month + 1) % 12] += *amount as f32;
                }
            }
        }
        for good in all.goods.ids() {
            s.peak[good] = highest(&s.made[good]);
        }
        s
    }

    /// Once a day. On the last day of a month what was made in it is remembered; it is only
    /// a note, and nobody does anything because of the day.
    pub fn day(&mut self, look: &Look) {
        let date = look.day.date();
        let month = date.month.0 as usize;
        if look.day.is_month_end() {
            for good in look.facts.goods.ids() {
                let ware = look.facts.ware(Ware::Good(good));
                let now: f64 = look.board.towns.ids().map(|t| line(look, t, ware).made.to_f64()).sum();
                let Some(row) = self.made.get_mut(good) else { continue };
                let fresh = row.iter().all(|m| *m <= 0.0);
                row[month] = if fresh { now as f32 } else { row[month] + (now as f32 - row[month]) * NEW_YEAR };
                self.peak[good] = highest(&self.made[good]);
            }
        }
        let gone = look.day.through_month() as f32;
        for (good, row) in self.made.iter() {
            self.ahead[good] = weeks_ahead(row, month, gone);
        }
    }

    pub fn ahead(&self, good: GoodId) -> f64 { self.ahead.get(good).copied().unwrap_or(0.0) as f64 }
    pub fn peak(&self, good: GoodId) -> f64 { self.peak.get(good).copied().unwrap_or(0.0) as f64 }
}

fn highest(made: &[f32; 12]) -> f32 {
    (0..12).map(|m| weeks_ahead(made, m, 0.0)).fold(0.0, f32::max)
}

/// Walks a year forward from today, using evenly and making by the season. The furthest
/// it falls behind on the way is what has to be there now, in weeks of use.
fn weeks_ahead(made: &[f32; 12], month: usize, gone: f32) -> f32 {
    let year: f32 = made.iter().sum();
    if year <= 0.0 {
        return 0.0;
    }
    let use_a_month = WEEKS_IN_YEAR as f32 / 12.0;
    let (mut behind, mut most) = (0.0f32, 0.0f32);
    for step in 0..12 {
        let part = if step == 0 { 1.0 - gone } else { 1.0 };
        let comes = made[(month + step) % 12] / year * WEEKS_IN_YEAR as f32;
        behind += part * (use_a_month - comes);
        most = most.max(behind);
    }
    most
}

/// How many weeks' use to keep for so many weeks, when keeping takes `keeping` of its worth
/// each week. What is kept longer has to sell dearer, dearer things are used more sparingly,
/// and so less is needed for the end than for the beginning. For milk that is all of it.
pub(crate) fn lasting(look: &Look, weeks: f64, keeping: f64) -> f64 {
    weeks / (1.0 + look.given(&BEND) * keeping * weeks)
}
