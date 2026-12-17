//! A watcher in the sweep: the faults of a run, checked by code, and its
//! labour report (`sweep --faults`). `docs/rules/faults.md` is the longer
//! account, and says what counts as a fault, each bound and why, and the
//! report's columns.
//!
//! It is not a rule. It has no field in `Params`, it reads the state and the
//! books and never writes, and nothing in a run reads it. The sweep's
//! `one_run` calls it after each month (`Watcher::month`: the money, the
//! purses and the month's hands, which no year keeps) and after each year's
//! end (`Watcher::year`: everything else, from the books just closed), and
//! once the run is finished (`Watcher::finish`: the pay by class, which the
//! reckoning writes again at every year's end, read in its final form).
//!
//! The detectors are plain functions of a year's table (`YearTable`), so that
//! a test can plant a fault in a table and see it found (`tests/faults.rs`).

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use isostate_globe::m;

use crate::accounts::{Flow, GOODS_FIELDS, KG, KM, KMO, METHOD_FIELDS};
use crate::content::Content;
use crate::sim::{RunResult, Sim};

// ---------------------------------------------------------------- the bounds (faults.md, "What counts as a fault")

/// The month's drift over the money stock above this is a fault (the run stops at 1e-6).
pub const MONEY_DRIFT: f64 = 1e-9;
/// A purse below nought by more than this share of the island's money is a fault.
pub const PURSE_FLOOR: f64 = 1e-9;
/// Each of the books' three balances above this is a fault (`tests/accounts.rs`).
pub const BOOKS_BOUND: f64 = 1e-9;
/// An output heavier than its materials by more than this ratio is a fault.
pub const MASS_BOUND: f64 = 1.02;
/// A year's make or price under this share of the year before's is a fall.
pub const FALL: f64 = 0.1;
/// A fall in make is read only where the year before's make was this share of the island's at least ...
pub const FALL_SHARE: f64 = 0.01;
/// ... and this many units at least (a unit a month).
pub const FALL_UNITS: f64 = 12.0;
/// A good is wanted when the town's buyers asked for this many units a year at least (a unit a month) ...
pub const WANTED_UNITS: f64 = 12.0;
/// ... and bought none: no more than this share of what they asked.
pub const WANTED_NONE: f64 = 1e-9;
/// A spell of this many years running is a fault.
pub const WANTED_YEARS: i64 = 5;
/// A price gap above the carriage by more than a tenth of it is a fault.
pub const APART: f64 = 1.1;
/// The labour report's rows: every tenth year from the first, and the last.
pub const LABOUR_EVERY: i64 = 10;
/// The methods named as taking mass from air or water, and not read for mass:
/// beer is nine parts in ten water from the well; fertiliser's nitrogen is
/// taken from the air.
pub const AIR_OR_WATER: [&str; 3] = ["brewhouse", "steam_brewery", "nitrogen_works"];
/// The goods whose methods' hands are counted as services, not works.
pub const SERVICE_GOODS: [&str; 2] = ["services", "care"];

// ---------------------------------------------------------------- what is found

/// The kinds of fault, in the order the summary gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    MoneyDrift,
    Purse,
    Books,
    MassCard,
    MassRun,
    FallOutput,
    FallPrice,
    Wanted,
    Apart,
}

impl Kind {
    pub const ALL: [Kind; 9] =
        [Kind::MoneyDrift, Kind::Purse, Kind::Books, Kind::MassCard, Kind::MassRun, Kind::FallOutput, Kind::FallPrice, Kind::Wanted, Kind::Apart];

    /// Its word in `faults.csv`.
    pub fn word(self) -> &'static str {
        match self {
            Kind::MoneyDrift => "money_drift",
            Kind::Purse => "purse",
            Kind::Books => "books",
            Kind::MassCard => "mass_card",
            Kind::MassRun => "mass_run",
            Kind::FallOutput => "fall_output",
            Kind::FallPrice => "fall_price",
            Kind::Wanted => "wanted",
            Kind::Apart => "apart",
        }
    }

    pub fn from_word(w: &str) -> Option<Kind> {
        Kind::ALL.iter().copied().find(|k| k.word() == w)
    }

    /// Whether a larger value is the worse (a drift, a ratio over a bound,
    /// years); otherwise the smaller is (a fall's ratio, a purse's money).
    pub fn high_is_bad(self) -> bool {
        !matches!(self, Kind::Purse | Kind::FallOutput | Kind::FallPrice)
    }

    /// Whether the books are needed to read it.
    pub fn needs_books(self) -> bool {
        matches!(self, Kind::Books | Kind::MassRun | Kind::FallOutput | Kind::FallPrice | Kind::Wanted | Kind::Apart)
    }
}

/// One fault in one place in one year.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub kind: Kind,
    /// None for the card, which has no year.
    pub year: Option<i64>,
    pub town: String,
    /// The good, the method, the purse.
    pub what: String,
    pub value: f64,
    pub bound: f64,
    /// The years it covers: 1, but for a spell (a good wanted, prices apart),
    /// its length.
    pub years: i64,
}

impl Found {
    /// How far past its bound, the larger the worse, for ranking a kind's cases.
    pub fn badness(&self) -> f64 {
        if self.kind == Kind::Purse {
            -self.value
        } else if self.kind.high_is_bad() {
            self.value / self.bound.max(1e-300)
        } else {
            self.bound / self.value.max(1e-300)
        }
    }
}

/// What the watcher found in one run.
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub found: Vec<Found>,
    /// The run's worst of what is always measured, a fault or not: the
    /// money's drift, each of the books' balances, the mass in the run.
    pub measured: Vec<Found>,
    /// The kinds it could not read, with why.
    pub not_read: Vec<(Kind, String)>,
    pub labour_cols: Vec<String>,
    /// A row for each tenth year and the last: the year, then the columns.
    pub labour: Vec<(i64, Vec<f64>)>,
}

// ---------------------------------------------------------------- a year's table

/// What the detectors read of a year: the books' goods by town, its flows,
/// and the mass made and used by method. Every vector by town and good is
/// `[town * G + good]`.
#[derive(Clone, Debug, Default)]
pub struct YearTable {
    pub year: i64,
    pub town: Vec<String>,
    /// The town stands this year.
    pub alive: Vec<bool>,
    pub founded: Vec<i64>,
    pub good: Vec<String>,
    /// Whether the good is carried between towns at all (`traded`).
    pub traded: Vec<bool>,
    pub weight: Vec<f64>,
    pub made: Vec<f64>,
    /// Every buyer's line added up.
    pub bought: Vec<f64>,
    pub asked: Vec<f64>,
    /// The mean of the twelve month-end prices.
    pub price: Vec<f64>,
    /// Stock at the end of every month of the year.
    pub stocked: Vec<bool>,
    /// The good could be had: a method that makes it is known on the island,
    /// or the town's district could yield it. Read only for a good wanted and
    /// bought by nobody, true elsewhere.
    pub could: Vec<bool>,
    pub flows: Vec<Flow>,
    /// By method: its name, and the tonnes it made and the tonnes of material
    /// its works used (None where it is not read for mass).
    pub method: Vec<String>,
    pub method_mass: Vec<Option<(f64, f64)>>,
}

impl YearTable {
    /// A table of `towns` towns and `goods` goods, everything nothing (for the tests).
    pub fn empty(year: i64, towns: &[&str], goods: &[&str]) -> YearTable {
        let n = towns.len() * goods.len();
        YearTable {
            year,
            town: towns.iter().map(|s| s.to_string()).collect(),
            alive: vec![true; towns.len()],
            founded: vec![i64::MIN; towns.len()],
            good: goods.iter().map(|s| s.to_string()).collect(),
            traded: vec![true; goods.len()],
            weight: vec![1.0; goods.len()],
            made: vec![0.0; n],
            bought: vec![0.0; n],
            asked: vec![0.0; n],
            price: vec![0.0; n],
            stocked: vec![false; n],
            could: vec![true; n],
            flows: Vec::new(),
            method: Vec::new(),
            method_mass: Vec::new(),
        }
    }

    pub fn T(&self) -> usize {
        self.town.len()
    }

    pub fn G(&self) -> usize {
        self.good.len()
    }

    /// The island's make of each good.
    pub fn island_made(&self) -> Vec<f64> {
        let G = self.G();
        let mut out = vec![0.0; G];
        for t in 0..self.T() {
            for g in 0..G {
                out[g] += self.made[t * G + g];
            }
        }
        out
    }
}

// ---------------------------------------------------------------- the detectors

/// A town's make or price under a tenth of the year before's (faults.md, 3).
/// `first_make[g]` is the first year the island made good g.
pub fn falls(prev: &YearTable, now: &YearTable, first_make: &[i64]) -> Vec<Found> {
    let mut out = Vec::new();
    let G = now.G();
    let island = prev.island_made();
    for t in 0..now.T().min(prev.T()) {
        // a town's first year, and a town that has gone, are not read
        if !(now.alive[t] && prev.alive[t]) || now.founded[t] >= prev.year {
            continue;
        }
        for g in 0..G {
            if first_make.get(g).is_none_or(|&y| y >= prev.year) {
                continue;
            }
            let k = t * G + g;
            let (m0, m1) = (prev.made[k], now.made[k]);
            if m0 >= (FALL_SHARE * island[g]).max(FALL_UNITS) && m1 < FALL * m0 {
                out.push(Found { years: 1, kind: Kind::FallOutput, year: Some(now.year), town: now.town[t].clone(), what: now.good[g].clone(), value: m1 / m0, bound: FALL });
            }
            let dealt = |x: &YearTable| x.made[k] > 0.0 || x.bought[k] > 0.0;
            let (p0, p1) = (prev.price[k], now.price[k]);
            if dealt(prev) && dealt(now) && p0 > 0.0 && p1.is_finite() && p1 < FALL * p0 {
                out.push(Found { years: 1, kind: Kind::FallPrice, year: Some(now.year), town: now.town[t].clone(), what: now.good[g].clone(), value: p1 / p0, bound: FALL });
            }
        }
    }
    out
}

/// The carriage of a unit of weight over the path from town `a` to town `b`
/// in the year, `freight_at(a) * town_cost[a, b]` as the trade read it,
/// taken back out of the year's flows: what they paid in carriage less the
/// handling on their value, over their quantity times each good's weight.
/// It is the months' own, each weighted by the weight it carried.
pub fn path_costs(t: &YearTable, handling: f64) -> HashMap<(usize, usize), f64> {
    let mut sums: HashMap<(usize, usize), (f64, f64)> = HashMap::new();
    for f in &t.flows {
        let (a, b, g) = (f.from as usize, f.to as usize, f.good as usize);
        let w = t.weight.get(g).copied().unwrap_or(0.0);
        if f.qty > 0.0 && w > 0.0 {
            let e = sums.entry((a, b)).or_default();
            e.0 += f.carting as f64 - handling * f.value as f64;
            e.1 += f.qty as f64 * w;
        }
    }
    sums.into_iter().filter(|(_, s)| s.1 > 0.0).map(|(k, s)| (k, s.0 / s.1)).collect()
}

/// Prices apart by more than carriage (faults.md, 5): for each pair of towns
/// the trade carried anything between, and each good that can be carried,
/// the dearer town's mean price less the cheaper's against the carriage of a
/// unit from the cheaper, where the cheaper held stock all year.
pub fn apart(t: &YearTable, handling: f64) -> Vec<Found> {
    let mut out = Vec::new();
    let G = t.G();
    let paths = path_costs(t, handling);
    let per = |a: usize, b: usize| paths.get(&(a, b)).copied();
    let mut pairs: Vec<(usize, usize)> = t.flows.iter().filter(|f| f.qty > 0.0).map(|f| (f.from.min(f.to) as usize, f.from.max(f.to) as usize)).collect();
    pairs.sort_unstable();
    pairs.dedup();
    for (a, b) in pairs {
        if a == b || !(t.alive.get(a) == Some(&true) && t.alive.get(b) == Some(&true)) {
            continue;
        }
        for g in 0..G {
            if !t.traded[g] {
                continue;
            }
            let (pa, pb) = (t.price[a * G + g], t.price[b * G + g]);
            if !(pa > 0.0 && pb > 0.0 && pa.is_finite() && pb.is_finite()) || pa == pb {
                continue;
            }
            let (cheap, dear) = if pa < pb { (a, b) } else { (b, a) };
            if !t.stocked[cheap * G + g] {
                continue;
            }
            let Some(path) = per(cheap, dear).or_else(|| per(dear, cheap)) else { continue };
            let p0 = t.price[cheap * G + g];
            let tau = path * t.weight[g] + handling * p0;
            if !(tau > 0.0) {
                continue;
            }
            let gap = t.price[dear * G + g] - p0;
            if gap > APART * tau {
                out.push(Found {
                    years: 1,
                    kind: Kind::Apart,
                    year: Some(t.year),
                    town: format!("{} to {}", t.town[cheap], t.town[dear]),
                    what: t.good[g].clone(),
                    value: gap / tau,
                    bound: APART,
                });
            }
        }
    }
    out
}

/// Goods wanted and not on offer (faults.md, 4): the spells running, by town
/// and good, with their first year and length so far.
#[derive(Clone, Debug, Default)]
pub struct Wanting {
    spells: BTreeMap<(usize, usize), (i64, i64, String, String)>,
}

impl Wanting {
    /// The year's table read: spells go on or begin, and those that ended
    /// with five years or more are returned.
    pub fn year(&mut self, t: &YearTable) -> Vec<Found> {
        let G = t.G();
        let mut now: Vec<(usize, usize)> = Vec::new();
        for town in 0..t.T() {
            if !t.alive[town] {
                continue;
            }
            for g in 0..G {
                let k = town * G + g;
                if t.asked[k] >= WANTED_UNITS && t.bought[k] <= WANTED_NONE * t.asked[k] && t.could[k] {
                    now.push((town, g));
                }
            }
        }
        let mut out = Vec::new();
        let ended: Vec<(usize, usize)> = self.spells.keys().copied().filter(|k| now.binary_search(k).is_err()).collect();
        for k in ended {
            if let Some(s) = self.spells.remove(&k) {
                out.extend(spell_found(s));
            }
        }
        for (town, g) in now {
            let e = self.spells.entry((town, g)).or_insert((t.year, 0, t.town[town].clone(), t.good[g].clone()));
            e.1 += 1;
        }
        out
    }

    /// The spells still running when the run ends, with the years they have.
    pub fn close(&mut self) -> Vec<Found> {
        std::mem::take(&mut self.spells).into_values().flat_map(spell_found).collect()
    }
}

fn spell_found((first, n, town, good): (i64, i64, String, String)) -> Option<Found> {
    (n >= WANTED_YEARS).then(|| Found { years: n, kind: Kind::Wanted, year: Some(first), town, what: good, value: n as f64, bound: WANTED_YEARS as f64 })
}

/// Prices apart, written a spell at a time (faults.md, 5): each pair of towns
/// and good apart in years running is one row, at its first year, with the
/// worst year's gap over the carriage and the years it lasted.
#[derive(Clone, Debug, Default)]
pub struct Spells {
    open: BTreeMap<(String, String), (i64, Found)>,
}

impl Spells {
    /// The year's faults of prices apart: spells go on or begin, and those
    /// that ended are returned.
    pub fn year(&mut self, year: i64, found: Vec<Found>) -> Vec<Found> {
        let mut out = Vec::new();
        let mut now: BTreeMap<(String, String), (i64, Found)> = BTreeMap::new();
        for f in found {
            let key = (f.town.clone(), f.what.clone());
            let spell = match self.open.remove(&key) {
                Some((last, mut s)) if last == year - 1 => {
                    s.years += 1;
                    if f.value > s.value {
                        s.value = f.value;
                    }
                    s
                }
                Some((_, s)) => {
                    out.push(s);
                    f
                }
                None => f,
            };
            now.insert(key, (year, spell));
        }
        out.extend(std::mem::replace(&mut self.open, now).into_values().map(|(_, s)| s));
        out
    }

    /// The spells still running when the run ends.
    pub fn close(&mut self) -> Vec<Found> {
        std::mem::take(&mut self.open).into_values().map(|(_, s)| s).collect()
    }
}

/// One purse at a month's end.
#[derive(Clone, Debug, PartialEq)]
pub struct Purse {
    pub what: &'static str,
    pub town: String,
    pub value: f64,
}

/// The purses below nought by more than the floor, against the island's money.
pub fn purses_below(purses: &[Purse], money: f64) -> Vec<&Purse> {
    let floor = -PURSE_FLOOR * money.abs().max(1.0);
    purses.iter().filter(|p| p.value < floor || p.value.is_nan()).collect()
}

/// The purses a fault is read in (faults.md, 1): every town's households,
/// merchants, hauliers' till and houses, the fund, the treasury and each project. The
/// works, the landlords and the families may borrow under the rules.
pub fn purses(sim: &Sim) -> Vec<Purse> {
    let st = &sim.st;
    let name = |t: usize| st.town_name.get(t).cloned().unwrap_or_default();
    let mut out = Vec::new();
    for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
        out.push(Purse { what: "households", town: name(t), value: st.hh_cash[t] });
        out.push(Purse { what: "merchants", town: name(t), value: st.merch_cash[t] });
        if let Some(&v) = st.tasks.cart_till.get(t) {
            out.push(Purse { what: "hauliers' till", town: name(t), value: v });
        }
        if let Some(&v) = st.wants.purse.get(t) {
            out.push(Purse { what: "houses", town: name(t), value: v });
        }
    }
    out.push(Purse { what: "the fund", town: String::new(), value: st.fund_cash });
    out.push(Purse { what: "the treasury", town: String::new(), value: st.purse.treasury });
    for pr in &st.projects {
        let town = if pr.spur || pr.a == pr.b { name(pr.a) } else { format!("{} to {}", name(pr.a), name(pr.b)) };
        out.push(Purse { what: "project", town, value: pr.cash });
    }
    out
}

/// A method's output and the mass of its materials a run at its card, `None`
/// where it is not read for mass: its named output has no mass, it has no
/// material, or it is named as taking mass from air or water.
pub fn card_masses(C: &Content, m: usize) -> Option<(f64, f64)> {
    if AIR_OR_WATER.contains(&C.method_name[m].as_str()) {
        return None;
    }
    C.unit_t.get(C.method_out[m]).copied().flatten()?;
    let out: f64 = C.method_outputs[m].iter().map(|&(g, y)| y * C.unit_t[g].unwrap_or(0.0)).sum();
    let inputs: f64 = (0..C.G).map(|g| C.m_in[(m, g)] * C.unit_t[g].unwrap_or(0.0)).sum();
    (inputs > 0.0).then_some((out, inputs))
}

/// The mass at the card (faults.md, 2): every method's output against its
/// materials at the card, as a new works of the usual size and skill uses
/// them, and fully learnt at `cap`.
pub fn card_mass(C: &Content, cap: f64) -> Vec<Found> {
    let mut out = Vec::new();
    for m in 0..C.M {
        let Some((made, inputs)) = card_masses(C, m) else { continue };
        let factor = |prod| if C.m_fixed_inputs[m] { 1.0 } else { 1.1 / m::powf(prod, 0.35) };
        let points = [("at the card", 1.0), ("new works", factor(C.m_A0[m])), ("fully learnt", factor(cap))];
        for (word, f) in points {
            let ratio = made / (inputs * f);
            if ratio > MASS_BOUND {
                out.push(Found { years: 1, kind: Kind::MassCard, year: None, town: String::new(), what: format!("{}, {word}", C.method_name[m]), value: ratio, bound: MASS_BOUND });
            }
        }
    }
    out
}

/// The mass in the run (faults.md, 2): each method's year, its tonnes made
/// against the tonnes of material its works used. The faults, and the worst
/// method-year whatever it is.
pub fn mass_run(t: &YearTable) -> (Vec<Found>, Option<Found>) {
    let mut out = Vec::new();
    let mut worst: Option<Found> = None;
    for (m, mm) in t.method_mass.iter().enumerate() {
        let Some((made, used)) = *mm else { continue };
        if !(made > 0.0 && used > 0.0) {
            continue;
        }
        let f = Found { years: 1, kind: Kind::MassRun, year: Some(t.year), town: String::new(), what: t.method[m].clone(), value: made / used, bound: MASS_BOUND };
        if worst.as_ref().is_none_or(|w| f.value > w.value) {
            worst = Some(f.clone());
        }
        if f.value > MASS_BOUND {
            out.push(f);
        }
    }
    (out, worst)
}

// ---------------------------------------------------------------- reading the run

/// The labour report's columns, for the content's classes and machines.
pub fn labour_cols(C: &Content) -> Vec<String> {
    let mut cols = vec!["share_work".to_string()];
    cols.extend(crate::tasks::CLASSES.iter().map(|c| format!("machines_{c}")));
    cols.extend(HANDS.iter().map(|h| format!("hands_{h}")));
    for pre in ["pay_hands_", "pay_", "pay_real_"] {
        cols.extend(crate::pay::CLASSES.iter().map(|c| format!("{pre}{c}")));
    }
    cols.extend(C.tasks.uses.iter().map(|u| format!("cost_{}", u.name)));
    cols.push("real_wage_linked".to_string());
    cols
}

/// The groups of hands, in the report's order.
pub const HANDS: [&str; 8] = ["land", "pits", "works", "services", "carting", "ways", "state", "all"];

/// The watcher of one run.
#[derive(Clone, Debug, Default)]
pub struct Watcher {
    books: bool,
    start_year: i64,
    end_year: i64,
    cols: Vec<String>,
    service: Vec<bool>,
    report: Report,
    // the money
    drift_year: Option<Found>,
    drift_worst: Option<Found>,
    purse_year: BTreeMap<(&'static str, String), (f64, f64)>,
    // the hands, summed over the year's months
    hands: [f64; 8],
    months: usize,
    // the years
    prev: Option<YearTable>,
    first_make: Vec<i64>,
    wanting: Wanting,
    apart: Spells,
    mass_worst: Option<Found>,
    books_worst: [Option<Found>; 3],
}

impl Watcher {
    /// Ready to watch a run just started: the card's mass is read here.
    pub fn new(sim: &Sim) -> Watcher {
        let (C, P) = (&sim.content, &sim.params);
        let books = sim.st.acct.on;
        let mut report = Report { labour_cols: labour_cols(C), ..Report::default() };
        report.found.extend(card_mass(C, crate::longrun::learn_cap(P)));
        if !books {
            for k in Kind::ALL.iter().filter(|k| k.needs_books()) {
                report.not_read.push((*k, "not read: the books are off".to_string()));
            }
        }
        let service = (0..C.M).map(|m| SERVICE_GOODS.contains(&C.good_name[C.method_out[m]].as_str())).collect();
        Watcher {
            books,
            start_year: C.start_year,
            end_year: sim.end_year,
            cols: report.labour_cols.clone(),
            service,
            report,
            first_make: vec![i64::MAX; C.G],
            ..Watcher::default()
        }
    }

    /// After each `sim::run_month`: the money's drift, the purses, the month's hands.
    pub fn month(&mut self, sim: &Sim, month: usize) {
        let (st, C, P) = (&sim.st, &sim.content, &sim.params);
        let year = sim.year;
        // the drift, as sim::check_money reads it
        let drift = (st.money_now - (st.money_start + st.issued + st.by_hand.money)).abs() / st.money_now.abs().max(1.0);
        let f = Found { years: 1, kind: Kind::MoneyDrift, year: Some(year), town: String::new(), what: format!("month {}", month + 1), value: drift, bound: MONEY_DRIFT };
        if self.drift_worst.as_ref().is_none_or(|w| drift > w.value) {
            self.drift_worst = Some(f.clone());
        }
        if drift > MONEY_DRIFT && self.drift_year.as_ref().is_none_or(|w| drift > w.value) {
            self.drift_year = Some(f);
        }
        // the purses: the deepest month of the year, for each purse below nought
        let all = purses(sim);
        for p in purses_below(&all, st.money_now) {
            let e = self.purse_year.entry((p.what, p.town.clone())).or_insert((f64::INFINITY, 0.0));
            if !(p.value >= e.0) {
                *e = (p.value, -PURSE_FLOOR * st.money_now.abs().max(1.0));
            }
        }
        // the month's hands, by group
        let ms = &st.month_stats;
        if ms.employment.is_empty() {
            return;
        }
        let digs = |s: usize| C.sector_digs.get(s).copied().unwrap_or(false);
        let by_sector = &ms.ex_labor_by_sector;
        let land: f64 = (0..by_sector.len()).filter(|&s| !digs(s)).map(|s| by_sector[s]).sum();
        let sinkers: f64 = (0..st.ex_cell.len()).map(|u| crate::mines::crew(st, u)).sum();
        let pits: f64 = (0..by_sector.len()).filter(|&s| digs(s)).map(|s| by_sector[s]).sum::<f64>() - sinkers;
        let (mut works, mut services) = (0.0, 0.0);
        for (m, &h) in ms.firm_labor_by_method.iter().enumerate() {
            if self.service.get(m).copied().unwrap_or(false) {
                services += h;
            } else {
                works += h;
            }
        }
        let n = ms.employment.len();
        let count = |f: &dyn Fn(&mut [f64])| -> f64 {
            let mut v = vec![0.0; n];
            f(&mut v);
            v.iter().sum()
        };
        let carting = count(&|v| crate::carting::count_carters(st, P, v));
        let ways = sinkers + count(&|v| crate::canals::count_navvies(st, P, v)) + count(&|v| crate::roads::count_menders(st, P, v));
        let mut state = 0.0;
        if P.state.enabled {
            state += st.purse.teachers.iter().take(n).sum::<f64>();
        }
        if crate::university::on(P) {
            state += st.purse.uni.staff.iter().take(n).sum::<f64>();
        }
        let all_hands: f64 = ms.employment.iter().sum();
        for (acc, v) in self.hands.iter_mut().zip([land, pits, works, services, carting, ways, state, all_hands]) {
            *acc += v;
        }
        self.months += 1;
    }

    /// After each `sim::end_year`: the year's money and purses put down, and
    /// everything the books just closed can show.
    pub fn year(&mut self, sim: &Sim) {
        let year = sim.year - 1;
        if let Some(f) = self.drift_year.take() {
            self.report.found.push(f);
        }
        for ((what, town), (value, bound)) in std::mem::take(&mut self.purse_year) {
            self.report.found.push(Found { years: 1, kind: Kind::Purse, year: Some(year), town, what: what.to_string(), value, bound });
        }
        let table = if self.books { self.books_year(sim, year) } else { None };
        if let Some(t) = &table {
            if let Some(prev) = &self.prev {
                self.report.found.extend(falls(prev, t, &self.first_make));
            }
            for (g, x) in t.island_made().iter().enumerate() {
                if *x > 0.0 && self.first_make[g] == i64::MAX {
                    self.first_make[g] = year;
                }
            }
            let found = apart(t, sim.params.handling);
            let ended = self.apart.year(year, found);
            self.report.found.extend(ended);
            let closed = self.wanting.year(t);
            self.report.found.extend(closed);
            let (found, worst) = mass_run(t);
            self.report.found.extend(found);
            if let Some(w) = worst
                && self.mass_worst.as_ref().is_none_or(|m| w.value > m.value)
            {
                self.mass_worst = Some(w);
            }
        }
        if (year - self.start_year) % LABOUR_EVERY == 0 || year == self.end_year {
            let row = self.labour_row(sim, year);
            self.report.labour.push((year, row));
        }
        self.hands = [0.0; 8];
        self.months = 0;
        if table.is_some() {
            self.prev = table;
        }
    }

    /// The year's table from the books just closed, and the books' balances
    /// put down.
    fn books_year(&mut self, sim: &Sim, year: i64) -> Option<YearTable> {
        let (st, C) = (&sim.st, &sim.content);
        let iy = st.acct.years.last().filter(|y| y.year == year)?;
        // the books' three balances
        let at = |t: usize| st.town_name.get(t).cloned().unwrap_or_default();
        let (bt, bg) = iy.balance_goods_at;
        let balances = [
            (iy.balance_goods, at(bt), format!("goods, {}", C.good_name.get(bg).cloned().unwrap_or_default())),
            (iy.balance_income, String::new(), "incomes paid against received".to_string()),
            (iy.balance_spending, String::new(), "income against spending".to_string()),
        ];
        for (k, (v, town, what)) in balances.into_iter().enumerate() {
            let f = Found { years: 1, kind: Kind::Books, year: Some(year), town, what, value: v, bound: BOOKS_BOUND };
            if self.books_worst[k].as_ref().is_none_or(|w| v > w.value) {
                self.books_worst[k] = Some(f.clone());
            }
            if v > BOOKS_BOUND || v.is_nan() {
                self.report.found.push(f);
            }
        }
        year_table(sim, year)
    }

    /// The labour report's row for the year, but for the pay by class and the
    /// real wage, read at the run's end.
    fn labour_row(&self, sim: &Sim, year: i64) -> Vec<f64> {
        let (st, C) = (&sim.st, &sim.content);
        let mut row = vec![f64::NAN; self.cols.len()];
        let mut set = |name: &str, v: f64| {
            if let Some(i) = self.cols.iter().position(|c| c == name) {
                row[i] = v;
            }
        };
        if self.books
            && let Some(iy) = st.acct.years.last().filter(|y| y.year == year)
        {
            set("share_work", iy.share_work);
        }
        if let Some(ty) = st.tasks.years.last().filter(|y| y.year == year) {
            let K = crate::tasks::K;
            let (mut work, mut held) = ([0.0; crate::tasks::K], [0.0; crate::tasks::K]);
            for k in 0..K {
                work[k] = ty.work[k] + ty.land_work.iter().map(|s| s[k]).sum::<f64>() + ty.cart_work * C.tasks.carting[k];
                held[k] = ty.held[k] + ty.land_held.iter().map(|s| s[k]).sum::<f64>();
            }
            // the lorries hold the carting's hauling
            held[0] += ty.cart_held * ty.cart_work * C.tasks.carting[0];
            for (k, c) in crate::tasks::CLASSES.iter().enumerate() {
                set(&format!("machines_{c}"), if work[k] > 0.0 { held[k] / work[k] } else { f64::NAN });
            }
        }
        if self.months > 0 {
            for (h, v) in HANDS.iter().zip(self.hands) {
                set(&format!("hands_{h}"), v / self.months as f64);
            }
        }
        // each machine's cost a unit over the wage, December's, the median over the towns that know it
        for (u, use_) in C.tasks.uses.iter().enumerate() {
            let mut v: Vec<f64> = (0..st.T_max)
                .filter(|&t| st.town_active[t])
                .filter_map(|t| {
                    let c = st.tasks.cost.get(t)?.get(u).copied()?;
                    let w = st.wage.get(t).copied()?;
                    (c.is_finite() && c > 0.0 && w > 0.0).then_some(c / w)
                })
                .collect();
            set(&format!("cost_{}", use_.name), median(&mut v));
        }
        row
    }

    /// The run is over: the spells still running put down, the run's worsts
    /// kept, and the pay by class and the real wage read from the series in
    /// their final form.
    pub fn finish(mut self, r: &RunResult) -> Report {
        let closed = self.wanting.close();
        self.report.found.extend(closed);
        let closed = self.apart.close();
        self.report.found.extend(closed);
        self.report.measured.extend(self.drift_worst.take());
        self.report.measured.extend(self.books_worst.iter_mut().filter_map(Option::take));
        self.report.measured.extend(self.mass_worst.take());
        let st = &r.state;
        let y0 = r.content.start_year;
        let series: Vec<(usize, &[f64])> = self.cols.iter().enumerate().filter(|(_, c)| c.starts_with("pay_") || *c == "real_wage_linked").filter_map(|(i, c)| st.series.index.get(c).map(|&k| (i, &st.series.data[k][..]))).collect();
        for (year, row) in &mut self.report.labour {
            for &(i, s) in &series {
                row[i] = crate::observer::annual(s, y0, *year);
            }
        }
        self.report
    }
}


/// The year's table from the books just closed (None while the books are off
/// or have not closed the year).
pub fn year_table(sim: &Sim, year: i64) -> Option<YearTable> {
    let (st, C) = (&sim.st, &sim.content);
    let b = &st.acct;
    if !b.on || b.years.last().is_none_or(|y| y.year != year) {
        return None;
    }
    let rec = b.year(b.hist.n.checked_sub(1)?)?;
    let at = |t: usize| st.town_name.get(t).cloned().unwrap_or_default();
    let G = C.G;
    let T = rec.goods.len() / (G * KG);
    let col = |name: &str| GOODS_FIELDS.iter().position(|f| *f == name).expect("a column of the books");
    let (made, asked, price) = (col("made"), col("asked"), col("price"));
    let buyers: Vec<usize> = ["households", "landlords", "families", "works_inputs", "works_fuel", "land", "building", "projects"].iter().map(|n| col(n)).collect();
    let mut t = YearTable {
        year,
        town: (0..T).map(at).collect(),
        alive: (0..T).map(|i| st.town_active.get(i).copied().unwrap_or(false)).collect(),
        founded: (0..T).map(|i| st.town_founded.get(i).copied().unwrap_or(i64::MIN)).collect(),
        good: C.good_name.clone(),
        traded: (0..G).map(|g| C.traded.get(g).copied().unwrap_or(true)).collect(),
        weight: C.weight.clone(),
        made: vec![0.0; T * G],
        bought: vec![0.0; T * G],
        asked: vec![0.0; T * G],
        price: vec![0.0; T * G],
        stocked: vec![false; T * G],
        could: vec![true; T * G],
        flows: rec.trade.to_vec(),
        method: C.method_name.clone(),
        method_mass: vec![None; C.M],
    };
    for k in 0..T * G {
        let r = &rec.goods[k * KG..(k + 1) * KG];
        t.made[k] = r[made] as f64;
        t.asked[k] = r[asked] as f64;
        t.price[k] = r[price] as f64;
        t.bought[k] = buyers.iter().map(|&c| r[c] as f64).sum();
    }
    // stock at every month's end: the books' months of the last complete year
    let months = &b.last_months;
    let stock = MONTH_STOCK;
    if months.len() == 12 * T * G * KMO {
        for k in 0..T * G {
            t.stocked[k] = (0..12).all(|m| months[(m * T * G + k) * KMO + stock] > 0.0);
        }
    }
    // a good wanted and bought by nobody: could it be had?
    // (the goods each town's district could yield, found in one pass over the cells, and only
    // in a year with such a good to ask about)
    let mut yields: Option<Vec<bool>> = None;
    let known: Vec<bool> = (0..G).map(|g| (0..C.M).any(|m| C.method_outputs[m].iter().any(|&(o, _)| o == g) && crate::tech::parent_known(st, C, m))).collect();
    for town in 0..T {
        for g in 0..G {
            let k = town * G + g;
            if !(t.asked[k] >= WANTED_UNITS && t.bought[k] <= WANTED_NONE * t.asked[k]) || known[g] {
                continue;
            }
            let y = yields.get_or_insert_with(|| {
                let f = crate::land::sector_fields(st, C);
                let mut y = vec![false; T * G];
                for c in 0..st.N {
                    let Ok(town) = usize::try_from(st.catch[c]) else { continue };
                    for s in (0..C.NS).filter(|&s| f[s][c] > 0.0) {
                        for &(o, _) in &C.sector_outputs[s] {
                            if town < T {
                                y[town * G + o] = true;
                            }
                        }
                    }
                }
                y
            });
            t.could[k] = y[k];
        }
    }
    // the mass each method made and used, over every town
    let (out, M) = (METHOD_FIELDS.iter().position(|f| *f == "out").expect("a column of the books"), C.M);
    let mut used = vec![0.0; M];
    for u in rec.uses {
        if let Some(Some(w)) = C.unit_t.get(u.good as usize) {
            used[u.method as usize] += u.used as f64 * w;
        }
    }
    for m in 0..M {
        let Some(per_run) = out_mass(C, m) else { continue };
        let runs: f64 = (0..T).map(|town| rec.methods[(town * M + m) * KM + out] as f64).sum();
        t.method_mass[m] = Some((runs * per_run, used[m]));
    }
    Some(t)
}

/// The tonnes a run of method `m` makes, where it is read for mass.
fn out_mass(C: &Content, m: usize) -> Option<f64> {
    card_masses(C, m).map(|(out, _)| out)
}

/// `MONTH_FIELDS`' stock.
const MONTH_STOCK: usize = 3;

/// The median of what is there, NaN for nothing.
pub fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { 0.5 * (v[n / 2 - 1] + v[n / 2]) }
}

// ---------------------------------------------------------------- the files

fn cell(s: &str) -> String {
    if s.contains([',', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() }
}

fn num(v: f64) -> String {
    if v.is_finite() { format!("{}", crate::util::fmt_g6(v)) } else { String::new() }
}

/// One run as the files name it: its setting's label, seed and start.
pub struct RunName<'a> {
    pub setting: &'a str,
    pub seed: u64,
    pub start: &'a str,
}

/// `faults.csv`: a row for each fault found.
pub fn faults_csv(runs: &[(RunName, &Report)]) -> String {
    let mut out = String::from("setting,seed,start,kind,year,town,what,value,bound,years\n");
    for (n, r) in runs {
        for f in &r.found {
            let _ = writeln!(
                out,
                "{},{},{},{},{},{},{},{},{},{}",
                cell(n.setting),
                n.seed,
                n.start,
                f.kind.word(),
                f.year.map_or(String::new(), |y| y.to_string()),
                cell(&f.town),
                cell(&f.what),
                num(f.value),
                num(f.bound),
                f.years
            );
        }
    }
    out
}

/// `labour.csv`: a row for each run and year.
pub fn labour_csv(runs: &[(RunName, &Report)]) -> String {
    let cols = runs.iter().map(|(_, r)| &r.labour_cols).max_by_key(|c| c.len()).cloned().unwrap_or_default();
    let mut out = format!("setting,seed,start,year,{}\n", cols.join(","));
    for (n, r) in runs {
        for (year, row) in &r.labour {
            let _ = write!(out, "{},{},{},{year}", cell(n.setting), n.seed, n.start);
            for c in &cols {
                out.push(',');
                if let Some(i) = r.labour_cols.iter().position(|x| x == c) {
                    out.push_str(&num(row[i]));
                }
            }
            out.push('\n');
        }
    }
    out
}

/// The counts an earlier sweep's `faults.csv` gives: by setting's label and
/// kind, the rows, the years they cover, and the runs (seeds) with any.
pub fn read_counts(text: &str) -> HashMap<(String, String), (usize, i64, usize)> {
    let mut rows: HashMap<(String, String), (usize, i64, std::collections::BTreeSet<String>)> = HashMap::new();
    for line in text.lines().skip(1) {
        let f = split_csv(line);
        if f.len() < 4 {
            continue;
        }
        let e = rows.entry((f[0].clone(), f[3].clone())).or_default();
        e.0 += 1;
        e.1 += f.get(9).and_then(|y| y.parse().ok()).unwrap_or(1);
        e.2.insert(format!("{} {}", f[1], f[2]));
    }
    rows.into_iter().map(|(k, (n, years, runs))| (k, (n, years, runs.len()))).collect()
}

fn split_csv(line: &str) -> Vec<String> {
    let (mut out, mut cur, mut quoted) = (Vec::new(), String::new(), false);
    let mut it = line.chars().peekable();
    while let Some(ch) = it.next() {
        match ch {
            '"' if quoted && it.peek() == Some(&'"') => {
                cur.push('"');
                it.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut cur)),
            _ => cur.push(ch),
        }
    }
    out.push(cur);
    out
}

/// A setting's runs, for the summary.
pub struct SettingRuns<'a> {
    pub label: &'a str,
    pub runs: Vec<(u64, &'a Report)>,
    /// Runs of the setting that failed, and so have no report.
    pub failed: usize,
}

fn fmt_value(v: f64) -> String {
    if !v.is_finite() {
        return "-".to_string();
    }
    let a = v.abs();
    if a != 0.0 && (a < 1e-3 || a >= 1e6) { format!("{v:.2e}") } else { crate::util::fmt_g6((v * 1000.0).round() / 1000.0) }
}

/// "Faults and labour", the section at the end of `summary.txt`.
pub fn section(settings: &[SettingRuns], then: Option<(&HashMap<(String, String), (usize, i64, usize)>, &str)>) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "\nFaults and labour (sweep --faults; what counts, each bound and why: docs/rules/faults.md)");
    for st in settings {
        let n = st.runs.len();
        let _ = writeln!(s, "\n{}: {n} runs read{}", st.label, if st.failed > 0 { format!(", {} failed and not read", st.failed) } else { String::new() });
        // the count of each kind, and the runs with any
        let mut head = format!("  {:<14} {:>9} {:>9} {:>11}", "kind", "faults", "years", "runs with");
        if then.is_some() {
            let _ = write!(head, " {:>13} {:>9} {:>11}", "then: faults", "years", "runs with");
        }
        let _ = writeln!(s, "{head}");
        for k in Kind::ALL {
            let not_read = st.runs.iter().any(|(_, r)| r.not_read.iter().any(|(nk, _)| *nk == k));
            let rows: usize = st.runs.iter().map(|(_, r)| r.found.iter().filter(|f| f.kind == k).count()).sum();
            let years: i64 = st.runs.iter().map(|(_, r)| r.found.iter().filter(|f| f.kind == k).map(|f| f.years).sum::<i64>()).sum();
            let with = st.runs.iter().filter(|(_, r)| r.found.iter().any(|f| f.kind == k)).count();
            let mut line = if not_read {
                format!("  {:<14} not read: the books are off", k.word())
            } else {
                format!("  {:<14} {:>9} {:>9} {:>11}", k.word(), rows, years, format!("{with}/{n}"))
            };
            if let Some((counts, _)) = then {
                let (r, y, w) = counts.get(&(st.label.to_string(), k.word().to_string())).copied().unwrap_or((0, 0, 0));
                let _ = write!(line, " {:>13} {:>9} {:>11}", r, y, w);
            }
            let _ = writeln!(s, "{line}");
        }
        let _ = writeln!(s, "  (years: the years the rows cover; a good wanted, or prices apart, is a row for each spell)");
        if let Some((_, dir)) = then {
            let _ = writeln!(s, "  (then: the faults.csv of {dir}, by the same setting's label)");
        }
        // the card is the content's, the same in every run of the setting
        if let Some((_, r)) = st.runs.first() {
            let card: Vec<&Found> = r.found.iter().filter(|f| f.kind == Kind::MassCard).collect();
            if !card.is_empty() {
                let _ = writeln!(s, "  mass_card is the content's, the same in each run: {} method-points over the bound", card.len());
            }
        }
        // the worst of each kind
        let _ = writeln!(s, "  the worst of each kind (value against bound):");
        for k in Kind::ALL {
            let worst = st.runs.iter().flat_map(|(seed, r)| r.found.iter().filter(move |f| f.kind == k).map(move |f| (*seed, f))).max_by(|a, b| a.1.badness().total_cmp(&b.1.badness()));
            let measured = st.runs.iter().flat_map(|(seed, r)| r.measured.iter().filter(move |f| f.kind == k).map(move |f| (*seed, f))).max_by(|a, b| a.1.value.total_cmp(&b.1.value));
            let line = match (worst, measured) {
                (Some((seed, f)), _) => format!("{} against {}, run {seed}{}{}", fmt_value(f.value), fmt_value(f.bound), place(f), if f.years > 1 { format!(", {} years from then", f.years) } else { String::new() }),
                (None, Some((seed, f))) => format!("none; the largest seen {} against {}, run {seed}{}", fmt_value(f.value), fmt_value(f.bound), place(f)),
                (None, None) => "none".to_string(),
            };
            let _ = writeln!(s, "    {:<12} {line}", k.word());
        }
        // the labour report: the median across runs in 1900, 1970 and 2050
        let cols = st.runs.iter().map(|(_, r)| &r.labour_cols).max_by_key(|c| c.len()).cloned().unwrap_or_default();
        let at = |col: &str, year: i64| -> f64 {
            let mut v: Vec<f64> = st
                .runs
                .iter()
                .filter_map(|(_, r)| {
                    let i = r.labour_cols.iter().position(|c| c == col)?;
                    r.labour.iter().find(|(y, _)| *y == year).map(|(_, row)| row[i])
                })
                .filter(|v| v.is_finite())
                .collect();
            median(&mut v)
        };
        let years = [1900, 1970, 2050];
        let _ = writeln!(s, "  the labour report, the median across runs (labour.csv has every run and decade):");
        let _ = writeln!(s, "    {:<26}{}", "", years.iter().map(|y| format!("{y:>12}")).collect::<String>());
        for c in cols.iter().filter(|c| !c.starts_with("cost_")) {
            let vals: Vec<f64> = years.iter().map(|&y| at(c, y)).collect();
            if vals.iter().all(|v| !v.is_finite()) {
                continue;
            }
            let _ = writeln!(s, "    {:<26}{}", c, vals.iter().map(|&v| format!("{:>12}", fmt_value(v))).collect::<String>());
        }
        let _ = writeln!(s, "  each machine's cost a unit over the wage, the median across runs:");
        let _ = writeln!(s, "    {:<26}{:>12}{:>12}", "", 1950, 2000);
        for c in cols.iter().filter(|c| c.starts_with("cost_")) {
            let (a, b) = (at(c, 1950), at(c, 2000));
            if !(a.is_finite() || b.is_finite()) {
                continue;
            }
            let _ = writeln!(s, "    {:<26}{:>12}{:>12}", &c[5..], fmt_value(a), fmt_value(b));
        }
    }
    s
}

fn place(f: &Found) -> String {
    let mut s = String::new();
    if let Some(y) = f.year {
        let _ = write!(s, ", {y}");
    }
    if !f.town.is_empty() {
        let _ = write!(s, ", {}", f.town);
    }
    if !f.what.is_empty() {
        let _ = write!(s, ", {}", f.what);
    }
    s
}
