//! The far cost (`people.far_cost`; docs/rules/far-cost.md): how much dearer
//! the household's basket is on a land square than in the town the square is
//! worked from, as a reading.
//!
//! On square `s`, worked from town `t`,
//!
//! ```text
//! c(s) = max(0, (cost of the household's basket at s) / (its cost in t) - 1)
//! ```
//!
//! - every good the square does not yield costs the town's price plus
//!   `freight_at(t) x dcatch(s) x weight`: it is carted out, or the household
//!   goes in for it;
//! - the land goods the square yields (the good of every land sector holding a
//!   share of it, and timber where woods stand on it) cost the town's price;
//! - each need is spread over the goods that serve it by the logit the
//!   households already use (`econ::service_mix_widths`), at those prices, so a
//!   wooded square warms and shelters itself from its own timber;
//! - the needs are weighed by the town's own budget shares by need, last year's.
//!
//! It is reckoned once a year, only while the switch is on, and nothing reads
//! it: no rule, no money and no record. The next piece (S4b) reads it in the
//! land's bid, the wild's and the month's hiring, as a hand on the square doing
//! `1/(1 + c)` of a hand's work.

use crate::content::Content;
use crate::mat::Mat;
use crate::params::Params;
use crate::state::State;

/// The far cost's state, empty while the switch is off.
#[derive(Clone, Debug, Default)]
pub struct FarState {
    /// (T, S): what each town's households spent on each need in the months of
    /// the year now running, at those months' prices.
    pub need_acc: Mat,
    /// (T, S): each town's budget shares by need over the last complete year,
    /// summing to one in every town (the island's where a town spent nothing).
    pub shares: Mat,
    /// (T, G): the town prices `c` was last reckoned at (last year's means).
    pub prices: Mat,
    /// (T, S): a unit of each need in each town at those prices, by the logit;
    /// infinite where no good serves the need.
    pub unit: Mat,
    /// (N): `c` on every land square worked from a town at the last year's
    /// turn; nothing on the sea and on land no town reaches.
    pub c: Vec<f64>,
    /// The year whose turn `c` was reckoned at.
    pub year: i64,
}

/// The month's spending by need, each town's, added to the year's (nothing
/// while the switch is off). Called from the households' month in
/// `econ::month_ledger`, once their quantities of each need are known: `q` is
/// (T, S), a head's quantity of each need, and `unit` (T, S) the month's price
/// of a unit of it by the logit.
pub fn note_month(st: &mut State, P: &Params, q: &Mat, unit: &Mat) {
    if !P.people.far_cost {
        return;
    }
    let (T, S) = (q.rows, q.cols);
    let fs = &mut st.far;
    if fs.need_acc.rows != T || fs.need_acc.cols != S {
        fs.need_acc = Mat::zeros(T, S);
    }
    for t in 0..T {
        if !st.town_active[t] || !(st.pop[t] > 0.0) {
            continue;
        }
        for s in 0..S {
            let v = q[(t, s)] * unit[(t, s)] * st.pop[t];
            if v.is_finite() && v > 0.0 {
                fs.need_acc[(t, s)] += v;
            }
        }
    }
}

/// The year's turn (nothing while the switch is off): last year's spending by
/// need becomes each town's budget shares, and `c` is reckoned on every land
/// square at `pbar`, the town prices of last year (with a new town's those
/// `towns::new_town_year` gave it). Called in `sim::yearly` once the land has
/// been shared out for the year.
pub fn year(st: &mut State, C: &Content, P: &Params, year: i64, pbar: &Mat) {
    if !P.people.far_cost {
        return;
    }
    let (T, S) = (st.T_max, C.S);
    let acc = std::mem::take(&mut st.far.need_acc);
    st.far.shares = shares_of(&acc, C, T, S);
    st.far.need_acc = Mat::zeros(T, S);
    st.far.prices = pbar.clone();
    st.far.unit = town_units(C, P, pbar);
    st.far.c = reckon(st, C, P);
    st.far.year = year;
}

/// Each town's budget shares by need from its spending; a town that spent
/// nothing takes the island's, and an island that spent nothing the content's
/// marginal shares.
fn shares_of(acc: &Mat, C: &Content, T: usize, S: usize) -> Mat {
    let mut island = vec![0.0; S];
    if acc.rows == T && acc.cols == S {
        for t in 0..T {
            for s in 0..S {
                island[s] += acc[(t, s)];
            }
        }
    }
    let tot: f64 = island.iter().sum();
    if !(tot > 0.0) {
        island = (0..S).map(|s| C.shares.get(s).copied().unwrap_or(0.0).max(0.0)).collect();
    }
    let tot: f64 = island.iter().sum::<f64>().max(1e-300);
    island.iter_mut().for_each(|v| *v /= tot);
    let mut out = Mat::zeros(T, S);
    for t in 0..T {
        let own: f64 = if acc.rows == T && acc.cols == S { (0..S).map(|s| acc[(t, s)]).sum() } else { 0.0 };
        for s in 0..S {
            out[(t, s)] = if own > 0.0 { acc[(t, s)] / own } else { island[s] };
        }
    }
    out
}

/// For each need, the goods that serve it and how much (`props`).
fn servers(C: &Content) -> Vec<Vec<(usize, f64)>> {
    (0..C.S).map(|s| (0..C.G).filter(|&g| C.props[(g, s)] > 0.0).map(|g| (g, C.props[(g, s)])).collect()).collect()
}

/// A unit of a need at the prices `price(g)`, by the households' logit
/// (`econ::service_mix_widths`, the same arithmetic): the share of the need on
/// each of its goods is written into `share` beside each good's price a unit of
/// the need, and the mean price a unit is returned. Infinite where no good
/// serves it at a finite price.
fn unit_of(serve: &[(usize, f64)], theta: f64, price: &dyn Fn(usize) -> f64, sv: &mut Vec<f64>, share: &mut Vec<f64>) -> f64 {
    sv.clear();
    share.clear();
    let mut smin = f64::INFINITY;
    for &(g, p) in serve {
        let v = price(g) / p;
        let v = if v.is_finite() { v } else { f64::INFINITY };
        sv.push(v);
        smin = smin.min(v);
    }
    if !smin.is_finite() {
        share.resize(serve.len(), 0.0);
        return f64::INFINITY;
    }
    let mut zsum = 0.0;
    for &v in sv.iter() {
        let z = if v.is_finite() { (-(v / smin - 1.0) / theta).exp() } else { 0.0 };
        share.push(z);
        zsum += z;
    }
    let mut u = 0.0;
    for k in 0..serve.len() {
        share[k] /= zsum;
        u += share[k] * if sv[k].is_finite() { sv[k] } else { 0.0 };
    }
    u
}

/// (T, S): a unit of each need in each town at its prices `pbar`.
fn town_units(C: &Content, P: &Params, pbar: &Mat) -> Mat {
    let widths = crate::tree::widths(C, P);
    let serve = servers(C);
    let (mut sv, mut sh) = (Vec::new(), Vec::new());
    let mut out = Mat::zeros(pbar.rows, C.S);
    for t in 0..pbar.rows {
        for s in 0..C.S {
            out[(t, s)] = unit_of(&serve[s], widths[s], &|g| pbar[(t, g)], &mut sv, &mut sh);
        }
    }
    out
}

/// The goods square `c` yields of itself, which its household has at the
/// town's price: the good of every land sector that holds a share of it (the
/// land rule sets a share under a hundredth to nothing), and timber where woods
/// stand on a hundredth of it or more (its woodland and wild shares times their
/// cover, `woods::cover`'s measure, at the land rule's own floor for a share).
pub fn yields(st: &State, C: &Content, c: usize) -> Vec<bool> {
    let mut y = vec![false; C.G];
    let NS = C.NS;
    if st.lam.cols <= c || st.lam.rows <= NS {
        return y;
    }
    for s in 0..NS {
        if st.lam[(s, c)] > 0.0 {
            y[C.sector_good[s]] = true;
        }
    }
    let woods = (st.lam[(st.forestry_sector, c)] + st.lam[(NS, c)]) * st.cover.get(c).copied().unwrap_or(0.0);
    if woods >= 0.01 {
        if let Some(&g) = C.good_index.get("timber") {
            y[g] = true;
        }
    }
    y
}

/// Whether `c` is reckoned on square `cell`: land, worked from a town, with a
/// finite path to it.
fn reckoned(st: &State, cell: usize) -> bool {
    st.world.land[cell] && st.catch[cell] >= 0 && st.dcatch[cell].is_finite()
}

/// `c` on every square, from `st.far`'s prices, units and shares (0 where it
/// is not reckoned). The yearly field the switch keeps, without keeping it.
pub fn reckon(st: &State, C: &Content, P: &Params) -> Vec<f64> {
    let widths = crate::tree::widths(C, P);
    let serve = servers(C);
    let (mut sv, mut sh) = (Vec::new(), Vec::new());
    (0..st.N).map(|cell| if reckoned(st, cell) { c_of(st, C, P, cell, &yields(st, C, cell), &widths, &serve, &mut sv, &mut sh) } else { 0.0 }).collect()
}

/// `c` on square `cell` as though it yielded the goods `y` (G) of itself: what
/// the tables ask of a square wooded or open. 0 where `c` is not reckoned.
pub fn at(st: &State, C: &Content, P: &Params, cell: usize, y: &[bool]) -> f64 {
    if !reckoned(st, cell) || st.far.unit.rows == 0 {
        return 0.0;
    }
    let (mut sv, mut sh) = (Vec::new(), Vec::new());
    c_of(st, C, P, cell, y, &crate::tree::widths(C, P), &servers(C), &mut sv, &mut sh)
}

#[allow(clippy::too_many_arguments)]
fn c_of(st: &State, C: &Content, P: &Params, cell: usize, y: &[bool], widths: &[f64], serve: &[Vec<(usize, f64)>], sv: &mut Vec<f64>, sh: &mut Vec<f64>) -> f64 {
    let (t, d) = (st.catch[cell] as usize, st.dcatch[cell]);
    let carry = crate::carriage::freight_at(st, P, t) * d;
    let price = |g: usize| st.far.prices[(t, g)] + if y[g] { 0.0 } else { carry * C.weight[g] };
    let (mut sum, mut w) = (0.0, 0.0);
    for s in 0..C.S {
        let ut = st.far.unit[(t, s)];
        let b = st.far.shares[(t, s)];
        if !(ut > 0.0 && ut.is_finite()) || !(b > 0.0) {
            continue;
        }
        let us = unit_of(&serve[s], widths[s], &price, sv, sh);
        if us.is_finite() {
            sum += b * us / ut;
            w += b;
        }
    }
    if w > 0.0 { (sum / w - 1.0).max(0.0) } else { 0.0 }
}

/// `c` on one square taken apart, before it is held at nothing: for each
/// good (G), the carting the household pays on what it buys of it at the
/// square (its share of each need there times the rise in its price), as a
/// share of the basket's cost in town; and, apart, the re-mix: what moving
/// each need's spending among its goods adds, valued at the town's prices (of
/// either sign: the square's own goods, turned to, may be dear ones in town).
/// The goods' parts and the re-mix sum to `c` wherever `c` is above nothing;
/// all nothing where `c` is not reckoned. `y` is what the square yields
/// (`yields`, or a square as the tables ask it, wooded or open).
pub fn parts(st: &State, C: &Content, P: &Params, cell: usize, y: &[bool]) -> (Vec<f64>, f64) {
    let mut out = vec![0.0; C.G];
    let mut remix = 0.0;
    if !reckoned(st, cell) || st.far.unit.rows == 0 {
        return (out, remix);
    }
    let widths = crate::tree::widths(C, P);
    let serve = servers(C);
    let (t, d) = (st.catch[cell] as usize, st.dcatch[cell]);
    let carry = crate::carriage::freight_at(st, P, t) * d;
    let price = |g: usize| st.far.prices[(t, g)] + if y[g] { 0.0 } else { carry * C.weight[g] };
    let town = |g: usize| st.far.prices[(t, g)];
    let (mut sv, mut sh, mut sv0, mut sh0) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut w = 0.0;
    for s in 0..C.S {
        let ut = st.far.unit[(t, s)];
        let b = st.far.shares[(t, s)];
        if !(ut > 0.0 && ut.is_finite()) || !(b > 0.0) {
            continue;
        }
        let us = unit_of(&serve[s], widths[s], &price, &mut sv, &mut sh);
        if !us.is_finite() {
            continue;
        }
        unit_of(&serve[s], widths[s], &town, &mut sv0, &mut sh0);
        w += b;
        for (k, &(g, _)) in serve[s].iter().enumerate() {
            // a good dear past any number at the town is bought by neither
            if !(sv[k].is_finite() && sv0[k].is_finite()) {
                continue;
            }
            out[g] += b * sh[k] * (sv[k] - sv0[k]) / ut;
            remix += b * (sh[k] - sh0[k]) * sv0[k] / ut;
        }
    }
    if w > 0.0 {
        out.iter_mut().for_each(|v| *v /= w);
        remix /= w;
    }
    (out, remix)
}
