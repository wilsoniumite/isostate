//! A second choice of fuel at the same market (docs/rules/fuel.md).
//! Keep every first allocation, including plant. Reserve even the part a
//! works may leave unused. Nothing made this month can be offered here.

use crate::content::Content;
use crate::ledger::{Buyer, Ledger};
use crate::mat::Mat;
use crate::params::Params;
use isostate_globe::m;

pub(crate) struct Market<'a> {
    pub stock: &'a Mat,
    pub price: &'a Mat,
    pub people: &'a [f64],
    pub lords: &'a [f64],
    pub q_hh: &'a Mat,
    pub q_l: &'a Mat,
    pub ft: &'a [usize],
    pub pin: &'a Mat,
    pub heat: &'a [f64],
    pub plan: &'a [f64],
}

// Households and landlords face the same prices and first fill. They can
// choose together per unit of warmth and then pay on their own lines.
enum Who {
    Homes { households: f64, landlords: f64 },
    Works(usize),
}

struct Fuel {
    good: usize,
    slot: usize,
    heat: f64,
    cost: f64,
    missing: f64,
    extra: f64,
}

struct Bid {
    town: usize,
    who: Who,
    size: f64,
    fuels: Vec<Fuel>,
    missing: f64,
    purse: f64,
}

impl Bid {
    // All fractions refer to the buyer's original heat order. Recompute
    // the same price logit over the available fuels, even when their first
    // shares underflowed to zero beside a cheap fuel nobody could get.
    fn offer(mut self, spare: &Mat, requests: &mut Mat, theta: f64, limit: f64) -> Option<Self> {
        let t = self.town;
        let mut best = f64::INFINITY;
        for f in &self.fuels {
            self.missing += f.missing;
            self.purse += f.cost * f.missing;
            if spare[(t, f.good)] > 0.0 {
                best = best.min(f.cost);
            }
        }
        let useful = (self.missing - (1.0 - limit)).min(self.missing);
        if !(useful > 0.0 && self.purse > 0.0 && best > 0.0 && best.is_finite()) {
            return None;
        }
        let mut weight = 0.0;
        let mut cost = 0.0;
        for f in &mut self.fuels {
            if spare[(t, f.good)] > 0.0 {
                f.extra = m::exp(-(f.cost / best - 1.0) / theta);
                weight += f.extra;
                cost += f.extra * f.cost;
            }
        }
        let scale = (useful / weight).min(self.purse / cost);
        for f in &mut self.fuels {
            f.extra *= scale;
            // Competing bids use the good's own units. A unit of
            // electricity can have different values for heat and light.
            requests[(t, f.good)] += self.size * f.extra / f.heat;
        }
        Some(self)
    }

    fn settle(mut self, ratios: &Mat, ledger: &mut Ledger, mut day: Option<&mut Mat>, share: &mut Mat, hshare: &mut Mat) {
        let t = self.town;
        let mut got = 0.0;
        let mut paid = 0.0;
        for f in &mut self.fuels {
            f.extra *= ratios[(t, f.good)];
            got += f.extra;
            paid += f.extra * f.cost;
        }
        // Retire only the unfilled part. What remains on order and what
        // was bought together fit both the original heat and its budget.
        let retire = (got / self.missing).max(paid / self.purse).min(1.0);
        for f in &self.fuels {
            let change = (f.extra - retire * f.missing) / f.heat;
            if change == 0.0 {
                continue;
            }
            // The first fill is already fixed. Its product with the old
            // share still gives the first receipt. Extras have fill one.
            match self.who {
                Who::Homes { households, landlords } => {
                    share[(t, f.slot)] += f.extra;
                    ledger.redirect(Buyer::Households, t, f.good, households * change, day.as_deref_mut());
                    ledger.redirect(Buyer::Landlords, t, f.good, landlords * change, day.as_deref_mut());
                }
                Who::Works(i) => {
                    hshare[(i, f.slot)] += f.extra;
                    ledger.redirect(Buyer::Works, i, f.good, self.size * change, day.as_deref_mut());
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn substitute(
    C: &Content, P: &Params, market: Market<'_>, ledger: &mut Ledger, mut day: Option<&mut Mat>,
    share: &mut Mat, hshare: &mut Mat, material_fill: impl Fn(usize, &[f64]) -> f64,
) {
    let (towns, goods) = (market.stock.rows, C.G);
    let mut spare = Mat::zeros(towns, goods);
    for ((v, stock), ask) in spare.data.iter_mut().zip(&market.stock.data).zip(&ledger.asked.data) {
        *v = (stock - ask).max(0.0);
    }
    let mut requests = Mat::zeros(towns, goods);
    let mut bids = Vec::new();
    if let Some(s) = C.service_name.iter().position(|name| name == "warmth") {
        let theta = crate::tree::widths(C, P)[s];
        let warmth: Vec<_> = (0..goods).filter(|&g| C.props[(g, s)] > 0.0).collect();
        for t in 0..towns {
            let households = market.people[t] * market.q_hh[(t, s)];
            let landlords = market.lords[t] * market.q_l[(t, s)];
            let size = households + landlords;
            if size <= 0.0 || !warmth.iter().any(|&g| ledger.fill[(t, g)] < 1.0) {
                continue;
            }
            let fuels = warmth.iter().map(|&g| {
                let slot = g * C.S + s;
                let heat = C.props[(g, s)];
                let missing = share[(t, slot)] * (1.0 - ledger.fill[(t, g)]);
                Fuel { good: g, slot, heat, cost: market.price[(t, g)] / heat, missing, extra: 0.0 }
            }).collect();
            let bid = Bid { town: t, who: Who::Homes { households, landlords }, size, fuels, missing: 0.0, purse: 0.0 };
            if let Some(b) = bid.offer(&spare, &mut requests, theta, 1.0) {
                bids.push(b);
            }
        }
    }
    for (i, &t) in market.ft.iter().enumerate() {
        let size = market.heat[i] * market.plan[i];
        if size <= 0.0 || !C.fuel_goods.iter().any(|&g| ledger.fill[(t, g)] < 1.0) {
            continue;
        }
        let limit = material_fill(i, ledger.fill.row(t));
        if limit <= 0.0 {
            continue;
        }
        let fuels = C.fuel_goods.iter().enumerate().map(|(slot, &g)| {
            let heat = C.heat[g];
            let missing = hshare[(i, slot)] * (1.0 - ledger.fill[(t, g)]);
            Fuel { good: g, slot, heat, cost: market.pin[(i, g)] / heat, missing, extra: 0.0 }
        }).collect();
        let bid = Bid { town: t, who: Who::Works(i), size, fuels, missing: 0.0, purse: 0.0 };
        if let Some(b) = bid.offer(&spare, &mut requests, P.heat_theta, limit) {
            bids.push(b);
        }
    }
    for (v, &ask) in spare.data.iter_mut().zip(&requests.data) {
        *v = if ask > 0.0 { (*v / ask).min(1.0) } else { 0.0 };
    }
    for b in bids {
        b.settle(&spare, ledger, day.as_deref_mut(), share, hshare);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::{Fold, Line, Trade};

    fn bid(who: Who) -> Bid {
        // A unit of the missing fuel would have supplied three units of
        // heat. The other fuel supplies one, at twice the price per heat.
        let fuels = vec![
            Fuel { good: 0, slot: 0, heat: 3.0, cost: 1.0, missing: 1.0, extra: 0.0 },
            Fuel { good: 1, slot: 1, heat: 1.0, cost: 2.0, missing: 0.0, extra: 0.0 },
        ];
        Bid { town: 0, who, size: 12.0, fuels, missing: 0.0, purse: 0.0 }
    }

    #[test]
    fn no_other_towns_stock_and_no_heat_for_a_missing_material() {
        let mut spare = Mat::zeros(2, 2);
        spare[(1, 1)] = 100.0;
        let mut requests = Mat::zeros(2, 2);
        assert!(bid(Who::Works(0)).offer(&spare, &mut requests, 0.2, 1.0).is_none());
        spare[(0, 1)] = 20.0;
        assert!(bid(Who::Works(0)).offer(&spare, &mut requests, 0.2, 0.0).is_none());
        assert!(bid(Who::Works(0)).offer(&spare, &mut requests, 0.2, 0.25).is_some());
        assert_eq!(requests[(0, 1)], 3.0);
    }

    #[test]
    fn a_shared_shelf_keeps_the_plant_order_and_divides_the_rest_once() {
        let mut ledger = Ledger::new(1, 2);
        let order = |a, b| {
            let mut ask = Mat::zeros(1, 2);
            ask[(0, 0)] = a;
            ask[(0, 1)] = b;
            Line::new(vec![0], vec![0], Fold::EachRow, ask)
        };
        ledger.ask((Buyer::Households, Trade::Day), order(3.0, 0.0));
        ledger.ask((Buyer::Landlords, Trade::Day), order(1.0, 0.0));
        ledger.ask((Buyer::Works, Trade::Day), order(4.0, 0.0).by_rule());
        ledger.ask((Buyer::WorksOrders, Trade::Plant), order(0.0, 2.0));
        let mut day = ledger.add_asks(true).unwrap();
        let mut fill = Mat::zeros(1, 2);
        fill[(0, 1)] = 1.0;
        ledger.fill(fill.clone(), fill);
        let mut spare = Mat::zeros(1, 2);
        spare[(0, 1)] = 8.0 - ledger.asked[(0, 1)];
        let mut requests = Mat::zeros(1, 2);
        let a = bid(Who::Homes { households: 9.0, landlords: 3.0 }).offer(&spare, &mut requests, 0.2, 1.0).unwrap();
        let b = bid(Who::Works(0)).offer(&spare, &mut requests, 0.2, 1.0).unwrap();
        // Each bidder can afford six. Only half is available.
        assert_eq!(requests[(0, 1)], 12.0);
        spare[(0, 1)] /= requests[(0, 1)];
        let mut share = Mat::zeros(1, 2);
        let mut hshare = Mat::zeros(1, 2);
        for x in [a, b] {
            x.settle(&spare, &mut ledger, Some(&mut day), &mut share, &mut hshare);
        }
        assert_eq!(ledger.got((Buyer::Households, Trade::Day)).unwrap()[(0, 1)], 2.25);
        assert_eq!(ledger.got((Buyer::Landlords, Trade::Day)).unwrap()[(0, 1)], 0.75);
        assert_eq!(ledger.got((Buyer::WorksOrders, Trade::Plant)).unwrap()[(0, 1)], 2.0);
        assert_eq!(share[(0, 1)], 0.25);
        assert_eq!(hshare[(0, 1)], 0.25);
        assert_eq!(ledger.asked.row(0), &[4.0, 8.0]);
        assert_eq!(day.row(0), &[4.0, 6.0]);
    }
}
