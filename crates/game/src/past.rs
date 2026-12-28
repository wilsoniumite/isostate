//! The thread that fetches earlier years, and lives a month of them again.
//!
//! An earlier day is told in two steps.
//!
//! 1. **At once** it is the kept year after it, seen as of that day: everything in it says since
//!    when and until when it stood. So all days of one year are one fetch, and pulling the timeline
//!    about within it costs nothing. What the record keeps by the month is put back into it
//!    ([`Record::sight_of`]), so people, prices and traffic are those of the month. The last few years looked
//!    at stay at hand.
//! 2. **When the player rests there** the month is lived again, out of the kept year before it and
//!    with the edits that were made then. The same game gives the same history, so this is not like
//!    that month, it is that month: every card, list and road tells of its last evening. Should it
//!    come out unlike what the record says (another version of the game lived it), it is let go
//!    and the first step stands. So it does where the year before was thrown away for want of room
//!    (`cellar`): the kept one may lie ten years back, and to live those again takes hours.
//!
//! [`Earlier`] says which of the two is on show. Whoever plays the past forward slowly has it
//! lived along with them; pulled fast, the first step is all there is.

use crate::inside::{Inside, Source, lock, now};
use crate::line::{guard, sight_of};
use crate::pieces::Label;
use crate::{Earlier, History, HistoryId, HistoryWhat};
use base::*;
use record::{Record, Sight};
use std::sync::Arc;
use std::time::{Duration, Instant};
use world::World;

/// Regions of earlier years kept at hand, each some hundred million bytes.
const AT_HAND: usize = 4;
/// Earlier months, put together from the record.
const WRITTEN: usize = 3;
const LONG: Duration = Duration::from_secs(3600);
/// How long somebody has to stay in one month before it is lived again. Whoever pulls the timeline
/// about does not want a year fetched for each place they pass.
const REST: Duration = Duration::from_millis(250);
/// Days in the longest month: from one evening on show to the next.
const A_MONTH: i32 = 31;

/// A state of the region that something is told from.
#[derive(Clone)]
struct State { sight: Arc<Sight>, stands: Stands }

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stands {
    /// Kept on the disc at the end of a year.
    Kept(Label),
    /// The last evening of a month that was lived again.
    Again { course: u64, lived: Day },
    Present(HistoryId),
}

/// A world on its way through a year that is long over.
struct Again {
    history: HistoryId,
    /// What it is known by today ([`History::course`]).
    course: u64,
    world: World,
    lived: Day,
    /// Where it began, for how far it has come.
    from: Day,
    /// The last evening it was lived for.
    sight: Option<Arc<Sight>>,
}

/// What there is to do for the month looked at.
enum Next { Nothing, Rest(Duration), Live(Box<History>, Day) }

struct Past<'a> {
    inside: &'a Inside,
    /// The last ones looked at, latest first.
    years: Vec<(Label, Arc<Sight>)>,
    written: Vec<((u64, Day, Day), Arc<Sight>)>,
    on_show: Option<Stands>,
    /// The whole world of a year, for cards. Fetched together with its sight, and again when
    /// somebody asks for a card of a year whose sight was still at hand.
    world: Option<(Label, World)>,
    again: Option<Again>,
    /// The month looked at, by its history's course and its last day, and since when.
    month: Option<(u64, Day)>,
    since: Instant,
    /// A month that could not be lived again as it was.
    in_vain: Option<(u64, Day)>,
    /// What is on show was told from a world that is gone, and has to be told from another one.
    anew: bool,
}

pub(crate) fn look(inside: &Inside) {
    recall(inside);
    let mut past = Past { inside, years: Vec::new(), written: Vec::new(), on_show: None, world: None, again: None, month: None, since: now(), in_vain: None, anew: false };
    let mut shown = None;
    while !inside.is_ending() {
        let wanted = past.wanted();
        if wanted != shown || std::mem::take(&mut past.anew) {
            match wanted {
                Some((day, id, _)) => past.put_up(day, id),
                // Back in the present. The years stay at hand for the next look.
                None => (past.world, past.on_show, past.again, past.month) = (None, None, None, None),
            }
            shown = wanted;
            // The player may have pulled on in the meantime.
            continue;
        }
        past.keep_up();
        past.answer();
        match past.next() {
            Next::Nothing => { inside.past.wait(LONG); }
            Next::Rest(so_long) => { inside.past.wait(so_long); }
            Next::Live(history, end) => past.live_on(&history, end),
        }
    }
}

/// The last day of the month a day lies in.
fn end_of_month(day: Day) -> Day { Day::of_month_count(day.month_count() + 1) - 1 }

/// The other histories a kept game has are not lived when it is taken up again, but their
/// lines belong on the graphs.
fn recall(inside: &Inside) {
    let played = inside.played();
    for h in inside.game().histories.iter().filter(|h| h.what == HistoryWhat::Played && h.id != played) {
        if inside.is_ending() { return; }
        let Some(told) = inside.cellar.told(h.id) else { continue };
        let there = lock(&inside.shown).contains_key(&h.id);
        if !there { inside.show(None, told); }
    }
}

impl Past<'_> {
    /// The day and the history the player looks at, and by which course it came there: a
    /// change to an earlier year makes it another day.
    fn wanted(&self) -> Option<(Day, HistoryId, u64)> {
        let day = lock(&self.inside.looking).day?;
        let id = self.inside.on_show();
        Some((day, id, self.inside.history(id).map_or(0, |h| h.course(self.inside.root, day))))
    }

    /// Puts up every history in play as of a day, the one on show first.
    fn put_up(&mut self, day: Day, on_show: HistoryId) {
        let game = self.inside.game();
        let played = self.inside.played();
        let end = end_of_month(day);
        let others = game.histories.iter().filter(|h| h.id != on_show && (h.id == played || h.what == HistoryWhat::Without));
        for history in game.history(on_show).into_iter().chain(others) {
            // Pulled on to another year already: this one is of no interest any more.
            if lock(&self.inside.looking).day.is_none_or(|d| d.year() != day.year()) { return; }
            if history.id == on_show {
                let month = Some((history.course(self.inside.root, end), end));
                if self.month != month { (self.month, self.since) = (month, now()); }
            }
            let Some(state) = self.as_of(history, day) else { continue };
            self.show(history, day, state, history.id == on_show);
        }
    }

    /// Puts up a history as it was on a day, told from this state.
    fn show(&mut self, history: &History, day: Day, state: State, on_show: bool) {
        let end = end_of_month(day);
        let lived = state.sight.day;
        if lived == end && on_show { self.write_down(history.id, &state.sight); }
        let of_the_month = if lived == end { state.sight.clone() } else { self.as_written(history, &state.sight, end) };
        let seen = Arc::new(Sight { day, ..Sight::clone(&of_the_month) });
        // Of the month that is not over yet there is nothing better than the present.
        let has_month = self.inside.end_of(history.id).is_some_and(|last| end <= last);
        let coming = (has_month && lived != end && self.in_vain != self.month).then_some(0.0);
        let by_year = !self.has_month(history.id, end);
        let before = {
            let mut looking = lock(&self.inside.looking);
            if looking.day.is_none() { return; }
            if on_show { looking.earlier = Some(Earlier { month: if has_month { end } else { lived }, state: lived, coming, by_year }); }
            looking.sights.insert(history.id, seen)
        };
        drop(before);
        if !on_show { return; }
        let source = source_of(state.stands);
        // Another evening of the same course knows better. One of another year is another thing.
        if matches!(state.stands, Stands::Again { .. }) { self.inside.cards_better_from(source); } else { self.inside.cards_from(source); }
        self.on_show = Some(state.stands);
    }

    fn record(&self, id: HistoryId) -> Option<Arc<Record>> { lock(&self.inside.shown).get(&id).map(|s| s.told.record.clone()) }

    fn has_month(&self, id: HistoryId, end: Day) -> bool {
        let again = lock(&self.inside.looking).record.as_ref().filter(|r| r.0 == id).map(|r| r.1.clone());
        again.or_else(|| self.record(id)).is_some_and(|r| r.has_month(end))
    }

    /// Of years long gone the record has the year alone. A month of them that is here again is put into
    /// it, for as long as somebody looks back, so that line and map have that month as the cards do.
    fn write_down(&self, id: HistoryId, sight: &Sight) {
        if self.has_month(id, sight.day) { return; }
        let Some(from) = self.record(id).filter(|r| r.last().is_some_and(|last| sight.day <= last)) else { return };
        // It stays where it is until the new one is ready: somebody may be reading it.
        let before = lock(&self.inside.looking).record.clone().filter(|r| r.0 == id);
        let mut with = before.map_or_else(|| (*from).clone(), |b| from.with_months_of(&b.1));
        self.inside.hands.world(|| with.take_again(sight));
        let mut looking = lock(&self.inside.looking);
        if looking.day.is_some() { looking.record = Some((id, Arc::new(with), from)); }
    }

    /// The record may have been written anew behind the day looked at.
    fn keep_up(&self) {
        let Some((id, with, from)) = lock(&self.inside.looking).record.clone() else { return };
        let Some(now) = self.record(id).filter(|r| !Arc::ptr_eq(r, &from)) else { return };
        let with = Arc::new(now.with_months_of(&with));
        lock(&self.inside.looking).record = Some((id, with, now));
    }

    /// A state with what was written down of a month put back into it.
    fn as_written(&mut self, history: &History, sight: &Arc<Sight>, end: Day) -> Arc<Sight> {
        let name = (history.course(self.inside.root, end), end, sight.day);
        if let Some((_, seen)) = self.written.iter().find(|w| w.0 == name) { return seen.clone(); }
        let Some(record) = self.record(history.id).filter(|r| r.last().is_some_and(|last| end <= last)) else { return sight.clone() };
        let seen = Arc::new(record.sight_of(sight, end));
        self.written.insert(0, (name, seen.clone()));
        self.written.truncate(WRITTEN);
        seen
    }

    /// The state that tells best of a day: its month, lived again; the month before it, while
    /// that goes on; or the first one kept after the day, or the present itself when the year is
    /// not over yet.
    fn as_of(&mut self, history: &History, day: Day) -> Option<State> {
        let root = self.inside.root;
        let end = end_of_month(day);
        // Of the month that is not over yet the present tells, and not the last evening of the one before.
        let over = self.inside.end_of(history.id).is_some_and(|last| end <= last);
        if over && let Some(a) = &self.again
            && let Some(sight) = a.sight.as_ref().filter(|s| (0..=A_MONTH).contains(&(end - s.day)))
        {
            let course = history.course(root, sight.day);
            let same = a.history == history.id && a.course == history.course(root, a.lived);
            if same && a.lived <= end { return Some(State { sight: sight.clone(), stands: Stands::Again { course, lived: sight.day } }); }
        }
        let last = lock(&self.inside.shown).get(&history.id).and_then(|s| s.sight.clone());
        let present = last.clone().filter(|s| s.day >= day);
        let kept = self.inside.cellar.after(root, history, day).filter(|k| present.as_ref().is_none_or(|p| k.lived < p.day));
        // Of a day in the month that is not over yet nobody has a later state, and the last one does.
        kept.and_then(|k| self.year(k).map(|sight| State { sight, stands: Stands::Kept(k) })).or(present.or(last).map(|sight| State { sight, stands: Stands::Present(history.id) }))
    }

    // -------------------------------------------------------------------- a month lived again

    /// Does a world have to be lived on for the month looked at?
    fn next(&self) -> Next {
        let (Some((day, id, _)), Some(month)) = (self.wanted(), self.month) else { return Next::Nothing };
        let end = end_of_month(day);
        let there = match self.on_show {
            Some(Stands::Kept(l)) => l.lived == end,
            Some(Stands::Again { lived, .. }) => lived == end,
            Some(Stands::Present(id)) => lock(&self.inside.shown).get(&id).and_then(|s| s.sight.as_ref().map(|s| s.day)) == Some(end),
            None => true,
        };
        if there || self.in_vain == Some(month) || self.inside.end_of(id).is_none_or(|last| end > last) { return Next::Nothing; }
        let Some(history) = self.inside.history(id) else { return Next::Nothing };
        // The played history is on its way through years of its own, and somebody waits for that.
        if lock(&self.inside.heading).is_some() { return Next::Rest(REST); }
        // One that is nearly there goes on at once.
        let near = self.is_on_the_way(&history, end) && self.again.as_ref().is_some_and(|a| end - a.lived <= A_MONTH);
        let rested = self.since.elapsed();
        if !near && rested < REST { return Next::Rest(REST - rested); }
        Next::Live(Box::new(history), end)
    }

    fn is_on_the_way(&self, history: &History, end: Day) -> bool {
        self.again.as_ref().is_some_and(|a| a.history == history.id && a.lived <= end && a.course == history.course(self.inside.root, a.lived))
    }

    /// One step of it: the world is fetched, or lives a day, or is put up. Between two of them
    /// somebody may have asked for a card or gone elsewhere.
    fn live_on(&mut self, history: &History, end: Day) {
        let root = self.inside.root;
        let before = self.inside.cellar.before(root, history, end);
        let on_the_way = self.is_on_the_way(history, end) && before.is_none_or(|b| self.again.as_ref().is_some_and(|a| a.lived >= b.lived));
        let from = if on_the_way { self.again.as_ref().map(|a| a.lived) } else { before.map(|b| b.lived) };
        if from.is_some_and(|from| end - from > calendar::DAYS_IN_YEAR) {
            self.again = None;
            return self.give_up();
        }
        if !on_the_way {
            self.again = None;
            self.again = before.and_then(|l| Some(Again { history: history.id, course: l.course, world: self.inside.cellar.world(&l).ok()?, lived: l.lived, from: l.lived, sight: None }));
            if self.again.is_none() { self.give_up(); }
            return;
        }
        let Some(a) = &mut self.again else { return };
        if a.lived < end {
            let day = a.lived + 1;
            let edits = history.on(day);
            let world = &mut a.world;
            if self.inside.hands.world(|| guard(day, || world.day(&edits))).is_err() {
                self.again = None;
                return self.give_up();
            }
            (a.lived, a.course) = (day, history.course(root, day));
            let share = (a.lived - a.from) as f32 / (end - a.from).max(1) as f32;
            if let Some(e) = &mut lock(&self.inside.looking).earlier && e.coming.is_some() { e.coming = Some(share); }
            if day < end {
                // Of a year that has lost its months the line gets them back on the way.
                if day.is_month_end() && !self.has_month(history.id, day) && let Some(a) = &self.again {
                    let sight = self.inside.hands.world(|| sight_of(&a.world, day));
                    self.write_down(history.id, &sight);
                }
                return;
            }
        }
        let Some(a) = &mut self.again else { return };
        let sight = self.inside.hands.world(|| sight_of(&a.world, end));
        let record = lock(&self.inside.shown).get(&history.id).map(|s| s.told.record.clone());
        if !record.is_some_and(|r| r.agrees(&sight.board, end)) {
            self.again = None;
            return self.give_up();
        }
        let sight = Arc::new(sight);
        self.inside.put_by(a.sight.replace(sight.clone()), None);
        let stands = Stands::Again { course: a.course, lived: end };
        // Nobody asks the world of the kept year any more.
        self.world = None;
        if let Some((day, id, _)) = self.wanted() && id == history.id && end_of_month(day) == end { self.show(history, day, State { sight, stands }, true); }
    }

    /// The first step has to do for this month.
    fn give_up(&mut self) {
        self.in_vain = self.month;
        // The month before it may still stand there, and nobody can answer for that any more.
        self.anew = matches!(self.on_show, Some(Stands::Again { .. }));
        if let Some(e) = &mut lock(&self.inside.looking).earlier { e.coming = None; }
    }

    /// The region at the end of a kept year.
    fn year(&mut self, label: Label) -> Option<Arc<Sight>> {
        if let Some(at) = self.years.iter().position(|y| y.0 == label) {
            let year = self.years.remove(at);
            let sight = year.1.clone();
            self.years.insert(0, year);
            return Some(sight);
        }
        lock(&self.inside.looking).fetching = Some(label.lived);
        let world = self.inside.cellar.world(&label);
        let sight = world.as_ref().ok().map(|w| Arc::new(sight_of(w, label.lived)));
        lock(&self.inside.looking).fetching = None;
        let sight = sight?;
        self.years.insert(0, (label, sight.clone()));
        while self.years.len() > AT_HAND {
            if let Some((_, old)) = self.years.pop() { self.inside.put_by(Some(old), None); }
        }
        if let Ok(world) = world { self.world = Some((label, world)); }
        Some(sight)
    }

    fn answer(&mut self) {
        let Some(stands) = self.on_show else { return };
        let source = source_of(stands);
        if !self.inside.is_asked(source) { return; }
        match stands {
            // The one who lives it answers for itself.
            Stands::Present(_) => {}
            Stands::Again { .. } => if let Some(a) = &self.again { self.inside.answer(source, &a.world); },
            Stands::Kept(label) => {
                if self.world.as_ref().is_none_or(|w| w.0 != label) { self.world = self.inside.cellar.world(&label).ok().map(|w| (label, w)); }
                if let Some((_, world)) = &self.world { self.inside.answer(source, world); }
            }
        }
    }
}

fn source_of(stands: Stands) -> Source {
    match stands {
        Stands::Kept(label) => Source::Kept { course: label.course, lived: label.lived },
        Stands::Again { course, lived } => Source::Kept { course, lived },
        Stands::Present(id) => Source::Present(id),
    }
}
