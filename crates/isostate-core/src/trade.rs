//! Merchants who keep their routes (see docs/rules/trade.md).
//!
//! Each month the trade between towns (`econ::step_month`) sends from a
//! cheaper town to a dearer one a share of the cheaper town's stock in
//! proportion to the gap left once the carriage is paid, as a share of the
//! dearer price (`trade_k`, 0.6; at most half the price counted), and never
//! more than `trade_cap` (three tenths) of the stock in all. The share is
//! reckoned afresh each month from that month's gap and nothing else, so a
//! trade that is to go on month after month needs a gap that goes on: the
//! gap is what moves the goods. Where the dearer town wants a steady flow,
//! its prices and the cheaper town's settle a gap apart that carries it, in
//! proportion to that flow over the cheaper town's stock and to the dearer
//! price, however small the carriage: on the game's islands half of all the
//! months in which two towns' prices stood apart by more than 1.1 times the
//! carriage were of this kind, at about twice the carriage on the median.
//!
//! With `routes` on, the merchants remember. A route is a pair of towns and a
//! good, and what it sent last month, as a share of the sender's stock, is
//! kept. Each month the route adds to that share what the old rule would send
//! on the month's gap, and where the gap no longer pays the carriage it takes
//! off as much in the same reckoning; the share is never below nothing nor
//! above `trade_cap`. The month's want on the route is the old rule's share
//! and the route's together, and the cap on the stock is laid on it as
//! before. So a flow that pays goes on and grows until the gap is down to the
//! carriage, and stops only when it no longer pays: the gap no longer has to
//! stay open to move the goods (docs/rules/trade.md).
//!
//! And the cheaper town's makers hear the dearer towns. Where the routes out
//! of a town want more than the cap lets its stock send, the part of the
//! month's want that the gaps asked for (the old rule's share, not the routes'
//! memory) and the cap turned away is counted, in the cheaper town's flow
//! term, among what was asked of its market: the merchants' orders. Its price
//! rises, its makers make more, and its stock can send more. Only the gaps'
//! part counts, so that a route standing at a gap already down to the carriage
//! asks for nothing more (with the memory counted too, the first build asked
//! for ever and two runs of sixteen inflated until their money check failed).
//!
//! Separately, `local_first` redirects planned shipments to towns that
//! would end the month short, from buyers that would have more than a
//! month on hand. It keeps no state. The same shipments determine what
//! moves and what each merchant pays.

use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::mat::Mat;
use crate::params::Params;
use crate::state::State;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TradeParams {
    /// Merchants keep a route that pays and grow it until the gap is down to
    /// the carriage.
    pub routes: bool,
    /// Redirect deliveries above a month's local requests to other towns
    /// short of that much. Only for goods the merchants keep.
    #[serde(skip_serializing_if = "crate::params::is_default")]
    pub local_first: bool,
}

impl Default for TradeParams {
    /// Off.
    fn default() -> TradeParams {
        TradeParams { routes: false, local_first: false }
    }
}

impl crate::params::Rule for TradeParams {
    const SWITCH: Option<&'static str> = Some("routes");
}

impl TradeParams {
    /// The game's: off, until its sweep is weighed (docs/rules/trade.md).
    pub fn game() -> TradeParams {
        TradeParams::default()
    }
}

/// The routes' shares, laid out for the month's trade: one number a pair of
/// towns (by their numbers, `T_max` of each) and a good. Taken out of the
/// state for the month and put back by [`put_back`], so that the trade can
/// read the prices while it writes the routes. Empty while the rule is off.
pub fn take(st: &mut State, P: &Params, G: usize) -> Vec<f64> {
    if !P.trade.routes {
        return Vec::new();
    }
    let n = st.T_max * st.T_max * G;
    let mut r = std::mem::take(&mut st.trade_routes);
    if r.len() != n {
        r = vec![0.0; n];
    }
    r
}

/// The routes, back into the state after the month's trade.
pub fn put_back(st: &mut State, routes: Vec<f64>) {
    st.trade_routes = routes;
}

/// The route from town `ti` to town `tj` in good `g`: moved by the month's
/// `rel`, the gap left once the carriage is paid over the dearer price (below
/// nothing where the prices are closer than the carriage), and what it sends
/// this month as a share of the sender's stock, beside the old rule's share.
/// Nothing while the rule is off (`routes` empty).
#[allow(clippy::too_many_arguments)]
pub fn route(routes: &mut [f64], P: &Params, T_max: usize, G: usize, ti: usize, tj: usize, g: usize, rel: f64) -> f64 {
    if routes.is_empty() {
        return 0.0;
    }
    let k = (ti * T_max + tj) * G + g;
    let r = (routes[k] + rel.clamp(-0.5, 0.5) * P.trade_k).clamp(0.0, P.trade_cap);
    routes[k] = r;
    r
}

/// One town, one good. Only the part of its incoming deliveries
/// above a month's local demand can be sent elsewhere.
#[derive(Default)]
struct Market {
    imports: f64,
    exports: f64,
    short: f64,
    return_share: f64,
    available: f64,
    diverted: f64,
    wanted: f64,
    offered: f64,
}

/// A positive route in the original plan, with the part the seller's
/// cap turned down. A change stays between zero and the original want.
struct Shipment {
    from: usize,
    to: usize,
    sent: f64,
    unfilled: f64,
    offer: f64,
    extra: f64,
}

fn share(available: f64, total: f64) -> f64 {
    if total > available { available / total } else { 1.0 }
}

/// Start from projected closing stocks, after the usual shipments.
/// Redirect only existing deliveries. Keep the seller's own shortfall
/// at home if it remains after the other towns have offered their spare.
fn redirect(markets: &mut [Market], shipments: &mut [Shipment], stock_and_ask: impl Fn(usize) -> (f64, f64)) {
    for s in shipments.iter() {
        markets[s.from].exports += s.sent;
        markets[s.to].imports += s.sent;
    }
    let mut short = 0;
    for (i, m) in markets.iter_mut().enumerate() {
        let (stock, asked) = stock_and_ask(i);
        let closing = stock + (m.imports - m.exports);
        if closing < asked {
            m.short = asked - closing;
            short += 1;
        } else if m.imports > 0.0 {
            m.return_share = share(closing - asked, m.imports);
        }
    }
    if short == 0 {
        return;
    }
    for s in shipments.iter() {
        markets[s.from].available += s.sent * markets[s.to].return_share;
    }

    // Each seller divides the movable part among its unfilled orders.
    // The buyers accept no more than they lack, across all sellers at
    // once. Repeat only if a buyer turned some away. Each such round
    // takes at least one buyer out, so no tolerance or tuning is needed.
    for _ in 0..short {
        for m in markets.iter_mut() {
            m.wanted = 0.0;
            m.offered = 0.0;
        }
        for s in shipments.iter() {
            if markets[s.to].short > 0.0 {
                markets[s.from].wanted += (s.unfilled - s.extra).max(0.0);
            }
        }
        for s in shipments.iter_mut() {
            let from = &markets[s.from];
            s.offer = if markets[s.to].short > 0.0 {
                (s.unfilled - s.extra).max(0.0) * share((from.available - from.diverted).max(0.0), from.wanted)
            } else {
                0.0
            };
            markets[s.to].offered += s.offer;
        }
        for s in shipments.iter_mut() {
            let to = &markets[s.to];
            let accepted = s.offer * share(to.short, to.offered);
            markets[s.from].diverted += accepted;
            s.extra += accepted;
        }
        let mut retry = false;
        for m in markets.iter_mut() {
            retry |= m.offered > m.short;
            m.short = (m.short - m.offered).max(0.0);
        }
        if !retry {
            break;
        }
    }
    for s in shipments {
        let from = &markets[s.from];
        let to = &markets[s.to];
        if s.extra > 0.0 {
            s.sent += s.extra;
        } else if from.available > 0.0 && to.return_share > 0.0 {
            // What was diverted, plus only what is still short at home.
            let fraction = ((from.diverted + from.short) / from.available).min(1.0);
            s.sent -= s.sent * to.return_share * fraction;
        }
    }
}

/// Apply the ordinary seller caps in exactly the usual way. For goods
/// the merchants store, see if the resulting plan leaves a town short.
/// Work one good at a time and keep only positive routes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn local_first(st: &State, C: &Content, P: &Params, towns: &[usize], goods: &[usize], asked: &Mat, scale: &[f64], qty: &mut [f64]) {
    let n = towns.len();
    let mut markets = Vec::with_capacity(n);
    let mut shipments = Vec::new();
    for &g in goods {
        let keeps = crate::tree::stock_target(C, P, g, 1.0).is_some();
        let index = |i: usize, j: usize| (i * n + j) * C.G + g;
        shipments.clear();
        for i in 0..n {
            for j in 0..n {
                let v = &mut qty[index(i, j)];
                let want = *v;
                *v *= scale[i * C.G + g];
                if keeps && *v > 0.0 {
                    shipments.push(Shipment { from: i, to: j, sent: *v, unfilled: want - *v, offer: 0.0, extra: 0.0 });
                }
            }
        }
        if shipments.is_empty() {
            continue;
        }
        markets.clear();
        markets.resize_with(n, Market::default);
        redirect(&mut markets, &mut shipments, |i| (st.inv[(towns[i], g)], asked[(towns[i], g)]));
        for s in &shipments {
            qty[index(s.from, s.to)] = s.sent;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route(from: usize, to: usize, sent: f64, unfilled: f64) -> Shipment {
        Shipment { from, to, sent, unfilled, offer: 0.0, extra: 0.0 }
    }

    fn check(stocks: &[(f64, f64)], routes: &mut [Shipment]) -> Vec<f64> {
        let mut markets = Vec::new();
        markets.resize_with(stocks.len(), Market::default);
        let caps: Vec<_> = routes.iter().map(|s| s.sent + s.unfilled).collect();
        redirect(&mut markets, routes, |i| stocks[i]);
        let mut closing: Vec<_> = stocks.iter().map(|&(stock, _)| stock).collect();
        let mut exports = vec![0.0; stocks.len()];
        for (s, want) in routes.iter().zip(caps) {
            assert!(s.sent >= 0.0 && s.sent <= want + 1e-10);
            closing[s.from] -= s.sent;
            closing[s.to] += s.sent;
            exports[s.from] += s.sent;
        }
        for (i, m) in markets.iter().enumerate() {
            assert!(exports[i] <= m.exports + 1e-10);
            let (stock, asked) = stocks[i];
            let was = stock + (m.imports - m.exports);
            assert!(closing[i] + 1e-10 >= was.min(asked));
            assert!(closing[i] <= was.max(asked) + 1e-10);
        }
        assert!((closing.iter().sum::<f64>() - stocks.iter().map(|s| s.0).sum::<f64>()).abs() < 1e-10);
        closing
    }

    #[test]
    fn local_first_moves_only_spare_deliveries_among_eighteen_buyers() {
        let mut towns = vec![(100.0, 60.0), (0.0, 10.0)];
        towns.extend([(30.0, 30.0); 17]);
        let mut routes: Vec<_> = (1..=18).map(|j| route(0, j, 1.0, 29.0)).collect();
        let closing = check(&towns, &mut routes);
        assert!((closing[0] - 82.0).abs() < 1e-10);
        assert_eq!(closing[1], 10.0);
        assert!(routes[1..].iter().all(|r| (r.sent - 8.0 / 17.0).abs() < 1e-10));
    }

    #[test]
    fn local_first_fills_once_and_never_forwards_this_months_imports() {
        let towns = [(100.0, 50.0), (100.0, 50.0), (2.0, 12.0), (0.0, 30.0), (50.0, 30.0)];
        let mut routes = [
            route(0, 2, 2.0, 18.0), route(1, 2, 2.0, 18.0),
            route(0, 4, 12.0, 0.0), route(1, 4, 12.0, 0.0), route(2, 3, 0.5, 0.1),
        ];
        let closing = check(&towns, &mut routes);
        assert_eq!(closing[2], 12.0);
        assert_eq!(closing[3], 0.5);
        assert_eq!(routes[0].sent, routes[1].sent);
    }

    #[test]
    fn local_first_reoffers_a_refusal_and_respects_the_original_orders() {
        let towns = [(100.0, 50.0), (0.0, 2.0), (0.0, 18.0), (5.0, 5.0)];
        let mut routes = [route(0, 1, 1.0, 12.0), route(0, 2, 1.0, 12.0), route(0, 3, 10.0, 0.0)];
        // Both are offered five more. The first takes only one, so
        // four go back to the second. The seller still sends twelve.
        assert_eq!(check(&towns, &mut routes), [88.0, 2.0, 10.0, 5.0]);
    }

    #[test]
    fn local_first_never_reclaims_the_same_surplus_twice() {
        // Neither seller can buy in. They may keep only four between
        // them, leaving exactly the third town's twelve on the shelves.
        let towns = [(20.0, 20.0), (30.0, 30.0), (6.0, 12.0)];
        let mut routes = [route(0, 2, 4.0, 0.0), route(1, 2, 6.0, 0.0)];
        assert_eq!(check(&towns, &mut routes)[2], 12.0);
        assert!((routes[0].sent - 2.4).abs() < 1e-10);
        assert!((routes[1].sent - 3.6).abs() < 1e-10);
    }

    #[test]
    fn local_first_leaves_a_feasible_plan_and_a_good_that_does_not_keep_unchanged() {
        let mut p = crate::params::default_params();
        p.trade.local_first = true;
        let mut c = crate::content::default_content();
        c.stock_months = vec![None; c.G];
        c.stock_months[1] = Some(0.0);
        // Towns 0 and 2 trade. The middle slot is inactive. The first
        // good covers both markets, the second leaves the seller short.
        let mut st = State { T_max: 3, inv: Mat::filled(3, c.G, 100.0), ..State::default() };
        st.inv[(2, 0)] = 0.0;
        let mut ask = Mat::zeros(3, c.G);
        ask[(0, 0)] = 80.0;
        ask[(0, 1)] = 100.0;
        ask[(2, 0)] = 10.0;
        let mut want = vec![0.0; 4 * c.G];
        want[c.G] = 23.0;
        want[c.G + 1] = 17.0;
        let scale = vec![0.73; 2 * c.G];
        let ordinary: Vec<_> = want.iter().map(|x| x * 0.73).collect();
        local_first(&st, &c, &p, &[0, 2], &[0, 1], &ask, &scale, &mut want);
        assert_eq!(want, ordinary);
    }
}
