//! What households spent, need by need, and a chained price index.
//! `docs/rules/engel.md` is the longer account.
//!
//! What a household buys is the one rule's (`wants.rs`, docs/rules/wants.md):
//! a smaller share for food as people grow richer comes from food's end and
//! from the floors bought first, whatever the year. Engel's curve here is only
//! read: the hands' budget shares by need and their real income, the two axes
//! of the curve.
//!
//! With the 1750 basket the cost of living is weighed by firewood and homespun
//! for 150 years, so the observer also keeps a chained index: one Fisher link a
//! year on what households and owners actually bought, and the real wage on it,
//! beside the old fixed-basket series.

use crate::content::Content;
use crate::mat::Mat;
use crate::observer::Series;
use crate::state::State;
use crate::util::{pairwise_sum, sum_in_order};

/// A Fisher price index from (p0, q0) to (p1, q1): the geometric mean of the
/// index on the old basket and the index on the new one. 1 if nothing was bought.
/// Its sums are over the goods in their order (`Content::sum_goods`).
pub fn fisher(p0: &[f64], q0: &[f64], p1: &[f64], q1: &[f64]) -> f64 {
    let n = p0.len();
    let sum = |f: &dyn Fn(usize) -> f64| sum_in_order(n, f);
    let old = sum(&|g| p1[g] * q0[g]) / sum(&|g| p0[g] * q0[g]);
    let new = sum(&|g| p1[g] * q1[g]) / sum(&|g| p0[g] * q1[g]);
    match (old.is_finite() && old > 0.0, new.is_finite() && new > 0.0) {
        (true, true) => (old * new).sqrt(),
        (true, false) => old,
        (false, true) => new,
        (false, false) => 1.0,
    }
}

/// What is kept between months. Only the year and the kitchens'
/// cupboards feed back into the simulation.
#[derive(Clone, Debug, Default)]
pub struct EngelState {
    pub meals: crate::preview_meals::Meals,
    /// The year whose months are running, kept by `sim::end_year` whatever the
    /// switches: the pace of building reads it.
    pub year_now: i64,
    /// (S): what households spent on each need last month, all towns together.
    pub need_spend: Vec<f64>,
    /// Households' goods budget over the cost of their subsistence last month, all towns together.
    pub real_income: f64,
    /// The chained index at the end of the last complete year (the 1750 base = 1).
    pub chain: f64,
    /// (G): the prices and the monthly purchases the next link starts from: the
    /// last complete year's means, or before 1751 the fixed basket's own base.
    pub base_p: Vec<f64>,
    pub base_q: Vec<f64>,
    /// (G): this year's prices and purchases, summed month by month.
    pub acc_p: Vec<f64>,
    pub acc_q: Vec<f64>,
    pub months: usize,
}

/// Called from `econ::step_month` once the month's sales are known and before
/// prices move: what the hands paid for each need (`spend`, towns by needs), and
/// their real income, their goods budget a head (`pc`) over the cost of the
/// bare living (`subcost`), weighed by their heads.
pub fn note_month(st: &mut State, spend: &Mat, pc: &[f64], subcost: &[f64], heads: &[f64]) {
    let (T, S) = (spend.rows, spend.cols);
    let mut need = vec![0.0; S];
    let (mut budget, mut floor) = (0.0, 0.0);
    for t in 0..T {
        if !st.town_active[t] {
            continue;
        }
        budget += pc[t] * heads[t];
        floor += subcost[t] * heads[t];
        for s in 0..S {
            need[s] += spend[(t, s)];
        }
    }
    st.engel.need_spend = need;
    st.engel.real_income = if floor > 0.0 { budget / floor } else { f64::NAN };
}

/// The mechanism's series, added after the plain ones so those keep their places.
pub fn add_series(reg: &mut Series, C: &Content, n_months: usize) {
    reg.add("cpi_chained", "Cost of living, chained", "prices", "1750 = 1", n_months);
    reg.add("real_wage_chained", "Real wage, chained", "people", "1750 = 1", n_months);
    reg.add("real_income", "Household budget over subsistence", "people", "subsistence = 1", n_months);
    for (s, name) in C.service_name.iter().enumerate() {
        reg.add(&format!("budget_{name}"), &C.service_label[s], "budget", "share", n_months);
    }
}

/// Called from `observer::record_month`: the chained index and the real wage on
/// it, the households' real income and their budget shares by need.
///
/// The chain has one link a year. A month is read against the last complete
/// year (its mean prices and mean monthly purchases), so its value is known at
/// once; when the year's twelfth month is in, the year's own means close the
/// link and become the base of the next.
pub fn record_month(st: &mut State, C: &Content, s: &mut Series, t: usize, wage: f64, P_nat: &[f64]) {
    let (T, G) = (st.T_max, C.G);
    let ms = &st.month_stats;
    let mut bought = vec![0.0; G];
    for i in 0..T {
        for g in 0..G {
            bought[g] += ms.hh_got[(i, g)] + ms.lord_got[(i, g)];
        }
    }
    let e = &mut st.engel;
    if e.base_p.is_empty() {
        // the first link starts where the fixed basket does: the last month of the warm-up
        e.chain = 1.0;
        e.base_p = st.cpi_base_prices.clone();
        e.base_q = st.cpi_basket.clone();
        e.acc_p = vec![0.0; G];
        e.acc_q = vec![0.0; G];
        e.months = 0;
    }
    let cpi = e.chain * fisher(&e.base_p, &e.base_q, P_nat, &bought);
    s.set("cpi_chained", t, cpi);
    s.set("real_wage_chained", t, wage / cpi.max(1e-9) / st.wage_base);
    s.set("real_income", t, e.real_income);
    let spent = pairwise_sum(&e.need_spend);
    for (k, name) in C.service_name.iter().enumerate() {
        let v = e.need_spend.get(k).copied().unwrap_or(0.0);
        s.set(&format!("budget_{name}"), t, if spent > 1e-9 { v / spent } else { f64::NAN });
    }
    for g in 0..G {
        e.acc_p[g] += P_nat[g];
        e.acc_q[g] += bought[g];
    }
    e.months += 1;
    if e.months == 12 {
        let p: Vec<f64> = e.acc_p.iter().map(|v| v / 12.0).collect();
        let q: Vec<f64> = e.acc_q.iter().map(|v| v / 12.0).collect();
        e.chain *= fisher(&e.base_p, &e.base_q, &p, &q);
        e.base_p = p;
        e.base_q = q;
        e.acc_p.iter_mut().for_each(|v| *v = 0.0);
        e.acc_q.iter_mut().for_each(|v| *v = 0.0);
        e.months = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fisher_index_of_doubled_prices_is_two() {
        let (p0, q0) = ([1.0, 4.0, 0.5], [10.0, 2.0, 0.0]);
        let p1: Vec<f64> = p0.iter().map(|p| 2.0 * p).collect();
        assert!((fisher(&p0, &q0, &p1, &[3.0, 9.0, 1.0]) - 2.0).abs() < 1e-12);
        // with one basket it is the fixed-basket index
        let p2 = [1.5, 4.0, 0.5];
        assert!((fisher(&p0, &q0, &p2, &q0) - 23.0 / 18.0).abs() < 1e-12);
        // a buyer who moves away from what grew dear is hurt less than the old basket says
        let moved = fisher(&p0, &q0, &p2, &[4.0, 3.5, 0.0]);
        assert!(moved < 23.0 / 18.0 && moved > 1.0);
        assert_eq!(fisher(&p0, &[0.0; 3], &p1, &[0.0; 3]), 1.0);
    }
}
