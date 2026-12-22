//! The thread that fetches earlier years.
//!
//! An earlier day is the kept year after it, seen as of that day: everything in it says
//! since when and until when it stood. So all days of one year are one fetch, and pulling
//! the timeline about within it costs nothing. The last few years looked at stay at hand.
//! Prices and people of any day come from the record, which is always at hand.

use crate::inside::{Inside, Source, lock};
use crate::line::sight_of;
use crate::pieces::Label;
use crate::{History, HistoryId, HistoryWhat};
use base::*;
use record::Sight;
use std::sync::Arc;
use std::time::Duration;
use world::World;

/// Regions of earlier years kept at hand, each some hundred million bytes.
const AT_HAND: usize = 4;
const LONG: Duration = Duration::from_secs(3600);

struct Past<'a> {
    inside: &'a Inside,
    /// The last ones looked at, latest first.
    years: Vec<(Label, Arc<Sight>)>,
    /// The year on show, if it is a kept one.
    on_show: Option<Label>,
    /// The whole world of a year, for cards. Fetched together with its sight, and again when
    /// somebody asks for a card of a year whose sight was still at hand.
    world: Option<(Label, World)>,
}

pub(crate) fn look(inside: &Inside) {
    recall(inside);
    let mut past = Past { inside, years: Vec::new(), on_show: None, world: None };
    let mut shown = None;
    while !inside.is_ending() {
        let wanted = past.wanted();
        if wanted != shown {
            match wanted {
                Some((day, id, _)) => past.put_up(day, id),
                // Back in the present. The years stay at hand for the next look.
                None => (past.world, past.on_show) = (None, None),
            }
            shown = wanted;
            // The player may have pulled on in the meantime.
            continue;
        }
        past.answer();
        inside.past.wait(LONG);
    }
}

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
        let others = game.histories.iter().filter(|h| h.id != on_show && (h.id == played || h.what == HistoryWhat::Without));
        for history in game.history(on_show).into_iter().chain(others) {
            // Pulled on to another year already: this one is of no interest any more.
            if lock(&self.inside.looking).day.is_none_or(|d| d.year() != day.year()) { return; }
            let Some((sight, label)) = self.as_of(history, day) else { continue };
            let seen = Arc::new(Sight { day, ..Sight::clone(&sight) });
            let before = {
                let mut looking = lock(&self.inside.looking);
                if looking.day.is_none() { return; }
                looking.sights.insert(history.id, seen)
            };
            drop(before);
            if history.id == on_show {
                self.on_show = label;
                self.inside.cards_from(label.map_or(Source::Present(on_show), source_of));
            }
        }
    }

    /// The first state after a day: one from the disc, or the present itself when the year
    /// is not over yet.
    fn as_of(&mut self, history: &History, day: Day) -> Option<(Arc<Sight>, Option<Label>)> {
        let present = lock(&self.inside.shown).get(&history.id).and_then(|s| s.sight.clone()).filter(|s| s.day >= day);
        let kept = self.inside.cellar.after(self.inside.root, history, day).filter(|k| present.as_ref().is_none_or(|p| k.lived < p.day));
        kept.and_then(|k| self.year(k).map(|s| (s, Some(k)))).or(present.map(|p| (p, None)))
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
        let Some(label) = self.on_show else { return };
        if !self.inside.is_asked(source_of(label)) { return; }
        if self.world.as_ref().is_none_or(|w| w.0 != label) { self.world = self.inside.cellar.world(&label).ok().map(|w| (label, w)); }
        if let Some((_, world)) = &self.world { self.inside.answer(source_of(label), world); }
    }
}

fn source_of(label: Label) -> Source { Source::Kept { course: label.course, lived: label.lived } }
