//! Default parameters. Everything tunable lives here as one plain struct.
//!
//! The field order is the order `params.json` is written in, which
//! `tests/golden_game.rs` holds. An unknown field is an error wherever a
//! document is read, so a misspelt key is never stored.
//!
//! # Reading
//!
//! Two kinds of reader, for two kinds of document:
//!
//! - A `Params` written out (a run's `params.json`, or TOML) is read back as
//!   it was written by [`Params::from_json_str`], [`Params::from_toml_str`]
//!   and [`Params::load`]: what was written reads back equal. A rule that is
//!   off is not written (below), and a rule left out of a document is read
//!   off; a plain number left out is the game's.
//! - A few changes to some rules (`--params`, `--set`, the Rules tab) are read
//!   over those rules, a rule's struct merged field by field:
//!   [`Params::with_json_overrides`], [`Params::with_toml_overrides`] and
//!   [`Params::load_over`]. Over `default_params()`, `{"canals": {"cost": 0.2}}`
//!   is the game's canals with a dearer carriage, still on.
//!
//! # One set of rules
//!
//! [`default_params`] is the game's rules, the only rules since 3 December 2026
//! (before then the defaults were the Python model's, which the game was laid
//! over). Every rule keeps its switch: the core's table, the Rules tab and the
//! sandbox turn them. `docs/rules/README.md` is the longer account.
//!
//! # Adding a mechanism
//!
//! A mechanism keeps its numbers in its own small struct in its own module.
//! The struct derives `Clone, Debug, PartialEq, Serialize, Deserialize` and
//! carries `#[serde(default, deny_unknown_fields)]`; its `Default` is the
//! mechanism switched off, and a `game()` constructor gives the values the game
//! is played with. `Params` gets one field for it, marked
//! `#[serde(default, skip_serializing_if = "is_default")]`, so a mechanism that
//! is off is not written to `params.json` (and `Params::from_json_str` reads
//! it back off), and
//! `default_params` sets it to `game()` when it is on. Switched off, the
//! mechanism must do nothing at all: no change to the state, no draw from a
//! random stream another rule uses.
//!
//! A worked example, for canals:
//!
//! ```text
//! // canals.rs
//! #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
//! #[serde(default, deny_unknown_fields)]
//! pub struct CanalParams {
//!     /// Promoters may dig canals.
//!     pub enabled: bool,
//!     /// Cost of carrying a ton a cell by canal, relative to a turnpike.
//!     pub cost: f64,
//! }
//!
//! impl Default for CanalParams {
//!     /// Off.
//!     fn default() -> CanalParams {
//!         CanalParams { enabled: false, cost: 0.3 }
//!     }
//! }
//!
//! impl crate::params::Rule for CanalParams {
//!     const SWITCH: Option<&'static str> = Some("enabled");
//! }
//!
//! impl CanalParams {
//!     /// The game's canals.
//!     pub fn game() -> CanalParams {
//!         CanalParams { enabled: true, ..CanalParams::default() }
//!     }
//! }
//!
//! // params.rs, at the end of `Params`
//!     /// Canals (see docs/rules/canals.md).
//!     #[serde(default, skip_serializing_if = "is_default")]
//!     pub canals: CanalParams,
//!
//! // in RULES:              said::<crate::canals::CanalParams>("canals"),
//! // in default_params():   canals: CanalParams::game(),
//! ```
//!
//! The `impl Rule` says what the rule is to the sandbox, beside its struct:
//! its own switch, and its names fixed when the island is made ([`Rule`]).
//!
//! The sweep can then set `--set canals.enabled=false` or `--set canals.cost=0.2,0.3,0.4`
//! with no further wiring. The family fields below predate this convention and stay
//! as they are.

use serde::{Deserialize, Serialize};

use crate::towns::TownsParams;
use crate::works::WorksParams;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RentRegime {
    /// Land rent goes to landlords, who spend more of it on shelter, services and comfort.
    Landlords,
    /// The same rent is paid out to every household as an equal dividend.
    Commons,
}

impl RentRegime {
    pub fn as_str(self) -> &'static str {
        match self {
            RentRegime::Landlords => "landlords",
            RentRegime::Commons => "commons",
        }
    }

    pub fn parse(s: &str) -> Option<RentRegime> {
        match s {
            "landlords" => Some(RentRegime::Landlords),
            "commons" => Some(RentRegime::Commons),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Params {
    pub seed: u64,
    pub W: usize,
    pub H: usize,
    pub n_towns: usize,
    pub pop0: i64,
    pub T_max: usize,
    pub F_max: usize,
    pub warmup_years: i64,
    // people
    pub migration_rate: f64,
    pub migration_dist: f64,
    // transport
    pub freight: f64,
    pub handling: f64,
    pub trade_k: f64,
    pub trade_cap: f64,
    pub road_thresholds: [f64; 3],
    // markets
    pub logit_theta: f64,
    pub heat_theta: f64,
    pub price_speed: f64,
    pub price_flow: f64,
    pub labor_adjust_ex: f64,
    pub labor_adjust_firm: f64,
    pub price_target_months: f64,
    pub price_floor: f64,
    pub price_ceiling: f64,
    // households
    pub cons_income: f64,
    pub cons_wealth: f64,
    pub lord_share: f64,
    pub lord_cons_income: f64,
    pub lord_cons_wealth: f64,
    pub urban_rent_rate: f64,
    pub tools_boost: f64,
    pub tools_scale: f64,
    // money and ownership
    pub money_growth: f64,
    pub rent_regime: RentRegime,
    pub firm_div_rate: f64,
    pub firm_buffer_months: f64,
    pub merchant_spread: f64,
    pub merch_div_rate: f64,
    pub merch_buffer_months: f64,
    // firms
    pub hurdle: f64,
    pub invest_frac_hh: f64,
    pub invest_frac_lord: f64,
    pub util_target_margin: f64,
    pub util_band: f64,
    pub depreciation: f64,
    pub entry_K_frac: f64,
    pub footprint_K_mult: f64,
    pub agglo_same: f64,
    pub candidates: usize,
    // mines
    pub pump_input: f64,
    pub pump_boost: f64,
    pub wagon_input: f64,
    pub wagon_boost: f64,
    pub husbandry_boost: f64,
    pub farm_mach_boost: f64,
    pub farm_mach_input: f64,
    // land market
    pub land_theta: f64,
    pub land_adjust: f64,
    pub land_fixed_cost: f64,
    pub expect_rate: f64,
    // forests
    pub forest_capacity: f64,
    pub forest_regrow: f64,
    pub clearing_timber: f64,
    // tech
    pub discovery_rate: f64,
    pub diffusion_rate: f64,
    pub diffusion_dist: f64,
    pub learn_cap: f64,
    // railways
    pub rail_rails_per_cell: f64,
    pub rail_timber_per_cell: f64,
    pub rail_stone_per_cell: f64,
    pub rail_hurdle: f64,
    pub rail_induced: f64,
    pub rail_max_projects: usize,
    pub rail_know: f64,
    pub spur_min_flow: f64,
    // detectors
    pub crossing_lo: f64,
    pub crossing_hi: f64,
    // families. Each is written to params.json only when it
    // differs from its default.
    /// Number of families, the player's (index 0) included; 0 turns families off.
    #[serde(skip_serializing_if = "is_zero")]
    pub n_families: usize,
    /// Cut in inputs, heat and labor per unit of a family's works in a group managed by a member of skill 1.
    #[serde(skip_serializing_if = "is_default_bonus")]
    pub family_bonus: f64,
    /// Share of last month's dividends and rents a family spends.
    #[serde(skip_serializing_if = "is_default_cons_income")]
    pub family_cons_income: f64,
    /// Share of its cash a family spends each month (land and works are not drawn on).
    #[serde(skip_serializing_if = "is_default_cons_wealth")]
    pub family_cons_wealth: f64,
    /// Land sells at this many years of its rent.
    #[serde(skip_serializing_if = "is_default_years_purchase")]
    pub years_purchase: f64,
    /// Rent counted for the price of land is at least this many town wages a month.
    #[serde(skip_serializing_if = "is_default_rent_floor")]
    pub land_rent_floor: f64,
    /// Each AI family starts with this share of all rent (landed) or of all works' capital (industrial).
    #[serde(skip_serializing_if = "is_default_start_share")]
    pub family_start_share: f64,
    /// Each family starts with this share of the money stock in cash.
    #[serde(skip_serializing_if = "is_default_start_cash")]
    pub family_start_cash: f64,
    /// Growing branches keep this many months of the family's spending back as a cash reserve.
    #[serde(skip_serializing_if = "is_default_reserve")]
    pub family_reserve_months: f64,
    /// AI families build only where the works' output is at most this share of the town's demand...
    #[serde(skip_serializing_if = "is_default_max_share")]
    pub family_max_share: f64,
    /// ...and the good's price is at most this many times its base price.
    #[serde(skip_serializing_if = "is_default_max_price_ratio")]
    pub family_max_price_ratio: f64,
    /// The head's bonus at the seat, at skill 1 (a manager's is `family_bonus`).
    #[serde(skip_serializing_if = "is_default_seat_bonus")]
    pub family_seat_bonus: f64,
    /// Yearly chance that an adult of 22 to 42 has a child.
    #[serde(skip_serializing_if = "is_default_birth_rate")]
    pub family_birth_rate: f64,
    /// Share of a family works' profit a hired manager takes when no branch runs it.
    #[serde(skip_serializing_if = "is_default_absentee_cut")]
    pub absentee_cut: f64,
    /// Skill gained at university.
    #[serde(skip_serializing_if = "is_default_university_gain")]
    pub university_gain: f64,
    /// Last simulated year; `None` means the content's end year (1900 in `data/content.toml`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_year: Option<i64>,
    /// Merchants who mark prices with the stock they hold (see docs/rules/prices.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub prices: crate::prices::PriceParams,
    /// An Engel curve in what households buy (see docs/rules/engel.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub engel: crate::engel::EngelParams,
    /// Machines bought where they pay, that improve, and steel that matters
    /// (see docs/rules/machines.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub machines: crate::machines::MachineParams,
    /// Good years and bad (see docs/rules/harvest.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub harvest: crate::harvest::HarvestParams,
    /// The chronicle: news that reads like a history (see docs/rules/chronicle.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub chronicle: crate::chronicle::ChronicleParams,
    /// A life cycle for works (see docs/rules/works.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub works: WorksParams,
    /// Branch lines priced on what they save, at a believable cost
    /// (see docs/rules/railways.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub railways: crate::railways::RailwayParams,
    /// Carting takes labour (see docs/rules/carting.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub carting: crate::carting::CartingParams,
    /// People (see docs/rules/people.md): a population that
    /// answers to how people live, and towns founded all century.
    #[serde(default, skip_serializing_if = "is_default")]
    pub people: crate::peopling::PeopleParams,
    /// Town ground that is kept (see docs/rules/towns.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub towns: TownsParams,
    /// Mines and pits that take little of the surface (see
    /// docs/rules/mines.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub mines: crate::mines::MineParams,
    /// Canals, dug where the carting they save pays for them
    /// (see docs/rules/canals.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub canals: crate::canals::CanalParams,
    /// Land (see docs/rules/land.md): an island made by
    /// uplift and erosion, with its water, in place of the port's.
    #[serde(default, skip_serializing_if = "is_default")]
    pub land: crate::landform::LandParams,
    /// A deeper production tree laid over the content (see
    /// docs/rules/tree.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub tree: crate::tree::TreeParams,
    /// Books that say who makes, moves, buys and earns what
    /// (see docs/rules/accounts.md). An observer: the economy never reads them.
    #[serde(default, skip_serializing_if = "is_default")]
    pub accounts: crate::accounts::AccountsParams,
    /// Gauges read off the books: work's share of income and of spending, the
    /// labour inside a machine, who owns what (see
    /// docs/rules/gauges.md). An observer, and it needs the books. (Beside the
    /// books and not at the end, since it belongs with them.)
    #[serde(default, skip_serializing_if = "is_default")]
    pub gauges: crate::gauges::GaugesParams,
    /// A common fund in debt that charges nobody and pays no dividend until its
    /// rents repay it (see docs/rules/commons.md). Under the
    /// landlords the fund never holds a penny.
    #[serde(default, skip_serializing_if = "is_default")]
    pub commons: crate::commons::CommonsParams,
    /// A town cannot hire hands it does not have (see
    /// docs/rules/hands.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub hands: crate::hands::HandsParams,
    /// New money issued on the island's true total, at the rate it has had
    /// (see docs/rules/money.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub money: crate::money::MoneyParams,
    /// An island that can last three centuries: the bounds on prices and the
    /// wage, and the freight, ride on a cost of living the simulation keeps
    /// (see docs/rules/longrun.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub longrun: crate::longrun::LongrunParams,
    /// Whoever put money into a works holds a share of it and is paid by it:
    /// the landlords as well as the households (see
    /// docs/rules/owners.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub owners: crate::owners::OwnersParams,
    /// Hands and machines in the works: classes of task, and machines that
    /// take the tasks where a unit costs less than a hand is worth
    /// (see docs/rules/tasks.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub tasks: crate::tasks::TasksParams,
    /// Managed woodland, an invention that grows the woods back faster where
    /// it is known, and the woods' cover recorded (see
    /// docs/rules/woods.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub woods: crate::woods::WoodsParams,
    /// Crossing water costs a ford's or a ferry's charge, and a parish
    /// builds a bridge where the carting it saves pays for it; on the new land
    /// only (see docs/rules/crossings.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub crossings: crate::crossings::CrossingParams,
    /// From the end of 1900, house rent that clears the room a town has built,
    /// and how far a town may reach from its centre (see
    /// docs/rules/ground.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub ground: crate::ground::GroundParams,
    /// A cost of living, the real wage on it and what is made, each linked
    /// every five years on the means of the five years before; the news's slump
    /// clock reads what is made (it only watches; see
    /// docs/rules/measures.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub linked: crate::linked::LinkedParams,
    /// Pay by class of task, reckoned from the hands the island plays with two
    /// dials, and not played (it only watches; see
    /// docs/rules/pay.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub pay: crate::pay::PayParams,
    /// After 1900, people who follow jobs, works more productive in larger
    /// towns, and room wanted less than in proportion as it dears
    /// (see docs/rules/city.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub city: crate::city::CityParams,
    /// The people's ages: the hazards of a bare living and how far food lowers
    /// them, read where the people are kept by town and age (see
    /// docs/rules/ages.md and docs/rules/played.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub ages: crate::ages::AgesParams,
    /// The state's purse: a treasury that balances by rule, a rate on pay,
    /// schools and pensions under a book of acts (see
    /// docs/rules/state.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub state: crate::purse::StateParams,
    // traffic (night/g-traffic-record): the field, its default and its game's line, at the end
    /// The traffic record: what each way between two squares carried each
    /// year, by cart, boat, rail and sea (it only watches;
    /// see docs/rules/traffic.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub traffic: crate::traffic::TrafficParams,
    /// Who works, by age: school, the university and the pension take hands
    /// out of work, counted on the people kept by age from the first month
    /// (see docs/rules/who-works.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub who_works: crate::who_works::WhoWorksParams,
    /// The lorry's roads: its saving had by the road under it, and from 1901 no
    /// made road unmade for want of traffic (see
    /// docs/rules/lorry.md, which has the lorry itself, `tasks.lorry`).
    #[serde(default, skip_serializing_if = "is_default")]
    pub lorry: crate::lorry::LorryParams,
    /// Works that ask each month for a twelfth of the plant still to come, not
    /// a quarter, so that it comes in over a year on the mean
    /// (on under the game's rules from 1901; see docs/rules/pace.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub pace: crate::pace::PaceParams,
    /// From 1901 a load pays a station's handling to be put on a train and
    /// again to be taken off, and a road is worn by its own traffic and not the
    /// railway's (see docs/rules/haulage.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub haulage: crate::haulage::HaulageParams,
    /// From 1909 the treasury betters the ways between the large towns into
    /// trunk roads, and from 1920 bypasses a town, or widens its high street,
    /// where the through traffic pays (see docs/rules/highways.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub highways: crate::highways::HighwayParams,
    /// Which start: the settled island, or landfall, one town in a corner
    /// (a choice, not a rule: the settled island under both sets
    /// of rules; see docs/rules/landfall.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub start: crate::landfall::StartParams,
    /// Births that answer to free land, and towns founded at a hamlet's size
    /// where land is free (off under the game's rules, on
    /// with the landfall start; see docs/rules/frontier.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub frontier: crate::frontier::FrontierParams,
    /// Settlers who come by ship from abroad (off under the
    /// game's rules, on with the landfall start; see docs/rules/immigration.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub immigration: crate::immigration::ImmigrationParams,
    /// Care: a need for work of presence in the towns, which richer and older
    /// households buy more of and no machine takes (see
    /// docs/rules/care.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub care: crate::care::CareParams,
    /// Squares of 125 m kept where something is built: which works, house
    /// blocks, park, pit or derelict ground stands where in its cell, and since
    /// when. Read by no rule yet (see docs/rules/squares.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub squares: crate::squares::SquaresParams,
    /// Courses: which ways the carts wore, where each passes through its
    /// cells and the course it runs, kept by the simulation for the squares
    /// and the record. Read by no rule (see docs/rules/courses.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub courses: crate::courses::CourseParams,
    /// Carriage in hands: a load takes hands and they are paid a wage
    /// (off under every set of rules for now; see docs/rules/carriage.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub carriage: crate::carriage::CarriageParams,
    /// The works' life cycle beyond the port's: each works reviewed in its
    /// own month (off under the game's rules; see docs/rules/works.md, part K).
    #[serde(default, skip_serializing_if = "is_default")]
    pub firms: crate::firms::FirmsParams,
    /// The ways' switches that are not one way's own: the railway's course
    /// laid by the simulation and kept (on under the game's rules since roads
    /// stage 5c, off on the tests' island; see docs/rules/rail-course.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub ways: crate::rail_course::WaysParams,
    /// Ports as built: every shore cell a berth, and quays, docks and
    /// terminals built where a town's trade pays for them (off by default,
    /// and in the experimental rules; see docs/rules/ports.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub ports: crate::ports::PortParams,
    /// Goods made together: a card may make several goods, a co-product's
    /// price may fall to nought, and what the merchants refuse of it is thrown
    /// away where it was made (off by default, and in the game; see
    /// docs/rules/joint.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub joint: crate::joint::JointParams,
    /// Limit each fuel a works burns to its share of that fuel in store.
    #[serde(default, skip_serializing_if = "is_default")]
    pub fuel: crate::fuel::FuelParams,
    /// Optional decisions for works and merchants from the agent study.
    #[serde(default, skip_serializing_if = "is_default")]
    pub agents: crate::agents::AgentParams,
    /// Monthly post for prices, skills and survey reports (docs/rules/market-news.md).
    #[serde(default, skip_serializing_if = "is_default")]
    pub market_news: crate::market_news::MarketNewsParams,
}

/// The plain numbers fixed when the island is made: those that size the run
/// or are read only at its start (section 2.7 of docs/designs/sandbox.md).
impl Rule for Params {
    const AT_START: AtStart = AtStart::These(&[
        "seed",
        "W",
        "H",
        "n_towns",
        "pop0",
        "T_max",
        "F_max",
        "warmup_years",
        "n_families",
        "end_year",
        "family_start_share",
        "family_start_cash",
    ]);
}

// ---------------------------------------------------------------- what a rule says of itself

/// What a rule says of itself, beside its struct: its own switch, and which of
/// its names are fixed when the island is made. Every rule's struct says it, in
/// an `impl Rule` next to its own (`impl Rule for HandsParams { const SWITCH:
/// Option<&str> = Some("ration"); }`, or `{}` for a rule that says neither),
/// and [`RULES`] lists each rule once by its field. The Rules tab
/// (`rulebook`), and an edit by hand (`edits::rule_refused`)
/// read the rules' own word and keep no list of their own, so a new
/// switch is written only in its own struct. Neither word moves the simulation:
/// it is read only by the sandbox and the tab.
pub trait Rule {
    /// The rule's own switch, by its field's name: `enabled` for most, and the
    /// one switch of a rule with no `enabled` (`hands.ration`). It is the
    /// switch the Rules tab shows beside the rule's name, the one the core's
    /// table turns off in turn, and one an edit by hand may throw in a running
    /// game unless it is fixed when the game begins (`AT_START`). Each is thrown
    /// in the middle of a run by `tests/edits.rs`
    /// (`which_switches_can_be_thrown_in_a_running_island`) and must come
    /// through. None (the default): the rule has no switch of its own, and its
    /// true-or-false names are lesser switches, set as its numbers are.
    const SWITCH: Option<&'static str> = None;
    /// Its names fixed when the island is made, which an edit by hand may not
    /// set and the Rules tab offers nothing for: they size the run, or are
    /// read only as it begins.
    const AT_START: AtStart = AtStart::Nothing;
}

/// Which of a rule's names are fixed when the island is made (`Rule::AT_START`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtStart {
    /// None of them.
    Nothing,
    /// These, by the field's name.
    These(&'static [&'static str]),
    /// The whole rule, any name under it.
    Whole,
}

impl AtStart {
    /// Whether the field `field` is fixed.
    pub fn holds(self, field: &str) -> bool {
        match self {
            AtStart::Nothing => false,
            AtStart::These(names) => names.contains(&field),
            AtStart::Whole => true,
        }
    }
}

/// A rule as [`RULES`] lists it: its field's name in `Params`, what it says
/// of itself, and its numbers at its `Default` as the serialiser writes them
/// (`params.json` leaves out a rule that stands at its default, and the Rules
/// tab reads them here).
#[derive(Clone, Copy, Debug)]
pub struct RuleSaid {
    pub name: &'static str,
    pub switch: Option<&'static str>,
    pub at_start: AtStart,
    pub default: fn() -> serde_json::Value,
}

const fn said<T: Rule + Default + Serialize>(name: &'static str) -> RuleSaid {
    RuleSaid { name, switch: T::SWITCH, at_start: T::AT_START, default: written_default::<T> }
}

fn written_default<T: Default + Serialize>() -> serde_json::Value {
    serde_json::to_value(T::default()).unwrap_or(serde_json::Value::Null)
}

/// Every rule of `Params`, by its field's name, in their order: the one place
/// a rule is listed by name. A rule added to `Params` adds its line here
/// (`tests/rulebook.rs` says when one is missing); a switch added to a rule is
/// written only in its own struct.
pub const RULES: &[RuleSaid] = &[
    said::<crate::prices::PriceParams>("prices"),
    said::<crate::engel::EngelParams>("engel"),
    said::<crate::machines::MachineParams>("machines"),
    said::<crate::harvest::HarvestParams>("harvest"),
    said::<crate::chronicle::ChronicleParams>("chronicle"),
    said::<WorksParams>("works"),
    said::<crate::railways::RailwayParams>("railways"),
    said::<crate::carting::CartingParams>("carting"),
    said::<crate::peopling::PeopleParams>("people"),
    said::<TownsParams>("towns"),
    said::<crate::mines::MineParams>("mines"),
    said::<crate::canals::CanalParams>("canals"),
    said::<crate::landform::LandParams>("land"),
    said::<crate::tree::TreeParams>("tree"),
    said::<crate::accounts::AccountsParams>("accounts"),
    said::<crate::gauges::GaugesParams>("gauges"),
    said::<crate::commons::CommonsParams>("commons"),
    said::<crate::hands::HandsParams>("hands"),
    said::<crate::money::MoneyParams>("money"),
    said::<crate::longrun::LongrunParams>("longrun"),
    said::<crate::owners::OwnersParams>("owners"),
    said::<crate::tasks::TasksParams>("tasks"),
    said::<crate::woods::WoodsParams>("woods"),
    said::<crate::crossings::CrossingParams>("crossings"),
    said::<crate::ground::GroundParams>("ground"),
    said::<crate::linked::LinkedParams>("linked"),
    said::<crate::pay::PayParams>("pay"),
    said::<crate::city::CityParams>("city"),
    said::<crate::ages::AgesParams>("ages"),
    said::<crate::purse::StateParams>("state"),
    said::<crate::traffic::TrafficParams>("traffic"),
    said::<crate::who_works::WhoWorksParams>("who_works"),
    said::<crate::lorry::LorryParams>("lorry"),
    said::<crate::pace::PaceParams>("pace"),
    said::<crate::haulage::HaulageParams>("haulage"),
    said::<crate::highways::HighwayParams>("highways"),
    said::<crate::landfall::StartParams>("start"),
    said::<crate::frontier::FrontierParams>("frontier"),
    said::<crate::immigration::ImmigrationParams>("immigration"),
    said::<crate::care::CareParams>("care"),
    said::<crate::squares::SquaresParams>("squares"),
    said::<crate::courses::CourseParams>("courses"),
    said::<crate::carriage::CarriageParams>("carriage"),
    said::<crate::firms::FirmsParams>("firms"),
    said::<crate::rail_course::WaysParams>("ways"),
    said::<crate::ports::PortParams>("ports"),
    said::<crate::joint::JointParams>("joint"),
    said::<crate::fuel::FuelParams>("fuel"),
    said::<crate::agents::AgentParams>("agents"),
    said::<crate::market_news::MarketNewsParams>("market_news"),
];

/// The rule listed under `name`, a field of `Params`.
pub fn rule_named(name: &str) -> Option<&'static RuleSaid> {
    RULES.iter().find(|r| r.name == name)
}

/// The dotted name of the own switch of the rule `rule` (`hands.ration`), if it has one.
pub fn own_switch(rule: &str) -> Option<String> {
    rule_named(rule).and_then(|r| r.switch).map(|s| format!("{rule}.{s}"))
}

/// Whether a dotted name is a rule's own switch.
pub fn is_own_switch(name: &str) -> bool {
    name.split_once('.').is_some_and(|(rule, field)| rule_named(rule).is_some_and(|r| r.switch == Some(field)))
}

/// Every rule's own switch, by its dotted name, in the order of `Params`.
pub fn switches() -> Vec<String> {
    RULES.iter().filter_map(|r| own_switch(r.name)).collect()
}

const FAMILY_BONUS: f64 = 0.08;
const FAMILY_CONS_INCOME: f64 = 0.7;
const FAMILY_CONS_WEALTH: f64 = 0.01;
const YEARS_PURCHASE: f64 = 25.0;
const LAND_RENT_FLOOR: f64 = 0.5;
const FAMILY_START_SHARE: f64 = 0.03;
const FAMILY_START_CASH: f64 = 0.004;
const FAMILY_RESERVE_MONTHS: f64 = 3.0;
const FAMILY_MAX_SHARE: f64 = 0.25;
const FAMILY_MAX_PRICE_RATIO: f64 = 3.0;
const FAMILY_SEAT_BONUS: f64 = 0.12;
const FAMILY_BIRTH_RATE: f64 = 0.15;
const ABSENTEE_CUT: f64 = 0.2;
const UNIVERSITY_GAIN: f64 = 0.25;

/// For `skip_serializing_if` on a mechanism's field: true while it is switched
/// off, so `params.json` does not mention a rule that is off.
pub(crate) fn is_default<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

fn is_zero(v: &usize) -> bool {
    *v == 0
}
fn is_default_bonus(v: &f64) -> bool {
    *v == FAMILY_BONUS
}
fn is_default_cons_income(v: &f64) -> bool {
    *v == FAMILY_CONS_INCOME
}
fn is_default_cons_wealth(v: &f64) -> bool {
    *v == FAMILY_CONS_WEALTH
}
fn is_default_years_purchase(v: &f64) -> bool {
    *v == YEARS_PURCHASE
}
fn is_default_rent_floor(v: &f64) -> bool {
    *v == LAND_RENT_FLOOR
}
fn is_default_start_share(v: &f64) -> bool {
    *v == FAMILY_START_SHARE
}
fn is_default_start_cash(v: &f64) -> bool {
    *v == FAMILY_START_CASH
}
fn is_default_reserve(v: &f64) -> bool {
    *v == FAMILY_RESERVE_MONTHS
}
fn is_default_max_share(v: &f64) -> bool {
    *v == FAMILY_MAX_SHARE
}
fn is_default_max_price_ratio(v: &f64) -> bool {
    *v == FAMILY_MAX_PRICE_RATIO
}
fn is_default_seat_bonus(v: &f64) -> bool {
    *v == FAMILY_SEAT_BONUS
}
fn is_default_birth_rate(v: &f64) -> bool {
    *v == FAMILY_BIRTH_RATE
}
fn is_default_absentee_cut(v: &f64) -> bool {
    *v == ABSENTEE_CUT
}
fn is_default_university_gain(v: &f64) -> bool {
    *v == UNIVERSITY_GAIN
}

/// The map of the tests' frozen island, cells across and down (`test_island`).
pub const ISLAND_W: usize = 120;
pub const ISLAND_H: usize = 84;

/// THE TESTS' FROZEN ISLAND: the game's rules on the island maker's land.
///
/// No game is played here. From 0.3.0 the game has one land, a piece of a
/// globe (`default_params`), and nothing a player runs reaches this: no
/// option of either command line, no row of the start page, and a saved game
/// that stood on it is refused (`save::Save::refused`).
///
/// Why it stays: the island maker (landform.rs's plan and eroder, the game's
/// land from 19 November to 4 December 2026) is frozen, and a planet's land is
/// still being mended. A test of a rule's own mechanism holds numbers read
/// from one history, and every mend of the globe moves every history on it
/// (ten such tests broke on one night's two merges of the globe's water). So
/// those tests stand here, where the ground never moves, and the land as it
/// comes is held by the golden hashes, the gate's sweeps and the guards that
/// must hold anywhere (docs/rules/README.md, "Where a test is played").
/// `tests/test_island.rs` holds this land to the bit.
///
/// What replaces it: a frozen piece of a globe, the core's land fields after
/// the hand-over written once to a file and read without the globe crate,
/// once the globe's land has stopped moving. It was measured for 0.3.0 and
/// left: a kept area is 9.6 MB (3.1 MB at its smallest packed) and the tests
/// stand on five islands, and every number they hold would be read again
/// from a new history. When it comes, this function, `test_island_land`,
/// the island's plan and eroder in landform.rs and their tests go together.
pub fn test_island() -> Params {
    let mut P = test_params();
    test_island_land(&mut P);
    P
}

/// FOR THE TESTS: the game's rules on the small content, the thirty goods of
/// `data/content.toml` with its own stages laid and without the Matter world
/// (`tree::test_content`, which a test plays with these). A test of one
/// mechanism plays this: a year of it costs a small part of a year of the 300
/// goods. Ideas come by the calendar, as they do on that content
/// (`tree.causes` off, which only the Matter world lays, and with it the
/// rungs of `tasks.rungs`, which are ideas found by their causes). Nothing a
/// player runs calls it.
pub fn test_params() -> Params {
    let mut P = default_params();
    small(&mut P);
    P
}

/// FOR THE TESTS: the two switches that lay the Matter world's ideas set as
/// the small content has them (`test_params`), whatever else `P` holds.
pub fn small(P: &mut Params) {
    P.tree.causes = false;
    P.tasks.rungs = false;
}

/// The tests' frozen island laid on `P`, whatever else `P` holds: the island
/// maker's land on its map of 120 by 84 cells (`test_island`, which says why
/// it stays and what replaces it). For tests and examples only.
pub fn test_island_land(P: &mut Params) {
    P.land = crate::landform::LandParams::test_island();
    (P.W, P.H) = (ISLAND_W, ISLAND_H);
    // the railway's course, which nothing in the economy reads, is not laid on it: the tests
    // that stand on this island hold the economy, and its search would only add to their time
    P.ways = crate::rail_course::WaysParams::default();
}

/// THE TESTS' OLD ISLAND: the land's own rule switched off, which leaves the
/// first model's island, drawn from noise on a map of 120 by 84 cells (the
/// game's own map is the globe's 84 by 120, so switching the land off alone
/// would make another island).
///
/// No game is played here either: `--old-land` is gone, and a saved game on
/// it is refused. It stays for the cases that play a rule with every other
/// rule off (`every_rule_off`, in a dozen of the core's tests), which need
/// some ground to stand on that is no rule's. What
/// replaces it is the same frozen piece of a globe as `test_island`'s, with
/// the land's fields read from the file whatever the rules are.
pub fn test_old_island(P: &mut Params) {
    P.land = crate::landform::LandParams::default();
    (P.W, P.H) = (ISLAND_W, ISLAND_H);
}

/// The rules the game is played under: every rule of the game with its
/// numbers. Families are not set here: how many there are is the caller's
/// choice (`n_families`, 0 by default). The rules that are off (`commons`,
/// `carriage`, and the start's own, `frontier` and `immigration`,
/// which landfall turns on: docs/rules/landfall.md) keep their
/// struct's `Default`.
pub fn default_params() -> Params {
    Params {
        seed: 7,
        // the land is a piece of a globe since stage 5c2 (`land`, below), laid north up
        W: crate::globeland::GLOBE_W,
        H: crate::globeland::GLOBE_H,
        n_towns: 6,
        pop0: 135_000,
        T_max: 48,
        // Grow the register with the economy. A positive F_max can still
        // reproduce a run with a fixed limit on the number of firms founded.
        F_max: 0,
        warmup_years: 10,
        // people
        migration_rate: 0.05,
        migration_dist: 60.0,
        // transport
        freight: 0.015,
        handling: 0.03,
        trade_k: 0.6,
        trade_cap: 0.3,
        road_thresholds: [1500.0, 9000.0, 40000.0],
        // markets
        logit_theta: 0.25,
        heat_theta: 0.2,
        price_speed: 0.03,
        price_flow: 0.08,
        labor_adjust_ex: 0.15,
        labor_adjust_firm: 0.35,
        price_target_months: 2.0,
        price_floor: 0.05,
        price_ceiling: 40.0,
        // households
        cons_income: 0.9,
        cons_wealth: 0.035,
        lord_share: 0.01,
        lord_cons_income: 0.75,
        lord_cons_wealth: 0.04,
        urban_rent_rate: 0.12,
        tools_boost: 0.5,
        tools_scale: 0.01,
        // money and ownership
        money_growth: 0.02,
        rent_regime: RentRegime::Landlords, // or Commons: land rent paid out as an equal dividend
        firm_div_rate: 0.4,
        firm_buffer_months: 4.0,
        merchant_spread: 0.06,
        merch_div_rate: 0.15,
        merch_buffer_months: 2.0,
        // firms
        hurdle: 0.12,
        invest_frac_hh: 0.08,
        invest_frac_lord: 0.25,
        util_target_margin: 0.03,
        util_band: 0.04,
        depreciation: 0.04,
        entry_K_frac: 0.4,
        footprint_K_mult: 4.0,
        agglo_same: 0.08,
        candidates: 32,
        // mines
        pump_input: 0.0004,
        pump_boost: 2.0,
        wagon_input: 0.002,
        wagon_boost: 0.6,
        husbandry_boost: 0.6,
        farm_mach_boost: 0.8,
        farm_mach_input: 0.0004,
        // land market
        land_theta: 3.0,
        land_adjust: 0.2,
        land_fixed_cost: 0.15,
        expect_rate: 0.3,
        // forests
        // Forest stock in loads of 18.1 kg, as in the Matter timber card, to
        // twelve figures: a run's params.json keeps twelve, and the game's
        // rules must read back from it as they were written.
        forest_capacity: 1_635_448.275_86,
        forest_regrow: 0.12,
        clearing_timber: 3000.0,
        // tech
        discovery_rate: 0.18,
        diffusion_rate: 0.3,
        diffusion_dist: 35.0,
        learn_cap: 4.0,
        // railways
        rail_rails_per_cell: 40.0,
        rail_timber_per_cell: 30.0,
        rail_stone_per_cell: 30.0,
        rail_hurdle: 0.06,
        rail_induced: 2.5,
        rail_max_projects: 6,
        rail_know: 0.25,
        spur_min_flow: 20000.0,
        // detectors
        crossing_lo: 0.45,
        crossing_hi: 0.55,
        // families (off)
        n_families: 0,
        family_bonus: FAMILY_BONUS,
        family_cons_income: FAMILY_CONS_INCOME,
        family_cons_wealth: FAMILY_CONS_WEALTH,
        years_purchase: YEARS_PURCHASE,
        land_rent_floor: LAND_RENT_FLOOR,
        family_start_share: FAMILY_START_SHARE,
        family_start_cash: FAMILY_START_CASH,
        family_reserve_months: FAMILY_RESERVE_MONTHS,
        family_max_share: FAMILY_MAX_SHARE,
        family_max_price_ratio: FAMILY_MAX_PRICE_RATIO,
        family_seat_bonus: FAMILY_SEAT_BONUS,
        family_birth_rate: FAMILY_BIRTH_RATE,
        absentee_cut: ABSENTEE_CUT,
        university_gain: UNIVERSITY_GAIN,
        end_year: None,
        prices: crate::prices::PriceParams::game(),
        // engel's lean (docs/rules/engel.md, "After 1900"): from 1901 a well-off household's
        // further shilling leans from shelter and clothing to comfort, complete in 1970
        engel: crate::engel::EngelParams { lean: true, preview_meals: true, ..crate::engel::EngelParams::game() },
        machines: crate::machines::MachineParams::game(),
        harvest: crate::harvest::HarvestParams::game(),
        chronicle: crate::chronicle::ChronicleParams::game(),
        works: WorksParams::game(),
        railways: crate::railways::RailwayParams::game(),
        carting: crate::carting::CartingParams::game(),
        people: crate::peopling::PeopleParams::game(),
        towns: TownsParams::game(),
        mines: crate::mines::MineParams::game(),
        canals: crate::canals::CanalParams::game(),
        land: crate::landform::LandParams::game(),
        tree: crate::tree::TreeParams { causes: true, ..crate::tree::TreeParams::game() },
        accounts: crate::accounts::AccountsParams::game(),
        gauges: crate::gauges::GaugesParams::game(),
        commons: crate::commons::CommonsParams::carrying(),
        hands: crate::hands::HandsParams { feasible_bids: true, ..crate::hands::HandsParams::game() },
        money: crate::money::MoneyParams::game(),
        longrun: crate::longrun::LongrunParams::game(),
        owners: crate::owners::OwnersParams::game(),
        tasks: crate::tasks::TasksParams { rungs: true, whole: true, ..crate::tasks::TasksParams::game() },
        woods: crate::woods::WoodsParams::game(),
        crossings: crate::crossings::CrossingParams::game(),
        ground: crate::ground::GroundParams::game(),
        linked: crate::linked::LinkedParams::game(),
        pay: crate::pay::PayParams::game(),
        city: crate::city::CityParams::game(),
        ages: crate::ages::AgesParams::game(),
        state: crate::purse::StateParams::game(),
        // traffic (docs/rules/traffic.md): off
        traffic: crate::traffic::TrafficParams::game(),
        who_works: crate::who_works::WhoWorksParams::game(),
        lorry: crate::lorry::LorryParams::game(),
        pace: crate::pace::PaceParams::on(),
        haulage: crate::haulage::HaulageParams::game(),
        highways: crate::highways::HighwayParams::game(),
        start: crate::landfall::StartParams::default(),
        frontier: crate::frontier::FrontierParams::default(),
        immigration: crate::immigration::ImmigrationParams::default(),
        care: crate::care::CareParams::game(),
        squares: crate::squares::SquaresParams::game(),
        courses: crate::courses::CourseParams::game(),
        carriage: crate::carriage::CarriageParams::default(),
        firms: crate::firms::FirmsParams { by_month: true },
        ways: crate::rail_course::WaysParams::game(),
        // A landing can grow into a port on either start.
        ports: crate::ports::PortParams { enabled: true, ..crate::ports::PortParams::default() },
        // joint (docs/rules/joint.md): off, and its game() is off
        joint: crate::joint::JointParams::game(),
        // The merchants below make the shipping decisions.
        fuel: crate::fuel::FuelParams::game(),
        agents: crate::agents::AgentParams { trade: true, works: true },
        market_news: crate::market_news::MarketNewsParams::game(),
    }
}

impl Default for Params {
    fn default() -> Params {
        default_params()
    }
}

/// `P` with every rule switched off: each rule's struct at its `Default`, and
/// the numbers no rule owns (the seed, the markets, the people's growth and the
/// rest of the plain fields) as `P` has them. It is the island with none of the
/// game's rules, the reference a test reads one rule against. It is what the port's rules were until 3 December 2026,
/// but for the room of the works' table (`F_max`). With the land's rule off
/// the island is the tests' old island, on its own map (`test_old_island`): the map's size is a
/// plain field, and the game's is the globe's since stage 5c2.
pub fn every_rule_off(P: &Params) -> Params {
    let mut v = serde_json::to_value(P).expect("the parameters are written as JSON");
    if let Some(m) = v.as_object_mut() {
        // a rule's struct is the one kind of field written as an object
        m.retain(|_, x| !x.is_object());
    }
    let mut off: Params = serde_json::from_value(v).expect("the parameters without their rules are read back");
    if (P.W, P.H) == (crate::globeland::GLOBE_W, crate::globeland::GLOBE_H) && P.land.globe.enabled {
        test_old_island(&mut off);
    }
    off
}

/// Which rules a run is played under: the game's, the only set since 3
/// December 2026, when the Python model's rules that the game was laid over
/// went. It is kept as the name a save, a sweep and an atlas write ("game"),
/// and `--rules game` is still taken; `--rules port` is refused in a sentence
/// (`cli::parse_rules`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rules {
    /// The game's rules: `default_params` and `default_content`.
    Game,
}

impl Rules {
    pub fn as_str(self) -> &'static str {
        match self {
            Rules::Game => "game",
        }
    }

    pub fn parse(s: &str) -> Option<Rules> {
        match s {
            "game" => Some(Rules::Game),
            _ => None,
        }
    }

    pub fn params(self) -> Params {
        default_params()
    }

    pub fn content(self) -> crate::content::Content {
        crate::content::default_content()
    }
}

/// Lay `over` on `base`: objects are merged key by key, so a partial document for
/// one mechanism (`{"canals": {"cost": 0.2}}`) keeps the rest of its numbers;
/// anything else replaces what was there.
fn merge_json(base: &mut serde_json::Value, over: &serde_json::Value) {
    match (base, over) {
        (serde_json::Value::Object(b), serde_json::Value::Object(o)) => {
            for (k, v) in o {
                match b.get_mut(k) {
                    Some(slot) => merge_json(slot, v),
                    None => {
                        b.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        (b, o) => *b = o.clone(),
    }
}

/// Settings that are no longer settings, by the dotted name `--set` gives them,
/// and what each became. Stage 5 of the pass over the rules
/// (`docs/designs/rules-pass.md`, section 4.5) made sixteen numbers that the
/// sweeps found to move nothing into constants of their modules, with the
/// values they had, and folded two pairs of settings that were one number
/// under two names. Two more went with the rule they served
/// (`people.growth_floor`, `people.ease`). A file or a `--set` that still names one is refused with
/// this, rather than as a name nobody has heard of.
pub const RETIRED: &[(&str, &str)] = &[
    ("railways.max_projects", "it is the constant railways::MAX_PROJECTS, 40 lines building at once"),
    ("canals.max_projects", "it is the constant canals::MAX_PROJECTS, 12 canals digging at once"),
    ("canals.districts", "it is the constant canals::DISTRICTS, 6 districts looked at a year"),
    ("canals.branch_gap", "it is the constant canals::BRANCH_GAP, 3 cells"),
    ("canals.district_spacing", "it is the constant canals::DISTRICT_SPACING, 6 cells"),
    ("canals.cool_years", "it is the constant canals::COOL_YEARS, 5 years"),
    ("canals.navvy_max_share", "it is the constant canals::NAVVY_MAX_SHARE, a fifth of a town's hands"),
    ("canals.navvy_adjust", "it is the constant canals::NAVVY_ADJUST, a quarter of the way a month"),
    (
        "canals.induced",
        "it was folded into canals.hurdle, and a canal goes ahead when the carting it saves in a year over its cost reaches the hurdle, as it did with induced at 1 (for induced x, set canals.hurdle to the hurdle over x)",
    ),
    (
        "mines.payback",
        "it is restated as mines.open_at, the royalty in the town's wages a month that a site must promise to be opened, 10 (which was sink over payback, 40 over 4; for payback p, set mines.open_at to the sink over p)",
    ),
    ("mines.cell_limit", "it is the constant mines::CELL_LIMIT, half a cell"),
    ("people.growth_floor", "it went with the yearly rate of increase it bounded: the people are kept by age, and births and deaths are counted (docs/rules/people.md)"),
    ("people.ease", "it went with births compared against a fixed bare living: since 4 December 2026 births compare the young's living now with the living they grew up in, and need no number of their own for it (docs/rules/births.md)"),
    ("towns.decline_years", "it is the constant towns::DECLINE_YEARS, 15 years"),
    ("towns.back_span", "it is the constant towns::BACK_SPAN, 40 years"),
    ("prices.glut_floor", "it is the constant prices::GLUT_FLOOR, nothing: in the worst glut merchants take none of a works' make"),
    ("chronicle.at_least", "it is the constant chronicle::AT_LEAST, 2 items in a finished decade"),
    ("chronicle.fill_floor", "it is the constant chronicle::FILL_FLOOR, a weight of 0.45"),
    ("chronicle.base_years", "it is the constant chronicle::BASE_YEARS, 5 years"),
];

/// Settings that are gone and that an old file may still name: a `params.json`
/// or a TOML file that names one reads as if it did not, and its number is not
/// read. Unlike a [`RETIRED`] setting, none of these can be put back as a
/// number of its own. `decay` was the port's table of each good's monthly loss
/// of stock, which since 10 December 2026 each good's card in the content
/// carries with the same numbers (`decay`); `cluster_K_mult` was read by nothing;
/// `railways.climb` was the promoters' route winding at the ruling grade and
/// refusing a link past the bank, never switched on, deleted on 14 December
/// 2026 when the route came to read the course's card (`ways.rail_route`).
/// On 17 December 2026 three rules never switched on in a game went:
/// `canals.climb` and `canals.water` (a canal's locks priced from an
/// engineer's estimate, and no pound where no stream could feed it), and
/// `roads`, the whole table of roads and bridges paid for by parishes and
/// turnpike trusts with tolls (the roads the carts wear stay). Two railway
/// switches never on went the same day: `ways.rail_bank_price` (working a
/// grade, rise and fall and a deep tunnel's years priced in the course) and
/// `ways.rail_route` (the promoters' route priced on the course's card).
/// Also that day `abroad`, ideas by sea (every port had abroad for one more
/// neighbour, which knew each idea from a table of years), and
/// `state.book_file`, the file of history's book of acts, which went with
/// that book (a file that asks for `state.book = "history"` is refused, see
/// [`retired`]). Also that day `wants`, needs with an end: shelter as room
/// let at rent, its builders' orders, and food's end for the households.
/// And `trade`, the whole table of merchants who keep their
/// routes (`trade.routes`, a route that paid kept and grown) and who send a
/// delivery on to a town left short (`trade.local_first`): the merchants of
/// `agents.trade` make those choices. And `fuel.fallback`, a works short of
/// one fuel seeking another in the same market (`fuel.ration` stays). Two
/// switches of the works never on went too: `works.order_queue` (scarce parts
/// for first plants given to the site nearest done) and
/// `works.build_extension` (a funded, half-delivered plant given a second six
/// years before it was given up). Also on 17 December 2026 the switches of the
/// people, the towns, the carting, the ground and the first city that were on
/// in every game went, each now the way it was played, with the older ways
/// they turned to: the port's growth of people and its founding and
/// resettling of towns (`people.enabled`, with `growth_slope`, `growth_base`,
/// `growth_cap`, `found_activity` and `found_distance`), the port's yearly
/// re-pick of town ground (`towns.enabled`, with `urban_density0` and
/// `urban_density_growth`), carters paid who did not exist (`carting.enabled`)
/// and the port's costs on the water (`carting.sourced`); and the lesser
/// switches `people.shelves_go`, `people.far_cost`, `people.school_cut`,
/// `people.medicine`, `towns.donor_wage`, `towns.rent_floor`, `ground.room`,
/// `ground.reach`, `ground.fill`, `ground.belt` (a sweep's limit, never set in
/// a game), `city.follow_jobs`, `city.gather`, `city.dear_room` and
/// `hands.short_rise` (a bound at which it read nothing). A name with a dot
/// is a setting inside a rule's table.
pub const FORGOTTEN: &[&str] = &[
    "decay", "cluster_K_mult", "railways.climb", "canals.climb", "canals.water", "roads", "ways.rail_bank_price", "ways.rail_route", "abroad",
    "state.book_file", "wants", "trade", "fuel.fallback", "works.order_queue", "works.build_extension",
    "people.enabled", "people.shelves_go", "people.far_cost", "people.school_cut", "people.medicine", "growth_slope", "growth_base", "growth_cap", "found_activity", "found_distance", "towns.enabled", "towns.donor_wage", "towns.rent_floor", "urban_density0", "urban_density_growth", "carting.enabled", "carting.sourced", "ground.room", "ground.reach", "ground.fill", "ground.belt", "city.follow_jobs", "city.gather", "city.dear_room", "hands.short_rise",
];

/// `doc` (a document of settings, JSON or TOML read as JSON) without the
/// [`FORGOTTEN`] settings.
fn forget(doc: &mut serde_json::Value) {
    for key in FORGOTTEN {
        let (path, last) = key.rsplit_once('.').map_or(("", *key), |(p, l)| (p, l));
        let table = path.split('.').filter(|p| !p.is_empty()).try_fold(&mut *doc, |at, part| at.get_mut(part));
        if let Some(t) = table.and_then(|t| t.as_object_mut()) {
            t.remove(last);
        }
    }
}

/// `forget` for a TOML document.
fn forget_toml(doc: &mut toml::Value) {
    for key in FORGOTTEN {
        let (path, last) = key.rsplit_once('.').map_or(("", *key), |(p, l)| (p, l));
        let table = path.split('.').filter(|p| !p.is_empty()).try_fold(&mut *doc, |at, part| at.get_mut(part));
        if let Some(t) = table.and_then(|t| t.as_table_mut()) {
            t.remove(last);
        }
    }
}

/// The first retired setting `doc` names, said in a sentence: that it is no
/// longer a setting, and what it became. None if it names none. A book that
/// is gone is said so too: history's book of acts (`state.book = "history"`)
/// went on 17 December 2026, and a file that asks for it played another game.
pub fn retired(doc: &serde_json::Value) -> Option<String> {
    if doc.get("state").and_then(|s| s.get("book")).and_then(|b| b.as_str()) == Some("history") {
        return Some("state.book = \"history\" is no longer a book: history's book of acts is gone; the books are \"none\" and \"default\"".to_string());
    }
    RETIRED.iter().find_map(|(key, became)| {
        let named = key.split('.').try_fold(doc, |at, part| at.get(part)).is_some();
        named.then(|| format!("{key} is no longer a setting: {became}"))
    })
}

impl Params {
    /// A `Params` written as TOML, read back as it was written: whatever
    /// `toml::to_string` wrote reads back equal.
    ///
    /// What the document leaves out is what the writer leaves out: a rule left
    /// out is at its struct's `Default`, switched off (the writer does not
    /// write a rule that is off), and a plain number left out is the game's
    /// (`default_params`). So `seed = 3` alone is the game's plain numbers on
    /// island 3 with every rule off. To change a few numbers of the game's
    /// rules, a rule's numbers among them, read the document over them:
    /// `default_params().with_toml_overrides(text)`, as `--params` does.
    /// TOML can hold a number that is not one (`nan`, `inf`); such a number
    /// reaches its mechanism's own refusal, which names it.
    pub fn from_toml_str(text: &str) -> Result<Params, String> {
        let mut doc: toml::Value = toml::from_str(text).map_err(|e| format!("params: {e}"))?;
        if let Some(why) = serde_json::to_value(&doc).ok().as_ref().and_then(retired) {
            return Err(format!("params: {why}"));
        }
        forget_toml(&mut doc);
        doc.try_into::<Params>().map_err(|e| format!("params: {e}")).and_then(Params::checked)
    }

    /// A `Params` written as JSON (a run's `params.json`), read back as it was
    /// written, as `from_toml_str` reads TOML: a rule left out is off, a plain
    /// number left out is the game's.
    pub fn from_json_str(text: &str) -> Result<Params, String> {
        let mut doc: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("params: {e}"))?;
        if let Some(why) = retired(&doc) {
            return Err(format!("params: {why}"));
        }
        forget(&mut doc);
        serde_json::from_value::<Params>(doc).map_err(|e| format!("params: {e}")).and_then(Params::checked)
    }

    /// Settings that cannot be run together, refused in one sentence that names
    /// the setting. A setting that is wrong on its own is refused as it is
    /// read, by its mechanism's own struct; this is for the ones that lean on a
    /// number somewhere else (`prices::check`: the brake on a glut and the
    /// port's stock target and cap on shipments). Called by every reader in
    /// this file. A `Params` built in code is not checked.
    pub fn check(&self) -> Result<(), String> {
        crate::prices::check(self).map_err(|e| format!("params: {e}"))?;
        crate::machines::check(self).map_err(|e| format!("params: {e}"))?;
        crate::tasks::check(self).map_err(|e| format!("params: {e}"))?;
        crate::agents::check(self).map_err(|e| format!("params: {e}"))?;
        crate::globeland::check(self).map_err(|e| format!("params: {e}"))
    }

    fn checked(self) -> Result<Params, String> {
        self.check().map(|_| self)
    }

    /// These parameters overridden by a partial JSON object. A mechanism's
    /// struct is merged field by field, not replaced.
    pub fn with_json_overrides(&self, text: &str) -> Result<Params, String> {
        let over: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("params: {e}"))?;
        self.with_overrides(&over)
    }

    /// These parameters overridden by a partial TOML document.
    pub fn with_toml_overrides(&self, text: &str) -> Result<Params, String> {
        let over: serde_json::Value = toml::from_str(text).map_err(|e| format!("params: {e}"))?;
        self.with_overrides(&over)
    }

    fn with_overrides(&self, over: &serde_json::Value) -> Result<Params, String> {
        if !over.is_object() {
            return Err("params: overrides must be a JSON object or a TOML table".to_string());
        }
        if let Some(why) = retired(over) {
            return Err(format!("params: {why}"));
        }
        let mut base = serde_json::to_value(self).map_err(|e| format!("params: {e}"))?;
        merge_json(&mut base, over);
        forget(&mut base);
        serde_json::from_value(base).map_err(|e| format!("params: {e}")).and_then(Params::checked)
    }

    /// A `Params` written to a `.toml` or `.json` file (a run's `params.json`),
    /// read back as it was written (`from_json_str`, `from_toml_str`). For a
    /// file of a few changes to the game's rules, `default_params().load_over`.
    pub fn load(path: &std::path::Path) -> Result<Params, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let read = match path.extension().and_then(|e| e.to_str()) {
            Some("json") => Params::from_json_str(&text),
            _ => Params::from_toml_str(&text),
        };
        read.map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Load overrides from a `.toml` or `.json` file on top of these parameters
    /// (the game's rules, say).
    pub fn load_over(&self, path: &std::path::Path) -> Result<Params, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let read = match path.extension().and_then(|e| e.to_str()) {
            Some("json") => self.with_json_overrides(&text),
            _ => self.with_toml_overrides(&text),
        };
        // name the file: a wrong field is found after the merge, where its line is no longer known
        read.map_err(|e| format!("{}: {e}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `P` written every way a `Params` is written (JSON as `serde_json` and as
    /// a run's params.json, and TOML) and read back by the readers of a written
    /// document, from text and from a file: each must be `P` again.
    fn reads_back(P: &Params, what: &str) {
        let json = serde_json::to_string(P).unwrap();
        let pretty = crate::cli::python_json_pretty(&serde_json::to_value(P).unwrap());
        let toml_text = toml::to_string(P).unwrap_or_else(|e| panic!("{what}: written as TOML: {e}"));
        assert_eq!(&Params::from_json_str(&json).unwrap(), P, "{what}: JSON");
        assert_eq!(&Params::from_json_str(&pretty).unwrap(), P, "{what}: params.json");
        assert_eq!(&Params::from_toml_str(&toml_text).unwrap(), P, "{what}: TOML");
        let dir = std::env::temp_dir().join(format!("isostate-params-{}-{}", std::process::id(), what.replace(' ', "-")));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, text) in [("params.json", &pretty), ("params.toml", &toml_text)] {
            let path = dir.join(name);
            std::fs::write(&path, text).unwrap();
            assert_eq!(&Params::load(&path).unwrap(), P, "{what}: {name}");
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn the_games_rules_read_back_as_written() {
        reads_back(&default_params(), "the game");
    }

    #[test]
    fn every_rule_off_reads_back_off() {
        let off = every_rule_off(&default_params());
        // nothing of a rule is written, and every rule reads back off
        let written = serde_json::to_value(&off).unwrap();
        assert!(written.as_object().unwrap().values().all(|v| !v.is_object()));
        reads_back(&off, "every rule off");
        // and the island is the port's, on its own map
        assert!(!off.land.enabled && (off.W, off.H) == (ISLAND_W, ISLAND_H));
        // until 4 December 2026 a rule left out was read back as the game has it
        assert_ne!(Params::from_json_str(&serde_json::to_string(&off).unwrap()).unwrap().canals, default_params().canals);
    }

    #[test]
    fn a_mix_of_rules_on_and_off_reads_back() {
        let mut P = default_params();
        // a rule of the game's switched off, rules the game leaves off switched on,
        // a rule with one number changed, and plain numbers off their defaults
        P.canals = crate::canals::CanalParams::default();
        P.prices = crate::prices::PriceParams::default();
        P.frontier = crate::frontier::FrontierParams::game();
        P.immigration = crate::immigration::ImmigrationParams::game();
        P.tree.stage = 1;
        P.seed = 11;
        P.n_families = 6;
        P.end_year = Some(2050);
        P.family_bonus *= 2.0;
        reads_back(&P, "a mix");
        // a few changes read over the game keep the rest of the game's rules
        let over = default_params().with_json_overrides(r#"{"canals": {"cost": 0.2}}"#).unwrap();
        assert!(over.canals.enabled && over.canals.cost == 0.2 && over.tree == default_params().tree);
    }
}

// ---------------------------------------------------------------- setting a parameter by name

/// A value as typed: JSON where it parses as JSON (`2.5`, `true`, `[1,2]`), else
/// a plain word (`commons`).
pub fn parse_value(s: &str) -> serde_json::Value {
    serde_json::from_str(s).unwrap_or_else(|_| serde_json::Value::String(s.to_string()))
}

fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut diag = row[0];
        row[0] = i;
        for j in 1..=b.len() {
            let next = (row[j] + 1).min(row[j - 1] + 1).min(diag + (a[i - 1] != b[j - 1]) as usize);
            diag = row[j];
            row[j] = next;
        }
    }
    row[b.len()]
}

/// The known names closest to a misspelt one: a few letters off, or one inside the other.
fn near_matches<'a>(bad: &str, known: &[&'a str]) -> Vec<&'a str> {
    let len = bad.chars().count();
    let limit = (len / 3).clamp(2, 3).min(len.saturating_sub(1));
    let mut scored: Vec<(usize, &str)> = known
        .iter()
        .filter_map(|&k| {
            let d = edit_distance(bad, k);
            // the one-letter parameters W and H are inside most words: a name counts from three letters
            let inside = bad.len() >= 3 && (k.contains(bad) || (k.len() >= 3 && bad.contains(k)));
            (d <= limit || inside).then_some((d, k))
        })
        .collect();
    scored.sort();
    // land: with a name a letter or two off, a shorter name that merely sits inside
    // the misspelt one (`land` in `land_thetta`) is noise, and is not offered
    if scored.iter().any(|&(d, _)| d <= limit) {
        scored.retain(|&(d, k)| d <= limit || k.contains(bad));
    }
    scored.into_iter().take(6).map(|(_, k)| k).collect()
}

/// serde's refusal in the words of the command line. Its message for a field a
/// struct does not have lists the fields it does have, between backticks, which
/// is where the near matches come from.
fn explain(key: &str, value: &serde_json::Value, msg: &str) -> String {
    let Some(rest) = msg.strip_prefix("unknown field `") else {
        return format!("--set {key}={value}: {msg}");
    };
    let bad = rest.split('`').next().unwrap_or("");
    let listed = rest.split_once("expected").map_or("", |(_, tail)| tail);
    let known: Vec<&str> = listed.split('`').skip(1).step_by(2).collect();
    let parts: Vec<&str> = key.split('.').collect();
    let owner = parts.iter().position(|p| *p == bad).map(|d| parts[..d].join(".")).unwrap_or_default();
    let place = if owner.is_empty() { String::new() } else { format!(" in {owner}") };
    let near = near_matches(bad, &known);
    if known.is_empty() {
        format!("--set {key}: there is no parameter {bad:?}{place}")
    } else if near.is_empty() {
        format!("--set {key}: there is no parameter {bad:?}{place}. The parameters{place} are: {}", known.join(", "))
    } else {
        format!("--set {key}: there is no parameter {bad:?}{place}. Did you mean {}?", near.join(" or "))
    }
}

/// `base` with the field at the dotted path `key` set to `value`. The change is
/// made to the JSON form and read back, so every field serde knows can be set and
/// a wrong name or a wrong type is refused in serde's own words.
pub fn set_field<T: Serialize + serde::de::DeserializeOwned>(base: &T, key: &str, value: &serde_json::Value) -> Result<T, String> {
    let mut doc = serde_json::to_value(base).map_err(|e| format!("--set {key}: {e}"))?;
    let parts: Vec<&str> = key.split('.').collect();
    if parts.iter().any(|p| p.is_empty()) {
        return Err(format!("--set {key}: not a parameter name"));
    }
    let mut cur = &mut doc;
    for (d, part) in parts.iter().enumerate() {
        let Some(obj) = cur.as_object_mut() else {
            return Err(format!("--set {key}: {} is a single value, not a group of parameters", parts[..d].join(".")));
        };
        if d + 1 == parts.len() {
            obj.insert(part.to_string(), value.clone());
            break;
        }
        // a mechanism left at its default is not written out: start it from there
        cur = obj.entry(part.to_string()).or_insert_with(|| serde_json::json!({}));
    }
    // a setting retired in stage 5 of the pass over the rules is refused by
    // what it became, not as a name nobody has heard of
    if let Some(why) = retired(&doc) {
        return Err(format!("--set {key}: {why}"));
    }
    serde_json::from_value(doc).map_err(|e| explain(key, value, &e.to_string()))
}
