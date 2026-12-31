//! When things come in. Everybody in trade knows that wheat comes in August and must last
//! until the next, that ice comes in January, and that nails come all the time.
//!
//! They remember in which month how much of each good was made, and that is the season of it.
//! Until they have seen a whole year they know of what only the fields give when it is reaped, and
//! think of everything else that the months to come will be like those that were.

use crate::common::{MONTH, WEEKS_IN_YEAR, line};
use crate::given::*;
use base::*;
use board::Look;
use facts::{BuildKind, Catalogue, Ware};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Seasons {
    /// How much of each good was made in each month of the year, in the whole region, the
    /// last years counting most. [`UNSEEN`] for a month that nobody has lived through yet since
    /// the first of it was made.
    made: Table<GoodId, [f32; 12]>,
    /// How many weeks' use has to be lying ready today, so that nobody runs out before
    /// enough of it is made again.
    ahead: Table<GoodId, f32>,
    /// The same on the day of the year on which it is most.
    peak: Table<GoodId, f32>,
    /// By month, how much is reaped of what comes from nowhere but the fields. It follows from the facts and is not kept.
    #[serde(skip)]
    reaped: Table<GoodId, [f32; 12]>,
}

/// A new year is mixed with those before it: this much of the new one.
const NEW_YEAR: f32 = 1.0 / 3.0;
const UNSEEN: f32 = -1.0;
/// Days from the laying out of a region after which the board tells what is made there. Before that its month tells as well of the plan and of what was laid
/// into barns and yards on the first evening: eight months' corn in January.
const FIRST_DAYS: i32 = 2 * MONTH;

impl Seasons {
    pub fn first(all: &Catalogue, south: bool) -> Seasons {
        let n = all.goods.len();
        let mut s = Seasons { made: Table::filled(n, [UNSEEN; 12]), ahead: Table::filled(n, 0.0), peak: Table::filled(n, 0.0), reaped: reaped(all, south) };
        for good in all.goods.ids() {
            s.peak[good] = highest(&s.year(good));
        }
        s
    }

    /// Once a day. On the last day of a month what was made in it is remembered; it is only
    /// a note, and nobody does anything because of the day.
    pub fn day(&mut self, look: &Look, begun: Day) {
        if self.reaped.is_empty() { self.reaped = reaped(look.facts, look.land.region.middle.lat < 0.0); }
        let date = look.day.date();
        let month = date.month.0 as usize;
        if look.day.is_month_end() && look.day - begun >= FIRST_DAYS {
            for good in look.facts.goods.ids() {
                let ware = look.facts.ware(Ware::Good(good));
                let now: ByMonth<f64> = look.board.towns.ids().map(|t| line(look, t, ware).made.to_f64()).sum();
                if let Some(row) = self.made.get_mut(good) { note(row, month, now.0 as f32); }
                self.peak[good] = highest(&self.year(good));
            }
        }
        let gone = look.day.through_month() as f32;
        for good in self.made.ids() {
            self.ahead[good] = weeks_ahead(&self.year(good), month, gone);
        }
    }

    /// What everybody expects of a year. Months that nobody has seen are no months in which nothing is made: as long as they were
    /// taken for that, nails and cloth seemed to come but once a year, and in the first year of a country every house meant to lay in eleven months of them.
    fn year(&self, good: GoodId) -> [f32; 12] {
        let made = self.made[good];
        let seen = made.iter().filter(|m| **m >= 0.0).count();
        if seen == 12 { return made; }
        let reaped = self.reaped[good];
        if reaped.iter().any(|m| *m > 0.0) { return reaped; }
        let mean = made.iter().filter(|m| **m >= 0.0).sum::<f32>() / seen.max(1) as f32;
        made.map(|m| if m >= 0.0 { m } else { mean })
    }

    pub fn ahead(&self, good: GoodId) -> f64 { self.ahead.get(good).copied().unwrap_or(0.0) as f64 }
    pub fn peak(&self, good: GoodId) -> f64 { self.peak.get(good).copied().unwrap_or(0.0) as f64 }
}

/// Writes down what was made in a month. A year of something begins with the first of it.
fn note(row: &mut [f32; 12], month: usize, now: f32) {
    if now <= 0.0 && row.iter().all(|m| *m < 0.0) { return; }
    row[month] = if row[month] < 0.0 { now } else { row[month] + (now - row[month]) * NEW_YEAR };
}

fn reaped(all: &Catalogue, south: bool) -> Table<GoodId, [f32; 12]> {
    let mut out = Table::filled(all.goods.len(), [0.0; 12]);
    // Oil is pressed all the year, wherever olives grow, and firewood split.
    let on_the_land = |r: &RecipeId| all.recipes[*r].plant.is_some_and(|b| all.builds[b].kind == BuildKind::Farm);
    for crop in all.crops.rows() {
        let month = (crop.reaped.0 as usize + if south { 6 } else { 0 }) % 12;
        for (good, amount) in crop.gives.iter().filter(|g| all.find.made_by[g.0].iter().all(on_the_land)) {
            // Reaped in one month, and threshed into the next.
            out[*good][month] += *amount as f32 * 2.0;
            out[*good][(month + 1) % 12] += *amount as f32;
        }
    }
    out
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A country begins in January, and its merchants look at one good for so many months of which each gives something.
    fn lived(reaped: [f32; 12], months: impl IntoIterator<Item = f32>) -> Seasons {
        let mut s = Seasons { made: Table::filled(1, [UNSEEN; 12]), ahead: Table::filled(1, 0.0), peak: Table::filled(1, 0.0), reaped: Table::filled(1, reaped) };
        for (n, made) in months.into_iter().enumerate() { note(&mut s.made[GoodId::new(0)], n % 12, made); }
        s
    }
    fn on_the_first_of(s: &Seasons, month: usize) -> f32 { weeks_ahead(&s.year(GoodId::new(0)), month % 12, 0.0) }

    #[test]
    fn nails_come_all_the_time() {
        for months in 1..30 { assert!(on_the_first_of(&lived([0.0; 12], vec![5.0; months]), months) < 0.01, "after {months} months"); }
        // And also those that were first made in March.
        let late = lived([0.0; 12], [0.0, 0.0, 5.0, 5.0, 5.0]);
        assert!(on_the_first_of(&late, 5) < 0.01);
    }

    #[test]
    fn corn_comes_in_august() {
        let mut reaped = [0.0; 12];
        (reaped[7], reaped[8]) = (2.0, 1.0);
        // In the spring it has to last until August, before anybody has seen a harvest and after.
        let year = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 800.0, 400.0, 0.0, 0.0, 0.0];
        for months in [0, 2, 14] {
            let weeks = on_the_first_of(&lived(reaped, year.into_iter().cycle().take(months)), 2);
            assert!((weeks - 5.0 * 52.0 / 12.0).abs() < 1.0, "{weeks} weeks after {months} months");
        }
    }

    #[test]
    fn ice_is_learnt_in_a_year() {
        let ice = lived([0.0; 12], [9.0, 6.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 9.0]);
        assert!(on_the_first_of(&ice, 2) > 35.0);
    }
}
