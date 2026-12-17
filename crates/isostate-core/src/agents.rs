//! Works bid for labour. Sellers choose routes from the prices the post
//! brought them. Buyers decide how much they can sell.

use crate::mat::Mat;
use crate::params::Params;
use isostate_globe::m;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AgentParams {
    /// Merchants divide exportable stock by the marginal return to each route.
    pub trade: bool,
    /// Works bid for labour with a falling marginal return to operating capacity.
    pub works: bool,
}

impl crate::params::Rule for AgentParams {}

pub(crate) fn check(p: &Params) -> Result<(), &'static str> {
    if p.agents.trade {
        if p.trade.routes || p.trade.local_first {
            return Err("agents.trade replaces the route calculation and requires trade.routes and trade.local_first off");
        }
        if !(0.0..=1.0).contains(&p.trade_cap) || !p.trade_k.is_finite() || p.trade_k < 0.0 {
            return Err("agents.trade needs trade_cap between zero and one and nonnegative trade_k");
        }
    }
    if p.agents.works && (!p.util_band.is_finite() || p.util_band <= 0.0 || !p.util_target_margin.is_finite() || p.util_target_margin >= 1.0) {
        return Err("agents.works needs a positive util_band and util_target_margin below one");
    }
    Ok(())
}

/// Fraction to operate and derivative with respect to the log wage.
/// At the target margin the plant runs at half capacity. Matching the
/// old slope there fixes the elasticity, leaving the tails different.
pub(crate) fn plant(p: &Params, revenue: f64, materials: f64, labour: f64, wage: f64) -> (f64, f64) {
    let value = revenue * (1.0 - p.util_target_margin);
    if value <= 0.0 {
        return (0.0, 0.0);
    }
    let cost = materials + labour * wage;
    if cost <= 0.0 {
        return (1.0, 0.0);
    }
    let e = (1.0 - p.util_target_margin) / (4.0 * p.util_band);
    let r = if e == 1.0 {
        value / cost
    } else if value == 1.0 {
        m::powf(cost, -e)
    } else {
        m::powf(value / cost, e)
    };
    let q = r - 0.5;
    if q <= 0.0 || q >= 1.0 {
        (q.clamp(0.0, 1.0), 0.0)
    } else {
        (q, -r * e * labour * wage / cost)
    }
}

struct Route {
    index: usize,
    value: f64,
    cost: f64,
}

impl Route {
    /// Fraction of the source's stock. The first unit earns the quoted
    /// destination price. Each further unit earns a little less.
    fn share(&self, price: f64, response: f64, cap: f64) -> f64 {
        (response * (self.value / (self.cost + price) - 1.0)).clamp(0.0, cap)
    }
}

/// A common opportunity price for all routes out of one town for one good.
/// Above the highest margin no route pays. Settle on the feasible side.
fn clear(routes: &[Route], response: f64, cap: f64) -> f64 {
    let fits = |price| routes.iter().map(|r| r.share(price, response, cap)).sum::<f64>() <= cap;
    if fits(0.0) {
        return 0.0;
    }
    // Same upper bound and rounding as the study. Fall back to the
    // highest margin if cancellation left the proposed bound too low.
    let equal = cap / routes.len() as f64;
    let mut hi = routes.iter().map(|r| r.value / (1.0 + equal / response) - r.cost).fold(0.0, f64::max) * (1.0 + 1e-10);
    if !fits(hi) {
        hi = routes.iter().map(|r| r.value).fold(0.0, f64::max);
    }
    let mut lo = 0.0;
    for _ in 0..44 {
        let mid = 0.5 * (hi + lo);
        if fits(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    hi
}

/// Fill only the profitable lanes of the zeroed trade plan. The usual
/// stock cap, freight payment and settlement follow in econ.rs.
pub(crate) fn shipments(
    p: &Params, active: &[usize], goods: &[usize], prices: &Mat, stock: &Mat, tau: &[f64], want: &mut [f64],
    destination: impl Fn(usize, usize, usize) -> Option<f64>,
) {
    let (cap, response) = (p.trade_cap, p.trade_k);
    if cap <= 0.0 || response <= 0.0 {
        return;
    }
    let mut routes = Vec::with_capacity(active.len());
    for (i, &src) in active.iter().enumerate() {
        for &g in goods {
            let available = stock[(src, g)];
            if available <= 0.0 {
                continue;
            }
            routes.clear();
            for (j, &dst) in active.iter().enumerate() {
                let index = (i * active.len() + j) * prices.cols + g;
                let cost = prices[(src, g)] + tau[index];
                let Some(value) = destination(src, dst, g) else { continue };
                if i != j && value > cost {
                    routes.push(Route { index, value, cost });
                }
            }
            let price = clear(&routes, response, cap);
            for route in &routes {
                want[route.index] = available * route.share(price, response, cap);
            }
        }
    }
}

/// The exporting merchant's offer is not an order from the buyer.
/// The town first makes room for local production, then buys enough
/// to meet another month's requests and restore its normal stock.
/// Offers from several towns compete for that same order.
///
/// The buyer knows its own demand. Refusals leave goods at the source
/// and cannot be used to revise the seller's plan in the same month.
#[allow(clippy::too_many_arguments)]
pub(crate) fn accept_imports(
    p: &Params, c: &crate::content::Content, active: &[usize], goods: &[usize],
    stock: &Mat, asked: &Mat, outflow: &Mat, qty: &mut [f64],
) {
    let n = active.len();
    let mut offered = Mat::zeros(n, c.G);
    for i in 0..n {
        for j in 0..n {
            let base = (i * n + j) * c.G;
            for &g in goods {
                offered[(j, g)] += qty[base + g];
            }
        }
    }
    for (j, &dst) in active.iter().enumerate() {
        for &g in goods {
            let q = &mut offered[(j, g)];
            if *q > 0. {
                let sales = asked[(dst, g)].max(outflow[(dst, g)]);
                let reserve = crate::tree::stock_target(c, p, g, sales).unwrap_or(0.);
                let room = (sales + reserve - stock[(dst, g)]).max(0.);
                *q = (room / *q).min(1.);
            }
        }
    }
    for i in 0..n {
        for j in 0..n {
            let base = (i * n + j) * c.G;
            for &g in goods {
                qty[base + g] *= offered[(j, g)];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{default_params, rulebook::rulebook, params::set_field};

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-8, "{a} vs {b}");
    }

    #[test]
    fn both_decisions_are_part_of_the_game_and_exclude_competing_routes() {
        let p = default_params();
        assert!(p.agents.trade && p.agents.works);
        let book = rulebook(&p);
        for field in ["agents.trade", "agents.works"] {
            assert!(book.iter().any(|e| e.name == field && e.value == true));
            assert!(crate::edits::fixed_by_game(field));
        }
        assert_eq!(Params::from_json_str(&serde_json::to_string(&p).unwrap()).unwrap(), p);
        let mut both = p;
        for other in ["trade.routes", "trade.local_first"] {
            assert!(set_field(&both, other, &true.into()).unwrap().check().unwrap_err().contains("agents.trade"));
        }
        both.util_band = 0.0;
        assert!(both.check().unwrap_err().contains("agents.works"));
    }

    #[test]
    fn offers_from_two_towns_share_one_order_at_the_destination() {
        let p = default_params();
        let c = crate::tree::content(&p, crate::default_content()).unwrap();
        let (s, g) = (c.gi("services"), c.gi("grain"));
        let mut stock = Mat::zeros(4, c.G);
        let mut asked = stock.clone();
        let mut outflow = stock.clone();
        stock[(3, s)] = 1.;
        asked[(3, s)] = 4.;
        outflow[(3, g)] = 5.;
        // The middle town is inactive. The other two offer twice the
        // services town 3 can still sell after its own production.
        let mut x = vec![0.; 9 * c.G];
        x[2 * c.G + s] = 4.;
        x[5 * c.G + s] = 2.;
        x[2 * c.G + g] = 1.;
        x[c.G + g] = 1.;
        accept_imports(&p, &c, &[0, 2, 3], &[g, s], &stock, &asked, &outflow, &mut x);
        near(x[2 * c.G + s], 2.);
        near(x[5 * c.G + s], 1.);
        near(x[2 * c.G + g], 1.);
        near(x[c.G + g], 0.);
    }

    #[test]
    fn matched_wage_bid_has_the_right_slope_and_bounds() {
        let p = default_params();
        let bid = |w| plant(&p, 1.0, 0.37, 0.6, w);
        let (q, slope) = bid(1.0);
        near(q, 0.5);
        near(slope, -0.6 / (4.0 * p.util_band));
        near(slope, (bid(1.000001).0 - bid(0.999999).0) / 2e-6);
        assert_eq!(bid(0.01), (1.0, 0.0));
        assert_eq!(bid(100.0), (0.0, 0.0));
        assert_eq!(plant(&p, -1.0, 0.0, 0.0, 1.0), (0.0, 0.0));
        assert_eq!(plant(&p, 1.0, 0.0, 0.0, 1.0), (1.0, 0.0));
    }

    #[test]
    fn destinations_compete_for_one_stock_after_freight() {
        let p = default_params();
        let mut prices = Mat::zeros(5, 2);
        let mut stock = Mat::zeros(5, 2);
        for (t, price) in [1.0, 1.1, 200.0, 3.0, 3.25].into_iter().enumerate() {
            prices.row_mut(t).fill(price);
        }
        stock.row_mut(0).fill(100.0);
        let mut want = vec![0.0; 32];
        // Town 2 is inactive and good 0 is local. Town 1 cannot cover freight.
        shipments(&p, &[0, 1, 3, 4], &[1], &prices, &stock, &[0.2; 32], &mut want, |_, t, g| Some(prices[(t, g)]));
        near(want[5], 12.0);
        near(want[7], 18.0);
        near(want.iter().sum(), 30.0);
        assert!(want.iter().sum::<f64>() <= 30.0);
        prices[(3, 1)] = 1.32;
        prices[(4, 1)] = 1.2;
        want.fill(0.0);
        shipments(&p, &[0, 1, 3, 4], &[1], &prices, &stock, &[0.2; 32], &mut want, |_, t, g| Some(prices[(t, g)]));
        near(want[5], 6.0);
        near(want.iter().sum(), 6.0);
        // A letter comes from town 4 alone. Town 3's profitable
        // current bid is invisible. Town 4's old price still draws stock.
        want.fill(0.0);
        shipments(&p, &[0, 1, 3, 4], &[1], &prices, &stock, &[0.2; 32], &mut want, |_, t, _| (t == 4).then_some(1.32));
        near(want[5], 0.0);
        near(want[7], 6.0);
        near(want.iter().sum(), 6.0);
    }
}
