//! A game being played, and its saves.
//!
//! A game is played a month at a time (`Game::month`), and the player may make
//! an edit in any month. Most are carried out at once; a works built or closed
//! by hand (`Edit::at_turn`) waits for the year's turn (`Game::waiting`). Every
//! edit carried out is kept in the game's list of orders, for a note of what
//! was done and the mark that tells one game from another (`order_marks`).
//!
//! A save is the whole game as it stands, written by `write_file` and opened
//! by `open_file` straight to the month it was left (state_file.rs,
//! docs/designs/saves.md). Nothing is played again on opening.
//!
//! ```no_run
//! use isostate_core::save::{self, Game, Order};
//! use isostate_core::edits::Edit;
//! let mut g = Game::new(7, 0, 0);
//! g.year().unwrap();
//! let _ = g.give(Order::ByHand { edit: Edit::People { town: 0, factor: 1.1 } });
//! let path = std::path::Path::new("game.isosave");
//! save::write_file(path, &g, "a game", false, None, 0, &Default::default()).unwrap();
//! let (_head, again, _) = save::open_file(path).unwrap();
//! assert_eq!(save::check(&again.sim), save::check(&g.sim));
//! ```

use serde::{Deserialize, Serialize};

use crate::params::{Params, Rules};
use crate::sim::{self, Sim};

/// The most great families a game may have. A game the viewer begins has
/// none (the family game waits until after 1.0); the core's families stay
/// for the tests until incomes and ownership are rebuilt. Every family has a
/// surname of its own (`names::FAMILY_SURNAMES`), and since each begins with
/// three hundredths of the island's rent, thirty begin with nine tenths of
/// it and no more could be given their share.
pub const MAX_FAMILIES: usize = crate::names::FAMILY_SURNAMES.len();

/// The last year a game may be played to (docs/rules/longrun.md, "A game past
/// 1900"). A game's last year is chosen when it is begun and kept in its save.
pub const LATEST_YEAR: i64 = 2050;

/// The last year of the island's content under these rules: 1900. A game that
/// says nothing else ends there, as every game did before the run to 2050.
pub fn content_last_year(rules: Rules) -> i64 {
    rules.content().end_year
}

/// Whether a game under these rules may be played to the year `to`: from the
/// content's last year to `LATEST_YEAR`. Said as a clause, for a sentence
/// that goes on to say where the year came from.
pub fn last_year_allowed(rules: Rules, to: i64) -> Result<(), String> {
    let first = content_last_year(rules);
    if to < first || to > LATEST_YEAR {
        return Err(format!("a game is played to a year from {first} to {LATEST_YEAR}, not {to}"));
    }
    Ok(())
}

/// Something the player did to the island. Everything that changes the
/// simulation from outside is one of these. The family's orders of layouts 8
/// and earlier (build, buy land, decide, post, stance, seat) went with the
/// family game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Order {
    /// An edit by hand (docs/designs/sandbox.md at v0.6.0), carried out at once in any
    /// month and logged with the month it was made in; a works built or closed
    /// by hand waits for the year's turn and is logged at month 0. The edit is
    /// a field of its own, so a line of the log reads
    /// `{"year":1820,"month":3,"kind":"by_hand","edit":{"what":"people","town":4,"factor":0.5}}`.
    ByHand { edit: crate::edits::Edit },
}

impl Order {
    /// The edit the order carries.
    pub fn edit(&self) -> &crate::edits::Edit {
        match self {
            Order::ByHand { edit } => edit,
        }
    }
}

/// What an order that was carried out did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Done {
    Done,
    /// Given in the middle of a year, a works built or closed by hand waits
    /// for the year's turn, and could be carried out as things stand today.
    Waits,
}

/// Carry out an order. A refused order changes nothing. Its line is the title
/// of the news it leaves (`edits::carry_out`).
pub fn carry_out(sim: &mut Sim, order: &Order) -> Result<Done, String> {
    crate::edits::carry_out(sim, order.edit()).map(|_| Done::Done)
}

/// An order and when it was carried out: the last year played at the time,
/// and how many months of the year after it had been played (none for one
/// carried out at a year's turn).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Given {
    pub year: i64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub month: usize,
    #[serde(flatten)]
    pub order: Order,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// What became of an order that waited for the year's turn.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub order: Order,
    pub result: Result<Done, String>,
}

/// A fingerprint of every number of the rules (the parameters and the
/// content) as they are today, which a save's head keeps (`Head::rules`), so
/// that a mechanism added or retuned since the save shows. It does not see
/// changes to the code; `check` does.
pub fn rules_fingerprint(rules: Rules) -> String {
    let params = rules.params();
    let mut h = Fnv::new();
    h.bytes(serde_json::to_string(&params).unwrap_or_default().as_bytes());
    // the content has no serialised form, but it prints; its one table with
    // no order of its own (the goods by name) is left out
    // tree: with the tree's stages the rules lay over it, so a change to any stage of data/content.toml shows
    let mut content = crate::tree::content(&params, rules.content()).unwrap_or_else(|_| rules.content());
    content.good_index.clear();
    h.bytes(format!("{content:?}").as_bytes());
    h.hex()
}

/// The parameters of a game on island `seed` with `families` great families.
/// A game the viewer begins has none: its land and works belong to landlords
/// and households.
pub fn params(rules: Rules, seed: u64, families: usize) -> Params {
    let mut P = rules.params();
    P.seed = seed;
    P.n_families = families;
    P
}

/// FOR THE TESTS: `params` under the game's rules, for the small content
/// (`params::test_params`, `tree::test_content`).
pub fn small_params(seed: u64, families: usize) -> Params {
    let mut P = params(Rules::Game, seed, families);
    crate::params::small(&mut P);
    P
}

/// The parameters of a game played to the year `to` (`last_year_allowed`).
/// The last year is set in `end_year` only when it is not the content's, so a
/// game to 1900 begun this way has the very parameters `params` gives.
pub fn params_to(rules: Rules, seed: u64, families: usize, to: i64) -> Result<Params, String> {
    last_year_allowed(rules, to)?;
    let mut P = params(rules, seed, families);
    if to != content_last_year(rules) {
        P.end_year = Some(to);
    }
    Ok(P)
}

/// The parameters a game is begun on (`Game::begin_with`), and the start's
/// switches as it was begun with them: the rules to the year `to`, the start,
/// its switches and the island's settings.
#[allow(clippy::too_many_arguments)]
fn params_on(rules: Rules, seed: u64, families: usize, to: i64, landfall: bool, switches: Switches, island: &crate::island::Island) -> Result<(Params, Switches), String> {
    let mut P = params_to(rules, seed, families, to)?;
    if landfall {
        crate::landfall::landfall(&mut P);
    }
    let begun = switches.for_start(landfall)?;
    island.set(&mut P)?;
    Ok((P, begun))
}

/// A game being played: the simulation, and every order carried out so far.
#[derive(Clone, Debug)]
pub struct Game {
    pub sim: Sim,
    /// The rules it is played under: the game's.
    pub rules: Rules,
    pub orders: Vec<Given>,
    /// When the game began, in seconds since 1970. It tells one game on an
    /// island from another, so a new game does not write over an old one unseen.
    pub started: u64,
    /// Months of the year in progress (`sim.year`) that have been played, 0 to
    /// 11: none at a year's turn.
    pub month: usize,
    /// Works built or closed by hand since the year's first month was played,
    /// in the order they were given. They wait for the year's turn.
    pub waiting: Vec<Order>,
    /// What became of the orders carried out at the last turn, until `turn`
    /// hands it over.
    outcomes: Vec<Outcome>,
    /// The start's two switches, where the game was begun with either set
    /// otherwise than its start sets it (`Game::begin`); kept in its save.
    pub begun: Switches,
}

/// The start's switches a game was begun with, which its save's head keeps
/// (`Head::switches`). Only the start's own are played: a game asked for with
/// other opening rules is refused (`for_start`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Switches {
    pub settlers: Option<bool>,
    pub ideas_by_sea: Option<bool>,
    /// Recognise a retired ruleset in metadata without applying it.
    pub experimental: bool,
}

impl Switches {
    /// Both as the start has them, and the game's rules.
    pub fn plain(&self) -> bool {
        self.settlers.is_none() && self.ideas_by_sea.is_none() && !self.experimental
    }

    /// A ship can bring people to Landfall. Neither start imports ideas.
    fn for_start(self, landfall: bool) -> Result<Self, String> {
        if self.experimental || self.ideas_by_sea == Some(true) || self.settlers.is_some_and(|on| on != landfall) {
            return Err("this game uses different opening rules".into());
        }
        Ok(Self::default())
    }
}

impl Game {
    /// A new game under the game's rules, before its first year.
    pub fn new(seed: u64, families: usize, started: u64) -> Game {
        Game::under(Rules::Game, seed, families, started)
    }

    /// A new game under these rules.
    pub fn under(rules: Rules, seed: u64, families: usize, started: u64) -> Game {
        Game { sim: sim::start(&params(rules, seed, families), rules.content()), rules, orders: Vec::new(), started, month: 0, waiting: Vec::new(), outcomes: Vec::new(), begun: Switches::default() }
    }

    /// A new game under these rules, played to the year `to` (1900 to 2050;
    /// past 1900 only under rules with the long run on: `last_year_allowed`).
    /// Its save's head says the year (`Head::to`).
    pub fn under_to(rules: Rules, seed: u64, families: usize, started: u64, to: i64) -> Result<Game, String> {
        let P = params_to(rules, seed, families, to)?;
        Ok(Game { sim: sim::try_start(&P, rules.content())?, rules, orders: Vec::new(), started, month: 0, waiting: Vec::new(), outcomes: Vec::new(), begun: Switches::default() })
    }

    /// A new game begun at landfall, one town in a corner with the rules that
    /// come with it (docs/rules/landfall.md), played to the year `to` (as
    /// `under_to`). The viewer's `--landfall`.
    pub fn landfall_to(rules: Rules, seed: u64, families: usize, started: u64, to: i64) -> Result<Game, String> {
        Game::begin(rules, seed, families, started, to, true, Switches::default())
    }

    /// A new game played to the year `to`, from landfall or the settled
    /// island (`landfall`), with the start's two switches as `switches` asks
    /// (`Switches::set`). With both the start's own it is `under_to` or
    /// `landfall_to`, to the bit; the viewer begins every new game with it. The land is a piece of a globe:
    /// there is no other to ask for.
    pub fn begin(rules: Rules, seed: u64, families: usize, started: u64, to: i64, landfall: bool, switches: Switches) -> Result<Game, String> {
        Game::begin_with(rules, seed, families, started, to, landfall, switches, &crate::island::Island::default())
    }

    /// `begin`, on an island made with the island's settings `island`
    /// (island.rs), laid on the rules after the start and its switches; with
    /// none set it is `begin` to the bit. A save's head says the settings
    /// (`Head::settings`). Refused, in
    /// the settings' own words, where a setting is out of its range or does
    /// not apply (the island maker's own on a piece of a globe, the towns at
    /// landfall, settings that say another land).
    #[allow(clippy::too_many_arguments)]
    pub fn begin_with(rules: Rules, seed: u64, families: usize, started: u64, to: i64, landfall: bool, switches: Switches, island: &crate::island::Island) -> Result<Game, String> {
        let (P, begun) = params_on(rules, seed, families, to, landfall, switches, island)?;
        Ok(Game { sim: sim::try_start(&P, rules.content())?, rules, orders: Vec::new(), started, month: 0, waiting: Vec::new(), outcomes: Vec::new(), begun })
    }

    /// FOR THE TESTS: a game on the tests' land (`params::test_land`, which
    /// says why it is there) and the small content (`tree::test_content`), as
    /// `begin_with` begins one on the game's land. A test of a rule's own
    /// mechanism that needs a game, with its turns and its orders, stands
    /// here. Nothing a player runs calls it. Its save is written and opened as
    /// any other (`write_file`, `open_file`).
    #[allow(clippy::too_many_arguments)]
    pub fn on_test_land(rules: Rules, seed: u64, families: usize, started: u64, to: i64, landfall: bool, switches: Switches, island: &crate::island::Island) -> Result<Game, String> {
        let mut P = params_to(rules, seed, families, to)?;
        crate::params::small(&mut P);
        crate::params::test_land_on(&mut P);
        if landfall {
            crate::landfall::landfall(&mut P);
        }
        let begun = switches.for_start(landfall)?;
        island.set(&mut P)?;
        Ok(Game { sim: sim::try_start(&P, crate::tree::test_content())?, rules, orders: Vec::new(), started, month: 0, waiting: Vec::new(), outcomes: Vec::new(), begun })
    }

    /// FOR THE TESTS: a new game under the game's rules on the tests' land
    /// and the small content (`on_test_land`), to 1900: what a test of one
    /// mechanism plays where a player's game would be `Game::new`.
    pub fn small(seed: u64, families: usize, started: u64) -> Game {
        Game::small_to(seed, families, started, 1900).expect("a game on the tests' land begins")
    }

    /// FOR THE TESTS: `small`, played to the year `to`.
    pub fn small_to(seed: u64, families: usize, started: u64, to: i64) -> Result<Game, String> {
        Game::on_test_land(Rules::Game, seed, families, started, to, false, Switches::default(), &crate::island::Island::default())
    }

    /// The island's settings the game was made with (island.rs): None where a
    /// setting is as the island comes. They are fixed at the start (no edit
    /// by hand may set the land, the people of 1750 or the first towns:
    /// `params::Rule::AT_START`), so the game's parameters say them still.
    pub fn island(&self) -> crate::island::Island {
        crate::island::Island::read(&self.sim.params)
    }

    /// Whether the game began at landfall (docs/rules/landfall.md).
    pub fn at_landfall(&self) -> bool {
        self.sim.params.start.landfall
    }

    /// The last year the game is played to: the content's (1900) unless it was
    /// begun with another (`under_to`).
    pub fn to(&self) -> i64 {
        self.sim.end_year
    }

    /// Whether the game stands on land the land's rule made: every game,
    /// since a game's land is a piece of a planet (its save's head says which
    /// model of it, `Head::land_model`).
    pub fn on_land(&self) -> bool {
        true
    }

    /// The last year played (the year before the first, if none has been).
    pub fn last_year(&self) -> i64 {
        self.sim.year - 1
    }

    /// Whether every year has been played.
    pub fn over(&self) -> bool {
        self.sim.year > self.sim.end_year
    }

    /// Whether the game stands at a year's turn: no month of the next year
    /// has been played, so an order given now is carried out at once.
    pub fn at_turn(&self) -> bool {
        self.month == 0
    }

    /// Play the next month. After December the year ends: the books are
    /// closed, and this says true. The works that waited are carried out by
    /// `turn`, which a caller that wants to see the year as it ended calls
    /// afterwards (the next `month` or `give` does it otherwise).
    pub fn month(&mut self) -> Result<bool, String> {
        self.settle();
        self.play_month()?;
        if self.month < 12 {
            return Ok(false);
        }
        self.close_year();
        Ok(true)
    }

    /// One month of the simulation and nothing else.
    fn play_month(&mut self) -> Result<(), String> {
        sim::run_month(&mut self.sim, self.month)?;
        self.month += 1;
        Ok(())
    }

    /// The year's end, when its twelve months have been played.
    fn close_year(&mut self) {
        sim::end_year(&mut self.sim);
        self.month = 0;
    }

    /// Carry out an order that waited, and write it in the log if it was.
    fn carry(&mut self, order: Order) {
        let result = carry_out(&mut self.sim, &order);
        if result.is_ok() {
            self.orders.push(Given { year: self.last_year(), month: self.month, order: order.clone() });
        }
        self.outcomes.push(Outcome { order, result });
    }

    /// At a year's turn, whatever still waits is carried out.
    fn settle(&mut self) {
        if self.month == 0 {
            for order in std::mem::take(&mut self.waiting) {
                self.carry(order);
            }
        }
    }

    /// At a year's turn: carry out the works that waited for it, and say what
    /// became of each, in the order they were carried out.
    pub fn turn(&mut self) -> Vec<Outcome> {
        self.settle();
        std::mem::take(&mut self.outcomes)
    }

    /// Play on to the next year's turn (the whole year, from a turn). As
    /// `month` does, it leaves the works that waited to `turn`.
    pub fn year(&mut self) -> Result<(), String> {
        while !self.month()? {}
        Ok(())
    }

    /// Give an order. An edit by hand is carried out at once in any month,
    /// after whatever waited for a turn it is given at, and logged with the
    /// months played so far. An edit of the kind that waits (`Edit::at_turn`: a works
    /// built or closed) is carried out at once only at a turn: given in the
    /// middle of a year it is checked on the run itself (`edits::check`, which
    /// only reads) and waits, to be carried out at the next turn after the
    /// orders given before it, and logged at month 0. A refused order is not
    /// kept, and changes nothing.
    pub fn give(&mut self, order: Order) -> Result<Done, String> {
        if self.month == 0 || !order.edit().at_turn() {
            self.settle();
            let done = carry_out(&mut self.sim, &order)?;
            self.orders.push(Given { year: self.last_year(), month: self.month, order });
            return Ok(done);
        }
        crate::edits::check(&self.sim, order.edit())?;
        self.waiting.push(order);
        Ok(Done::Waits)
    }

    /// Take back the `i`-th of the orders that wait.
    pub fn cancel(&mut self, i: usize) -> Result<Order, String> {
        if i >= self.waiting.len() {
            return Err(format!("there is no waiting order {i}"));
        }
        Ok(self.waiting.remove(i))
    }
}

/// A fingerprint of a run so far: every month of every series, every family's
/// cash and seat, and who owns each cell and each works. Two runs with the
/// same fingerprint have had the same history, to the last digit. (The books'
/// own series are left out, `accounts::own_series`: they are worked out from
/// the history and are no part of it, so a run with the books and the same
/// run without them have the same history.) A save's head keeps it (`Head::check`).
pub fn check(sim: &Sim) -> String {
    let st = &sim.st;
    let mut h = Fnv::new();
    h.word(sim.year as u64);
    for (name, series) in st.series.names.iter().zip(&st.series.data) {
        if crate::accounts::own_series(name) {
            continue;
        }
        for v in &series[..sim.t.min(series.len())] {
            // every NaN counts as the same one
            h.word(if v.is_nan() { u64::MAX } else { v.to_bits() });
        }
    }
    for f in &st.families {
        h.word(f.cash.to_bits());
        h.word(f.seat as u64);
        h.word(f.members.len() as u64);
        h.word(f.decisions.len() as u64);
    }
    for &o in &st.cell_owner {
        h.word(o as u64);
    }
    for &o in &st.f_owner[..st.F_count.min(st.f_owner.len())] {
        h.word(o as u64);
    }
    h.hex()
}

/// FNV-1a, 64 bits: small, and the same on every machine.
struct Fnv(u64);

impl Fnv {
    fn new() -> Fnv {
        Fnv(0xcbf2_9ce4_8422_2325)
    }

    fn bytes(&mut self, b: &[u8]) {
        for &x in b {
            self.0 = (self.0 ^ x as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    fn word(&mut self, w: u64) {
        self.bytes(&w.to_le_bytes());
    }

    fn hex(&self) -> String {
        format!("{:016x}", self.0)
    }
}

/// Seconds since 1970 as a date and time of day, UTC ("2026-11-11 03:12 UTC").
pub fn utc(secs: u64) -> String {
    let (days, rest) = ((secs / 86_400) as i64, secs % 86_400);
    // days to a civil date (Howard Hinnant's algorithm)
    let z = days + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02} UTC", rest / 3_600, rest % 3_600 / 60)
}

// ---------------------------------------------------------------- kept in a saved game (state_file.rs)

use crate::state_file::{keep, keep_enum, keep_json};
keep!(Game { sim, rules, orders, started, month, waiting, outcomes, begun });
keep_enum!(Rules { Game });
keep_json!(Given, Order);
keep!(Outcome { order, result });
keep_enum!(Done { Done, Waits });
keep!(Switches { settlers, ideas_by_sea, experimental });

/// The head of a save of `game` written at `now` (seconds since 1970): what the
/// Load page lists (state_file.rs, `Head`).
pub fn head(game: &Game, name: &str, auto: bool, now: u64) -> crate::state_file::Head {
    let P = &game.sim.params;
    let region = match (P.land.globe.lat, P.land.globe.lon) {
        (Some(lat), Some(lon)) => format!("{:.0}\u{b0}{} {:.0}\u{b0}{}", lat.abs(), if lat < 0.0 { "S" } else { "N" }, lon.abs(), if lon < 0.0 { "W" } else { "E" }),
        _ => "where the planet puts it".to_string(),
    };
    crate::state_file::Head {
        version: env!("CARGO_PKG_VERSION").to_string(),
        name: name.to_string(),
        saved: utc(now),
        written: now,
        planet: P.seed,
        settings: game.island(),
        land_model: P.land.globe.model(),
        region,
        start: if game.at_landfall() { "landfall" } else { "settled" }.to_string(),
        year: game.last_year(),
        month: game.month,
        to: game.to(),
        people: game.sim.st.pop.iter().sum::<f64>().max(0.0).round() as u64,
        started: game.started,
        edits: game.orders.len() + game.waiting.len(),
        orders: game.orders.len(),
        mark: mark_words(*order_marks(&game.orders).last().expect("the mark of no orders")),
        shape: mark_words(shape()),
        check: check(&game.sim),
        rules: rules_fingerprint(game.rules),
        auto,
        settlers: game.begun.settlers,
        ideas_by_sea: game.begun.ideas_by_sea,
        experimental: game.begun.experimental,
    }
}

impl crate::state_file::Head {
    /// The switches the game was begun with, as its head keeps them.
    pub fn switches(&self) -> Switches {
        Switches { settlers: self.settlers, ideas_by_sea: self.ideas_by_sea, experimental: self.experimental }
    }
}

/// The marks of a list of orders, each of the list as far as it: the first
/// of no orders, the last of them all. Two lists of which one begins with
/// the other have the same mark that far (FNV-1a, chained over each order as
/// JSON).
pub fn order_marks(orders: &[Given]) -> Vec<u64> {
    let mut marks = Vec::with_capacity(orders.len() + 1);
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    marks.push(h);
    for given in orders {
        for b in serde_json::to_string(given).unwrap_or_default().bytes().chain([b'\n']) {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        marks.push(h);
    }
    marks
}

/// The fingerprint of what a game is kept as (`state_file::fingerprint`),
/// worked out once.
pub fn shape() -> u64 {
    static SHAPE: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *SHAPE.get_or_init(crate::state_file::fingerprint::<Game>)
}

/// A mark as a save's head writes it (`Head::mark`).
pub fn mark_words(mark: u64) -> String {
    format!("{mark:016x}")
}

/// A save of `game` as the bytes of its file, with its head, and the blocks
/// written, to copy from the next time (state_file.rs).
pub fn file_of(game: &Game, name: &str, auto: bool, png: Option<&[u8]>, now: u64, last: &crate::state_file::Packed) -> (crate::state_file::Head, Vec<u8>, crate::state_file::Packed) {
    let head = head(game, name, auto, now);
    let (blocks, _) = crate::state_file::pack_value(game, last);
    let bytes = crate::state_file::file_bytes(&head, png, &blocks);
    (head, bytes, crate::state_file::Packed::of(&blocks))
}

/// The parameters of the game a save's head says, without opening it: what
/// the Load page asks to know whether the planet it stands on is kept yet
/// (`globeland::cached` of the seed and `land.globe`).
pub fn head_params(head: &crate::state_file::Head) -> Result<Params, String> {
    let mut P = params_to(Rules::Game, head.planet, 0, head.to)?;
    if head.start == "landfall" {
        crate::landfall::landfall(&mut P);
    }
    head.settings.set(&mut P)?;
    P.land.globe.set_model(head.land_model)?;
    Ok(P)
}

/// Write `game` to `path` as a save named `name`, with the picture `png` if
/// there is one, copying from `last` the blocks it already holds (state_file.rs).
/// Says the blocks written, to copy from the next time.
pub fn write_file(path: &std::path::Path, game: &Game, name: &str, auto: bool, png: Option<&[u8]>, now: u64, last: &crate::state_file::Packed) -> Result<crate::state_file::Packed, String> {
    crate::state_file::write(path, &head(game, name, auto, now), png, game, last)
}

/// Open the save at `path`: its head, and the game as it was left, in the
/// month it was left (state_file.rs). Nothing is played.
pub fn open_file(path: &std::path::Path) -> Result<(crate::state_file::Head, Game, crate::state_file::Packed), String> {
    let (head, _png, game, packed) = crate::state_file::read::<Game>(path)?;
    Ok((head, game, packed))
}
