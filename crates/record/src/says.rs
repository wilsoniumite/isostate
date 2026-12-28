//! What a record says, as a few numbers: for finding out whether two programs lived the same history.
//!
//! [`World::fingerprint`](../world/struct.World.html) is taken over the bytes that are kept, so it says "another history" as
//! soon as somebody keeps the same things in another form. These numbers are taken over what the record
//! *tells*: every figure of a month with its place, by the name of its measure, and every happening. Whoever moves a
//! field, drops one or raises `world::FORM` leaves them as they are.
//!
//! Read out of the finished pages and not from the sight, so they hold for what anybody could ever ask, and are as coarse
//! as that: a difference in the last bit of a price shows when it has grown to a thousandth part.
//!
//! What does not count: how a page is cut and pressed; how many rows a list has beyond the last that says something;
//! figures that are worked out from two others; the order in which things of one day were told; and how the years are folded from their months,
//! since a year says nothing that its months do not.

use crate::pack::{Sheet, columns, is_kept, is_pairs, kind, tiles};
use crate::place::Level;
use crate::{Over, Page, Record, pairs};
use base::*;
use board::Happening;
use rayon::prelude::*;

/// What is said by one measure in one month. Two records agree on it when the numbers are the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Says {
    /// The key of the measure, or [`HAPPENED`].
    pub what: &'static str,
    /// Of every place.
    pub all: u64,
    /// Of towns, of what lies between them, and of the region only: the same also where works, families or fields have other numbers
    /// than they had, as long as they are as many and do the same.
    pub towns: u64,
}

/// Stands for all that happened, beside the figures.
pub const HAPPENED: &str = "happenings";

/// The last days of the months of a year that are written down by themselves.
pub(crate) fn months(r: &Record, year: i32) -> Vec<Day> { r.months.iter().filter(|p| p.day.year() == year && p.day.is_month_end()).map(|p| p.day).collect() }

/// Nothing if that month is not written down by itself.
pub(crate) fn says(r: &Record, month: Day) -> Vec<Says> {
    let Some(page) = r.months.iter().find(|p| p.day == month) else { return Vec::new() };
    let base = page.base.and_then(|b| r.months.iter().find(|p| p.day == b));
    // The three columns of a measure stand one after another.
    let list: Vec<_> = columns().collect();
    let mut out: Vec<Says> = list
        .par_chunk_by(|a, b| a.1 == b.1)
        .filter(|of_one| is_kept(of_one[0].2))
        .map(|of_one| {
            let m = of_one[0].2;
            let (mut all, mut towns) = (key_of(m.key), key_of(m.key));
            for &(column, _, _, level) in of_one {
                let n = column_says(page, base, column, m, level);
                all = all.and(n);
                if !(level == Level::Place && is_small(m.over)) { towns = towns.and(n); }
            }
            Says { what: m.key, all: all.0, towns: towns.0 }
        })
        .collect();
    let first = Day::of(month.year(), month.month(), 1);
    out.push(happened(r.told.between(first - 1, month)));
    out
}

/// Places that are named by a number of their own, given in the order in which they came.
fn is_small(over: Over) -> bool { matches!(over, Over::Tracts | Over::Links | Over::Works | Over::Groups | Over::Banks | Over::Beds | Over::GroupWants) }

fn column_says(page: &Page, base: Option<&Page>, column: usize, m: &crate::Measure, level: Level) -> u64 {
    let sheet = Sheet(&page.packed);
    let mut key = Key(level as u64);
    if is_pairs(m, level) {
        pairs::each(sheet, column, 0, u64::MAX, |name, v| key = key.and(name).and(v.to_bits() as u64));
        return key.0;
    }
    let (rows, cols, _) = sheet.head(column);
    let how = kind(m, level);
    for t in tiles(rows, cols, how) {
        let mut codes = vec![0u32; t.high * t.broad];
        sheet.lay(column, how, base.map(|b| Sheet(&b.packed)), t, &mut codes);
        for (i, code) in codes.iter().enumerate().filter(|c| *c.1 != 0) {
            key = key.and(((t.row + i / t.broad) as u64) << 32 | (t.col + i % t.broad) as u64).and(*code as u64);
        }
    }
    key.0
}

fn happened(list: &[Happening]) -> Says {
    // Added up, so that it is one whichever of two on one day was told first.
    let (mut all, mut towns) = (0u64, 0u64);
    for h in list {
        let kind = format!("{} {:?} {:?}", h.day.0, h.what, h.said.word);
        towns = towns.wrapping_add(key_of(&kind).0);
        all = all.wrapping_add(key_of(&format!("{kind} {:?} {:?} {:?} {:?} {:08x}", h.of, h.at, h.said.args, h.because, h.weight.to_bits())).0);
    }
    Says { what: HAPPENED, all, towns }
}
