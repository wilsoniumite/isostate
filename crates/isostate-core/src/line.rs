//! The month's line: a made good's price is the cost of the last way needed
//! (docs/designs/supply.md, piece 3; docs/rules/prices.md).
//!
//! At the start of every month, for every good a works or a hand can make,
//! each town's ways of getting it are lined up cheapest first:
//!
//! - **a works here,** up to what it can make this month, at a run's cost:
//!   its inputs delivered to its cell, its heat and its hours at the town's
//!   wage, carted to market, and the merchants' spread. Its plant is built, so
//!   it runs while the price covers the run;
//! - **brought** from a joined town's works, at that works' cost there with
//!   the handling and the freight;
//! - **made at home by hand** (`Hand`, matter's `data/matter/by_hand.toml`),
//!   at its hours, inputs and heat: no plant, no least size. Its hours are the
//!   household's own, those the market and the house leave its women,
//!   children and old (`who_works::home`), each at their pay: never more than
//!   the town has. Where the hand is asked for more, a home hour's price rises
//!   (`Line::home_price`) until the town's buyers ask no more than its hours
//!   can make. A hand's work is not carried; every town has its own hands;
//! - **the shelf:** what the merchants hold past a month's asking is sold
//!   first, and the makers are asked for the rest.
//!
//! Every town's buyers go to the cheapest way that still has some, all towns
//! together and in the order of what each way costs delivered: a way's load
//! goes to whichever town reaches it cheapest first, so a way is never counted
//! twice. A town's price is the delivered cost of the last way it needed.
//! Where the ways a town is reaching are enough before the next way's cost,
//! its households are read along their own choice (`wants::one_good`, the
//! worth of a shilling held) and the price is the one at which they want just
//! what the cheaper ways give. Where every way is full and no hand can make the
//! good, the last way needed is a works not yet built: the price is the
//! dearest way's cost and a unit's plant at the rate and its wear, or less
//! where the households want no more than is left below it; nothing comes of
//! that way this month, and the market's fill shares out what there is.
//!
//! A works and a hand ask for the goods their making takes as the line asks
//! them to make: a works whose inputs are dear costs more a run, is needed
//! less, and asks for less of them, all inside the month's passes. So what is
//! asked of every good answers its price down to the households, who choose
//! by price.
//!
//! The costs read the prices the line sets, so the line is found again until
//! nothing moves (`PASSES`, `SETTLED`): the answer put back in gives the same
//! answer (`tests/line.rs`). What it found is the month's: the works run at
//! the share asked of them (`Line::run`), the hands make what is asked of
//! them (`Line::hand`), and the merchants send what the line carried between
//! towns (`Line::flows`). A plan reads the price it would leave on the same
//! line (`Line::left`). The line itself is kept in no save; the next month's
//! starts from what it leaves (`Was`), which is kept.
//!
//! The goods the land gives keep their own rule until the land's season
//! (supply.md, piece 4): their prices move at the month's end, as before.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};

use isostate_globe::m;
use serde::Deserialize;

use crate::content::Content;
use crate::params::Params;
use crate::state::State;
use crate::wants::{Chose, Need};

pub mod sweep;

/// The most times the line is found again in a month before it is taken as it
/// stands; a search's bound, not a rule. A pass finds again only the goods
/// whose inputs, substitutes or buyers' choice moved since they were found.
/// Each month starts from last month's line (`Was`), so a few passes carry it
/// to the month's; what they leave unsettled the merchants' shelves hold
/// until the next month's passes go on from it, as real prices moved over
/// months with stocks between.
pub const PASSES: usize = 30;

/// FOR ROUND FIVE'S TRIALS, to go before it lands: `ISOSTATE_LINE_PASSES` in
/// the environment in the place of `PASSES`.
fn passes_most() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| std::env::var("ISOSTATE_LINE_PASSES").ok().and_then(|v| v.trim().parse().ok()).filter(|&n| n > 0).unwrap_or(PASSES))
}

/// What a month's line leaves the next (kept in a save, so that a game opened
/// plays the month it would have played): a month at home's price in each
/// town, the goods the works and the hands at home took for their making as
/// the line asked them, and what the month's other buyers asked, which reads
/// no price of the line's (the land's machines, the orders for plant, the
/// railways and canals, the lorries).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Was {
    /// (T)
    pub home_price: Vec<f64>,
    /// (T * G)
    pub inputs: Vec<f64>,
    /// (T * G)
    pub fixed: Vec<f64>,
}

/// The line has settled when no price moved by more than this, in logs, and
/// no town's households' choice moved by more than this, since the goods that
/// read them were found: the search's tolerance. (A floor two goods serve at
/// a hair's difference in price flips from one to the other, and the two can
/// swing by a few parts in ten million for ever; a millionth sits above it.
/// A ten-thousandth was tried in round three to find fewer goods again: on
/// planet 2's half start the output a head of 1750 read 32 against 2.3.)
pub const SETTLED: f64 = 1e-6;

/// The hours at home asked of a town are its own when they are within this
/// share of the hours it has: the search's tolerance for a home hour's price,
/// which no price moves by a millionth (a hand's way that a works undercuts
/// at a hair's price leaves no price at which just the hours are asked).
pub const HOME_HELD: f64 = 1e-3;

/// The most the search raises a month at home's price over its floor. Buyers
/// who read the price ask for less long before it; only asks fixed for the
/// month (plant on order, the land's machines) can hold it there, and then
/// the month cuts each good's making alike to the hours the town has
/// (`take_hands`). A search's bound, not a rule.
pub const HOME_REACH: f64 = 1e3;

// ---------------------------------------------------------------- the hand's ways

/// A good made at home by hand (matter's `data/matter/by_hand.toml`): a load
/// of it from the year a hand could first make it, in hours, the goods it
/// buys and the heat it burns. No plant and no least size.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hand {
    pub year: i64,
    /// worker-months a load
    pub labor: f64,
    /// the goods a load takes, bought
    pub inputs: Vec<(usize, f64)>,
    /// heat a load, in the core's units, at a hearth
    pub heat: f64,
}

#[derive(Deserialize)]
struct HandFile {
    #[serde(default)]
    hand: Vec<HandRow>,
}

#[derive(Deserialize)]
struct HandRow {
    good: String,
    year: i64,
    labor: f64,
    #[serde(default)]
    inputs: BTreeMap<String, f64>,
    #[serde(default)]
    heat: f64,
}

/// The hand's ways of `text` laid on the content's goods, by name; a row whose
/// good or any of whose goods the content lacks is left out. How many were laid.
pub fn lay_hands(C: &mut Content, text: &str) -> Result<usize, String> {
    let file: HandFile = toml::from_str(text).map_err(|e| format!("by_hand.toml: {e}"))?;
    C.hand = vec![None; C.G];
    let mut laid = 0;
    'rows: for r in file.hand {
        let Some(&g) = C.good_index.get(&r.good) else { continue };
        if !(r.labor >= 0.0 && r.labor.is_finite() && r.heat >= 0.0 && r.heat.is_finite()) {
            return Err(format!("by_hand.toml: {}: hours and heat must be numbers of nought or more", r.good));
        }
        let mut inputs = Vec::new();
        for (name, q) in &r.inputs {
            let Some(&k) = C.good_index.get(name) else { continue 'rows };
            if !(*q >= 0.0 && q.is_finite()) {
                return Err(format!("by_hand.toml: {}: {name} must be a number of nought or more", r.good));
            }
            if *q > 0.0 {
                inputs.push((k, *q));
            }
        }
        inputs.sort_by_key(|x| x.0);
        C.hand[g] = Some(Hand { year: r.year, labor: r.labor, inputs, heat: r.heat });
        laid += 1;
    }
    Ok(laid)
}

/// Good `g`'s hand's way, where the content has one.
pub fn hand_of(C: &Content, g: usize) -> Option<&Hand> {
    C.hand.get(g).and_then(|h| h.as_ref())
}

/// Whether a hand can make good `g` in `year`: its hand's way's year has come
/// and the good is in the game (`Content::good_begun`).
pub fn hand_can(C: &Content, st: &State, g: usize, year: i64) -> bool {
    hand_of(C, g).is_some_and(|h| year >= h.year) && C.good_begun(g, year, &st.tech_year)
}

/// The year whose months are running, as the hand's ways read it: the
/// warm-up's months run with none (`EngelState::year_now`), and settle the
/// world of the first year.
pub fn year_of(st: &State, C: &Content) -> i64 {
    if st.engel.year_now > 0 { st.engel.year_now } else { C.start_year }
}

/// The goods the line prices: those a method or a hand makes and no land use
/// gives. The land's goods keep their own rule until the land's season.
pub fn made_goods(C: &Content) -> Vec<bool> {
    let mut made = vec![false; C.G];
    for m in 0..C.M {
        for &(g, y) in &C.method_outputs[m] {
            if y > 0.0 {
                made[g] = true;
            }
        }
    }
    for (g, x) in made.iter_mut().enumerate() {
        *x |= hand_of(C, g).is_some();
    }
    for outs in &C.sector_outputs {
        for &(g, _) in outs {
            made[g] = false;
        }
    }
    made
}

/// The made goods in the order their costs pass: a good after the goods its
/// makers buy, as far as no ring makes that impossible (a ring's goods keep
/// the goods' order among themselves).
fn upstream_first(C: &Content, made: &[bool]) -> (Vec<usize>, Vec<Vec<usize>>) {
    let G = C.G;
    let mut inputs: Vec<Vec<usize>> = vec![Vec::new(); G];
    // (a good's fuels are among its inputs where its making burns heat)
    let fuels: Vec<usize> = C.fuel_goods.iter().copied().filter(|&k| made[k]).collect();
    for m in 0..C.M {
        for &(g, y) in &C.method_outputs[m] {
            if y > 0.0 && made[g] {
                for k in (0..G).filter(|&k| C.m_in[(m, k)] > 0.0 && made[k] && k != g) {
                    inputs[g].push(k);
                }
                if C.m_heat[m] > 0.0 {
                    inputs[g].extend(fuels.iter().copied().filter(|&k| k != g));
                }
            }
        }
    }
    for (g, list) in inputs.iter_mut().enumerate() {
        if let Some(h) = hand_of(C, g) {
            list.extend(h.inputs.iter().map(|x| x.0).filter(|&k| made[k] && k != g));
            if h.heat > 0.0 {
                list.extend(fuels.iter().copied().filter(|&k| k != g));
            }
        }
        list.sort_unstable();
        list.dedup();
    }
    let mut depth = vec![0usize; G];
    for _ in 0..G.min(64) {
        let mut moved = false;
        for g in (0..G).filter(|&g| made[g]) {
            let d = 1 + inputs[g].iter().map(|&k| depth[k]).max().unwrap_or(0);
            let d = d.min(G);
            if d != depth[g] {
                depth[g] = d;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    let mut order: Vec<usize> = (0..G).filter(|&g| made[g]).collect();
    order.sort_by_key(|&g| (depth[g], g));
    (order, inputs)
}

// ---------------------------------------------------------------- the ways

/// Where a way on the line comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    /// a works standing (a counted record is one way, all its shops)
    Works(usize),
    /// the town's hands at home
    Hand,
    /// capacity on order at a works, read by plans only
    Order(usize),
    /// a plan read on the line
    Plan,
}

/// One way of getting a good: its town, what a unit costs at that town's
/// market, and what it can give in a month (infinite for the hand).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub from: From,
    pub town: usize,
    pub cost: f64,
    pub cap: f64,
}

/// A works' run as the line costs it: a unit of capacity's goods, heat and
/// hours (its recipe at its shops' size and productivity, its hands walking
/// to its cell, its machines as they held last month), its one good and that
/// good's yield, and its carting a unit of output to market.
#[derive(Clone, Debug)]
struct Run {
    f: usize,
    town: usize,
    cell: usize,
    good: usize,
    yld: f64,
    /// what it can make this month: its capacity at its inputs' fill, as far as the
    /// hands it had and those that come to it this month at the hiring's pace can work
    cap: f64,
    /// its hands of last month, and its inputs' fill
    had: f64,
    fill: f64,
    inputs: Vec<(usize, f64)>,
    heat: f64,
    hours: f64,
    cart: f64,
}

/// Works `f`'s run as the line costs it, at shops of capacity `K` (its own
/// where it stands, what it has on order where nothing stands yet): None
/// where it makes no good the line prices.
fn run_of(st: &State, C: &Content, P: &Params, made: &[bool], f: usize, K: f64) -> Option<Run> {
    let care = crate::care::method(C);
    let (t, m) = (st.f_town[f], st.method(f));
    if !st.town_active.get(t).copied().unwrap_or(false) {
        return None;
    }
    let &(g, yld) = C.method_outputs[m].first()?;
    if !(yld > 0.0) || !made[g] {
        return None;
    }
    let (fac, heat, l0) = crate::econ::unit_factors(C, care, m, K, st.f_prod[f]);
    if !(fac.is_finite() && heat.is_finite() && l0.is_finite()) {
        return None;
    }
    let cell = st.f_cell[f];
    let mut l = [l0];
    crate::works::walk_to_work(st, P, &[cell], &mut l);
    let base = l[0];
    let mut hours = base;
    let mut inputs: Vec<(usize, f64)> = (0..C.G).filter(|&k| C.m_in[(m, k)] != 0.0).map(|k| (k, C.m_in[(m, k)] * fac)).collect();
    let held = st.tasks.f_held.get(f).filter(|h| h.iter().any(|&x| x > 0.0));
    if let Some(a) = held.and_then(|h| crate::tasks::adjust(st, C, P, t, m, h)) {
        hours = base * a.factor;
        for &(k, v) in &a.run {
            match inputs.iter_mut().find(|x| x.0 == k) {
                Some(x) => x.1 += base * v,
                None => inputs.push((k, base * v)),
            }
        }
    }
    // (the line asks a works' made inputs of their own lines, and only the goods the land gives
    // keep their own rule: a works expects of these the share the town got of each last month,
    // and of the rest all it asks; what the month's market gives it then limits what it makes)
    let fill = inputs.iter().filter(|&&(k, q)| q > 0.0 && !made[k]).map(|&(k, _)| land_share(st, t, k)).fold(1.0f64, f64::min);
    let cart = crate::carriage::freight_at(st, P, t) * C.weight[g] * st.dcatch[cell];
    // (a works' hands come to it at the hiring's pace, `labor_adjust_firm` of the gap a
    // month, and it works up what they can: econ's `firm_demand` and `q_des`)
    let had = st.f_labor.get(f).copied().unwrap_or(0.0).max(0.0);
    let K = st.f_K[f];
    let cap = if hours > 0.0 && fill > 0.0 {
        let kf = P.labor_adjust_firm;
        ((had + kf * (K * hours * fill - had)) / (hours * fill)).clamp(0.0, K) * yld * fill
    } else {
        K * yld * fill
    };
    Some(Run { f, town: t, cell, good: g, yld, cap, had, fill, inputs, heat, hours, cart: if cart.is_finite() { cart } else { 0.0 } })
}

/// FOR ROUND FIVE'S TRIALS: `ISOSTATE_HELD_PRICES=1` has a town's merchants
/// post the price of each made good once a year, in the good's month there
/// (`posting_month`), at the year's mean of what the line found it to cost
/// (`Line::price_year`), and hold it till the next. Buyers and makers read the
/// posted price all month: the month's line finds what the ways must give at
/// it and what the last way needed costs, and searches for no price.
pub fn held_prices() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("ISOSTATE_HELD_PRICES").is_ok_and(|v| v.trim() == "1"))
}

/// The month in which town `t`'s merchants post good `g`'s price: the town's
/// own month (`by_month::town_month`) and the good's place after it, so that a
/// twelfth of a town's list is gone through each month.
pub fn posting_month(t: usize, g: usize) -> u8 {
    ((crate::by_month::town_month(t) as usize + g) % 12) as u8
}

/// The first step of the makers' asking of a good from where last month left
/// it, as a share of it, where the passes have not yet held it between a more
/// and a less (`find`, under the bracket trial): a twentieth, doubled each
/// pass. A step of the search's, not a rule of the game.
const ASK_STEP: f64 = 0.05;

/// FOR ROUND FIVE'S TRIALS: `ISOSTATE_CARRY=1` starts a month's search from
/// the whole of what last month's left: the makers' asks along each good's
/// price as its last pass had them (`Line::curves`), where the first pass
/// asked last month's loads at any price, and a month at home's price at twice
/// the step its search ended on (`Line::home_step`), where each month began
/// with a whole step. The first pass of every month threw the prices of two
/// thousand town-goods by up to twenty-five times (the trail of January to
/// March 1800 on planet 2's half start), and the passes after it spent the
/// month finding their way back.
pub fn carry() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("ISOSTATE_CARRY").is_ok_and(|v| v.trim() == "1"))
}

/// FOR ROUND FIVE'S TRIALS: `ISOSTATE_POSTED=1` has a works post its price:
/// at its yearly review it sets what it asks a unit of its good at its town's
/// market, its year's cost (with what it asks over its run under `full_cost`),
/// and holds it till the next review (`post_asks`). On the line it stands at
/// its ask, and never under the month's cost of its run. Where it is off, a
/// works stands at the month's cost.
pub fn posted() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("ISOSTATE_POSTED").is_ok_and(|v| v.trim() == "1"))
}

/// Each works' ask at the start of a month (`Line::posted`): a works reviewed
/// at the close of last month, or with none yet, posts its year's cost a unit
/// (`Line::cost_year`); the others hold theirs.
fn post_asks(st: &State) -> Vec<f64> {
    let was = &st.line.posted;
    (0..st.f_alive.len())
        .map(|f| {
            if !st.f_alive[f] {
                return f64::NAN;
            }
            let old = was.get(f).copied().unwrap_or(f64::NAN);
            let due = st.bm.f_month.get(f) == Some(&st.bm.month);
            if old.is_finite() && !due {
                return old;
            }
            match st.line.cost_year.get(f) {
                Some(&c) if c.is_finite() && c > 0.0 => c,
                _ => old,
            }
        })
        .collect()
}

/// FOR ROUND FIVE'S TRIALS: `ISOSTATE_LAND_FILL=1` has a town's works expect
/// of each good of the land's what the town has lately got of what it asked
/// (`learn_land`), where the old rule read last month alone. Last month alone
/// flips: works that got no ore stand off the line the next month, ask none,
/// and a month in which nothing was asked reads as all of it got.
pub fn land_fill() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("ISOSTATE_LAND_FILL").is_ok_and(|v| v.trim() == "1"))
}

/// How much of a month's news of a good of the land's a town's works take in:
/// the weight a works' own "supplied" gives its last month (`econ.rs`, `f_fill`).
const LAND_LEARN: f64 = 0.3;

/// The share of what they ask of good `k` of the land's that town `t`'s works
/// expect to get: what the town got last month, or under `land_fill` what it
/// has lately got.
pub fn land_share(st: &State, t: usize, k: usize) -> f64 {
    if land_fill() {
        if let Some(&e) = st.line.land_expect.get(t * st.price.cols + k) {
            return e.clamp(0.0, 1.0);
        }
    }
    if st.fill.rows > t && st.fill.cols > k { st.fill[(t, k)].clamp(0.0, 1.0) } else { 1.0 }
}

/// The least of `land_share` over the goods of the land's a run of method `m`
/// takes in town `t`: what a plan expects its plant to work at for want of them.
pub fn land_share_of(st: &State, C: &Content, t: usize, m: usize) -> f64 {
    if !land_fill() {
        return 1.0;
    }
    (0..C.G).filter(|&k| C.m_in[(m, k)] > 0.0 && !st.line.made.get(k).copied().unwrap_or(false)).map(|k| land_share(st, t, k)).fold(1.0f64, f64::min)
}

/// What each town's works expect of each good at the start of a month
/// (`Line::land_expect`): three tenths of the way from what they expected to
/// the share the town got last month of what it asked; a month in which
/// nothing was asked teaches nothing, unless the good stands on the merchants'
/// shelf, which a town takes as to be had.
fn learn_land(st: &State) -> Vec<f64> {
    let (T, G) = (st.price.rows, st.price.cols);
    let was = &st.line.land_expect;
    let crumb = crate::prices::UNIT_CRUMB;
    (0..T * G)
        .map(|i| {
            let (t, k) = (i / G, i % G);
            let got = if st.fill.rows > t && st.fill.cols > k { st.fill[(t, k)].clamp(0.0, 1.0) } else { 1.0 };
            let asked = if st.requests.rows > t && st.requests.cols > k { st.requests[(t, k)] } else { 0.0 };
            let shelf = if st.inv.rows > t && st.inv.cols > k { st.inv[(t, k)] } else { 0.0 };
            match was.get(i).copied().filter(|e| e.is_finite()) {
                None => got,
                Some(e) if asked > crumb => e + LAND_LEARN * (got - e),
                Some(e) if shelf > crumb => e + LAND_LEARN * (1.0 - e),
                Some(e) => e,
            }
        })
        .collect()
}

/// The runs of the works standing that make a good the line prices.
fn runs(st: &State, C: &Content, P: &Params, made: &[bool]) -> Vec<Run> {
    (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_K[f] > 1e-9).filter_map(|f| run_of(st, C, P, made, f, st.shop_K(f))).collect()
}

/// FOR ROUND FIVE'S TRIALS: `ISOSTATE_FULL_COST=1` has a works ask its full
/// cost on the line: its run and, over it, its plant at the rate and its wear
/// and its ground's rent at full use (`over_run`).
pub fn full_cost() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("ISOSTATE_FULL_COST").is_ok_and(|v| v.trim() == "1"))
}

/// What a works asks a unit of its good over its run's cost `unit` at the
/// market: its plant at the rate and its wear and its ground's rent, spread
/// over all its plant can make. `bill` is the plant a unit of capacity takes,
/// at the year's prices. Nothing unless `full_cost`.
fn over_run(st: &State, P: &Params, run: &Run, unit: f64, bill: f64, spread: f64) -> f64 {
    if !full_cost() {
        return 0.0;
    }
    let worth = crate::firms::plant_worth(bill, unit * run.yld * (1.0 - spread));
    let K = if st.f_K[run.f] > 1e-9 { st.f_K[run.f] } else { st.f_order_K.get(run.f).copied().unwrap_or(0.0) };
    let rent = if K > 1e-9 { st.f_rent[run.f] / K } else { 0.0 };
    let over = (worth * (P.hurdle + P.depreciation) / 12.0 + rent) / run.yld / (1.0 - spread);
    if over.is_finite() && over > 0.0 { over } else { 0.0 }
}

/// The plant a unit of works `f`'s capacity takes, at the year's prices.
fn plant_bill(st: &State, C: &Content, f: usize) -> f64 {
    let (t, m) = (st.f_town[f], st.method(f));
    let prices = crate::firms::site_prices(st);
    (0..C.G).filter(|&k| C.m_cap[(m, k)] > 0.0).map(|k| C.m_cap[(m, k)] * prices[(t, k)]).sum()
}

/// A run's cost a unit of its good at its town's market, at the prices `p`
/// (T * G) and the town's wage: its inputs delivered to its cell, its heat
/// there, its hours, its carting to market and the merchants' spread. None
/// where any of it has no price.
fn unit_cost(st: &State, C: &Content, P: &Params, run: &Run, p: &[f64], priced: &dyn Fn(usize, usize) -> bool, spread: f64) -> Option<f64> {
    let (t, G) = (run.town, C.G);
    let mut cost = run.hours * st.wage[t];
    for &(k, q) in &run.inputs {
        if !priced(t, k) {
            return None;
        }
        let pt = p[t * G + k];
        cost += q * (pt + st.delta[(k, run.cell)]).max(0.25 * pt);
    }
    if run.heat > 0.0 {
        cost += run.heat * heat_unit(st, C, P, t, Some(run.cell), p, priced);
    }
    let unit = (cost / run.yld + run.cart) / (1.0 - spread);
    (unit.is_finite() && unit > 0.0).then_some(unit)
}

// ---------------------------------------------------------------- the buyers

/// The households of one town as the month will meet them: each group's
/// heads, money for goods, what it holds at hand, and the town's weights.
#[derive(Clone, Debug, Default)]
pub struct Town {
    pub heads: [f64; 2],
    pub money: [f64; 2],
    pub held: [Vec<f64>; 2],
    pub weights: Vec<f64>,
}

/// What the households of every town are, and the needs and the goods that
/// serve them, for the line to read their choice.
#[derive(Clone, Debug, Default)]
pub struct Households {
    pub towns: Vec<Town>,
    pub needs: Vec<Need>,
    pub servers: Vec<Vec<(usize, f64)>>,
}

/// One town's households at the line's prices: what each group chose there.
#[derive(Clone, Debug)]
struct Chosen {
    ch: [Chose; 2],
}

impl Chosen {
    /// How far two choices stand apart, in logs of the worth of a shilling and
    /// in the share of the floors bought: infinite where one was not made.
    fn apart(a: Option<&Chosen>, b: Option<&Chosen>) -> f64 {
        match (a, b) {
            (None, None) => 0.0,
            (Some(a), Some(b)) => (0..2).fold(0.0f64, |most, k| {
                let (x, y) = (a.ch[k], b.ch[k]);
                let lam = match (x.lam.is_finite() && x.lam > 0.0, y.lam.is_finite() && y.lam > 0.0) {
                    (true, true) => (m::ln(x.lam) - m::ln(y.lam)).abs(),
                    (false, false) => 0.0,
                    _ => f64::INFINITY,
                };
                most.max(lam).max((x.below - y.below).abs())
            }),
            _ => f64::INFINITY,
        }
    }
}

impl Households {
    /// What a town's households buy of good `g` at `x`, every other good at
    /// `row`, the worth of a shilling held at what they chose at `row`.
    fn one(&self, t: usize, c: &Chosen, of_g: &[usize], row: &[f64], g: usize, x: f64) -> f64 {
        if of_g.is_empty() {
            return 0.0;
        }
        let tw = &self.towns[t];
        let mut q = 0.0;
        for k in 0..2 {
            let (heads, money) = (tw.heads[k], tw.money[k].max(0.0));
            if heads > 0.0 && money > 0.0 {
                q += heads * crate::wants::one_good(c.ch[k], money / heads, &self.needs, &tw.weights, &tw.held[k], &self.servers, of_g, row, g, x);
            }
        }
        q
    }

    /// Each group's choice at the prices `row` (infinite where none).
    fn choose(&self, t: usize, row: &[f64]) -> Chosen {
        let tw = &self.towns[t];
        let S = self.needs.len();
        let shop = crate::wants::Shop::at(row, &self.servers, &self.needs);
        let (mut low, mut more) = (vec![0.0; S], vec![0.0; S]);
        let mut ch = [Chose::NONE; 2];
        for k in 0..2 {
            let (heads, money) = (tw.heads[k], tw.money[k].max(0.0));
            if heads > 0.0 && money > 0.0 {
                ch[k] = crate::wants::choose_lam(money / heads, &self.needs, &tw.weights, &shop, &tw.held[k], &mut low, &mut more);
            }
        }
        Chosen { ch }
    }
}

/// What a town's buyers ask of one good at a price: the asks that do not read
/// the price (`fixed`: the land's, the orders for plant and the ways' as they
/// asked last month, and the works' and the hands' as the line's last pass
/// asked them to make) and the households' along their choice, less what the
/// merchants' shelf holds past a month of it, as far as it keeps (`keep`).
#[derive(Clone, Copy, Debug)]
struct Ask {
    fixed: f64,
    stock: f64,
    keep: f64,
}

impl Ask {
    /// What the makers must give at a month's asking `d`: what next month's
    /// buyers will want, less the stock that will be left of this month's.
    fn need(&self, d: f64) -> f64 {
        (d - (self.stock - d).max(0.0) * self.keep).max(0.0)
    }
}

/// What a maker of another good asks of a good for its making, as the price of
/// the good moves (`at`): what the last pass gave it, `q`; nothing past `top`,
/// the price at which its unit would cost more than the way that would take
/// its place; and where it is the way that sets its own good's price, which
/// then climbs with this good's (`slope` a unit, from `pb` at the price `pa`),
/// the share `s` of its good's buyers who read that price buy less of it, at
/// their own pace `e` (the households' choice, read at the pass's prices).
#[derive(Clone, Copy, Debug)]
struct Asked {
    q: f64,
    top: f64,
    slope: f64,
    pa: f64,
    pb: f64,
    s: f64,
    e: f64,
}

impl Asked {
    /// (Below the price the last pass read, the maker asks what it gave: what more
    /// a cheaper good would call for is the next pass's to find, from its own line.)
    fn at(&self, x: f64) -> f64 {
        if x > self.top {
            return 0.0;
        }
        if self.s > 0.0 && self.e > 0.0 && self.pb > 0.0 && x > self.pa {
            let pb = self.pb + self.slope * (x - self.pa);
            self.q * (1.0 - self.s + self.s * m::powf(pb / self.pb, -self.e))
        } else {
            self.q
        }
    }
}

/// What all the makers in a town ask of a good along its price: those who ask
/// what they gave until a price and nothing past it, sorted by that price with
/// what they ask from each on (`tops`, `from`), and those whose asking falls
/// with the price (`falls`).
#[derive(Clone, Debug, Default)]
struct Curve {
    tops: Vec<f64>,
    from: Vec<f64>,
    falls: Vec<Asked>,
}

impl Curve {
    fn of(list: Vec<Asked>) -> Curve {
        let mut c = Curve::default();
        let mut steps: Vec<(f64, f64)> = Vec::new();
        for a in list {
            if a.s > 0.0 && a.e > 0.0 && a.pb > 0.0 {
                c.falls.push(a);
            } else {
                steps.push((a.top, a.q));
            }
        }
        steps.sort_by(|a, b| a.0.total_cmp(&b.0));
        c.from = vec![0.0; steps.len() + 1];
        for i in (0..steps.len()).rev() {
            c.from[i] = c.from[i + 1] + steps[i].1;
        }
        c.tops = steps.into_iter().map(|x| x.0).collect();
        c
    }

    fn at(&self, x: f64) -> f64 {
        let i = self.tops.partition_point(|&t| t < x);
        self.from.get(i).copied().unwrap_or(0.0) + self.falls.iter().map(|a| a.at(x)).sum::<f64>()
    }
}

// ---------------------------------------------------------------- the month's line

/// What the month's line found.
#[derive(Clone, Debug, Default)]
pub struct Line {
    pub on: bool,
    pub towns: usize,
    pub goods: usize,
    /// (G): the goods it priced
    pub made: Vec<bool>,
    /// (F): the share of its capacity at its fill each works is asked to run
    pub run: Vec<f64>,
    /// (F): the share of its capacity each works is asked to make, at the fill
    /// it expects of the goods the land gives it (`fill`)
    pub give: Vec<f64>,
    pub fill: Vec<f64>,
    /// (T * G): what each town's hands are asked to make
    pub hand: Vec<f64>,
    /// (T * G): a unit by hand at the town's market (NaN: no hand can)
    pub hand_cost: Vec<f64>,
    /// what the line carried between towns: (from, to, good, load)
    pub flows: Vec<(usize, usize, usize, f64)>,
    /// (T * G): the line's price (NaN: none here)
    pub price: Vec<f64>,
    /// (T * G): what the makers were asked for at the price
    pub need: Vec<f64>,
    /// (T * G): which way set the price: 0 none, 1 a works, 2 brought, 3 the
    /// hand, 4 the buyers between two ways, 5 a works to be built, 6 the shelf
    pub set_by: Vec<u8>,
    /// what a load kept a month is worth of next month's price, less what
    /// spoils: a month's interest at the rate taken off
    pub shelf: f64,
    /// (G): every way of the good, each town's, as the line costed it; what
    /// each gave, all towns together; and every load it gave a town: (way,
    /// town, load, delivered cost)
    pub ways: Vec<Vec<Way>>,
    pub gives: Vec<Vec<f64>>,
    pub takes: Vec<Vec<(usize, usize, f64, f64)>>,
    /// Where the line is checked (`set_check`): what it found against itself
    pub held: Option<Held>,
    /// (T * G): what came into each town from other towns, each load at its delivered cost
    pub brought: Vec<Vec<(f64, f64)>>,
    /// (T * G): what each town's ways sent away
    pub sent: Vec<f64>,
    /// (T * G): the asks that do not read the price, the stock and its keep
    asks: Vec<Ask>,
    /// (T * G): a unit from a works not yet built (`next_works`; NaN: none known)
    next: Vec<f64>,
    /// per town: the households, and what each group chose at the line's prices
    hh: Households,
    chosen: Vec<Option<Chosen>>,
    /// (G): the needs each good serves
    serving: Vec<Vec<usize>>,
    /// (T * G): the prices the households chose at (infinite where none)
    offered: Vec<f64>,
    /// the capacity on order: (town, good, cost a unit, load a month), the works'
    /// orders as the month found them and the plans taken since (`Line::order`)
    pending: Vec<(usize, usize, f64, f64)>,
    /// the same by town and good
    pending_at: BTreeMap<(usize, usize), Vec<(f64, f64)>>,
    /// each town's line of a good walked down with no plan on it (`walk`), kept
    /// from the first plan that reads it until an order is added there
    walks: Walks,
    /// (F): where each works' way stands among its good's (`ways`; none: `u32::MAX`)
    way_of: Vec<u32>,
    /// (F): what each works' plant can give a month with all its hands come
    /// (its capacity, its yield and its fill): what a plan reads of it
    /// (`plan_cap`), where the month's line has only what the hands it has and
    /// those the hiring's pace brings can work up
    pub plant: Vec<f64>,
    /// The year's line, which a plan reads (`plan_ways`, `plan_need`): each
    /// works' unit cost at its town's market (F), a unit by hand (T * G), the
    /// asks that do not read the price (T * G) and what each town's ways sent
    /// away (T * G), each a mean over a year: a twelfth of the way from last
    /// month's mean to the month's
    pub cost_year: Vec<f64>,
    pub hand_year: Vec<f64>,
    pub fixed_year: Vec<f64>,
    pub sent_year: Vec<f64>,
    /// (T * G, `held_prices`): the year's mean of the line's price of each made
    /// good in each town, a twelfth of the way each month, which the town's
    /// merchants post once a year
    pub price_year: Vec<f64>,
    /// (F, `posted`): what each works asks a unit of its good at its town's
    /// market, set at its yearly review and held till the next (`post_asks`);
    /// not a number where it has posted none yet
    pub posted: Vec<f64>,
    /// (T * G, `land_fill`): the share of what they ask of each good of the
    /// land's that a town's works expect to get (`land_share`), learnt month by
    /// month from what the town got (`learn_land`)
    pub land_expect: Vec<f64>,
    /// (T * G, `carry`): what the makers asked of each good along its price as
    /// the last pass left it, and (T) each town's step of a month at home's
    /// price: next month's first pass starts from them
    curves: Vec<Curve>,
    home_step: Vec<f64>,
    /// (F): the wage at which each works' run would just pay at what its good
    /// fetches where the line sold it: its town's wage and what its unit costs
    /// under the price, in its hours (infinite: the line costed no run of it,
    /// or its run takes no hours)
    pub bid: Vec<f64>,
    /// (F): what each works asked a unit over its run (`over_run`; nothing unless `full_cost`)
    pub charge: Vec<f64>,
    /// how the search went: the passes it took, and the most a price moved in the last
    pub passes: usize,
    pub moved: f64,
    /// the prices that moved most in the last pass: (town, good, before, after)
    pub movers: Vec<(usize, usize, f64, f64)>,
    /// (T * G, for the probes): what the line took each town's buyers to ask at
    /// its price: the households' along their choice, the fixed asks (the makers'
    /// among them) and the stock it read
    pub took: Vec<(f64, f64, f64)>,
    /// for a probe: what the town of each of the first movers asked of its good
    pub why: Vec<String>,
    /// for a probe (`set_trail`): how each pass of the search went
    pub trail: Vec<Pass>,
    /// (T): the hours at home each town has this month, in working months
    /// (`who_works::home`); the least a working month at home is paid (its
    /// people's pay over a man's, at the town's wage); the price of a month
    /// at home the line found; and the months it asked of each town's hands
    pub home: Vec<f64>,
    pub home_floor: Vec<f64>,
    pub home_price: Vec<f64>,
    pub home_asked: Vec<f64>,
    /// (T * G): the goods the works and the hands at home take for what the
    /// line asked them to make
    pub inputs: Vec<f64>,
}

/// A town's line of one good as a plan reads it (`Line::left`): the town's
/// ways (its own, what came in, what is on order), cheapest first, walked down
/// with no plan among them. `before[i]` is what the buyers had been served,
/// the cost of the last way taken (NaN: none) and what they asked there when
/// the walk came to way `i`; `need[i]` what they ask at way `i`'s cost (NaN
/// where the walk did not read it); `end` the way at which the walk ended and
/// `price` the price there (every way full: the ways' count, and NaN).
#[derive(Clone, Debug, Default)]
struct Walk {
    ways: Vec<(f64, f64)>,
    before: Vec<(f64, f64, f64)>,
    need: Vec<f64>,
    end: usize,
    price: f64,
}

/// The walks kept (`Line::walks`). A copy of a line starts with none.
#[derive(Debug, Default)]
struct Walks(std::sync::Mutex<BTreeMap<(usize, usize), std::sync::Arc<Walk>>>);

impl Clone for Walks {
    fn clone(&self) -> Walks {
        Walks::default()
    }
}

/// What the line asks works `f` to make this month, as a share of its
/// capacity, and the fill it expects of the goods the land gives it.
pub fn give_share(st: &State, f: usize) -> (f64, f64) {
    if !st.line.on {
        return (1.0, st.f_fill.get(f).copied().unwrap_or(1.0));
    }
    (st.line.give.get(f).copied().unwrap_or(0.0), st.line.fill.get(f).copied().unwrap_or(1.0))
}

/// The wage at which works `f`'s run just pays at the month's prices
/// (`Line::bid`): infinite where the line gives none.
pub fn bid_wage(st: &State, f: usize) -> f64 {
    if !st.line.on {
        return f64::INFINITY;
    }
    st.line.bid.get(f).copied().unwrap_or(f64::INFINITY)
}

pub fn run_share(st: &State, f: usize) -> f64 {
    if !st.line.on {
        return 1.0;
    }
    st.line.run.get(f).copied().unwrap_or(0.0)
}

/// The hands at home this month: what each town's hands make of each good
/// (T * G), and the worker-months it takes in each town.
#[derive(Clone, Debug, Default)]
pub struct AtHome {
    pub q: Vec<f64>,
    pub hours: Vec<f64>,
    /// (T * G): the goods the making takes, and (T * G) the fuel for its heat
    pub asks: crate::mat::Mat,
    pub fuel: crate::mat::Mat,
}

/// The hands the line asked to make at home: as many working months of the
/// town's hours at home as it asked (`Line::home_asked`), never more than the
/// town has (where the line did not settle, each good's making cut alike).
/// What they make, and the goods and fuel they ask of the market for it at the
/// month's prices. Their hours are the household's own: nobody is taken from
/// the hands for hire.
pub fn take_hands(st: &State, C: &Content, P: &Params) -> AtHome {
    let (T, G) = (st.line.towns, C.G);
    let mut out = AtHome { q: vec![0.0; T * G], hours: vec![0.0; T], asks: crate::mat::Mat::zeros(T, G), fuel: crate::mat::Mat::zeros(T, G) };
    if !st.line.on || st.line.hand.len() != T * G || st.line.goods != G || st.line.home.len() != T {
        return out;
    }
    let fuels = &C.fuel_goods;
    let heat_f: Vec<f64> = fuels.iter().map(|&g| C.heat[g]).collect();
    let mut share = vec![0.0; fuels.len()];
    for t in 0..T {
        let mut hours = 0.0;
        for g in 0..G {
            let q = st.line.hand[t * G + g];
            if q > 0.0 {
                if let Some(h) = hand_of(C, g) {
                    hours += q * h.labor;
                }
            }
        }
        if !(hours > 0.0) {
            continue;
        }
        let has = st.line.home[t].max(0.0);
        let cut = if hours > has { has / hours } else { 1.0 };
        out.hours[t] = hours * cut;
        // the fuels' mix at the town's prices, as the line costed the heat
        let fp: Vec<f64> = fuels.iter().map(|&k| if crate::prices::has_price(st, t, k) { st.price[(t, k)] } else { f64::INFINITY }).collect();
        let burns = fp.iter().any(|p| p.is_finite());
        if burns {
            crate::econ::heat_mix(&fp, &heat_f, P.heat_theta, &mut share);
        }
        for g in 0..G {
            let q = st.line.hand[t * G + g] * cut;
            let Some(h) = hand_of(C, g) else { continue };
            if !(q > 0.0) {
                continue;
            }
            out.q[t * G + g] = q;
            for &(k, x) in &h.inputs {
                out.asks[(t, k)] += q * x;
            }
            if h.heat > 0.0 && burns {
                for (j, &k) in fuels.iter().enumerate() {
                    let v = q * h.heat * share[j] / heat_f[j];
                    out.asks[(t, k)] += v;
                    out.fuel[(t, k)] += v;
                }
            }
        }
    }
    out
}

/// What the hands made of their making (`take_hands`), given the market's
/// fill of each good in each town (`fill`, T by G): each good's making goes as
/// far as the scarcest of its goods and its heat allows. The goods they used
/// (T by G) and what they made (T * G).
pub fn made_at_home(C: &Content, home: &AtHome, fill: &crate::mat::Mat) -> (crate::mat::Mat, crate::mat::Mat, Vec<f64>) {
    let G = C.G;
    let T = home.hours.len();
    let mut used = crate::mat::Mat::zeros(T, G);
    let mut fuel = crate::mat::Mat::zeros(T, G);
    let mut made = vec![0.0; T * G];
    for t in 0..T {
        if !(home.hours[t] > 0.0) {
            continue;
        }
        let ha = heat_asked(C, home, t);
        for g in 0..G {
            let q = home.q[t * G + g];
            let Some(h) = hand_of(C, g) else { continue };
            if !(q > 0.0) {
                continue;
            }
            let mut phi = 1.0f64;
            for &(k, _) in &h.inputs {
                phi = phi.min(fill[(t, k)]);
            }
            if h.heat > 0.0 {
                // (the fuel it asked, at each fuel's fill, against the heat it asked)
                let (mut asked, mut got) = (0.0, 0.0);
                for &k in &C.fuel_goods {
                    let share = if home.fuel[(t, k)] > 0.0 { home.fuel[(t, k)] } else { 0.0 };
                    asked += share * C.heat[k];
                    got += share * C.heat[k] * fill[(t, k)];
                }
                if asked > 0.0 {
                    phi = phi.min(got / asked);
                } else {
                    phi = 0.0;
                }
            }
            let phi = phi.clamp(0.0, 1.0);
            let x = q * phi;
            made[t * G + g] = x;
            for &(k, v) in &h.inputs {
                used[(t, k)] += x * v;
            }
            if h.heat > 0.0 {
                for &k in &C.fuel_goods {
                    let a = home.fuel[(t, k)];
                    if a > 0.0 {
                        // (this good's share of the town's fuel for heat)
                        let mine = a * (q * h.heat) / ha.max(1e-300);
                        used[(t, k)] += mine * phi;
                        fuel[(t, k)] += mine * phi;
                    }
                }
            }
        }
    }
    (used, fuel, made)
}

/// The heat the town's hands asked for, all goods together.
fn heat_asked(C: &Content, home: &AtHome, t: usize) -> f64 {
    let G = C.G;
    let mut x = 0.0;
    for g in 0..G {
        if let Some(h) = hand_of(C, g) {
            x += home.q[t * G + g] * h.heat;
        }
    }
    x
}

/// What a unit of good `g` would cost town `t`'s market from a works not yet
/// built: the cheapest method the town knows that makes it, at its usual size
/// and the town's productivity in it (as a works opening there would run, and
/// as `prices::open_new` opens a price), its inputs and heat at the prices
/// `p`, its hands at the town's wage, and its plant at the rate and its wear,
/// with the merchants' spread. NaN where the town knows no such method, or
/// one of its goods has no price.
fn next_works(st: &State, C: &Content, P: &Params, t: usize, g: usize, p: &[f64], spread: f64, priced: &dyn Fn(usize, usize) -> bool) -> f64 {
    let G = C.G;
    let mut best = f64::NAN;
    let heat = heat_unit(st, C, P, t, None, p, priced);
    for m in (0..C.M).filter(|&m| st.know[(t, m)] > crate::prices::KNOWN) {
        let Some(&(o, y)) = C.method_outputs[m].first() else { continue };
        if o != g || !(y > 0.0) || !crate::prices::can_source(st, C, t, m) {
            continue;
        }
        // (before the first year's end has learnt anything, the method's own start)
        let prod = st.method_A.get(m).copied().unwrap_or(C.m_A0[m]) * (0.5 + 0.5 * st.know[(t, m)]);
        let (a, h, l) = crate::econ::firm_coefficients(C, &[m], &[C.m_K0[m]], &[prod]);
        let mut run = l[0] * st.wage[t];
        for k in (0..G).filter(|&k| a[(0, k)] != 0.0) {
            run += a[(0, k)] * p[t * G + k];
        }
        if h[0] > 0.0 {
            run += h[0] * heat;
        }
        let bill: f64 = (0..G).filter(|&k| C.m_cap[(m, k)] > 0.0).map(|k| C.m_cap[(m, k)] * p[t * G + k]).sum();
        let bill = crate::firms::plant_worth(bill, run);
        let v = (run + bill * (P.hurdle + P.depreciation) / 12.0) / y / (1.0 - spread);
        if v.is_finite() && v > 0.0 && !(v >= best) {
            best = v;
        }
    }
    best
}

/// An entry of the line's heap: the delivered cost of way `i` of town `s`'s
/// list to town `t`, cheapest first, and the same on every machine at a tie.
#[derive(Clone, Copy, Debug)]
struct Pair {
    d: f64,
    s: u32,
    t: u32,
    i: u32,
}

impl PartialEq for Pair {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for Pair {}
impl PartialOrd for Pair {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Pair {
    /// reversed, for the heap to give the cheapest first
    fn cmp(&self, o: &Self) -> Ordering {
        o.d.total_cmp(&self.d).then(o.t.cmp(&self.t)).then(o.s.cmp(&self.s)).then(o.i.cmp(&self.i))
    }
}

/// One good's line over every town: what each way gives each town, and each
/// town's price and what set it.
struct Solved {
    price: Vec<f64>,
    set_by: Vec<u8>,
    need: Vec<f64>,
    /// by way: what it gives, all towns together
    gives: Vec<f64>,
    /// (from, to, load, delivered cost) between towns
    moved: Vec<(usize, usize, f64, f64)>,
    /// (way, to, load, delivered cost): every take, the town's own included
    takes: Vec<(usize, usize, f64, f64)>,
    /// the heap's entries taken, for the turn's timer
    pops: u32,
}

/// The line of one good: `ways` with their towns, `lists[s]` the ways of town
/// s cheapest first, `asks` by town, `works(t, x)` what town t's works ask of
/// it for their making at the price `x`, `carried` whether it goes between towns,
/// `reach(s, t)` what a unit's carriage costs from s to t over a unit's cost
/// (`(handling, freight)`: delivered = cost * (1 + handling) + freight), and
/// `hh(t, x)` the households' asking at `x` (None where they buy none).
#[allow(clippy::too_many_arguments)]
fn solve(
    T: usize,
    ways: &[Way],
    lists: &[Vec<usize>],
    active: &[usize],
    asks: &dyn Fn(usize) -> Option<Ask>,
    works: &dyn Fn(usize, f64) -> f64,
    carried: bool,
    reach: &dyn Fn(usize, usize) -> Option<(f64, f64)>,
    hh: &mut dyn FnMut(usize, f64) -> f64,
    buys: &dyn Fn(usize) -> bool,
    next_works: &dyn Fn(usize) -> f64,
    shelf: f64,
) -> Solved {
    let mut out = Solved { price: vec![f64::NAN; T], set_by: vec![0; T], need: vec![0.0; T], gives: vec![0.0; ways.len()], moved: Vec::new(), takes: Vec::new(), pops: 0 };
    let mut left: Vec<f64> = ways.iter().map(|w| w.cap).collect();
    let mut served = vec![0.0f64; T];
    let mut level = vec![f64::NAN; T];
    let mut want = vec![0.0f64; T];
    let mut open = vec![false; T];
    let mut from = vec![0u8; T];
    let mut heap: BinaryHeap<Pair> = BinaryHeap::new();
    let ask: Vec<Option<Ask>> = (0..T).map(asks).collect();
    // what a town would ask at `x`
    let need_at = |t: usize, x: f64, hh: &mut dyn FnMut(usize, f64) -> f64| -> f64 {
        let a = ask[t].unwrap();
        let d = a.fixed + works(t, x) + if buys(t) { hh(t, x) } else { 0.0 };
        a.need(d)
    };
    // the first way of s's list from index i on that has some left and may go to t
    let next = |s: usize, t: usize, mut i: usize, left: &[f64]| -> Option<usize> {
        while i < lists[s].len() {
            let w = lists[s][i];
            if left[w] > 0.0 && (s == t || ways[w].from != From::Hand) {
                return Some(i);
            }
            i += 1;
        }
        None
    };
    let delivered = |s: usize, t: usize, w: usize| -> f64 {
        let c = ways[w].cost;
        if s == t {
            return c;
        }
        match reach(s, t) {
            Some((h, f)) => c * (1.0 + h) + f,
            None => f64::INFINITY,
        }
    };
    let sources: Vec<usize> = active.iter().copied().filter(|&s| !lists[s].is_empty()).collect();
    for &t in active {
        if ask[t].is_none() {
            continue;
        }
        open[t] = true;
        for &s in &sources {
            if s != t && !carried {
                continue;
            }
            if let Some(i) = next(s, t, 0, &left) {
                let d = delivered(s, t, lists[s][i]);
                if d.is_finite() {
                    heap.push(Pair { d, s: s as u32, t: t as u32, i: i as u32 });
                }
            }
        }
    }
    while let Some(Pair { d, s, t, i }) = heap.pop() {
        let (s, t, i) = (s as usize, t as usize, i as usize);
        out.pops += 1;
        if !open[t] {
            continue;
        }
        let w = lists[s][i];
        if !(left[w] > 0.0) {
            if let Some(j) = next(s, t, i + 1, &left) {
                let d = delivered(s, t, lists[s][j]);
                if d.is_finite() {
                    heap.push(Pair { d, s: s as u32, t: t as u32, i: j as u32 });
                }
            }
            continue;
        }
        // a dearer way than any the town has taken: does it still want more at its cost?
        if !(d <= level[t]) {
            let n = need_at(t, d, hh);
            if n <= served[t] * (1.0 + 1e-12) + 1e-15 {
                // it wants no more at this cost: its price lies between its last way's and this one's
                out.price[t] = if level[t].is_nan() {
                    // nothing need be made: the shelf is the last way needed, at what a
                    // kept load is worth (the makers' price next month, less what spoils
                    // and a month's interest), or where the buyers take what it holds
                    // past next month's asking
                    from[t] = 6;
                    let worth = d * ask[t].map_or(0.0, |a| a.keep) * shelf;
                    root(worth, d, 0.0, &mut |x| need_at(t, x, hh))
                } else {
                    from[t] = 4;
                    root(level[t], d, served[t], &mut |x| need_at(t, x, hh))
                };
                out.set_by[t] = from[t];
                out.need[t] = served[t];
                open[t] = false;
                continue;
            }
            level[t] = d;
            want[t] = n;
            from[t] = kind_of(&ways[w], s, t);
        }
        let take = left[w].min(want[t] - served[t]).max(0.0);
        left[w] -= take;
        served[t] += take;
        out.gives[w] += take;
        if s != t && take > 0.0 {
            out.moved.push((s, t, take, d));
        }
        if take > 0.0 {
            out.takes.push((w, t, take, d));
        }
        if want[t] - served[t] <= want[t] * 1e-12 {
            out.price[t] = d;
            out.set_by[t] = from[t];
            out.need[t] = served[t];
            open[t] = false;
            continue;
        }
        heap.push(Pair { d, s: s as u32, t: t as u32, i: i as u32 });
    }
    // every way full and still wanting: the next way is a works to be built
    for &t in active {
        if !open[t] {
            continue;
        }
        out.need[t] = served[t];
        if level[t].is_nan() {
            continue; // no way reaches it: no price from the line
        }
        let top = next_works(t);
        let top = if top > level[t] { top } else { level[t] };
        out.set_by[t] = 5;
        out.price[t] = if buys(t) && need_at(t, top, hh) <= served[t] {
            out.set_by[t] = 4;
            root(level[t], top, served[t], &mut |x| need_at(t, x, hh))
        } else {
            top
        };
    }
    out
}

/// Which kind of way way `w` of town `s` is to town `t`: 1 a works, 2
/// brought, 3 the hand.
fn kind_of(w: &Way, s: usize, t: usize) -> u8 {
    match w.from {
        From::Hand => 3,
        _ if s != t => 2,
        _ => 1,
    }
}

/// The price between `lo` and `hi` at which a town's asking `need(x)`, which
/// falls with the price, is `have`: `lo` where it is no more already, `hi`
/// where it is still more there.
///
/// The search is in logs and keeps the price between one at which more is
/// asked and one at which no more is, until the two are within `ROOT_HELD`;
/// it answers the upper one, so the asking at the answer is never over `have`.
/// Each step tries where a straight line between the two would cross, pulled
/// toward the middle and never further from it than leaves the halvings'
/// count of steps and one more (Oliveira and Takahashi 2020, "An enhancement
/// of the bisection method average performance preserving minmax optimality",
/// from memory): about eight readings of the asking where it bends smoothly,
/// and no more than halving takes where it jumps.
fn root(lo: f64, hi: f64, have: f64, need: &mut dyn FnMut(f64) -> f64) -> f64 {
    if !(lo > 0.0) || !(hi > lo) {
        return hi.max(lo);
    }
    let mut fa = need(lo) - have;
    if !(fa > 0.0) {
        return lo;
    }
    let mut fb = need(hi) - have;
    if fb > 0.0 {
        return hi;
    }
    let (mut a, mut b) = (m::ln(lo), m::ln(hi));
    let wide = b - a;
    if !(wide > 0.0) || !fa.is_finite() || !fb.is_finite() {
        return hi;
    }
    // the halvings that would do it, and one step more allowed
    let (mut halvings, mut w) = (0u32, wide);
    while w > ROOT_HELD && halvings < 80 {
        w *= 0.5;
        halvings += 1;
    }
    let mut span = 0.5 * ROOT_HELD;
    for _ in 0..halvings + 1 {
        span *= 2.0;
    }
    let pull = 0.2 / wide;
    for _ in 0..halvings + 2 {
        if !(b - a > ROOT_HELD) {
            break;
        }
        let mid = 0.5 * (a + b);
        let reach = span - 0.5 * (b - a);
        let straight = (fb * a - fa * b) / (fb - fa);
        let side = if mid >= straight { 1.0 } else { -1.0 };
        let by = pull * (b - a) * (b - a);
        let pulled = if by <= (mid - straight).abs() { straight + side * by } else { mid };
        let x = if (pulled - mid).abs() <= reach { pulled } else { mid - side * reach };
        let y = need(m::exp(x)) - have;
        if y > 0.0 {
            a = x;
            fa = y;
        } else {
            b = x;
            fb = y;
        }
        span *= 0.5;
    }
    m::exp(b)
}

/// How near the two ends of `root`'s search come, in logs of the price: a
/// search's tolerance, a millionth of `SETTLED`.
const ROOT_HELD: f64 = 1e-12;

/// The prices of heat in town `t` at the market (`cell` None) or delivered to
/// a cell, at the prices `p` (infinite where no fuel has a price).
fn heat_unit(st: &State, C: &Content, P: &Params, t: usize, cell: Option<usize>, p: &[f64], priced: &dyn Fn(usize, usize) -> bool) -> f64 {
    let G = C.G;
    let fuels = &C.fuel_goods;
    if fuels.is_empty() {
        return f64::INFINITY;
    }
    let fp: Vec<f64> = fuels
        .iter()
        .map(|&k| {
            if !priced(t, k) {
                return f64::INFINITY;
            }
            let pt = p[t * G + k];
            match cell {
                Some(c) => (pt + st.delta[(k, c)]).max(0.25 * pt),
                None => pt,
            }
        })
        .collect();
    if fp.iter().all(|x| !x.is_finite()) {
        return f64::INFINITY;
    }
    let hf: Vec<f64> = fuels.iter().map(|&k| C.heat[k]).collect();
    let mut share = vec![0.0; fuels.len()];
    crate::econ::heat_mix(&fp, &hf, P.heat_theta, &mut share)
}

/// The month's line, found at its start: every made good's price in every
/// town where it has one is set in `st.price` (and what its makers expect,
/// `st.pexp`), and what the month asks of each way is kept in `st.line`.
pub fn month(st: &mut State, C: &Content, P: &Params, hh: Households) {
    let again = checking().then(|| hh.clone());
    if land_fill() {
        st.line.land_expect = learn_land(st);
    }
    if posted() {
        st.line.posted = post_asks(st);
    }
    let mut line = find(st, C, P, hh, None);
    if let Some(hh) = again {
        line.held = Some(held(st, C, P, &line, hh));
    }
    line.land_expect = std::mem::take(&mut st.line.land_expect);
    line.posted = std::mem::take(&mut st.line.posted);
    // (next month's passes start from this month's line)
    st.line_was.home_price = line.home_price.clone();
    st.line_was.inputs = line.inputs.clone();
    let G = C.G;
    for t in 0..st.T_max.min(st.price.rows) {
        for g in (0..G).filter(|&g| line.made[g]) {
            let mut p = line.price[t * G + g];
            if held_prices() && p.is_finite() && p > 0.0 {
                // a posted price stands until the good's month in the town, and is then
                // set to the year's mean of what the line found; a good with none takes
                // the month's
                let old = st.price[(t, g)];
                let due = posting_month(t, g) == ((st.bm.month as usize + 1) % 12) as u8;
                let year = line.price_year.get(t * G + g).copied().unwrap_or(f64::NAN);
                if old.is_finite() && old > 0.0 && crate::prices::has_price(st, t, g) {
                    p = if due && year.is_finite() && year > 0.0 { year } else { old };
                }
            }
            if p.is_finite() && p > 0.0 && crate::prices::has_price(st, t, g) {
                st.price[(t, g)] = p;
                st.pexp[(t, g)] = p;
                if st.price_anchor.data.len() == st.price.data.len() {
                    // (the sweep's trial: what the works reckon they pay, moved toward the price)
                    let (a, b) = (st.price_anchor[(t, g)], sweep::basis_share());
                    st.price_anchor[(t, g)] = if sweep::on() && b < 1.0 && a.is_finite() && a > 0.0 { m::exp(m::ln(a) + b * (m::ln(p) - m::ln(a))) } else { p };
                }
            }
        }
    }
    st.line = line;
}

thread_local! {
    static CHECK: std::cell::Cell<bool> = std::cell::Cell::new(std::env::var("ISOSTATE_LINE_CHECK").is_ok_and(|v| !v.is_empty() && v != "0"));
    static TRAIL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// One pass of the line's search, for a probe: the goods found again, the
/// most a price moved in logs and how many town-goods moved at all, the most
/// a month at home's price moved, the town-goods whose makers' asks moved,
/// the towns whose households' choice moved since the pass before, and the
/// prices that moved most: (town, good, before, after, what set it).
#[derive(Clone, Debug, Default)]
pub struct Pass {
    pub found: usize,
    pub moved: f64,
    pub movers: usize,
    pub home: f64,
    pub inputs: usize,
    pub chose: usize,
    pub top: Vec<(usize, usize, f64, f64, u8)>,
}

/// Every month's line on this thread from now keeps how each pass went (`Line::trail`).
pub fn set_trail(on: bool) {
    TRAIL.set(on);
}

/// Every month's line on this thread from now is checked against itself
/// (`Line::held`); `ISOSTATE_LINE_CHECK` sets it for a whole run.
pub fn set_check(on: bool) {
    CHECK.set(on);
}

pub fn checking() -> bool {
    CHECK.get()
}

/// What the line found, against itself (supply.md: "the answer put back in
/// holds: every way in use costs no more than the price, and every way left
/// idle costs no less"), as shares of the price.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    /// The most a load a town took cost over its price there.
    pub used: f64,
    /// The most a way with some left cost under the price of a town it reaches.
    pub idle: f64,
    /// The most a price moved when the line was found again from its own prices.
    pub again: f64,
    /// How many prices the line set, and how many it found in the most passes.
    pub prices: usize,
    pub unsettled: usize,
    /// The most a town's hands at home were asked over the hours it has, as a
    /// share of them; and the most a home month's price stood over its floor
    /// in a town whose hands were asked for less than its hours, in logs.
    pub home_over: f64,
    pub home_idle: f64,
}

/// The line `line`, found on `st` this month, checked against itself.
fn held(st: &State, C: &Content, P: &Params, line: &Line, hh: Households) -> Held {
    let (T, G) = (line.towns, line.goods);
    let mut h = Held::default();
    let freight: Vec<f64> = (0..T).map(|s| if st.town_active[s] { crate::carriage::freight_at(st, P, s) } else { 0.0 }).collect();
    let price = |t: usize, g: usize| line.price[t * G + g];
    for g in (0..G).filter(|&g| line.made[g]) {
        for &(_, t, q, d) in &line.takes[g] {
            let p = price(t, g);
            if q > 0.0 && p.is_finite() && p > 0.0 {
                h.used = h.used.max((d - p) / p);
            }
        }
        let traded = C.traded.get(g).copied().unwrap_or(true);
        for (w, way) in line.ways[g].iter().enumerate() {
            let left = way.cap - line.gives[g][w];
            if !(left > 1e-9 * way.cap.min(1e12).max(1e-12)) {
                continue;
            }
            let s = way.town;
            for t in (0..T).filter(|&t| st.town_active[t] && price(t, g).is_finite()) {
                if t != s && (!traded || way.from == From::Hand) {
                    continue;
                }
                let d = if t == s {
                    way.cost
                } else {
                    let c = st.town_cost[(s, t)];
                    if !c.is_finite() {
                        continue;
                    }
                    way.cost * (1.0 + P.handling) + freight[s] * C.weight[g] * c
                };
                let p = price(t, g);
                h.idle = h.idle.max((p - d) / p);
            }
        }
    }
    // put back in: the line found again from its own prices
    let mut start = st.price.data[..T * G].to_vec();
    for k in 0..T * G {
        if line.made[k % G] && line.price[k].is_finite() && line.price[k] > 0.0 {
            start[k] = line.price[k];
        }
    }
    let again = find(st, C, P, hh, Some(Start { price: &start, home: &line.home_price, inputs: &line.inputs, curves: &line.curves, home_step: &line.home_step }));
    for k in (0..T * G).filter(|&k| line.made[k % G]) {
        let (a, b) = (line.price[k], again.price[k]);
        if a.is_finite() && a > 0.0 {
            h.prices += 1;
            h.again = h.again.max(if b.is_finite() { ((b - a) / a).abs() } else { f64::INFINITY });
        }
    }
    h.unsettled = usize::from(line.passes >= passes_most());
    for t in 0..T.min(line.home.len()) {
        let has = line.home[t];
        if !(has > 0.0) {
            continue;
        }
        let r = line.home_asked[t] / has;
        h.home_over = h.home_over.max(r - 1.0);
        if r < 1.0 - HOME_HELD {
            h.home_idle = h.home_idle.max(m::ln(line.home_price[t]) - m::ln(line.home_floor[t]));
        }
    }
    h
}

/// Where a line's search starts: the made goods' prices (T * G), a month at
/// home's price (T) and the goods the makers take (T * G).
#[derive(Clone, Copy)]
pub struct Start<'a> {
    pub price: &'a [f64],
    pub home: &'a [f64],
    pub inputs: &'a [f64],
    pub(crate) curves: &'a [Curve],
    pub(crate) home_step: &'a [f64],
}

/// The line on the state as it stands, found again until it settles, or for
/// `PASSES`: from `start` where given, else from the month's prices and what
/// last month's line left (`State::line_was`).
pub fn find(st: &State, C: &Content, P: &Params, hh: Households, start: Option<Start>) -> Line {
    use crate::turn_times::{lap, Step};
    let mut laps = crate::turn_times::laps();
    let timed = laps.is_some();
    let (hh_secs, hh_calls, pops) = (std::cell::Cell::new(0.0f64), std::cell::Cell::new(0u32), std::cell::Cell::new(0u32));
    let (T, G) = (st.T_max.min(st.price.rows), C.G);
    let made = made_goods(C);
    let (order, mut reads) = upstream_first(C, &made);
    let year = year_of(st, C);
    let spread = P.merchant_spread.clamp(0.0, 0.99);
    let active: Vec<usize> = (0..T).filter(|&t| st.town_active[t]).collect();
    let priced = |t: usize, g: usize| crate::prices::has_price(st, t, g);
    let start = start.unwrap_or(Start { price: &st.price.data, home: &st.line_was.home_price, inputs: &st.line_was.inputs, curves: &st.line.curves, home_step: &st.line.home_step });
    let mut p: Vec<f64> = if start.price.len() >= T * G { start.price[..T * G].to_vec() } else { st.price.data[..T * G].to_vec() };
    let runs = runs(st, C, P, &made);
    // what each works' plant can give with all its hands come (`Line::plant`)
    let mut plant = vec![0.0; st.f_alive.len()];
    for r in &runs {
        if r.f < plant.len() {
            plant[r.f] = st.f_K[r.f] * r.yld * r.fill;
        }
    }
    let mut run_ix = vec![usize::MAX; st.F_count];
    for (i, r) in runs.iter().enumerate() {
        run_ix[r.f] = i;
    }
    // what each works asks over its run (`over_run`): its plant's bill, and the ask as last costed
    let bills: Vec<f64> = if full_cost() { runs.iter().map(|r| plant_bill(st, C, r.f)).collect() } else { vec![0.0; runs.len()] };
    let mut over = vec![0.0; runs.len()];
    // (what a unit of each works' good costs it this month, with what it asks over its run)
    let mut full = vec![f64::NAN; runs.len()];
    let mut by_good: Vec<Vec<usize>> = vec![Vec::new(); G];
    for (r, run) in runs.iter().enumerate() {
        by_good[run.good].push(r);
    }
    let loss = crate::tree::month_loss(C, P);
    let serving = crate::wants::serving(&hh.servers, G);
    // what a good's line reads beside its inputs and fuels: the goods that serve
    // a need with it
    for g in (0..G).filter(|&g| made[g]) {
        for &s in &serving[g] {
            reads[g].extend(hh.servers[s].iter().map(|x| x.0).filter(|&k| k != g && k < G && made[k]));
        }
        reads[g].sort_unstable();
        reads[g].dedup();
    }
    // the asks that do not read the price: last month's other buyers' (`Was::fixed`). The
    // works' and the hands' are asked again of the goods, pass by pass, from what the line
    // asks them to make (`made_in` below)
    let mut asks = vec![Ask { fixed: 0.0, stock: 0.0, keep: 0.0 }; T * G];
    let fixed_was = &st.line_was.fixed;
    for &t in &active {
        for g in (0..G).filter(|&g| made[g]) {
            let k = t * G + g;
            let fixed = fixed_was.get(t * st.price.cols + g).copied().filter(|x| x.is_finite()).unwrap_or(0.0).max(0.0);
            asks[k] = Ask { fixed, stock: st.inv[(t, g)].max(0.0), keep: (1.0 - loss[g]).clamp(0.0, 1.0) };
        }
    }
    // the hands that can make each good, by town
    let hand_ok: Vec<bool> = (0..G).map(|g| made[g] && hand_can(C, st, g, year)).collect();
    // the hours at home: what each town's households have of their own, the
    // least a month of it is paid (its people's pay at the town's wage), and
    // its price, found with the goods' (a bracket in logs, a town at a time)
    let mut home = vec![0.0; T];
    let mut home_floor = vec![f64::NAN; T];
    for &t in &active {
        let (months, hands) = crate::who_works::home(st, P, t);
        if months > 0.0 && hands > 0.0 && st.wage[t] > 0.0 {
            home[t] = months;
            home_floor[t] = st.wage[t] * hands / months;
        }
    }
    // (each month's search starts at last month's price, never under the floor)
    let was = |t: usize| -> f64 {
        match start.home.get(t).copied() {
            Some(x) if x.is_finite() && x > 0.0 => x.max(home_floor[t]),
            _ => home_floor[t],
        }
    };
    let mut omega: Vec<f64> = (0..T).map(|t| if home[t] > 0.0 { was(t) } else { f64::NAN }).collect();
    let mut om_step = vec![1.0f64; T];
    if carry() && start.home_step.len() == T {
        for t in 0..T {
            let s = start.home_step[t];
            if s.is_finite() && s > 0.0 {
                om_step[t] = (2.0 * s).min(1.0);
            }
        }
    }
    let mut om_sign = vec![0.0f64; T];
    let mut home_asked = vec![0.0; T];
    // the most the search raises a month at home's price over its floor: a bound on the
    // search, never met by buyers who read the price (`HOME_REACH`)
    let om_top: Vec<f64> = (0..T).map(|t| if home[t] > 0.0 { m::ln(home_floor[t] * HOME_REACH) } else { f64::NAN }).collect();
    // the goods the works' and the hands' making takes, as the last pass asked it of them
    // (T * G; the first pass reads last month's), and when each good's last moved
    let mut made_in = if start.inputs.len() == T * G { start.inputs.to_vec() } else { vec![0.0; T * G] };
    let mut in_dir = vec![0.0; T * G];
    // FOR ROUND FIVE'S TRIALS (`ISOSTATE_ASK_BRACKET=1`): the makers' asking of a good is
    // closed on between the most it was held at and still asked for more (`in_lo`) and the
    // least it was held at and asked for less (`in_hi`), by halves, where the old step went
    // half way once and then all the way
    static BRACKET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let bracket = *BRACKET.get_or_init(|| std::env::var("ISOSTATE_ASK_BRACKET").is_ok_and(|v| v.trim() == "1"));
    let mut in_lo = vec![f64::NAN; if bracket { T * G } else { 0 }];
    let mut in_hi = vec![f64::NAN; if bracket { T * G } else { 0 }];
    // (until it is held between the two it steps from last month's asking by a twentieth,
    // then twice that, and so on: next month's asking is mostly this month's)
    let mut in_step = vec![ASK_STEP; if bracket { T * G } else { 0 }];
    let mut in_at = vec![0usize; G];
    // what the makers ask of each good in each town along its price (T * G), as the last
    // pass gave them their making (none before the first pass, which reads last month's)
    let mut curve: Vec<Curve> = vec![Curve::default(); T * G];
    let mut curved = false;
    if carry() && start.curves.len() == T * G {
        curve = start.curves.to_vec();
        curved = true;
    }
    let fuels_made: Vec<usize> = C.fuel_goods.clone();
    let heat_of: Vec<f64> = fuels_made.iter().map(|&k| C.heat[k]).collect();
    let mut line = Line {
        on: true,
        towns: T,
        goods: G,
        made: made.clone(),
        run: vec![0.0; st.f_alive.len()],
        give: vec![0.0; st.f_alive.len()],
        fill: vec![1.0; st.f_alive.len()],
        hand: vec![0.0; T * G],
        hand_cost: vec![f64::NAN; T * G],
        price: vec![f64::NAN; T * G],
        need: vec![0.0; T * G],
        set_by: vec![0; T * G],
        ways: vec![Vec::new(); G],
        takes: vec![Vec::new(); G],
        gives: vec![Vec::new(); G],
        brought: vec![Vec::new(); T * G],
        sent: vec![0.0; T * G],
        asks: asks.clone(),
        next: vec![f64::NAN; T * G],
        serving: serving.clone(),
        shelf: 1.0 / (1.0 + P.hurdle / 12.0),
        home: home.clone(),
        home_floor: home_floor.clone(),
        way_of: vec![u32::MAX; st.f_alive.len()],
        bid: vec![f64::INFINITY; st.f_alive.len()],
        charge: vec![0.0; st.f_alive.len()],
        plant,
        ..Line::default()
    };
    let traded: Vec<bool> = (0..G).map(|g| C.traded.get(g).copied().unwrap_or(true)).collect();
    let freight: Vec<f64> = (0..T).map(|s| if st.town_active[s] { crate::carriage::freight_at(st, P, s) } else { 0.0 }).collect();
    let mut chosen: Vec<Option<Chosen>> = vec![None; T];
    // each good's last finding, kept until something it reads moves; a count
    // of findings stamps when each good was found and when each price, and
    // each town's choice, last moved
    let mut kept: Vec<Option<(Solved, Vec<Way>)>> = (0..order.len()).map(|_| None).collect();
    let (mut stamp, mut found_at, mut moved_at, mut chose_at, mut home_at) = (0usize, vec![0usize; G], vec![0usize; G], 0usize, 0usize);
    let mut chose_was: Vec<Option<Chosen>> = vec![None; T];
    // each town's worth of a shilling, in logs, as the last plain passes chose it
    let mut lams: Vec<Vec<[f64; 4]>> = vec![Vec::new(); T];
    let mut moved = f64::INFINITY;
    let mut passes = 0;
    let offered_of = |p: &[f64]| -> Vec<f64> {
        let mut o = p.to_vec();
        for t in 0..T {
            for g in 0..G {
                if !priced(t, g) {
                    o[t * G + g] = f64::INFINITY;
                }
            }
        }
        o
    };
    lap(&mut laps, Step::LineSetup);
    let trail = TRAIL.get();
    // (the month played as one sweep, a trial: sweep.rs)
    let sweeping = sweep::on();
    if sweeping {
        let laid = sweep::Laid { T, G, order: &order, runs: &runs, run_ix: &run_ix, by_good: &by_good, asks: &asks, hand_ok: &hand_ok, home: &home, home_floor: &home_floor, om_top: &om_top, active: &active, serving: &serving, traded: &traded, freight: &freight, fuels: &fuels_made, heat_of: &heat_of, spread, shelf: line.shelf };
        let basis: Vec<f64> = (0..T * G).map(|k| match st.price_anchor.data.get(k) {
            Some(&a) if made[k % G] && sweep::basis_share() < 1.0 && a.is_finite() && a > 0.0 && st.price_anchor.data.len() == st.price.data.len() => a,
            _ => p[k],
        }).collect();
        let s = sweep::sweep(st, C, P, &hh, &laid, &basis, &offered_of(&p), &omega, &priced);
        (kept, chosen, made_in, home_asked, omega, passes, moved) = (s.kept, s.chosen, s.made_in, s.home_asked, s.omega, 1, 0.0);
        lap(&mut laps, Step::LineSolve);
    }
    while !sweeping && passes < passes_most() {
        passes += 1;
        let mut pass = Pass::default();
        let before = p.clone();
        // the households' choice at the prices as they stand
        let mut offered = offered_of(&p);
        stamp += 1;
        for &t in &active {
            chosen[t] = (t < hh.towns.len()).then(|| hh.choose(t, &offered[t * G..(t + 1) * G]));
            // A price the households hold up creeps to its place a pass at a time: what they
            // chose (the worth of a shilling, or the share of the floors their money reaches)
            // moves the price, and the price what they choose, each by a steady share of the
            // last move. Where three plain passes show such a creep, the choice is carried to
            // where it leads (Aitken's), and the passes go on from there.
            if let Some(c) = chosen[t].as_mut() {
                let lg = |x: f64| if x.is_finite() && x > 0.0 { m::ln(x) } else { f64::NAN };
                lams[t].push([lg(c.ch[0].lam), lg(c.ch[1].lam), lg(c.ch[0].below), lg(c.ch[1].below)]);
                if lams[t].len() == 3 {
                    let h = std::mem::take(&mut lams[t]);
                    for k in 0..4 {
                        let (d1, d2) = (h[1][k] - h[0][k], h[2][k] - h[1][k]);
                        let r = d2 / d1;
                        if d1.is_finite() && d2.is_finite() && d1 != 0.0 && r.abs() < 0.95 && r != 0.0 {
                            let x = m::exp(h[2][k] + d2 * r / (1.0 - r));
                            match k {
                                0 | 1 => c.ch[k].lam = x,
                                _ => c.ch[k - 2].below = x.min(1.0),
                            }
                        }
                    }
                }
            }
            if Chosen::apart(chose_was[t].as_ref(), chosen[t].as_ref()) > SETTLED {
                chose_at = stamp;
                pass.chose += 1;
            }
            chose_was[t] = chosen[t].clone();
        }
        lap(&mut laps, Step::LineChoose);
        let mut any = false;
        for (j, &g) in order.iter().enumerate() {
            let stale = kept[j].is_none() || reads[g].iter().any(|&k| moved_at[k] > found_at[g]) || (!serving[g].is_empty() && chose_at > found_at[g]) || (hand_ok[g] && home_at > found_at[g]) || in_at[g] > found_at[g];
            if !stale {
                continue;
            }
            any = true;
            stamp += 1;
            found_at[g] = stamp;
            pass.found += 1;
            // the ways, at the prices as they stand
            let mut ways: Vec<Way> = Vec::new();
            let mut lists: Vec<Vec<usize>> = vec![Vec::new(); T];
            for &r in &by_good[g] {
                let run = &runs[r];
                let t = run.town;
                if !(run.cap > 0.0) || !priced(t, g) {
                    continue;
                }
                let Some(unit) = unit_cost(st, C, P, run, &p, &priced, spread) else { continue };
                full[r] = unit + over_run(st, P, run, unit, bills[r], spread);
                // (a works that has posted its price stands at it, and never under its run's cost)
                let ask = match st.line.posted.get(run.f) {
                    Some(&a) if posted() && a.is_finite() => a.max(unit),
                    _ => full[r],
                };
                over[r] = ask - unit;
                lists[t].push(ways.len());
                ways.push(Way { from: From::Works(run.f), town: t, cost: ask, cap: run.cap });
            }
            if hand_ok[g] {
                let h = hand_of(C, g).unwrap();
                for &t in &active {
                    if !priced(t, g) || !(home[t] > 0.0 && omega[t] > 0.0) {
                        continue;
                    }
                    let mut cost = h.labor * omega[t];
                    let mut ok = true;
                    // (of a good it takes that came short last month, the hands make no more
                    // than what the town got of it allows: salt the town lacks salts no meat,
                    // and brass nobody made turns no slide rules, however cheap their prices)
                    let mut cap = f64::INFINITY;
                    for &(k, q) in &h.inputs {
                        if !priced(t, k) {
                            ok = false;
                            break;
                        }
                        cost += q * p[t * G + k];
                        if st.fill.rows > t && st.fill.cols > k && st.requests.rows > t && st.requests.cols > k && q > 0.0 {
                            let got = st.fill[(t, k)].clamp(0.0, 1.0);
                            if got < 1.0 {
                                cap = cap.min(got * st.requests[(t, k)].max(0.0) / q);
                            }
                        }
                    }
                    if !(cap > 0.0) {
                        ok = false;
                    }
                    if h.heat > 0.0 {
                        cost += h.heat * heat_unit(st, C, P, t, None, &p, &priced);
                    }
                    let unit = cost / (1.0 - spread);
                    // (a works that could be built for less capping the hand's price was tried on
                    // 20 December 2026: with no hand below it, works were asked for without end,
                    // 76,000 of them on planet 1 by 1775; see the state page)
                    if ok && unit.is_finite() && unit > 0.0 {
                        lists[t].push(ways.len());
                        ways.push(Way { from: From::Hand, town: t, cost: unit, cap });
                    }
                }
            }
            for list in lists.iter_mut() {
                list.sort_by(|&a, &b| ways[a].cost.total_cmp(&ways[b].cost).then(a.cmp(&b)));
            }
            let row_of = |t: usize| &offered[t * G..(t + 1) * G];
            let ask_of = |t: usize| {
                let k = t * G + g;
                (priced(t, g) && st.town_active[t]).then(|| Ask { fixed: asks[k].fixed + if curved { 0.0 } else { made_in[k] }, ..asks[k] })
            };
            // (under `held_prices` the buyers and the makers read the posted price, whatever the line tries)
            let held = held_prices();
            let posted_at: Vec<f64> = (0..T).map(|t| if held { p[t * G + g] } else { f64::NAN }).collect();
            let read = |t: usize, x: f64| if posted_at[t].is_finite() && posted_at[t] > 0.0 { posted_at[t] } else { x };
            let works_at = |t: usize, x: f64| -> f64 { if curved { curve[t * G + g].at(read(t, x)) } else { 0.0 } };
            let reach = |s: usize, t: usize| {
                let c = st.town_cost[(s, t)];
                c.is_finite().then(|| (P.handling, freight[s] * C.weight[g] * c))
            };
            let buys = |t: usize| !serving[g].is_empty() && chosen[t].is_some() && t < hh.towns.len();
            let mut hh_at = |t: usize, x: f64| match &chosen[t] {
                Some(c) if timed => {
                    let t0 = std::time::Instant::now();
                    let q = hh.one(t, c, &serving[g], row_of(t), g, read(t, x));
                    hh_secs.set(hh_secs.get() + t0.elapsed().as_secs_f64());
                    hh_calls.set(hh_calls.get() + 1);
                    q
                }
                Some(c) => hh.one(t, c, &serving[g], row_of(t), g, read(t, x)),
                None => 0.0,
            };
            let next = |t: usize| next_works(st, C, P, t, g, &p, spread, &priced);
            lap(&mut laps, Step::LineWays);
            let solved = solve(T, &ways, &lists, &active, &ask_of, &works_at, traded[g], &reach, &mut hh_at, &buys, &next, line.shelf);
            pops.set(pops.get() + solved.pops);
            lap(&mut laps, Step::LineSolve);
            // (the goods after it, and the households' choice among them, read it at once)
            let mut most = 0.0f64;
            for &t in &active {
                let x = solved.price[t];
                if x.is_finite() && x > 0.0 && priced(t, g) {
                    let a = p[t * G + g];
                    if held && a > 0.0 && a.is_finite() {
                        continue; // the posted price stands
                    }
                    most = most.max(if a > 0.0 && a.is_finite() { (m::ln(x) - m::ln(a)).abs() } else { f64::INFINITY });
                    p[t * G + g] = x;
                    offered[t * G + g] = x;
                }
            }
            if most > SETTLED {
                moved_at[g] = stamp;
            }

            kept[j] = Some((solved, ways));
        }
        moved = 0.0f64;
        let mut movers: Vec<(usize, usize, f64, f64)> = Vec::new();
        for &t in &active {
            for &g in &order {
                let (a, b) = (before[t * G + g], p[t * G + g]);
                if a > 0.0 && b > 0.0 && a.is_finite() && b.is_finite() {
                    let d = (m::ln(b) - m::ln(a)).abs();
                    moved = moved.max(d);
                    if d > SETTLED {
                        movers.push((t, g, a, b));
                    }
                }
            }
        }
        movers.sort_by(|x, y| (m::ln(y.3) - m::ln(y.2)).abs().total_cmp(&(m::ln(x.3) - m::ln(x.2)).abs()).then(x.0.cmp(&y.0)).then(x.1.cmp(&y.1)));
        pass.moved = moved;
        pass.movers = movers.len();
        movers.truncate(6);
        if trail {
            pass.top = movers.iter().map(|&(t, g, a, b)| (t, g, a, b, order.iter().position(|&x| x == g).and_then(|j| kept[j].as_ref()).map_or(0, |k| k.0.set_by[t]))).collect();
        }
        line.why = movers
            .iter()
            .take(2)
            .map(|&(t, g, _, _)| {
                let k = t * G + g;
                let c: Vec<Asked> = curve[k].falls.clone();
                let ways: Vec<String> = kept[order.iter().position(|&x| x == g).unwrap()]
                    .as_ref()
                    .map(|(sv, ws)| ws.iter().enumerate().filter(|(_, w)| w.town == t).map(|(v, w)| format!("{:?} {:.3}x{:.1} gave {:.1}", w.from, w.cost, w.cap.min(1e9), sv.gives[v])).collect())
                    .unwrap_or_default();
                format!(
                    "{} town {t}: fixed {:.1} stock {:.1} made_in {:.1} curve {:?} ways {:?}",
                    C.good_name[g],
                    asks[k].fixed,
                    asks[k].stock,
                    made_in[k],
                    c.iter().take(8).map(|x| format!("{:.1} to {:.3} s {:.2} e {:.2}", x.q, x.top, x.s, x.e)).collect::<Vec<_>>(),
                    ways
                )
            })
            .collect();
        line.movers = movers;
        // the hours at home each town's buyers asked of its hands at the home's price, and
        // the goods the works' and the hands' making takes for what the line gave of them,
        // each along the good's price
        home_asked.iter_mut().for_each(|x| *x = 0.0);
        let mut new_in = vec![0.0; T * G];
        let mut new_curve: Vec<Vec<Asked>> = vec![Vec::new(); T * G];
        let mut mix = vec![0.0; fuels_made.len()];
        let mut fp = vec![0.0; fuels_made.len()];
        for (j, k) in kept.iter().enumerate() {
            let g = order[j];
            let Some((solved, ways)) = k else { continue };
            let h = hand_of(C, g);
            // (each town's buyers of the good who read its price: their share of what was
            // asked of it, and how fast their asking falls as it climbs, read once a town)
            let mut pace: Vec<Option<(f64, f64)>> = vec![None; T];
            // (each town's ways with room left, cheapest first, for the rival of a way that
            // sets the price)
            let mut room_at: Vec<Vec<f64>> = vec![Vec::new(); T];
            for (v, o) in ways.iter().enumerate() {
                if o.cap - solved.gives[v] > 0.0 && !o.cost.is_nan() {
                    room_at[o.town].push(o.cost);
                }
            }
            for r in room_at.iter_mut() {
                r.sort_by(|a, b| a.total_cmp(b));
            }
            for (w, way) in ways.iter().enumerate() {
                let q = solved.gives[w];
                if !(q > 0.0) {
                    continue;
                }
                let t = way.town;
                // what a unit of the good costs this way, the way's runs that give `q`, and
                // the goods and heat a run takes
                let (x, per, inputs, heat, cell): (f64, f64, &[(usize, f64)], f64, Option<usize>) = match (way.from, h) {
                    (From::Works(f), _) => {
                        // a works asks for its run's goods and heat for the runs that give what
                        // the line gave of it, as the month's hiring will ask them (econ's
                        // `q_des`), its heat in the mix its fuels' prices at its cell make
                        let Some(r) = run_ix.get(f).and_then(|&i| runs.get(i)) else { continue };
                        (q / (r.yld * r.fill.max(0.05)), r.yld * (1.0 - spread), &r.inputs, r.heat, Some(r.cell))
                    }
                    (From::Hand, Some(h)) => {
                        home_asked[t] += q * h.labor;
                        (q, 1.0 - spread, &h.inputs, h.heat, None)
                    }
                    _ => continue,
                };
                // the most a unit can cost and still be needed: the town's price where it costs
                // less (then it stops past it), and where it sets the price, the next way of the
                // town's with room to take its place (none: it is kept at any cost), while the
                // buyers who read the price climbing with its cost buy less
                let pb = solved.price[t];
                let sets = !(pb > way.cost * (1.0 + 1e-9));
                let rival = if !sets {
                    pb
                } else {
                    let r = &room_at[t];
                    let above = way.cost * (1.0 + 1e-9);
                    r.get(r.partition_point(|&c| !(c > above))).copied().unwrap_or(f64::INFINITY)
                };
                let room = rival - way.cost;
                let (share, e) = if sets && pb.is_finite() && pb > 0.0 && !serving[g].is_empty() && t < hh.towns.len() {
                    *pace[t].get_or_insert_with(|| match &chosen[t] {
                        Some(c) => {
                            let row = &offered[t * G..(t + 1) * G];
                            let d0 = hh.one(t, c, &serving[g], row, g, pb);
                            let d1 = hh.one(t, c, &serving[g], row, g, pb * 1.05);
                            let all = solved.need[t].max(d0);
                            if d0 > 0.0 && d1 > 0.0 && all > 0.0 {
                                ((d0 / all).clamp(0.0, 1.0), (m::ln(d0) - m::ln(d1)).max(0.0) / m::ln(1.05))
                            } else {
                                (0.0, 0.0)
                            }
                        }
                        None => (0.0, 0.0),
                    })
                } else {
                    (0.0, 0.0)
                };
                let mut add = |k: usize, ask: f64, slope: f64| {
                    new_in[t * G + k] += ask;
                    let top = if slope > 0.0 && room.is_finite() { p[t * G + k] + room / slope } else { f64::INFINITY };
                    new_curve[t * G + k].push(Asked { q: ask, top, slope, pa: p[t * G + k], pb: way.cost, s: share, e });
                };
                for &(k, v) in inputs {
                    add(k, x * v, v / per);
                }
                if heat > 0.0 && !fuels_made.is_empty() {
                    for (i, &k) in fuels_made.iter().enumerate() {
                        fp[i] = if !priced(t, k) {
                            f64::INFINITY
                        } else {
                            match cell {
                                Some(c) => (p[t * G + k] + st.delta[(k, c)]).max(0.25 * p[t * G + k]),
                                None => p[t * G + k],
                            }
                        };
                    }
                    if fp.iter().any(|x| x.is_finite()) {
                        crate::econ::heat_mix(&fp, &heat_of, P.heat_theta, &mut mix);
                        for (i, &k) in fuels_made.iter().enumerate() {
                            if mix[i] > 0.0 {
                                add(k, x * heat * mix[i] / heat_of[i], heat * mix[i] / heat_of[i] / per);
                            }
                        }
                    }
                }
            }
        }
        // (where a good's inputs asked turn back the way they came, as when the making of one
        // good dears the next and its rival way wins it back, they move half way: the passes
        // close on the point the two ways cost the same)
        // (an input that moved by less than `HOME_HELD` of itself is held where it was, so that
        // the passes end; were it followed by a hair, a good whose cheap way it fills to the brim
        // would flip between that way's cost and the next's for ever)
        for (k, x) in new_in.iter().enumerate() {
            let d = *x - made_in[k];
            if !(d.abs() > HOME_HELD * x.abs().max(made_in[k].abs()).max(1e-9)) {
                continue;
            }
            if bracket {
                // (held at `m0` the makers asked for more, or for less: the asking that holds
                // lies on that side of it. A bound it has since crossed is forgotten.)
                let m0 = made_in[k];
                if d > 0.0 {
                    if in_hi[k].is_finite() && m0 >= in_hi[k] {
                        in_hi[k] = f64::NAN;
                    }
                    in_lo[k] = if in_lo[k].is_finite() { in_lo[k].max(m0) } else { m0 };
                } else {
                    if in_lo[k].is_finite() && m0 <= in_lo[k] {
                        in_lo[k] = f64::NAN;
                    }
                    in_hi[k] = if in_hi[k].is_finite() { in_hi[k].min(m0) } else { m0 };
                }
                let last = passes + 1 >= passes_most();
                let next = if in_lo[k].is_finite() && in_hi[k].is_finite() {
                    let (lo, hi) = (in_lo[k], in_hi[k]);
                    if last || hi - lo <= HOME_HELD * hi.abs().max(1e-9) {
                        lo // closed, or the last pass to come: it stands at the most the good's price bears
                    } else if *x > lo && *x < hi {
                        *x
                    } else {
                        0.5 * (lo + hi)
                    }
                } else if !(m0 > crate::prices::UNIT_CRUMB) {
                    *x // from nothing: there is no asking to step from
                } else {
                    let s = in_step[k];
                    in_step[k] = (2.0 * s).min(1e6);
                    if d > 0.0 { x.min(m0 * (1.0 + s)) } else { x.max(m0 / (1.0 + s)) }
                };
                in_dir[k] = d;
                if next != m0 {
                    made_in[k] = next;
                    in_at[k % G] = stamp + 1;
                    any = true;
                    pass.inputs += 1;
                }
                continue;
            }
            made_in[k] = if d * in_dir[k] < 0.0 { made_in[k] + 0.5 * d } else { *x };
            in_dir[k] = d;
            in_at[k % G] = stamp + 1;
            any = true;
            pass.inputs += 1;
        }
        // the makers' asks along the price, each in its share of what the passes hold them at
        for (k, c) in new_curve.iter_mut().enumerate() {
            let raw: f64 = c.iter().map(|x| x.q).sum();
            if raw > 0.0 {
                let f = made_in[k] / raw;
                c.iter_mut().for_each(|x| x.q *= f);
            } else if made_in[k] > 0.0 {
                c.push(Asked { q: made_in[k], top: f64::INFINITY, slope: 0.0, pa: 0.0, pb: 0.0, s: 0.0, e: 0.0 });
            }
        }
        curve = new_curve.into_iter().map(Curve::of).collect();
        curved = true;
        // A month at home's price steps each pass by the log of the hours asked over the hours
        // there are (the step that would clear them were the buyers' spending on them to stay
        // put), and each time the hours turn from too many to too few, or back, its steps are
        // halved: so it closes on its place, even where a way of another kind takes over from
        // the hand at a price and the hours asked leap there.
        let mut home_moved = 0.0f64;
        for &t in &active {
            if !(home[t] > 0.0) {
                continue;
            }
            let (x, floor, top) = (m::ln(omega[t]), m::ln(home_floor[t]), om_top[t]);
            let r = home_asked[t] / home[t];
            let over = r > 1.0 + HOME_HELD;
            let under = r < 1.0 - HOME_HELD && x > floor + 1e-12;
            if !(over || under) {
                continue;
            }
            let ly = if r > 0.0 { m::ln(r) } else { floor - x };
            if om_sign[t] != 0.0 && ly * om_sign[t] < 0.0 {
                om_step[t] *= 0.5;
            }
            om_sign[t] = ly.signum();
            let next = (x + om_step[t] * ly).clamp(floor, top);
            if (next - x).abs() > 0.0 {
                home_moved = home_moved.max((next - x).abs());
                omega[t] = m::exp(next);
            }
        }
        if home_moved > 0.0 {
            stamp += 1;
            home_at = stamp;
            moved = moved.max(home_moved);
            any = true;
        } else if any {
            stamp += 1;
        }
        lap(&mut laps, Step::LineAsks);
        if trail {
            pass.home = home_moved;
            line.trail.push(pass);
        }
        if !any {
            break;
        }
    }
    let last: Option<Vec<(Solved, Vec<Way>)>> = kept.into_iter().collect();
    line.passes = passes;
    line.moved = moved;
    // what the line asks of every way, as the last pass found it
    if let Some(all) = last {
        let row = offered_of(&p);
        line.took = vec![(0.0, 0.0, 0.0); T * G];
        for (j, (solved, ways)) in all.into_iter().enumerate() {
            let g = order[j];
            for &t in &active {
                let k = t * G + g;
                line.price[k] = solved.price[t];
                line.need[k] = solved.need[t];
                line.set_by[k] = solved.set_by[t];
                let x = solved.price[t];
                let theirs = match chosen.get(t).and_then(|c| c.as_ref()) {
                    Some(c) if !serving[g].is_empty() && t < hh.towns.len() && x.is_finite() && x > 0.0 => hh.one(t, c, &serving[g], &row[t * G..(t + 1) * G], g, x),
                    _ => 0.0,
                };
                line.took[k] = (theirs, asks[k].fixed + made_in[k], asks[k].stock);
            }
            // what each way's unit cost under the price where it sold best, at its own town
            let mut room_w = vec![f64::NEG_INFINITY; ways.len()];
            for &(w, t, q, d) in &solved.takes {
                let x = solved.price[t];
                if q > 0.0 && x.is_finite() {
                    let r = if t == ways[w].town { x - d } else { (x - d) / (1.0 + P.handling) };
                    room_w[w] = room_w[w].max(r);
                }
            }
            for (w, way) in ways.iter().enumerate() {
                if let From::Works(f) = way.from {
                    if let Some(r) = run_ix.get(f).and_then(|&i| runs.get(i)) {
                        if f < line.bid.len() && r.hours > 0.0 && room_w[w].is_finite() {
                            // (under `posted` its hands are worth to it all its good fetches over its run, its ask's part over the run too)
                            let own = if posted() { run_ix.get(f).and_then(|&i| over.get(i)).copied().unwrap_or(0.0) } else { 0.0 };
                            let b = st.wage[r.town] + (room_w[w].max(0.0) + own) * (1.0 - spread) * r.yld / r.hours;
                            line.bid[f] = if line.bid[f].is_finite() { line.bid[f].max(b) } else { b };
                        }
                    }
                }
            }
            for (w, way) in ways.iter().enumerate() {
                match way.from {
                    From::Works(f) => {
                        // the share of its capacity it aims at so that the hands that come
                        // to it at the hiring's pace work up what the line gives it; one with
                        // more hands than that aims at what it gives, and sheds them at the
                        // hiring's pace
                        if let Some(r) = run_ix.get(f).and_then(|&i| runs.get(i)) {
                            let (K, kf) = (st.f_K[f], P.labor_adjust_firm);
                            let gave = solved.gives[w];
                            let x = if r.fill > 0.0 { gave / (r.yld * r.fill) } else { 0.0 };
                            let u = if r.hours > 0.0 && r.fill > 0.0 && kf > 0.0 && K > 0.0 && x * r.hours * r.fill > r.had {
                                (r.had + (x * r.hours * r.fill - r.had) / kf) / (K * r.hours * r.fill)
                            } else {
                                x / K
                            };
                            if f < line.run.len() && u.is_finite() {
                                line.run[f] = u.clamp(0.0, 1.0);
                                line.give[f] = (x / K).clamp(0.0, 1.0);
                                line.fill[f] = r.fill;
                            }
                        }
                    }
                    From::Hand => {
                        line.hand[way.town * G + g] = solved.gives[w];
                        line.hand_cost[way.town * G + g] = way.cost;
                    }
                    _ => {}
                }
            }
            let mut by_pair: BTreeMap<(usize, usize), f64> = BTreeMap::new();
            for &(s, t, q, d) in &solved.moved {
                *by_pair.entry((s, t)).or_default() += q;
                line.brought[t * G + g].push((d, q));
                line.sent[s * G + g] += q;
            }
            for ((s, t), q) in by_pair {
                line.flows.push((s, t, g, q));
            }
            line.takes[g] = solved.takes;
            line.gives[g] = solved.gives;
            for (w, way) in ways.iter().enumerate() {
                if let From::Works(f) = way.from {
                    if f < line.way_of.len() && line.way_of[f] == u32::MAX {
                        line.way_of[f] = w as u32;
                    }
                }
            }
            line.ways[g] = ways;
        }
    }
    for &t in &active {
        for g in (0..G).filter(|&g| made[g]) {
            line.next[t * G + g] = next_works(st, C, P, t, g, &p, spread, &priced);
        }
    }
    // the capacity on order, at what a run of the works that ordered it will cost
    for f in (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_order_K.get(f).is_some_and(|&k| k > 1e-9)) {
        let K = if st.f_K[f] > 1e-9 { st.shop_K(f) } else { st.f_order_K[f] };
        let Some(run) = run_of(st, C, P, &made, f, K) else { continue };
        if let Some(c) = unit_cost(st, C, P, &run, &p, &priced, spread) {
            let c = c + if full_cost() { over_run(st, P, &run, c, plant_bill(st, C, f), spread) } else { 0.0 };
            line.pending.push((run.town, run.good, c, st.f_order_K[f] * run.yld));
            line.pending_at.entry((run.town, run.good)).or_default().push((c, st.f_order_K[f] * run.yld));
        }
    }
    line.home_price = omega;
    line.home_asked = home_asked;
    // (a plan reads the works' and the hands' inputs among the asks, as the passes did)
    for (a, x) in line.asks.iter_mut().zip(&made_in) {
        a.fixed += x;
    }
    for (i, r) in runs.iter().enumerate() {
        if r.f < line.charge.len() {
            line.charge[r.f] = over[i];
        }
    }
    // the year's line: a twelfth of the way from last month's means to this month's
    {
        let was = &st.line;
        let mean = |old: Option<&f64>, new: f64| match old {
            Some(&y) if y.is_finite() && new.is_finite() => y + (new - y) / 12.0,
            Some(&y) if y.is_finite() => y,
            _ => new,
        };
        let cost_now: Vec<f64> = (0..st.f_alive.len())
            .map(|f| match run_ix.get(f).and_then(|&i| runs.get(i).map(|r| (i, r))) {
                Some((i, _)) if posted() => full[i],
                Some((_, r)) => line.cost_of(f, r.good).unwrap_or(f64::NAN),
                None => f64::NAN,
            })
            .collect();
        line.cost_year = (0..cost_now.len()).map(|f| mean(was.cost_year.get(f), cost_now[f])).collect();
        line.hand_year = (0..T * G).map(|k| mean(was.hand_year.get(k), line.hand_cost[k])).collect();
        line.fixed_year = (0..T * G).map(|k| mean(was.fixed_year.get(k), line.asks[k].fixed)).collect();
        line.sent_year = (0..T * G).map(|k| mean(was.sent_year.get(k), line.sent[k])).collect();
        line.price_year = (0..T * G).map(|k| mean(was.price_year.get(k), line.price[k])).collect();
    }
    line.inputs = made_in;
    if carry() {
        line.curves = curve;
        line.home_step = om_step;
    }
    line.offered = offered_of(&p);
    line.chosen = chosen;
    line.hh = hh;
    lap(&mut laps, Step::LineEnd);
    crate::turn_times::add_calls(Step::LineHouseholds, hh_secs.get(), hh_calls.get());
    crate::turn_times::add_calls(Step::LinePasses, 0.0, passes as u32);
    crate::turn_times::add_calls(Step::LinePops, 0.0, pops.get());
    line
}

// ---------------------------------------------------------------- a plan on the line

/// What a plan reads on the line: the price it would leave in its town and
/// what it would sell there in a month.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Left {
    pub price: f64,
    pub sold: f64,
}

/// FOR ROUND FIVE'S TRIALS: `ISOSTATE_PLAN_YEAR=1` has a plan read the year's
/// line (`Line::plan_ways`, `Line::plan_need`) in the place of the month's.
pub fn year_view() -> bool {
    static YEAR: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *YEAR.get_or_init(|| std::env::var("ISOSTATE_PLAN_YEAR").is_ok_and(|v| v.trim() == "1"))
}

impl Line {
    /// What town `t`'s buyers ask of the makers of good `g` at the price `x`,
    /// as a plan reads them: the month's asks, the households along their
    /// choice, and the loads the town's ways sent to other towns.
    fn asked_at(&self, t: usize, g: usize, x: f64) -> f64 {
        let G = self.goods;
        let k = t * G + g;
        let a = self.asks[k];
        let buys = !self.serving[g].is_empty() && self.chosen.get(t).is_some_and(|c| c.is_some()) && t < self.hh.towns.len();
        let hh = if buys { self.hh.one(t, self.chosen[t].as_ref().unwrap(), &self.serving[g], &self.offered[t * G..(t + 1) * G], g, x) } else { 0.0 };
        a.need(a.fixed + hh) + self.sent[k]
    }

    /// What a plan reads a way of the month's line to give: a standing works at
    /// its plant, since by the time a plan's works opens its hands have come.
    /// FOR ROUND FIVE'S TRIALS: on with `ISOSTATE_PLAN_PLANT=1` or the year's view.
    fn plan_cap(&self, w: &Way) -> f64 {
        static PLANT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let at_plant = year_view() || *PLANT.get_or_init(|| std::env::var("ISOSTATE_PLAN_PLANT").is_ok_and(|v| v.trim() == "1"));
        match w.from {
            From::Works(f) if at_plant => self.plant.get(f).copied().unwrap_or(0.0).max(w.cap),
            _ => w.cap,
        }
    }

    /// Town `t`'s ways of good `g` as a plan reads them, (cost, load): its
    /// works at their plant and at what a unit cost them over the year, its
    /// hands at the year's cost, and what was brought this month.
    fn plan_ways(&self, t: usize, g: usize) -> Vec<(f64, f64)> {
        let k = t * self.goods + g;
        let mut ways: Vec<(f64, f64)> = self.ways[g].iter().filter(|w| w.town == t).map(|w| self.plan_way(k, w)).collect();
        ways.extend(self.brought[k].iter().copied());
        ways
    }

    /// One of a town's ways as a plan reads it, (cost, load) (`plan_ways`);
    /// `k` is the town's and the good's place.
    fn plan_way(&self, k: usize, w: &Way) -> (f64, f64) {
        let year = year_view();
        let kept = |v: Option<&f64>, now: f64| match v {
            Some(&c) if year && c.is_finite() && c > 0.0 => c,
            _ => now,
        };
        let cost = match w.from {
            From::Works(_) if posted() => w.cost,
            From::Works(f) => kept(self.cost_year.get(f), w.cost),
            From::Hand => kept(self.hand_year.get(k), w.cost),
            _ => w.cost,
        };
        (cost, self.plan_cap(w))
    }

    /// What town `t`'s buyers ask of the makers of good `g` at the price `x`
    /// as a plan reads them: on the year's view, the year's asks that do not
    /// read the price, the households along the month's choice and what the
    /// town's ways sent away over the year, with nothing taken off for the
    /// shelf (over a year what is bought is made); else the month's (`asked_at`).
    fn plan_need(&self, t: usize, g: usize, x: f64) -> f64 {
        if !year_view() {
            return self.asked_at(t, g, x);
        }
        let G = self.goods;
        let k = t * G + g;
        let buys = !self.serving[g].is_empty() && self.chosen.get(t).is_some_and(|c| c.is_some()) && t < self.hh.towns.len();
        let hh = if buys { self.hh.one(t, self.chosen[t].as_ref().unwrap(), &self.serving[g], &self.offered[t * G..(t + 1) * G], g, x) } else { 0.0 };
        let fixed = self.fixed_year.get(k).copied().filter(|v| v.is_finite()).unwrap_or(self.asks[k].fixed);
        let sent = self.sent_year.get(k).copied().filter(|v| v.is_finite()).unwrap_or(self.sent[k]);
        fixed + hh + sent
    }

    /// What a unit of works `f`'s good costs it at the market as a plan of
    /// its own reads it: over the year on the year's view, else the month's.
    pub fn plan_cost_of(&self, f: usize, g: usize) -> Option<f64> {
        let now = self.cost_of(f, g)?;
        Some(match self.cost_year.get(f) {
            Some(&c) if year_view() && c.is_finite() && c > 0.0 => c,
            _ => now,
        })
    }

    /// The share of works `f`'s plant that its town `t`'s year's line of its
    /// good `g` has need of at the lowest price that pays its keep, `keep` a
    /// unit over its run: what the buyers ask at that price, past what the
    /// ways before it on the line can give (every way that costs less, the
    /// works of its own cost that stand before it, and the capacity on order
    /// at less), as a share of what its plant gives. Nought: the buyers are
    /// served before the line comes to it at any price that would keep it.
    /// None where the line did not cost it or prices no such good there.
    pub fn needed(&self, t: usize, g: usize, f: usize, keep: f64) -> Option<f64> {
        if !self.on || t >= self.towns || g >= self.goods || !self.made[g] || !self.price[t * self.goods + g].is_finite() {
            return None;
        }
        let cost = self.plan_cost_of(f, g)?;
        let cap = self.plant.get(f).copied().filter(|&c| c > 0.0)?;
        let k = t * self.goods + g;
        let (mut before, mut seen) = (0.0, false);
        for w in self.ways[g].iter().filter(|w| w.town == t) {
            if w.from == From::Works(f) {
                seen = true;
                continue;
            }
            let (c, q) = self.plan_way(k, w);
            if c < cost || (c == cost && !seen) {
                before += q;
            }
        }
        for &(c, q) in &self.brought[k] {
            if c < cost {
                before += q;
            }
        }
        if let Some(orders) = self.pending_at.get(&(t, g)) {
            for &(c, q) in orders {
                if c < cost && q > 0.0 {
                    before += q;
                }
            }
        }
        let at = self.plan_need(t, g, (cost + keep).max(0.0));
        Some(((at - before) / cap).clamp(0.0, 1.0))
    }

    /// Town `t`'s line of good `g` walked down with no plan on it (`Walk`),
    /// as it stands with the capacity on order there.
    fn walk(&self, t: usize, g: usize) -> std::sync::Arc<Walk> {
        if let Some(w) = self.walks.0.lock().unwrap_or_else(|e| e.into_inner()).get(&(t, g)) {
            return w.clone();
        }
        let k = t * self.goods + g;
        let mut ways = self.plan_ways(t, g);
        if let Some(orders) = self.pending_at.get(&(t, g)) {
            ways.extend(orders.iter().copied().filter(|&(c, q)| c.is_finite() && c > 0.0 && q > 0.0));
        }
        ways.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n = ways.len();
        let a = self.asks[k];
        let mut need = |x: f64| self.plan_need(t, g, x);
        let mut walk = Walk { before: Vec::with_capacity(n + 1), need: vec![f64::NAN; n], end: n, price: f64::NAN, ways: Vec::new() };
        let (mut served, mut level, mut want) = (0.0, f64::NAN, 0.0);
        for (i, &(c, q)) in ways.iter().enumerate() {
            walk.before.push((served, level, want));
            if !(c <= level) {
                let at = need(c);
                walk.need[i] = at;
                if at <= served * (1.0 + 1e-12) + 1e-15 {
                    walk.price = if level.is_nan() { root(c * a.keep * self.shelf, c, 0.0, &mut need) } else { root(level, c, served, &mut need) };
                    walk.end = i;
                    break;
                }
                level = c;
                want = at;
            }
            let take = q.min(want - served).max(0.0);
            served += take;
            if want - served <= want * 1e-12 {
                walk.price = c;
                walk.end = i;
                break;
            }
        }
        if walk.end == n {
            walk.before.push((served, level, want));
        }
        walk.ways = ways;
        let walk = std::sync::Arc::new(walk);
        self.walks.0.lock().unwrap_or_else(|e| e.into_inner()).insert((t, g), walk.clone());
        walk
    }

    /// The price a works of good `g` in town `t` would leave, costing `cost` a
    /// unit at the town's market and giving `cap` a month, and what it would
    /// sell there: the town's line as the month found it, with the capacity
    /// on order in the town (at the cost of a run of the works that ordered
    /// it) and this plan on it, one more way in its place by its cost. The
    /// town's buyers are those of the month and the loads its ways sent to
    /// other towns; the households are read along their choice. The line
    /// below the plan's place is walked once for all the plans that read it
    /// (`walk`), and each plan read from its place on. None where the line
    /// does not price the good there.
    pub fn left(&self, t: usize, g: usize, cost: f64, cap: f64) -> Option<Left> {
        let (T, G) = (self.towns, self.goods);
        if !self.on || t >= T || g >= G || !self.made[g] || !(cost.is_finite() && cost > 0.0 && cap > 0.0) {
            return None;
        }
        let k = t * G + g;
        if !self.price[k].is_finite() {
            return None;
        }
        let walk = self.walk(t, g);
        // the plan's place: after every way that costs no more
        let j = walk.ways.partition_point(|w| w.0 <= cost);
        if walk.end < j {
            // the buyers are served before the line comes to it
            return walk.price.is_finite().then_some(Left { price: walk.price, sold: 0.0 });
        }
        let a = self.asks[k];
        let mut need = |x: f64| self.plan_need(t, g, x);
        let (mut served, mut level, mut want) = walk.before[j];
        let mut mine = 0.0;
        let price = 'walk: {
            if !(cost <= level) {
                let at = need(cost);
                if at <= served * (1.0 + 1e-12) + 1e-15 {
                    break 'walk if level.is_nan() { root(cost * a.keep * self.shelf, cost, 0.0, &mut need) } else { root(level, cost, served, &mut need) };
                }
                level = cost;
                want = at;
            }
            let take = cap.min(want - served).max(0.0);
            served += take;
            mine += take;
            if want - served <= want * 1e-12 {
                break 'walk cost;
            }
            for (i, &(c, q)) in walk.ways.iter().enumerate().skip(j) {
                if !(c <= level) {
                    let at = if walk.need[i].is_nan() { need(c) } else { walk.need[i] };
                    if at <= served * (1.0 + 1e-12) + 1e-15 {
                        break 'walk root(level, c, served, &mut need);
                    }
                    level = c;
                    want = at;
                }
                let take = q.min(want - served).max(0.0);
                served += take;
                if want - served <= want * 1e-12 {
                    break 'walk c;
                }
            }
            // every way full: the price stands at the next works to be built, as the month's did
            let top = self.next[k];
            let top = if top > level { top } else { level };
            let buys = !self.serving[g].is_empty() && self.chosen.get(t).is_some_and(|c| c.is_some()) && t < self.hh.towns.len();
            if buys && need(top) <= served { root(level, top, served, &mut need) } else { top }
        };
        price.is_finite().then_some(Left { price, sold: mine })
    }

    /// The load a month a plan is worth building to, in town `t` for good `g`,
    /// costing `cost` a unit to run and `charge` a unit for its plant at the rate
    /// and wear and its ground, and holding at most `most`: of the loads that leave
    /// the price at one of the town's dearer ways (it takes all the need that way
    /// now meets, and no more) or at the next works to be built (it takes all the
    /// need above every way), the one that earns most over its costs and charge.
    /// None where no load earns anything over them.
    pub fn size(&self, t: usize, g: usize, cost: f64, charge: f64, most: f64, orders: &[(f64, f64)]) -> Option<f64> {
        let (T, G) = (self.towns, self.goods);
        if !self.on || t >= T || g >= G || !self.made[g] || !(cost.is_finite() && cost > 0.0 && charge >= 0.0 && most > 0.0) {
            return None;
        }
        let k = t * G + g;
        let mut ways = self.plan_ways(t, g);
        ways.extend(orders.iter().copied().filter(|&(c, q)| c.is_finite() && c > 0.0 && q > 0.0));
        ways.sort_by(|a, b| a.0.total_cmp(&b.0));
        let need = |x: f64| -> f64 { self.plan_need(t, g, x) };
        let (mut best, mut below) = ((0.0f64, 0.0f64), 0.0);
        let mut weigh = |w: f64, below: f64| {
            if w > cost + charge {
                let load = (need(w) - below).min(most);
                let worth = (w - cost - charge) * load;
                if load > 0.0 && worth > best.0 {
                    best = (worth, load);
                }
            }
        };
        let mut last = f64::NAN;
        for &(c, q) in &ways {
            if c > cost && c != last {
                weigh(c, below);
            }
            below += if q.is_finite() { q } else { f64::INFINITY };
            last = c;
        }
        let top = self.next[k];
        let top = if top > last || last.is_nan() { top } else { last };
        if top.is_finite() && below.is_finite() {
            weigh(top, below);
        }
        (best.1 > 0.0).then_some(best.1)
    }

    /// The capacity on order in town `t` for good `g`: (cost a unit, load a month).
    pub fn orders_at(&self, t: usize, g: usize) -> Vec<(f64, f64)> {
        self.pending_at.get(&(t, g)).cloned().unwrap_or_default()
    }

    /// A plan taken: its works, costing `cost` a unit and giving `cap` a
    /// month of good `g` in town `t`, is on order, and the plans after it
    /// read the line with it.
    pub fn order(&mut self, t: usize, g: usize, cost: f64, cap: f64) {
        if self.on && cost.is_finite() && cost > 0.0 && cap > 0.0 {
            self.pending.push((t, g, cost, cap));
            self.pending_at.entry((t, g)).or_default().push((cost, cap));
            self.walks.0.get_mut().unwrap_or_else(|e| e.into_inner()).remove(&(t, g));
        }
    }

    /// The most a plan of good `g` in town `t` could leave the price at
    /// (`left`), with `orders` on order: the dearest of the town's ways, and
    /// past every way the next works to be built. None where the line does
    /// not price it there.
    pub fn most(&self, t: usize, g: usize, orders: &[(f64, f64)]) -> Option<f64> {
        let (T, G) = (self.towns, self.goods);
        if !self.on || t >= T || g >= G || !self.made[g] || !self.price[t * G + g].is_finite() {
            return None;
        }
        let k = t * G + g;
        let mut top = self.price[k];
        for &(c, _) in &self.plan_ways(t, g) {
            if c.is_finite() {
                top = top.max(c);
            }
        }
        for w in self.ways[g].iter().filter(|w| w.town == t) {
            top = top.max(w.cost);
        }
        for &(c, _) in orders {
            if c.is_finite() {
                top = top.max(c);
            }
        }
        if self.next[k] > top {
            top = self.next[k];
        }
        Some(top)
    }

    /// What a unit of works `f`'s good cost it at the market, as the month's
    /// line costed its run (None where the line did not cost it).
    pub fn cost_of(&self, f: usize, g: usize) -> Option<f64> {
        let w = self.ways.get(g)?.get(*self.way_of.get(f)? as usize)?;
        (w.from == From::Works(f)).then_some(w.cost)
    }

    /// What works `f` asked a unit over its run this month (`over_run`).
    pub fn over_of(&self, f: usize) -> f64 {
        self.charge.get(f).copied().unwrap_or(0.0)
    }

    /// The price the line set for good `g` in town `t` (NaN: none).
    pub fn price_at(&self, t: usize, g: usize) -> f64 {
        if !self.on || t >= self.towns || g >= self.goods {
            return f64::NAN;
        }
        self.price[t * self.goods + g]
    }
}
