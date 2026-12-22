//! The calendar on the clock: months, the named speeds, and the arithmetic
//! between the clock's number and a date. Plain functions, so they can be
//! tested without a window.
//!
//! The clock (`Timeline::t`) counts years. Its whole part is the year's end
//! whose picture is on the map: 0 is the end of the first year, since a game
//! opens with its first year played and the island is redrawn once a year.
//! The part after the point is how far the year after that has gone. So a
//! clock at 33.21 in a game begun in 1750 shows the island as 1783 left it,
//! and stands in March 1784: `date` says so.
//!
//! The simulation has months and nothing shorter. How far through its month
//! the clock stands (`Date::part`) is the clock's own, shown as a small bar
//! and never named as a week or a day.

pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// One of the clock's speeds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Speed {
    /// what its button says
    pub name: &'static str,
    /// years a second
    pub rate: f32,
    /// what goes by at it, for the line under the date
    pub pace: &'static str,
}

/// The clock's speeds, slowest first: a few named steps, never a slider. The
/// slowest lets a month be read as it goes by; the fastest still crosses the
/// three centuries to 2050 in a few minutes (`crossing` says how long each takes).
pub const SPEEDS: [Speed; 5] = [
    Speed { name: "Slow", rate: 1.0 / 24.0, pace: "a month every two seconds" },
    Speed { name: "Steady", rate: 1.0 / 12.0, pace: "a month a second" },
    Speed { name: "Brisk", rate: 0.25, pace: "a season a second" },
    Speed { name: "Fast", rate: 1.0, pace: "a year a second" },
    Speed { name: "Fastest", rate: 2.0, pace: "two years a second" },
];

/// The speed a game starts at: a month a second.
pub const START_SPEED: f32 = SPEEDS[1].rate;

/// The button a speed belongs to, if it is one of theirs.
pub fn speed_at(rate: f32) -> Option<&'static Speed> {
    SPEEDS.iter().find(|s| (s.rate - rate).abs() < 1e-4)
}

/// A speed as the log and a note say it: its button's name, or so many years a second.
pub fn speed_said(rate: f32) -> String {
    speed_at(rate).map_or(format!("{rate} years a second"), |s| s.name.to_string())
}

/// The next of the buttons' speeds above or below `rate`, for the Up and Down
/// keys: the keys land on a button, so one of them is always lit.
pub fn step_speed(rate: f32, faster: bool) -> f32 {
    let (first, last) = (SPEEDS[0].rate, SPEEDS[SPEEDS.len() - 1].rate);
    if faster {
        SPEEDS.iter().map(|s| s.rate).find(|&v| v > rate + 1e-4).unwrap_or(last)
    } else {
        SPEEDS.iter().rev().map(|s| s.rate).find(|&v| v < rate - 1e-4).unwrap_or(first)
    }
}

/// How fast the clock has gone lately, against the speed asked of it: the
/// line under the date says the pace of the speed's button while the clock
/// keeps it, and the pace it reaches when the simulation holds it back (21
/// December 2026: Fastest said "two years a second" where a year of 2000 took
/// three). Fed each frame the clock runs (`feed`), forgotten when it stops or
/// jumps (`forget`).
#[derive(Default, Debug, Clone)]
pub struct Reached {
    /// (seconds of real time, the clock) at each frame lately, oldest first
    seen: std::collections::VecDeque<(f64, f32)>,
    /// the speed it was asked for
    asked: f32,
    /// whether the line says the pace reached
    held: bool,
    /// the pace a year should go at (`YearWork::year`)
    year: f32,
}

/// How far back the pace reached is read, in seconds: long enough to take in
/// several years' turns, at which the clock stands while the year is worked
/// out (a year of 2000 took 3 s on a quiet machine and 20 on a busy one); over
/// a few seconds the clock reads as either its rush through the months or its
/// stand at the turn.
pub const REACHED_OVER: f64 = 30.0;
/// The least the pace reached is read over, in seconds.
pub const REACHED_LEAST: f64 = 4.0;
/// The line says the pace reached once the clock goes slower than this share
/// of the speed asked, and the button's pace again once it is back above `KEPT`.
const SLOWER: f32 = 0.85;
const KEPT: f32 = 0.95;

impl Reached {
    /// The clock at `t` after `secs` of real time, asked for `asked` years a second, where a year
    /// should go at `year` (`YearWork::year`).
    pub fn feed(&mut self, secs: f64, t: f32, asked: f32, year: f32) {
        let jumped = self.seen.back().is_some_and(|&(_, last)| t < last || t - last > 1.0);
        if (asked - self.asked).abs() > 1e-6 || jumped {
            self.forget();
            self.asked = asked;
        }
        self.year = year;
        self.seen.push_back((secs, t));
        while self.seen.len() > 2 && secs - self.seen[1].0 >= REACHED_OVER {
            self.seen.pop_front();
        }
        if let Some(rate) = self.rate() {
            if rate < SLOWER * asked {
                self.held = true;
            } else if rate > KEPT * asked {
                self.held = false;
            }
        }
    }

    /// The clock stopped, or was put somewhere: what was seen goes.
    pub fn forget(&mut self) {
        self.seen.clear();
        self.held = false;
    }

    /// Years a second over the last `REACHED_OVER` seconds, once `REACHED_LEAST` have been seen.
    pub fn rate(&self) -> Option<f32> {
        let (&(s0, t0), &(s1, t1)) = (self.seen.front()?, self.seen.back()?);
        (s1 - s0 >= REACHED_LEAST).then(|| (t1 - t0) / (s1 - s0) as f32)
    }

    /// The pace reached, in words, where the simulation holds the clock back: "a year every 3.1
    /// seconds", "1.4 years a second"; None while the clock keeps the speed asked. In the first
    /// `REACHED_LEAST` seconds, before a pace reached can be read, the pace a year
    /// should go at.
    pub fn words(&self) -> Option<String> {
        match self.rate() {
            Some(rate) => self.held.then(|| pace_words(rate)),
            None => (!self.seen.is_empty() && self.year < SLOWER * self.asked).then(|| pace_words(self.year)),
        }
    }
}

/// A pace in years a second, in words, as the line under the date says it.
pub fn pace_words(rate: f32) -> String {
    if rate >= 0.995 {
        let r = (rate * 10.0).round() / 10.0;
        if r == 1.0 { "a year a second".to_string() } else { format!("{r} years a second") }
    } else if rate > 0.0 {
        let every = 1.0 / rate;
        let n = if every < 10.0 { format!("{:.1}", (every * 10.0).round() / 10.0) } else { format!("{}", every.round()) };
        format!("a year every {n} seconds")
    } else {
        "waiting for the year".to_string()
    }
}

/// How long the clock takes over `years` at a speed, in seconds, if the
/// simulation keeps up and nothing stops it.
pub fn crossing(years: usize, rate: f32) -> f32 {
    years as f32 / rate
}

/// A number and its noun, agreeing: "1 year", "149 years". The noun is
/// given in the singular and takes an s for any other number.
pub fn count(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

/// A length of time in the largest two units that matter: "2 hours", "1 hour
/// 15 minutes", "2 minutes 30 seconds", "75 seconds".
pub fn length_words(secs: f32) -> String {
    let s = secs.round() as u64;
    let unit = |n: u64, word: &str| count(n as usize, word);
    let two = |a: u64, aw: &str, b: u64, bw: &str| if b == 0 { unit(a, aw) } else { format!("{} {}", unit(a, aw), unit(b, bw)) };
    if s >= 3600 {
        let minutes = s / 60 + u64::from(s % 60 >= 30);
        two(minutes / 60, "hour", minutes % 60, "minute")
    } else if s >= 120 {
        two(s / 60, "minute", s % 60, "second")
    } else {
        unit(s, "second")
    }
}

/// Twelfths are not whole in binary, so a clock set to the start of a month
/// may stand a hair before it: this much of a month is forgiven.
const SLACK: f32 = 0.01;

/// The month the clock stands in, 0 for January, and how far through it, 0 to 1.
pub fn month_of(t: f32) -> (usize, f32) {
    let m = (t - t.floor()) * 12.0;
    let month = ((m + SLACK).floor() as usize).min(11);
    (month, (m - month as f32).clamp(0.0, 1.0))
}

/// The clock at the start of month `month` (0 to 12; 12 is the next year's turn) after year's end `k`.
pub fn at(k: usize, month: usize) -> f32 {
    k as f32 + month as f32 / 12.0
}

/// The clock's whole number at January of `year`, in a run whose first year is
/// `y0`: the year's end before it. A year before the clock's first January is
/// that January.
pub fn january(y0: i32, year: i32) -> usize {
    (year - y0 - 1).max(0) as usize
}

/// Whether the clock stands on a year's turn: at it, not a moment before it
/// (a clock waiting for a year stands at the very end of its December).
pub fn on_turn(t: f32) -> bool {
    (t - t.floor()) * 12.0 < SLACK
}

/// The start of the month after the one the clock stands in.
pub fn next_month(t: f32) -> f32 {
    let (m, _) = month_of(t);
    at(t.floor() as usize, m + 1)
}

/// The month's place in the run's monthly series (0 is the first January):
/// the month the clock stands in, of the year after the year's end on the map.
pub fn series_month(t: f32) -> usize {
    (t.floor() as usize + 1) * 12 + month_of(t).0
}

/// A date on the calendar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Date {
    pub year: i32,
    /// 0 for January
    pub month: usize,
    /// how far through the month the clock stands, 0 to 1
    pub part: f32,
}

/// The date a clock at `t` stands on, in a run whose first year is `y0`.
pub fn date(y0: i32, t: f32) -> Date {
    let (month, part) = month_of(t);
    Date { year: y0 + t.floor() as i32 + 1, month, part }
}

/// "March 1784".
pub fn month_year(d: Date) -> String {
    format!("{} {}", MONTHS[d.month.min(11)], d.year)
}

/// The clock's time as the news is dated: years, with the part of the year after the point.
pub fn news_time(y0: i32, t: f32) -> f32 {
    y0 as f32 + t + 1.0
}

/// The month a piece of news is dated in: 1784.46 is "June 1784".
pub fn news_month(year: f32) -> String {
    let m = (((year - year.floor()) * 12.0).floor() as usize).min(11);
    format!("{} {}", MONTHS[m], year.floor() as i32)
}

/// How many months of the year in progress should have been asked of the
/// simulation by now: every month whose end the clock will reach within the
/// time the work takes. `into` is how far into the year the clock stands, in
/// years; `lead` how long before a month's end to ask for it and `lead_turn`
/// how long before the year's end to ask for December, which brings the
/// year's end with it and takes far longer. Never more than the twelve.
pub fn months_due(into: f32, lead: f32, lead_turn: f32) -> usize {
    if into < 0.0 {
        return 0;
    }
    let by_month = (((into + lead) * 12.0 + SLACK).floor() as usize).min(11);
    if into + lead_turn >= 1.0 - SLACK / 12.0 { 12 } else { by_month }
}

/// How many months should have been asked for with `months` of them in, where the clock has slowed
/// to the work's own pace: the next one before the one in hand is done, so that the thread never
/// waits. December is asked for only once November is in, a frame's wait: a month asked for cannot
/// be taken back, and a clock stopped after December was asked for is put on to January when the
/// year arrives (`game::settle`).
pub fn months_ahead(months: usize) -> usize {
    if months >= 11 { 12 } else { (months + 2).min(11) }
}

/// How long a month takes to work out, and a year's end with its December,
/// in seconds, before either has been timed: on the long side for a debug
/// build, so the first year of a game does not keep the clock waiting.
pub const MONTH_GUESS: f32 = 0.06;
pub const TURN_GUESS: f32 = 0.8;

/// How long before it is due to ask for a piece of the simulation's work, as
/// a part of a year: half as long again as the last such piece took (`took`,
/// in seconds; `guess` until one has been timed), and a tenth of a second for
/// the frames either side.
pub fn lead_years(took: Option<f32>, guess: f32, rate: f32) -> f32 {
    ((took.unwrap_or(guess) * 1.5 + 0.1) * rate).clamp(0.0, 1.0)
}

/// December's call, which brings the year's end with it, in ordinary months, before one has been
/// timed: 3.6 to 9 on planet 7 on a cloud machine, 5 to 9 through the window on eight processors
/// (docs/DEVLOG.md, 21 December 2026, "The clock rolls"). Rather too long than too short: a year
/// done early costs the clock nothing, and one done late leaves it standing.
const TURN_MONTHS: f32 = 6.0;

/// The part of a piece of work's length that is taken as still to do while it runs over the time
/// it was given, so that the clock slows into the end of December and does not run into it and
/// stand. Picked by hand: at 0.3 a year's end half as long again as the last one's is still under
/// half a second of a clock that stands, and a year worked out on time is never held up by it.
const STILL_TO_DO: f32 = 0.3;

/// How long each month's work took the last two times it was done, December's with the year's end:
/// what the clock goes by to say when the year in progress will be worked out.
#[derive(Clone, Copy, Default, Debug)]
pub struct YearWork {
    /// the last time and the time before it (the last time again, where there was only one)
    took: [Option<(f32, f32)>; 12],
    /// the last month timed, December left out
    month: Option<f32>,
}

impl YearWork {
    /// Month `month` (0 for January, 11 for December with the year's end) took `secs`.
    pub fn timed(&mut self, month: usize, secs: f32) {
        let took = &mut self.took[month.min(11)];
        *took = Some((secs, took.map_or(secs, |(last, _)| last)));
        if month < 11 {
            self.month = Some(secs);
        }
    }

    /// How long month `month` should take: as long as it took last year or the year before,
    /// whichever was the shorter. One month held up by the machine (thirteen seconds have been
    /// seen) would else slow the whole of the next year, which would be done long before the clock
    /// had gone through it, with orders refused all the while.
    fn guess(&self, month: usize) -> f32 {
        self.took[month].map(|(last, before)| last.min(before)).unwrap_or_else(|| {
            let ordinary = self.month.unwrap_or(MONTH_GUESS);
            if month < 11 { ordinary } else { (ordinary * TURN_MONTHS).max(TURN_GUESS) }
        })
    }

    /// How long the year's end should take with its December, once one has been timed.
    pub fn turn(&self) -> Option<f32> {
        self.took[11].map(|_| self.guess(11))
    }

    /// The pace of a whole year at the speed `asked`: that speed, or a year in the time its twelve
    /// months should take. What the line under the date says before a pace reached can be read;
    /// `pace` is the clock's own at one moment, and falls to nearly nothing in a month that runs
    /// over its time.
    pub fn year(&self, asked: f32) -> f32 {
        asked.min(1.0 / (0..12).map(|m| self.guess(m)).sum::<f32>().max(1e-3))
    }

    /// How fast the clock goes, in years a second: the speed asked, or, where the simulation cannot
    /// keep it, the pace that brings the clock to the end of each month still to come no sooner
    /// than that month is worked out, and to the end of December as the year is. Until 21 December
    /// 2026 it ran the months at the speed asked and stood at December's end, two seconds and more
    /// of every late year. `into` is how far into the year in progress the clock stands, in years,
    /// with `months` of its months in (12 when only the year's end is to come) and `spent` seconds
    /// gone on the next. Behind the year in progress (`into` below nought) the years are all there,
    /// and the speed asked is kept.
    pub fn pace(&self, asked: f32, into: f32, months: usize, spent: f32) -> f32 {
        if into < 0.0 {
            return asked;
        }
        let next = months.min(11);
        let now = self.guess(next);
        let mut due = (now - spent).max(STILL_TO_DO * now);
        let mut rate = asked;
        for month in next..12 {
            if month > next {
                due += self.guess(month);
            }
            rate = rate.min(((month + 1) as f32 / 12.0 - into).max(0.0) / due.max(1e-3));
        }
        rate
    }

    /// Where the clock stands, in years into the year in progress, a frame of `dt` seconds after
    /// it stood at `into`. A frame that begins behind the turn goes on past it at the new year's
    /// own pace: at the speed asked, two years a second, one frame would go through most of a
    /// January, and the clock would stand until that month was worked out.
    pub fn roll(&self, asked: f32, into: f32, dt: f32, months: usize, spent: f32) -> f32 {
        let past = into + dt * asked;
        if into < 0.0 && past > 0.0 {
            past / asked * self.pace(asked, 0.0, months, spent)
        } else {
            into + dt * self.pace(asked, into, months, spent)
        }
    }

    /// Seconds each month took the last time it was done, for a script to print.
    pub fn said(&self) -> String {
        self.took.iter().map(|t| t.map_or("-".to_string(), |(s, _)| format!("{s:.2}"))).collect::<Vec<_>>().join(" ")
    }
}

/// The furthest the clock may run with `months` months of the year after
/// year's end `latest` worked out: into the first month still to come, and
/// not past its end, so a month is never shown as over before it is.
pub fn frontier(latest: usize, months: usize) -> f32 {
    at(latest, (months + 1).min(12)) - 0.001
}

/// The clock's longest stand: the most real time it took over a tenth of a month, which counts a
/// crawl too slow to see as a stand. The bar under the date is a month wide, so at a tenth of a
/// month a stand is a bar that does not move. Fed each frame the clock runs.
#[derive(Default, Clone, Debug)]
pub struct Stands {
    /// (seconds, the clock) at each frame since the clock was a tenth of a month back
    seen: std::collections::VecDeque<(f64, f32)>,
    /// the longest so far, in seconds, and the clock where it was
    pub longest: (f32, f32),
    /// the longest of each year of the clock, by its whole part
    pub by_year: std::collections::BTreeMap<usize, f32>,
}

/// How far the clock must have gone for it not to have stood, in years: a tenth of a month.
pub const STIRS: f32 = 0.1 / 12.0;

impl Stands {
    pub fn feed(&mut self, secs: f64, t: f32) {
        if self.seen.back().is_some_and(|&(_, last)| t < last) {
            self.seen.clear();
        }
        self.seen.push_back((secs, t));
        while self.seen.len() > 2 && t - self.seen[1].1 >= STIRS {
            self.seen.pop_front();
        }
        // the time from when the clock was last a tenth of a month back (a stand still going on
        // is counted as it goes)
        let stood = (secs - self.seen[usize::from(t - self.seen[0].1 >= STIRS)].0) as f32;
        if stood > self.longest.0 {
            self.longest = (stood, t);
        }
        let year = self.by_year.entry(t.floor() as usize).or_default();
        *year = year.max(stood);
    }
}

/// A year takes at least this many seconds for the seasons to go by the date:
/// at the two slowest speeds they do, and above them they keep their own calm round.
pub const FOLLOW_YEAR_SECS: f32 = 12.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_says_the_pace_the_clock_reaches() {
        // at Fastest, two years a second, where a year takes three seconds to work out: the clock
        // runs the year's months at two years a second, then stands at the turn
        let mut r = Reached::default();
        let (mut secs, mut t) = (0.0f64, 0.0f32);
        for _ in 0..(60 * 60) {
            secs += 1.0 / 60.0;
            let into = (secs % 3.0) as f32;
            t = (secs / 3.0).floor() as f32 + (into * 2.0).min(1.0);
            r.feed(secs, t, 2.0, 2.0);
        }
        let rate = r.rate().unwrap();
        assert!((rate - 1.0 / 3.0).abs() < 0.1, "{rate}");
        assert_eq!(r.words().as_deref(), Some("a year every 3.0 seconds"));
        // a clock that keeps its speed says the button's own pace
        let mut k = Reached::default();
        for i in 0..600 {
            k.feed(i as f64 / 60.0, i as f32 / 60.0 / 12.0, 1.0 / 12.0, 1.0 / 12.0);
        }
        assert_eq!(k.words(), None);
        // and a jump back forgets what was seen
        k.feed(10.1, 0.0, 1.0 / 12.0, 1.0 / 12.0);
        assert_eq!((k.rate(), k.words()), (None, None));
        // before a pace reached can be read, a clock slowed to the work's pace says that one
        k.feed(10.2, 0.0, 1.0, 0.2);
        assert_eq!((k.rate(), k.words().as_deref()), (None, Some("a year every 5.0 seconds")));
        assert_eq!(pace_words(1.42), "1.4 years a second");
        assert_eq!(pace_words(1.0), "a year a second");
        assert_eq!(pace_words(0.05), "a year every 20 seconds");
        let _ = t;
    }

    #[test]
    fn the_clock_reads_as_a_month_and_a_year() {
        // the game opens with 1750 played: the clock at nought is the turn into 1751
        assert_eq!(month_year(date(1750, 0.0)), "January 1751");
        assert_eq!(month_year(date(1750, 33.21)), "March 1784");
        assert_eq!(month_year(date(1750, 33.999)), "December 1784");
        assert_eq!(month_year(date(1750, 34.0)), "January 1785");
        // every month of a late year, set from its number, reads back as itself
        for k in [0usize, 33, 149, 299] {
            for m in 0..12 {
                let d = date(1750, at(k, m));
                assert_eq!((d.year, d.month), (1750 + k as i32 + 1, m), "year's end {k}, month {m}");
                assert!(d.part < 0.02, "the start of a month is its start, got {}", d.part);
                // and the middle and the last frame of the month are still that month
                assert_eq!(date(1750, at(k, m) + 0.5 / 12.0).month, m);
                assert_eq!(date(1750, at(k, m) + 0.98 / 12.0).month, m);
            }
        }
        let d = date(1750, 33.0 + 2.5 / 12.0);
        assert!((d.part - 0.5).abs() < 0.01, "half way through March, got {}", d.part);
        // January of a year is where the clock reads it, and none comes before the first
        assert_eq!(month_year(date(1750, january(1750, 1800) as f32)), "January 1800");
        assert_eq!((january(1750, 1751), january(1750, 1750), january(1750, 1600)), (0, 0, 0));
    }

    #[test]
    fn next_goes_to_the_start_of_the_following_month_and_the_twelfth_is_the_turn() {
        let mut t = 33.0;
        for m in 1..=12 {
            t = next_month(t);
            assert!((t - (33.0 + m as f32 / 12.0)).abs() < 1e-4, "step {m}: {t}");
        }
        assert!(on_turn(t) && t.round() == 34.0);
        // the clock waiting at the end of December for its year is not on the turn yet
        assert!(!on_turn(frontier(33, 11)) && !on_turn(frontier(299, 11)));
        assert_eq!(date(1750, frontier(33, 11)).year, 1784);
        // from the middle of a month, the start of the next
        assert!((next_month(33.21) - (33.0 + 3.0 / 12.0)).abs() < 1e-4);
        assert!(on_turn(12.0) && on_turn(at(12, 12)) && !on_turn(12.05) && !on_turn(at(12, 11)));
    }

    #[test]
    fn the_series_month_is_the_month_on_the_clock() {
        // year's end 0 is 1750's: the months after it are the second year's
        assert_eq!(series_month(0.0), 12);
        assert_eq!(series_month(at(0, 11) + 0.01), 23);
        assert_eq!(series_month(at(33, 2)), 34 * 12 + 2);
    }

    #[test]
    fn news_is_dated_by_its_month() {
        assert_eq!(news_month(1784.46), "June 1784");
        assert_eq!(news_month(1784.0), "January 1784");
        assert_eq!(news_month(1784.95), "December 1784");
        // the clock in March 1784 has passed the news of February and not that of April
        let now = news_time(1750, at(33, 2) + 0.5 / 12.0);
        assert!(now > 1784.0 + 1.5 / 12.0 && now < 1784.0 + 3.5 / 12.0, "{now}");
    }

    #[test]
    fn the_speeds_are_a_few_named_steps_from_a_readable_month_to_decades_a_minute() {
        assert!(SPEEDS.windows(2).all(|w| w[0].rate < w[1].rate));
        // the slowest: a month in two seconds; the top: a year or more a second
        assert!((1.0 / (SPEEDS[0].rate * 12.0) - 2.0).abs() < 1e-4);
        assert!(SPEEDS[SPEEDS.len() - 1].rate >= 1.0);
        assert_eq!(speed_at(START_SPEED).map(|s| s.name), Some("Steady"));
        assert_eq!(speed_at(0.6), None);
        // the keys go from button to button and stop at the ends
        let rates: Vec<f32> = SPEEDS.iter().map(|s| s.rate).collect();
        for w in rates.windows(2) {
            assert_eq!(step_speed(w[0], true), w[1]);
            assert_eq!(step_speed(w[1], false), w[0]);
        }
        assert_eq!(step_speed(rates[4], true), rates[4]);
        assert_eq!(step_speed(rates[0], false), rates[0]);
        // from a speed that is no button's, onto the next one
        assert_eq!(step_speed(0.5, true), 1.0);
        assert_eq!(step_speed(0.5, false), 0.25);
    }

    #[test]
    fn how_long_the_centuries_take_at_each_speed() {
        // 1750 to 1900, and on to 2050
        let took: Vec<(String, String)> = SPEEDS.iter().map(|s| (length_words(crossing(150, s.rate)), length_words(crossing(300, s.rate)))).collect();
        let want = [("1 hour", "2 hours"), ("30 minutes", "1 hour"), ("10 minutes", "20 minutes"), ("2 minutes 30 seconds", "5 minutes"), ("75 seconds", "2 minutes 30 seconds")];
        for (i, (a, b)) in want.iter().enumerate() {
            assert_eq!((took[i].0.as_str(), took[i].1.as_str()), (*a, *b), "{}", SPEEDS[i].name);
        }
        assert_eq!(length_words(7169.0), "1 hour 59 minutes");
        assert_eq!(length_words(7170.0), "2 hours");
        assert_eq!(length_words(4500.0), "1 hour 15 minutes");
        assert_eq!(length_words(1.0), "1 second");
    }

    #[test]
    fn a_number_and_its_noun_agree() {
        // a game opened with --advance 149 said "the 1 years to 1900" when it opened
        assert_eq!((count(1, "year"), count(0, "year"), count(149, "year")), ("1 year".to_string(), "0 years".to_string(), "149 years".to_string()));
    }

    #[test]
    fn months_are_asked_for_late_but_in_time() {
        // nothing timed yet: a guess, and at a month a second still nothing is asked for at the turn
        assert_eq!(months_due(0.0, lead_years(None, MONTH_GUESS, START_SPEED), lead_years(None, TURN_GUESS, START_SPEED)), 0);
        // a month takes 0.02 s to work out and the year's end 0.3 s
        let (month, turn) = (Some(0.02), Some(0.3));
        for s in SPEEDS {
            let (lead, lead_turn) = (lead_years(month, MONTH_GUESS, s.rate), lead_years(turn, TURN_GUESS, s.rate));
            // at the turn itself nothing is asked for until January is nearly over, at the slow speeds
            if s.rate <= 0.25 {
                assert_eq!(months_due(0.0, lead, lead_turn), 0, "{}", s.name);
                assert_eq!(months_due(0.5 / 12.0, lead, lead_turn), 0, "{}", s.name);
            }
            // every month has been asked for by the time the clock reaches its end
            for m in 0..12 {
                let end = (m + 1) as f32 / 12.0;
                assert!(months_due(end - 0.0001, lead, lead_turn) >= m + 1, "{}: month {m} is not asked for by its end", s.name);
                // and not a whole month before it is due, while the work is quick
                if s.rate <= 0.25 && m < 11 {
                    assert!(months_due(end - 1.0 / 12.0, lead, lead_turn) <= m, "{}: month {m} is asked for a month early", s.name);
                }
            }
            // December, with the year's end, is asked for earlier than a month would be
            let early = 1.0 - lead_turn;
            assert_eq!(months_due(early + 0.0001, lead, lead_turn), 12, "{}", s.name);
        }
        // before the year in progress (the clock is in the past) nothing is due
        assert_eq!(months_due(-0.5, 0.1, 0.1), 0);
    }

    #[test]
    fn a_late_clock_asks_for_december_only_once_november_is_in() {
        let asked: Vec<usize> = (0..12).map(months_ahead).collect();
        assert_eq!(asked, [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 11, 12]);
    }

    #[test]
    fn the_clock_goes_no_faster_than_the_year_is_worked_out() {
        let mut w = YearWork::default();
        // nothing timed: the guesses, by which January is no longer than another month
        assert!((w.pace(9.0, 0.0, 0, 0.0) - 1.0 / (11.0 * MONTH_GUESS + TURN_GUESS)).abs() < 1e-3);
        // a month timed stands for the rest, and December for six of them
        w.timed(0, 0.4);
        assert!((w.pace(9.0, 1.0 / 12.0, 1, 0.0) - (11.0 / 12.0) / (10.0 * 0.4 + 6.0 * 0.4)).abs() < 1e-3);
        for m in 0..12 {
            w.timed(m, if m < 11 { 0.4 } else { 1.6 });
        }
        // a year of 6 s at two years a second goes at a sixth of a year a second, all the way
        assert!((w.pace(2.0, 0.0, 0, 0.0) - 1.0 / 6.0).abs() < 1e-4);
        assert!((w.pace(2.0, 0.25, 3, 0.2) - 0.75 / 4.6).abs() < 1e-4);
        // at a month a second the year is worked out in time, and the clock keeps its speed
        assert_eq!(w.pace(START_SPEED, 0.0, 0, 0.0), START_SPEED);
        // behind the year in progress it keeps the speed asked
        assert_eq!(w.pace(2.0, -0.4, 0, 0.0), 2.0);
        // a year's end over its time slows the clock and never stops it dead short of the turn
        assert!(w.pace(2.0, 0.99, 11, 5.0) > 0.0);
        assert_eq!(w.pace(2.0, 1.0, 12, 1.0), 0.0);
        // the frame that crosses the turn goes no further into the new year than its pace allows
        assert!((w.roll(2.0, -0.02, 0.03, 0, 0.0) - 0.02 / 6.0).abs() < 1e-4);
        assert!((w.roll(2.0, -0.2, 0.03, 0, 0.0) + 0.14).abs() < 1e-4);
        assert!((w.roll(2.0, 0.0, 0.03, 0, 0.0) - 0.03 / 6.0).abs() < 1e-4);
        // the line under the date says a year in six seconds, also while a month runs over its time
        assert_eq!(pace_words(w.year(2.0)), "a year every 6.0 seconds");
        assert_eq!(w.year(START_SPEED), START_SPEED);
        // one December of thirteen seconds changes nothing, and a second one does
        w.timed(11, 13.0);
        assert!((w.pace(2.0, 0.0, 0, 0.0) - 1.0 / 6.0).abs() < 1e-4);
        w.timed(11, 13.0);
        assert!((w.pace(2.0, 0.0, 0, 0.0) - 1.0 / 17.4).abs() < 1e-4);
        w.timed(11, 1.6);
        assert!((w.pace(2.0, 0.0, 0, 0.0) - 1.0 / 6.0).abs() < 1e-4);
        // a January long two years running is not run through and stood at the end of
        w.timed(0, 1.5);
        w.timed(0, 1.5);
        assert!((w.pace(2.0, 0.0, 0, 0.0) - 1.0 / 12.0 / 1.5).abs() < 1e-4);
    }

    #[test]
    fn a_stand_is_the_time_over_a_tenth_of_a_month() {
        let mut s = Stands::default();
        // a year of ten seconds that rolls for nine and stands for one
        for i in 0..=1000 {
            let secs = i as f64 / 100.0;
            s.feed(secs, ((secs / 9.0) as f32).min(0.999));
        }
        assert!((s.longest.0 - 1.0).abs() < 0.12, "{:?}", s.longest);
        // and one that rolls all the way does not
        let mut s = Stands::default();
        for i in 0..=1000 {
            s.feed(i as f64 / 100.0, i as f32 / 1000.0);
        }
        assert!(s.longest.0 < 0.12, "{:?}", s.longest);
    }

    #[test]
    fn the_clock_stops_inside_the_first_month_still_to_come() {
        // nothing of the year worked out: January may be entered, February not
        assert!(frontier(33, 0) > at(33, 0) && frontier(33, 0) < at(33, 1));
        assert_eq!(date(1750, frontier(33, 0)).month, 0);
        // eleven months in: December, and not the turn
        assert_eq!(date(1750, frontier(33, 11)).month, 11);
        assert!(frontier(33, 11) < 34.0 && frontier(33, 12) < 34.0);
    }
}
