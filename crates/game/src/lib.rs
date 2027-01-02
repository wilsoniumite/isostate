//! A game: a planet, a beginning and a list of edits, and the histories that come of
//! them (design pages 18 and 21).
//!
//! Knows: how to run a world on threads of its own, keep it every year, go back, part a
//! history in two, save and load.
//! Does not know: what is in a world or on the screen.
//! Promises: asking never waits. [`Player::now`] and its kin give the last finished
//! month at once, however busy the world is. The same game gives the same history.
//!
//! **Going back** needs nothing special. The state of a history is kept once a year. At once an
//! earlier day is the kept year after it, seen as of that day, with whatever the record has by the
//! month put back into it. As soon as the player rests there, its month is lived again out of the
//! kept year before it, and then everything on the screen is of that month ([`Earlier`]). Living on
//! from there is the kept year before it as well, and the days between lived again.
//!
//! **Undo** takes an edit off the list and lives again from the kept year before it.
//!
//! **Two histories** share everything up to the day they part. The coin histories, which
//! show how far lines part by themselves, run when there is room for them.
//!
//! # Who does what
//!
//! | File | What it does | On |
//! |---|---|---|
//! | `life` and `orders` | lives the played history and does what the player asks | a thread |
//! | `scribe` | takes the board down into the record and shows the month | a thread for each history |
//! | `past` | fetches earlier years and answers for them | a thread |
//! | `beside` | the histories to compare with, and their spread | a thread |
//! | `cellar` | writes and finds what is kept on disc | a thread that writes |
//! | `course` | what a list of edits means | |
//! | `line` | one history: its world, its record, its last day | |
//! | `inside`, `player` | all that the threads share, and picking it up | |
//! | `alone` | a run with nobody looking | |
//! | `pieces`, `paper`, `shelf` | files | |
//! | `pace` | what a year will take on this computer, for the page on which a game begins | |
//! | `vitals` | one line of counts for each year that is lived, `vitals.csv` in the folder of the game | |
//!
//! **A state is known by what led to it:** the beginning and the edits made up to its day
//! ([`History::edits`]). Whoever needs a state asks for the latest one with the same past. So
//! a history that parts from another finds the years before the parting, an undone edit
//! finds the years without it, and nobody has to keep count of who shares what.

use base::*;
use board::{Beginning, Edit, EditWhat};
use facts::Catalogue;
use planet::{Planet, Region};
use record::{Record, Sight};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;

mod alone;
mod beside;
mod cellar;
mod course;
mod inside;
mod life;
mod line;
mod opened;
mod orders;
pub mod pace;
mod paper;
mod past;
mod pieces;
mod player;
mod scribe;
pub mod vitals;
/// Every given of every part, for the page of rules.
pub use world::{Layer, Sketch, all_givens};

pub use opened::Opened;
pub use pace::Pace;

pub mod shelf;
pub use shelf::{Fits, KeptGame, KeptPlanet, Shelf};

/// All that a game is. Everything else can be lived again from it.
#[derive(Clone, Serialize, Deserialize)]
pub struct Game {
    pub name: String,
    pub planet: Arc<Planet>,
    pub region: Region,
    pub facts: Arc<Catalogue>,
    pub beginning: Beginning,
    pub givens: Givens,
    pub notes: Vec<Note>,
    pub histories: Vec<History>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct HistoryId(pub u32);

/// One course of events. The first has no forebear.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct History {
    pub id: HistoryId,
    /// The history it left, and the last day they had in common.
    pub from: Option<(HistoryId, Day)>,
    /// Every edit of this history from the first day on, those before it parted among them,
    /// in the order in which they were made. So a history can be lived from this list
    /// alone. A history that begins on an earlier day takes the later edits along, switched
    /// off: they have not happened, and the page of edits can bring any of them back.
    pub edits: Vec<Edit>,
    pub what: HistoryWhat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HistoryWhat {
    Played,
    /// The region without the player's last edits, to compare with.
    Without,
    /// Nothing was changed but one coin.
    Coin,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Note { pub day: Day, pub at: Spot, pub text: String, pub picture: Option<PathBuf> }

/// What the player asks of the running game. Never waits.
#[derive(Clone, Debug)]
pub enum Order {
    Play(Speed),
    Pause,
    /// Runs on to a day and stops.
    RunTo(Day),
    Edit(EditWhat),
    EditOn(Day, EditWhat),
    /// Takes back the last edit of the played history. If the history began with it, the
    /// history goes, and the one it came from is taken up again.
    Undo,
    /// Switches edits off, or on again, by their places in the list. The years since the first of them are lived again once.
    Switch { edits: Vec<usize>, off: bool },
    /// Looks at an earlier day. None returns to the present.
    LookAt(Option<Day>),
    /// Lives on from the day looked at: a new played history. Given again for the same day
    /// before that history has gone on, it begins no other.
    LiveOnFrom(Day),
    /// Plays the region without the edits since a day beside this one, with so many coin
    /// histories.
    Compare { since: Day, coins: u32 },
    StopComparing,
    Follow(HistoryId),
    Note(Note),
    SaveNow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Speed { Days, Slow, Steady, Quick, Fast, AsFastAsItGoes }

/// How the running stands, for the date and the line under it.
#[derive(Clone, Debug)]
pub struct Standing {
    pub day: Day,
    pub looking_at: Option<Day>,
    /// Of which day the things on show are while an earlier one is looked at.
    pub earlier: Option<Earlier>,
    pub playing: Option<Speed>,
    /// Seconds a year really takes at the moment.
    pub seconds_a_year: f32,
    /// Something is being worked out, and how far.
    pub busy: Option<(Said, f32)>,
    /// The books did not balance. Where, and on which day.
    pub stopped: Option<world::Stopped>,
    /// What some part of it had noted wrongly, at the end of the last month in which that was found: the game went on ([`world::World::goes_on`]).
    pub let_pass: Option<(Day, Vec<String>)>,
    /// Each with the last day it has been lived to.
    pub histories: Vec<(HistoryId, HistoryWhat, Day)>,
    /// The history that orders are for, and the one on show. They differ while the player
    /// watches the region without the edits ([`Order::Follow`]).
    pub played: HistoryId,
    pub shown: HistoryId,
    /// The first day on which the compared histories may differ.
    pub compared_since: Option<Day>,
    /// Nothing can be kept on this disc at present, and why.
    pub trouble: Option<Said>,
}

/// What an earlier day is told from. All figures of a day are those of its month, as the record
/// has them, so that card, line and map say the same.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Earlier {
    /// The last day of the month looked at.
    pub month: Day,
    /// The day of the state that is on show, for everything that the record does not keep. It is
    /// `month` as soon as that month has been lived again; until then it is the end of the year.
    pub state: Day,
    /// Of that month only its year is written down. What comes from the record is of the whole year
    /// then, until the month has been lived again.
    pub by_year: bool,
    /// The month is on its way, and how far. None: it is there, or cannot be had.
    pub coming: Option<f32>,
}

/// A running game, as the rest of the program holds it.
pub struct Player {
    pub(crate) inside: Arc<shelf::Inside>,
}

impl Player {
    /// Begins a game on threads of its own and returns at once. It is kept on the usual
    /// shelf, in a folder of its own.
    pub fn begin(game: Game) -> Player {
        let folder = Shelf::usual().room_for(&game.name);
        player::begin(game, folder)
    }
    /// The same, kept in a folder of the caller's choice.
    pub fn begin_in(game: Game, folder: &Path) -> Player { player::begin(game, folder.to_path_buf()) }
    /// Goes on with a kept game in the month it was left. The path is [`KeptGame::path`].
    /// The planet is read before this returns, which takes a second or so: call it away from
    /// the thread that draws. Everything after that is told by [`Player::standing`].
    pub fn load(path: &Path) -> Result<Player, base::keep::Unreadable> { player::load(path) }
    pub fn order(&self, order: Order) { player::order(&self.inside, order) }
    pub fn standing(&self) -> Standing { player::standing(&self.inside) }
    /// The region on the day looked at. None until it is ready for the first time. While
    /// another year is being fetched it is still the one shown before; its `day` says which.
    pub fn sight(&self) -> Option<Arc<Sight>> { player::sight(&self.inside, None) }
    pub fn sight_of(&self, history: HistoryId) -> Option<Arc<Sight>> { player::sight(&self.inside, Some(history)) }
    /// The last finished month of the history on show, whichever day is looked at.
    pub fn present(&self) -> Option<Arc<Sight>> { player::present(&self.inside) }
    /// Of the history on show, as [`Player::sight`] is. While a month is looked at of which only the
    /// year is kept, it has that month as well as soon as it has been lived again.
    pub fn record(&self) -> Arc<Record> { player::record(&self.inside, None).unwrap_or_default() }
    pub fn record_of(&self, history: HistoryId) -> Option<Arc<Record>> { player::record(&self.inside, Some(history)) }
    /// The spread of the coin histories round the one compared with, month by month: the
    /// lowest and the highest, that one among them. Empty until it has been worked out.
    ///
    /// The figure is named as the compared history numbers it, whichever is on show
    /// ([`record::twins::figure`]). Also empty where one of the coin histories has no such
    /// town, works or field.
    pub fn shade(&self, figure: record::Figure) -> Vec<(Day, f32, f32)> { player::shade(&self.inside, figure) }
    /// What the part a thing belongs to says of it. Answered as soon as the world has a
    /// moment; None until then. Ask again for every picture: when a month has passed the
    /// old card stands until the new one is there.
    pub fn card(&self, of: board::Thing) -> Option<Arc<board::Card>> { player::card(&self.inside, of) }
    /// What a way through these spots would be, from the first to the last, by a region as it was
    /// shown, of the history that was on show: its line, its cost and what it would be good for. Takes from a tenth of a second to
    /// some seconds, so it is for a thread of the asker's own. None where no such way can go.
    pub fn sketch(game: &Game, shown: HistoryId, sight: &Sight, kind: WayKindId, points: &[Spot]) -> Option<Sketch> {
        let givens = game.givens_on(shown, sight.day);
        world::sketch(&world::Seen { day: sight.day, facts: &sight.facts, givens: &givens, board: &sight.board, land: &sight.land, ways: &sight.ways, seed: game.beginning.seed }, kind, points)
    }
    pub fn game(&self) -> Arc<Game> { inside::lock(&self.inside.game).clone() }
    /// Days that would have to be lived again if an edit of the played history were taken
    /// back or switched, by its place in the list; None asks for the last. For the question
    /// that comes before an undo. Nought where nothing is lived again because a whole history
    /// goes: ask [`Player::undo_drops`] as well.
    pub fn days_again(&self, edit: Option<usize>) -> i32 { player::days_again(&self.inside, edit) }
    /// The history that an undo would let go of, and how many days it has lived since it
    /// parted. Where the last edit is the one the history began with, nothing is left of it
    /// without that edit: the one it came from is taken up again as it was kept, and the
    /// player stands in it on the day on which they parted.
    pub fn undo_drops(&self) -> Option<(HistoryId, i32)> { player::undo_drops(&self.inside) }
    /// Keeps a copy in another folder, which is made if it is not there.
    pub fn save(&self, path: &Path) -> Result<(), base::keep::Unreadable> { player::save(&self.inside, path) }
    /// The folder in which the game keeps itself.
    pub fn folder(&self) -> PathBuf { self.inside.cellar.folder.clone() }
    /// Where the picture for the shelf belongs. Whoever draws puts it there.
    pub fn picture_path(&self) -> PathBuf { self.inside.cellar.folder.join(shelf::PICTURE) }
    /// Lets go of its threads. Saves first.
    pub fn end(self) { player::end(&self.inside) }
}

/// A player let go without [`Player::end`] is ended all the same.
impl Drop for Player {
    fn drop(&mut self) { player::end(&self.inside) }
}

impl Game {
    /// A game that has not begun, with nothing changed in it.
    pub fn new(name: String, planet: Arc<Planet>, region: Region, facts: Arc<Catalogue>, beginning: Beginning) -> Game {
        let first = History { id: HistoryId(0), from: None, edits: Vec::new(), what: HistoryWhat::Played };
        Game { name, planet, region, facts, beginning, givens: Givens::default(), notes: Vec::new(), histories: vec![first] }
    }
    pub fn history(&self, id: HistoryId) -> Option<&History> { self.histories.iter().find(|h| h.id == id) }
    /// The numbers of the rules as a history has them on a day: those the game began with, and what was changed in it until then. What was
    /// changed in another history, or in this one before it parted from there, has not happened in it.
    pub fn givens_on(&self, history: HistoryId, day: Day) -> Givens {
        let mut givens = self.givens.clone();
        for (_, what) in self.history(history).iter().flat_map(|h| h.done(day)) { if let EditWhat::Given { key, value } = what { givens.set(key, *value); } }
        givens
    }
}

impl History {
    /// Edits that are set for a day after this one, each with its place in the list: the
    /// stakes on the ground.
    pub fn to_come(&self, after: Day) -> impl Iterator<Item = (usize, &Edit)> + '_ {
        self.edits.iter().enumerate().filter(move |(_, e)| !e.off && e.day > after)
    }
}

impl Speed {
    pub const ALL: [Speed; 6] = [Speed::Days, Speed::Slow, Speed::Steady, Speed::Quick, Speed::Fast, Speed::AsFastAsItGoes];
    /// Seconds in which a year should pass. None: as fast as it goes. At the slowest one sees
    /// each day pass, in ten seconds. At the next a month takes a quarter of a minute, time enough to watch one works; at the last but one the
    /// three hundred years fill forty minutes.
    pub fn seconds_a_year(self) -> Option<f32> {
        match self {
            Speed::Days => Some(3650.0),
            Speed::Slow => Some(180.0),
            Speed::Steady => Some(60.0),
            Speed::Quick => Some(20.0),
            Speed::Fast => Some(8.0),
            Speed::AsFastAsItGoes => None,
        }
    }
    pub fn faster(self) -> Speed { Speed::ALL[(self as usize + 1).min(Speed::ALL.len() - 1)] }
    pub fn slower(self) -> Speed { Speed::ALL[(self as usize).saturating_sub(1)] }
}

/// Runs a game to a day on this thread, with nobody looking. For trials. Lives the history
/// that was played last, and nothing is written to disc.
pub fn run_alone(game: &Game, to: Day, each_month: &mut dyn FnMut(&Sight)) -> Result<Record, world::Stopped> { alone::run(game, to, each_month) }
