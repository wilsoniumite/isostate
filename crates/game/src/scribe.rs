//! Writes the record of one history, on a thread of its own, and puts up what it has
//! written for the player to see.
//!
//! Taking down a month reads every figure on the board. The world does not wait for it: it
//! hands over a sight and goes on with the next day. It only waits when the scribe is
//! several months behind.

use crate::History;
use crate::cellar::{Job, Told};
use crate::inside::Inside;
use crate::vitals::{Counted, Year};
use base::*;
use board::Happening;
use record::{Record, Sight};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};

/// Months that may wait to be taken down.
const WAITING: usize = 2;

/// What the world hands over.
struct Leaf {
    /// The history as it was then, with the edits made until that day, and the day.
    history: History,
    day: Day,
    happenings: Vec<Happening>,
    edited: Vec<Day>,
    /// The region on that day, and whether it was the last of its month and goes into the
    /// record.
    sight: Option<Arc<Sight>>,
    month_end: bool,
    /// What was counted in the world at the end of a year, for the line that tells of it.
    counted: Option<Counted>,
    /// Whoever wants the record as it is once this has been written.
    answer: Option<SyncSender<Arc<Record>>>,
}

pub(crate) struct Scribe { to: SyncSender<Leaf>, happenings: Vec<Happening>, edited: Vec<Day> }

/// The scribe's thread has broken down. Its history cannot go on without a record.
#[derive(Debug)]
pub(crate) struct Gone;

impl Scribe {
    pub fn new(inside: Arc<Inside>, record: Record) -> Scribe {
        let (to, from) = sync_channel(WAITING);
        // Should the thread not start, the first leaf finds nobody and the history stops.
        let _ = std::thread::Builder::new().name("scribe".to_string()).spawn(move || write(&inside, record, from));
        Scribe { to, happenings: Vec::new(), edited: Vec::new() }
    }

    /// Told with the next leaf.
    pub fn tell(&mut self, happenings: Vec<Happening>) { self.happenings.extend(happenings); }
    pub fn edited(&mut self, day: Day) { self.edited.push(day); }

    /// The region as it stands on a day, for all to see.
    pub fn hand(&mut self, history: &History, day: Day, sight: Sight, month_end: bool) -> Result<(), Gone> { self.leaf(history, day, Some(Arc::new(sight)), month_end, None, None) }

    /// The year is over and its last month was handed in: a line of counts for it goes into the folder of the game.
    pub fn count(&mut self, history: &History, counted: Counted) -> Result<(), Gone> { self.leaf(history, counted.day, None, false, Some(counted), None) }

    /// Waits until everything has been written, and gives the record.
    pub fn settle(&mut self, history: &History, day: Day) -> Result<Arc<Record>, Gone> {
        let (answer, wait) = sync_channel(1);
        self.leaf(history, day, None, false, None, Some(answer))?;
        wait.recv().map_err(|_| Gone)
    }

    fn leaf(&mut self, history: &History, day: Day, sight: Option<Arc<Sight>>, month_end: bool, counted: Option<Counted>, answer: Option<SyncSender<Arc<Record>>>) -> Result<(), Gone> {
        let happenings = std::mem::take(&mut self.happenings);
        let edited = std::mem::take(&mut self.edited);
        self.to.send(Leaf { history: history.clone(), day, happenings, edited, sight, month_end, counted, answer }).map_err(|_| Gone)
    }
}

/// Takes down whatever lies there, then puts up the latest. When several months have come
/// at once only the last is shown, and all of them are written.
fn write(inside: &Inside, mut record: Record, from: Receiver<Leaf>) {
    while let Ok(first) = from.recv() {
        let mut answers = Vec::new();
        let mut sight = None;
        let mut next = Some(first);
        let mut last = None;
        while let Some(leaf) = next {
            for day in leaf.edited { record.edited(day); }
            if !leaf.happenings.is_empty() { record.tell(leaf.happenings); }
            if let Some(s) = leaf.sight {
                if leaf.month_end { record.take(&s); } else { record.take_so_far(&s); }
                sight = Some(s);
            }
            if let Some(c) = leaf.counted {
                let own = leaf.history.from.map_or(i32::MIN, |(_, last)| (last + 1).year());
                inside.cellar.give(Job::Counts(leaf.history.id, own, Year::of(&record, &inside.game().facts, &c)));
            }
            answers.extend(leaf.answer);
            last = Some((leaf.history, leaf.day));
            next = from.try_recv().ok();
        }
        let Some((history, until)) = last else { continue };
        let written = Arc::new(record.clone());
        inside.show(sight, Told { history, until, record: written.clone() });
        // Whoever does not wait any more does not need the answer.
        for a in answers { let _ = a.send(written.clone()); }
    }
}
