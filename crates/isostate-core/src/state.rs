//! The simulation state: everything a run holds, as one struct of arrays.
//!
//! The port's fields keep their first short names (`use` became `land_use`, a Rust keyword).
//! Per-town arrays have length `T_max`, per-cell arrays length `N`, per-firm arrays
//! grow together as permanent IDs are issued. The order table has `F_count` rows.
//! 2D arrays are `Mat` (row-major). The struct is built by
//! `sim::init_state`; every module reads and writes it through free functions.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::mat::Mat;
use crate::observer::{ObserverState, Series};
use crate::transport::Graph;
use crate::world::World;

/// The numbers that justified a firm, kept for the map inspector (`firms.reason_record`).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Reason {
    pub kind: String,
    pub year: i64,
    pub town: usize,
    pub cell: usize,
    pub K: f64,
    pub roi: f64,
    pub margin: f64,
    pub pout: f64,
    /// [good, units per unit of output, delivered price]
    pub inputs: Vec<(usize, f64, f64)>,
    /// [heat per unit, price per unit of heat]
    pub heat: [f64; 2],
    /// [worker-months per unit, wage]
    pub labor: [f64; 2],
    pub rent: f64,
    pub displaced: String,
    pub agglo: f64,
    pub dist: f64,
    pub n_cand: usize,
}

/// A railway under construction (a trunk line between two towns, or a mineral spur).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Project {
    pub a: usize,
    /// The other town; equal to `a` for a spur.
    pub b: usize,
    pub spur: bool,
    /// For a spur: the busy cell it serves.
    pub target: usize,
    /// The town whose market supplies the materials, and whose hands are the
    /// navvies. A railway's or a canal's line buys each material where it can
    /// be had along its way (`buy`), and this is the market town of its middle.
    pub town: usize,
    pub cells: Vec<usize>,
    pub new: Vec<usize>,
    pub need: Vec<f64>,
    pub order: Vec<f64>,
    pub cash: f64,
    pub start: i64,
    pub roi: f64,
    pub cost: f64,
    pub length_km: f64,
    // ---- ways (docs/rules/railways.md)
    /// Whose project this is: `ways::PORT` (0) for none of the ways (none is made now), `ways::RAILWAY`
    /// for the game's.
    pub way: u8,
    /// Months the line takes if the market fills every order; 0 means ten.
    pub months: f64,
    /// What the line is for: `ways::SERVES_TRUNK`, `ways::SERVES_TOWN`, or the
    /// land-use code of the district a branch runs to.
    pub serves: u8,
    /// All the money subscribers have put in so far.
    pub paid_in: f64,
    /// Who put it in: (landlords or households, town, amount).
    pub subs: Vec<(bool, usize, f64)>,
    // ---- canals (docs/rules/canals.md)
    /// Wages paid on every shilling of materials; 0 means three tenths.
    pub wages: f64,
    /// The wages the project paid last month (canals: its navvies are hands
    /// taken from the town that supplies it).
    pub navvy_pay: f64,
    // ---- buying along the way (docs/rules/railways.md, "Where a line buys")
    /// Where this month's order of each material is bought: (good, town, share
    /// of the month's order), chosen by `ways::choose_sellers` for a railway's
    /// or a canal's line. A good not named is bought in `town`.
    pub buy: Vec<(usize, usize, f64)>,
}

impl Project {
    /// The towns good `g` is bought in this month, and the share of the
    /// month's order bought in each.
    pub fn sellers(&self, g: usize) -> Vec<(usize, f64)> {
        let named: Vec<(usize, f64)> = self.buy.iter().filter(|b| b.0 == g).map(|b| (b.1, b.2)).collect();
        if named.is_empty() { vec![(self.town, 1.0)] } else { named }
    }

    /// What a unit of each good costs as this month's order buys it: the
    /// price in each town it is bought in, by the share bought there (length G).
    pub fn prices(&self, price: &Mat) -> Vec<f64> {
        (0..price.cols).map(|g| self.sellers(g).iter().map(|&(t, share)| share * price[(t, g)]).sum()).collect()
    }
}

/// One opened line: (year, a, b, km) in Python; b is -1 for a spur.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct RailOpened {
    pub year: f64,
    pub a: usize,
    pub b: i64,
    pub km: f64,
}

/// A news item. Optional fields are left out of the JSON when absent; the field
/// order is the key order the Python dicts are built in.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Event {
    pub year: f64,
    pub kind: String,
    pub clock: String,
    pub weight: f64,
    pub title: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub town: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell2: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tech: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firm: Option<usize>,
    // chronicle: both absent unless `chronicle.enabled`
    /// Why this is news: the test, the number and what it was held against.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<crate::chronicle::Why>,
    /// Whether a history of the decade would keep this item (`chronicle::rank`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kept: Option<bool>,
}

impl Event {
    /// An event with the fields every event has; set the optional ones afterwards.
    pub fn new(year: f64, kind: &str, weight: f64, title: String, text: String) -> Event {
        Event { year, kind: kind.to_string(), clock: "live".to_string(), weight, title, text, ..Event::default() }
    }
}

/// What one month did, for the observer (`st["month_stats"]`).
#[derive(Clone, Debug, Default)]
pub struct MonthStats {
    pub prod: Vec<f64>,
    /// Each method's runs this month, summed over its works: its make of its
    /// named output while every method has one output at a yield of 1.
    pub method_out: Vec<f64>,
    pub hh_got: Mat,
    pub lord_got: Mat,
    pub hh_spend: f64,
    pub lord_spend: f64,
    pub urban_rent: f64,
    pub employment: Vec<f64>,
    /// Where the hands were employed that month, before a district
    /// can change market or a works can close at the turn of the year.
    pub ex_labor_by_town: Vec<f64>,
    pub firm_labor_by_town: Vec<f64>,
    pub ex_labor_by_sector: Vec<f64>,
    pub firm_labor_by_method: Vec<f64>,
    pub heat_use: Vec<f64>,
    pub supply: Vec<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct State {
    /// Monthly market reports and public mineral proofs, empty until play begins.
    pub market_news: Option<Box<crate::market_news::MarketNews>>,
    pub world: World,
    pub N: usize,
    pub T_max: usize,

    // ---------------- towns
    pub town_active: Vec<bool>,
    pub town_node: Vec<usize>,
    pub town_founded: Vec<i64>,
    pub town_new: Vec<bool>,
    pub town_name: Vec<String>,
    pub used_names: BTreeSet<String>,
    pub pop: Vec<f64>,

    // ---------------- cells
    /// Dominant use for the map (`land::USE_*` and `uses`); Python's `st["use"]`.
    pub land_use: Vec<u8>,
    /// The numbers of the land uses after the content's sectors, and every
    /// use's name (`land::Uses::of`, set when the run is made).
    pub uses: crate::land::Uses,
    pub cover: Vec<f64>,
    /// 0 none, 1 track, 2 road, 3 turnpike.
    pub road: Vec<u8>,
    pub rail: Vec<u8>,
    pub road_quiet: Vec<i64>,
    pub firm_at: Vec<i64>,
    pub cell_K_share: Vec<f64>,
    pub land_rent_only: Vec<f64>,
    pub derelict_timer: Vec<i64>,
    pub cell_rent: Vec<f64>,
    pub cell_flow: Vec<f64>,
    pub traffic: Vec<f64>,
    pub urban: Vec<bool>,
    pub urban_res: Vec<f64>,
    pub water: Vec<bool>,

    // ---------------- firms
    pub F_count: usize,
    pub f_alive: Vec<bool>,
    /// The steps of each works (`works::Steps`); read its method and output
    /// through `State::method` and `State::output`.
    pub f_steps: Vec<crate::works::Steps>,
    pub f_cell: Vec<usize>,
    pub f_town: Vec<usize>,
    pub f_born: Vec<i64>,
    pub f_died: Vec<i64>,
    pub f_loss_years: Vec<i64>,
    pub f_parent: Vec<i64>,
    pub f_K: Vec<f64>,
    /// The shops each works stands for (`State::shops`): one for a named
    /// works, the number that have joined it for a counted one (`works::join`,
    /// docs/rules/works.md, L).
    pub f_shops: Vec<f64>,
    /// The capacity still on order of the shops that joined each counted
    /// works (`works::join`): their building does not hold back the shops
    /// already at work (`works::own_order`).
    pub f_joined: Vec<f64>,
    pub f_order_K: Vec<f64>,
    pub f_cash: Vec<f64>,
    pub f_rent: Vec<f64>,
    pub f_u: Vec<f64>,
    pub f_fill: Vec<f64>,
    pub f_prod: Vec<f64>,
    pub f_profit_acc: Vec<f64>,
    pub f_out_acc: Vec<f64>,
    pub f_cost_m: Vec<f64>,
    pub f_labor: Vec<f64>,
    /// Capital goods still on order. One row per works ever founded, including
    /// closed works, indexed by permanent id. A preallocated table also works.
    pub f_order: crate::mat::FirmOrders,
    pub f_name: Vec<String>,
    pub f_reason: Vec<Reason>,
    pub new_firms_year: Vec<usize>,
    pub closed_year: Vec<usize>,

    // ---------------- money and markets
    pub hh_cash: Vec<f64>,
    pub lord_cash: Vec<f64>,
    pub merch_cash: Vec<f64>,
    /// What purses owe, each to a named lender, in order of borrower and then
    /// lender (`money::pay`, docs/rules/money.md).
    pub debts: Vec<crate::money::Debt>,
    pub hh_income: Vec<f64>,
    pub lord_income: Vec<f64>,
    pub hh_income_prev: Vec<f64>,
    pub lord_income_prev: Vec<f64>,
    pub fund_cash: f64,
    pub issued: f64,
    /// (T, G)
    pub price: Mat,
    /// Whether each good has a price in each town (`t * G + g`), worked out at
    /// the start of each month (`prices::priced`); empty before the first.
    pub priced: Vec<bool>,
    pub pexp: Mat,
    /// (NS + 1, N): each cell's land shares by sector; the last row is wild land.
    pub lam: Mat,
    pub inv: Mat,
    pub outflow: Mat,
    pub fill: Mat,
    pub wage: Vec<f64>,
    pub tools_mult: Vec<f64>,
    pub imp_pc: Vec<f64>,
    pub urban_rent: Vec<f64>,
    pub urban_pop: Vec<f64>,
    pub ag_labor: Vec<f64>,
    pub ind_labor: Vec<f64>,
    pub y_ratio: Vec<f64>,

    // ---------------- knowledge
    /// (T, NT)
    pub know: Mat,
    pub tech_year: Vec<i64>,
    pub tech_town: Vec<i64>,
    /// How each idea came (`tech::WAYS`): known at the start, found on the
    /// island, by sea or by hand; 0 until it comes. Read by no rule; the
    /// record keeps it (`tech_way` in `run.bin`).
    pub tech_way: Vec<u8>,
    pub t_pump: usize,
    pub t_wagon: usize,
    pub t_rail: usize,
    pub t_husb: usize,
    pub t_fmach: usize,
    pub forestry_sector: usize,
    pub method_Q: Vec<f64>,
    pub method_A: Vec<f64>,

    // ---------------- accumulators
    pub y_acc: Vec<f64>,
    pub price_acc: Mat,
    pub wage_acc: Vec<f64>,
    pub town_prod: Mat,
    pub town_prod_year: Mat,
    pub cumprod: Vec<f64>,
    /// (T, T): weight carted from town i to town j this year.
    pub trade_F: Mat,
    pub trade_F_year: Mat,
    pub food_min_acc: Vec<f64>,
    pub projects: Vec<Project>,
    pub cell_flow_year: Vec<f64>,
    pub rail_opened: Vec<RailOpened>,
    pub m_rent: f64,
    pub m_invest: f64,
    pub m_merch_margin: f64,
    pub m_trade_value: f64,

    // ---------------- extractive units (cell, sector) used by the monthly loop
    pub ex_cell: Vec<usize>,
    pub ex_sector: Vec<usize>,
    pub ex_town: Vec<usize>,
    pub ex_lam: Vec<f64>,
    pub ex_field: Vec<f64>,
    /// What carting a run of the unit's output to its market costs: each
    /// output's carriage times its yield, summed (`land::update_land_use`).
    pub ex_tau: Vec<f64>,
    pub ex_Lprev: Vec<f64>,
    pub ex_labor: Vec<f64>,
    pub ex_out: Vec<f64>,

    // ---------------- transport (land::update_transport)
    pub graph: Graph,
    /// (T, N): path cost from each town to every cell.
    pub dist: Mat,
    /// Predecessor tree of each town's shortest paths (`transport::NO_PRED` at roots;
    /// empty for inactive towns).
    pub pred: Vec<Vec<i64>>,
    /// The cells each town's search settled, nearest first (not in Python, which
    /// sorts by distance where it needs this order).
    pub settle: Vec<Vec<u32>>,
    /// Market town of each cell, -1 for none.
    pub catch: Vec<i64>,
    pub dcatch: Vec<f64>,
    pub town_cost: Mat,
    /// (G, N): delivered price of each good at each cell relative to its town price.
    pub delta: Mat,

    // ---------------- sim::after_transport and firms::update_productivity
    pub town_cells: Vec<Vec<usize>>,
    pub any_counts: Vec<f64>,
    pub cell_firms: Vec<f64>,
    /// (M, N), kept by row where it is not nought (`firms::SameCounts`)
    pub same_counts: crate::firms::SameCounts,

    // ---------------- land::update_land_use
    /// (NS, N)
    pub bids: Mat,
    pub cell_urban_rent: Vec<f64>,
    pub urban_density: f64,

    // ---------------- written by econ::step_month
    pub month_stats: MonthStats,
    pub subcost: Vec<f64>,
    pub food_ratio: Vec<f64>,

    // ---------------- written by sim::yearly
    pub pbar: Mat,
    pub wbar: Vec<f64>,
    pub prev_catch: Vec<i64>,
    pub cell_labor: Vec<f64>,
    pub migration_flow: Mat,

    // ---------------- written by sim::run
    pub cumprod_1750: Vec<f64>,
    /// (NT, G): discovery thresholds with the "xN" multiples resolved.
    pub disc_X0: Mat,
    pub cpi_basket: Vec<f64>,
    pub cpi_base_prices: Vec<f64>,
    pub wage_base: f64,
    pub money_start: f64,
    pub money_now: f64,

    // ---------------- the observer's registry and memory (never read by the sim)
    pub series: Series,
    pub obs: ObserverState,

    /// (T, G): what each town's buyers asked for last month (households, landlords,
    /// works, mines, building and railway orders), whether or not they got it.
    pub requests: Mat,
    /// What the month's line leaves the next (docs/rules/prices.md): a month at
    /// home's price, the year's line (a year's means of what each works' run
    /// cost, of the hand's and the fixed ways, and of what was sent between
    /// towns), and what each town's works expect of the land's goods.
    pub line_was: crate::line::Was,
    /// The month's line (docs/rules/prices.md): made at the start of every
    /// month from what is and what the last left (`line_was`), and kept in no save.
    pub line: crate::line::Line,

    // ---------------- prices (see prices.rs). The anchors, and the rest for
    // probes and tests.
    /// (T, G): the slow anchor of each town's price of each good, moved by the
    /// port's price rule; the price stands above or below it with the stock.
    pub price_anchor: Mat,
    /// A probe sets this to have `month_requests` and `month_sold` kept.
    pub watch_markets: bool,
    /// (T, G): what each town's buyers asked for last month, and what they got.
    pub month_requests: Mat,
    pub month_sold: Mat,
    /// A probe sets this to have each town's merchants' month kept in
    /// `month_merchants`, (T, `econ::MERCHANT_TERMS`): their income split into its terms.
    pub watch_merchants: bool,
    pub month_merchants: Mat,
    /// (G, `econ::MERCHANT_TERMS`): the same over the island, good by good.
    pub month_merchants_goods: Mat,
    /// A test sets this to find each town's wage by the Python's plain bisection,
    /// every midpoint evaluated, with no Newton steps to say where the root is.
    pub plain_bisection: bool,
    /// The latest market, only in a diagnostic build. No history in a game.
    #[cfg(feature = "wage-trace")]
    pub wage_trace: Vec<crate::econ::WageTrace>,

    // ---------------- engel
    /// What the observer keeps for the chained price index and the budget shares.
    pub engel: crate::engel::EngelState,

    // ---------------- the far cost (empty until the first year's turn)
    /// The households' budget shares by need, and `c` on every land square: a
    /// reading nothing reads (docs/rules/far-cost.md).
    pub far: crate::far::FarState,

    // ---------------- machines
    /// (T, NS * machines::SLOTS): the share of each land sector in each town
    /// worked by machines now standing (of its farms or pits, each counted by
    /// what it makes with no machine), one column per use (`machines::uses`);
    /// -1 in a town not yet founded.
    pub machine_stock: Mat,
    /// The ramp on the ceiling of the land machines' quality (`machines.ramp`,
    /// a stand-in): what it adds to `machines.quality_cap` in the year now
    /// running, set at each year's turn from 1901. Nothing while the ramp is off.
    pub machine_cap_lift: f64,

    // ---------------- harvest (all empty while `harvest.enabled` is off)
    /// (NS, N): what each sector's land in each cell yields in the year now
    /// running, against an average year. Empty during the warm-up.
    pub harvest_mult: Mat,
    /// The country's harvest in the year now running (the mean over all farmland), and each town's.
    pub harvest_now: f64,
    pub harvest_town_now: Vec<f64>,
    /// The same for the year just finished: what the record and the live view show.
    pub harvest_year: f64,
    pub harvest_town: Vec<f64>,
    /// The country's harvest in every year so far.
    pub harvest_past: Vec<f64>,
    /// The last year a dearth was announced.
    pub harvest_dearth_year: i64,

    // ---------------- chronicle (empty unless `chronicle.enabled`)
    /// What the chronicle remembers of towns between years.
    pub chron: crate::chronicle::ChronicleState,

    // ---------------- works: the life cycle
    /// The share of its cell each works pays rent on: the most land it has taken so far.
    pub works_lease: Vec<f64>,
    /// The share of its plant's hands each works keeps ground for, with the
    /// ground by method (`works::by_method`, `works::settle_ground`): 1 until
    /// machines take some of their tasks. Empty while the rule is off.
    pub works_hands: Vec<f64>,
    /// Whether each works' ground is floor let in the blocks of its town
    /// (`works::in_blocks`, docs/rules/works.md part J; `works::floor_in_books`),
    /// and so counts in `cell_floor`, not in `cell_K_share`. Empty while the rule is off.
    pub works_floor: Vec<bool>,
    /// By cell: the floor of its house blocks let to works (part J), as a share
    /// of the cell's ground, as `cell_K_share` is of the works' yards. It takes
    /// room from the houses as a yard does. Empty while the rule is off.
    pub cell_floor: Vec<f64>,

    // ---------------- railways (docs/rules/railways.md; empty while `railways` is off)
    /// What the game's railway promoters remember: pairs joined, places refused,
    /// every line opened and each year's figures.
    pub rw: crate::ways::WayBook,

    // ---------------- carting (docs/rules/carting.md; empty while `carting` is off)
    /// The carting bill of the month so far, by town: cells to market, works'
    /// inputs and output, and the trade each town sent out.
    pub cart_bill: Vec<f64>,
    /// Hands at work carting this month, by town.
    pub carters: Vec<f64>,
    /// Months counted into the year being added up at the end of `cart_years`.
    pub cart_months: usize,
    /// One entry per twelve months since the warm-up began: the year's carting
    /// bill and its carters (each summed over the months), whole country.
    pub cart_years: Vec<(f64, f64)>,

    // ---------------- people (docs/rules/people.md; all empty while `P.people` is off)
    /// The rate of increase each town had last year.
    pub pp_growth: Vec<f64>,
    /// People who have left the island so far.
    pub pp_emigrants: f64,
    /// Towns founded under these rules, and why.
    pub pp_foundings: Vec<crate::peopling::Founding>,
    /// The year each town last gave people to a founding, or was founded itself.
    pub pp_gave: Vec<i64>,
    /// Each cell's path cost to its market before this year's catchments were worked out.
    pub pp_dcatch_was: Vec<f64>,
    /// The share of each town's people who came to it, or left it, with their
    /// cells when this year's catchments were worked out (the larger of the two).
    /// The chronicle reads it: a town whose district was redrawn is not set
    /// against what it was before.
    pub pp_moved: Vec<f64>,
    /// Stream 8: the names of towns founded under these rules.
    pub pp_rng: Option<crate::rng::Rng>,
    /// For tests and scenarios: a cell where a town is to be founded this year,
    /// whatever the founding rule would say of its district.
    pub pp_found_next: Option<usize>,
    /// the name given by hand to the town ordered in `pp_found_next`, if any
    /// (`edits::Edit::NameOrderedTown`): it is founded under it
    pub pp_found_name: Option<String>,
    // ---------------- towns: kept town ground (empty until the first year's ground is laid)
    /// The year each cell joined its town (0: not town ground).
    pub town_built: Vec<i64>,
    /// The people each town cell has room for this year, works on it allowed for.
    pub town_room: Vec<f64>,
    /// Each town's cells in the order they joined, the centre first.
    pub town_ground: Vec<Vec<usize>>,
    /// The most town people each town has had (cut back when it gives up ground).
    pub town_peak: Vec<f64>,
    /// Years in a row each town has had fewer people than `towns.empty` of that.
    pub town_low_years: Vec<i64>,
    /// What each town cell would pay a month if houses stood on all of it (what
    /// a works there bids against).
    pub town_ground_rent: Vec<f64>,

    // ---------------- mines (docs/rules/mines.md)
    /// The extractive sectors in the content's order: row r of the tables below
    /// is sector `mine_sectors[r]`.
    pub mine_sectors: Vec<usize>,
    /// `[r * N + cell]`: the year the working there was opened (0: none is open),
    /// and the year the last one there was abandoned (0: never, or during the
    /// warm-up, which the map is not told of).
    pub mine_opened: Vec<i32>,
    pub mine_left: Vec<i32>,
    /// `[r * N + cell]`: the years running the working there has stood idle.
    pub mine_idle: Vec<u8>,
    /// `[r * N + cell]`: the cell of the pit head that works this cell's deposit, or -1.
    pub mine_head: Vec<i32>,
    /// `[r * N + cell]`: everything raised at the pit head on this cell so far (its spoil heap).
    pub mine_heap: Vec<f64>,
    /// By `r * N + pit head's cell`: the cells whose deposit the working has,
    /// each with its share of what is raised and of the royalty.
    pub mine_districts: BTreeMap<usize, Vec<(usize, f64)>>,
    /// (rows, N): everything raised from each cell's deposit so far, and the
    /// cell's share of what its working raises.
    pub mine_dug: Mat,
    pub mine_share: Mat,
    /// (rows, N): the royalty a pit head on each cell is believed to pay before
    /// its crew, in its town's wages a month: the last few years' promise,
    /// smoothed (for a site, from the deposit nobody has within its reach; for a
    /// working, from its lease).
    pub mine_promise: Mat,
    /// (rows, N): the F of each working (`mines.rs`, A): the deposit within its
    /// reach as one richness. 0 where no pit head stands.
    pub mine_rich: Mat,
    /// (rows, N): the share of its cell each working's surface takes this year.
    pub mine_surface: Mat,
    /// (rows, N) each, over the last complete year: mean hands (the sinkers
    /// among them), output and royalty paid.
    pub mine_hands: Mat,
    pub mine_out: Mat,
    pub mine_royalty: Mat,
    /// (3 * rows, N): the same three for the year now running, summed month by
    /// month, and the months counted.
    pub mine_acc: Mat,
    pub mine_months: usize,
    /// One hand's wages at each pit head's market, summed over the same
    /// months as its royalty.
    pub mine_wages: Vec<f64>,
    /// The sinkers each new working in each town has this month, and the year
    /// of the last review (a working it opened is being sunk).
    pub mine_crew_each: Vec<f64>,
    pub mine_year: i64,
    /// FISH (docs/rules/fish.md): the share of its unfished stock each
    /// square's water holds (`fish.rs`); empty until the first year's catch.
    pub fish_stock: Vec<f64>,
    // ---------------- canals (docs/rules/canals.md; all empty while `P.canals` is off)
    /// 1 where a cell has a canal open.
    pub canal: Vec<u8>,
    /// What the canal promoters remember, and what the canals carried.
    pub cn: crate::canals::CanalState,

    // ---------------- accounts (docs/rules/accounts.md; empty while `accounts` is off)
    /// The books: the year now running, and every complete year's. Nothing in
    /// the economy reads them.
    pub acct: crate::accounts::Books,
    /// The gauges read off the books (docs/rules/gauges.md; empty while
    /// `gauges` is off). Nothing in the economy reads them either.
    pub gauges: crate::gauges::Gauges,
    /// The reckoning: what each good costs to make or bring in each town, each
    /// year (docs/rules/reckoning.md; empty while it is off). Nothing in the
    /// economy reads it; the gauges do.
    pub reckoning: crate::reckoning::Reckoning,

    /// crossings (docs/rules/crossings.md; empty while it does not act): the
    /// menders at work this month on the road works, by town (`crossings::take_menders`).
    pub menders: Vec<f64>,
    /// crossings (docs/rules/crossings.md; empty while it does not act): the
    /// table of where ways cross water, the bridges built, the works under way.
    pub xs: crate::crossings::CrossingState,
    /// ports (docs/rules/ports.md; empty while it is off): each shore cell's
    /// berth, the works under way and the berths built.
    pub ports: crate::ports::PortState,

    // ---------------- longrun (docs/rules/longrun.md; empty until the warm-up ends)
    /// The chained cost of living and the wage scale the bounds and the freight ride on.
    pub longrun: crate::longrun::LongrunState,

    // ---------------- the hand (docs/designs/sandbox.md at v0.6.0; nothing while no edit is made)
    /// What edits by hand have made and unmade: the money in it is added to
    /// the right side of the monthly money check (`sim::run_month`).
    pub by_hand: crate::edits::Ledger,

    // ---------------- owners (docs/rules/owners.md)
    /// Each works' shares held by its town's households, its landlords, the
    /// savers' fund and the public; and each year's holdings, for the facts.
    pub owners: crate::owners::OwnersState,

    // ---------------- tasks (docs/rules/tasks.md)
    /// The machines for tasks found, each town's target, and each works'
    /// share of each class its machines hold, their book and their orders.
    pub tasks: crate::tasks::TasksState,

    // ---------------- ground (docs/rules/ground.md; empty while `ground.enabled` is off and until the end of 1900)
    /// What is built up on each town cell, each town's room and its rent a
    /// unit of room, the tramway's year, and each year of the rule.
    pub ground: crate::ground::GroundState,

    // ---------------- linked (docs/rules/gauges.md; empty while `linked.enabled` is off)
    /// The link in hand of the linked cost of living and of what is made, and
    /// the years the next link's window is made from. The observer's alone.
    pub linked: crate::linked::LinkedState,

    // ---------------- joint (docs/rules/joint.md; empty while `joint.enabled` is off, and with no good made together)
    /// The goods made together, the merchants' take of each by town, and what
    /// was thrown away of them, a table a year.
    pub joint: crate::joint::JointState,

    // ---------------- city (docs/rules/ground.md; empty while its rules are off)
    /// Each town's works' hands at the last yearly step, and its works'
    /// productivity factor for the year.
    pub city: crate::city::CityState,

    // ---------------- ages (docs/rules/people.md)
    /// Each town's people by single years of age and their schooling: a town's
    /// people are the sum of its row.
    pub ages: crate::ages::AgesState,

    // ---------------- state (docs/rules/state.md; empty while `state.enabled` is off)
    /// The treasury, the rate on pay, the laws of the schools and the pension,
    /// each town's pupils, teachers and pensioners, and each year of the purse.
    pub purse: crate::purse::PurseState,

    // ---------------- laws by voice (docs/rules/voice.md; empty while laws come by the book)
    /// The answers the voice holds, the years each step has held its support,
    /// the vote, and every step made.
    pub voice: crate::voice::VoiceState,

    // ---------------- traffic (docs/rules/traffic.md; empty while `traffic.enabled` is off)
    /// What each link between two squares carried last year, by which way,
    /// and each year's sums. The observer's alone.
    pub tf: crate::traffic::TrafficState,

    // ---------------- who works (docs/rules/hands.md)
    /// Each town's share of its people in work this year, and each year's count by age.
    pub who_works: crate::who_works::WhoState,

    // ---------------- haulage (docs/rules/haulage.md; empty until the cost graph has the station)
    /// The year the cost graph was last made at the close of, and how each
    /// cell was reached in each town's tree while the railway is a layer of its own.
    pub hl: crate::haulage::HaulageState,

    // ---------------- highways (docs/rules/highways.md; empty while it neither acts nor watches)
    /// The trunk roads and bypasses, the works in hand, and the through traffic watched.
    pub hw: crate::highways::HighwayState,

    // ---------------- frontier (docs/rules/frontier.md; empty while `frontier.enabled` is off)
    /// Each town's share of free land within its reach, as the year's people were reckoned.
    pub frontier: crate::frontier::FrontierState,

    // ---------------- immigration (docs/rules/immigration.md; empty while it is off)
    /// The settlers who came to each town this year, and each year's for the island.
    pub immigration: crate::immigration::ImmigrationState,
    // ---------------- care (docs/rules/care.md; empty while `care.enabled` is off)
    /// What the watcher of care keeps of each year: its hands, its spending
    /// and its price. The observer's alone.
    pub care: crate::care::CareState,
    // ---------------- squares (docs/rules/squares.md; empty while `squares.enabled` is off)
    /// Squares of 125 m in every cell with something built: each square's
    /// tenant and the year it was taken, and each works' and working's squares.
    /// Read by no rule.
    pub sq: crate::squares::SquareBook,
    // ---------------- courses (docs/rules/courses.md; empty while `courses.enabled` is off)
    /// Which ways the carts wore, each cell's place and each way's course,
    /// kept for the squares and the record. Read by no rule.
    pub wc: crate::courses::CourseBook,
    // ---------------- by month (src/by_month.rs)
    /// Each works' month and the months of books it holds, and the last
    /// twelve months' prices and wages its review reads.
    pub bm: crate::by_month::ByMonth,
    // ---------------- the railway's course (docs/rules/railways.md; empty while the roads' courses are not kept)
    /// Each cell's railway point and its level, each link's course, its
    /// formation and its quantities. Read by no rule.
    pub rc: crate::rail_course::RailBook,
}
