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
//! Separately, `local_first` makes the merchants reserve next month's
//! trade at home and fill the same shortfalls abroad before rebuilding
//! stocks. It keeps no state. The same shipments determine both what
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
    /// Reserve one month's local requests and fill other towns' shortfalls
    /// before building stocks. Only for goods the merchants keep.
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

/// One town, one good, at the end of local sales and production. The
/// export allowance can only fall. What comes in is for a later month.
struct Market {
    spare: f64,
    short: f64,
    room: f64,
    offers: f64,
    claims: f64,
    sent_share: f64,
}

impl Market {
    fn new(stock: f64, asked: f64, target: f64, cap: f64) -> Self {
        Self {
            spare: (stock - asked).max(0.0).min(stock * cap),
            short: (asked - stock).max(0.0),
            room: (target.max(asked) - stock).max(0.0),
            offers: 0.0,
            claims: 0.0,
            sent_share: 0.0,
        }
    }
}

/// A route already wanted at the month's prices. `claim` is the part
/// its destination asks of it this round, `sent` both rounds together.
struct Offer {
    from: usize,
    to: usize,
    want: f64,
    claim: f64,
    sent: f64,
}

fn share(available: f64, total: f64) -> f64 {
    if total > available { available / total } else { 1.0 }
}

/// Divide each buyer's order among suppliers before dividing each
/// supplier's stock among buyers. The second round sees only the room,
/// offers and stock left by the first. All towns act together.
fn fill(markets: &mut [Market], offers: &mut [Offer]) {
    for stock in [false, true] {
        for m in markets.iter_mut() {
            m.offers = 0.0;
            m.claims = 0.0;
        }
        for o in offers.iter() {
            markets[o.to].offers += o.want - o.sent;
        }
        for o in offers.iter_mut() {
            let m = &markets[o.to];
            o.claim = (o.want - o.sent) * share(if stock { m.room } else { m.short }, m.offers);
            markets[o.from].claims += o.claim;
        }
        for m in markets.iter_mut() {
            m.sent_share = share(m.spare, m.claims);
        }
        for o in offers.iter_mut() {
            let sent = o.claim * markets[o.from].sent_share;
            o.sent += sent;
            o.claim -= sent;
            markets[o.from].spare = (markets[o.from].spare - sent).max(0.0);
            markets[o.to].room = (markets[o.to].room - sent).max(0.0);
        }
    }
}

/// Replace the route wants for goods that keep by what is actually
/// shipped. Return the goods left to the usual cap alone. Work on one
/// good at a time, keeping only the routes that have an offer.
#[allow(clippy::too_many_arguments)]
pub(crate) fn local_first(st: &State, C: &Content, P: &Params, towns: &[usize], goods: &[usize], asked: &Mat, want: &mut [f64], orders: &mut Mat) -> Vec<usize> {
    let n = towns.len();
    let mut ordinary = Vec::new();
    let mut markets = Vec::with_capacity(n);
    let mut offers = Vec::new();
    for &g in goods {
        let Some(months) = crate::tree::stock_target(C, P, g, 1.0) else {
            ordinary.push(g);
            continue;
        };
        let index = |i: usize, j: usize| (i * n + j) * C.G + g;
        markets.clear();
        offers.clear();
        for (i, &t) in towns.iter().enumerate() {
            markets.push(Market::new(st.inv[(t, g)], asked[(t, g)], months * st.outflow[(t, g)], P.trade_cap));
            for j in 0..n {
                let q = want[index(i, j)];
                if q > 0.0 {
                    offers.push(Offer { from: i, to: j, want: q, claim: 0.0, sent: 0.0 });
                }
            }
        }
        fill(&mut markets, &mut offers);
        for o in &offers {
            want[index(o.from, o.to)] = o.sent;
            // routes: only the fresh part of a buyer's final unmet claim
            // reaches the price rule. Its first claim was already retried.
            if P.trade.routes && o.claim > 0.0 {
                let (i, j) = (towns[o.from], towns[o.to]);
                let remembered = st.trade_routes[(i * st.T_max + j) * C.G + g] * st.inv[(i, g)];
                orders[(i, g)] += o.claim * (1.0 - remembered / o.want).max(0.0);
            }
        }
    }
    ordinary
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer(from: usize, to: usize, want: f64) -> Offer {
        Offer { from, to, want, claim: 0.0, sent: 0.0 }
    }

    #[test]
    fn local_first_fills_a_short_town_before_many_merchants_restock() {
        // Eighteen destinations with equal price gaps. One is short 13
        // now and the other seventeen each want 30 for their stores.
        let mut towns = vec![Market::new(100.0, 60.0, 120.0, 0.3)];
        towns.push(Market::new(2.0, 15.0, 12.0, 0.3));
        towns.extend((0..17).map(|_| Market::new(30.0, 30.0, 60.0, 0.3)));
        let mut routes: Vec<_> = (1..=18).map(|j| offer(0, j, 30.0)).collect();
        fill(&mut towns, &mut routes);
        assert_eq!(routes[0].sent, 13.0);
        assert!(routes[1..].iter().all(|r| r.sent == 1.0));
        assert_eq!(routes.iter().map(|r| r.sent).sum::<f64>(), 30.0);
    }

    #[test]
    fn local_first_counts_the_buyers_room_once_and_does_not_forward_imports() {
        let run = || {
            let mut towns = [
                Market::new(100.0, 25.0, 50.0, 0.3),
                Market::new(100.0, 25.0, 50.0, 0.3),
                Market::new(2.0, 10.0, 18.0, 0.3),
                Market::new(0.0, 12.0, 24.0, 0.3),
            ];
            let mut routes = [offer(0, 2, 30.0), offer(1, 2, 30.0), offer(2, 3, 0.6)];
            fill(&mut towns, &mut routes);
            routes.map(|r| r.sent)
        };
        // Eight for buyers, then eight to store. The town may send
        // nothing on, even though its imports have covered its needs.
        assert_eq!(run(), [8.0, 8.0, 0.0]);
        assert_eq!(run(), run());
    }

    #[test]
    fn local_first_counts_only_fresh_unmet_orders_once_and_leaves_unstocked_goods_alone() {
        let mut p = crate::params::default_params();
        p.trade.local_first = true;
        p.trade.routes = true;
        let mut c = crate::content::default_content();
        c.stock_months = vec![None; c.G];
        c.stock_months[1] = Some(0.0);
        // Towns 0 and 2 trade. The middle slot is inactive. Of the 20
        // wanted, 10 are a remembered route and 10 a fresh price gap.
        let mut st = State { T_max: 3, inv: Mat::zeros(3, c.G), outflow: Mat::zeros(3, c.G), trade_routes: vec![0.0; 9 * c.G], ..State::default() };
        st.inv[(0, 0)] = 100.0;
        st.trade_routes[2 * c.G] = 0.1;
        let mut ask = Mat::zeros(3, c.G);
        ask[(0, 0)] = 96.0;
        ask[(2, 0)] = 16.0;
        let mut want = vec![0.0; 4 * c.G];
        want[c.G] = 20.0;
        want[c.G + 1] = 7.0;
        let mut orders = Mat::zeros(3, c.G);
        let ordinary = local_first(&st, &c, &p, &[0, 2], &[0, 1], &ask, &mut want, &mut orders);
        assert_eq!(ordinary, [1]);
        assert_eq!(want[c.G + 1], 7.0);
        assert_eq!(want[c.G], 4.0);
        assert_eq!(orders[(0, 0)], (16.0 - 4.0) / 2.0);
    }
}
