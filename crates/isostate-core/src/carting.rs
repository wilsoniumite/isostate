//! Carting takes labour (`docs/rules/carting.md`).
//!
//! In the port every unit of weight moved costs money, and that money is paid to
//! the town's households as income, but nobody's time goes into it: the carters
//! are paid and do not exist. So a railway that cuts the cost of carriage by
//! three quarters moves money from one pocket to another and leaves output per
//! head where it was.
//!
//! With `carting.enabled` the month's carting bill of each town (its cells'
//! produce to market, its works' inputs and output, the trade it sends out) is
//! the wages of carters at the town's wage, and those hands are not there to be
//! hired by farms and works the month after. Nothing else changes: the money
//! still goes to households, who are now the carters. A better road, a canal or
//! a railway lowers the bill and gives the hands back.

use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::facts::Kind;
use crate::observer::annual;
use crate::params::Params;
use crate::sim::RunResult;
use crate::state::State;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CartingParams {
    /// Carters come out of each town's labour supply.
    pub enabled: bool,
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
    /// What each way of carrying costs, read from history (docs/rules/modes.md):
    /// a step by river, at sea and by canal, the harbour and the wharf at their
    /// ratios to the road wagon in 1830 (`transport::Carry::sourced`), in place
    /// of the port's river, sea and harbour and of `canals.cost` and
    /// `canals.wharf`. A switch of its own, apart from `enabled`. Off by
    /// `Default`, and then not written to a run's parameters; on in the
    /// game's rules since 11 December 2026.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sourced: bool,
}

impl crate::params::Rule for CartingParams {
    const SWITCH: Option<&'static str> = Some("enabled");
}

impl Default for CartingParams {
    /// Off: what the port runs with.
    fn default() -> CartingParams {
        CartingParams { enabled: false, labor: 1.0, max_share: 0.5, adjust: 0.25, sourced: false }
    }
}

impl CartingParams {
    /// The game's carting: carters out of each town's hands, and since 11
    /// December 2026 each way on water at history's cost (`sourced`).
    pub fn game() -> CartingParams {
        CartingParams { enabled: true, sourced: true, ..CartingParams::default() }
    }
}

/// What the ways on water cost (docs/rules/modes.md): history's under
/// `carting.sourced`; else the port's river, sea and harbour, with the canals'
/// own `canals.cost` and `canals.wharf`.
pub fn carry(P: &Params) -> crate::transport::Carry {
    if P.carting.sourced {
        return crate::transport::Carry::sourced();
    }
    port_carry(P)
}

/// The port's ways on water, with the canals' own `canals.cost` and
/// `canals.wharf`: what `carry` gives while `carting.sourced` is off, and what
/// a journey's time on the water is still weighed by when it is on
/// (`far::journey_paths`).
pub fn port_carry(P: &Params) -> crate::transport::Carry {
    crate::transport::Carry { canal: P.canals.cost, wharf: P.canals.wharf, ..crate::transport::CARRY }
}

/// The start of a month's labour market: last month's carting bill, at last
/// month's wage, is the carters the town needs; its carters move `adjust` of
/// the way there, and they leave the town's supply of hands. (A month's lag,
/// because the bill is only known once the month's goods have moved.)
pub fn take_carters(st: &mut State, C: &Content, P: &Params, supply: &mut [f64]) {
    if !P.carting.enabled {
        return;
    }
    let T = supply.len();
    if st.cart_bill.len() != T {
        st.cart_bill = vec![0.0; T];
    }
    // the lorry (docs/rules/lorry.md): once one is found, an hour of the carting's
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
            carters[t] = if k >= 1.0 { want } else { (st.carters[t] + k * (want - st.carters[t])).min(most) };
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
pub fn add_bill(st: &mut State, P: &Params, town: &[usize], paid: impl Iterator<Item = f64>) {
    if !P.carting.enabled {
        return;
    }
    for (&t, v) in town.iter().zip(paid) {
        st.cart_bill[t] += v;
    }
}

/// Add carting paid this month to one town's bill.
pub fn add_bill_town(st: &mut State, P: &Params, t: usize, paid: f64) {
    if P.carting.enabled {
        st.cart_bill[t] += paid;
    }
}

/// Carters are at work: count them in each town's employment, so the shares of
/// hands on the land and in industry are shares of everyone working.
pub fn count_carters(st: &State, P: &Params, employment: &mut [f64]) {
    if !P.carting.enabled {
        return;
    }
    for (e, c) in employment.iter_mut().zip(&st.carters) {
        *e += c;
    }
}

/// Facts for the sweep's table, under "Work and wages".
///
/// Two of them measure the standard of living in units that do not depend on a
/// run's own 1750 prices, so that runs whose 1750 differs (carting on and off)
/// can be set side by side: `baskets_per_head_Y`, the households' monthly budget
/// for goods over the cost of the subsistence basket, averaged over people; and
/// `goods_per_head_Y`, everything made in a month at the content's base prices,
/// per head (gross: iron is counted and so are the tools made of it).
pub fn facts(r: &RunResult) -> Vec<(String, Kind, f64)> {
    let (st, C, rec, P) = (&r.state, &r.content, &r.rec, &r.params);
    let y0 = C.start_year;
    let y1 = y0 + rec.n_years as i64 - 1;
    let series = |name: &str| st.series.index.get(name).map_or(&[][..], |&k| &st.series.data[k][..]);
    let at = |name: &str, y: i64| annual(series(name), y0, y);
    let marks = crate::facts::marks(y0, y1);
    let mut out: Vec<(String, Kind, f64)> = Vec::new();
    let T = rec.T;
    for &y in &marks {
        let k = (y - y0) as usize;
        let (mut num, mut den) = (0.0, 0.0);
        for t in 0..T {
            if rec.town_active[k * T + t] > 0 {
                num += rec.town_y[k * T + t] as f64 * rec.town_pop[k * T + t] as f64;
                den += rec.town_pop[k * T + t] as f64;
            }
        }
        out.push((format!("baskets_per_head_{y}"), Kind::Real, if den > 0.0 { num / den } else { f64::NAN }));
    }
    for &y in &marks {
        let goods: f64 = (0..C.G).map(|g| at(&format!("out_{}", C.good_name[g]), y) * C.base_price[g]).sum();
        out.push((format!("goods_per_head_{y}"), Kind::Real, goods / at("pop", y)));
    }
    // the carting bill over output, and carters over all hands
    let warm = P.warmup_years.max(0) as usize;
    // all hands: the hands counted by age (who works), or with the game's people
    // off, which keeps no count, an old country's share of the people (`who_works::hands`)
    let counted = st.series.index.contains_key("work_hands");
    let old = crate::who_works::old_country(P);
    let all_hands = |y: i64| if counted { at("work_hands", y) } else { old * at("pop", y) };
    for &y in &marks {
        let (bill, hands) = match st.cart_years.get(warm + (y - y0) as usize) {
            Some(&(bill, carters)) => (bill / (12.0 * at("gdp_nom", y)), carters / 12.0 / all_hands(y)),
            None => (f64::NAN, f64::NAN),
        };
        out.push((format!("carting_share_of_output_{y}"), Kind::Share, bill));
        out.push((format!("carters_share_of_hands_{y}"), Kind::Share, hands));
    }
    out
}
