//! Days. Every year has 365 of them and there are no leap years; weeks run on
//! across the turn of a year, so no year begins with a jolt.

use crate::chance::Chance;
use serde::{Deserialize, Serialize};
use std::ops::{Add, Sub};

pub const FIRST_YEAR: i32 = 1750;
pub const DAYS_IN_YEAR: i32 = 365;
const MONTH_STARTS: [i32; 13] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, 365];

/// Days since the first of January 1750. The years a region is lived in before
/// its first day are below nought. Nothing assumes a last day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Day(pub i32);

/// January is 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Month(pub u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    pub year: i32,
    pub month: Month,
    /// From 1.
    pub day: u8,
    /// Which week of the month, from 1.
    pub week: u8,
}

/// Seasons go by the sun, so they are turned round south of the equator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Season { Winter, Spring, Summer, Autumn }

impl Day {
    pub const FIRST: Day = Day(0);
    pub fn of(year: i32, month: Month, day: u8) -> Day {
        Day((year - FIRST_YEAR) * DAYS_IN_YEAR + MONTH_STARTS[month.0 as usize] + day as i32 - 1)
    }
    pub fn year(self) -> i32 {
        FIRST_YEAR + self.0.div_euclid(DAYS_IN_YEAR)
    }
    /// 0 to 364.
    pub fn of_year(self) -> i32 {
        self.0.rem_euclid(DAYS_IN_YEAR)
    }
    pub fn date(self) -> Date {
        let d = self.of_year();
        let m = (1..=12).find(|&m| d < MONTH_STARTS[m]).unwrap_or(12) - 1;
        let day = (d - MONTH_STARTS[m] + 1) as u8;
        Date { year: self.year(), month: Month(m as u8), day, week: (day - 1) / 7 + 1 }
    }
    pub fn month(self) -> Month {
        self.date().month
    }
    /// Months since January 1750.
    pub fn month_count(self) -> i32 {
        let d = self.date();
        (d.year - FIRST_YEAR) * 12 + d.month.0 as i32
    }
    pub fn of_month_count(months: i32) -> Day {
        Day::of(FIRST_YEAR + months.div_euclid(12), Month(months.rem_euclid(12) as u8), 1)
    }
    /// 0 to 6, running on across years.
    pub fn of_week(self) -> i32 {
        self.0.rem_euclid(7)
    }
    pub fn is_month_end(self) -> bool {
        (self + 1).date().day == 1
    }
    pub fn is_year_end(self) -> bool {
        self.of_year() == DAYS_IN_YEAR - 1
    }
    pub fn years_since(self, then: Day) -> f64 {
        (self.0 - then.0) as f64 / DAYS_IN_YEAR as f64
    }
    /// How far through its month this day is, for values that glide between months.
    pub fn through_month(self) -> f64 {
        let d = self.date();
        (d.day as f64 - 0.5) / d.month.days() as f64
    }

    /// Is this the day on which `who` does `why`, which each does once in `every` days?
    ///
    /// The day is drawn again in every round, so one in `every` of them acts on any
    /// day, a different lot each time, and nobody is always first. `who` must already
    /// be narrowed to the actor ([`Chance::who`]).
    pub fn is_turn_of(self, who: Chance, every: i32, why: &str) -> bool {
        if every <= 1 {
            return true;
        }
        let round = self.0.div_euclid(every);
        let drawn = who.why(why).nth(round as i64).below(every as u64) as i32;
        self.0.rem_euclid(every) == drawn
    }
}

impl Month {
    pub fn days(self) -> i32 {
        MONTH_STARTS[self.0 as usize + 1] - MONTH_STARTS[self.0 as usize]
    }
    pub fn next(self) -> Month {
        Month((self.0 + 1) % 12)
    }
    pub fn season(self, south: bool) -> Season {
        let m = if south { (self.0 + 6) % 12 } else { self.0 };
        match m {
            11 | 0 | 1 => Season::Winter,
            2..=4 => Season::Spring,
            5..=7 => Season::Summer,
            _ => Season::Autumn,
        }
    }
}

impl Add<i32> for Day {
    type Output = Day;
    fn add(self, days: i32) -> Day { Day(self.0 + days) }
}
impl Sub<i32> for Day {
    type Output = Day;
    fn sub(self, days: i32) -> Day { Day(self.0 - days) }
}
impl Sub for Day {
    type Output = i32;
    fn sub(self, o: Day) -> i32 { self.0 - o.0 }
}
