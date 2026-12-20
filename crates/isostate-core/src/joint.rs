//! Goods made together (see docs/rules/joint.md): interface 2's three rules
//! for co-products, behind `joint.enabled`, born off.
//!
//! A card may list several outputs (`outputs = { wool = 1.0, mutton = 0.5 }`,
//! interface 1), and while this rule is off a game is not made from such a
//! content (`content::one_output_each`). With it on, a game is made from it,
//! and three rules act on the goods made together and on the cards that make
//! them:
//!
//! - **A co-product's floor is next to nought.** A good that any card with
//!   several outputs makes, named or not, has its floor at `FLOOR`, a millionth
//!   of its base price (`longrun::floor`); its ceiling is the same as every good's.
//! - **The brake falls on each output.** The merchants take each output of a
//!   works or a land sector with several outputs as far as their stock of that
//!   good lets them (`prices::take_from`, on each output's own stock, sales and
//!   make), and what they refuse is thrown away where it was made: neither
//!   stocked nor a cause of short time. The works' use and the land's hiring,
//!   and the land's bid for ground and a new works' choice of site, follow the
//!   run's revenue at the prices of what was taken.
//! - **The flow term reads what was offered.** For a good made together, what
//!   arrives in the price step is all that was made, kept and thrown, plus
//!   what came in; the stock takes only what was kept.
//!
//! A card with one output keeps today's rule in every respect, its take
//! included, and with the game's content (where every card has one output)
//! the list of goods made together is empty, so nothing here is read and the
//! run is the game's to the byte.
//!
//! The books count as made what was kept, so they balance as they did; what
//! was thrown is kept here, by town and good, a table a year
//! ([`JointState::years`]).
//!
//! Off, nothing here is read: the state's table is empty and no number of the
//! run changes. No random number is drawn.

use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::mat::Mat;
use crate::params::Params;
use crate::state::State;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct JointParams {
    /// A game may be made from a content in which a card makes several goods,
    /// and the market for goods made together runs by interface 2's rules.
    pub enabled: bool,
}

impl Default for JointParams {
    /// Off.
    fn default() -> JointParams {
        JointParams { enabled: false }
    }
}

impl crate::params::Rule for JointParams {
    const SWITCH: Option<&'static str> = Some("enabled");
    /// The list of goods made together is made with the game, from its content.
    const AT_START: crate::params::AtStart = crate::params::AtStart::Whole;
}

impl JointParams {
    /// The game's: off, until the trial's reading is weighed
    /// (docs/rules/joint.md, "The bar, written before the trial").
    pub fn game() -> JointParams {
        JointParams::default()
    }
}

/// A good made together has no floor to speak of: a millionth of its base
/// price, a thousand times under what the probe counted as nought
/// (docs/designs/matter-probe.md at v0.6.0, "A price heading for nought"). Not nought
/// itself, since a price of nought has no logarithm for the price rule to step
/// from: the yearly averaging of a district's prices with its trade
/// (`peopling::prices_go_with_trade`) sets a price that low to its floor, and
/// at nought the next month's step is not a number.
pub const FLOOR: f64 = 1e-6;

/// What the rule keeps. Empty while the rule is off, and while it is on with a
/// content in which no card makes more than one good.
#[derive(Clone, Debug, Default)]
pub struct JointState {
    /// Each good, whether some card with several outputs makes it (empty: none
    /// does, or the rule is off).
    pub together: Vec<bool>,
    /// (T, G): the share of each good made together that the merchants of each
    /// town took of the land's make this month (read last month's way by a new
    /// works' choice of site and the land's bids at the year's turn); one for
    /// every other good.
    pub take: Mat,
    /// (T, G): what the land with several outputs offered of each good last
    /// month, against which a stock is a crumb ([`take_for`]).
    pub land_offered: Mat,
    /// (T, G): this year's so far: thrown away, and offered (kept and thrown,
    /// by every maker of the good).
    pub thrown: Mat,
    pub offered: Mat,
    /// Each year put away: its thrown and offered, (T, G).
    pub years: Vec<JointYear>,
}

/// A year of goods made together, by town and good.
#[derive(Clone, Debug, Default)]
pub struct JointYear {
    pub year: i64,
    /// Thrown away where it was made, refused by the merchants.
    pub thrown: Mat,
    /// Offered by every maker of the good, kept and thrown.
    pub offered: Mat,
}

/// The rule's state for a game made from `C`: the goods made together, when
/// the rule is on and some card makes more than one good; empty otherwise.
pub fn start(P: &Params, C: &Content, T: usize) -> JointState {
    if !P.joint.enabled {
        return JointState::default();
    }
    let mut together = vec![false; C.G];
    for outs in C.sector_outputs.iter().chain(&C.method_outputs).filter(|o| o.len() > 1) {
        for &(g, _) in outs {
            together[g] = true;
        }
    }
    if !together.iter().any(|&x| x) {
        return JointState::default();
    }
    let G = C.G;
    JointState { together, take: Mat::filled(T, G, 1.0), land_offered: Mat::zeros(T, G), thrown: Mat::zeros(T, G), offered: Mat::zeros(T, G), years: Vec::new() }
}

/// Whether the rule acts in this run: on, with some good made together.
pub fn on(st: &State) -> bool {
    !st.joint.together.is_empty()
}

/// Whether good `g` is made together in this run (never while the rule is off).
pub fn made_together(st: &State, g: usize) -> bool {
    st.joint.together.get(g).copied().unwrap_or(false)
}

/// Under the switch, a content is refused only where a pit or a quarry makes
/// several goods: a deposit's co-products (lead with zinc, copper with
/// sulphur) come with prospecting, and the mines' review and take read the
/// named output. Read by `tree::files` in place of `content::one_output_each`.
pub fn check_content(C: &Content) -> Result<(), String> {
    for s in (0..C.NS).filter(|&s| C.sector_outputs[s].len() > 1 && (C.sector_digs[s] || C.sector_mine[s])) {
        let goods: Vec<&str> = C.sector_outputs[s].iter().map(|&(g, _)| C.good_name[g].as_str()).collect();
        return Err(format!(
            "content: the sector {:?} digs and makes {}, and a pit or a quarry makes one good even under joint.enabled: what is dug up together waits for prospecting (docs/rules/joint.md)",
            C.sector_name[s],
            goods.join(" and ")
        ));
    }
    Ok(())
}

/// The share of a good made together that the merchants of town `t` take of
/// a maker who makes `month` of it at full time: `prices::take_at` on the
/// town's stock and sales of the good, a stock under a hundredth of `month`
/// being no glut. One where the merchants' brake is off. (The works' own
/// brake and its crumb went with the month's line on 20 December 2026; this
/// switch, born off, keeps the pits' brake for what is made together.)
fn take_for(st: &State, P: &Params, t: usize, g: usize, month: f64) -> f64 {
    let pp = &P.prices;
    if pp.glut_months <= 0.0 || st.inv[(t, g)] < 0.01 * month {
        return 1.0;
    }
    crate::prices::take_at(pp, st.inv[(t, g)], st.outflow[(t, g)])
}

/// The month's takes for the land, by town and good made together, into
/// `st.joint.take`, read from last month's stock and sales as the works'
/// brake is. A stock under the crumb of what the town's land with several
/// outputs offered last month is no glut. Nothing while the rule does not act.
pub fn land_takes(st: &mut State, P: &Params) {
    if !on(st) {
        return;
    }
    let (T, G) = (st.joint.take.rows, st.joint.take.cols);
    for t in 0..T {
        for g in (0..G).filter(|&g| st.joint.together[g]) {
            let k = take_for(st, P, t, g, st.joint.land_offered[(t, g)]);
            st.joint.take[(t, g)] = k;
        }
    }
}

/// The take of good `g` in town `t` as the land and a new works read it: the
/// month's, or one for a good not made together and while the rule does not act.
pub fn take(st: &State, t: usize, g: usize) -> f64 {
    if made_together(st, g) { st.joint.take[(t, g)] } else { 1.0 }
}

/// A run's revenue as the market takes it: for a card with several outputs
/// while the rule acts, the sum over its outputs of the yield times the take
/// in town `t` (as [`take`] gives it) times what the good fetches; for any
/// other, `content::revenue` itself, to the last bit.
pub fn revenue(st: &State, outs: &[(usize, f64)], t: usize, fetch: impl FnMut(usize) -> f64) -> f64 {
    if outs.len() > 1 && on(st) {
        let mut fetch = fetch;
        return taken(outs, |k, g| take(st, t, g) * outs[k].1 * fetch(g));
    }
    crate::content::revenue(outs, fetch)
}

/// The sum over a card's outputs, in their order, of `term(k, g)`.
fn taken(outs: &[(usize, f64)], mut term: impl FnMut(usize, usize) -> f64) -> f64 {
    outs.iter().enumerate().fold(0.0, |r, (k, &(g, _))| r + term(k, g))
}

/// A land sector's revenue in town `t` at `price`, as the market takes it
/// ([`revenue`]): `econ::sector_revenue` for a sector with one output.
pub fn sector_revenue(st: &State, C: &Content, s: usize, t: usize, price: &Mat) -> f64 {
    revenue(st, &C.sector_outputs[s], t, |g| price[(t, g)])
}

/// The carriage of a run of each land unit to market, of what the merchants
/// take: `State::ex_tau` for a sector with one output, and for one with
/// several each output's carriage times its yield times its take. None while
/// the rule does not act, so that the caller reads `ex_tau` itself.
pub fn land_tau(st: &State, C: &Content, P: &Params, ex: &[usize], sec: &[usize]) -> Option<Vec<f64>> {
    if !on(st) {
        return None;
    }
    Some(
        (0..ex.len())
            .map(|u| {
                let outs = &C.sector_outputs[sec[u]];
                if outs.len() == 1 {
                    return st.ex_tau[u];
                }
                let c = ex[u];
                let t = st.catch[c] as usize;
                let fr = crate::carriage::freight_at(st, P, t);
                taken(outs, |k, g| take(st, t, g) * outs[k].1 * fr * C.weight[g] * st.dcatch[c])
            })
            .collect(),
    )
}

/// Each works' takes of its outputs, in the order of its method's list: an
/// empty list for a works with one output, and nothing at all while the rule
/// does not act. Each output's take is read on its own stock and sales in
/// the works' town and on the works' make of it at full time, its capacity
/// times the yield.
pub fn works_takes(st: &State, C: &Content, P: &Params, ft: &[usize], fm: &[usize], K: &[f64]) -> Vec<Vec<f64>> {
    if !on(st) {
        return Vec::new();
    }
    (0..ft.len())
        .map(|i| {
            let outs = &C.method_outputs[fm[i]];
            if outs.len() == 1 {
                return Vec::new();
            }
            outs.iter().map(|&(g, y)| take_for(st, P, ft[i], g, K[i] * y)).collect()
        })
        .collect()
}

/// A works' run's revenue at its takes `tk`: the sum over its outputs of the
/// yield times the take times what the good fetches.
pub fn works_revenue(outs: &[(usize, f64)], tk: &[f64], mut fetch: impl FnMut(usize) -> f64) -> f64 {
    taken(outs, |k, g| outs[k].1 * tk[k] * fetch(g))
}

/// What the month's land and works made, split into what the merchants kept
/// (`kept`, into the stocks and the books) and what they refused (`thrown`,
/// away where it was made). `Y` is each land unit's make, `q` each works'
/// runs, `wt` the works' takes ([`works_takes`]). Only while the rule acts.
#[allow(clippy::too_many_arguments)]
pub fn split_make(st: &mut State, C: &Content, et: &[usize], sec: &[usize], Y: &[f64], ft: &[usize], fm: &[usize], q: &[f64], wt: &[Vec<f64>], kept: &mut Mat, thrown: &mut Mat) {
    let mut land = Mat::zeros(st.joint.land_offered.rows, st.joint.land_offered.cols);
    for u in 0..et.len() {
        let t = et[u];
        let outs = &C.sector_outputs[sec[u]];
        for (g, x) in crate::content::made(outs, Y[u]) {
            if outs.len() > 1 {
                let k = st.joint.take[(t, g)];
                kept[(t, g)] += x * k;
                thrown[(t, g)] += x * (1.0 - k);
                land[(t, g)] += x;
            } else {
                kept[(t, g)] += x;
            }
        }
    }
    let mut firms = Mat::zeros(kept.rows, kept.cols);
    for i in 0..ft.len() {
        let outs = &C.method_outputs[fm[i]];
        for (k, (g, x)) in crate::content::made(outs, q[i]).enumerate() {
            match wt.get(i).filter(|w| !w.is_empty()) {
                Some(w) => {
                    firms[(ft[i], g)] += x * w[k];
                    thrown[(ft[i], g)] += x * (1.0 - w[k]);
                }
                None => firms[(ft[i], g)] += x,
            }
        }
    }
    for (x, y) in kept.data.iter_mut().zip(&firms.data) {
        *x += y;
    }
    st.joint.land_offered = land;
}

/// The month's thrown and offered of each good made together, into the
/// year's tables. `kept` is what went into the stocks.
pub fn note_month(st: &mut State, kept: &Mat, thrown: &Mat) {
    let j = &mut st.joint;
    for t in 0..j.thrown.rows {
        for g in (0..j.thrown.cols).filter(|&g| j.together[g]) {
            j.thrown[(t, g)] += thrown[(t, g)];
            j.offered[(t, g)] += kept[(t, g)] + thrown[(t, g)];
        }
    }
}

/// The year's tables put away, and the next year's begun at nothing. Nothing
/// while the rule does not act.
pub fn close_year(st: &mut State, year: i64) {
    if !on(st) {
        return;
    }
    let j = &mut st.joint;
    let (T, G) = (j.thrown.rows, j.thrown.cols);
    let thrown = std::mem::replace(&mut j.thrown, Mat::zeros(T, G));
    let offered = std::mem::replace(&mut j.offered, Mat::zeros(T, G));
    j.years.push(JointYear { year, thrown, offered });
}

/// The warm-up's months are nobody's year: its tables are begun again.
pub fn after_warmup(st: &mut State) {
    if !on(st) {
        return;
    }
    let j = &mut st.joint;
    j.thrown.data.iter_mut().for_each(|v| *v = 0.0);
    j.offered.data.iter_mut().for_each(|v| *v = 0.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_at_its_default_and_in_the_game() {
        assert!(!JointParams::default().enabled);
        assert!(!JointParams::game().enabled);
        assert!(!crate::default_params().joint.enabled);
    }

    #[test]
    fn the_games_content_has_nothing_made_together() {
        let mut P = crate::default_params();
        P.joint.enabled = true;
        let C = crate::tree::game_content_at(crate::tree::GAME_STAGE);
        let j = start(&P, &C, 4);
        assert!(j.together.is_empty() && j.take.rows == 0 && j.years.is_empty());
    }

    #[test]
    fn a_runs_revenue_at_its_takes() {
        let outs = vec![(0, 1.0), (1, 0.5)];
        // wool at 3 all taken, mutton at 2 half taken: 3 + 0.5 * 0.5 * 2
        assert_eq!(works_revenue(&outs, &[1.0, 0.5], |g| [3.0, 2.0][g]), 3.5);
        // nothing taken of either: nothing
        assert_eq!(works_revenue(&outs, &[0.0, 0.0], |g| [3.0, 2.0][g]), 0.0);
    }
}
