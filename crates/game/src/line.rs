//! One history that is being lived: its world, the last day it has lived, and its scribe.

use crate::cellar::{Job, Start};
use crate::inside::Inside;
use crate::pieces::{Label, What};
use crate::scribe::{Gone, Scribe};
use crate::{Game, History};
use base::*;
use record::{Record, Sight};
use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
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
}

/// What came of a day.
pub(crate) struct Lived { pub edited: bool, pub shown: bool }

impl Line {
    /// Cuts the land, draws the old country and lets the years before the first day go by.
    /// Call it on the threads a world works on.
    pub fn begin(inside: &Arc<Inside>, history: History, waiting: &dyn Waiting) -> Result<Line, Stopped> {
        let world = begin(&inside.game(), waiting)?;
        inside.cellar.begin_with(world.ground());
        let lived = world.today();
        let line = Line { history, world, lived, broken: false, scribe: Scribe::new(inside.clone(), Record::default()) };
        line.keep(inside, What::Year);
        Ok(line)
    }

    /// Goes on from a kept state.
    pub fn go_on(inside: &Arc<Inside>, history: History, from: Start) -> Line {
        Line { history, world: from.world, lived: from.lived, broken: false, scribe: Scribe::new(inside.clone(), from.record) }
    }

    /// Lives the next day with the edits set for it, and hands the month to the scribe when
    /// it was the last of one. A state is kept at the end of a year.
    pub fn live_a_day(&mut self, inside: &Inside, keeps_years: bool) -> Result<Lived, Stopped> {
        let day = self.lived + 1;
        if self.broken { return Err(Stopped { day, faults: Vec::new(), others: Vec::new() }); }
        let edits = self.history.on(day);
        let world = &mut self.world;
        let paper = guard(day, || world.day(&edits)).inspect_err(|_| self.broken = true)?;
        self.lived = day;
        inside.lived_to(self.history.id, day);
        self.scribe.tell(paper.happenings);
        if !edits.is_empty() { self.scribe.edited(day); }
        if day.is_month_end() { self.hand(true)?; }
        if keeps_years && day.is_year_end() { self.keep(inside, What::Year); }
        Ok(Lived { edited: !edits.is_empty(), shown: day.is_month_end() })
    }

    /// Shows the region as it stands, in the middle of a month.
    pub fn show(&mut self) -> Result<(), Stopped> { self.hand(false) }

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

    /// Keeps the state of today, unless this very state is kept already.
    fn keep(&self, inside: &Inside, what: What) {
        let label = self.label(inside, what);
        if self.broken || inside.cellar.has(label.course, label.lived) { return; }
        inside.cellar.give(Job::State(label, self.world.keep_year()));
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
