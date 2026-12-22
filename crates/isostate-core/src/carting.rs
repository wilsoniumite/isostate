//! Carting takes labour (`docs/rules/carting.md`).
//!
//! In the port every unit of weight moved costs money, and that money is paid to
//! the town's households as income, but nobody's time goes into it: the carters
//! are paid and do not exist. So a railway that cuts the cost of carriage by
//! three quarters moves money from one pocket to another and leaves output per
//! head where it was.
//!
//! Here the month's carting bill of each town (its cells'
//! produce to market, its works' inputs and output, the trade it sends out) is
//! the wages of carters at the town's wage, and those hands are not there to be
//! hired by farms and works the month after. Nothing else changes: the money
//! still goes to households, who are now the carters. A better road, a canal or
//! a railway lowers the bill and gives the hands back.

use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::params::Params;
use crate::state::State;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CartingParams {
    /// The share of the carting bill that is carters' wages. 1 makes every penny
    /// of it a man's time; 0 measures the bill and changes nothing.
    pub labor: f64,
    /// At most this share of a town's hands can be on the road.
    pub max_share: f64,
    /// How far a town's carters move in a month toward the number last month's
    /// bill would pay: carters are taken on and laid off part of the way, as the
    /// farms' and the works' hands are (`labor_adjust_ex`, `labor_adjust_firm`).
    /// 1 is all the way at once, which sets a town with a heavy bill swinging:
    /// many carters, few hands for the rest, the wage doubles, the bill buys half
    /// the carters, the wage halves, and so on month about (docs/rules/carting.md,
    /// "The wage that flipped").
    pub adjust: f64,
}

impl crate::params::Rule for CartingParams {}

impl Default for CartingParams {
    /// The game's.
    fn default() -> CartingParams {
        CartingParams { labor: 1.0, max_share: 0.5, adjust: 0.25 }
    }
}

impl CartingParams {
    /// The game's carting: carters out of each town's hands, and since 11
    /// December 2026 each way on water at history's cost.
    pub fn game() -> CartingParams {
        CartingParams::default()
    }
}

/// What the ways on water cost (docs/rules/modes.md): history's, read from
/// the road wagon's ratios in 1830.
pub fn carry(_P: &Params) -> crate::transport::Carry {
    crate::transport::Carry::sourced()
}

/// The port's ways on water, with the canals' own `canals.cost` and
/// `canals.wharf`: what a journey's time on the water is still weighed by
/// (`far::journey_paths`).
pub fn port_carry(P: &Params) -> crate::transport::Carry {
    crate::transport::Carry { canal: P.canals.cost, wharf: P.canals.wharf, ..crate::transport::CARRY }
}

/// The start of a month's labour market: last month's carting bill, at last
/// month's wage, is the carters the town needs; its carters move `adjust` of
/// the way there, and they leave the town's supply of hands. (A month's lag,
/// because the bill is only known once the month's goods have moved.)
pub fn take_carters(st: &mut State, C: &Content, P: &Params, supply: &mut [f64]) {
    let T = supply.len();
    if st.cart_bill.len() != T {
        st.cart_bill = vec![0.0; T];
    }
    // the lorry (docs/rules/tasks.md, "The lorry"): once one is found, an hour of the carting's
    // work takes `cart_hands` hands and costs `cart_hands * wage + cart_cost`, and the
    // bill pays for the work at that cost; until then every penny is a carter's
    let lorries = crate::tasks::cart_hiring(st, C, P);
    // the first month of all starts with the carters its bill pays for
    let k = if st.carters.len() == T { P.carting.adjust.clamp(0.0, 1.0) } else { 1.0 };
    let mut carters = vec![0.0; T];
    for t in 0..T {
        if st.town_active[t] && st.wage[t] > 0.0 {
            let most = P.carting.max_share * supply[t];
            let want = if lorries {
                let (h, m) = (st.tasks.cart_hands[t], st.tasks.cart_cost[t]);
                let work = P.carting.labor * st.cart_bill[t] / (h * st.wage[t] + m);
                st.tasks.cart_work[t] = work;
                (work * h).min(most)
            } else {
                (P.carting.labor * st.cart_bill[t] / st.wage[t]).min(most)
            };
            #[cfg(feature = "caps-count")]
            {
                let bill = P.carting.labor * st.cart_bill[t];
                let raw = if lorries { st.tasks.cart_work[t] * st.tasks.cart_hands[t] } else { bill / st.wage[t] };
                crate::caps!(CarterCap, t, supply[t], raw, raw.min(most));
            }
            carters[t] = if k >= 1.0 { want } else { (st.carters[t] + k * (want - st.carters[t])).min(most) };
            crate::caps!(CarterPace, t, carters[t], want, carters[t]);
            supply[t] -= carters[t];
        }
    }
    // the year's totals, for the facts
    if st.cart_months % 12 == 0 {
        st.cart_years.push((0.0, 0.0));
    }
    st.cart_months += 1;
    let year = st.cart_years.last_mut().expect("pushed above");
    year.0 += st.cart_bill.iter().sum::<f64>();
    year.1 += carters.iter().sum::<f64>();
    st.carters = carters;
    st.cart_bill.iter_mut().for_each(|v| *v = 0.0);
}

/// Add carting paid this month to the bill of each payer's town.
pub fn add_bill(st: &mut State, _P: &Params, town: &[usize], paid: impl Iterator<Item = f64>) {
    for (&t, v) in town.iter().zip(paid) {
        st.cart_bill[t] += v;
    }
}

/// Add carting paid this month to one town's bill.
pub fn add_bill_town(st: &mut State, _P: &Params, t: usize, paid: f64) {
    st.cart_bill[t] += paid;
}

/// Carters are at work: count them in each town's employment, so the shares of
/// hands on the land and in industry are shares of everyone working.
pub fn count_carters(st: &State, _P: &Params, employment: &mut [f64]) {
    for (e, c) in employment.iter_mut().zip(&st.carters) {
        *e += c;
    }
}

