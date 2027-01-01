//! What is told of the day and of the year at the pace at which the years go by.
//!
//! Nobody can follow a night that lasts a tenth of a second, or a harvest in two. So each pace tells what can be seen at it:
//!
//! | A year takes | Night and day | Seasons | Fields |
//! |---|---|---|---|
//! | about an hour | the true ones: the sun goes with the calendar | true | true |
//! | some minutes, or one | a day of some minutes by the clock on the wall, as light only | true | true |
//! | some twenty seconds | none, an afternoon | snow, leaves and grass | stand in early summer |
//! | less | none | none, early summer | stand in early summer |
//!
//! It goes by the pace that is really kept and not by the button, for a large country lives its fastest year in minutes. What
//! the player holds by hand is held at any pace. Where the clock stands still the year is told as it is, and the sun rests,
//! though not in the night.

/// The hour of the light as long as nobody asks for another: the middle of an afternoon.
pub(crate) const AFTERNOON: f32 = 14.53;
/// Early summer, in shares of a year, north and south of the equator.
const EARLY_SUMMER: [f32; 2] = [0.44, 0.94];
/// Seconds of a year above which the sun goes with the calendar, above which the work in the fields can be followed, and above which
/// winter and summer can be told apart.
const LIMITS: [f32; 3] = [900.0, 36.0, 13.0];
/// So much further a pace has to go to be counted as another again: a computer is now faster and now slower.
const SURELY: f32 = 1.2;
/// Seconds in which the picture goes over from one way of telling to the other.
const OVER_S: f32 = 2.5;
/// Seconds of a day that is told by the clock on the wall. The nights are short.
const DAY_S: f32 = 300.0;
const NIGHT_SHARE: f32 = 0.2;
/// From when to when it is night by that clock.
const DAWN: f32 = 6.0;
const DUSK: f32 = 20.0;

/// How much can be followed, from all of it down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Follows { Hours, #[default] Weeks, Months, Years }

pub(crate) struct Pace {
    follows: Follows,
    /// How far the land has gone over from the true season to early summer, and the fields, 0 to 1.
    season: f32,
    fields: f32,
    /// The hour of the light.
    hour: f32,
    /// How much of it is seen: at nought it is an afternoon, whatever the hour.
    daylight: f32,
    /// The day on show, and the seconds since it began.
    day: (i32, f32),
}

/// What the running has to say before each picture.
pub(crate) struct Now {
    /// Seconds a year takes. None where the clock stands still.
    pub a_year: Option<f32>,
    pub day: i32,
    /// What the player wants to see at all: seasons, and night and day.
    pub wants: [bool; 2],
}

impl Default for Pace {
    fn default() -> Pace { Pace { follows: Follows::Weeks, season: 0.0, fields: 0.0, hour: AFTERNOON, daylight: 0.0, day: (0, 0.0) } }
}

impl Pace {
    /// True while anything is still on its way.
    pub fn go_on(&mut self, now: &Now, seconds: f32) -> bool {
        if let Some(a_year) = now.a_year { self.follows = of(a_year, self.follows); }
        // A land that stands still can be looked at as it is.
        let follows = if now.a_year.is_some() { self.follows } else { Follows::Weeks.min(self.follows) };
        let toward = |x: f32, to: bool| if to { (x + seconds / OVER_S).min(1.0) } else { (x - seconds / OVER_S).max(0.0) };
        let before = (self.season, self.fields, self.hour, self.daylight);
        self.season = toward(self.season, !now.wants[0] || follows >= Follows::Years);
        self.fields = toward(self.fields, !now.wants[0] || follows >= Follows::Months);
        self.day = if self.day.0 == now.day { (now.day, self.day.1 + seconds) } else { (now.day, 0.0) };
        let tells = now.wants[1] && follows <= Follows::Weeks;
        match now.a_year {
            Some(a_year) if tells && follows == Follows::Hours => {
                let a_day = a_year / base::calendar::DAYS_IN_YEAR as f32;
                let to = 24.0 * (self.day.1 / a_day).clamp(0.0, 1.0);
                // Where the hour is another than the calendar has it the sun hurries there, and always onward.
                let off = (to - self.hour).rem_euclid(24.0);
                let pace = 24.0 / a_day * seconds;
                self.hour = (self.hour + if off > 20.0 { 0.0 } else { off.min(pace * 1.6) }).rem_euclid(24.0);
            }
            Some(_) if tells => self.hour = on(self.hour, seconds),
            // Nobody has to look at a land in the dark because he stopped the clock.
            None if tells && is_night(self.hour) => self.hour = on(self.hour, seconds * 12.0),
            _ => {}
        }
        self.daylight = toward(self.daylight, tells && (now.a_year.is_some() || self.daylight > 0.0));
        before != (self.season, self.fields, self.hour, self.daylight)
    }

    /// The season that is shown, and that of the fields, where it really is this one. And whether they are no longer the true ones.
    pub fn season(&self, real: f32, south: bool) -> ([f32; 2], bool) {
        let summer = EARLY_SUMMER[usize::from(south)];
        // By the shorter way round the year.
        let off = (summer - real + 0.5).rem_euclid(1.0) - 0.5;
        let gone = |share: f32| (real + off * share * share * (3.0 - 2.0 * share)).rem_euclid(1.0);
        ([gone(self.season), gone(self.fields.max(self.season))], self.season > 0.0)
    }

    /// The hour of the light. None is that of an afternoon.
    pub fn hour(&self) -> Option<f32> {
        let share = self.daylight * self.daylight * (3.0 - 2.0 * self.daylight);
        // From the night there the sun goes on to the afternoon, and is not turned back.
        let off = if self.hour < AFTERNOON { self.hour - AFTERNOON } else if self.hour > 21.0 { self.hour - 24.0 - AFTERNOON } else { self.hour - AFTERNOON };
        (share > 0.0).then(|| (AFTERNOON + off * share).rem_euclid(24.0))
    }
}

fn is_night(hour: f32) -> bool { !(DAWN + 1.5..DUSK - 1.5).contains(&hour) }

/// The hour some seconds later, by the clock on the wall.
fn on(hour: f32, seconds: f32) -> f32 {
    let (day, night) = ((DUSK - DAWN) / (DAY_S * (1.0 - NIGHT_SHARE)), (24.0 - DUSK + DAWN) / (DAY_S * NIGHT_SHARE));
    (hour + seconds * if (DAWN..DUSK).contains(&hour) { day } else { night }).rem_euclid(24.0)
}

/// What can be followed where a year takes so long. `was` is kept until the pace is surely another.
fn of(a_year: f32, was: Follows) -> Follows {
    let at = |a_year: f32| match a_year {
        s if s >= LIMITS[0] => Follows::Hours,
        s if s >= LIMITS[1] => Follows::Weeks,
        s if s >= LIMITS[2] => Follows::Months,
        _ => Follows::Years,
    };
    let (slower, faster) = (at(a_year / SURELY), at(a_year * SURELY));
    // Both agree that it is another one, to the same side.
    if slower < was { slower } else if faster > was { faster } else { was }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(pace: &mut Pace, a_year: Option<f32>, seconds: f32) {
        for k in 0..(seconds / 0.05) as i32 { pace.go_on(&Now { a_year, day: a_year.map_or(0, |a| (k as f32 * 0.05 / a * 365.0) as i32), wants: [true, true] }, 0.05); }
    }

    #[test]
    fn each_pace_tells_what_can_be_seen_at_it() {
        let winter = 0.02;
        let mut pace = Pace::default();
        run(&mut pace, Some(60.0), 5.0);
        assert_eq!(pace.season(winter, false), ([winter; 2], false));
        assert!(pace.hour().is_some());
        run(&mut pace, Some(20.0), 5.0);
        let ([season, fields], _) = pace.season(winter, false);
        assert!(season == winter && (fields - 0.44).abs() < 1e-3 && pace.hour().is_none());
        run(&mut pace, Some(3.0), 5.0);
        assert!((pace.season(winter, false).0[0] - 0.44).abs() < 1e-3 && (pace.season(winter, true).0[0] - 0.94).abs() < 1e-3);
        // Whoever stops the clock sees the winter that it is.
        run(&mut pace, None, 5.0);
        assert_eq!(pace.season(winter, false).0, [winter; 2]);
        assert!(pace.hour().is_none());
    }

    #[test]
    fn a_pace_that_wavers_changes_nothing() {
        let mut pace = Pace::default();
        run(&mut pace, Some(20.0), 5.0);
        for a_year in [12.0, 14.0, 11.5, 15.0, 30.0, 38.0] { run(&mut pace, Some(a_year), 1.0); assert_eq!(pace.follows, Follows::Months, "{a_year}"); }
        run(&mut pace, Some(8.0), 1.0);
        assert_eq!(pace.follows, Follows::Years);
    }

    #[test]
    fn nobody_is_left_in_the_dark() {
        let mut pace = Pace::default();
        run(&mut pace, Some(60.0), 120.0);
        assert!(is_night(pace.hour().expect("by the clock")));
        run(&mut pace, None, 15.0);
        assert!(!is_night(pace.hour().expect("it stays")));
    }
}
