//! One history that is being lived: its world, the last day it has lived, and its scribe.

use crate::cellar::{Job, Start};
use crate::inside::{Inside, lock, now};
use crate::pieces::{Label, What};
use crate::scribe::{Gone, Scribe};
use crate::vitals::Counting;
use crate::{Game, History, HistoryWhat};
use base::*;
use record::{Record, Sight};
use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Instant;
use world::{Stopped, Waiting, World};

pub(crate) struct Line {
    /// With the edits as they are now, those for later days among them.
    pub history: History,
    pub world: World,
    pub lived: Day,
    /// The world stopped on the day after `lived` and may be half done. It is neither lived
    /// on nor kept.
    pub broken: bool,
    scribe: Scribe,
    /// Of the played history alone, from its first day here on.
    counting: Option<Counting>,
}

/// What came of a day.
pub(crate) struct Lived { pub edited: bool, pub shown: bool }

impl Line {
    /// Cuts the land, draws the old country and lets the years before the first day go by.
    /// Call it on the threads a world works on.
    pub fn begin(inside: &Arc<Inside>, history: History, waiting: &dyn Waiting) -> Result<Line, Stopped> {
        let mut world = begin(&inside.game(), waiting)?;
        world.goes_on();
        inside.cellar.begin_with(world.ground());
        let lived = world.today();
        let line = Line { history, world, lived, broken: false, scribe: Scribe::new(inside.clone(), Record::default()), counting: None };
        line.keep(inside, What::Year);
        Ok(line)
    }

    /// Goes on from a kept state.
    pub fn go_on(inside: &Arc<Inside>, history: History, mut from: Start) -> Line {
        from.world.goes_on();
        Line { history, counting: None, world: from.world, lived: from.lived, broken: false, scribe: Scribe::new(inside.clone(), from.record) }
    }

    /// Lives the next day with the edits set for it, and hands the month to the scribe when
    /// it was the last of one. A state is kept at the end of a year.
    pub fn live_a_day(&mut self, inside: &Inside, keeps_years: bool) -> Result<Lived, Stopped> {
        let day = self.lived + 1;
        if self.broken { return Err(Stopped { day, faults: Vec::new(), others: Vec::new() }); }
        if self.counting.is_none() && self.history.what == HistoryWhat::Played { self.counting = Some(Counting::begin(&self.world)); }
        let begun = now();
        let edits = self.history.on(day);
        let world = &mut self.world;
        let paper = guard(day, || world.day(&edits)).inspect_err(|_| self.broken = true)?;
        self.lived = day;
        inside.lived_to(self.history.id, day);
        let slips = self.world.let_pass();
        if !slips.is_empty() { lock(&inside.standing).let_pass = Some((day, slips)); }
        self.scribe.tell(paper.happenings);
        if !edits.is_empty() { self.scribe.edited(day); }
        if day.is_month_end() { self.hand(true)?; }
        if keeps_years && day.is_year_end() { self.end_of_year(inside, begun)?; } else { self.took(begun); }
        Ok(Lived { edited: !edits.is_empty(), shown: day.is_month_end() })
    }

    /// Keeps the year, and writes a line of counts for it. A state that lies there already was lived by this very history, and so was the line.
    fn end_of_year(&mut self, inside: &Inside, begun: Instant) -> Result<(), Stopped> {
        let kept = self.keep(inside, What::Year);
        self.took(begun);
        let (Some(bytes), Some(counting)) = (kept, &mut self.counting) else { return Ok(()) };
        let counted = counting.year(&self.world, Some(bytes), 0.0);
        self.scribe.count(&self.history, counted).map_err(|Gone| self.without_record())
    }

    fn took(&mut self, begun: Instant) { if let Some(counting) = &mut self.counting { counting.day(begun.elapsed().as_secs_f64()); } }

    /// Shows the region as it stands, in the middle of a month. One that has stopped may be half done, and what was there before stays.
    pub fn show(&mut self) -> Result<(), Stopped> { if self.broken { Ok(()) } else { self.hand(false) } }

    fn hand(&mut self, month_end: bool) -> Result<(), Stopped> {
        let sight = sight_of(&self.world, self.lived);
        self.scribe.hand(&self.history, self.lived, sight, month_end).map_err(|Gone| self.without_record())
    }

    fn without_record(&mut self) -> Stopped {
        self.broken = true;
        Stopped { day: self.lived, faults: Vec::new(), others: vec!["record".to_string()] }
    }

    /// Waits until the record has everything up to the last day.
    pub fn settle(&mut self) -> Option<Arc<Record>> { self.scribe.settle(&self.history, self.lived).ok() }

    /// Keeps the state of today, unless this very state is kept already. Says how many bytes it has.
    fn keep(&self, inside: &Inside, what: What) -> Option<usize> {
        let label = self.label(inside, what);
        if self.broken || inside.cellar.has(label.course, label.lived) { return None; }
        let state = self.world.keep_year();
        let bytes = state.len();
        inside.cellar.give(Job::State(label, state));
        Some(bytes)
    }

    /// Keeps today and all that has happened, to go on from here another time.
    pub fn leave(&mut self, inside: &Inside) {
        let Some(record) = self.settle() else { return };
        self.keep(inside, What::Left);
        inside.cellar.give(Job::Record(self.label(inside, What::Record), Box::new(self.history.clone()), record));
    }

    fn label(&self, inside: &Inside, what: What) -> Label { Label { what, history: self.history.id, course: self.history.course(inside.root, self.lived), lived: self.lived } }

    /// Lets a world go without making anybody wait for it.
    pub fn let_go(self) {
        let _ = std::thread::Builder::new().name("letting go".to_string()).spawn(move || drop(self));
    }
}

/// The world of a game on the evening before its first day.
pub(crate) fn begin(game: &Game, waiting: &dyn Waiting) -> Result<World, Stopped> {
    guard(game.beginning.first_day(), || World::begin(&game.planet, &game.region, game.facts.clone(), &game.beginning, game.givens.clone(), waiting))
}

/// A part that breaks down in the middle of a day stops the world as books do that do not
/// balance: on that day, saying what is known of it.
pub(crate) fn guard<T>(day: Day, work: impl FnOnce() -> Result<T, Stopped>) -> Result<T, Stopped> {
    catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(|broke| Err(Stopped { day, faults: Vec::new(), others: vec![what_it_said(&*broke)] }))
}

fn what_it_said(broke: &(dyn Any + Send)) -> String {
    broke.downcast_ref::<String>().cloned().or_else(|| broke.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
}

/// A copy of all that may be seen of a region. The three ledgers are copied side by side,
/// because the world stands still meanwhile.
pub(crate) fn sight_of(world: &World, day: Day) -> Sight {
    let ((land, ways), board) = rayon::join(
        || rayon::join(|| Arc::new(world.land().clone()), || Arc::new(world.ways().clone())),
        || Arc::new(world.board().clone()),
    );
    Sight { day, facts: world.facts().clone(), land, ways, board }
}
