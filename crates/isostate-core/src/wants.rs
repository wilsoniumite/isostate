//! WANTS: needs with an end (see docs/rules/wants.md), behind `wants.enabled`,
//! born off.
//!
//! Without the rule households buy every need with a fixed share of their
//! money above the floors (the linear expenditure system, `econ::les`), and no
//! need has an end in quantity. A house is bought as a flow every month, at a
//! fifth of the budget whatever it costs, and where stone is cheap households
//! heap it up by the tonne. The rule has two parts, each with a lesser switch
//! of its own for the ablation pass:
//!
//! - **Room** (`room`). Shelter leaves the monthly budget. Each town holds a
//!   stock of floor, in m² (`WantsState::room`). Households and landlords rent
//!   the room they want, by the housing literature's own form (income
//!   elasticity `eta`, price elasticity `sigma`, anchored at `h_ref` m² a head
//!   and `s_ref` of the budget at one basket a head), at a rent that moves a
//!   third of the way each month toward the one that clears the stock. The
//!   houses' owners, one purse a town, order building work for wear, repair
//!   and growth, and grow only while rent pays for new room (Tobin's q). Only
//!   the goods that build (`[services.room] builds`) put up room.
//! - **Ends** (`ends`). A need may have an end: the quantity a head at which
//!   one more unit is worth nothing (`[services] ends`; the game's content
//!   gives food 1.7 a head a month). The utility is the linear expenditure
//!   system's with a term that bends each need with an end toward it; with no
//!   end anywhere it is that system to the bit.
//!
//! Off, every hook returns at once, the state stays empty and nothing of the
//! run changes. No random number is drawn, on or off.

use isostate_globe::m;
use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::engel::EngelParams;
use crate::facts::Kind;
use crate::ledger::{Fold, Line};
use crate::mat::Mat;
use crate::params::Params;
use crate::sim::RunResult;
use crate::state::State;
use crate::util::pairwise_sum_by;

/// The numbers of room and ends.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WantsParams {
    /// Needs with an end: room let at rent, and the ends of the content.
    pub enabled: bool,
    /// Shelter is room, a stock in m² a town, let at rent.
    pub room: bool,
    /// The needs the content gives an end are bent toward it.
    pub ends: bool,
    /// The rule's facts are given with it off too (read by nothing in the run),
    /// so that an island without it can be set beside one with it.
    pub facts: bool,
    /// The room a head wants, in m², at one basket a head and the reference rent.
    pub h_ref: f64,
    /// The share of the budget room takes at one basket a head and the reference rent.
    pub s_ref: f64,
    /// Room's income elasticity.
    pub eta: f64,
    /// Room's price elasticity (as a positive number).
    pub sigma: f64,
    /// Repair a year, as a share of the room let's cost to put up.
    pub upkeep: f64,
    /// The years over which the owners close the gap to the room wanted.
    pub adjust_years: f64,
    /// Ask for one month's work toward the current gap, including any
    /// shortfall from earlier months. Only read when room is rented.
    pub paced_orders: bool,
    /// Only purchases for the food need count towards the food floor.
    /// For instance, leave grain for home brewing out of the meal.
    pub meals: bool,
    /// With meals, use paid home-brewing grain to cover missing food up
    /// to the household's floor before setting the rest aside to brew.
    pub meals_first: bool,
    /// With ends, bend drink orders towards this many units of grain for
    /// home brewing and bought beer combined a head a month. Zero is off.
    pub brew_limit: f64,
}

impl Default for WantsParams {
    /// Off.
    fn default() -> WantsParams {
        WantsParams {
            enabled: false,
            room: true,
            ends: true,
            facts: false,
            h_ref: 8.0,
            s_ref: 0.06,
            eta: 0.7,
            sigma: 0.5,
            upkeep: 0.015,
            adjust_years: 5.0,
            paced_orders: false,
            meals: false,
            meals_first: false,
            brew_limit: 0.0,
        }
    }
}

impl crate::params::Rule for WantsParams {
    const SWITCH: Option<&'static str> = Some("enabled");
    /// The room's state is made with the island and shaped by the rule.
    const AT_START: crate::params::AtStart = crate::params::AtStart::Whole;
}

impl WantsParams {
    /// The rule on, with its numbers as they stand. Not the game's: the game
    /// keeps it off (docs/rules/wants.md, "Where it is judged").
    pub fn game() -> WantsParams {
        WantsParams { enabled: true, ..WantsParams::default() }
    }
}

/// Nought in the reference rent, the return or the price elasticity would
/// divide by nought in a town's first month.
pub fn check(p: &Params) -> Result<(), String> {
    let w = &p.wants;
    if p.engel.preview_meals && w.enabled && w.meals && w.meals_first {
        return Err("engel.preview_meals already assigns each meal and cannot use wants.meals_first".into());
    }
    if w.enabled && w.ends && !(w.brew_limit.is_finite() && w.brew_limit >= 0.0) {
        return Err("wants.brew_limit must be finite and at least nought".into());
    }
    if w.enabled && w.room {
        for (name, value) in [
            ("wants.h_ref", w.h_ref), ("wants.s_ref", w.s_ref), ("wants.sigma", w.sigma),
            ("wants.adjust_years", w.adjust_years), ("years_purchase", p.years_purchase),
        ] {
            if !(value.is_finite() && value > 0.0) {
                return Err(format!("{name} must be finite and above nought while room is let"));
            }
        }
        for (name, value) in [("wants.eta", w.eta), ("wants.upkeep", w.upkeep)] {
            if !(value.is_finite() && value >= 0.0) {
                return Err(format!("{name} must be finite and at least nought while room is let"));
            }
        }
    }
    Ok(())
}

/// What the rule keeps: each town's room and the owners' purse, and the year's
/// sums for the facts. Empty while the rule is off.
#[derive(Clone, Debug, Default)]
pub struct WantsState {
    /// (T) m² of floor standing.
    pub room: Vec<f64>,
    /// (T) m² on order from the builders. With paced orders the balance
    /// covers only the work still wanted from this month's market.
    pub order: Vec<f64>,
    /// (T) the rent of a m² a month, money.
    pub rent: Vec<f64>,
    /// (T) the houses' purse: the rent taken and not yet spent or paid out.
    pub purse: Vec<f64>,
    /// (T) this month's room taken a head, households and landlords.
    pub taken: Vec<f64>,
    pub taken_l: Vec<f64>,
    /// (T) this month's baskets a head, households and landlords (the want reads them).
    pub y: Vec<f64>,
    pub y_l: Vec<f64>,
    /// (T) this month's m² let, and the m² of repair asked.
    pub let_room: Vec<f64>,
    pub repair: Vec<f64>,
    /// What the deliveries used for repairs cost this month, by town.
    pub repair_paid: Vec<f64>,
    /// (T) this month's rent paid, households and landlords, money.
    pub paid: Vec<f64>,
    pub paid_l: Vec<f64>,
    /// What each year's months added up to, for the facts.
    pub years: Vec<WantsYear>,
}

/// A year's sums (the facts read their ratios).
#[derive(Clone, Debug, Default)]
pub struct WantsYear {
    pub year: i64,
    pub months: f64,
    /// Heads, and m² taken by them, summed over the months.
    pub pop: f64,
    pub room_hh: f64,
    pub lord_pop: f64,
    pub room_l: f64,
    /// Households' room rent and budget before the town's ground charge, money.
    pub rent_hh: f64,
    pub budget_hh: f64,
    /// Townsfolk's ground charge and room rent, and their budget.
    pub town_rent: f64,
    pub town_budget: f64,
    /// Country folk's room rent and budget.
    pub country_rent: f64,
    pub country_budget: f64,
    /// m² standing and let, both when the room is rented, before wear and delivery.
    pub standing: f64,
    pub let_room: f64,
    /// m² put up (added to the stock), the renewal of let room it aimed at, and repair.
    pub built: f64,
    pub renew_aim: f64,
    pub repair: f64,
    /// m² given as shacks to new towns.
    pub shacks: f64,
    /// Tonnes of house material: goods with a mass bought for shelter, and the
    /// builders' material in the building work bought for it.
    pub material_t: f64,
    /// Tonnes of stone made, and bought by each kind of buyer.
    pub stone_made: f64,
    pub stone_hh: f64,
    pub stone_builders: f64,
    pub stone_works: f64,
    pub stone_others: f64,
    /// Food a head a month (the need's quantity, and all that served it), summed over heads and months.
    pub food: f64,
    pub food_asked: f64,
    pub food_all: f64,
    /// Household fuel and light in units of the warmth need, its original
    /// order, the money actually paid, and person-months below its floor.
    pub warmth: f64,
    pub warmth_asked: f64,
    pub warmth_paid: f64,
    pub warmth_below: f64,
    /// Money the owners paid the builders.
    pub houses_paid: f64,
    /// The houses' value (m² standing at the price of a m² put up) and the
    /// rent of the room let, money, summed over the months.
    pub value: f64,
    pub rent_let: f64,
    /// Building work made, units.
    pub building_made: f64,
    /// The price of a m² put up over the wage, summed over heads (a reader's).
    pub cost_wage: f64,
    /// Baskets a head, summed over heads.
    pub baskets: f64,
    /// (T) each town's room rent, budget and baskets, summed over the months.
    pub town_rent_t: Vec<f64>,
    pub town_budget_t: Vec<f64>,
    pub town_y_t: Vec<f64>,
    pub town_months: Vec<f64>,
}

/// The rule acts.
pub fn on(P: &Params) -> bool {
    P.wants.enabled
}

/// The need called shelter, if the content has one.
pub fn shelter(C: &Content) -> Option<usize> {
    C.service_name.iter().position(|n| n == "shelter")
}

/// Room acts: the rule and its part are on, and the content says what builds room.
pub fn room_on(C: &Content, P: &Params) -> bool {
    P.wants.enabled && P.wants.room && shelter(C).is_some() && !C.room_builds.is_empty() && C.room_life > 0.0
}

/// The ends act: the rule and its part are on, and some need has an end.
pub fn ends_on(C: &Content, P: &Params) -> bool {
    P.wants.enabled && P.wants.ends && C.ends.iter().any(|e| e.is_finite())
}

/// The facts are kept: with the rule, or where asked for with it off.
pub fn watched(P: &Params) -> bool {
    P.wants.enabled || P.wants.facts
}

/// Part of a household's order for one need delivered by the market.
/// Each good fills the same fraction of every household use. Its
/// service per unit cancels the division in goods_from_services.
pub(crate) fn delivered_share(C: &Content, t: usize, need: usize, share: &Mat, fill: &Mat) -> f64 {
    C.servers[need].iter().map(|&(g, _)| share[(t, g * C.S + need)] * fill[(t, g)]).sum()
}

/// What households eat after setting aside the floor before they brew.
/// The goods have been paid for. Only their use and the division of
/// expenditure by need change. Landlords keep their own purchases.
pub struct Meals {
    pub(crate) eaten: Vec<f64>,
    pub(crate) table: usize,
    pub(crate) moved_cost: Vec<f64>,
}

pub(crate) fn meals_first(st: &State, C: &Content, P: &Params, q: &Mat, share: &Mat, fill: &Mat, got: &Mat) -> Option<Meals> {
    if !(P.wants.enabled && P.wants.meals && P.wants.meals_first) {
        return None;
    }
    let grain = C.good_name.iter().position(|g| g == "grain")?;
    let table = C.service_name.iter().position(|s| s == "table")?;
    // Food is service zero throughout econ::month_ledger.
    let food = C.props[(grain, 0)];
    let brew = C.props[(grain, table)];
    if !(food > 0.0 && brew > 0.0) {
        return None;
    }
    let only = C.servers[0].len() == 1 && (0..C.S).all(|s| s == 0 || s == table || C.props[(grain, s)] == 0.0);
    let mut m = Meals { eaten: vec![0.0; st.T_max], table, moved_cost: vec![0.0; st.T_max] };
    for (t, &n) in st.pop.iter().enumerate() {
        let before = q[(t, 0)] * n * delivered_share(C, t, 0, share, fill);
        let target = q[(t, 0)].min(C.subsistence[0]) * n;
        m.eaten[t] = before;
        if before >= target {
            continue;
        }
        let grain_for_table = share[(t, grain * C.S + table)] / brew * fill[(t, grain)];
        let brewing = q[(t, table)] * n * grain_for_table;
        // When grain serves just these two needs and is the only staple,
        // use the actual ledger receipt to avoid re-summing it in a different
        // order. Otherwise only the brewing part can move across.
        let available = if only { got[(t, grain)] * food } else { before + brewing * food };
        m.eaten[t] = target.min(available);
        let moved = ((m.eaten[t] - before) / food).max(0.0).min(brewing);
        let p = st.price[(t, grain)];
        m.moved_cost[t] = (moved * p).min(q[(t, table)] * n * (grain_for_table * p));
    }
    Some(m)
}

/// A set of shares with shelter's taken out and the rest made to add up to
/// what the set did: each divided by one less shelter's share.
pub fn mask(v: &[f64], s: usize) -> Vec<f64> {
    let k = 1.0 - v[s];
    v.iter().enumerate().map(|(i, &x)| if i == s { 0.0 } else if k > 1e-12 { x / k } else { x }).collect()
}

/// `mask` on each row.
pub fn mask_rows(rows: &Mat, s: usize) -> Mat {
    let mut out = Mat::zeros(rows.rows, rows.cols);
    for t in 0..rows.rows {
        let r = mask(rows.row(t), s);
        out.row_mut(t).copy_from_slice(&r);
    }
    out
}

// ---------------------------------------------------------------- ends

/// A head's drink end in units of service. The same service can take
/// much more grain at home than at the brewhouse. At each town's current
/// mix a unit takes sum(share / credit) units of grain and bought beer.
/// One unit of either counts once in the limit. Only the two-good drink
/// need with no floor has this meaning, and a tighter authored end wins.
pub(crate) struct DrinkEnd {
    pub(crate) need: usize,
    pub(crate) by_town: Vec<f64>,
}

fn brewing(P: &Params) -> bool {
    P.wants.enabled && P.wants.ends && P.wants.brew_limit > 0.0
}

fn grain_and_beer(C: &Content, s: usize) -> bool {
    C.subsistence[s] == 0.0 && C.servers[s].len() == 2
        && C.servers[s].iter().all(|&(g, _)| matches!(C.good_name[g].as_str(), "grain" | "beer"))
}

/// Check the extra end against the world as laid, including the same
/// requirement as authored ends that the spare money has somewhere to go.
pub(crate) fn check_drink(C: &Content, P: &Params) -> Result<(), String> {
    if !brewing(P) {
        return Ok(());
    }
    let s = C.service_name.iter().position(|v| v == "table").ok_or("wants.brew_limit needs the table service")?;
    if !grain_and_beer(C, s) {
        return Err("wants.brew_limit needs a table with no floor served by grain and beer alone".into());
    }
    let room = room_on(C, P).then(|| shelter(C)).flatten();
    for set in [&C.shares, &C.shares_rich, &C.shares_lean, &C.lord_shares] {
        if !(0..C.S).any(|k| k != s && Some(k) != room && !C.ends[k].is_finite() && set[k] > 0.0) {
            return Err("wants.brew_limit would leave no need with a share and no end".into());
        }
    }
    Ok(())
}

pub(crate) fn drink_end(C: &Content, P: &Params, share: &Mat) -> Option<DrinkEnd> {
    if !brewing(P) {
        return None;
    }
    drink_end_at(C, share, P.wants.brew_limit)
}

/// The ordinary meal budgets and the comparison world value drink in
/// the same physical units. Other worlds can have different groceries.
pub(crate) fn drink_end_at(C: &Content, share: &Mat, limit: f64) -> Option<DrinkEnd> {
    let s = C.service_name.iter().position(|v| v == "table")?;
    if !grain_and_beer(C, s) {
        return None;
    }
    let by_town = (0..share.rows).map(|t| {
        let goods: f64 = C.servers[s].iter().map(|&(g, v)| share[(t, g * C.S + s)] / v).sum();
        (limit / goods).min(C.ends[s])
    }).collect();
    Some(DrinkEnd { need: s, by_town })
}

/// The richer set the households' choice leans toward, if any (`engel`).
#[derive(Clone, Copy)]
pub enum Rich<'a> {
    /// No lean: the linear expenditure system itself (`econ::les`).
    Off,
    /// One richer set for every town (`engel::les`).
    One(&'a [f64]),
    /// A richer set for each town (`engel::les_rows`).
    Rows(&'a Mat),
}

/// The households' (or the landlords') choice over the needs: quantities
/// (T, S) and the cost of the floors a head. With no end (`ends` None) it is
/// `econ::les`, `engel::les` or `engel::les_rows` itself, to the bit (and so
/// it is where every end given is infinite).
///
/// With ends, the money above the floors is spent by
///
/// ```text
/// e_s = b_s / (lambda + c_s),   c_s = b_s / (unit_s H_s),   H_s = end_s - g_s
/// ```
///
/// with `lambda` the one root of `sum e_s = X` (see `spend`), where `b_s` are
/// the shares the system would spend the money by (the lean's included), and
/// a need with no end has `c_s = 0`. Below the floors it is the system's.
pub fn choose(pc: &[f64], unit: &Mat, gamma: &[f64], beta: &[f64], rich: Rich, E: &EngelParams, ends: Option<&[f64]>) -> (Mat, Vec<f64>) {
    choose_with_drink(pc, unit, gamma, beta, rich, E, ends, None)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn choose_with_drink(pc: &[f64], unit: &Mat, gamma: &[f64], beta: &[f64], rich: Rich, E: &EngelParams, ends: Option<&[f64]>, drink: Option<&DrinkEnd>) -> (Mat, Vec<f64>) {
    if drink.is_none() && !ends.is_some_and(|e| e.iter().any(|x| x.is_finite())) {
        return match rich {
            Rich::Off => crate::econ::les(pc, unit, gamma, beta),
            Rich::One(r) => crate::engel::les(pc, unit, gamma, beta, r, E),
            Rich::Rows(r) => crate::engel::les_rows(pc, unit, gamma, beta, r, E),
        };
    };
    // (timed as the rule's part where the turn is timed: the system itself is not)
    let _timed = crate::turn_times::timer(crate::turn_times::Step::Wants);
    let (T, S) = (unit.rows, unit.cols);
    let mut q = Mat::zeros(T, S);
    let mut sub = vec![0.0; T];
    let (mut b, mut c, mut e) = (vec![0.0; S], vec![0.0; S], vec![0.0; S]);
    for t in 0..T {
        sub[t] = pairwise_sum_by(S, |s| gamma[s] * unit[(t, s)]);
        let extra = (pc[t] - sub[t]).max(0.0);
        let scale = if pc[t] < sub[t] { pc[t] / sub[t].max(1e-12) } else { 1.0 };
        let moved = match rich {
            Rich::Off => 0.0,
            _ if sub[t] > 0.0 => (sub[t] * crate::engel::richer_part(pc[t] / sub[t], E)).min(extra),
            _ => 0.0,
        };
        for s in 0..S {
            let r = match rich {
                Rich::Off => beta[s],
                Rich::One(r) => r[s],
                Rich::Rows(r) => r[(t, s)],
            };
            b[s] = if extra > 0.0 { (beta[s] * extra + (r - beta[s]) * moved) / extra } else { beta[s] };
            let u = unit[(t, s)].max(1e-12);
            let end = match drink {
                Some(d) if d.need == s => d.by_town[t],
                _ => ends.map_or(f64::INFINITY, |v| v[s]),
            };
            let h = end - gamma[s];
            c[s] = if h.is_finite() && h > 0.0 { b[s] / (u * h) } else { 0.0 };
        }
        spend(&b, &c, extra, &mut e);
        for s in 0..S {
            q[(t, s)] = gamma[s] * scale + e[s] / unit[(t, s)].max(1e-12);
        }
    }
    (q, sub)
}

/// The money `x` spent over the needs: `e_s = b_s / (lambda + c_s)`, with
/// `lambda` the root of `sum e_s = x`, found by sixty halvings in its
/// logarithm between `B_open / x` and `B_all / x` (the sums of `b` over the
/// needs with no end and over all); what rounding leaves is given to the needs
/// with no end by their shares, so the money is spent exactly. A fixed count
/// of halvings, so the result is the same to the bit everywhere.
pub fn spend(b: &[f64], c: &[f64], x: f64, e: &mut [f64]) {
    let S = b.len();
    if !(x > 0.0) {
        e.iter_mut().for_each(|v| *v = 0.0);
        return;
    }
    let b_all: f64 = b.iter().sum();
    let b_open: f64 = (0..S).filter(|&s| c[s] == 0.0).map(|s| b[s]).sum();
    if !(b_all > 0.0) {
        e.iter_mut().for_each(|v| *v = 0.0);
        return;
    }
    let hi0 = m::ln(b_all / x);
    let (mut lo, mut hi) = (if b_open > 0.0 { m::ln(b_open / x) } else { hi0 - 60.0 }, hi0);
    let f = |lam: f64| -> f64 { (0..S).map(|s| if b[s] > 0.0 { b[s] / (lam + c[s]) } else { 0.0 }).sum() };
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if f(m::exp(mid)) > x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let lam = m::exp(0.5 * (lo + hi));
    for s in 0..S {
        e[s] = if b[s] > 0.0 { b[s] / (lam + c[s]) } else { 0.0 };
    }
    let left = x - e.iter().sum::<f64>();
    if b_open > 0.0 {
        for s in 0..S {
            if c[s] == 0.0 {
                e[s] += left * b[s] / b_open;
            }
        }
    }
}

/// The ends the choice reads, a need each (infinite where none), or None
/// where they do not act.
pub fn ends<'a>(C: &'a Content, P: &Params) -> Option<&'a [f64]> {
    if ends_on(C, P) { Some(&C.ends[..]) } else { None }
}

// ---------------------------------------------------------------- room

/// The price of a m² put up in a town, and each building good's share of it:
/// the logit over the goods that build at price over m² a unit, at shelter's
/// width.
pub fn build_cost(C: &Content, P: &Params, price: &[f64]) -> (f64, Vec<f64>) {
    let theta = match shelter(C) {
        Some(s) => crate::tree::widths(C, P).get(s).copied().unwrap_or(P.logit_theta),
        None => P.logit_theta,
    };
    let sv: Vec<f64> = C.room_builds.iter().map(|&(g, m2)| price[g].max(1e-12) / m2).collect();
    let smin = sv.iter().copied().fold(f64::INFINITY, f64::min);
    let z: Vec<f64> = sv.iter().map(|&v| m::exp(-(v / smin - 1.0) / theta)).collect();
    let zs: f64 = z.iter().sum();
    let share: Vec<f64> = z.iter().map(|v| v / zs).collect();
    (share.iter().zip(&sv).map(|(a, b)| a * b).sum(), share)
}

/// The rent of a m² a month that just pays for new room: the return on its
/// cost (one over `years_purchase`), its wear (one over its life) and repair.
pub fn user_cost(C: &Content, P: &Params, c: f64) -> f64 {
    (1.0 / P.years_purchase + 1.0 / C.room_life + P.wants.upkeep) * c / 12.0
}

/// The room a head wants at rent `r` a m² a month, with `y` baskets a head and
/// a basket costing `subcost`: `h_ref y^eta (rho / rho_ref)^-sigma`, rho being
/// the rent in baskets.
pub fn want(P: &Params, y: f64, r: f64, subcost: f64) -> f64 {
    let w = &P.wants;
    if !(y > 0.0 && r > 0.0 && subcost > 0.0) {
        return 0.0;
    }
    let rho = r / subcost / (w.s_ref / w.h_ref);
    w.h_ref * m::powf(y, w.eta) * m::powf(rho, -w.sigma)
}

/// What households and landlords paid for room this month, each town's.
pub struct Rent {
    pub hh: Vec<f64>,
    pub lords: Vec<f64>,
}

fn sized(st: &mut State, T: usize) {
    let w = &mut st.wants;
    if w.rent.len() == T {
        return;
    }
    for v in [&mut w.room, &mut w.order, &mut w.rent, &mut w.purse, &mut w.taken, &mut w.taken_l, &mut w.y, &mut w.y_l, &mut w.let_room, &mut w.repair, &mut w.repair_paid, &mut w.paid, &mut w.paid_l] {
        v.resize(T, 0.0);
    }
}

/// The year's sums in hand, a new one at a new year.
fn year_mut(st: &mut State, T: usize) -> &mut WantsYear {
    let y = st.engel.year_now;
    if st.wants.years.last().is_none_or(|l| l.year != y) {
        st.wants.years.push(WantsYear {
            year: y,
            town_rent_t: vec![0.0; T],
            town_budget_t: vec![0.0; T],
            town_y_t: vec![0.0; T],
            town_months: vec![0.0; T],
            ..WantsYear::default()
        });
    }
    st.wants.years.last_mut().unwrap()
}

/// The month's room (`econ::step_month`, once the budgets are known and before
/// the households choose): each town's rent moves a third of the way toward
/// the rent that clears its room, the room is taken pro rata where it is short,
/// and each pays for what it takes, never more than half its budget with the
/// town's ground charge. A town opens at rest the first month it is played
/// (its room what is wanted at the rent that pays for new room), and a town
/// founded since is given its first heads' shacks at `h_ref` a head.
///
/// `pc` and `lpc` are a head's budget (the households' after the ground
/// charge), `subcost` the cost of the floors a head, shelter's included.
#[allow(clippy::too_many_arguments)]
pub fn room_month(st: &mut State, C: &Content, P: &Params, budgets: &[f64], urban_pay: &[f64], pc: &[f64], lord_budget: &[f64], lpc: &[f64], lord_pop: &[f64], subcost: &[f64]) -> Option<Rent> {
    if !room_on(C, P) {
        return None;
    }
    let T = st.T_max;
    sized(st, T);
    let sigma = P.wants.sigma.max(1e-6);
    let mut rent = Rent { hh: vec![0.0; T], lords: vec![0.0; T] };
    let (mut shacks, mut standing, mut let_room) = (0.0, 0.0, 0.0);
    for t in 0..T {
        let w = &mut st.wants;
        w.taken[t] = 0.0;
        w.taken_l[t] = 0.0;
        w.let_room[t] = 0.0;
        w.paid[t] = 0.0;
        w.paid_l[t] = 0.0;
        let n = st.pop[t];
        if !st.town_active[t] || !(n > 0.0) || !(subcost[t] > 0.0) {
            continue;
        }
        let nl = lord_pop[t];
        let y = pc[t] / subcost[t];
        let yl = if nl > 0.0 { lpc[t] / subcost[t] } else { 0.0 };
        w.y[t] = y;
        w.y_l[t] = yl;
        let wanted = |r: f64| n * want(P, y, r, subcost[t]) + nl * want(P, yl, r, subcost[t]);
        if !(w.rent[t] > 0.0) {
            // opened at rest: the room wanted at the rent that pays for new room
            let (c, _) = build_cost(C, P, st.price.row(t));
            let u = user_cost(C, P, c);
            w.rent[t] = u;
            w.room[t] = wanted(u);
        } else if !(w.room[t] > 0.0) {
            // a town founded since: the shacks its first heads put up
            w.room[t] = n * P.wants.h_ref;
            shacks += w.room[t];
        }
        let r0 = w.rent[t];
        let wn = wanted(r0);
        if w.room[t] > 0.0 && wn > 0.0 {
            let aim = r0 * m::powf(wn / w.room[t], 1.0 / sigma);
            w.rent[t] = r0 + (aim - r0) / 3.0;
        }
        let r = w.rent[t];
        let (h, hl) = (want(P, y, r, subcost[t]), want(P, yl, r, subcost[t]));
        let wn = n * h + nl * hl;
        let fill = if wn > 0.0 { (w.room[t] / wn).min(1.0) } else { 0.0 };
        w.taken[t] = h * fill;
        w.taken_l[t] = hl * fill;
        w.let_room[t] = wn * fill;
        // A tenant takes the room standing now. The builders' deliveries
        // and this month's wear change only what can be let next month.
        standing += w.room[t];
        let_room += w.let_room[t].min(w.room[t]);
        rent.hh[t] = (r * w.taken[t] * n).min((0.5 * budgets[t] - urban_pay[t]).max(0.0));
        rent.lords[t] = (r * w.taken_l[t] * nl).min((0.5 * lord_budget[t]).max(0.0));
        w.paid[t] = rent.hh[t];
        w.paid_l[t] = rent.lords[t];
    }
    if watched(P) {
        let y = year_mut(st, T);
        y.shacks += shacks;
        y.standing += standing;
        y.let_room += let_room;
    }
    Some(rent)
}

/// The owners' order (`econ::step_month`, beside the works' orders): renewal
/// of the room let, growth toward the room wanted at the rent that pays for
/// new room over `adjust_years` with what is on order counted, and the
/// month's repair, asked of the town's builders as far as the purse and the
/// month's rent, which comes in before the builders are paid, will pay.
/// A line of the ledger, a row for each town that asks.
pub fn order(st: &mut State, C: &Content, P: &Params, subcost: &[f64]) -> Option<Line> {
    if !room_on(C, P) || st.wants.rent.is_empty() {
        return None;
    }
    let T = st.T_max;
    let life = C.room_life;
    let NB = C.room_builds.len();
    let (mut towns, mut asks) = (Vec::new(), Vec::new());
    for t in 0..T {
        let w = &mut st.wants;
        w.repair[t] = 0.0;
        if P.wants.paced_orders {
            // Builders promise no future deliveries. Anything missing is
            // still absent from the floor standing, so the gap below already
            // includes it. Ask for one month's share of that gap and let an
            // obsolete order lapse when the town needs less room.
            w.order[t] = 0.0;
        }
        if !st.town_active[t] || !(w.room[t] > 0.0) {
            continue;
        }
        let (c, share) = build_cost(C, P, st.price.row(t));
        let u = user_cost(C, P, c);
        let n = st.pop[t];
        let nl = P.lord_share * n;
        let star = n * want(P, w.y[t], u, subcost[t]) + nl * want(P, w.y_l[t], u, subcost[t]);
        let l = w.let_room[t];
        // only let room is renewed, and no more of it than is wanted at the rent
        // that pays for new room: where the rent does not pay for its renewal
        // (Tobin's q under one), the room beyond what is wanted wears away
        let renew = l.min(star) / (12.0 * life);
        let grow = (star - w.room[t] - w.order[t]).max(0.0) / (12.0 * P.wants.adjust_years.max(1.0 / 12.0));
        w.order[t] += renew + grow;
        w.repair[t] = P.wants.upkeep * l / 12.0;
        // (the month's rent comes into the purse before the builders are paid)
        let ask = (w.order[t] + w.repair[t]).min((w.purse[t] + w.paid[t] + w.paid_l[t]).max(0.0) / c.max(1e-12));
        if ask > 0.0 {
            towns.push(t);
            for (j, &(_, m2)) in C.room_builds.iter().enumerate() {
                asks.push(ask * share[j] / m2);
            }
        }
    }
    if towns.is_empty() {
        return None;
    }
    let goods: Vec<usize> = C.room_builds.iter().map(|&(g, _)| g).collect();
    let ask = Mat::from_vec(towns.len(), NB, asks);
    Some(Line::of_goods(goods, towns.clone(), towns, Fold::EachRow, ask))
}

/// The month's end of the houses (`econ::step_month`, after the plant is
/// handed over): what the builders handed over is paid out of the purse into
/// the town's merchants, meets the month's repair first and adds the rest to
/// the room, which has first worn a month of its life; and the purse keeps the
/// value of what is on order and a month's repair, and pays out the rest to
/// the owners. Returns what is paid out, each town's.
pub fn close_month(st: &mut State, C: &Content, P: &Params, line: Option<&Line>, merch: &mut [f64], sales_value: &mut [f64]) -> Option<Vec<f64>> {
    if !room_on(C, P) || st.wants.rent.is_empty() {
        return None;
    }
    let T = st.T_max;
    let life = C.room_life;
    let (mut built, mut repaired, mut paid_all) = (0.0, 0.0, 0.0);
    st.wants.repair_paid.fill(0.0);
    // the room wears a month of its life, and then what came is put up, so
    // that a town at rest, whose renewal is its month's wear, stays at rest
    let wear = 1.0 / (12.0 * life);
    for r in st.wants.room.iter_mut() {
        *r *= 1.0 - wear;
    }
    if let Some(l) = line {
        for (r, &t) in l.town.iter().enumerate() {
            let (mut m2, mut pay) = (0.0, 0.0);
            for (j, &(g, per)) in C.room_builds.iter().enumerate() {
                let got = l.got[(r, j)];
                m2 += got * per;
                pay += got * st.price[(t, g)];
            }
            if !(pay > 0.0) {
                continue;
            }
            let w = &mut st.wants;
            w.purse[t] -= pay;
            if w.purse[t] < 0.0 && w.purse[t] > -1e-9 * pay.max(1.0) {
                w.purse[t] = 0.0;
            }
            merch[t] += pay;
            sales_value[t] += pay;
            paid_all += pay;
            let rep = m2.min(w.repair[t]);
            let add = m2 - rep;
            // Both uses receive the same mix of the building goods delivered.
            w.repair_paid[t] = pay * (rep / m2);
            st.m_invest += pay - w.repair_paid[t];
            w.room[t] += add;
            w.order[t] = (w.order[t] - add).max(0.0);
            built += add;
            repaired += rep;
        }
    }
    let mut out = vec![0.0; T];
    for t in 0..T {
        let w = &mut st.wants;
        if !(w.purse[t] > 0.0) {
            continue;
        }
        let (c, _) = build_cost(C, P, st.price.row(t));
        let keep = (w.order[t] + P.wants.upkeep * w.let_room[t] / 12.0) * c;
        let pay = (w.purse[t] - keep).max(0.0);
        w.purse[t] -= pay;
        out[t] = pay;
    }
    if watched(P) {
        let y = year_mut(st, T);
        y.built += built;
        y.repair += repaired;
        y.houses_paid += paid_all;
    }
    Some(out)
}

/// The end of the warm-up (`sim::start_from`): every town opens again at rest
/// at the prices the warm-up settled on (the content's base prices, which the
/// warm-up's first month opened it at, can be far from them: the matter
/// world's building work stood at forty times its base by the warm-up's end).
/// Its room is what is wanted at the rent that pays for new room, at its last
/// month's baskets, and its rent that rent; nothing is on order. The purse
/// keeps its money.
pub fn after_warmup(st: &mut State, C: &Content, P: &Params) {
    // Warm-up months have no date and must not enter the charts or the
    // five-year comparison of builders' output.
    st.wants.years.clear();
    if !room_on(C, P) || st.wants.rent.is_empty() {
        return;
    }
    let S = C.S;
    let (_, unit) = crate::econ::service_mix_widths(&st.price, &C.props, &crate::tree::widths(C, P));
    for t in 0..st.T_max {
        if !st.town_active[t] || !(st.pop[t] > 0.0) {
            continue;
        }
        let sub = pairwise_sum_by(S, |s| C.subsistence[s] * unit[(t, s)]);
        let (c, _) = build_cost(C, P, st.price.row(t));
        let u = user_cost(C, P, c);
        let (n, w) = (st.pop[t], &mut st.wants);
        let wanted = n * want(P, w.y[t], u, sub) + P.lord_share * n * want(P, w.y_l[t], u, sub);
        if wanted > 0.0 {
            w.rent[t] = u;
            w.room[t] = wanted;
            w.order[t] = 0.0;
        }
    }
}

/// A new town (people.rs, peopling.rs): its rent is its donor's; its room
/// is given at its first month as its first heads' shacks.
pub fn found_town(st: &mut State, n: usize, donor: usize) {
    let w = &mut st.wants;
    if w.rent.is_empty() || n >= w.rent.len() || donor >= w.rent.len() {
        return;
    }
    w.rent[n] = w.rent[donor];
    w.room[n] = 0.0;
    w.order[n] = 0.0;
}

/// The money in the houses' purses (`econ::money_total`); nothing while off.
pub fn cash(st: &State) -> f64 {
    crate::util::pairwise_sum(&st.wants.purse)
}

// ---------------------------------------------------------------- the opening's works

/// The households' choice the first works are sized from (`sim::seed_firms`):
/// with room, the floors and shares without shelter at 2.1 baskets less the
/// rent of the room wanted at the rent that pays for new room; with ends,
/// bent toward them. None while the rule does not act there.
pub fn seed_choice(C: &Content, P: &Params, unit: &Mat, pbar: &Mat, share: &Mat) -> Option<Mat> {
    let room = room_on(C, P);
    let ends = ends(C, P);
    let drink = drink_end(C, P, share);
    if !room && ends.is_none() && drink.is_none() {
        return None;
    }
    let T = unit.rows;
    let S = C.S;
    let sub: Vec<f64> = (0..T).map(|t| pairwise_sum_by(S, |s| C.subsistence[s] * unit[(t, s)])).collect();
    let mut pc: Vec<f64> = sub.iter().map(|s| 2.1 * s).collect();
    let (mut gamma, mut beta) = (C.subsistence.clone(), C.shares.clone());
    if room {
        let s = shelter(C).unwrap();
        gamma[s] = 0.0;
        beta = mask(&beta, s);
        for t in 0..T {
            let (c, _) = build_cost(C, P, pbar.row(t));
            let u = user_cost(C, P, c);
            pc[t] -= (u * want(P, 2.1, u, sub[t])).min(0.5 * pc[t]);
        }
    }
    Some(choose_with_drink(&pc, unit, &gamma, &beta, Rich::Off, &P.engel, ends, drink.as_ref()).0)
}

/// The builders' work the first towns order at rest, added to what the first
/// works are sized for (`sim::seed_firms`): renewal and repair of the room
/// wanted at 2.1 baskets a head.
pub fn seed_building(st: &State, C: &Content, P: &Params, unit: &Mat, pbar: &Mat, need: &mut Mat) {
    if !room_on(C, P) {
        return;
    }
    let S = C.S;
    for t in 0..st.T_max {
        let sub = pairwise_sum_by(S, |s| C.subsistence[s] * unit[(t, s)]);
        let (c, share) = build_cost(C, P, pbar.row(t));
        let u = user_cost(C, P, c);
        let h = want(P, 2.1, u, sub) * st.pop[t];
        let m2 = h * (1.0 / C.room_life + P.wants.upkeep) / 12.0;
        for (j, &(g, per)) in C.room_builds.iter().enumerate() {
            need[(t, g)] += m2 * share[j] / per;
        }
    }
}

// ---------------------------------------------------------------- watching

/// What the month's notes read (`econ::step_month`, before the books).
pub struct Seen<'a> {
    pub budgets: &'a [f64],
    pub urban_pay: &'a [f64],
    pub pc: &'a [f64],
    pub subcost: &'a [f64],
    pub q_hh: &'a Mat,
    pub q_l: &'a Mat,
    pub share: &'a Mat,
    pub fill: &'a Mat,
    pub lord_pop: &'a [f64],
    /// The food need's quantity a head, and food served a head by every good
    /// that serves it, whatever it was bought for (grain for home brewing among it).
    pub food: usize,
    pub food_all: &'a [f64],
    pub meals: Option<&'a Meals>,
    pub prod_TG: &'a Mat,
    pub ledger: &'a crate::ledger::Ledger,
    pub fm: &'a [usize],
    pub goods_of: &'a [Vec<usize>],
    pub w: &'a [f64],
}

/// Households alone, at the sale prices. Timber taken for shelter or
/// wares does not warm the house. Use the credit for household fuel and
/// light, which can differ from a works' heat value. Under fallback the
/// settled share includes extra fuel only where the first fill is one.
pub(crate) fn note_warmth(st: &mut State, C: &Content, q: &Mat, share: &Mat, fill: &Mat) {
    let Some(s) = C.service_name.iter().position(|v| v == "warmth") else { return };
    let (mut asked, mut got, mut paid, mut below) = (0.0, 0.0, 0.0, 0.0);
    for t in 0..st.T_max {
        let n = st.pop[t];
        if !st.town_active[t] || !(n > 0.0) {
            continue;
        }
        let order = q[(t, s)] * n;
        let mut delivered = 0.0;
        for &(g, credit) in &C.servers[s] {
            let amount = order * share[(t, g * C.S + s)] * fill[(t, g)];
            delivered += amount;
            paid += amount / credit * st.price[(t, g)];
        }
        asked += order;
        got += delivered;
        // A complete order at the floor can round a few ulps short.
        if delivered < C.subsistence[s] * n * (1.0 - 1e-12) {
            below += n;
        }
    }
    let y = year_mut(st, st.T_max);
    y.warmth_asked += asked;
    y.warmth += got;
    y.warmth_paid += paid;
    y.warmth_below += below;
}

/// What a line of the ledger got of good `g`, summed over its rows (its
/// columns of `g` found first, so a wide line costs a column, not a sweep).
fn got_of(l: &crate::ledger::Line, g: usize) -> f64 {
    let column = |j| (0..l.got.rows).map(|r| l.got[(r, j)]).sum::<f64>();
    match &l.goods {
        None => column(g),
        Some(goods) => goods.iter().enumerate().filter(|&(_, &good)| good == g).map(|(j, _)| column(j)).sum(),
    }
}

/// The month noted for the facts: room, rent, stone by buyer, house material
/// and food (nothing unless `watched`; read by nothing in the run).
pub fn note_month(st: &mut State, C: &Content, P: &Params, s: &Seen) {
    use crate::ledger::{Buyer, Trade};
    if !watched(P) {
        return;
    }
    let (T, S) = (st.T_max, C.S);
    let stone = C.good_index.get("stone").copied();
    let building = C.good_index.get("building").copied();
    let ut = |g: usize| C.unit_t.get(g).copied().flatten().unwrap_or(0.0);
    // the builders: works whose method makes building work, their material in tonnes
    let works_got = s.ledger.got((Buyer::Works, Trade::Day));
    let (mut builders_t, mut builders_stone, mut works_stone) = (0.0, 0.0, 0.0);
    if let Some(u) = works_got {
        for (i, &mth) in s.fm.iter().enumerate() {
            let makes = building.is_some_and(|b| C.method_makes(mth, b));
            if makes {
                builders_t += s.goods_of[i].iter().map(|&g| u[(i, g)] * ut(g)).sum::<f64>();
            }
            if let Some(g) = stone {
                if makes {
                    builders_stone += u[(i, g)];
                } else {
                    works_stone += u[(i, g)];
                }
            }
        }
    }
    let building_made: f64 = building.map_or(0.0, |b| (0..T).map(|t| s.prod_TG[(t, b)]).sum());
    let t_per_building = if building_made > 0.0 { builders_t / building_made } else { 0.0 };
    // stone bought by everyone else
    let mut stone_hh = 0.0;
    let mut stone_others = 0.0;
    if let Some(g) = stone {
        for t in 0..T {
            for k in [(Buyer::Households, Trade::Day), (Buyer::Landlords, Trade::Day)] {
                if let Some(m) = s.ledger.got(k) {
                    stone_hh += m[(t, g)];
                }
            }
        }
        for k in [(Buyer::WorksOrders, Trade::Plant), (Buyer::WorksTasks, Trade::Plant)] {
            if let Some(l) = s.ledger.line(k) {
                works_stone += got_of(l, g);
            }
        }
        for k in [
            (Buyer::LandMachinery, Trade::Day),
            (Buyer::LandChemicals, Trade::Day),
            (Buyer::LandTasks, Trade::Day),
            (Buyer::Lorries, Trade::Day),
            (Buyer::LandTasks, Trade::Plant),
            (Buyer::Lorries, Trade::Plant),
            (Buyer::Ways, Trade::Plant),
            (Buyer::University, Trade::Plant),
            (Buyer::Houses, Trade::Plant),
        ] {
            if let Some(l) = s.ledger.line(k) {
                stone_others += got_of(l, g);
            }
        }
    }
    // house material: goods with a mass bought for shelter, and the building
    // work bought for it (by households, landlords and the owners) at its
    // builders' tonnes a unit
    let mut material = 0.0;
    if let Some(sh) = shelter(C) {
        for t in 0..T {
            for &(g, p) in &C.servers[sh] {
                let q = (s.q_hh[(t, sh)] * st.pop[t] + s.q_l[(t, sh)] * s.lord_pop[t]) * s.share[(t, g * S + sh)] / p * s.fill[(t, g)];
                material += q * if Some(g) == building { t_per_building } else { ut(g) };
            }
        }
    }
    if let Some(l) = s.ledger.line((Buyer::Houses, Trade::Plant)) {
        for r in 0..l.got.rows {
            for j in 0..l.got.cols {
                let g = l.good(j);
                material += l.got[(r, j)] * if Some(g) == building { t_per_building } else { ut(g) };
            }
        }
    }
    let stone_made: f64 = stone.map_or(0.0, |g| (0..T).map(|t| s.prod_TG[(t, g)]).sum());
    let stone_t = stone.map_or(0.0, ut);
    // room and rent, town by town
    let room = !st.wants.rent.is_empty();
    let mut town_rows: Vec<(usize, f64, f64, f64)> = Vec::new();
    let (mut pop, mut room_hh, mut lord_pop, mut room_l, mut rent_hh, mut budget_hh) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut country_rent, mut country_budget) = (0.0, 0.0);
    let (mut town_rent, mut town_budget, mut renew_aim) = (0.0, 0.0, 0.0);
    let (mut food, mut value, mut rent_let, mut cost_wage, mut baskets) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut food_all, mut food_asked) = (0.0, 0.0);
    for t in 0..T {
        let n = st.pop[t];
        if !st.town_active[t] || !(n > 0.0) {
            continue;
        }
        pop += n;
        // A need can ask for more than the merchants hand over. Count only
        // the food share of each purchase, excluding grain used for brewing.
        let asked = s.q_hh[(t, s.food)] * n;
        food_asked += asked;
        food += match s.meals {
            Some(m) => m.eaten[t],
            None => asked * delivered_share(C, t, s.food, s.share, s.fill),
        };
        food_all += s.food_all[t] * n;
        let y = if s.subcost[t] > 0.0 { s.pc[t] / s.subcost[t] } else { 0.0 };
        baskets += y * n;
        budget_hh += s.budgets[t];
        let f = (st.urban_pop.get(t).copied().unwrap_or(0.0) / n).clamp(0.0, 1.0);
        let mut paid = 0.0;
        if room {
            let w = &st.wants;
            room_hh += w.taken[t] * n;
            lord_pop += s.lord_pop[t];
            room_l += w.taken_l[t] * s.lord_pop[t];
            paid = w.paid[t];
            renew_aim += w.let_room[t] / (12.0 * C.room_life);
            let c = build_cost(C, P, st.price.row(t)).0;
            value += c * w.room[t];
            rent_let += w.rent[t] * w.let_room[t];
            if s.w[t] > 0.0 {
                cost_wage += c / s.w[t] * n;
            }
        }
        rent_hh += paid;
        town_rent += s.urban_pay[t] + paid * f;
        town_budget += s.budgets[t] * f;
        country_rent += paid * (1.0 - f);
        country_budget += s.budgets[t] * (1.0 - f);
        town_rows.push((t, paid, s.budgets[t], y));
    }
    let y = year_mut(st, T);
    y.months += 1.0;
    y.pop += pop;
    y.room_hh += room_hh;
    y.lord_pop += lord_pop;
    y.room_l += room_l;
    y.rent_hh += rent_hh;
    y.budget_hh += budget_hh;
    y.town_rent += town_rent;
    y.town_budget += town_budget;
    y.country_rent += country_rent;
    y.country_budget += country_budget;
    y.renew_aim += renew_aim;
    y.material_t += material;
    y.stone_made += stone_made * stone_t;
    y.stone_hh += stone_hh * stone_t;
    y.stone_builders += builders_stone * stone_t;
    y.stone_works += works_stone * stone_t;
    y.stone_others += stone_others * stone_t;
    y.food += food;
    y.food_asked += food_asked;
    y.food_all += food_all;
    y.value += value;
    y.rent_let += rent_let;
    y.building_made += building_made;
    y.cost_wage += cost_wage;
    y.baskets += baskets;
    for (t, paid, b, yy) in town_rows {
        y.town_rent_t[t] += paid;
        y.town_budget_t[t] += b;
        y.town_y_t[t] += yy;
        y.town_months[t] += 1.0;
    }
}

/// The opening, 1751, every fifty years, and the run's last year.
fn fact_years(y0: i64, y1: i64) -> Vec<i64> {
    let mut v: Vec<i64> = [1750, 1751, 1800, 1850, 1900, 1950, 2000].into_iter().filter(|&y| y >= y0 && y <= y1).collect();
    if y1 > *v.last().unwrap_or(&0) {
        v.push(y1);
    }
    v
}

/// The facts (docs/rules/wants.md, "Facts"): nothing unless the rule is on
/// or `wants.facts` asks for them.
pub fn facts(r: &RunResult) -> Vec<(String, Kind, f64)> {
    let (st, P) = (&r.state, &r.params);
    let mut out = Vec::new();
    if !watched(P) || st.wants.years.is_empty() {
        return out;
    }
    let ys = &st.wants.years;
    let ratio = |a: f64, b: f64| if b > 0.0 { a / b } else { f64::NAN };
    let y0 = ys.first().unwrap().year;
    let y1 = ys.iter().rev().find(|y| y.months >= 12.0).map_or(y0, |y| y.year);
    let room = !st.wants.rent.is_empty();
    let floor = r.content.service_name.iter().position(|v| v == "warmth").map(|s| r.content.subsistence[s]);
    for yr in fact_years(y0, y1) {
        let Some(y) = ys.iter().find(|y| y.year == yr) else { continue };
        // a head a year: summed over the months, over the heads summed over the months, times 12
        let a_head_year = |v: f64| ratio(v * 12.0, y.pop);
        out.push((format!("wants_stone_made_{yr}"), Kind::Real, a_head_year(y.stone_made)));
        out.push((format!("wants_stone_hh_{yr}"), Kind::Real, a_head_year(y.stone_hh)));
        out.push((format!("wants_stone_builders_{yr}"), Kind::Real, a_head_year(y.stone_builders)));
        out.push((format!("wants_stone_works_{yr}"), Kind::Real, a_head_year(y.stone_works)));
        out.push((format!("wants_stone_others_{yr}"), Kind::Real, a_head_year(y.stone_others)));
        out.push((format!("wants_material_{yr}"), Kind::Real, a_head_year(y.material_t)));
        out.push((format!("wants_food_{yr}"), Kind::Real, ratio(y.food, y.pop)));
        out.push((format!("wants_food_asked_{yr}"), Kind::Real, ratio(y.food_asked, y.pop)));
        out.push((format!("wants_food_all_{yr}"), Kind::Real, ratio(y.food_all, y.pop)));
        if let Some(f) = floor {
            out.push((format!("wants_warmth_asked_{yr}"), Kind::Real, ratio(y.warmth_asked, y.pop)));
            out.push((format!("wants_warmth_{yr}"), Kind::Real, ratio(y.warmth, y.pop)));
            out.push((format!("wants_warmth_paid_{yr}"), Kind::Real, ratio(y.warmth_paid, y.pop)));
            out.push((format!("wants_warmth_budget_{yr}"), Kind::Share, ratio(y.warmth_paid, y.budget_hh)));
            if f > 0.0 {
                out.push((format!("wants_warmth_floor_ratio_{yr}"), Kind::Ratio, ratio(y.warmth, y.pop * f)));
                out.push((format!("wants_warmth_below_{yr}"), Kind::Share, ratio(y.warmth_below, y.pop)));
            }
        }
        out.push((format!("wants_baskets_{yr}"), Kind::Real, ratio(y.baskets, y.pop)));
        out.push((format!("wants_building_made_{yr}"), Kind::Real, a_head_year(y.building_made)));
        // Match the trace's land-to-market component of the whole carting
        // bill. Materials on their way out to works are a separate journey.
        if let Some(b) = st.acct.year((yr - y0) as usize) {
            use crate::accounts::{KL, KM, LAND_FIELDS, METHOD_FIELDS};
            let c = &r.content;
            let cart = LAND_FIELDS.iter().position(|&n| n == "carting").unwrap();
            let bill = st.acct.years[(yr - y0) as usize].carting;
            for name in ["stone", "clay", "grain"] {
                if let Some(&g) = c.good_index.get(name) {
                    let paid = b.land.chunks_exact(KL).enumerate().filter(|(i, _)| c.sector_good[i % c.NS] == g).map(|(_, row)| row[cart] as f64).sum();
                    out.push((format!("wants_cart_{name}_{yr}"), Kind::Share, ratio(paid, bill)));
                }
            }
            if let Some(&g) = c.good_index.get("building") {
                let i = METHOD_FIELDS.iter().position(|&n| n == "hands").unwrap();
                let builders = b.methods.chunks_exact(KM).enumerate().filter(|(m, _)| c.method_makes(m % c.M, g)).map(|(_, row)| row[i] as f64).sum();
                if let Some(&j) = st.series.index.get("work_hands") {
                    out.push((format!("wants_builder_share_{yr}"), Kind::Share, ratio(builders, crate::observer::annual(&st.series.data[j], y0, yr))));
                }
            }
        }
        if !room {
            continue;
        }
        out.push((format!("wants_room_hh_{yr}"), Kind::Real, ratio(y.room_hh, y.pop)));
        out.push((format!("wants_room_lords_{yr}"), Kind::Real, ratio(y.room_l, y.lord_pop)));
        out.push((format!("wants_rent_share_{yr}"), Kind::Share, ratio(y.rent_hh, y.budget_hh)));
        out.push((format!("wants_rent_towns_{yr}"), Kind::Share, ratio(y.town_rent, y.town_budget)));
        out.push((format!("wants_rent_country_{yr}"), Kind::Share, ratio(y.country_rent, y.country_budget)));
        out.push((format!("wants_empty_{yr}"), Kind::Share, ratio(y.standing - y.let_room, y.standing)));
        out.push((format!("wants_built_{yr}"), Kind::Real, a_head_year(y.built)));
        out.push((format!("wants_renew_aim_{yr}"), Kind::Real, a_head_year(y.renew_aim)));
        out.push((format!("wants_repair_{yr}"), Kind::Real, a_head_year(y.repair)));
        out.push((format!("wants_years_purchase_{yr}"), Kind::Real, ratio(y.value, 12.0 * y.rent_let)));
        out.push((format!("wants_cost_wage_{yr}"), Kind::Real, ratio(y.cost_wage, y.pop)));
        if let Some(b) = st.acct.years.iter().find(|b| b.year == yr) {
            out.push((format!("wants_invest_gdp_{yr}"), Kind::Share, ratio(b.dwellings, b.income)));
            out.push((format!("wants_repairs_gdp_{yr}"), Kind::Share, ratio(b.house_repairs, b.income)));
        }
        // Schwabe: across towns at a date, rent's share against baskets a head
        // (the correlation of their logarithms; below nought where it falls)
        let rows: Vec<(f64, f64)> = (0..y.town_rent_t.len())
            .filter(|&t| y.town_budget_t[t] > 0.0 && y.town_rent_t[t] > 0.0 && y.town_y_t[t] > 0.0)
            .map(|t| (m::ln(y.town_y_t[t] / y.town_months[t]), m::ln(y.town_rent_t[t] / y.town_budget_t[t])))
            .collect();
        if rows.len() >= 3 {
            let n = rows.len() as f64;
            let (mx, my) = (rows.iter().map(|r| r.0).sum::<f64>() / n, rows.iter().map(|r| r.1).sum::<f64>() / n);
            let sxy: f64 = rows.iter().map(|r| (r.0 - mx) * (r.1 - my)).sum();
            let sxx: f64 = rows.iter().map(|r| (r.0 - mx) * (r.0 - mx)).sum();
            let syy: f64 = rows.iter().map(|r| (r.1 - my) * (r.1 - my)).sum();
            out.push((format!("wants_schwabe_{yr}"), Kind::Real, ratio(sxy, (sxx * syy).sqrt())));
        }
    }
    // every tenth year, for the charts: stone made, house material, food, building
    // work, and under room the room a head and rent's shares (`wants_d_...`)
    for y in ys.iter().filter(|y| y.months >= 12.0 && y.year % 10 == 0) {
        let yr = y.year;
        let a_head_year = |v: f64| ratio(v * 12.0, y.pop);
        out.push((format!("wants_d_stone_{yr}"), Kind::Real, a_head_year(y.stone_made)));
        out.push((format!("wants_d_material_{yr}"), Kind::Real, a_head_year(y.material_t)));
        out.push((format!("wants_d_food_{yr}"), Kind::Real, ratio(y.food, y.pop)));
        if let Some(f) = floor.filter(|&f| f > 0.0) {
            out.push((format!("wants_d_warmth_floor_ratio_{yr}"), Kind::Ratio, ratio(y.warmth, y.pop * f)));
            out.push((format!("wants_d_warmth_below_{yr}"), Kind::Share, ratio(y.warmth_below, y.pop)));
            out.push((format!("wants_d_warmth_budget_{yr}"), Kind::Share, ratio(y.warmth_paid, y.budget_hh)));
        }
        out.push((format!("wants_d_building_{yr}"), Kind::Real, a_head_year(y.building_made)));
        if room {
            out.push((format!("wants_d_room_{yr}"), Kind::Real, ratio(y.room_hh, y.pop)));
            out.push((format!("wants_d_rent_{yr}"), Kind::Share, ratio(y.rent_hh, y.budget_hh)));
            out.push((format!("wants_d_rent_towns_{yr}"), Kind::Share, ratio(y.town_rent, y.town_budget)));
            out.push((format!("wants_d_rent_country_{yr}"), Kind::Share, ratio(y.country_rent, y.country_budget)));
        }
    }
    if room {
        let shacks: f64 = ys.iter().map(|y| y.shacks).sum();
        out.push(("wants_shacks".into(), Kind::Real, ratio(shacks, st.wants.room.iter().sum())));
    }
    // the building's saw: how far the year's building work strays from its
    // five-year mean, over that mean (a swing of the clock's one to three years)
    let b: Vec<f64> = ys.iter().filter(|y| y.months >= 12.0).map(|y| y.building_made).collect();
    if b.len() >= 15 {
        let mut dev = 0.0;
        let mut k = 0.0;
        for i in 2..b.len() - 2 {
            let mean = b[i - 2..=i + 2].iter().sum::<f64>() / 5.0;
            if mean > 0.0 {
                let d = (b[i] - mean) / mean;
                dev += d * d;
                k += 1.0;
            }
        }
        out.push(("wants_building_saw".into(), Kind::Real, ratio(dev, k).sqrt()));
    }
    out
}
