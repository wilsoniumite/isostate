//! What one game keeps on disc, and the thread that writes it.
//!
//! A game is a folder. Copy the folder and the game is copied.
//!
//! ```text
//! Blackford/
//!     game         name, region, beginning, edits, notes, and where it was left: small,
//!                  and written anew at every keeping
//!     planet       its own copy of the planet, written once
//!     facts        its own copy of the facts, written once
//!     picture.png  put there by whoever draws
//!     ground       the land as it was cut, written once
//!     years/       a state for each year, and what has happened
//!     vitals.csv   a line of counts for each year that was lived: for people who look after the game
//! ```
//!
//! The first three are the game. The rest only makes it quick: without it the years are
//! lived again from the beginning and come out the same.
//!
//! **Room.** A grown region takes much: 0.6 to 0.8 GB a year from 1843 to 1853 in a game of
//! Stella's, though every piece of it is written only once. When a game takes more than [`MOST_ROOM`], single years
//! go, first those that no history of the game leads through, then
//! those whose neighbours stand closest, so that what is left stays evenly spread from the first year to the last. Such a
//! year can still be looked at, as of its day, in the next one that was kept.
//!
//! The last ten years were never thinned out once. In that game they took all the room by themselves, and whoever looked back to 1751 or to
//! 1842 saw the land and the cards of December 1843, ninety years away. Now ten kept years stand some eleven years apart.

use crate::paper::{self, Kind};
use crate::pieces::{Heap, Label, What};
use crate::shelf::{self, Shelf};
use crate::{Game, History, HistoryId, Note};
use base::keep::{Unreadable, from_bytes, to_bytes};
use base::*;
use board::Beginning;
use facts::Catalogue;
use planet::{Planet, Region};
use record::Record;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex};
use world::{Ground, World};

use crate::inside::lock;

/// Bytes on the disc that one game may take before it lets go of single years. A guess at
/// what a player does not mind. A grown region fills it with some ten or eleven years.
const MOST_ROOM: u64 = 8 << 30;
/// Jobs that may lie waiting. Whoever brings one more waits, so that a slow disc slows the
/// date and does not fill the memory. A game that begins puts down its planet and its facts
/// at once, so it cannot be fewer than two.
const WAITING: usize = 2;

/// The part of a kept game that the shelf shows.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Front {
    pub name: String,
    pub planet: String,
    /// What the planet's copy is known by.
    pub planet_mark: u64,
    pub day: Day,
    pub people: u32,
    /// Seconds since 1970.
    pub kept: u64,
}

/// The game itself, without its planet and its facts.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Sheet {
    pub region: Region,
    pub beginning: Beginning,
    pub givens: Givens,
    pub notes: Vec<Note>,
    pub histories: Vec<History>,
    pub played: HistoryId,
    /// The last day each history had been lived to.
    pub left: Vec<(HistoryId, Day)>,
    pub compared_since: Option<Day>,
}

impl Sheet {
    /// A game that was kept before one could open in another year than 1750 says nothing of a year.
    pub fn read(bytes: &[u8]) -> Result<Sheet, Unreadable> {
        #[derive(Deserialize)]
        struct Begun { start: board::Start, full: f64, settlers: bool, seed: u64, years_before: i32 }
        #[derive(Deserialize)]
        struct Before { region: Region, beginning: Begun, givens: Givens, notes: Vec<Note>, histories: Vec<History>, played: HistoryId, left: Vec<(HistoryId, Day)>, compared_since: Option<Day> }
        // Read as one of today such a sheet has something in the place of the year that is none.
        let sound = |s: &Sheet| (calendar::FIRST_YEAR..calendar::FIRST_YEAR + 1000).contains(&s.beginning.year);
        let now = from_bytes::<Sheet>(bytes);
        if now.as_ref().is_ok_and(sound) { return now; }
        let Ok(b) = from_bytes::<Before>(bytes) else { return Err(now.err().unwrap_or(Unreadable("it opens in no year".to_string()))) };
        let beginning = Beginning { start: b.beginning.start, old_land: None, full: b.beginning.full, settlers: b.beginning.settlers, seed: b.beginning.seed, years_before: b.beginning.years_before, year: calendar::FIRST_YEAR };
        Ok(Sheet { region: b.region, beginning, givens: b.givens, notes: b.notes, histories: b.histories, played: b.played, left: b.left, compared_since: b.compared_since })
    }
}

/// Something for the thread that writes.
pub(crate) enum Job {
    State(Label, Vec<u8>),
    /// With the history it tells of, so that one can see through which states it passes.
    Record(Label, Box<History>, Arc<Record>),
    Ground(Arc<Ground>),
    Planet(Arc<Planet>),
    Facts(Arc<Catalogue>),
    /// A line for `vitals.csv`, the history it tells of, and the first year that is that one's own.
    Counts(HistoryId, i32, crate::vitals::Year),
    /// The game as it is now. What it has no more use for is cleared away after it.
    Sheet { front: Front, sheet: Box<Sheet>, root: u64 },
    /// Says when everything given before has been written.
    Settle(SyncSender<()>),
}

/// The record of a history, as far as it goes.
#[derive(Clone)]
pub(crate) struct Told { pub history: History, pub until: Day, pub record: Arc<Record> }

/// A world to live on from, and what had happened until then.
pub(crate) struct Start { pub world: World, pub record: Record, pub lived: Day }

pub(crate) struct Cellar {
    pub folder: PathBuf,
    heap: Heap,
    ground: Mutex<Option<Arc<Ground>>>,
    jobs: Mutex<Option<SyncSender<Job>>>,
    trouble: Mutex<Option<Said>>,
    /// The kept years could not be read, and are being lived again.
    older: std::sync::atomic::AtomicBool,
    planet_mark: AtomicU64,
}

impl Cellar {
    /// Gives the cellar and the jobs its thread has to do ([`mind`]).
    pub fn open(folder: PathBuf) -> (Arc<Cellar>, Receiver<Job>) {
        let (give, take) = sync_channel(WAITING);
        let cellar = Cellar {
            heap: Heap::open(folder.join("years")),
            folder,
            ground: Mutex::new(None),
            jobs: Mutex::new(Some(give)),
            trouble: Mutex::new(None),
            older: std::sync::atomic::AtomicBool::new(false),
            planet_mark: AtomicU64::new(0),
        };
        (Arc::new(cellar), take)
    }

    pub fn give(&self, job: Job) {
        let to = lock(&self.jobs).clone();
        if let Some(to) = to { let _ = to.send(job); }
    }
    /// Waits until everything given so far lies on the disc.
    pub fn settle(&self) {
        let (done, wait) = sync_channel(1);
        self.give(Job::Settle(done));
        let _ = wait.recv();
    }
    /// No more jobs. The thread ends when it has done those it has.
    pub fn close(&self) { lock(&self.jobs).take(); }
    pub fn trouble(&self) -> Option<Said> { lock(&self.trouble).clone().or_else(|| self.older.load(Ordering::Relaxed).then(|| Said::new("game.trouble.older"))) }
    pub fn planet_mark(&self) -> u64 { self.planet_mark.load(Ordering::Relaxed) }

    pub fn labels(&self) -> Vec<Label> { self.heap.labels() }

    /// What never changes in this region. All worlds of a game share it.
    pub fn ground(&self) -> Option<Arc<Ground>> {
        let mut ground = lock(&self.ground);
        if ground.is_none() { *ground = paper::read::<()>(&self.folder.join("ground"), Kind::Ground).and_then(|(_, body)| Ground::fetch(&body)).ok(); }
        ground.clone()
    }
    /// The ground of a region that has just been cut.
    pub fn begin_with(&self, ground: Arc<Ground>) {
        *lock(&self.ground) = Some(ground.clone());
        self.give(Job::Ground(ground));
    }

    /// Is the state of this day kept already, by whichever history?
    pub fn has(&self, course: u64, lived: Day) -> bool { self.heap.labels().iter().any(|l| l.what == What::Year && l.course == course && l.lived == lived) }

    /// The first kept state of a history from a day on.
    pub fn after(&self, root: u64, history: &History, day: Day) -> Option<Label> {
        self.heap.labels().into_iter().filter(|l| l.what != What::Record && l.lived >= day && l.course == history.course(root, l.lived)).min_by_key(|l| (l.lived, l.what))
    }

    /// The last kept state of a history up to a day.
    pub fn before(&self, root: u64, history: &History, day: Day) -> Option<Label> {
        self.heap.labels().into_iter().filter(|l| l.what != What::Record && l.lived <= day && l.course == history.course(root, l.lived)).max_by_key(|l| (l.lived, l.what))
    }

    pub fn world(&self, label: &Label) -> Result<World, Unreadable> {
        let ground = self.ground().ok_or_else(|| paper::cannot(&self.folder.join("ground"), "not there"))?;
        World::fetch_year(&ground, &self.heap.get(label)?)
    }

    /// The latest state on the way of a history that is not later than a day, with the
    /// record that belongs to it. `first` is the first day of the game. None if the history has to be begun from the beginning.
    pub fn start(&self, root: u64, first: Day, history: &History, by: Day, told: &[Told]) -> Option<Start> {
        self.settle();
        let mut labels: Vec<Label> = self.heap.labels();
        labels.retain(|l| l.what != What::Record && l.lived <= by && l.course == history.course(root, l.lived));
        labels.sort_by_key(|l| Reverse((l.lived, l.what)));
        labels.dedup_by_key(|l| l.lived);
        let found = labels.iter().find_map(|l| {
            let record = self.record(root, first, l, told)?;
            let world = self.world(l).ok()?;
            Some(Start { world, record, lived: l.lived })
        });
        // There are years and not one of them can be read: an older version of the game wrote
        // them in another form. The history is lived again from what the player did, which is
        // told, and the old years are put aside so that the new ones find room under their names.
        // Where a later year can be read it is only this one that the disc has spoilt, and the
        // others stay where they are.
        if found.is_none() && !labels.is_empty() {
            let last = self.heap.labels().into_iter().filter(|l| l.what != What::Record).max_by_key(|l| (l.lived, l.what));
            let other_form = last.is_none_or(|l| self.world(&l).is_err());
            if other_form && self.heap.set_aside().is_ok() { self.older.store(true, Ordering::Relaxed); }
        }
        found
    }

    /// What had happened until a state: cut from the record of any history that passed
    /// through it, at hand or on disc.
    fn record(&self, root: u64, first: Day, state: &Label, told: &[Told]) -> Option<Record> {
        if state.lived < first { return Some(Record::default()); }
        let passes = |h: &History| h.course(root, state.lived) == state.course;
        if let Some(t) = told.iter().find(|t| t.until >= state.lived && passes(&t.history)) { return Some(t.record.until(state.lived)); }
        let labels = self.heap.labels();
        labels
            .iter()
            .rev()
            .filter(|l| l.what == What::Record && l.lived >= state.lived)
            .filter_map(|l| self.heap.get(l).and_then(|b| from_bytes::<(History, Record)>(&b)).ok())
            .find(|(history, _)| passes(history))
            .map(|(_, record)| record.until(state.lived))
    }

    /// The whole record of a history that is not being lived, and the day it goes to.
    pub fn told(&self, id: HistoryId) -> Option<Told> {
        let label = self.heap.labels().into_iter().rev().find(|l| l.what == What::Record && l.history == id)?;
        let (history, record) = self.heap.get(&label).and_then(|b| from_bytes::<(History, Record)>(&b)).ok()?;
        Some(Told { history, until: label.lived, record: Arc::new(record) })
    }

    /// Copies all that lies here into another folder, apart from the sheet, which its
    /// caller writes as the game is now.
    pub fn copy_to(&self, folder: &Path) -> io::Result<()> {
        self.settle();
        self.heap.copy_to(&folder.join("years"))?;
        for name in ["planet", "facts", "ground"] {
            let from = self.folder.join(name);
            if from.exists() { crate::pieces::share(&from, &folder.join(name))?; }
        }
        // These two are written anew in their place, so they must not be the same file.
        for name in [shelf::PICTURE, crate::vitals::FILE] {
            let from = self.folder.join(name);
            if from.exists() { std::fs::copy(&from, folder.join(name))?; }
        }
        Ok(())
    }
}

/// The thread that writes. Ends when the cellar is closed.
pub(crate) fn mind(cellar: Arc<Cellar>, jobs: Receiver<Job>) {
    for job in jobs {
        let done = match job {
            Job::State(label, bytes) => cellar.heap.put(label, &bytes),
            Job::Record(label, history, record) => cellar.heap.put(label, &to_bytes(&(&*history, &*record))),
            Job::Ground(ground) => paper::write(&cellar.folder.join("ground"), Kind::Ground, &(), &ground.keep()).map(|_| ()),
            Job::Planet(planet) => keep_planet(&cellar.folder, &planet).map(|mark| cellar.planet_mark.store(mark, Ordering::Relaxed)),
            Job::Facts(all) => paper::write(&cellar.folder.join("facts"), Kind::Facts, &(), &to_bytes(&*all)).map(|_| ()),
            Job::Counts(history, own, year) => crate::vitals::put(&cellar.folder.join(crate::vitals::FILE), history, own, &year),
            Job::Sheet { mut front, sheet, root } => {
                // The planet is written before the first sheet, and only then is its mark known.
                front.planet_mark = cellar.planet_mark();
                let written = write_sheet(&cellar.folder, &front, &sheet);
                written.and_then(|_| clear_away(&cellar.heap, root, &sheet.histories))
            }
            Job::Settle(done) => {
                let _ = done.send(());
                continue;
            }
        };
        *lock(&cellar.trouble) = done.err().map(|e| Said::new("game.trouble.disc").with(Arg::Name(e.to_string())));
    }
}

pub(crate) fn write_sheet(folder: &Path, front: &Front, sheet: &Sheet) -> io::Result<()> {
    paper::write(&folder.join(shelf::SHEET), Kind::Game, front, &to_bytes(sheet)).map(|_| ())
}

/// Writes the game's own copy of its planet. If the same planet lies on the shelf both are
/// one file on the disc: nobody ever changes it, a new one only takes its place.
fn keep_planet(folder: &Path, planet: &Planet) -> io::Result<u64> {
    let bytes = to_bytes(planet);
    let mark = base::keep::fingerprint(&bytes);
    let to = folder.join("planet");
    let twin = Shelf::around(folder).and_then(|s| s.planet_known_by(mark));
    if let Some(twin) = twin {
        std::fs::create_dir_all(folder)?;
        if crate::pieces::share(&twin, &to).is_ok() { return Ok(mark); }
    }
    paper::write(&to, Kind::Planet, &shelf::PlanetFront::of(planet), &bytes)
}

/// Reads a game back: what the player made, where it was left, and its planet and facts.
pub(crate) fn read(folder: &Path) -> Result<(Game, Sheet, u64), Unreadable> {
    let (front, body) = paper::read::<Front>(&folder.join(shelf::SHEET), Kind::Game)?;
    let sheet = Sheet::read(&body)?;
    let (planet, all) = rayon::join(
        || paper::read::<shelf::PlanetFront>(&folder.join("planet"), Kind::Planet).and_then(|(_, b)| from_bytes::<Planet>(&b)),
        || paper::read::<()>(&folder.join("facts"), Kind::Facts).and_then(|(_, b)| from_bytes::<Catalogue>(&b)),
    );
    let game = Game {
        name: front.name,
        planet: Arc::new(planet?),
        region: sheet.region.clone(),
        facts: Arc::new(all?),
        beginning: sheet.beginning.clone(),
        givens: sheet.givens.clone(),
        notes: sheet.notes.clone(),
        histories: sheet.histories.clone(),
    };
    Ok((game, sheet, front.planet_mark))
}

impl Cellar {
    /// The planet lies here already, for a game that was read back.
    pub fn planet_is(&self, mark: u64) { self.planet_mark.store(mark, Ordering::Relaxed); }
}

/// Throws away what is out of date, and thins out old years when there is no room.
fn clear_away(heap: &Heap, root: u64, histories: &[History]) -> io::Result<()> {
    let labels = heap.labels();
    // Of the states in which a history was left, and of its records, the last one counts. A
    // record stays even when its last edits were taken back: its earlier years are still true.
    let mut last: BTreeMap<(What, HistoryId), Label> = BTreeMap::new();
    for l in labels.iter().filter(|l| l.what != What::Year) { last.insert((l.what, l.history), *l); }
    let alive = |l: &Label| histories.iter().any(|h| h.course(root, l.lived) == l.course);
    let of_the_game = |l: &Label| histories.iter().any(|h| h.id == l.history);
    let stale = |l: &Label| match l.what {
        What::Year => false,
        What::Left => last.get(&(l.what, l.history)) != Some(l) || !alive(l),
        What::Record => last.get(&(l.what, l.history)) != Some(l) || !of_the_game(l),
    };
    let gathered = heap.only(|l| !stale(l));
    // Only what is left now says whether there is room.
    let labels = heap.labels();
    let mut gone: BTreeSet<Label> = BTreeSet::new();
    let room = heap.room();
    if room > MOST_ROOM {
        let years: Vec<Label> = labels.iter().filter(|l| l.what == What::Year).copied().collect();
        let orphans: Vec<Label> = years.iter().filter(|l| !alive(l)).copied().collect();
        if orphans.is_empty() {
            let a_year = (room / labels.len().max(1) as u64).max(1);
            gone.extend(closest(&years, ((room - MOST_ROOM) / a_year + 1) as usize));
        } else {
            gone.extend(orphans);
        }
    }
    // On a full disc nothing can be gathered, and then it helps all the more to throw away.
    heap.only(|l| !gone.contains(l)).and(gathered)
}

/// The years that are missed least: those whose neighbours before and after stand closest
/// together, the oldest first. The first state of all stays, and the last.
fn closest(years: &[Label], how_many: usize) -> BTreeSet<Label> {
    let mut lines: BTreeMap<HistoryId, Vec<Label>> = BTreeMap::new();
    for l in years { lines.entry(l.history).or_default().push(*l); }
    for line in lines.values_mut() { line.sort_by_key(|l| l.lived); }
    let mut gone = BTreeSet::new();
    for _ in 0..how_many {
        let mut best: Option<(i32, Day, HistoryId, usize)> = None;
        for (id, line) in &lines {
            for (i, w) in line.windows(3).enumerate() {
                let gap = (w[2].lived - w[0].lived, w[1].lived, *id, i + 1);
                if best.is_none_or(|b| gap < b) { best = Some(gap); }
            }
        }
        let Some((_, _, id, i)) = best else { break };
        if let Some(line) = lines.get_mut(&id) { gone.insert(line.remove(i)); }
    }
    gone
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A century is lived, each year is kept, and only ten of them have room. Then no day of it is much further from a kept one than it has to be.
    #[test]
    fn a_century_stays_in_sight() {
        const ROOM: usize = 10;
        const YEARS: i32 = 104;
        let mut kept: Vec<Label> = Vec::new();
        for year in 0..=YEARS {
            kept.push(Label { what: What::Year, history: HistoryId(0), course: 0, lived: Day(year * calendar::DAYS_IN_YEAR) });
            let gone = closest(&kept, kept.len().saturating_sub(ROOM));
            kept.retain(|l| !gone.contains(l));
        }
        let years: Vec<i32> = kept.iter().map(|l| l.lived.0 / calendar::DAYS_IN_YEAR).collect();
        assert_eq!((years.len(), years[0], years[ROOM - 1]), (ROOM, 0, YEARS));
        assert!(years.windows(2).all(|w| w[1] - w[0] <= 2 * YEARS / (ROOM as i32 - 1)), "{years:?}");
    }
}
