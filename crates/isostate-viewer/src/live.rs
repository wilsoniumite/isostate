//! A game in progress. The simulation runs in a thread of its own; every year
//! it finishes is written into the same arrays a recorded run fills, so the
//! map, the panels and the timeline cannot tell a live game from a replay.
//!
//! The thread does nothing on its own. The viewer asks for the next month as
//! the clock comes to its end, and gets back the little that a month changes
//! (the series, the towns' prices and wages, a railway opened); after
//! December comes the year's end, and with it the year as before: the map,
//! the works and the news. The player's edits by hand go in between: most are
//! carried out at once, and a works built or closed by hand given in the
//! middle of a year waits for the year's turn (`isostate_core::save`), and the
//! thread says so in its answer.
//!
//! The thread also keeps the game saved: the whole game as it stands, each
//! January, after every edit, when the clock stops in the middle of a year,
//! and when the game is left, packed and written on a thread of its own from a
//! copy (`Keeper`, `saves`). Going on with a saved game opens it in the month it was left:
//! nothing is played again.

use std::sync::{mpsc, Mutex};

use bevy::prelude::*;
use isostate_core::save::{Done, Game, Order, Outcome};
use isostate_core::{self as iso, LiveCursor, LiveMonth, LiveStatic, LiveYear, SiteOption};

use crate::replay::{self, Firm, Good, Header, Meta, Method, Replay, Town};
use crate::saves::{self, Saver};

pub enum Cmd {
    /// work out the next month, and after December the year's end with it
    Step,
    /// what could be built on this cell
    Site(usize),
    /// take back one of the edits that wait for the year's turn, by its place among them
    Cancel(usize),
    /// the clock has stopped: write the save now if months have gone by since the last
    Keep,
    /// an edit by hand (the sandbox, docs/designs/sandbox.md at v0.6.0): carried out at
    /// once in any month, and answered with the line it wrote in the news
    ByHand(isostate_core::edits::Edit),
    /// what the simulation knows of a thing (the sandbox's inspector,
    /// `inspect::tell`): a question, not an order, answered between months as
    /// a question about a square is
    Ask(iso::inspect::Thing),
    /// the rules as they stand, for the sandbox's Rules tab (`rulebook`): a
    /// question, not an order, answered between months
    Rules,
    /// put the island back as it stood just before the last edit by hand
    /// (docs/designs/sandbox.md at v0.6.0, 4.4 and 6.8): answered `Msg::TakenBack`, or
    /// refused with `NOTHING_TO_TAKE_BACK`. Send it with the clock stopped and
    /// nothing asked for (`Live::stepping` false): a month asked for after it
    /// would be played on the island taken back.
    TakeBack,
}

/// The answer to a take back when there is no copy to go back to.
pub const NOTHING_TO_TAKE_BACK: &str = "There is nothing to take back: no edit has been made since the window opened, or the last was taken back already.";

/// What the thread keeps to take the last edit back: the game, the cursor
/// (what the viewer had been sent), the watch of the towns' ideas and the
/// squares begun at the last turn, all as they stood just before the edit
/// was given. One copy only: the next edit's replaces it.
struct Back {
    game: Game,
    cursor: LiveCursor,
    learnt: iso::inspect::Learnt,
    begun: Vec<usize>,
    /// the edit given after the copy was taken, once it was carried out or set to wait
    last: Option<Last>,
}

/// The last edit by hand, the one a take back would take back: the edit, the
/// line its answer said ("By hand: Melbourne's people, 19,380 to 9,690"), and
/// what it did in words that follow "before" ("Melbourne's people were
/// halved"), for the tray's chip, the cards' and the toast (take_back.rs).
#[derive(Clone, Debug, PartialEq)]
pub struct Last {
    pub edit: isostate_core::edits::Edit,
    pub said: String,
    pub before: String,
}

impl Back {
    /// The game as it stands, copied (on the thread, before an edit is given).
    fn copy(game: &Game, cursor: &LiveCursor, learnt: &iso::inspect::Learnt, begun: &[usize]) -> Back {
        Back { game: game.clone(), cursor: cursor.clone(), learnt: learnt.clone(), begun: begun.to_vec(), last: None }
    }

    /// Where the copy stands: the last year played, and the months of the
    /// next that had been (`Standing::back`).
    fn at(&self) -> (i64, usize) {
        (self.game.last_year(), self.game.month)
    }
}

/// An edit taken back (`Cmd::TakeBack`): where the island now stands, what
/// the viewer had been sent then, and what the panels need to stand as they
/// stood. `back::forget` cuts the run to it, and `back::taken_back` the rest.
#[derive(Clone, Debug)]
pub struct TakenBack {
    /// the last year played, and the months of the next that had been
    pub year: i64,
    pub months: usize,
    /// the run's month: months played since the first January (`Sim::t`);
    /// every monthly figure from it on is forgotten
    pub t: usize,
    /// years the run had filled (`Replay::filled`)
    pub filled: usize,
    /// works, towns and items of news the viewer had been sent (`LiveCursor::sent`)
    pub firms: usize,
    pub towns: usize,
    pub news: usize,
    /// the mark the chronicle had set on each item of news sent (`Event::kept`),
    /// which a later year's ranking may have changed
    pub kept: Vec<Option<bool>>,
    /// every way over water as it stood, which each year sends whole
    pub crossings: Vec<replay::CrossLink>,
    /// every berth as it stood (the core's ports), which each year sends whole
    pub ports: Vec<iso::ports::PortOut>,
    /// every link of canal as it stood (the core's canals), which each year sends whole
    pub canals: Vec<replay::CanalLink>,
    /// the monthly series of the months played of the year in progress, as
    /// they were sent (each with its place in the run): the year's end, now
    /// forgotten, wrote the books' figure for the whole year over them
    pub series: Vec<(usize, Vec<f64>)>,
    pub standing: Standing,
    /// the universities as they stood (`universities`), stood again at the end of the works cut back
    pub unis: Vec<replay::UniRecord>,
    /// how long the thread took to put the copy back, in ms
    pub took: f32,
    /// the name of the save the game as it stood was kept under before it went back, when it was
    /// (past a year of play since the edit, in a game that is being saved: `keep_before`)
    pub kept_as: Option<String>,
}

impl TakenBack {
    fn of(back: &Back, took: f32) -> TakenBack {
        let s = &back.game.sim;
        let (firms, towns, news) = back.cursor.sent();
        let crossings = if iso::crossings::active(&s.st, &s.params) { iso::crossings::links_out(&s.st) } else { Vec::new() };
        TakenBack {
            year: back.game.last_year(),
            months: back.game.month,
            t: s.t,
            filled: (back.cursor.next_year - s.content.start_year).max(0) as usize,
            firms,
            towns,
            news,
            kept: s.events.iter().take(news).map(|e| e.kept).collect(),
            // (as the last year's end sent them: a bridge finished in the months of the year in progress
            // is told with that year's end)
            crossings: crossings.iter().map(|l| replay::CrossLink { a: l.a, b: l.b, bridged: l.bridged.filter(|&y| y <= back.game.last_year()), ferry: l.ferry }).collect(),
            // (a link of canal begun or opened in the months of the year in progress is told with
            // that year's end)
            canals: if s.params.canals.enabled { iso::canals::links_out(&s.st) } else { Vec::new() }
                .into_iter()
                .filter(|l| l.begun <= back.game.last_year())
                .map(|l| ((l.a, l.b), replay::CanalLink { a: l.a, b: l.b, begun: l.begun, opened: l.opened.filter(|&t| t < (back.game.last_year() + 1) as f64), pts: l.pts, levels: l.levels }))
                // (by their two cells, as the year's end lays them in the header)
                .collect::<std::collections::BTreeMap<(usize, usize), _>>()
                .into_values()
                .collect(),
            // (a berth finished in the months of the year in progress is told with that year's end)
            ports: iso::ports::ports_out(&s.st).into_iter().filter(|p| p.built.is_none_or(|y| y <= back.game.last_year())).collect(),
            series: (s.t.saturating_sub(back.game.month)..s.t).map(|t| (t, iso::live::month_series(&s.st, t))).collect(),
            // (nothing is left to take back once it has been)
            standing: standing(&back.game, &back.begun, None),
            unis: universities(s),
            took,
            kept_as: None,
        }
    }
}

/// The universities of the simulation (the core's docs/rules/state.md, "The
/// university"), as a recorded run's header gives them, for a live game to
/// stand them as works as a recorded run does (`replay::stand_universities`).
/// None while the university is off.
pub fn universities(s: &iso::Sim) -> Vec<replay::UniRecord> {
    if !iso::university::on(&s.params) {
        return Vec::new();
    }
    s.st.purse
        .uni
        .unis
        .iter()
        .map(|u| replay::UniRecord {
            town: u.town as i32,
            cell: u.cell,
            founded: u.founded as i32,
            closed: u.closed.map(|y| y as i32),
            name: format!("The University of {}", s.st.town_name.get(u.town).map_or("", |n| n.as_str())),
            students: u.history.iter().map(|&(y, n)| (y as i32, n as f32)).collect(),
        })
        .collect()
}

/// The squares of the universities founded by hand at the turn just made:
/// a university stands from the end of its first year, and until then a stake
/// marks its square, as one marks a works built by hand.
fn universities_begun(game: &Game) -> Vec<usize> {
    game.sim.st.purse.uni.unis.iter().filter(|u| u.by_hand && u.open() && u.founded == game.sim.year).map(|u| u.cell).collect()
}

/// The rules of the game on the thread as they stand, and the ideas not yet
/// found (`isostate_core::rulebook`).
#[derive(Clone, Debug, PartialEq)]
pub struct RulesNow {
    /// every name the sweep can set, in the order of the parameters, with its
    /// value in this game, its value under the game's rules and its offers
    pub entries: Vec<iso::rulebook::Entry>,
    /// the name and label of each method and technique not yet found
    pub unfound: Vec<(String, String)>,
    /// the laws: the answer in force, who put it there, and who would pay and
    /// get under each other answer (`isostate_core::laws`)
    pub laws: Vec<iso::laws::Law>,
}

/// What waits for the year's turn, as the interface shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Standing {
    /// the edits given since the year's turn, in the order they were given
    pub waiting: Vec<Order>,
    /// squares where a works is to stand and does not yet: ordered and
    /// waiting, or begun at the last turn
    pub pegs: Vec<usize>,
    /// where the island would stand if the last edit by hand were taken back
    /// (`Cmd::TakeBack`): the last year played then, and the months of the
    /// next that had been. None when there is nothing to take back
    pub back: Option<(i64, usize)>,
    /// the edit that would be taken back, while there is one
    pub last: Option<Last>,
    /// every town's name as the simulation has it now, which an edit by
    /// hand may have changed (naming.rs)
    pub town_names: Vec<String>,
}

/// A year's end as the thread sends it.
pub struct YearEnd {
    pub year: LiveYear,
    /// what became of each edit that waited for the year's turn: whether it
    /// was carried out, and a line to tell the player
    pub carried: Vec<(bool, String)>,
    pub standing: Standing,
    /// what the ground holds and what each town made in the year (`holds_year`)
    pub holds: replay::HoldsYear,
    /// the year's figures by good, goods group and section (`goods_year`)
    pub goods: Option<iso::goods_groups::Year>,
    /// the universities as they stand (`universities`)
    pub unis: Vec<replay::UniRecord>,
}

impl YearEnd {
    /// Write the year into the run: its arrays (`apply_year`), what the ground
    /// holds, and the universities, which stand after the simulation's works.
    pub fn apply(&self, r: &mut Replay) {
        replay::sit_universities(r);
        apply_year(r, &self.year);
        let (ny, n, ng) = (r.ny, r.n, r.header.goods.len());
        r.holds.take_year(self.year.index, ny, n, ng, &self.holds);
        r.goods.take_year(self.year.index, ny, self.goods.as_ref());
        let filled = r.filled;
        replay::stand_universities(r, &self.unis, filled);
    }
}

pub struct SiteInfo {
    pub cell: usize,
    /// the town whose reach the cell is in
    pub town: Option<usize>,
    /// what the hand could build on it (the sandbox's Works tool,
    /// `edits::works_offered`): every method at the size and cost a works by
    /// hand would have, each with the refusal a `BuildWorks` of it would meet
    pub hand: Result<Vec<SiteOption>, String>,
}

pub enum Msg {
    /// a month (December's comes just before its year)
    Month(Box<LiveMonth>),
    Year(Box<YearEnd>),
    Site(SiteInfo),
    /// an edit was carried out, or waits, or was refused; with what waits
    Done { ok: bool, text: String, standing: Standing },
    /// what the simulation knows of the thing asked about, as it stands
    /// before the month about to be played; or why it cannot say
    Told { thing: iso::inspect::Thing, told: Result<iso::inspect::Told, String> },
    /// the last edit by hand was taken back: the island stands where it stood
    /// just before it (`Cmd::TakeBack`; a refusal is a `Done`)
    TakenBack(Box<TakenBack>),
    /// the rules as they stand before the month about to be played
    Rules(Box<RulesNow>),
    Failed(String),
    /// the game could not be saved, and why; None once it can be again
    Unsaved(Option<String>),
}

#[derive(Resource)]
pub struct Live {
    /// None only while the game is being left
    tx: Option<mpsc::Sender<Cmd>>,
    rx: Mutex<mpsc::Receiver<Msg>>,
    thread: Option<std::thread::JoinHandle<()>>,
    /// raised as the game is left: the thread stops after the month in hand
    /// and saves, and plays none of the months still asked of it (`Drop`)
    leaving: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// months of the year in progress (the one after the newest year's end
    /// there is) that have been asked for, and that have come
    pub asked: usize,
    pub months: usize,
    /// the newest year (as an index) the clock has shown. The next is asked
    /// for a little before it is due, so for a moment there is a year worked
    /// out that the player has not seen; see `game::Now`.
    pub seen: usize,
    /// when each month still on its way was asked for
    sent: std::collections::VecDeque<std::time::Instant>,
    /// when the last month or year came, and when December's work began
    came: Option<std::time::Instant>,
    turn_began: Option<std::time::Instant>,
    /// how long the last month took to arrive, and the last year's end with
    /// its December, in seconds
    pub month_took: Option<f32>,
    pub turn_took: Option<f32>,
    /// how long each month of the last year took, by which the clock is paced (`YearWork::pace`)
    pub work: crate::clock::YearWork,
    /// what waits for the year's end
    pub standing: Standing,
    /// the thread has stopped and that has been reported
    gone: std::sync::atomic::AtomicBool,
    /// the game was gone on with from a save, and how that went
    pub resumed: Option<Resumed>,
    /// squares where works ordered since the last year will stand
    pub ordered: Vec<usize>,
    /// why the last save could not be written, if it could not
    pub unsaved: Option<String>,
    /// the game is being saved as it is played (a run that only takes pictures is not)
    pub kept: bool,
    /// a file was found in the place this new game is kept in that could not
    /// be read, so that nothing could be gone on with: the name it is set
    /// aside under when the game is first saved (`saves::unread`), for the
    /// opening card to say
    pub unread: Option<String>,
    /// the name the game was kept under before the last take back, when it was kept
    /// (`TakenBack::kept_as`), for the toast
    pub kept_as: Option<String>,
    /// What the towns paid and charged in the months played before the window
    /// opened that the books kept (the last year's and the year in progress so
    /// far), until `game::pump` puts them in `Months`, where the months that
    /// come are added after them
    pub months_kept: Option<Months>,
    /// when the game began (`Save::started`): the saved game's own mark, which a new game on the
    /// same island does not share, and by which the player's name for it is kept (`saves::names`)
    pub started: u64,
    /// the last picture taken of the window, for the saves (`Picture`)
    pub picture: Picture,
    /// the saves asked of the keeper and written (`Tally`), for the tests to wait on
    #[cfg(test)]
    tally: std::sync::Arc<Tally>,
}

/// How going on with a saved game went.
#[derive(Clone, Debug, PartialEq)]
pub struct Resumed {
    /// the year the game is gone on with from: the one the save had reached,
    /// or later if more were played before the window opened (`--advance`)
    pub year: i32,
    /// months of the year after it that had been played
    pub month: usize,
    /// edits made by hand in it
    pub orders: usize,
    /// newer saves that could not be read, so that this is an earlier one
    pub passed_over: usize,
    /// the edits made by hand: what the session's card counts
    pub by_hand: usize,
    /// the start it was begun from, by its word (`landfall::word`: "half", "settled" or
    /// "landfall"), and the start's two switches where they are otherwise than its start has
    /// them, as the save says: what the card says of the game, and what Begin again begins
    pub start: &'static str,
    pub switches: isostate_core::save::Switches,
    /// the island's settings the save says, where any is not the usual island's
    pub island: isostate_core::island::Island,
    /// the planet was made anew by this version (`Save::planet_anew`: a save of 0.4): the
    /// version that saved the game, for the card to say
    pub anew: Option<Anew>,
    /// a new game on the same planet number stands on this game's land (`Save::same_land_anew`):
    /// what the card says of a new game that takes this one's place rests on it
    pub same_land: bool,
}

/// What the card of a game whose planet this version made anew says of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Anew {
    /// the version that saved it ("0.4.2")
    pub version: String,
}

impl Resumed {
    /// Where the game is gone on with from, as the clock will show it:
    /// "January 1787" after 1786, "June 1787" for one left in the middle of
    /// that year. A game that is `over` has no January after its last year,
    /// and the clock shows that year alone.
    pub fn date(&self, over: bool) -> String {
        if over {
            return format!("{}", self.year);
        }
        crate::clock::month_year(crate::clock::Date { year: self.year + 1, month: self.month.min(11), part: 0.0 })
    }
}

impl Live {
    pub fn send(&self, c: Cmd) {
        // the thread only stops when the app does
        if let Some(tx) = &self.tx {
            let _ = tx.send(c);
        }
    }

    pub fn try_recv(&self) -> Option<Msg> {
        match self.rx.lock().ok()?.try_recv() {
            Ok(m) => Some(m),
            Err(mpsc::TryRecvError::Empty) => None,
            // the thread is gone (it panicked): say so once, as a failure
            Err(mpsc::TryRecvError::Disconnected) if !self.gone.swap(true, std::sync::atomic::Ordering::Relaxed) => {
                Some(Msg::Failed("The simulation stopped unexpectedly; the game cannot go on. The terminal may say why.".into()))
            }
            Err(_) => None,
        }
    }

    /// A month, or the year's end, is being worked out.
    pub fn stepping(&self) -> bool {
        self.asked > self.months || self.months >= 12
    }

    /// The simulation stands at a year's turn and nothing has been asked of
    /// it since: an order given now is carried out at once.
    pub fn at_turn(&self) -> bool {
        self.asked == 0
    }

    /// December has been asked for, and the year's end comes with it: until
    /// it has come, an order or an answer given now would arrive after it.
    pub fn turning(&self) -> bool {
        self.asked >= 12
    }

    /// Seconds gone on the month, or the year's end, being worked out.
    fn spent(&self) -> f32 {
        // the work in hand began when it was asked for, or when the month before it was done
        let began = self.turn_began.or_else(|| self.sent.front().map(|&t0| self.came.map_or(t0, |c| c.max(t0))));
        began.map_or(0.0, |b| b.elapsed().as_secs_f32())
    }

    /// How fast the clock goes at the speed `asked` where it stands at `t`, the newest year's end
    /// being `latest` (an index): `YearWork::pace`.
    pub fn pace(&self, asked: f32, t: f32, latest: usize) -> f32 {
        self.work.pace(asked, t - latest as f32, self.months, self.spent())
    }

    /// Where the clock stands `dt` seconds after it stood at `t`: `YearWork::roll`.
    pub fn roll(&self, asked: f32, t: f32, latest: usize, dt: f32) -> f32 {
        latest as f32 + self.work.roll(asked, t - latest as f32, dt, self.months, self.spent())
    }

    /// Ask for the next month, if the year has one left to ask for.
    pub fn step(&mut self) {
        if self.asked < 12 {
            self.asked += 1;
            self.sent.push_back(std::time::Instant::now());
            self.send(Cmd::Step);
        }
    }

    /// A month has come. December's is not the end of its work: the year follows.
    pub fn month_came(&mut self) {
        let now = std::time::Instant::now();
        // the work began when it was asked for, or when the month before it was done
        let began = self.sent.pop_front().map(|t0| self.came.map_or(t0, |c| c.max(t0)));
        self.months = (self.months + 1).min(12);
        if self.months < 12 {
            if let Some(b) = began {
                let took = (now - b).as_secs_f32();
                self.month_took = Some(took);
                self.work.timed(self.months - 1, took);
            }
        } else {
            self.turn_began = began;
        }
        self.came = Some(now);
    }

    /// The year's end has come: the next year's months are still to ask for.
    pub fn year_came(&mut self) {
        let now = std::time::Instant::now();
        if let Some(b) = self.turn_began.take() {
            let took = (now - b).as_secs_f32();
            self.turn_took = Some(took);
            self.work.timed(11, took);
        }
        self.came = Some(now);
        (self.asked, self.months) = (0, 0);
        self.sent.clear();
    }

    /// An edit was taken back: the island stands `months` into the year after
    /// the newest year there is (`latest`, an index), nothing is asked for,
    /// and what waits is as it was then.
    pub fn taken_back(&mut self, latest: usize, months: usize, standing: Standing) {
        (self.asked, self.months, self.seen) = (months, months, latest);
        self.sent.clear();
        (self.came, self.turn_began) = (None, None);
        self.ordered = standing.pegs.clone();
        self.standing = standing;
    }

    /// What was asked for failed to come.
    pub fn failed(&mut self) {
        self.asked = self.months;
        self.sent.clear();
        self.turn_began = None;
    }
}

impl Drop for Live {
    /// Leaving the game: the thread finishes the month in hand and saves the
    /// game as it then stands, before the program ends or the next game begins.
    /// (Until 19 December 2026 it played every month still asked of it first,
    /// up to a whole year and its turn, with the menu already up.)
    fn drop(&mut self) {
        self.leaving.store(true, std::sync::atomic::Ordering::SeqCst);
        self.tx = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// How a game opens.
#[derive(Clone, Debug, Default)]
pub struct Opening {
    pub seed: u64,
    /// the least time on the clock between two saves at a year's end
    /// (`AUTOSAVE_EVERY` where none is given; the tests' table gives none at all,
    /// to wait on each year's save)
    pub save_every: Option<std::time::Duration>,
    /// years to play before the window opens, after the first (or after the saved ones)
    pub advance: usize,
    /// a saved game to go on with (`--load`)
    pub load: Option<String>,
    /// where to save, instead of the planet's session (`--save`)
    pub save: Option<String>,
    /// a new game was asked for (`--new` or `--seed`), whatever is saved
    pub fresh: bool,
    /// only pictures are being taken: nothing is saved unless a place is named
    pub shots: bool,
    /// nobody is at the game (it takes pictures, or a script plays it): it is
    /// kept only where `save` says, whatever else was asked for
    pub unattended: bool,
    /// keep the game in its planet's session whatever the start (`--keep`):
    /// for checks of the saving itself, which name their own folder
    pub keep: bool,
    /// a new game begun at landfall, one town in a corner (`--landfall`,
    /// docs/rules/landfall.md). Kept where any new game would be: its save says
    /// its start, and is played from it again
    pub landfall: bool,
    /// a new game begun on the island settled whole (`--settled`,
    /// docs/rules/landfall.md); with neither this nor `landfall`, the game's
    /// own start, half settled. Its save says its start
    pub settled: bool,
    /// the new game's settlers by ship and ideas by sea, where asked for
    /// otherwise than its start has them (`--settlers`, `--ideas-by-sea`;
    /// docs/rules/landfall.md, "The start's switches"). Its save says them
    pub switches: isostate_core::save::Switches,
    /// the island's settings for a new game (`--island`; isostate_core::island,
    /// docs/rules/land.md, "The island's settings"). Its save says them
    pub island: isostate_core::island::Island,
    /// the last year a new game is played to (`--to`; docs/rules/longrun.md,
    /// "A game past 1900"); None: the content's, 1900. The command line asks
    /// for 2050 unless it says otherwise, and the standard pictures for 1900.
    /// A game gone on with from a save is played to the save's own last year.
    pub to: Option<i64>,
}

/// Where a game is kept as it is played.
#[derive(Clone, Debug, PartialEq)]
pub enum Keeping {
    /// in a file that was named (`--save`)
    Named(std::path::PathBuf),
    /// in its planet's session (`saves::session`): a game somebody is at,
    /// whatever its start, or one nobody is at that `--keep` asked for
    Session,
    /// nowhere: nobody is at it
    Nowhere,
}

impl Opening {
    /// Nothing was asked for but the game: the planet's session is gone on
    /// with if there is one. Screenshots, and the switches that ask for a
    /// game of a certain shape or kept in a certain place, get a new one.
    pub fn plain(&self) -> bool {
        !self.fresh && !self.landfall && !self.settled && self.switches.plain() && self.island.plain() && !self.shots && self.advance == 0 && self.load.is_none() && self.save.is_none()
    }

    /// Where the game is kept. Only play writes where a played game is kept:
    /// a start that nobody is at (pictures, a script) keeps nothing. A game
    /// somebody is at is kept in its session whatever its start: any start
    /// but a plain one makes the region anew, and the session there is set
    /// aside by the new one's first save. A place that was named is the
    /// place, whatever the start, and so is the session when it was asked
    /// for by name (`keep`).
    pub fn keeping(&self) -> Keeping {
        match &self.save {
            Some(file) => Keeping::Named(file.into()),
            None if (self.shots || self.unattended) && !self.keep => Keeping::Nowhere,
            None => Keeping::Session,
        }
    }
}

impl Opening {
    /// Why `--keep` is refused, if it is: with nobody at the game it writes
    /// a session only in a folder that was named for it (`ISOSTATE_SAVES`), never in the player's own, where the games
    /// somebody played are kept.
    pub fn keep_refused(&self, folder_named: bool) -> Option<String> {
        (self.keep && self.save.is_none() && (self.shots || self.unattended) && !folder_named).then(|| {
            "--keep with nobody at the game (a script, pictures) writes a session only in a folder named for it, so set ISOSTATE_SAVES to that folder or name a file with --save".to_string()
        })
    }
}

/// Take the place the game is to be kept in, before a year of it is played.
/// With the saver comes why the game cannot be saved, if its place could not
/// be written to at all. A second copy of a game somebody is playing is
/// refused: the first copy's game is the one in the file, and a second
/// writing there would put its own in that game's place. A trial that finds
/// another copy keeping one is played without being kept, and says so.
/// (Which land the game is on does not matter here: a save says its land.)
fn take_place(o: &Opening, seed: u64) -> Result<(Option<Saver>, Option<String>), String> {
    let claim = Saver::claim;
    let second = |path: &std::path::Path| {
        format!(
            "another copy of the game is open and is keeping its game in {}: play on in that window, or close it and start this one again (--save FILE keeps a second game in a file of its own)",
            path.display()
        )
    };
    match o.keeping() {
        Keeping::Named(path) => match claim(path.clone()) {
            Ok(saver) => Ok((Some(saver), None)),
            Err(saves::Held::ByAnother) => Err(second(&path)),
            Err(saves::Held::Unwritable(why)) => Err(format!("a game cannot be kept in {} ({why}): name a file in a folder that can be written", path.display())),
        },
        Keeping::Session => {
            let path = saves::session(seed);
            match claim(path.clone()) {
                Ok(saver) => Ok((Some(saver), None)),
                Err(saves::Held::ByAnother) => Err(second(&path)),
                // the player's own folder cannot be written in: the game is played, and the note under the date says it is not saved
                Err(saves::Held::Unwritable(why)) => {
                    eprintln!("the game cannot be saved: {why}");
                    Ok((Some(Saver::new(path)), Some(why)))
                }
            }
        }
        Keeping::Nowhere => {
            eprintln!("nobody is at this game (it takes pictures or is played by a script), so it is not kept and no saved game is written over (--save FILE keeps it)");
            Ok((None, None))
        }
    }
}

/// Island `seed` under the game's rules, played from its first year to 2050 (`LATEST_YEAR`, where
/// a new game ends) as a game nobody is at plays: the viewer's record of it, as a new game fills
/// it, handed to `each` after every year (the census, census.rs).
pub fn play_through(seed: u64, mut each: impl FnMut(&Replay)) -> Result<(), String> {
    let rules = iso::params::Rules::Game;
    let mut game = Game::under_to(rules, seed, 0, iso::save::LATEST_YEAR)?;
    let mut board = Board::new(&game.sim);
    while !game.over() {
        game.year()?;
        board.year(&game.sim);
        game.turn();
        each(&board.r);
    }
    Ok(())
}

/// For a test that holds one island's history: a new game of island `seed`
/// on the tests' land and the small content (`Game::small`),
/// with `tree.stage` set as given, its first year and `advance` more, as
/// `start` fills the board of a new game (as `ISOSTATE_NO_BOOKS` does, the
/// game's own simulation is started again on the changed rules).
/// Docs/rules/tree.md. (Until 17 December 2026 it could be played on the old
/// island, which went with the island maker.)
#[cfg(test)]
pub(crate) fn played_at_stage(seed: u64, advance: usize, stage: u32) -> Result<Replay, String> {
    let mut game = Game::small(seed, 0);
    let mut params = game.sim.params.clone();
    params.tree.stage = stage;
    game.sim = iso::sim::start(&params, iso::tree::test_content());
    let mut board = Board::new(&game.sim);
    for _ in 0..advance + 1 {
        if game.over() {
            break;
        }
        game.year()?;
        board.year(&game.sim);
        game.turn();
    }
    Ok(board.r)
}

/// For the tests of taking back (back.rs): a game and the run the viewer
/// holds of it, filled in as a game gone on with fills it (`Board`).
#[cfg(test)]
pub(crate) struct Played {
    pub game: Game,
    board: Board,
}

#[cfg(test)]
impl Played {
    /// Island `seed` under the game's rules,
    /// played to the turn into `year` and `months` months of it.
    pub fn to(seed: u64, year: i64, months: usize) -> Played {
        Played::to_within(seed, year, months, iso::save::content_last_year(iso::params::Rules::Game))
    }

    /// The same, in a game whose last year is `last` (`content_last_year`
    /// says 1900 for the game's rules, a game begun with nothing asked).
    pub fn to_within(seed: u64, year: i64, months: usize, last: i64) -> Played {
        let rules = iso::params::Rules::Game;
        let mut game = Game::under_to(rules, seed, 0, last).expect("a game to its last year");
        let mut board = Board::new(&game.sim);
        while game.last_year() + 1 < year {
            game.year().expect("a year");
            board.year(&game.sim);
            game.turn();
        }
        for _ in 0..months {
            game.month().expect("a month");
        }
        board.months(&game.sim, months);
        Played { game, board }
    }

    pub fn r(&self) -> &Replay {
        &self.board.r
    }

    pub fn r_mut(&mut self) -> &mut Replay {
        &mut self.board.r
    }

    /// What the thread would answer a take back to the game as it stands now.
    pub fn taken_back(&self) -> TakenBack {
        TakenBack::of(&Back::copy(&self.game, &self.board.cursor, &self.board.learnt, &[]), 0.0)
    }

    /// Play on to the turn `n` times.
    pub fn play_years(&mut self, n: usize) {
        for _ in 0..n {
            self.game.year().expect("a year");
            self.board.year(&self.game.sim);
            self.game.turn();
        }
    }
}

/// The island as the viewer holds it, filled in year by year.
struct Board {
    cursor: LiveCursor,
    r: Replay,
    /// the year each town came to know each idea, for a town's card (`inspect::Learnt`)
    learnt: iso::inspect::Learnt,
}

impl Board {
    fn new(sim: &iso::Sim) -> Board {
        let stat = iso::live_static(&sim.st, &sim.content);
        // what the content says of its goods, for the Markets panel
        let mut r = shell(&stat, &sim.content, sim.params.seed);
        lay_year(&mut r, sim);
        Board { cursor: LiveCursor::new(&sim.content), r, learnt: Default::default() }
    }

    /// The board of a game opened from a save, which plays no years: its past
    /// as the run's record keeps it, read as a recorded run is read
    /// (`record::pack`, `replay::parse`, from the bytes in memory: nothing is
    /// written to the disk), and a cursor that has sent everything so far.
    fn opened(sim: &iso::Sim) -> Result<Board, String> {
        let bytes = iso::record::pack(&sim.st, &sim.content, &sim.params, &sim.events, &sim.rec, "a saved game", false);
        let mut r = replay::parse("the saved game's record", &bytes)?;
        drop(bytes);
        // what the ground holds node by node, which a record does not keep, from the game's own
        // land, for the cut (cut.rs); and what each cell's living things grow from, which paints
        // its crops, its grass and its woods as their months have them (conditions.rs `of_land`).
        // Until 21 December 2026 a game opened from a save had none of the second, and its ground
        // was painted by its classes alone, as a recorded run's is: the same July as played had
        // yellow fields and thin woods, and green fields and thick dark woods once it was loaded
        if let (Some(land), Some(lf)) = (r.land.as_mut().and_then(std::sync::Arc::get_mut), sim.st.world.landform.as_deref()) {
            land.deposits = std::sync::Arc::new(lf.deposits.clone());
            land.living = crate::newland::Living::of(lf, land.w, land.h);
        }
        // and the region's own year, which a record keeps no months for
        lay_year(&mut r, sim);
        // the books' years are the game's own, which the Markets panel asks the game's thread for
        // as it asks in any game played (`goods_card`): the record's index of them, which reads a
        // recorded run's file, is not wanted
        r.goods.record = None;
        // the years played so far, and not the years the record is made ready for
        r.filled = ((sim.year - sim.content.start_year).max(0) as usize).min(r.ny);
        // the series as a game watched has them, month by month from the run's own (a recorded run
        // names and orders them otherwise)
        let fresh = shell(&iso::live_static(&sim.st, &sim.content), &sim.content, sim.params.seed);
        (r.series_names, r.series, r.series_len) = (fresh.series_names, fresh.series, fresh.series_len);
        r.header.series = fresh.header.series;
        // what the region's ground lacks, which a record does not say (until 22 December 2026 a game
        // opened from a save called no good never made, and its Deposits view had no Missing)
        (r.holds.missing, r.holds.wanting) = (fresh.holds.missing, fresh.holds.wanting);
        for t in 0..sim.t {
            apply_series(&mut r, t, &iso::live::month_series(&sim.st, t));
        }
        let start = sim.content.start_year;
        for k in 0..r.filled {
            let year = start + k as i64;
            // the viewer's own rows of the years played (`work_charts`), as a game watched takes
            // them in a year at a time
            let tasks = sim.st.tasks.years.iter().find(|y| y.year == year);
            let owners = sim.st.owners.years.iter().find(|y| y.year == year);
            crate::work_charts::take(&mut r, k, tasks, owners);
            // and what the wage card reads (wage_card.rs). A save keeps no marks above the wage: the
            // last year's are worked out again from the game as it stood at that year's end, which
            // is how the save holds it (the years before keep none, and the card says so)
            let gauges = sim.st.gauges.years.iter().find(|y| y.year == year);
            let again = tasks.filter(|ty| ty.town_next.is_empty() && year + 1 == sim.year).map(|ty| {
                let mut ty = ty.clone();
                (ty.town_next, ty.next_over) = iso::tasks::marks(&sim.st, &sim.content, &sim.params, &ty.town_work);
                ty
            });
            crate::wage_card::take(&mut r, k, again.as_ref().or(tasks), gauges);
        }
        // the trade between towns year by year, from the books, as a game watched has it
        // (`traffic::year_pairs`; a recorded run sums the record's tables otherwise)
        r.traffic.pairs = Vec::new();
        for k in 0..r.filled {
            let pairs = iso::traffic::year_pairs(&sim.st, &sim.content, start + k as i64);
            if !pairs.is_empty() {
                r.traffic.take_pairs(r.ny, k, pairs);
            }
            // (and the flows the Trade measure draws, from the same books' year: `arcs`)
            let b = &sim.st.acct;
            if b.on && start + k as i64 >= b.start_year {
                if let Some(y) = b.year((start + k as i64 - b.start_year) as usize) {
                    if r.holds.flows.len() < r.ny {
                        r.holds.flows.resize(r.ny, Vec::new());
                    }
                    r.holds.flows[k] = crate::arcs::flows_of(y.trade);
                }
            }
        }
        // each works standing has its capacities up to the years played, so that the next year's
        // are put after them (`replay::add_capacities`): one founded in the months of the year in
        // progress has none yet, and begins with the next year
        let mut firm_k = Vec::with_capacity(r.firm_k.len());
        for f in 0..r.firm_first.len() {
            let (first, len, off) = (r.firm_first[f], r.firm_len[f] as usize, r.firm_off[f] as usize);
            r.firm_off[f] = firm_k.len() as i32;
            firm_k.extend_from_slice(&r.firm_k[off..off + len]);
            if sim.st.f_alive.get(f).copied().unwrap_or(false) {
                if len == 0 {
                    r.firm_first[f] = r.filled as i32;
                } else {
                    let to = (r.filled as i32 - first).max(len as i32) as usize;
                    firm_k.resize(firm_k.len() + (to - len), 0.0);
                    r.firm_len[f] = to as i32;
                }
            }
        }
        r.firm_k = firm_k;
        // the news as a game watched is sent it, each item with its place in the simulation's list
        // and its weight as the simulation has it (a record rounds the numbers it writes)
        r.header.events.clear();
        add_news(&mut r, &sim.events);
        r.header.events.sort_by(|a, b| a.year.total_cmp(&b.year));
        // the years still to be played stand as they stand in a game watched before they come
        let (from, to) = (r.filled * r.n, r.mix_s.len().min(fresh.mix_s.len()));
        if from < to {
            r.mix_s[from..to].copy_from_slice(&fresh.mix_s[from..to]);
        }
        let mut learnt = iso::inspect::Learnt::default();
        learnt.year_end(sim);
        Ok(Board { cursor: iso::live::LiveCursor::caught_up(&sim.st, &sim.events, sim.year), r, learnt })
    }

    /// Take in the year the simulation has just played, with its twelve months.
    fn year(&mut self, sim: &iso::Sim) {
        self.learnt.year_end(sim);
        self.months(sim, 12);
        let y = iso::live_year(&mut self.cursor, &sim.st, &sim.content, &sim.params, &sim.events);
        // (as the thread's year does: `YearEnd::apply`)
        replay::sit_universities(&mut self.r);
        apply_year(&mut self.r, &y);
        let (ny, n, ng) = (self.r.ny, self.r.n, self.r.header.goods.len());
        self.r.holds.take_year(y.index, ny, n, ng, &holds_year(sim));
        self.r.goods.take_year(y.index, ny, goods_year(sim).as_ref());
        let filled = self.r.filled;
        replay::stand_universities(&mut self.r, &universities(sim), filled);
    }

    /// Take in the last `n` months the simulation has played: their series.
    /// (What the towns paid and charged month by month is the books', and goes
    /// to `Months`: `iso::live::months_kept`.)
    fn months(&mut self, sim: &iso::Sim, n: usize) {
        for t in sim.t.saturating_sub(n)..sim.t {
            apply_series(&mut self.r, t, &iso::live::month_series(&sim.st, t));
        }
    }
}

/// What waits for the year's turn in a game, for the interface.
fn standing(game: &Game, begun: &[usize], back: Option<&Back>) -> Standing {
    let s = &game.sim;
    let waiting_works = game.waiting.iter().filter_map(works_square);
    // and the square of a town ordered by hand, founded at the year's end: its stake says a town will
    // be settled there (Lexi 25)
    let town_ordered = s.st.pp_found_next;
    let town_names = s.st.town_name.clone();
    Standing { waiting: game.waiting.clone(), pegs: begun.iter().copied().chain(waiting_works).chain(town_ordered).collect(), back: back.map(Back::at), last: back.and_then(|b| b.last.clone()), town_names }
}

/// The square a works built by hand (the sandbox's Works tool) is to stand on.
fn works_square(order: &Order) -> Option<usize> {
    match order.edit() {
        isostate_core::edits::Edit::BuildWorks { cell, .. } => Some(*cell),
        _ => None,
    }
}

/// The squares where works built by hand were begun at the last year's turn,
/// which the year's own picture does not show yet.
fn begun_at_turn(game: &Game) -> Vec<usize> {
    let mut begun: Vec<usize> = game.orders.iter().filter(|g| g.year == game.last_year() && g.month == 0).filter_map(|g| works_square(&g.order)).collect();
    // (and a university founded by hand there, whose stake stands until it does)
    begun.extend(universities_begun(game));
    begun
}

/// What an edit is, in a few words, for the list of those that wait.
pub fn order_words(order: &Order, r: &Replay) -> String {
    let town = |t: usize| r.header.towns.get(t).map_or_else(|| format!("town {t}"), |x| x.name.clone());
    let method = |m: &str| r.header.methods.iter().find(|x| x.name == m).map_or(m.to_string(), |x| x.label.to_lowercase());
    let works = |f: usize| r.header.firms.get(f).map_or_else(|| format!("works {f}"), |x| x.name.clone());
    let near = |c: usize| r.filled.checked_sub(1).and_then(|k| r.catch.get(k * r.n + c)).and_then(|&t| (t as usize).checked_sub(1)).map(town);
    edit_words(order.edit(), &Names { town: &town, method: &method, works: &works, near: &near, width: r.w })
}

/// The names an edit's words need, as the thread's simulation or the
/// viewer's record has them.
struct Names<'a> {
    town: &'a dyn Fn(usize) -> String,
    /// a method's label by its name, in small letters
    method: &'a dyn Fn(&str) -> String,
    /// a works' name by its slot
    works: &'a dyn Fn(usize) -> String,
    /// the town whose district a square is in, if any
    near: &'a dyn Fn(usize) -> Option<String>,
    /// the island's width in squares, to give a square as "31, 40"
    width: usize,
}

/// The names of the simulation on the thread.
fn sim_words(s: &iso::Sim, edit: &isostate_core::edits::Edit) -> String {
    let town = |t: usize| s.st.town_name.get(t).cloned().unwrap_or_else(|| format!("town {t}"));
    let method = |m: &str| s.content.method_name.iter().position(|n| n == m).map_or(m.to_string(), |i| s.content.method_label[i].to_lowercase());
    let works = |f: usize| s.st.f_name.get(f).cloned().unwrap_or_else(|| format!("works {f}"));
    let near = |c: usize| s.st.catch.get(c).and_then(|&t| (t >= 0).then(|| town(t as usize)));
    edit_words(edit, &Names { town: &town, method: &method, works: &works, near: &near, width: s.st.world.W })
}

/// A works built or closed by hand, in a few words with no "By hand" before
/// them: "a works (brickworks) at 31, 40, in Melbourne's district", "Fairfax
/// Mill closed". Other edits are not of the kind that waits, and have none.
fn waiting_what(edit: &isostate_core::edits::Edit, n: &Names) -> Option<String> {
    use isostate_core::edits::Edit;
    match edit {
        Edit::BuildWorks { method, cell } => {
            let at = format!("{}, {}", cell % n.width.max(1), cell / n.width.max(1));
            Some(match (n.near)(*cell) {
                Some(town) => format!("a works ({}) at {at}, in {town}'s district", (n.method)(method)),
                None => format!("a works ({}) at {at}", (n.method)(method)),
            })
        }
        Edit::CloseWorks { works } => Some(format!("{} closed", (n.works)(*works))),
        Edit::FoundUniversity { cell } => Some(match (n.near)(*cell) {
            Some(town) => format!("a university founded in {town}"),
            None => format!("a university founded at square {cell}"),
        }),
        Edit::CloseUniversity { town } => Some(format!("the university of {} closed", (n.town)(*town))),
        // TOWN-FLOW-HAND (town_flow.rs)
        Edit::CloseKind { town, good } => Some(format!("the works making {} in {} closed, and the kind forbidden there", good.replace('_', " "), (n.town)(*town))),
        _ => None,
    }
}

/// An edit by hand in a few words, for a list.
fn edit_words(edit: &isostate_core::edits::Edit, n: &Names) -> String {
    use isostate_core::edits::{Edit, Purse};
    let town = n.town;
    let place = |t: Option<usize>, all: &str| t.map_or_else(|| all.to_string(), |t| town(t));
    if let Some(what) = waiting_what(edit, n) {
        return format!("By hand: {what}");
    }
    match edit {
        Edit::Money { purse, town: t, factor } => {
            let whose = match purse {
                Purse::Households => "households'",
                Purse::Landlords => "landlords'",
                Purse::Merchants => "merchants'",
            };
            format!("By hand: the {whose} money in {}, times {factor}", place(*t, "every town"))
        }
        Edit::People { town: t, factor } => format!("By hand: {}'s people, times {factor}", town(*t)),
        Edit::Harvest { town: t, factor } => format!("By hand: the harvest round {}, times {factor}", place(*t, "the whole region")),
        Edit::Discover { tech, town: t } => format!("By hand: {tech} found in {}", town(*t)),
        Edit::Rule { name, value } => format!("By hand: {} set to {}", iso::rulebook::label(name), iso::rulebook::display_value(name, value)),
        Edit::FoundTown { cell } => format!("By hand: a town ordered on square {cell}"),
        // NAMES (Lexi 22 and 25)
        Edit::RenameTown { town: t, name } => format!("By hand: {} renamed {name}", town(*t)),
        Edit::NameOrderedTown { name } => format!("By hand: the town ordered to be called {name}"),
        Edit::Pin { idea, year, when } => format!("By hand: {idea} {} {year}", if *when == isostate_core::edits::PinWhen::In { "pinned to" } else { "held back until" }),
        // TOWN-FLOW-HAND (town_flow.rs)
        Edit::Forbid { town: t, method } => format!("By hand: {} turned off in {}", (n.method)(method), town(*t)),
        Edit::Allow { town: t, method } => format!("By hand: {} turned on again in {}", (n.method)(method), town(*t)),
        // GROUND-BRUSH (ground.rs)
        Edit::Ground { kind, lay, squares, .. } => {
            let at = squares.get(squares.len() / 2).map_or(String::new(), |c| format!(" round {}, {}", c % n.width.max(1), c / n.width.max(1)));
            format!("By hand: {} {}{at}", kind.label(), if *lay { "laid down" } else { "taken away" })
        }
        // (said by `waiting_what`)
        Edit::BuildWorks { .. } | Edit::CloseWorks { .. } | Edit::FoundUniversity { .. } | Edit::CloseUniversity { .. } | Edit::CloseKind { .. } => String::new(),
    }
}

/// When an edit given now, in the middle of a year, will happen: said to
/// the player in the thread's answer.
fn waits_words(game: &Game, order: &Order) -> String {
    // the year in progress, whose turn the edit waits for
    let year = game.sim.year;
    let edit = order.edit();
    if edit.at_turn() {
        // "Ordered by hand: a works (brickworks) at 31, 40, in Melbourne's district, ..."
        // (not "By hand", which the Hand tab takes for an edit carried out)
        let what = sim_words(&game.sim, edit);
        format!("Ordered by hand: {}, at the year's turn, in January {}.", what.trim_start_matches("By hand: "), year + 1)
    } else {
        "Done by hand.".to_string()
    }
}

/// What became of an edit that waited, in a line for the player.
fn carried_words(o: &Outcome, what: &str) -> (bool, String) {
    match &o.result {
        Ok(_) => (true, format!("{what}: done")),
        Err(why) => (false, format!("{what}: not done, because {why}")),
    }
}

/// Start a game: the island is made and its first year simulated here (and
/// `advance` more, to start later), then the simulation moves to its own
/// thread. With a save to go on from (one named, or the planet's session when
/// nothing else was asked for) its years are played again first, with the
/// edits in it. A new game is played under the game's rules (`default_params`,
/// `default_content`), not the port's; a saved one under the rules it names.
/// What the terminal says when a new game's planet has still to be made
/// (`globeland::wait_line`): nothing when the planet is kept.
/// The land a game opens on, as its rules lay it: the island the save it
/// goes on with names (a save named, or the planet's session for a plain
/// start), or the new game's. None where a save cannot be read (the game
/// itself then says why).
pub fn land_of(o: &Opening) -> Option<(u64, iso::params::Params)> {
    let head = match &o.load {
        Some(file) => Some(saves::read(std::path::Path::new(file)).ok()?),
        None if o.plain() => saves::read_latest(&saves::session(o.seed)).map(|(h, _, _)| h),
        None => None,
    };
    if let Some(h) = head {
        return iso::save::head_params(&h).ok().map(|p| (h.planet, p));
    }
    let mut p = iso::params::default_params();
    p.seed = o.seed;
    o.island.set(&mut p).ok()?;
    Some((o.seed, p))
}

fn planet_wait(o: &Opening) -> Option<String> {
    let mut p = iso::params::default_params();
    p.seed = o.seed;
    o.island.set(&mut p).ok()?;
    iso::globeland::wait_line(&[(o.seed, &p)])
}

pub fn start(o: &Opening) -> Result<(Replay, Live), String> {
    let t0 = std::time::Instant::now();
    // said before any year is played, not after
    if o.load.as_ref().is_some_and(|file| file.is_empty()) {
        return Err("--load needs the name of a saved game".to_string());
    }
    if let Some(file) = &o.save {
        saves::may_keep(std::path::Path::new(file))?;
    }
    // a save that was named is read first: it says which island's game this is
    let named = match &o.load {
        Some(file) => {
            let path = std::path::PathBuf::from(file);
            let save = saves::read(&path).map_err(|e| format!("{e}; name another saved game after --load, or leave --load out to play the planet's own"))?;
            Some((save, path))
        }
        None => None,
    };
    // the place the game is kept in is taken before a year is played, and before
    // the island's own save is read: a second copy does not get as far as either
    let seed = named.as_ref().map_or(o.seed, |(save, _)| save.planet);
    let (mut saver, cannot_save) = take_place(o, seed)?;
    let mut passed_over = 0;
    let from = match named {
        Some(found) => Some(found),
        None if o.plain() => {
            let place = saves::session(o.seed);
            saves::read_latest(&place).map(|(save, file, passed)| {
                for e in &passed {
                    eprintln!("the latest save could not be read ({e}); going back to the one before it");
                }
                passed_over = passed.len();
                (save, file)
            })
        }
        None => None,
    };

    let mut board: Option<Board> = None;
    let mut resumed = None;
    // the blocks of the file opened, which the game's next save copies where they are the same
    let mut packed = iso::state_file::Packed::default();
    let mut game = match &from {
        Some((head, file)) => {
            eprintln!("going on with the session on planet {}, saved {} in {}: {}", head.planet, head.saved, head.date(), file.display());
            // (its last year is its own, whatever --to says: it was chosen when the game was begun)
            eprintln!("  it is played to {}", head.to);
            // (a planet that is not kept yet is made before the window opens: a minute or more, said
            // before it is begun, so that nobody waits at a silent prompt; the game itself needs none of
            // it, but the window draws its land)
            if let Some(line) = iso::save::head_params(head).ok().and_then(|p| iso::globeland::wait_line(&[(head.planet, &p)])) {
                eprintln!("  {line}");
            }
            // (a game saved by another version opens where every part of it reads; where one does not,
            // the game says so in one sentence)
            crate::loading::say("Opening the saved game", 0.1);
            let (_, game, kept) = iso::save::open_file(file).map_err(|e| format!("{} cannot be opened ({e}); --new starts a new game and sets it aside", file.display()))?;
            packed = kept;
            // the years before: the viewer takes them from the run's own record, as it reads a recorded run
            board = Some(Board::opened(&game.sim)?);
            let reached = match game.month { 0 => format!("at the end of {}", game.last_year()), m => format!("{m} months into {}", game.last_year() + 1) };
            eprintln!("  back {reached} after {:.1}s", t0.elapsed().as_secs_f32());
            resumed = Some(Resumed {
                year: game.last_year() as i32,
                month: game.month,
                orders: game.orders.len(),
                passed_over,
                by_hand: game.orders.len(),
                start: iso::landfall::word(&game.sim.params),
                switches: game.begun,
                island: game.island(),
                anew: None,
                same_land: iso::save::params(game.rules, head.planet).land.globe.model() == head.land_model,
            });
            game
        }
        None => {
            let rules = iso::params::Rules::Game;
            let to = o.to.unwrap_or_else(|| iso::save::content_last_year(rules));
            let switches: String = saves::switch_words(o.switches).iter().map(|w| format!(", {w}")).collect();
            let island = if o.island.plain() { String::new() } else { format!(", {}", o.island.words()) };
            eprintln!("a new game on planet {}{}{switches}{island}, to be played to {to}\u{2026}", o.seed, if o.landfall { ", from landfall" } else if o.settled { ", settled whole" } else { "" });
            // (a piece of a globe whose planet is not kept yet: about a minute before the window opens)
            if let Some(line) = planet_wait(o) {
                eprintln!("  {line}");
            }
            // the land is a piece of a globe (docs/rules/land.md); landfall (docs/rules/landfall.md)
            // is one town in a corner of it; the start's two switches are as asked (`Game::begin`);
            // and the island's settings are as asked (`--island`)
            crate::loading::say("Beginning the game: the land and its first families", 0.08);
            let mut game = Game::begin_with(rules, o.seed, saves::now(), to, crate::start_word(o.landfall, o.settled), o.switches, &o.island)?;
            // For measuring what the books of account cost a game (docs/rules/accounts.md):
            // the same game without them. They only watch, so it is the same island
            // month for month, and a save of it is one the game with books goes on with.
            if std::env::var_os("ISOSTATE_NO_BOOKS").is_some() {
                let mut without = game.sim.params.clone();
                without.accounts.enabled = false;
                game.sim = iso::sim::start(&without, game.rules.content());
                eprintln!("  (ISOSTATE_NO_BOOKS: no books of account are kept in this game)");
            }
            game
        }
    };
    let mut board = board.unwrap_or_else(|| Board::new(&game.sim));
    // a new game opens with its first year played
    let new = game.sim.year == game.sim.content.start_year;
    // (as many years as can be counted is the whole game, not one more than can be: `--advance 18446744073709551615`)
    let years = o.advance.saturating_add(new as usize);
    for k in 0..years {
        if game.over() {
            break;
        }
        // (the Loading's bar: the years played before the game opens, loading.rs)
        crate::loading::say(format!("Playing year {} of {years} before the game opens", k + 1), 0.1 + 0.6 * k as f32 / years.max(1) as f32);
        // (from a save made in the middle of a year, the first of these is the rest of that year)
        game.year()?;
        board.year(&game.sim);
        // what waited for the year's turn, in a save made in the middle of a year
        for done in game.turn() {
            if let Err(why) = &done.result {
                eprintln!("  an edit that waited for the turn after {} could not be carried out ({why}): {}", game.last_year(), serde_json::to_string(&done.order).unwrap_or_default());
            }
        }
    }
    // a game saved in the middle of a year is gone on with there: the months played of it
    board.months(&game.sim, game.month);
    // and the news since the last year's end (an edit by hand given again in those months, or at the
    // turn), which a game played through the window has had with each month and which the next month
    // would otherwise bring: the Hand tab and the timeline list a session's edits when it opens
    if from.is_some() && game.sim.t > 0 {
        let s = &game.sim;
        let since = iso::live_month(&mut board.cursor, &s.st, &s.content, &s.params, &s.events, s.t - 1).events;
        if !since.is_empty() {
            add_news(&mut board.r, &since);
            board.r.header.events.sort_by(|a, b| a.year.total_cmp(&b.year));
        }
    }
    // and each town's prices and wages in those months and in the last year's, as the books kept
    // them, so the price and wage maps show the months nobody watched as they show the ones that
    // come; a game played through the window holds the same (`Months`)
    let mut months_kept = Months::default();
    for m in iso::live::months_kept(&game.sim.st, &game.sim.content) {
        months_kept.add(&m);
    }
    // years played on after the saved ones: the card says where the game opens
    if let Some(back) = &mut resumed {
        (back.year, back.month) = (game.last_year() as i32, game.month);
    }
    let Board { cursor, r, learnt } = board;
    // edits given since the last year: the works to come
    let begun = begun_at_turn(&game);
    // (no edit has been made since the window opened: there is nothing to take back)
    let stands = standing(&game, &begun, None);
    let ordered = stands.pegs.clone();

    // what is in the place this game is kept in, if it is not this game: said now, before anything is
    // written, and done when the game is first saved (`Saver::write`)
    let mut unread = None;
    if let Some(s) = saver.as_ref().filter(|s| s.path.exists()) {
        match saves::read(&s.path) {
            Ok(there) if there.started != game.started || there.planet != game.sim.params.seed => {
                let n = there.edits;
                if saves::holds_orders(&there) {
                    eprintln!("another session is kept there, which had reached {} with {n} edit{} by hand: it is not written over, but set aside whole as {} (--load FILE goes on with it)", there.year, if n == 1 { "" } else { "s" }, saves::previous(&s.path).display());
                } else {
                    eprintln!("another session is kept there, which had reached {}: nothing was done by hand in it, so it is written over, and the same planet makes it again", there.year);
                }
            }
            Ok(_) => {}
            // a new game where a file is that could not be gone on with: the card says so
            Err(_) if from.is_none() => unread = saves::unread(&s.path).file_name().map(|n| n.to_string_lossy().into_owned()),
            // (gone on with from an earlier save: the card says that)
            Err(_) => {}
        }
    }

    // where the game is kept (`Opening::keeping`): the place was taken before a year was played
    match (&mut saver, o.keeping()) {
        (Some(s), Keeping::Named(_)) => {
            // a place that was named is written at once, to say now if it cannot be
            s.write(&kept_of(&game, &mut packed, None), true)?;
            eprintln!("saved in {}: {}", game.last_year(), s.path.display());
        }
        // a session gone on with is first written when something happens in it; a new one is written
        // at once, so that the island made
        // anew (Begin again, --new, --advance) is the session a plain start goes on with from now, even if
        // nothing is done in it, and the one that was there is set aside now (`Saver::write`)
        (Some(s), Keeping::Session) => {
            if from.is_none() {
                if let Err(e) = s.write(&kept_of(&game, &mut packed, None), true) {
                    // (the thread says so on the screen if the next save fails too)
                    eprintln!("the session could not be saved: {e}");
                }
            }
            eprintln!("the session is kept in {}", s.path.display());
        }
        // (a game that is not kept has said so)
        _ => {}
    }

    let kept = saver.is_some();
    // a place that could not be written from the start: the thread says so once it can be
    let saved = cannot_save.is_none();
    let months = game.month;

    let (tx_cmd, rx_cmd) = mpsc::channel::<Cmd>();
    let (tx_msg, rx_msg) = mpsc::channel::<Msg>();
    let started = game.started;
    // the last picture of the window, which the window takes and each save carries
    let picture: Picture = Default::default();
    let for_saves = picture.clone();
    let leaving: std::sync::Arc<std::sync::atomic::AtomicBool> = Default::default();
    let stop = leaving.clone();
    // the saves asked of the keeper and written, which the tests wait on
    let tally: std::sync::Arc<Tally> = Default::default();
    let count = tally.clone();
    let every = o.save_every.unwrap_or(AUTOSAVE_EVERY);
    let thread = std::thread::Builder::new()
        .name("isostate-sim".into())
        .spawn(move || {
            // the year stands behind the window's frame (isostate_core::threads::behind)
            isostate_core::threads::behind();
            let keeper = saver.map(|s| Keeper::new(s, seed, packed, saved, tx_msg.clone(), for_saves, count));
            run_thread(game, cursor, learnt, keeper, begun, rx_cmd, tx_msg, &stop, every)
        })
        .map_err(|e| format!("cannot start the simulation thread: {e}"))?;
    let live = Live {
        tx: Some(tx_cmd),
        rx: Mutex::new(rx_msg),
        thread: Some(thread),
        leaving,
        asked: months,
        months,
        // a game opens on the newest year there is
        seen: r.filled.max(1) - 1,
        sent: Default::default(),
        came: None,
        turn_began: None,
        month_took: None,
        turn_took: None,
        work: Default::default(),
        standing: stands,
        gone: std::sync::atomic::AtomicBool::new(false),
        resumed,
        ordered,
        unsaved: cannot_save,
        kept,
        unread,
        kept_as: None,
        months_kept: Some(months_kept),
        started,
        picture,
        #[cfg(test)]
        tally,
    };
    Ok((r, live))
}

/// Before a take back over more than a year of play (`take_back::ASK_PAST`), the game as it
/// stands is kept as a save of its own in the Load page's list of copies, under
/// `take_back::kept_name`, so that the years gone back over are not lost; written here, on the
/// game's thread, before the copy is put back (a few seconds in 1900, with the clock stopped).
/// `folder`: the folder this game is saved in (`Keeper::folder`), or None where it is not saved at
/// all (a script's is not, and keeps nothing). The name it went under, or None where nothing was to
/// be kept; an error where it could not be.
fn keep_before(game: &Game, copy: &Back, folder: Option<&std::path::Path>) -> Result<Option<String>, String> {
    let now = (game.last_year(), game.month);
    let Some(folder) = folder.filter(|_| crate::take_back::months_lost(copy.at(), now) > crate::take_back::ASK_PAST) else {
        return Ok(None);
    };
    let mut packed = iso::state_file::Packed::default();
    saves::keep_copy(folder, &crate::take_back::kept_name(now), &kept_of(game, &mut packed, None))
        .map(Some)
        .map_err(|e| format!("Nothing was taken back: the game as it stands could not be kept first ({e})."))
}

/// A command as the order the log keeps. Asking for a month or about a square is not one.
fn order_of(cmd: Cmd) -> Result<Order, String> {
    match cmd {
        Cmd::ByHand(edit) => Ok(Order::ByHand { edit }),
        _ => Err("that is not an order".to_string()),
    }
}

/// A save of the game as it stands, ready to be written: named by the name
/// the player gave the game, or its planet's (`saves::save_name`), with the
/// picture of the window if there is one. `packed` holds the blocks of the
/// last save, which are copied where they are the same, and then this one's.
fn kept_of(game: &Game, packed: &mut iso::state_file::Packed, picture: Option<&[u8]>) -> saves::Kept {
    let name = saves::save_name(saves::name_given(&saves::folder(), game.started).as_deref(), game.sim.params.seed);
    let (head, bytes, now) = iso::save::file_of(game, &name, true, picture, saves::now(), packed);
    *packed = now;
    saves::Kept { head, bytes, marks: Some(iso::save::order_marks(&game.orders)) }
}

/// What waits for the keeper: the latest copy of the game asked to be
/// saved and its number in the count (`Tally`), whether a year ended among
/// the saves asked for since the last was written (`Saver::write`), whether
/// the place is to be looked at again at the next write
/// (`Saver::look_again`), and whether the game is being left.
#[derive(Default)]
struct Asked {
    game: Option<Box<Game>>,
    number: u64,
    /// the keeper is packing and writing a copy: a save asked for meanwhile is owed and not
    /// copied yet (`Keeper::keep`)
    writing: bool,
    /// a save asked for while the keeper was writing, by its number: the game is copied for it
    /// once the keeper is free (`Keeper::settle`), as it then stands
    owed: Option<u64>,
    year_end: bool,
    look_again: bool,
    left: bool,
}

/// The keeper's count: the saves the game's thread has asked of it since the
/// window opened, and the number of the last it has written. A save is
/// counted as asked for before the answer that called for it goes to the
/// window (`run_thread`), so that whoever has the answer knows its save is
/// owed; once the two counts are the same, that save is in the file. A save
/// let go for a later one before it was written (`Keeper`) is written with
/// that one, which holds all it held. The tests wait on the count rather
/// than on what the file says, since a save before the last can say the
/// same (live_tests.rs, `Table::saved`).
#[derive(Debug, Default)]
struct Tally {
    asked: std::sync::atomic::AtomicU64,
    written: std::sync::atomic::AtomicU64,
}

impl Tally {
    /// One more save asked for: its number.
    fn owe(&self) -> u64 {
        self.asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1
    }

    /// The save of this number is written, and with it every one asked before it.
    fn wrote(&self, number: u64) {
        self.written.fetch_max(number, std::sync::atomic::Ordering::SeqCst);
    }

    /// The saves asked for, and the number of the last written.
    #[cfg(test)]
    fn counts(&self) -> (u64, u64) {
        let asked = self.asked.load(std::sync::atomic::Ordering::SeqCst);
        (asked, self.written.load(std::sync::atomic::Ordering::SeqCst))
    }

    /// Every save asked for is written. (The count asked is read first: a save
    /// asked for and written after it only makes the written count larger.)
    #[cfg(test)]
    fn all_written(&self) -> bool {
        let (asked, written) = self.counts();
        written >= asked
    }
}

/// Keeps the game saved, on a thread of its own: a save is packed and written
/// from a copy of the game (a few seconds in 1900), so the simulation plays on
/// meanwhile. Only the latest save asked for is written, and the game is
/// copied for it only when the keeper is free: a save asked for while another
/// is being written is owed, and the game's thread copies the game for it
/// once that one is written, as the game then stands, which holds all the
/// owed save would have held (`settle`). So one copy is held at the most, the
/// one being written (about a gigabyte in 1900), where until 21 December 2026
/// a second waited behind it, copied at each January a year took less than a
/// save (docs/designs/memory.md). A save asked for as the game is left is
/// copied at once (`keep_now`), and waits if it must. It
/// tells the interface once when saving starts to fail and once when it works
/// again, and counts the saves asked of it and written (`Tally`).
struct Keeper {
    asked: std::sync::Arc<(Mutex<Asked>, std::sync::Condvar)>,
    tally: std::sync::Arc<Tally>,
    /// the folder of saved games this game's place is in (`saves::folder_of`), taken when the game
    /// opens: a copy kept before a take back goes there, whatever folder is named meanwhile
    folder: std::path::PathBuf,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Keeper {
    /// `saved`: whether the game's place could be written at all, so a failure
    /// is told once and not every year. `picture`: the last picture taken of
    /// the window, which goes in each save. `seed`: the game's planet.
    fn new(mut saver: Saver, seed: u64, mut packed: iso::state_file::Packed, mut saved: bool, tell: mpsc::Sender<Msg>, picture: Picture, tally: std::sync::Arc<Tally>) -> Keeper {
        let asked: std::sync::Arc<(Mutex<Asked>, std::sync::Condvar)> = Default::default();
        let theirs = asked.clone();
        let count = tally.clone();
        let folder = saves::folder_of(&saver.path, seed);
        let thread = std::thread::Builder::new()
            .name("isostate-saves".into())
            .spawn(move || {
                isostate_core::threads::behind();
                loop {
                let (game, number, year_end, look_again, left) = {
                    let (lock, wake) = &*theirs;
                    let Ok(mut a) = lock.lock() else { return };
                    while a.game.is_none() && !a.look_again && !a.left {
                        let Ok(woken) = wake.wait(a) else { return };
                        a = woken;
                    }
                    let a = &mut *a;
                    a.writing = a.game.is_some();
                    (a.game.take(), a.number, std::mem::take(&mut a.year_end), std::mem::take(&mut a.look_again), a.left)
                };
                if look_again {
                    saver.look_again();
                }
                if let Some(game) = game {
                    let png = picture.lock().ok().and_then(|p| p.clone());
                    let now = saver.write(&kept_of(&game, &mut packed, png.as_deref()), year_end);
                    // (written once it is in its place, before the copy is let go)
                    if now.is_ok() {
                        count.wrote(number);
                    }
                    drop(game);
                    if let Ok(mut a) = theirs.0.lock() {
                        a.writing = false;
                    }
                    if let Err(e) = &now {
                        eprintln!("the game could not be saved: {e}");
                    }
                    if now.is_ok() != saved {
                        saved = now.is_ok();
                        let _ = tell.send(Msg::Unsaved(now.err()));
                    }
                    // (a save asked for while this one was written is written before the game is left)
                    continue;
                }
                if left {
                    return;
                }
            }})
            .ok();
        Keeper { asked, tally, folder, thread }
    }

    fn ask(&self, with: impl FnOnce(&mut Asked)) {
        let (lock, wake) = &*self.asked;
        if let Ok(mut a) = lock.lock() {
            with(&mut a);
            wake.notify_one();
        }
    }

    /// A save is to be asked for: counted now (`Tally`), so that it can be
    /// counted before the answer that calls for it goes, and the copy taken
    /// after. Its number, which `keep` is given with the copy.
    fn owe(&self) -> u64 {
        self.tally.owe()
    }

    /// Save the game as it stands, as the save numbered `number` (`owe`): a
    /// copy of it is taken now, and written on the keeper's thread. A copy
    /// that waited for it is let go.
    ///
    /// While the keeper is writing, nothing is copied: the save is owed, and
    /// `settle` copies the game for it once the keeper is free.
    fn keep(&self, game: &Game, year_end: bool, number: u64) {
        let (lock, _) = &*self.asked;
        if let Ok(mut a) = lock.lock() {
            if a.writing {
                a.owed = Some(number);
                a.year_end |= year_end;
                return;
            }
        }
        self.keep_now(game, year_end, number);
    }

    /// Save the game as it stands, copied now, whether the keeper is free or
    /// not: a copy that waited is let go. As the game is left.
    fn keep_now(&self, game: &Game, year_end: bool, number: u64) {
        let copy = Box::new(game.clone());
        let mut before = None;
        self.ask(|a| {
            before = a.game.replace(copy);
            a.number = number.max(a.owed.take().unwrap_or(0));
            a.year_end |= year_end;
        });
        // (the copy let go out of the lock)
        drop(before);
    }

    /// Whether a save is owed (`keep`).
    fn owed(&self) -> bool {
        self.asked.0.lock().is_ok_and(|a| a.owed.is_some())
    }

    /// A save owed and the keeper free: the game is copied for it now, as it stands.
    fn settle(&self, game: &Game) {
        let number = {
            let Ok(a) = self.asked.0.lock() else { return };
            match a.owed {
                Some(n) if !a.writing => n,
                _ => return,
            }
        };
        self.keep_now(game, false, number);
    }

    fn look_again(&self) {
        self.ask(|a| a.look_again = true);
    }
}

impl Drop for Keeper {
    /// The last save asked for is written before the game is left.
    fn drop(&mut self) {
        self.ask(|a| a.left = true);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// The last picture taken of the window, a small PNG, for the saves to carry.
pub type Picture = std::sync::Arc<Mutex<Option<Vec<u8>>>>;

/// `saved`: whether the last save was written (or, at the start, whether the
/// game's place could be written at all), so a failure is told once and not
/// every year. `learnt` is what has been watched of the towns' knowledge,
/// year by year, for a town's card (`inspect::Learnt`).
#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
/// The least time on the clock between two saves made at a year's end
/// (docs/designs/saves.md, "How often"): picked by hand. A save protects the
/// player's time, which is the clock's, not the game's years: at Fastest a
/// year takes a few seconds and a save of 1900 some 20 seconds of a
/// processor, so a save each January kept the keeper always at work and a
/// copy of the game always in memory (docs/designs/memory.md). The game is
/// still saved when the clock is stopped after months played (`Cmd::Keep`),
/// after every edit by hand and every take back, and as it is left.
pub const AUTOSAVE_EVERY: std::time::Duration = std::time::Duration::from_secs(120);

#[allow(clippy::too_many_arguments)]
fn run_thread(mut game: Game, mut cursor: LiveCursor, mut learnt: iso::inspect::Learnt, keeper: Option<Keeper>, mut begun: Vec<usize>, rx: mpsc::Receiver<Cmd>, tx: mpsc::Sender<Msg>, leaving: &std::sync::atomic::AtomicBool, every: std::time::Duration) {
    // months have been played since the last save
    let mut unkept = false;
    // when the last save was asked for, for the stretch between saves at a year's end
    let mut last_save: Option<std::time::Instant> = None;
    // the game as it stood just before the last edit by hand, to take it back (one copy only)
    let mut back: Option<Back> = None;
    let timing = std::env::var_os("ISOSTATE_TIMING").is_some();
    loop {
        // a save owed while the keeper was writing is copied once it is free: the thread looks
        // again every 50 ms while one is owed, as it may stand waiting for a command meanwhile
        let cmd = match keeper.as_ref().filter(|k| k.owed()) {
            Some(k) => {
                k.settle(&game);
                match rx.recv_timeout(std::time::Duration::from_millis(50)) {
                    Ok(cmd) => cmd,
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
            None => match rx.recv() {
                Ok(cmd) => cmd,
                Err(_) => break,
            },
        };
        // the game is being left: what was asked of it and not yet done is dropped, and the game
        // is saved as it stands (the months asked ahead would only keep it running behind the menu)
        if leaving.load(std::sync::atomic::Ordering::SeqCst) {
            if std::env::var_os("ISOSTATE_SWEEP").is_some() {
                let dropped = std::iter::once(cmd).chain(rx.try_iter()).filter(|c| matches!(c, Cmd::Step)).count();
                eprintln!("the game left: {dropped} months asked of it are not played");
            }
            break;
        }
        let mut year_end = false;
        let msg = match cmd {
            Cmd::Step => {
                if game.over() {
                    Msg::Failed(format!("{} was the last year.", game.sim.end_year))
                } else {
                    match game.month() {
                        Ok(turned) => {
                            unkept = true;
                            let s = &game.sim;
                            let month = iso::live_month(&mut cursor, &s.st, &s.content, &s.params, &s.events, s.t - 1);
                            if !turned {
                                Msg::Month(Box::new(month))
                            } else {
                                // December first, then its year as it ended, before the turn's orders.
                                // (The year has ended by the time December is taken, so the month carries the
                                // year's end's news as well as its own, and the year that follows has none to add.)
                                if tx.send(Msg::Month(Box::new(month))).is_err() {
                                    // (no window to tell: the year as it ended is saved below)
                                    break;
                                }
                                year_end = true;
                                learnt.year_end(s);
                                let year = iso::live_year(&mut cursor, &s.st, &s.content, &s.params, &s.events);
                                let holds = holds_year(s);
                                let goods = goods_year(s);
                                let unis = universities(s);
                                let news = game.sim.events.len();
                                let done = game.turn();
                                begun = done.iter().filter(|o| o.result.is_ok()).filter_map(|o| works_square(&o.order)).collect();
                                begun.extend(universities_begun(&game));
                                let s = &game.sim;
                                // an edit carried out at the turn is told in the line it wrote in the news
                                let mut by_hand = s.events.get(news..).unwrap_or_default().iter().filter(|e| e.kind == "hand").map(|e| e.title.clone());
                                let carried = done
                                    .iter()
                                    .map(|o| match &o.result {
                                        Ok(_) => (true, by_hand.next().unwrap_or_else(|| format!("{}: done", sim_words(s, o.order.edit())))),
                                        Err(_) => carried_words(o, &sim_words(s, o.order.edit())),
                                    })
                                    .collect();
                                Msg::Year(Box::new(YearEnd { year, carried, standing: standing(&game, &begun, back.as_ref()), holds, goods, unis }))
                            }
                        }
                        Err(e) => Msg::Failed(e),
                    }
                }
            }
            Cmd::Site(cell) => {
                let s = &game.sim;
                Msg::Site(SiteInfo {
                    cell,
                    town: s.st.catch.get(cell).and_then(|&t| (t >= 0).then_some(t as usize)),
                    // (it only reads; 7a timed it at a tenth of a millisecond at the slowest)
                    hand: iso::edits::works_offered(s, cell),
                })
            }
            // (it only reads: a game asked about a thousand times runs as one never asked)
            // (a town's card dates its ideas by what the thread has watched: `inspect::Learnt`)
            Cmd::Ask(thing) => Msg::Told { thing, told: iso::inspect::tell_with(&game.sim, thing, Some(&learnt)) },
            // (it only reads, as Ask does; the walk takes a few milliseconds)
            Cmd::Rules => Msg::Rules(Box::new(RulesNow { entries: iso::rulebook::player_rules(&game.sim.params), unfound: iso::rulebook::unfound(&game.sim), laws: iso::laws::laws(&game.sim, &game.orders) })),
            Cmd::Keep => {
                // the clock has stopped in the middle of a year: the months since the last save are kept
                if std::mem::take(&mut unkept) {
                    last_save = Some(std::time::Instant::now());
                    if let Some(k) = &keeper {
                        k.keep(&game, false, k.owe());
                    }
                }
                continue;
            }
            Cmd::Cancel(i) => {
                let r = game.cancel(i).map(|_| String::new());
                done(&game, &begun, back.as_ref(), r)
            }
            // the game, its cursor, the watch of the ideas and the squares begun become the copy's: the
            // log is cut where it was taken, and what waited then waits again
            Cmd::TakeBack => match back.take().map(|copy| (keep_before(&game, &copy, keeper.as_ref().map(|k| k.folder.as_path())), copy)) {
                // the game as it stands could not be kept: nothing is taken back, and the copy stays
                Some((Err(why), copy)) => {
                    back = Some(copy);
                    done(&game, &begun, back.as_ref(), Err(why))
                }
                Some((Ok(kept_as), copy)) => {
                    let t0 = std::time::Instant::now();
                    let mut answer = TakenBack::of(&copy, 0.0);
                    answer.kept_as = kept_as;
                    let Back { game: g, cursor: c, learnt: l, begun: b, .. } = copy;
                    // (the island after the edit is let go of here, on the thread)
                    (game, cursor, learnt, begun) = (g, c, l, b);
                    answer.took = t0.elapsed().as_secs_f32() * 1e3;
                    if timing {
                        let now = crate::back::private_bytes().map_or(String::new(), |b| format!("; private bytes {:.0} MB", b as f64 / 1048576.0));
                        eprintln!("take back: the region put back to {} months into {} in {:.0} ms on the game's thread{now}", answer.months, answer.year + 1, answer.took);
                    }
                    // the save that holds the edit is not written over: the saver looks at what is in
                    // its place again, and sets a save holding orders the game no longer does aside
                    if let Some(k) = &keeper {
                        k.look_again();
                    }
                    Msg::TakenBack(Box::new(answer))
                }
                None => done(&game, &begun, None, Err(NOTHING_TO_TAKE_BACK.to_string())),
            },
            order => {
                // an edit by hand: the game is copied first, as it stands, so that the edit can be taken
                // back; a refused edit leaves the copy there was before it
                let before = timing.then(crate::back::private_bytes).flatten();
                let t0 = std::time::Instant::now();
                let edit = match &order {
                    Cmd::ByHand(e) => Some(e.clone()),
                    _ => None,
                };
                let copy = edit.is_some().then(|| Back::copy(&game, &cursor, &learnt, &begun));
                let copied = t0.elapsed().as_secs_f32() * 1e3;
                let after = timing.then(crate::back::private_bytes).flatten();
                // carried out, and kept in the log if it was; or kept to wait for the year's end
                let r = order_of(order).and_then(|o| game.give(o.clone()).map(|d| (o, d)));
                let fresh = copy.is_some() && r.is_ok();
                if let (Some(copy), true) = (copy, r.is_ok()) {
                    let (year, months) = copy.at();
                    back = Some(copy);
                    if let (Some(before), Some(after)) = (before, after) {
                        let mb = |b: u64| b as f64 / 1048576.0;
                        let let_go = crate::back::private_bytes().map_or(String::new(), |now| format!(", {:.0} MB once the copy before it was let go", mb(now)));
                        eprintln!(
                            "take back: the game copied before the edit, at {months} months into {}, in {copied:.0} ms on the game's thread; private bytes {:.0} MB before, {:.0} MB after (+{:.0} MB){let_go}",
                            year + 1,
                            mb(before),
                            mb(after),
                            mb(after.saturating_sub(before))
                        );
                    }
                }
                // (a works ordered at a turn is begun at once; one ordered later waits, and is pegged there)
                if let Ok((o, Done::Done)) = &r {
                    begun.extend(works_square(o));
                    // (a university founded at a turn stands from the year's end: its stake until then)
                    if matches!(o.edit(), isostate_core::edits::Edit::FoundUniversity { .. }) {
                        begun.extend(universities_begun(&game));
                    }
                }
                let s = &game.sim;
                let text = r.map(|(o, d)| match d {
                    // an edit by hand is answered with the line it wrote in the island's news
                    Done::Done => s.events.last().map(|e| e.title.clone()).unwrap_or_default(),
                    Done::Waits => waits_words(&game, &o),
                });
                // the copy now stands before this edit: what it did, for the take back's chips and toast
                if let (true, Some(b), Some(edit), Ok(said)) = (fresh, back.as_mut(), edit, &text) {
                    b.last = Some(Last { before: crate::take_back::before_words(&b.game.sim, &edit), edit, said: said.clone() });
                }
                done(&game, &begun, back.as_ref(), text)
            }
        };
        // the game is kept saved, from a copy on the keeper's thread: at a year's end, and after every
        // order carried out or kept to wait and every edit taken back, so that nothing done by hand
        // waits for the year's end to be kept
        // (a year's end only once the stretch since the last save has passed: `AUTOSAVE_EVERY`)
        let due = last_save.is_none_or(|t| t.elapsed() >= every);
        let changed = (year_end && due) || matches!(msg, Msg::Done { ok: true, .. } | Msg::TakenBack(_));
        // (its save is counted before the answer goes, so that whoever has the answer knows the save
        // is owed, and copied after it, so that the answer does not wait for the copy: `Tally`)
        let owed = keeper.as_ref().filter(|_| changed).map(Keeper::owe);
        if tx.send(msg).is_err() {
            break;
        }
        if changed {
            unkept = false;
            last_save = Some(std::time::Instant::now());
            if let (Some(k), Some(number)) = (&keeper, owed) {
                k.keep(&game, year_end, number);
            }
        }
    }
    // the game is being left: the months played since the last save go with it, and the keeper
    // writes it before the thread ends; a save still owed is written with it
    if let Some(k) = &keeper {
        if unkept || k.owed() {
            k.keep_now(&game, false, k.owe());
        }
    }
    drop(keeper);
}

fn done(game: &Game, begun: &[usize], back: Option<&Back>, r: Result<String, String>) -> Msg {
    let standing = standing(game, begun, back);
    match r {
        Ok(text) => Msg::Done { ok: true, text, standing },
        Err(text) => Msg::Done { ok: false, text, standing },
    }
}

/// The region's own year (region_year.rs), from the game's land and its planet's tilt, laid on the
/// board's land, where the seasons' looks find it.
fn lay_year(r: &mut Replay, sim: &iso::Sim) {
    let Some(land) = r.land.as_mut().and_then(std::sync::Arc::get_mut) else { return };
    let Some(lf) = sim.st.world.landform.as_deref() else { return };
    let tilt = sim.params.land.globe.settings().map_or(iso::globeland::EARTH_TILT_DEG, |s| s.climate.tilt_deg) as f32;
    land.year = crate::region_year::RegionYear::of_land(lf, &sim.st.world.terrain, tilt);
}

/// A replay with the island and nothing else, every year still to come.
fn shell(stat: &LiveStatic, content: &iso::content::Content, seed: u64) -> Replay {
    let (w, h) = (stat.W, stat.H);
    let n = w * h;
    let ny = (stat.end_year - stat.start_year + 1).max(1) as usize;
    let header = Header {
        meta: Meta { label: "a new game".into(), lite: false, seed, w, h, start_year: stat.start_year as i32, n_years: ny, town_bytes: 0 },
        // (each good's bulk and price and each method's process are the run's own content's:
        // the works' site planner lays a works out from them; each good's kind is set by the caller)
        goods: stat.goods.iter().enumerate().map(|(g, good)| Good { name: good.name.clone(), label: good.label.clone(), weight: Some(good.weight as f32), price: content.base_price.get(g).map(|p| *p as f32), begins: crate::replay::Begins::of(content, g) }).collect(),
        methods: stat
            .methods
            .iter()
            .enumerate()
            .map(|(m, method)| Method {
                name: method.name.clone(),
                label: method.label.clone(),
                out: method.out,
                k0: method.K0 as f32,
                inputs: Some((0..content.G).filter(|&g| content.m_in[(m, g)] != 0.0).map(|g| (g, content.m_in[(m, g)] as f32)).collect()),
                heat: Some(content.m_heat[m] as f32),
                labor: Some(content.m_labor[m] as f32),
                capital: Some((0..content.G).map(|g| content.base_price[g] * content.m_cap[(m, g)]).sum::<f64>() as f32),
                hands: Some(iso::works::least_hands(content, m) as f32),
            })
            .collect(),
        towns: Vec::new(),
        firms: Vec::new(),
        events: Vec::new(),
        disp: stat.disp.clone(),
        uses: stat.uses.clone(),
        arrays: Vec::new(),
        series: Default::default(),
        // (a recorded run's word of its land; a live game has the land itself, below)
        land: None,
        // (crossings: each year brings them, `take_year`)
        crossings: Vec::new(),
        // (canals: each year brings them, `take_year`)
        canals: Default::default(),
        // (ports: each year brings them, `take_year`)
        ports: Vec::new(),
        techs: stat.techs.iter().map(|t| replay::TechName { name: t.name.clone() }).collect(),
        // (the goods' key is the content's own, below)
        goods_sections: Vec::new(),
        goods_groups: Vec::new(),
    };
    let series_len = ny * 12;
    let goods = {
        let (sections, groups) = iso::goods_groups::Key::of(content).lines(&content.good_name);
        crate::goods_list::Book::of_goods(&header.goods, &sections, &groups, ny)
    };
    Replay {
        header,
        w,
        h,
        n,
        ny,
        y0: stat.start_year as i32,
        n_towns: 0,
        elev: stat.elev.clone(),
        terrain: stat.terrain.clone(),
        river: stat.river.clone(),
        down: stat.down.clone(),
        use_: vec![0; ny * n],
        inten: vec![0; ny * n],
        trans: vec![0; ny * n],
        catch: vec![0; ny * n],
        rent: vec![0; ny * n],
        dist: vec![0; ny * n],
        mix_a: vec![0; ny * n],
        mix_b: vec![0; ny * n],
        mix_s: vec![255; ny * n],
        town_active: Vec::new(),
        town_pop: Vec::new(),
        town_urban: Vec::new(),
        town_wage: Vec::new(),
        town_living: Vec::new(),
        firm_first: Vec::new(),
        firm_len: Vec::new(),
        firm_off: Vec::new(),
        firm_k: Vec::new(),
        series_names: stat.series.iter().map(|s| s.name.clone()).collect(),
        series: vec![f32::NAN; stat.series.len() * series_len],
        series_len,
        filled: 0,
        // made on the first year that brings them (`apply_year`)
        built: Vec::new(),
        res: Vec::new(),
        works: Vec::new(),
        workings: Vec::new(),
        rent_scale: Vec::new(),
        // the techs' places now; the layers and the towns' knowledge by the year (`apply_year`)
        builds: {
            let mut b = replay::Builds::default();
            b.name_techs(&stat.techs.iter().map(|t| t.name.clone()).collect::<Vec<_>>());
            b
        },
        // the second island generator's land, in a game played on it (newland.rs)
        land: stat.land.as_deref().map(|lf| std::sync::Arc::new(crate::newland::NewLand::from_core(lf, w, h))),
        // the ground's fields and the sectors' goods now; the rest by the year (`holds_year`)
        holds: replay::Holds {
            sectors: (0..content.NS)
                .map(|s| replay::Sector {
                    name: content.sector_name[s].clone(),
                    good: content.sector_good[s],
                    label: content.sector_label[s].clone(),
                    class: content.sector_class[s],
                    digs: content.sector_digs[s],
                    field: content.sector_field[s].clone(),
                })
                .collect(),
            fields: stat.field_names.iter().cloned().zip(stat.fields.iter().cloned()).filter(|f| f.1.len() == n).collect(),
            missing: stat.missing.clone(),
            wanting: stat.wanting.clone(),
            ..Default::default()
        },
        // traffic: what each link carried, by the year (`apply_year`)
        traffic: Default::default(),
        wages: Default::default(),
        // the goods by group; their figures by the year (`goods_year`)
        goods,
    }
}

/// The year the simulation has just closed, by good, goods group and section
/// (the core's goods_groups.rs), for the Markets panel: read off its books on
/// the game's thread, as a recording's are read when it loads; None while it
/// keeps no books. It only reads (`goods_list.rs` says what it costs).
pub fn goods_year(sim: &iso::Sim) -> Option<iso::goods_groups::Year> {
    let (st, c) = (&sim.st, &sim.content);
    if !st.acct.on || st.acct.hist.n == 0 {
        return None;
    }
    let key = iso::goods_groups::Key::of(c);
    iso::goods_groups::year_of_books(&key, c, &st.acct.hist, st.acct.hist.n - 1)
}

/// What the ground holds and what each town made in the year the simulation
/// has just closed, for the map views (`replay::Holds`): read off its state on
/// the game's thread. It only reads, and costs a few milliseconds a year.
pub fn holds_year(sim: &iso::Sim) -> replay::HoldsYear {
    let (st, content, params) = (&sim.st, &sim.content, &sim.params);
    let n = st.N;
    // what each town made, its prices, and what it sent and received: the books' last closed
    // year, for the towns there are
    let (mut made, mut price, mut sent, mut received, mut used) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let h = &st.acct.hist;
    let (ng, kg) = (content.G, iso::accounts::KG);
    let col = |name: &str| iso::accounts::GOODS_FIELDS.iter().position(|&c| c == name).unwrap_or(0);
    if st.acct.on && h.n > 0 && ng > 0 && h.last_goods.len() == h.slots(ng) * ng * kg {
        let slots = h.slots(ng);
        let year = &h.last_goods[..];
        // every town slot, as a game's replay keeps its towns (`apply_year`)
        let of = |c: usize| (0..slots * ng).map(|i| year[i * kg + c]).collect::<Vec<f32>>();
        (made, price, sent, received) = (of(col("made")), of(col("price")), of(col("sent")), of(col("received")));
        // what the town's buyers bought: the books' columns of households, landlords, works and farms
        let cols: Vec<usize> = replay::USED_FIELDS.iter().map(|c| col(c)).collect();
        used = (0..slots * ng).map(|i| cols.iter().map(|&c| year[i * kg + c]).sum()).collect();
    }
    // the reckoning of the same year, laid out as the books' table: what each good cost to make or
    // bring in each town, its four parts as shares and where it came from (the core's `reckoning.rs`)
    let (mut reckoned, mut reckoned_parts, mut reckoned_from) = (Vec::new(), Vec::new(), Vec::new());
    if let Some(y) = iso::reckoning::last(st).filter(|y| !made.is_empty() && y.price.len() == made.len()) {
        reckoned = y.price.iter().map(|&p| p as f32).collect();
        reckoned_parts = (0..y.price.len())
            .flat_map(|k| {
                let p = y.price[k];
                (0..4).map(move |j| if p.is_finite() && p > 0.0 { ((y.parts[k * 4 + j] / p).clamp(0.0, 1.0) * 255.0).round() as u8 } else { 0 })
            })
            .collect();
        reckoned_from = y.from.iter().map(|&c| c as i32).collect();
    }
    // the timber standing, on the fields' scale
    let cover = if st.cover.len() == n { iso::record::field_bytes(&st.cover) } else { Vec::new() };
    // how much of each worked deposit's richness the hands still meet (mines.rs, E)
    let mut left = Vec::new();
    let reserve = params.mines.reserve;
    for (row, &s) in st.mine_sectors.iter().enumerate() {
        let field = content.sector_field[s].as_str();
        let Some(kind) = replay::DEPOSIT_FIELDS.iter().position(|&f| f == field) else { continue };
        let Some(f) = st.world.field(field) else { continue };
        for c in 0..n.min(st.mine_dug.cols) {
            let dug = st.mine_dug[(row, c)];
            if dug > 0.0 {
                let share = if reserve > 0.0 && f[c] > 0.0 { 1.0 / (1.0 + dug / (reserve * f[c])) } else { 1.0 };
                left.push((c as u32, kind as u8, (share * 255.0).round().clamp(0.0, 255.0) as u8));
            }
        }
    }
    // GROUND-BRUSH: the squares whose deposit the hand changed, as they stand (ground.rs)
    let mut now = Vec::new();
    for &(kind, c) in &st.by_hand.ground {
        let Some(g) = iso::edits::Ground::ALL.get(kind as usize) else { continue };
        let Some(d) = replay::DEPOSIT_FIELDS.iter().position(|&f| f == g.field()) else { continue };
        if let Some(&v) = st.world.field(g.field()).and_then(|f| f.get(c)) {
            now.push((c as u32, d as u8, iso::record::field_bytes(&[v])[0]));
        }
    }
    // the year's flows between towns, for the Trade measure's arcs
    let flows = if st.acct.on && h.n > 0 { st.acct.year(h.n - 1).map(|y| crate::arcs::flows_of(y.trade)).unwrap_or_default() } else { Vec::new() };
    replay::HoldsYear { made, price, sent, received, used, reckoned, reckoned_parts, reckoned_from, flows, cover, left, now }
}

/// Add news to the run's list, each item with its place in the simulation's list.
fn add_news(r: &mut Replay, events: &[iso::Event]) {
    let sent = r.header.events.len();
    for (j, e) in events.iter().enumerate() {
        r.header.events.push(replay::Event {
            year: e.year as f32,
            kind: e.kind.clone(),
            weight: e.weight as f32,
            title: e.title.clone(),
            text: e.text.clone(),
            cell: e.cell.map(|c| c as i64),
            kept: e.kept,
            seq: sent + j,
        });
    }
}

/// Write one month of every monthly series into the replay's table: `t` is
/// the month's place in the run, 0 for the first January.
pub fn apply_series(r: &mut Replay, t: usize, values: &[f64]) {
    if t >= r.series_len {
        return;
    }
    for (i, v) in values.iter().enumerate() {
        if let Some(x) = r.series.get_mut(i * r.series_len + t) {
            *x = *v as f32;
        }
    }
}

/// Write one simulated month into the replay: its series, and its news.
pub fn apply_month(r: &mut Replay, m: &LiveMonth) {
    apply_series(r, m.index, &m.series);
    if !m.events.is_empty() {
        add_news(r, &m.events);
        r.header.events.sort_by(|a, b| a.year.total_cmp(&b.year));
    }
}

/// What the towns paid and charged month by month, for the months a live game
/// has played while the viewer watched, and before them the months the books
/// kept when the window opened (`Live::months_kept`: the last year's and the
/// year in progress so far, which a game gone on with from a save played over
/// before there was a window). The run's own tables hold a year's averages,
/// which is all a recorded run has; with these the price and wage maps can
/// show a month.
/// The months the viewer keeps of the price and wage of every town and good:
/// the last ten years (docs/designs/memory.md). Picked by hand: the inspector
/// draws five (`inspector::MONTHS_SHOWN`), and the maps fall back to a year's
/// figures for a month not held. Every month of the game was kept until 21
/// December 2026, some 5 MB a year of play in 1900, and a game opened from a
/// save held none before it.
pub const MONTHS_KEPT: usize = 120;

#[derive(Resource, Default)]
pub struct Months {
    /// towns and goods in each month's row
    nt: usize,
    ng: usize,
    /// the place in the run of the first month held
    first: usize,
    wage: Vec<f32>,
    price: Vec<f32>,
}

impl Months {
    pub fn add(&mut self, m: &LiveMonth) {
        let (nt, ng) = (m.wage.len(), if m.wage.is_empty() { 0 } else { m.price.len() / m.wage.len() });
        // the first month, or one that does not follow the last held: start again from it
        if self.wage.is_empty() || (nt, ng) != (self.nt, self.ng) || m.index != self.first + self.wage.len() / nt.max(1) {
            *self = Months { nt, ng, first: m.index, wage: Vec::new(), price: Vec::new() };
        }
        self.wage.extend_from_slice(&m.wage);
        self.price.extend_from_slice(&m.price);
        // the oldest year goes once a year more than `MONTHS_KEPT` months is held, so that the
        // last `MONTHS_KEPT` always are: a map of an older month shows its year's figures, as a
        // game opened from a save does for the years before it
        let held = self.wage.len() / nt.max(1);
        if held >= MONTHS_KEPT + 12 {
            let gone = 12.min(held);
            self.wage.drain(..gone * nt);
            self.price.drain(..gone * nt * ng);
            self.first += gone;
        }
    }

    /// What the months' figures hold, in bytes, with the room their lists keep (script.rs `owners`).
    pub fn bytes(&self) -> u64 {
        ((self.wage.capacity() + self.price.capacity()) * 4) as u64
    }

    /// Forget month `t` (its place in the run) and every month after it: an
    /// edit taken back (back.rs).
    pub fn forget_from(&mut self, t: usize) {
        let held = t.saturating_sub(self.first) * self.nt;
        self.wage.truncate(held);
        self.price.truncate(held * self.ng);
    }

    /// The row of month `t` (its place in the run), if it is held.
    fn row(&self, t: usize) -> Option<usize> {
        let i = t.checked_sub(self.first)?;
        (self.nt > 0 && i < self.wage.len() / self.nt).then_some(i)
    }

    /// The newest month held that is no later than `t`, and no earlier than
    /// the January of its year.
    pub fn at_or_before(&self, t: usize) -> Option<usize> {
        (t - t % 12..=t).rev().find(|&m| self.row(m).is_some())
    }

    pub fn wage(&self, t: usize, town: usize) -> Option<f32> {
        let i = self.row(t)?;
        self.wage.get(i * self.nt + town).copied()
    }

    pub fn price(&self, t: usize, town: usize, good: usize) -> Option<f32> {
        let i = self.row(t)?;
        (town < self.nt && good < self.ng).then(|| self.price[(i * self.nt + town) * self.ng + good])
    }

    /// One town's wage and one good's price in the last `n` months held (fewer
    /// if fewer are held), oldest first, each with the month's place in the
    /// run: for the inspector's two small lines.
    pub fn town_tail(&self, town: usize, good: usize, n: usize) -> Vec<(usize, f32, f32)> {
        if self.nt == 0 || town >= self.nt || good >= self.ng {
            return Vec::new();
        }
        let held = self.wage.len() / self.nt;
        (held.saturating_sub(n)..held).map(|i| (self.first + i, self.wage[i * self.nt + town], self.price[(i * self.nt + town) * self.ng + good])).collect()
    }
}

/// Write one simulated year into the replay's arrays.
pub fn apply_year(r: &mut Replay, y: &LiveYear) {
    let k = y.index;
    if k >= r.ny {
        return;
    }
    let (n, ny) = (r.n, r.ny);
    let l = &y.layers;
    for (dst, src) in [
        (&mut r.use_, &l.land_use),
        (&mut r.inten, &l.inten),
        (&mut r.trans, &l.trans),
        (&mut r.catch, &l.catch),
        (&mut r.rent, &l.rent),
        (&mut r.dist, &l.dist),
        (&mut r.mix_a, &l.mix_a),
        (&mut r.mix_b, &l.mix_b),
        (&mut r.mix_s, &l.mix_s),
    ] {
        dst[k * n..(k + 1) * n].copy_from_slice(&src[..n]);
    }

    // a game past 1900 packs its towns and rent as a record past 1900 does (the core's longrun)
    r.header.meta.town_bytes = l.town_bytes;
    if l.town_bytes >= 2 {
        if r.rent_scale.len() < ny {
            r.rent_scale.resize(ny, 1.0);
        }
        r.rent_scale[k] = l.rent_scale;
    }

    // town ground that is kept: three more layers, in a game whose towns keep their ground
    for (dst, src) in [(&mut r.built, &l.built), (&mut r.res, &l.res), (&mut r.works, &l.works)] {
        if let Some(src) = src {
            if dst.is_empty() {
                *dst = vec![0; ny * n];
            }
            dst[k * n..(k + 1) * n].copy_from_slice(&src[..n]);
        }
    }
    // the land hands on every cell, as a recording keeps them (`hands`)
    if l.hands.len() == n {
        if r.holds.hands.len() != ny * n {
            r.holds.hands = vec![0; ny * n];
        }
        r.holds.hands[k * n..(k + 1) * n].copy_from_slice(&l.hands);
    }
    // what a town's lots past 1900 are built by: four more, in a game past 1900 that builds by them
    for (dst, src) in [(&mut r.builds.dens, &l.dens), (&mut r.builds.value, &l.value), (&mut r.builds.fill, &l.fill), (&mut r.builds.park, &l.park)] {
        if let Some(src) = src {
            if dst.is_empty() {
                *dst = vec![0; ny * n];
            }
            dst[k * n..(k + 1) * n].copy_from_slice(&src[..n]);
        }
    }
    // and what each town knows, as a recording keeps it (`town_know`)
    let techs = r.builds.techs;
    let nt_know = if techs > 0 { y.towns.know.len() / techs } else { 0 };
    if nt_know > 0 && y.towns.know.len() == nt_know * techs {
        if r.builds.know_towns != nt_know {
            r.builds.know = vec![0; ny * nt_know * techs];
            r.builds.know_towns = nt_know;
        }
        r.builds.know[k * nt_know * techs..(k + 1) * nt_know * techs].copy_from_slice(&y.towns.know);
    }

    // traffic (the core's docs/rules/traffic.md): what each link carried, as a recording
    // keeps it, and the year's trade between towns, which a recording's books hold
    if let Some(t) = &y.traffic {
        r.traffic.take_year(ny, n, k, &t.goods, &t.mode);
    }
    if !y.pairs.is_empty() {
        r.traffic.take_pairs(ny, k, y.pairs.clone());
    }
    // courses (the core's docs/rules/courses.md): the year's places, courses and links drawn,
    // as a recording's ways' log keeps them
    if let Some(w) = &y.ways {
        r.traffic.ways.take_year(ny, k, w.whole, &w.log);
    }
    // the railway's course (the core's docs/rules/railways.md): the year's points and
    // courses, as a recording's rail log keeps them
    if let Some(w) = &y.rails {
        r.traffic.rails.take_year(ny, k, w.whole, &w.log);
    }
    // migration (the core's record.rs `moves`): who moved from town to town, and who came by sea
    if r.holds.moves.len() < ny {
        r.holds.moves.resize(ny, Vec::new());
    }
    r.holds.moves[k] = y.moves.clone();
    // routes (the core's routes.rs): the year's steps of the towns' trees the goods went by,
    // as a recording's routes' log keeps them
    if let Some(w) = &y.routes {
        r.traffic.routes.take_year(ny, k, w.whole, &w.log);
    }
    // squares (the core's docs/rules/squares.md): what the year's end changed of them, as a recording's log keeps it
    if let Some(sq) = &y.squares {
        r.builds.squares.take_year(ny, k, sq.whole, &sq.changes);
    }

    // towns: the slots are fixed for the run, so the arrays are made on the first year
    let nt = y.towns.active.len();
    if r.n_towns == 0 {
        r.n_towns = nt;
        r.town_active = vec![0; ny * nt];
        r.town_pop = vec![0.0; ny * nt];
        r.town_urban = vec![0.0; ny * nt];
        r.town_wage = vec![0.0; ny * nt];
        r.town_living = vec![0.0; ny * nt];
    }
    for t in 0..nt.min(r.n_towns) {
        let i = k * r.n_towns + t;
        r.town_active[i] = y.towns.active[t] as u8;
        r.town_pop[i] = y.towns.pop[t];
        r.town_urban[i] = y.towns.urban[t];
        r.town_wage[i] = y.towns.wage[t];
        r.town_living[i] = y.towns.living[t];
    }
    for t in &y.new_towns {
        debug_assert_eq!(t.id, r.header.towns.len());
        r.header.towns.push(Town { name: t.name.clone(), node: t.node, founded: t.founded as i32 });
    }

    // Keep every works' ID, even one that closed before its first year's end.
    for f in &y.new_firms {
        debug_assert_eq!(f.id, r.header.firms.len());
        r.header.firms.push(Firm {
            name: f.name.clone(),
            method: f.method,
            cell: f.cell,
            town: f.town as i32,
            born: f.born as i32,
            // still at work, as a recorded run writes it, or the year it closed for one that
            // closed before it was told of (in the year it was founded, or before the game began)
            died: f.died.map_or(-1, |d| d as i32),
            reason: serde_json::to_value(&f.reason).ok(),
        });
    }
    replay::add_capacities(r, k, &y.firm_K);
    for &f in &y.closed_firms {
        if let Some(firm) = r.header.firms.get_mut(f) {
            firm.died = y.year as i32;
        }
    }

    // chronicle: the list is sorted below, so each item remembers its place in
    // the simulation's list, by which marks that have changed since are found
    for &(seq, kept) in &y.rekept {
        if let Some(e) = r.header.events.iter_mut().find(|e| e.seq == seq) {
            e.kept = Some(kept);
        }
    }
    add_news(r, &y.events);
    // in order of date; nothing may keep a place in this list across years (the toasts keep copies)
    r.header.events.sort_by(|a, b| a.year.total_cmp(&b.year));

    // The monthly series came month by month (`apply_series`), all but the
    // books': their figure is the year's, and was not known when January to
    // November were sent. It goes into the year's twelve months now, as the
    // simulation itself wrote it, so a game that was played holds what one
    // that is loaded (whose months are read after their year closed) holds
    for &(i, v) in &y.year_series {
        if i < r.series_names.len() {
            let row = i * r.series_len;
            for t in (k * 12..(k + 1) * 12).filter(|&t| t < r.series_len) {
                r.series[row + t] = v as f32;
            }
        }
    }
    crate::work_charts::take_year(r, y);
    crate::wage_card::take(r, y.index, y.tasks.as_ref(), y.gauges.as_ref());

    // the year's quarries, pits and mines, where the rules keep them as workings
    if !y.workings.is_empty() {
        if r.workings.len() < ny {
            r.workings.resize(ny, Vec::new());
        }
        r.workings[k] = y
            .workings
            .iter()
            .map(|w| replay::Working {
                cell: w.cell as u32,
                sector: w.sector as u16,
                class: r.holds.sectors.get(w.sector).map_or_else(|| replay::Sector::of_old_record(w.sector, String::new(), 0).class, |s| s.class),
                opened: w.opened,
                hands: w.hands,
                water: r.holds.sectors.get(w.sector).is_some_and(|s| s.field == isostate_core::world::FISH),
                out: w.out,
                heap: w.heap,
                surface: w.surface,
            })
            .collect();
    }
    // crossings (the core's docs/rules/crossings.md): every way over water as the
    // year ends, with the year of each bridge, which serves every year before it too
    if !y.crossings.is_empty() {
        r.header.crossings = y.crossings.iter().map(|l| replay::CrossLink { a: l.a, b: l.b, bridged: l.bridged, ferry: l.ferry }).collect();
    }
    // canals (the core's docs/rules/canals.md): every link opened or being dug as the year ends
    if !y.canals.is_empty() {
        r.header.canals.links = y.canals.iter().map(|l| replay::CanalLink { a: l.a, b: l.b, begun: l.begun, opened: l.opened, pts: l.pts.clone(), levels: l.levels.clone() }).collect();
        // (by their two cells: the core lists the open links before those being dug, so a canal
        // opened in the months of a year moves up the list, and a copy taken back then must
        // find them in the same order)
        r.header.canals.links.sort_by_key(|l| (l.a, l.b));
    }
    // ports (the core's docs/rules/ports.md): every berth as the year ends
    if !y.ports.is_empty() {
        r.header.ports = y.ports.clone();
    }
    r.filled = r.filled.max(k + 1);
}

/// How wide the picture a save carries is, in pixels.
const PICTURE_WIDTH: u32 = 480;

/// Take a small picture of the window now and then, for the next save to
/// carry (`Picture`): a few seconds after the game opens, and every half
/// minute after. A game with no window (pictures, a script) takes none, and
/// its saves carry none.
pub fn take_picture(mut commands: Commands, live: Res<Live>, time: Res<Time<Real>>, windows: Query<(), With<bevy::window::PrimaryWindow>>, mut next: Local<f32>) {
    use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
    let now = time.elapsed_secs();
    if windows.is_empty() || now < (*next).max(5.0) {
        return;
    }
    *next = now + 30.0;
    let slot = live.picture.clone();
    commands.spawn(Screenshot::primary_window()).observe(move |c: On<ScreenshotCaptured>| {
        let (image, slot) = (c.image.clone(), slot.clone());
        // (made small and written as a PNG off the window's thread)
        std::thread::spawn(move || {
            let Ok(d) = image.try_into_dynamic() else { return };
            let small = d.thumbnail(PICTURE_WIDTH, PICTURE_WIDTH).to_rgb8();
            let (w, h) = small.dimensions();
            let mut png = Vec::new();
            {
                let mut e = png::Encoder::new(&mut png, w, h);
                e.set_color(png::ColorType::Rgb);
                e.set_depth(png::BitDepth::Eight);
                let Ok(mut writer) = e.write_header() else { return };
                if writer.write_image_data(small.as_raw()).is_err() {
                    return;
                }
            }
            if let Ok(mut s) = slot.lock() {
                *s = Some(png);
            }
        });
    });
}

#[cfg(test)]
#[path = "live_tests.rs"]
mod tests;
