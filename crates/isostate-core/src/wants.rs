//! The households' choice over the needs: the linear expenditure system, with
//! Engel's lean where it acts, and with a need bent toward an end where one is
//! given (the five kitchens' drink and the landlords' ends).
//! Also what the kitchens' meals moved between food and drink.
//! docs/rules/engel.md tells the rule.

use isostate_globe::m;

use crate::engel::EngelParams;
use crate::content::Content;
use crate::mat::Mat;
use crate::util::pairwise_sum_by;

/// What the five kitchens' households ate, and what their meals moved from
/// drink to food. The goods have been paid for. Only their use and the
/// division of expenditure by need change. Landlords keep their own purchases.
pub struct Meals {
    pub(crate) eaten: Vec<f64>,
    pub(crate) table: usize,
    pub(crate) moved_cost: Vec<f64>,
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

fn grain_and_beer(C: &Content, s: usize) -> bool {
    C.subsistence[s] == 0.0 && C.servers[s].len() == 2
        && C.servers[s].iter().all(|&(g, _)| matches!(C.good_name[g].as_str(), "grain" | "beer"))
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
