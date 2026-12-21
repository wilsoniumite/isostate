//! An island that can last three centuries
//! (`docs/rules/longrun.md`).
//!
//! A handful of the port's constants are sums of money fixed in 1750's prices:
//! the price ceiling and floor of every good (40 and 0.05 times its base
//! price) and the wage's bounds (0.02 and 500 a month). (The freight was one
//! too until 21 December 2026; it is hands at the wage now, `carriage.rs`.)
//! Over 150 years they do no
//! harm. Run on to 2050 the money wage and the prices move far enough that
//! timber stands at its ceiling in every month from 2025 and tools come within
//! a few per cent of theirs, and a rich island's shops would stand there from
//! about 2000.
//!
//! Here those constants ride on two numbers the simulation
//! keeps for itself, each 1 at the end of the warm-up and set once a year:
//!
//! - the **anchor**, a chained cost of living: one Fisher link a year on what
//!   households and landlords bought, at the year's mean prices, averaged over
//!   the last `anchor_years` years. It is the same sum the Engel curve's
//!   observer makes (`engel::record_month`), made again here, because the
//!   observer's is never read by the economy and must stay so.
//! - the **wage scale**, the island's mean wage weighted by people, averaged
//!   over the last `anchor_years` years, over its value at the end of the
//!   warm-up.
//!
//! A good's ceiling is `price_ceiling * base * max(anchor, wage scale)`, its
//! floor `price_floor * base * anchor`; the wage's bounds are `0.02 * anchor`
//! and `500 * max(anchor, wage scale)`.

use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::observer::national_prices;
use crate::params::Params;
use crate::state::State;
use crate::util::pairwise_sum_by;

/// The wage's bounds in 1750's money: what `econ::step_month` brackets each
/// town's wage within.
pub const WAGE_LO: f64 = 0.02;
pub const WAGE_HI: f64 = 500.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LongrunParams {
    /// How many years the anchor and the wage scale are averaged over.
    pub anchor_years: usize,
}

impl crate::params::Rule for LongrunParams {}

impl Default for LongrunParams {
    fn default() -> LongrunParams {
        LongrunParams { anchor_years: 5 }
    }
}

/// What the mechanism keeps between months (`st.longrun`). Empty until the
/// warm-up ends (`start`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LongrunState {
    /// The two numbers the bounds ride on: 1 until the first year is closed.
    pub anchor: f64,
    pub wage_scale: f64,
    /// The chained cost of living at the end of the last complete year (the
    /// end of the warm-up = 1).
    pub chain: f64,
    /// The last `anchor_years` levels of the chain, and of the year's mean
    /// wage over the warm-up's, the warm-up's own (1) first.
    pub levels: Vec<f64>,
    pub wages: Vec<f64>,
    /// The warm-up's last month's mean wage, weighted by people.
    pub wage0: f64,
    /// (G): the prices and the monthly purchases the next link starts from.
    pub base_p: Vec<f64>,
    pub base_q: Vec<f64>,
    /// (G): this year's prices and purchases, and the mean wage, summed month by month.
    pub acc_p: Vec<f64>,
    pub acc_q: Vec<f64>,
    pub acc_w: f64,
    pub months: usize,
    /// For the facts: the anchor and the wage scale each year ends with.
    pub years: Vec<(f64, f64)>,
    /// The first year of the run.
    pub y0: i64,
    /// Unread since 21 December 2026, when the freight stopped riding on the
    /// anchor (it was the anchor the freight was reckoned against from
    /// `freight_from`). Kept, always nought now, so that the save's layout did
    /// not change for it (`state_file::LAYOUT`); it goes with the next change.
    pub freight_base: f64,
}

impl LongrunState {
    fn started(&self) -> bool {
        !self.levels.is_empty()
    }
}

/// The anchor: 1 while the warm-up is still running.
pub fn anchor(st: &State, _P: &Params) -> f64 {
    if !st.longrun.started() {
        return 1.0;
    }
    st.longrun.anchor
}

/// The higher of the anchor and the wage scale, which the ceilings ride on.
fn upper(st: &State) -> f64 {
    if !st.longrun.started() {
        return 1.0;
    }
    st.longrun.anchor.max(st.longrun.wage_scale)
}

/// Good `g`'s price ceiling.
pub fn ceiling(st: &State, P: &Params, C: &Content, g: usize) -> f64 {
    P.price_ceiling * C.base_price[g] * upper(st)
}

/// Good `g`'s price ceiling in town `t`: `ceiling`, and never under what the
/// last year's reckoning says the good costs to make there or bring there
/// (docs/rules/reckoning.md). The ceiling guards the arithmetic and must not
/// stand below a good's own cost. Forty times a card at the pit is less than
/// a load of iron ore, clay or bricks costs carried to the next town: held
/// there, no carrier could bring them and no pit was sunk for the bloomeries
/// and brickworks that asked (docs/DEVLOG.md, the plant loop, 19 December 2026).
pub fn ceiling_at(st: &State, P: &Params, C: &Content, t: usize, g: usize) -> f64 {
    let c = ceiling(st, P, C, g);
    match crate::reckoning::last(st).and_then(|y| y.at(C.G, t, g)) {
        Some(r) if r > c => r,
        _ => c,
    }
}

/// Good `g`'s price floor.
pub fn floor(st: &State, P: &Params, C: &Content, g: usize) -> f64 {
    // joint (docs/rules/joint.md): a good made together has none to speak of
    if crate::joint::made_together(st, g) {
        return crate::joint::FLOOR * C.base_price[g];
    }
    P.price_floor * C.base_price[g] * anchor(st, P)
}

/// The wage's bounds, lowest and highest.
pub fn wage_bounds(st: &State, P: &Params) -> (f64, f64) {
    (WAGE_LO * anchor(st, P), WAGE_HI * upper(st))
}

/// What it costs to cart a unit of weight one unit of path, over the whole
/// island: the hands a load takes at the island's wage (docs/rules/carting.md).
/// It rides on nothing here; it is kept under this name for the reckonings
/// that read it.
pub fn freight(st: &State, P: &Params) -> f64 {
    crate::carriage::island(st, P)
}

/// What households and landlords bought this month, all towns together, and
/// their mean wage weighted by people: the observer's sums, made again.
fn month_sums(st: &State, C: &Content) -> (Vec<f64>, f64) {
    let (T, G) = (st.T_max, C.G);
    let ms = &st.month_stats;
    let mut bought = vec![0.0; G];
    for i in 0..T {
        for g in 0..G {
            bought[g] += ms.hh_got[(i, g)] + ms.lord_got[(i, g)];
        }
    }
    let pop: Vec<f64> = (0..T).map(|i| if st.town_active[i] { st.pop[i] } else { 0.0 }).collect();
    let pop_sum = crate::util::pairwise_sum(&pop);
    let wage = pairwise_sum_by(T, |i| st.wage[i] * pop[i]) / pop_sum.max(1.0);
    (bought, wage)
}

/// The warm-up is over: the chain starts where the fixed basket does, and the
/// wage scale from the warm-up's last month (`sim::start_from`, after the 1750
/// basket and the wage base are fixed).
pub fn start(st: &mut State, _P: &Params, y0: i64) {
    let G = st.cpi_basket.len();
    let wage0 = st.wage_base;
    let lr = &mut st.longrun;
    lr.anchor = 1.0;
    lr.wage_scale = 1.0;
    lr.chain = 1.0;
    lr.levels = vec![1.0];
    lr.wages = vec![1.0];
    lr.wage0 = wage0;
    lr.base_p = st.cpi_base_prices.clone();
    lr.base_q = st.cpi_basket.clone();
    lr.acc_p = vec![0.0; G];
    lr.acc_q = vec![0.0; G];
    lr.acc_w = 0.0;
    lr.months = 0;
    lr.years.clear();
    lr.y0 = y0;
}

/// After each month of the recorded run (`sim::run_month`): the month's
/// prices, purchases and wage go into the year's sums, and when the twelfth is
/// in, the year closes a link of the chain and sets the anchor and the wage
/// scale that the next year's bounds and freight ride on.
pub fn note_month(st: &mut State, C: &Content, P: &Params) {
    if !st.longrun.started() {
        return;
    }
    let p_nat = national_prices(st);
    let (bought, wage) = month_sums(st, C);
    let keep = P.longrun.anchor_years.max(1);
    let lr = &mut st.longrun;
    for g in 0..lr.acc_p.len() {
        lr.acc_p[g] += p_nat[g];
        lr.acc_q[g] += bought[g];
    }
    lr.acc_w += wage;
    lr.months += 1;
    if lr.months < 12 {
        return;
    }
    let p: Vec<f64> = lr.acc_p.iter().map(|v| v / 12.0).collect();
    let q: Vec<f64> = lr.acc_q.iter().map(|v| v / 12.0).collect();
    lr.chain *= crate::engel::fisher(&lr.base_p, &lr.base_q, &p, &q);
    lr.base_p = p;
    lr.base_q = q;
    let w = lr.acc_w / 12.0 / lr.wage0.max(1e-12);
    lr.levels.push(lr.chain);
    lr.wages.push(w);
    for v in [&mut lr.levels, &mut lr.wages] {
        if v.len() > keep {
            v.drain(..v.len() - keep);
        }
    }
    lr.anchor = lr.levels.iter().sum::<f64>() / lr.levels.len() as f64;
    lr.wage_scale = lr.wages.iter().sum::<f64>() / lr.wages.len() as f64;
    lr.years.push((lr.anchor, lr.wage_scale));
    lr.acc_p.iter_mut().for_each(|v| *v = 0.0);
    lr.acc_q.iter_mut().for_each(|v| *v = 0.0);
    lr.acc_w = 0.0;
    lr.months = 0;
}

