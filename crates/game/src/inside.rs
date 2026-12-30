//! What the threads of a running game share.
//!
//! Every lock here is held only to put something down or to pick it up, never while
//! anything is worked out. That is why asking never waits. Whoever needs two of them takes
//! one after the other and never both at once.

use crate::beside::Ask;
use crate::cellar::{Cellar, Told};
use crate::{Earlier, Game, History, HistoryId, Order, Standing};
use base::*;
use board::{Card, Thing};
use rayon::{ThreadPool, ThreadPoolBuilder};
use record::{Figure, Record, Sight};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use world::World;

/// Records of courses that were given up, kept at hand in case the player wants them back.
const FORMER: usize = 8;

/// All that is shared. Its parts are the business of this crate alone.
pub struct Inside {
    pub(crate) cellar: Arc<Cellar>,
    /// What the beginning is known by ([`crate::course::root_of`]).
    pub(crate) root: u64,
    pub(crate) hands: Hands,
    pub(crate) ending: AtomicBool,
    /// The played history stands still, and what the computer can do is free.
    pub(crate) resting: AtomicBool,
    /// The player has asked to live on from the day they look at. Until the new history has
    /// come to that day they go on seeing it in the old one, and a call back to the present
    /// means the new one's.
    pub(crate) turning: AtomicBool,
    /// The day the played history is on its way to while years are lived again. That is
    /// where the game was left if it ends meanwhile.
    pub(crate) heading: Mutex<Option<Day>>,

    pub(crate) game: Mutex<Arc<Game>>,
    pub(crate) standing: Mutex<Standing>,
    pub(crate) shown: Mutex<BTreeMap<HistoryId, Shown>>,
    pub(crate) looking: Mutex<Looking>,
    pub(crate) cards: Mutex<Cards>,
    pub(crate) shades: Mutex<BTreeMap<Figure, Shade>>,
    former: Mutex<VecDeque<Told>>,
    attic: Mutex<(Vec<Arc<Sight>>, Vec<Arc<Record>>)>,

    pub(crate) orders: Mutex<VecDeque<Order>>,
    pub(crate) asks: Mutex<Vec<Ask>>,
    /// One for each thread that waits for something to do.
    pub(crate) life: Bell,
    pub(crate) past: Bell,
    pub(crate) beside: Bell,
    pub(crate) threads: Mutex<Vec<JoinHandle<()>>>,
}

/// The last finished month of a history.
#[derive(Clone)]
pub(crate) struct Shown { pub sight: Option<Arc<Sight>>, pub told: Told }

/// The earlier day the player looks at.
#[derive(Default)]
pub(crate) struct Looking {
    pub day: Option<Day>,
    /// Each history as of that day, once it has been fetched.
    pub sights: BTreeMap<HistoryId, Arc<Sight>>,
    /// The year that is being fetched from the disc, by its last day.
    pub fetching: Option<Day>,
    /// What the region on show is told from.
    pub earlier: Option<Earlier>,
    /// The record of the history on show with months that were lived again, where it had let them go;
    /// and the record it was made from.
    pub record: Option<(HistoryId, Arc<Record>, Arc<Record>)>,
}

/// Who can answer for what is on show: the world of a history as it runs, or a kept one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Source { #[default] Nobody, Present(HistoryId), Kept { course: u64, lived: Day } }

/// Cards asked for and answered.
#[derive(Default)]
pub(crate) struct Cards {
    pub source: Source,
    /// Counts up whenever what is on show has changed. A card from an earlier turn is shown
    /// until the new one has come.
    pub turn: u64,
    pub made: BTreeMap<Thing, Made>,
    pub wanted: BTreeSet<Thing>,
}

#[derive(Clone, Default)]
pub(crate) struct Made { pub card: Option<Arc<Card>>, pub turn: Option<u64>, pub asked: u64 }

/// How far the coin histories spread in one figure.
pub(crate) struct Shade { pub asked: Instant, pub worked_at: Option<Day>, pub line: Vec<(Day, f32, f32)> }

/// Whatever a thread left behind when it broke is still the best there is.
pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(PoisonError::into_inner) }

/// The clock on the wall, for how fast the days are shown and how often a game is kept. No
/// rule of the world ever sees it.
#[allow(clippy::disallowed_methods)]
pub(crate) fn now() -> Instant { Instant::now() }

/// Wakes one thread. A ring is remembered until it is heard.
#[derive(Default)]
pub(crate) struct Bell { rung: Mutex<bool>, heard: Condvar }

impl Bell {
    pub fn ring(&self) {
        *lock(&self.rung) = true;
        self.heard.notify_all();
    }
    /// Waits for a ring, or so long at most. True if it rang.
    pub fn wait(&self, at_most: Duration) -> bool {
        let rung = lock(&self.rung);
        let (mut rung, _) = self.heard.wait_timeout_while(rung, at_most, |rung| !*rung).unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut *rung)
    }
}

/// The threads that worlds do their sums on. The played history gets as many as are of use to it
/// ([`MOST`]), and one is always left for the picture. A second, smaller lot is for the
/// histories beside it, so that they never stand in its way.
pub(crate) struct Hands { world: Option<ThreadPool>, spare: Option<ThreadPool> }

/// No world gets quicker by more threads than this: a year of a whole region takes as long on 47 as on
/// 16, and where others are at work on the computer a quarter longer (SPEED.md). What is over is for the
/// picture and for the histories beside.
const MOST: usize = 16;

impl Hands {
    /// The threads that the played history gets.
    pub fn many() -> usize { (rayon::current_num_threads() - 1).clamp(1, MOST) }

    pub fn new() -> Hands {
        // As many as the computer has, or as RAYON_NUM_THREADS allows where others are at work too.
        let all = rayon::current_num_threads();
        let lot = |many: usize, name: &'static str| ThreadPoolBuilder::new().num_threads(many.max(1)).thread_name(move |i| format!("{name} {i}")).build().ok();
        Hands { world: lot(Hands::many(), "world"), spare: lot(all / 4, "beside") }
    }
    pub fn world<R: Send>(&self, work: impl FnOnce() -> R + Send) -> R { on(&self.world, work) }
    pub fn spare<R: Send>(&self, work: impl FnOnce() -> R + Send) -> R { on(&self.spare, work) }
}

/// Where no lot could be had the work is done on the threads everybody shares.
fn on<R: Send>(lot: &Option<ThreadPool>, work: impl FnOnce() -> R + Send) -> R {
    match lot {
        Some(lot) => lot.install(work),
        None => work(),
    }
}

impl Inside {
    pub(crate) fn new(cellar: Arc<Cellar>, game: Game, played: HistoryId, ends: BTreeMap<HistoryId, Day>, compared_since: Option<Day>) -> Inside {
        let root = crate::course::root_of(&game);
        let first = game.beginning.first_day();
        let day = ends.get(&played).copied().unwrap_or(first);
        let standing = Standing {
            day,
            looking_at: None,
            earlier: None,
            playing: None,
            seconds_a_year: 0.0,
            busy: None,
            stopped: None,
            let_pass: None,
            histories: game.histories.iter().map(|h| (h.id, h.what, ends.get(&h.id).copied().unwrap_or(first))).collect(),
            played,
            shown: played,
            compared_since,
            trouble: None,
        };
        Inside {
            cellar,
            root,
            hands: Hands::new(),
            ending: AtomicBool::new(false),
            resting: AtomicBool::new(true),
            turning: AtomicBool::new(false),
            heading: Mutex::default(),
            game: Mutex::new(Arc::new(game)),
            standing: Mutex::new(standing),
            shown: Mutex::default(),
            looking: Mutex::default(),
            cards: Mutex::new(Cards { source: Source::Present(played), ..Cards::default() }),
            shades: Mutex::default(),
            former: Mutex::default(),
            attic: Mutex::default(),
            orders: Mutex::default(),
            asks: Mutex::default(),
            life: Bell::default(),
            past: Bell::default(),
            beside: Bell::default(),
            threads: Mutex::default(),
        }
    }

    pub(crate) fn is_ending(&self) -> bool { self.ending.load(Ordering::Relaxed) }
    pub(crate) fn is_resting(&self) -> bool { self.resting.load(Ordering::Relaxed) }

    // ------------------------------------------------------------ the game and its histories

    pub(crate) fn game(&self) -> Arc<Game> { lock(&self.game).clone() }
    /// The first day that is lived in it: of whatever year it opens in.
    pub(crate) fn first_day(&self) -> Day { lock(&self.game).beginning.first_day() }
    /// Changes the game. Whoever holds the old one keeps it as it was.
    pub(crate) fn change_game(&self, change: impl FnOnce(&mut Game)) { change(Arc::make_mut(&mut *lock(&self.game))); }
    pub(crate) fn history(&self, id: HistoryId) -> Option<History> { lock(&self.game).history(id).cloned() }
    pub(crate) fn played(&self) -> HistoryId { lock(&self.standing).played }
    pub(crate) fn on_show(&self) -> HistoryId { lock(&self.standing).shown }

    /// The last day a history has been lived to.
    pub(crate) fn end_of(&self, id: HistoryId) -> Option<Day> { lock(&self.standing).histories.iter().find(|h| h.0 == id).map(|h| h.2) }
    pub(crate) fn lived_to(&self, id: HistoryId, day: Day) {
        let mut s = lock(&self.standing);
        if let Some(h) = s.histories.iter_mut().find(|h| h.0 == id) { h.2 = day; }
        if s.played == id { s.day = day; }
    }
    /// Brings the list for the timeline in step with the game's.
    pub(crate) fn list_histories(&self) {
        let game = self.game();
        let mut s = lock(&self.standing);
        let old = std::mem::take(&mut s.histories);
        let end = |id: HistoryId, from: Day| old.iter().find(|h| h.0 == id).map_or(from, |h| h.2);
        s.histories = game.histories.iter().map(|h| (h.id, h.what, end(h.id, h.from.map_or(game.beginning.first_day(), |f| f.1)))).collect();
    }
    pub(crate) fn busy(&self, with: Option<(Said, f32)>) { lock(&self.standing).busy = with; }

    // ------------------------------------------------------------------------- what is shown

    /// Puts up what a history has come to. Called by the one who writes its record.
    pub(crate) fn show(&self, sight: Option<Arc<Sight>>, told: Told) {
        let id = told.history.id;
        let new = sight.is_some();
        let old = {
            let mut shown = lock(&self.shown);
            let before = shown.remove(&id);
            let (was, record) = before.map_or((None, None), |s| (s.sight, Some(s.told.record)));
            let (now, old) = if new { (sight, was) } else { (was, None) };
            shown.insert(id, Shown { sight: now, told });
            (old, record)
        };
        self.put_by(old.0, old.1);
        if new {
            let mut cards = lock(&self.cards);
            if cards.source == Source::Present(id) { cards.next(); }
        }
        // The spread of the compared histories can be worked out for one month more.
        if id != self.played() { self.beside.ring(); }
    }

    /// Lets go of the picture of a history that is no longer lived. Its record stays.
    pub(crate) fn park(&self, id: HistoryId) {
        let sight = lock(&self.shown).get_mut(&id).and_then(|s| s.sight.take());
        self.put_by(sight, None);
    }

    /// Turns to an earlier day, or back to the present. The day counts at once; the region
    /// as of that day follows when it has been fetched.
    pub(crate) fn look_at(&self, day: Option<Day>) {
        let on_show = self.on_show();
        let end = self.end_of(on_show).unwrap_or(self.first_day());
        let day = day.map(|d| d.max(self.first_day())).filter(|d| *d < end);
        lock(&self.standing).looking_at = day;
        let left: Vec<Arc<Sight>> = {
            let mut looking = lock(&self.looking);
            looking.day = day;
            if day.is_none() {
                (looking.earlier, looking.record) = (None, None);
                std::mem::take(&mut looking.sights).into_values().collect()
            } else { Vec::new() }
        };
        drop(left);
        if day.is_none() { self.cards_from(Source::Present(on_show)); }
        self.past.ring();
    }

    /// Chooses the history on show.
    pub(crate) fn turn_to(&self, id: HistoryId) {
        lock(&self.standing).shown = id;
        let day = lock(&self.looking).day;
        self.look_at(day);
    }

    /// Remembers what was written of a history, because it is about to take another course.
    pub(crate) fn remember(&self, id: HistoryId) {
        let Some(told) = lock(&self.shown).get(&id).map(|s| s.told.clone()) else { return };
        let mut former = lock(&self.former);
        former.push_front(told);
        former.truncate(FORMER);
    }

    /// A history that is no longer part of the game leaves the screen.
    pub(crate) fn drop_from_show(&self, id: HistoryId) {
        let gone = lock(&self.shown).remove(&id);
        if let Some(s) = gone { self.put_by(s.sight, Some(s.told.record)); }
    }

    /// Every record at hand, for whoever wants to live on from an earlier year.
    pub(crate) fn told(&self) -> Vec<Told> {
        let mut out: Vec<Told> = lock(&self.shown).values().map(|s| s.told.clone()).collect();
        out.extend(lock(&self.former).iter().cloned());
        out
    }

    /// To let go of a whole region takes a hundredth of a second or more, and it falls to
    /// whoever lets go last. That must not be the thread that draws. So what has been shown
    /// lies here until nobody else holds it, and is let go of by the one who brings the next.
    pub(crate) fn put_by(&self, sight: Option<Arc<Sight>>, record: Option<Arc<Record>>) {
        let free = {
            let mut attic = lock(&self.attic);
            attic.0.extend(sight);
            attic.1.extend(record);
            let alone = |s: &Arc<Sight>| Arc::strong_count(s) == 1 && Arc::strong_count(&s.land) == 1 && Arc::strong_count(&s.ways) == 1 && Arc::strong_count(&s.board) == 1;
            let (free, held): (Vec<_>, Vec<_>) = std::mem::take(&mut attic.0).into_iter().partition(alone);
            let (told, still): (Vec<_>, Vec<_>) = std::mem::take(&mut attic.1).into_iter().partition(|r| Arc::strong_count(r) == 1);
            *attic = (held, still);
            (free, told)
        };
        drop(free);
    }

    // -------------------------------------------------------------------------------- cards

    /// From now on somebody else answers. What the one before said is no longer true.
    pub(crate) fn cards_from(&self, source: Source) {
        let mut cards = lock(&self.cards);
        if cards.source != source { *cards = Cards { source, turn: cards.turn + 1, ..Cards::default() }; }
    }

    /// The same, where the new one knows better what the old one said nearly right: the old cards
    /// stand until the new ones are there, and nothing on the page jumps.
    pub(crate) fn cards_better_from(&self, source: Source) {
        let mut cards = lock(&self.cards);
        if cards.source == source { return; }
        cards.source = source;
        cards.wanted.clear();
        cards.next();
    }

    /// Answers what has been asked, if this world is the one to ask.
    pub(crate) fn answer(&self, source: Source, world: &World) {
        let (wanted, turn) = {
            let mut cards = lock(&self.cards);
            if cards.source != source || cards.wanted.is_empty() { return; }
            (std::mem::take(&mut cards.wanted), cards.turn)
        };
        for thing in wanted {
            let card = world.card(thing).map(Arc::new);
            let mut cards = lock(&self.cards);
            if cards.source != source { return; }
            let made = cards.made.entry(thing).or_default();
            (made.card, made.turn) = (card, Some(turn));
        }
    }

    /// Has something been asked that this one should answer?
    pub(crate) fn is_asked(&self, source: Source) -> bool {
        let cards = lock(&self.cards);
        cards.source == source && !cards.wanted.is_empty()
    }

    /// Wakes the thread that has the world on show.
    pub(crate) fn ring_for_cards(&self, source: Source) {
        match source {
            Source::Nobody => {}
            Source::Present(id) if id == self.played() => self.life.ring(),
            Source::Present(_) => self.beside.ring(),
            Source::Kept { .. } => self.past.ring(),
        }
    }

}

impl Cards {
    /// A new turn. Cards nobody has asked for in the last two are let go.
    fn next(&mut self) {
        self.turn += 1;
        let turn = self.turn;
        self.made.retain(|_, m| m.asked + 2 >= turn);
    }
}
