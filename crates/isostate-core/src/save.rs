//! Saved games, as a log of edits by hand.
//!
//! The state of a run cannot be written out as it stands (`State`, the random
//! streams and the observer have no serialised form), but a run is decided by
//! its seed, its rules and the edits the player made. So a save holds those
//! and nothing else, and loading plays the months again, carrying each edit
//! out at the point it was first carried out.
//!
//! A game is played a month at a time (`Game::month`), and the player may make
//! an edit in any month. Most are carried out at once; a works built or closed
//! by hand (`Edit::at_turn`) waits for the year's turn (`Game::waiting`).
//!
//! ```no_run
//! use isostate_core::save::{self, Game, Order};
//! use isostate_core::edits::Edit;
//! let mut g = Game::new(7, 0, 0);
//! g.year().unwrap();
//! let _ = g.give(Order::ByHand { edit: Edit::People { town: 0, factor: 1.1 } });
//! let text = g.save(0).to_text();
//! let again = save::load(&save::Save::from_text(&text).unwrap(), |_| {}).unwrap();
//! assert!(!again.drifted && again.refused.is_empty());
//! ```
//!
//! A save is only as good as the rules it was made under: when the simulation
//! has changed since, the years play out differently. Orders it now refuses
//! are skipped and counted (`Loaded::refused`), and `Loaded::drifted` says
//! whether the island stands as the save says it stood.

use serde::{Deserialize, Serialize};

use crate::params::{Params, Rules};
use crate::sim::{self, Sim};

/// Layout 9: a game has no great families of its own and its log holds
/// edits by hand only. Older saves can still be listed, but they are not
/// played: their orders name goods, methods and towns from a different world,
/// or a family's orders that the game no longer takes.
pub const FORMAT: u32 = 9;

/// The viewer uses this after the file's name and "was".
pub const EARLIER_WORLD: &str = "made for an earlier world. Use Isostate 0.6.0 to play public saves";

/// Why a save of layout 7 or 8 is not played: those were written only by
/// development builds before 0.7.0. After the file's name and "was".
pub const EARLIER_BUILD: &str = "made by an earlier development build, and this version does not open it";

/// The first layout written only by development builds (0.6.0 writes layout 6).
const FIRST_DEVELOPMENT_LAYOUT: u32 = 7;

/// Why a save of another land is not played, as a clause after "it was" or a
/// file's name: the game's one sentence for it, on the terminal and on the
/// start page.
pub const EARLIER_LAND: &str = "made by an earlier version on a land this version no longer makes";

/// The most great families a game may have. A game the viewer begins has
/// none (the family game waits until after 1.0); the core's families stay
/// for the tests until incomes and ownership are rebuilt. Every family has a
/// surname of its own (`names::FAMILY_SURNAMES`), and since each begins with
/// three hundredths of the island's rent, thirty begin with nine tenths of
/// it and no more could be given their share.
pub const MAX_FAMILIES: usize = crate::names::FAMILY_SURNAMES.len();

/// Whether a game may have this many great families: none up to
/// `MAX_FAMILIES`. Said as a clause, for a sentence that goes on to say where
/// the number came from.
pub fn families_allowed(n: usize) -> Result<(), String> {
    if n <= MAX_FAMILIES {
        Ok(())
    } else {
        Err(format!("a game has from 0 to {MAX_FAMILIES} families, not {n}"))
    }
}

/// The last year a game may be played to (docs/rules/longrun.md, "A game past
/// 1900"). A game's last year is chosen when it is begun and kept in its save.
pub const LATEST_YEAR: i64 = 2050;

/// The last year of the island's content under these rules: 1900. A game that
/// says nothing else ends there, as every game did before the run to 2050.
pub fn content_last_year(rules: Rules) -> i64 {
    rules.content().end_year
}

/// Whether a game under these rules may be played to the year `to`: from the
/// content's last year to `LATEST_YEAR`. Said as a clause, as
/// `families_allowed` is.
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

/// Which rules a game is played under, as a save names them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RulesId {
    /// "game" (`params::Rules`; "port" in a save from before 3 December 2026).
    pub name: String,
    /// A fingerprint of every number of the rules (the parameters and the
    /// content), so a mechanism added or retuned since the save shows. It does
    /// not see changes to the code; `Save::check` does.
    pub fingerprint: String,
    /// Required for the combined game. Older files may omit it.
    #[serde(default, skip_serializing_if = "crate::params::is_default")]
    pub market_news: bool,
}

/// The rules as a save names them, with their numbers as they are today.
pub fn rules_id(rules: Rules) -> RulesId {
    let params = rules.params();
    let mut h = Fnv::new();
    h.bytes(serde_json::to_string(&params).unwrap_or_default().as_bytes());
    // the content has no serialised form, but it prints; its one table with
    // no order of its own (the goods by name) is left out
    // tree: with the tree's stages the rules lay over it, so a change to any stage of data/content.toml shows
    let mut content = crate::tree::content(&params, rules.content()).unwrap_or_else(|_| rules.content());
    content.good_index.clear();
    h.bytes(format!("{content:?}").as_bytes());
    RulesId { name: rules.as_str().to_string(), fingerprint: h.hex(), market_news: params.market_news.enabled }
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

/// The parameters a game is begun on (`Game::begin_on`), and the start's
/// switches as it was begun with them: the rules to the year `to`, the start,
/// its switches and the island's settings. A save is checked before either
/// replay or the start page's planet preparation (`Save::params`).
#[allow(clippy::too_many_arguments)]
fn params_on(rules: Rules, seed: u64, families: usize, to: i64, landfall: bool, switches: Switches, island: &crate::island::Island, saved: Option<&Save>) -> Result<(Params, Switches), String> {
    if let Some(save) = saved {
        save.sound()?;
        if let Some(why) = save.refused() {
            return Err(why.to_string());
        }
    }
    let mut P = params_to(rules, seed, families, to)?;
    if landfall {
        crate::landfall::landfall(&mut P);
    }
    let begun = switches.for_start(landfall)?;
    island.set(&mut P)?;
    if let Some(save) = saved {
        P.land.globe.set_model(save.model())?;
    }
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

/// Older files can describe a start with different rules. Keep the
/// fields for the inventory and refuse incompatible games before replay.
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
    /// Its save keeps the year (`Save::to`), and loading plays it to the same.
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
    /// `landfall_to`, to the bit; it is how a save is played again, and the
    /// viewer begins every new game with it. The land is a piece of a globe:
    /// there is no other to ask for.
    pub fn begin(rules: Rules, seed: u64, families: usize, started: u64, to: i64, landfall: bool, switches: Switches) -> Result<Game, String> {
        Game::begin_with(rules, seed, families, started, to, landfall, switches, &crate::island::Island::default())
    }

    /// `begin`, on an island made with the island's settings `island`
    /// (island.rs), laid on the rules after the start and its switches; with
    /// none set it is `begin` to the bit. A save keeps the settings
    /// (`Save::island`) and is played again on the same island. Refused, in
    /// the settings' own words, where a setting is out of its range or does
    /// not apply (the island maker's own on a piece of a globe, the towns at
    /// landfall, settings that say another land).
    #[allow(clippy::too_many_arguments)]
    pub fn begin_with(rules: Rules, seed: u64, families: usize, started: u64, to: i64, landfall: bool, switches: Switches, island: &crate::island::Island) -> Result<Game, String> {
        Game::begin_on(rules, seed, families, started, to, landfall, switches, island, None)
    }

    /// Replay a current game on its own land, or begin a new one.
    #[allow(clippy::too_many_arguments)]
    fn begin_on(rules: Rules, seed: u64, families: usize, started: u64, to: i64, landfall: bool, switches: Switches, island: &crate::island::Island, saved: Option<&Save>) -> Result<Game, String> {
        let (P, begun) = params_on(rules, seed, families, to, landfall, switches, island, saved)?;
        Ok(Game { sim: sim::try_start(&P, rules.content())?, rules, orders: Vec::new(), started, month: 0, waiting: Vec::new(), outcomes: Vec::new(), begun })
    }

    /// FOR THE TESTS: a game on the tests' land (`params::test_land`, which
    /// says why it is there) and the small content (`tree::test_content`), as
    /// `begin_with` begins one on the game's land. A test of a rule's own
    /// mechanism that needs a game, with its turns and its orders, stands
    /// here. Nothing a player runs calls it, and `load` refuses a save of such
    /// a game: a test that must save one and go on with it asks
    /// `load_on_test_land`.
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
    /// mechanism plays where a player's game would be `Game::new`. Its save
    /// is opened with `load_on_test_land`.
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
    /// since a game's land is a piece of a planet (a save says it, `Save::land`).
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
    /// months played so far, so that `load` carries it out again before the
    /// same month. An edit of the kind that waits (`Edit::at_turn`: a works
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

    /// The game as a save, written at `now` (seconds since 1970).
    pub fn save(&self, now: u64) -> Save {
        Save {
            format: FORMAT,
            version: env!("CARGO_PKG_VERSION").to_string(),
            rules: RulesId { market_news: self.sim.params.market_news.enabled, ..rules_id(self.rules) },
            seed: self.sim.params.seed,
            families: self.sim.params.n_families,
            started: self.started,
            saved: utc(now),
            year: self.last_year(),
            month: self.month,
            check: check(&self.sim),
            land: self.on_land(),
            landfall: self.sim.params.start.landfall,
            settlers: self.begun.settlers,
            ideas_by_sea: self.begun.ideas_by_sea,
            experimental: self.begun.experimental,
            island: self.island(),
            lowland: None,
            // (none on the tests' land, which `load` refuses for it: `load_on_test_land`)
            land_model: (self.sim.params.land.globe.frozen.is_none()).then_some(self.sim.params.land.globe.model()),
            to: (self.to() != content_last_year(self.rules)).then_some(self.to()),
            orders: self.orders.clone(),
            waiting: self.waiting.clone(),
        }
    }
}

/// A saved game, as it is written to a file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Save {
    pub format: u32,
    /// The version of this crate that wrote it.
    pub version: String,
    pub rules: RulesId,
    pub seed: u64,
    pub families: usize,
    pub started: u64,
    /// When it was written, for whoever opens the file.
    #[serde(default)]
    pub saved: String,
    /// The last year played.
    pub year: i64,
    /// Months of the year after it that had been played, 0 to 11 (layout 2).
    #[serde(default)]
    pub month: usize,
    /// A fingerprint of the island as it stood (`check`).
    #[serde(default)]
    pub check: String,
    /// Whether the land's rule is on (docs/rules/land.md): `"land": true` in
    /// every save a game writes, since a game's land is a piece of a globe.
    /// A save that says `"land": false`, or has no such line (layouts 1 and
    /// 2), stood on the first model's island, which went with 0.3.0, and is
    /// not played (`Save::refused`).
    #[serde(default)]
    pub land: bool,
    /// Whether the game began at landfall, one town in a corner, and not on the
    /// settled island (docs/rules/landfall.md); it is played again from the
    /// same start. Left out of the file for the settled island, so a save of
    /// it is written as it always was.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub landfall: bool,
    /// Settlers by ship (`immigration.enabled`) as the game began, where it
    /// began otherwise than its start has them (`Switches`): `false` for a
    /// colony begun with no ships. Left out of the file otherwise, so every
    /// save made before it, and every save of a start as it comes, is written
    /// and played as it always was. A switch thrown later is in the orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settlers: Option<bool>,
    /// Ideas by sea as the game began, as `settlers` is: a rule since gone,
    /// kept so that an old save that names it reads, and is refused when it
    /// says it was on (`Switches::for_start`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ideas_by_sea: Option<bool>,
    /// Earlier files and the tests can name experimental starts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub experimental: bool,
    /// The island's settings the game was made with (island.rs), those that
    /// are not as the island comes: `"island": {"rain": 600.0, "coal": 2.0}`.
    /// Left out of the file when there are none, so every save made before
    /// them, and every save of an island as it comes, is written and played as
    /// it always was.
    #[serde(default, skip_serializing_if = "crate::island::Island::plain")]
    pub island: crate::island::Island,
    /// Whether the planet the game stood on has the lowland
    /// (`GlobeParams::arcshore`; docs/designs/globe.md at the tag v0.6.0, "The lowland made the
    /// game's"): `"lowland": true` in every save of a game on a piece of a
    /// globe in layout 5. A save of an earlier layout says nothing of it,
    /// and one of a later layout says the land's model in its place
    /// (`model` says what it stood on).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lowland: Option<bool>,
    /// The land's model the game stood on (`GlobeParams::model`): 1 the
    /// planet before the lowland, 2 the lowland, 3 the lowland with the
    /// margins' shortening. Written in every save of a game on a piece of a
    /// globe since layout 6 (`"land_model": 3`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub land_model: Option<u32>,
    /// The last year the game is played to, when it is not the content's
    /// (`Game::under_to`; docs/rules/longrun.md, "A game past 1900"). Left
    /// out of the file otherwise, so a game to 1900 is written as it always
    /// was, and a save that does not say is a game to 1900.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<i64>,
    pub orders: Vec<Given>,
    /// Works built or closed by hand since the year's turn, waiting for the
    /// next (layout 2).
    #[serde(default)]
    pub waiting: Vec<Order>,
}

impl Save {
    /// JSON with a line for each field and a line for each order.
    pub fn to_text(&self) -> String {
        let value = serde_json::to_value(self).expect("a save is plain data");
        let fields = value.as_object().expect("a save is a JSON object");
        let mut out = String::from("{\n");
        for (i, (key, v)) in fields.iter().enumerate() {
            out.push_str(&format!("  {}: ", serde_json::Value::String(key.clone())));
            match v.as_array() {
                Some(orders) if key == "orders" && !orders.is_empty() => {
                    out.push('[');
                    for (j, o) in orders.iter().enumerate() {
                        out.push_str(if j == 0 { "\n    " } else { ",\n    " });
                        out.push_str(&o.to_string());
                    }
                    out.push_str("\n  ]");
                }
                _ => out.push_str(&v.to_string()),
            }
            out.push_str(if i + 1 < fields.len() { ",\n" } else { "\n" });
        }
        out.push_str("}\n");
        out
    }

    /// Read the metadata of earlier games for the list of saves. Neither
    /// replay nor planet preparation may use them as a new game's inputs.
    pub fn refused(&self) -> Option<&'static str> {
        let globe = self.island.globe.unwrap_or(self.format >= 4);
        if !self.land || !globe {
            return Some(EARLIER_LAND);
        }
        if self.format >= FIRST_DEVELOPMENT_LAYOUT && self.format < FORMAT {
            return Some(EARLIER_BUILD);
        }
        if self.format < FORMAT {
            return Some(EARLIER_WORLD);
        }
        if self.land_model.is_none() || self.rules.name != Rules::Game.as_str() || self.switches().for_start(self.landfall).is_err() {
            return Some("made with a different land or set of opening rules");
        }
        None
    }

    pub fn from_text(text: &str) -> Result<Save, String> {
        // the layout is asked for first, so a later one is refused by name and not by a missing field
        let value: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("not a saved game: {e}"))?;
        match value.get("format").and_then(|f| f.as_u64()) {
            None => return Err("not a saved game: it does not say which layout it is in".to_string()),
            Some(f) if f > FORMAT as u64 => {
                return Err(format!("saved by a later version of the game (layout {f}; this one reads up to {FORMAT})"));
            }
            Some(_) => {}
        }
        // an earlier layout is listed and never played (`refused`): its orders
        // may be a family's, which this version no longer reads, so they are
        // left out of what is read
        let mut value = value;
        if value.get("format").and_then(|f| f.as_u64()).is_some_and(|f| f < FORMAT as u64) {
            if let Some(fields) = value.as_object_mut() {
                fields.insert("orders".to_string(), serde_json::Value::Array(Vec::new()));
                fields.insert("waiting".to_string(), serde_json::Value::Array(Vec::new()));
            }
        }
        let save: Save = serde_json::from_value(value).map_err(|e| format!("not a saved game: {e}"))?;
        save.sound()?;
        Ok(save)
    }

    /// Whether the file says only what a game could have written: a number of
    /// great families a game may have, a year among the island's years, a month
    /// that is a month. A file that says otherwise was not written by the
    /// game, or was changed afterwards, and it is refused before anything is
    /// played: a save doctored to the year 5000 was once taken at its word.
    /// (An order that names a square off the map, a town that is not there or
    /// a method nobody knows is another matter: the simulation refuses it
    /// when it comes to it, and the rest of the game is played.)
    pub fn sound(&self) -> Result<(), String> {
        if self.format == 0 {
            return Err("not a saved game the game wrote: it says it is in layout 0, and the first layout was 1".to_string());
        }
        if self.format > FORMAT {
            return Err(format!("saved by a later version of the game (layout {}; this one reads up to {FORMAT})", self.format));
        }
        if self.format == FORMAT && !self.rules.market_news {
            return Err(format!("not a saved game the game wrote: layout {FORMAT} requires monthly market news (rules.market_news)"));
        }
        if let Err(why) = families_allowed(self.families) {
            return Err(format!("not a saved game the game wrote: it names {} families, and {why}", self.families));
        }
        let C = self.played_under().content();
        // the year it is played to is its own (a game past 1900), or the content's
        if let Some(to) = self.to {
            if let Err(why) = last_year_allowed(self.played_under(), to) {
                return Err(format!("not a saved game the game wrote: it says it is played to {to}, and {why}"));
            }
        }
        let last = self.to.unwrap_or(C.end_year);
        // (a game saved before its first year was played says the year before the first)
        if self.year < C.start_year - 1 || self.year > last {
            return Err(format!(
                "not a saved game the game wrote: it says the game had reached the year {}, and the game's years are {} to {}",
                self.year, C.start_year, last
            ));
        }
        if self.month > 11 {
            return Err(format!("not a saved game the game wrote: it says {} months of a year had been played, and a save is made before the twelfth", self.month));
        }
        // (twelve was word to a family, carried out after December, in layouts before 9)
        if let Some(given) = self.orders.iter().find(|g| g.month > 12) {
            return Err(format!("not a saved game the game wrote: it has an order dated {} months into {}, and a year has twelve", given.month, given.year + 1));
        }
        Ok(())
    }

    /// Whether the game stood on a planet with the lowland, and is played
    /// again on one: as the save says (layout 5 on), else as it was begun.
    /// Until 14 December 2026 the lowland was the experimental rules' alone
    /// (`experimental::SET` held it from 11 December), so a save of an
    /// earlier layout stood on it only if it was begun under them; every
    /// other stood on the planet without it, which its orders' squares name.
    pub fn on_lowland(&self) -> bool {
        self.model() >= 2
    }

    /// The land's model the game stood on, and is played again on
    /// (`GlobeParams::model`): as the save says (layout 6 on); else 2 where
    /// it stood on the lowland (`lowland`, layout 5, or `experimental`
    /// before it) and 1 where it did not.
    pub fn model(&self) -> u32 {
        self.land_model.unwrap_or_else(|| if self.lowland.unwrap_or(self.experimental) { 2 } else { 1 })
    }

    /// The start's switches as the game was begun with them.
    pub fn switches(&self) -> Switches {
        Switches { settlers: self.settlers, ideas_by_sea: self.ideas_by_sea, experimental: self.experimental }
    }

    /// The parameters the game is played again under (`load`), without
    /// playing a year: what a list of saved games asks to know whether the
    /// planet it stands on is kept yet (`globeland::cached` of the seed and
    /// `land.globe`), and the start page to make that planet before the game
    /// is gone on with.
    pub fn params(&self) -> Result<Params, String> {
        Ok(params_on(self.played_under(), self.seed, self.families, self.last_year_of_game(), self.landfall, self.switches(), &self.island, Some(self))?.0)
    }

    /// Whether the game stood on a planet that this version makes anew, with
    /// other ground, other towns and other names: one saved by a version
    /// before the planets' present format (`globeland::made_anew`). A save of
    /// 0.4 is one: from 0.5.0 every planet is new ground.
    pub fn planet_anew(&self) -> bool {
        self.refused().is_none() && crate::globeland::made_anew(&self.version)
    }

    /// Whether a new game begun on the same planet number, with the game's
    /// land as it is now, stands on the land this one is played again on: not
    /// where the planet is made anew (`planet_anew`), nor where the save
    /// stood on another land's model than a new game's (`model`: without the
    /// lowland that a new game has, say). What the card of a game gone on with says of a new game
    /// that takes its place rests on this.
    pub fn same_land_anew(&self) -> bool {
        self.refused().is_none() && !self.planet_anew() && params(self.played_under(), self.seed, self.families).land.globe.model() == self.model()
    }

    /// The last year the game is played to: its own (`to`), or the content's.
    pub fn last_year_of_game(&self) -> i64 {
        self.to.unwrap_or_else(|| content_last_year(self.played_under()))
    }

    /// The name on an old file may be unknown. It can be listed but cannot be played.
    pub fn played_under(&self) -> Rules {
        Rules::parse(&self.rules.name).unwrap_or(Rules::Game)
    }

    /// Whether it was written under the rules of today, by this version.
    pub fn same_rules(&self) -> bool {
        self.rules == rules_id(self.played_under()) && self.version == env!("CARGO_PKG_VERSION")
    }
}

/// A game played again from a save.
#[derive(Clone, Debug)]
pub struct Loaded {
    /// The game, with the orders that were carried out again as its log.
    pub game: Game,
    /// Orders the simulation refused this time, and why. They are left out of
    /// the game's log.
    pub refused: Vec<(Given, String)>,
    /// The island does not stand as the save says it stood: the simulation has
    /// changed since, or the save was made on a machine whose arithmetic
    /// differs in the last digit.
    pub drifted: bool,
}

/// Play a saved game again: the months up to the one it was saved in, with
/// every order carried out where it was first carried out, and the orders
/// that were waiting put back to wait. `each_year` is called after each year,
/// before the orders given at its turn (as a viewer gets a year before the
/// player answers it).
pub fn load(save: &Save, each_year: impl FnMut(&Sim)) -> Result<Loaded, String> {
    // Game::begin_on checks the save before applying its settings. This
    // also covers a save passed in memory without going through from_text.
    let to = save.last_year_of_game();
    let game = Game::begin_on(save.played_under(), save.seed, save.families, save.started, to, save.landfall, save.switches(), &save.island, Some(save))?;
    replay(save, game, each_year)
}

/// FOR THE TESTS: `load`, for a save of a game on the tests' land
/// (`Game::on_test_land`), which `load` refuses as it refuses every save of a
/// land the game does not make: such a save says no land's model. A test of a
/// rule's own mechanism that saves a game there and goes on with it asks
/// this; nothing a player runs does.
pub fn load_on_test_land(save: &Save, each_year: impl FnMut(&Sim)) -> Result<Loaded, String> {
    if save.format != FORMAT {
        return Err(format!("{EARLIER_LAND} (layout {}, and the tests' land is saved in layout {FORMAT})", save.format));
    }
    save.sound()?;
    if !save.land || save.land_model.is_some() || save.island.globe.is_some() {
        return Err("this save does not stand on the tests' land".to_string());
    }
    let switches = Switches { settlers: save.settlers, ideas_by_sea: save.ideas_by_sea, experimental: save.experimental };
    let game = Game::on_test_land(save.played_under(), save.seed, save.families, save.started, save.last_year_of_game(), save.landfall, switches, &save.island)?;
    replay(save, game, each_year)
}

/// The months of `save` played again on `game`, begun as the save says it
/// began: every order carried out where it was first carried out, and the
/// orders that were waiting put back to wait.
fn replay(save: &Save, mut game: Game, mut each_year: impl FnMut(&Sim)) -> Result<Loaded, String> {
    let mut refused = Vec::new();
    let mut next = 0;
    // where the save had got to: a year's turn, or some months into the year after it
    let until = match save.year {
        y if y >= game.sim.end_year => (game.sim.end_year, 0),
        y => (y, save.month.min(11)),
    };
    loop {
        // the orders carried out at this point of the calendar
        while next < save.orders.len() && (save.orders[next].year, save.orders[next].month) <= (game.last_year(), game.month) {
            let given = &save.orders[next];
            next += 1;
            match carry_out(&mut game.sim, &given.order) {
                Ok(_) => game.orders.push(Given { year: game.last_year(), month: game.month, order: given.order.clone() }),
                Err(why) => refused.push((given.clone(), why)),
            }
        }
        if game.month == 12 {
            game.close_year();
            each_year(&game.sim);
        } else if (game.last_year(), game.month) >= until {
            break;
        } else {
            game.play_month()?;
        }
    }
    // orders dated after the point the save reached cannot have been given
    for given in &save.orders[next..] {
        refused.push((given.clone(), format!("it is dated {}, after the save's last year", given.year)));
    }
    let drifted = !save.check.is_empty() && check(&game.sim) != save.check;
    // what was waiting waits again: for the year's end, in a save made in the
    // middle of a year; in one made at a year's turn before `Game::turn` was
    // called, the works and land that the turn carries out, which the next
    // `month`, `give` or `turn` does as it would have. Only a save whose game
    // was over before it got there has orders that can never be carried out
    if game.month > 0 || (game.last_year(), game.month) == (save.year, save.month) {
        game.waiting = save.waiting.clone();
    } else {
        for order in &save.waiting {
            refused.push((Given { year: save.year, month: save.month, order: order.clone() }, "it was waiting for a year's end the save never reached".to_string()));
        }
    }
    Ok(Loaded { game, refused, drifted })
}

/// A fingerprint of a run so far: every month of every series, every family's
/// cash and seat, and who owns each cell and each works. Two runs with the
/// same fingerprint have had the same history, to the last digit. (The books'
/// own series are left out, `accounts::own_series`: they are worked out from
/// the history and are no part of it, so a game saved without books does not
/// look like another island when it is played again with them.)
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
        rules: rules_id(game.rules).fingerprint,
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
