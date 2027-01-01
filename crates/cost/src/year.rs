//! The year of work: on how many days people work, and how long such a day is.
//!
//! It is held here, and everybody asks here, so that a wage, a machine and a mill reckon with the same
//! year. What it comes to in a town follows from three things:
//!
//! * **the days** go by custom, and custom by what people want (`people`, hours.rs): in 1750 the church
//!   keeps some days and Saint Monday others, and they are given up where another day's pay buys what
//!   people would sooner have than rest. Later the Saturday goes, and some weeks in summer. It stands on
//!   the board ([`board::YearOfWork`]), town by town;
//! * **the hours** of a day that is worked go by what is agreed with whoever hires, which is as long as
//!   he likes until those who work may agree among themselves. That stands there as well;
//! * **the law** can shorten both, from the day on which it is in force ([`under_law`]). It makes no day
//!   longer: nobody has to stay as long as they may be kept.
//!
//! Whoever works by daylight has more hours in June than in December ([`by_daylight`]), and in the
//! harvest nobody keeps his Mondays (`people`, hours.rs).
//!
//! The books pay by the hour a day on six days of every week, whatever the days are. So most who ask want
//! the hours of the whole year, or its mean day ([`day_hours`]).

use crate::given::{DAYLIGHT, WORKED_DAY, YEAR_HOURS};
use base::*;
use board::{Custom, Look, YearOfWork};

/// Days on which people could work in a year: all but the Sundays.
pub const WORK_DAYS: f64 = books::WORKING_DAYS as f64 * rate::WEEKS_IN_YEAR;

/// The year of an old country in which nobody has asked himself anything yet.
pub fn usual_year(givens: &Givens) -> YearOfWork {
    let year = givens.get(&YEAR_HOURS).max(1.0);
    // A year can be set so long that such days do not fill it. Then the days are longer.
    let hours = givens.get(&WORKED_DAY).max(year / WORK_DAYS);
    let off = WORK_DAYS - year / hours;
    let church = off.min(givens.get(&crate::given::CHURCH_DAYS));
    YearOfWork { hours: hours as f32, church: church as f32, mondays: (off - church) as f32, saturdays: 0.0, holidays: 0.0 }
}

/// What the law leaves of a custom: `most` is the longest day it allows, `free` the days in a year that
/// it gives to everybody.
pub fn under_law(custom: YearOfWork, most: Option<f64>, free: Option<f64>) -> YearOfWork {
    let mut year = custom;
    if let Some(most) = most.filter(|h| *h > 0.0) { year.hours = year.hours.min(most as f32); }
    // A day that is free by custom is not given twice.
    let lacks = free.unwrap_or(0.0) as f32 - (year.church + year.mondays + year.holidays);
    if lacks > 0.0 { year.holidays += lacks; }
    year
}

/// The year of a town as the board has it, under the law in force there: of the board itself, or of its three pages for whoever writes
/// while others do.
pub fn year_on<'a>(givens: &Givens, on: impl Into<Custom<'a>>, town: TownId) -> YearOfWork {
    let on = on.into();
    let custom = on.living.get(town).map(|l| l.year).filter(|y| y.hours > 0.0).unwrap_or_else(|| usual_year(givens));
    let law = |what: &str| on.effects.to(Some(town), what, None);
    under_law(custom, law("law.day_hours"), law("law.free_days"))
}

/// The year of work in a town, by its custom and the law that is in force there.
pub fn year(look: &Look, town: TownId) -> YearOfWork { year_on(look.givens, look.board, town) }

/// Hours that somebody in full work is at it in a town. So many a machine runs, in one shift.
pub fn year_hours(look: &Look, town: TownId) -> ByYear<f64> { year(look, town).all().max(ByYear::of(1.0)) }

/// Hours of a full day in a town: those of the year over all days but Sundays, so that days on which
/// nobody works are in it. The books pay by it.
pub fn day_hours(look: &Look, town: TownId) -> f64 { year(look, town).all().0 / WORK_DAYS }
pub fn day_hours_on<'a>(givens: &Givens, on: impl Into<Custom<'a>>, town: TownId) -> f64 { year_on(givens, on, town).all().0 / WORK_DAYS }

/// How much longer than on the mean of the year a day is for whoever works by daylight, on this day in
/// this land: about eleven hours in an English summer and nine in winter, where the mean is ten.
pub fn by_daylight(look: &Look) -> f64 {
    // How high the sun stands at noon goes by the day of the year, and how long it is up by that and by
    // the latitude.
    const TILT: f64 = 23.44;
    const EQUINOX: f64 = 80.0;
    let lat = (look.land.region.middle.lat as f64).clamp(-65.0, 65.0).to_radians();
    let sun = TILT.to_radians() * maths::sin(maths::TAU * (look.day.of_year() as f64 - EQUINOX) / rate::YEAR);
    let tan = |x: f64| maths::sin(x) / maths::cos(x);
    // The part of the day beyond half of it that the sun is up. The arc of a half day by its sine, which
    // is as good as exact for all but the last degrees of the pole.
    let over = (tan(lat) * tan(sun)).clamp(-1.0, 1.0);
    1.0 + look.given(&DAYLIGHT) * over
}

/// The same for the whole region: the mean of its people. For whoever reckons for all towns at once.
pub fn usual_day<'a>(givens: &Givens, on: impl Into<Custom<'a>>) -> f64 {
    let on = on.into();
    mean_day(givens, on, |town| day_hours_on(givens, on, town))
}

fn mean_day(givens: &Givens, on: Custom, hours_in: impl Fn(TownId) -> f64) -> f64 {
    let (mut hours, mut people) = (0.0, 0.0);
    for (id, t) in on.towns_alive() {
        let n = t.everybody() as f64;
        hours += hours_in(id) * n;
        people += n;
    }
    if people > 0.0 { hours / people } else { usual_year(givens).all().0 / WORK_DAYS }
}

/// Hours of a full day in every town and on the mean, worked out once: for whoever asks it of each works and each plan while the board is being written.
pub struct DayHours { towns: Table<TownId, f64>, elsewhere: f64, pub usual: f64 }

impl DayHours {
    pub fn on(givens: &Givens, on: Custom) -> DayHours {
        let rows = on.towns.len().max(on.living.len()).max(on.effects.towns.len());
        let towns: Table<TownId, f64> = Table::from_vec((0..rows).map(|t| day_hours_on(givens, on, TownId::new(t))).collect());
        let usual = mean_day(givens, on, |town| towns[town]);
        // Where there is no town by that number nobody has a custom yet, and the law of the region holds.
        DayHours { elsewhere: day_hours_on(givens, on, TownId::new(rows)), towns, usual }
    }
    pub fn of(&self, town: TownId) -> f64 { self.towns.get(town).copied().unwrap_or(self.elsewhere) }
}
