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
//! Off, nothing here is read and the state's routes are empty. No random
//! number is drawn, and no money moves but as the trade's always has.

use serde::{Deserialize, Serialize};

use crate::params::Params;
use crate::state::State;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TradeParams {
    /// Merchants keep a route that pays and grow it until the gap is down to
    /// the carriage.
    pub routes: bool,
}

impl Default for TradeParams {
    /// Off.
    fn default() -> TradeParams {
        TradeParams { routes: false }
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
