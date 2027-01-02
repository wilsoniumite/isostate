//! The thread that lives the played history: one day after another, at the speed asked for
//! or as fast as it goes.
//!
//! ```text
//! hear the orders ─► is a day due? ─ no ─► rest until one is, or somebody calls
//!        ▲                    │ yes
//!        └──── one day ◄──────┘
//! ```
//!
//! What the player wants (`doing`) is one thing, and what has to be caught up with first
//! (`again`) another. After an edit of 1860 was taken back in 1900, the years between are
//! lived again, and then whatever was going on goes on.
//!
//! **While the player looks back the present stands still.** Time is where the player is.
//! Played on from there, the past runs on as it did, out of what was kept, until it meets
//! the present.

use crate::beside::Ask;
use crate::cellar::Job;
use crate::inside::{Inside, Source, lock, now};
use crate::line::Line;
use crate::{History, HistoryWhat, Speed, player};
use base::*;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use world::{Stopped, Waiting};

/// A game that runs is kept this often. What a computer that stops can take away is lived
/// again in some seconds, so more often would only wear the disc.
const KEEP_EVERY: Duration = Duration::from_secs(4 * 60);
/// How long a pause has to last until the day is kept as it stands. So whoever plays and
/// pauses in quick turns never waits for the disc.
const AT_REST: Duration = Duration::from_secs(2);
/// Nothing to do but listen.
const LONG: Duration = Duration::from_secs(3600);
/// When days come late by more than this they are not made up for: the date slows down.
const LATE: Duration = Duration::from_millis(250);
/// A day or a week that lasts so many seconds is seen to pass: the land is put up at its end as well, and not only at the end of a month. Where
/// a week is shorter the months follow one another as fast.
const SEEN_S: f32 = 1.0;
/// Seconds a year of the past takes when it runs as fast as it goes. It only has to be
/// fetched, and faster nobody could follow it.
const PAST_YEAR: f32 = 2.0;

/// What the player wants the time to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Doing { Rest, Play(Speed), RunTo(Day) }

/// Days that have to be lived before anything else.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Again {
    pub from: Day,
    pub to: Day,
    /// Another history than the one on show, on its way to the day where it begins or was
    /// left. Until it is there the player goes on seeing the old one.
    pub turns: bool,
}

pub(crate) struct Life {
    pub inside: Arc<Inside>,
    /// None when the region could not be begun.
    pub line: Option<Line>,
    pub doing: Doing,
    pub again: Option<Again>,
    /// What was going on when the player turned to an earlier day, to go on with when they
    /// come back.
    pub resume: Option<Doing>,
    /// When the next day should be lived.
    due: Instant,
    /// When the last one was, for the pace that is really kept.
    last: Option<Instant>,
    /// How many days that pace was taken from, since the clock was started or another speed was chosen.
    timed: u32,
    /// Lived on since the day was kept, and when that was.
    pub moved: bool,
    kept: Instant,
}

/// Tells the player how far the making of a region has come, and stops it when they leave.
struct Telling<'a>(&'a Inside);

impl Waiting for Telling<'_> {
    fn stage(&self, said: Said, share: f32) { self.0.busy(Some((said, share))); }
    fn stop(&self) -> bool { self.0.is_ending() }
}

/// The whole life of the thread. `left` is the day a kept game was left on.
pub(crate) fn live(inside: Arc<Inside>, left: Option<Day>) {
    let mut life = Life { inside, line: None, doing: Doing::Rest, again: None, resume: None, due: now(), last: None, timed: 0, moved: false, kept: now() };
    life.wake(left);
    while !life.inside.is_ending() {
        life.hear();
        life.tell();
        if let Some(line) = &life.line { life.inside.answer(Source::Present(line.history.id), &line.world); }
        let wait = life.wait();
        if wait.is_zero() { life.step() } else { life.rest(wait) }
    }
    if life.moved { life.keep(); }
}

impl Life {
    /// Fetches the day a game was left on, or begins the region.
    fn wake(&mut self, left: Option<Day>) {
        let played = self.inside.played();
        let Some(history) = self.inside.history(played) else { return };
        match left {
            Some(left) => {
                self.go(history, left, false);
                // Nothing has been lived yet that is not on the disc.
                self.moved = self.again.is_some();
            }
            None => {
                self.line = self.begin(history);
                // What one sees first is the evening of the first day.
                if self.line.is_some() { self.live_a_day(); }
                self.show();
                self.inside.busy(None);
                sheet(&self.inside);
            }
        }
        // Histories that were compared when the game was left are compared again.
        let beside: Vec<_> = self.inside.game().histories.iter().filter(|h| h.what != HistoryWhat::Played).cloned().collect();
        if !beside.is_empty() { self.ask_beside(Ask::Begin(beside)); }
    }

    fn begin(&mut self, history: History) -> Option<Line> {
        let inside = self.inside.clone();
        let telling = Telling(&inside);
        match inside.hands.world(|| Line::begin(&inside, history, &telling)) {
            Ok(line) => {
                self.moved = true;
                Some(line)
            }
            Err(stopped) if stopped.was_let_go() => None,
            Err(stopped) => {
                self.stop(stopped);
                None
            }
        }
    }

    /// Goes to a day on the way of a history: to the kept year before it, and from there
    /// the days between are lived again.
    pub(crate) fn go(&mut self, history: History, to: Day, turns: bool) {
        let inside = self.inside.clone();
        let id = history.id;
        inside.busy(Some((Said::new("game.busy.going_back").with(Arg::Day(to)), 0.0)));
        lock(&inside.standing).stopped = None;
        if let Some(mut old) = self.line.take() {
            // The scribe finishes first; otherwise it would put up the old course over the
            // new one.
            old.settle();
            old.let_go();
        }
        self.line = match inside.cellar.start(inside.root, inside.first_day(), &history, to, &inside.told()) {
            Some(start) => Some(Line::go_on(&inside, history, start)),
            None => self.begin(history),
        };
        let Some(lived) = self.line.as_ref().map(|l| l.lived) else { return };
        inside.lived_to(id, lived);
        self.last = None;
        self.moved = true;
        self.again = Some(Again { from: lived, to, turns });
        *lock(&inside.heading) = Some(to);
        if lived >= to { self.arrive(); }
    }

    /// The last day there is, or will be once everything has been lived again.
    pub(crate) fn present(&self) -> Day { self.again.map(|a| a.to).or(self.line.as_ref().map(|l| l.lived)).unwrap_or(self.inside.first_day()) }

    /// How the time stands, for whoever asks.
    pub(crate) fn tell(&self) {
        let playing = match self.doing {
            Doing::Rest => None,
            Doing::Play(speed) => Some(speed),
            Doing::RunTo(_) => Some(Speed::AsFastAsItGoes),
        };
        lock(&self.inside.standing).playing = playing;
        let resting = self.again.is_none() && (self.doing == Doing::Rest || self.looks_back());
        self.inside.resting.store(resting, Ordering::Relaxed);
    }

    pub(crate) fn looks_back(&self) -> bool { lock(&self.inside.looking).day.is_some() }

    /// How long until the next day.
    fn wait(&self) -> Duration {
        let Some(line) = &self.line else { return LONG };
        if self.again.is_some() { return Duration::ZERO; }
        let back = self.looks_back();
        if line.broken && !back { return LONG; }
        match self.doing {
            Doing::Rest => if self.moved { AT_REST } else { LONG },
            Doing::RunTo(_) if !back => Duration::ZERO,
            Doing::Play(Speed::AsFastAsItGoes) if !back => Duration::ZERO,
            _ => self.due.saturating_duration_since(now()),
        }
    }

    fn rest(&mut self, at_most: Duration) {
        let still = self.doing == Doing::Rest;
        if still { self.last = None; }
        // A game that is played slowly rests between two days as well.
        let called = self.inside.life.wait(at_most);
        if still && !called && self.moved { self.keep(); }
    }

    fn step(&mut self) {
        let seconds = match self.doing {
            Doing::Play(speed) => speed.seconds_a_year(),
            _ => None,
        };
        if self.again.is_none() && self.looks_back() {
            self.past_day();
            self.next_due(seconds.or(Some(PAST_YEAR)));
            return;
        }
        self.live_a_day();
        self.next_due(seconds);
        if self.moved && self.kept.elapsed() >= KEEP_EVERY { self.keep(); }
    }

    fn next_due(&mut self, seconds_a_year: Option<f32>) {
        let now = now();
        let a_day = seconds_a_year.map_or(Duration::ZERO, |s| Duration::from_secs_f32(s / calendar::DAYS_IN_YEAR as f32));
        self.due += a_day;
        if self.due + LATE < now { self.due = now; }
    }

    /// The next day counts from now, and the pace as well: that of another speed says nothing of this one.
    pub(crate) fn start_the_clock(&mut self) {
        self.due = now();
        self.last = None;
        self.timed = 0;
    }

    /// One day more of the present.
    fn live_a_day(&mut self) {
        let inside = self.inside.clone();
        let Some(line) = &mut self.line else { return };
        let lived = match inside.hands.world(|| line.live_a_day(&inside, true)) {
            Ok(lived) => lived,
            Err(stopped) => return self.stop(stopped),
        };
        let day = line.lived;
        self.moved = true;
        self.measure_the_pace();
        let mut shown = lived.shown;
        if let Some(again) = self.again {
            if day >= again.to {
                if !shown { self.show(); }
                return self.arrive();
            }
            // Said anew every few days; oftener nobody could read it.
            if day.of_week() == 0 {
                let share = (day - again.from) as f32 / (again.to - again.from).max(1) as f32;
                inside.busy(Some((Said::new("game.busy.living_again").with(Arg::Day(again.to)), share)));
            }
            shown = true;
        }
        if let Doing::RunTo(to) = self.doing && day >= to && self.again.is_none() {
            self.doing = Doing::Rest;
            if !shown { self.show(); }
            sheet(&inside);
        } else if !shown && (lived.edited || self.is_seen(day)) {
            self.show();
        }
        if lived.shown { inside.beside.ring(); }
    }

    /// Is the land put up at the end of this day, for somebody who sees it pass?
    fn is_seen(&self, day: Day) -> bool {
        let Doing::Play(speed) = self.doing else { return false };
        let a_day = speed.seconds_a_year().map_or(0.0, |s| s / calendar::DAYS_IN_YEAR as f32);
        a_day >= SEEN_S || day.of_week() == 0 && a_day * 7.0 >= SEEN_S
    }

    /// Puts up the region as it stands.
    pub(crate) fn show(&mut self) {
        let inside = self.inside.clone();
        let Some(line) = &mut self.line else { return };
        if let Err(stopped) = inside.hands.world(|| line.show()) { self.stop(stopped); }
    }

    /// Everything has been lived again.
    fn arrive(&mut self) {
        let Some(again) = self.again.take() else { return };
        // Fetched, and not one day had to be lived.
        if again.from >= again.to { self.show(); }
        let inside = self.inside.clone();
        self.no_longer_on_the_way();
        if again.turns {
            // Until the scribe has put it up there is nothing to turn to.
            if let Some(line) = &mut self.line { line.settle(); }
            let id = inside.played();
            lock(&inside.standing).shown = id;
            // The player stood on that day of the old history and stands on it now in the
            // new one. If they have turned elsewhere meanwhile they stay there.
            let day = lock(&inside.looking).day.filter(|d| *d != again.to);
            inside.look_at(day);
            // Histories that nobody lives any more need no picture of their present.
            for h in &inside.game().histories {
                if h.what == HistoryWhat::Played && h.id != id { inside.park(h.id); }
            }
        }
        inside.turning.store(false, Ordering::Relaxed);
        self.start_the_clock();
        inside.beside.ring();
    }

    /// Nothing has to be lived again any more: it is done, or it was given up.
    pub(crate) fn no_longer_on_the_way(&mut self) {
        self.again = None;
        *lock(&self.inside.heading) = None;
        self.inside.busy(None);
    }

    /// The books did not balance, or a part broke down. Everything shown stays as it was at
    /// the end of the last month, and the player can still look about, go back and take
    /// back.
    fn stop(&mut self, stopped: Stopped) {
        self.doing = Doing::Rest;
        self.resume = None;
        self.last = None;
        self.no_longer_on_the_way();
        self.inside.turning.store(false, Ordering::Relaxed);
        lock(&self.inside.standing).stopped = Some(stopped);
        sheet(&self.inside);
    }

    /// One day more of the past, as it was. When it meets the present the present goes on.
    fn past_day(&mut self) {
        let inside = self.inside.clone();
        let Some(day) = lock(&inside.looking).day else { return };
        inside.look_at(Some(day + 1));
        if !self.looks_back() {
            self.resume = None;
            self.start_the_clock();
        }
    }

    /// Seconds that a year takes: the mean of the first days, and from then on smoothed over some weeks.
    fn measure_the_pace(&mut self) {
        let now = now();
        if let Some(last) = self.last.replace(now) {
            let a_year = (now - last).as_secs_f32() * calendar::DAYS_IN_YEAR as f32;
            let mut s = lock(&self.inside.standing);
            self.timed += 1;
            let counts = (1.0 / self.timed as f32).max(0.05);
            s.seconds_a_year = s.seconds_a_year * (1.0 - counts) + a_year * counts;
        }
    }

    /// Keeps the day as it stands, so that the game can be taken up in it.
    pub(crate) fn keep(&mut self) {
        let inside = self.inside.clone();
        if let Some(line) = &mut self.line && !line.broken { inside.hands.world(|| line.leave(&inside)); }
        self.moved = false;
        self.kept = now();
        sheet(&inside);
        if !inside.is_ending() { self.ask_beside(Ask::Keep); }
    }

    pub(crate) fn ask_beside(&self, ask: Ask) {
        lock(&self.inside.asks).push(ask);
        self.inside.beside.ring();
    }
}

/// Writes the small file that is the game: what the player made, and where it was left.
pub(crate) fn sheet(inside: &Inside) {
    let (front, sheet) = player::written_down(inside);
    inside.cellar.give(Job::Sheet { front, sheet: Box::new(sheet), root: inside.root });
}
