//! What has to add up in this part's own memory. The books check the coin and the goods;
//! here it is whether merchants remember the same as the books and as one another.

use crate::Trade;
use crate::common::Crowd;
use base::*;
use board::Look;
use std::collections::BTreeMap;

pub(crate) fn check(trade: &Trade, look: &Look) -> Vec<String> {
    let mut faults = Vec::new();
    let mut crowd: BTreeMap<(TownId, GoodId), (i64, f64)> = BTreeMap::new();
    for h in trade.houses.iter().filter(|h| h.gone.is_none()) {
        if !h.shelves.is_sorted_by_key(|s| (s.good, s.desk)) {
            faults.push(format!("merchant {}: the shelves are out of order", h.id.0));
        }
        for s in &h.shelves {
            let Some(desk) = h.desks.get(s.desk as usize) else {
                faults.push(format!("merchant {}: a shelf at desk {}, which there is not", h.id.0, s.desk));
                continue;
            };
            crowd.entry((desk.town, s.good)).or_default().0 += 1;
            if ![s.sells as f64, s.worth as f64, s.want as f64, s.paid as f64, s.road, s.under].iter().all(|x| x.is_finite() && *x >= 0.0) {
                faults.push(format!("merchant {}: a shelf of {} in town {} thinks in no numbers: sells {}, worth {}, wants {}, paid {}, on the road {}, under seal {}", h.id.0, look.facts.goods[s.good].name, desk.town.0, s.sells, s.worth, s.want, s.paid, s.road, s.under));
            }
            // What is under seal lies in the store, unless it spoiled on the way.
            if let Some(store) = desk.store {
                let sealed: Amount = h.trips.iter().filter(|t| t.left && t.good == s.good && t.to == s.desk).map(|t| t.amount).sum();
                let keeps = look.facts.goods[s.good].spoils_a_day <= 0.0;
                let has = look.books.has(store, s.good);
                if keeps && has < sealed {
                    let name = &look.facts.goods[s.good].name;
                    let since = h.trips.iter().filter(|t| t.left && t.good == s.good && t.to == s.desk).map(|t| t.comes).max();
                    faults.push(format!("merchant {}: {} of {name} in town {} and {} on its way there, the last due on {since:?}; under seal by the shelf {}; there since {:?}", h.id.0, has.to_f64(), desk.town.0, sealed.to_f64(), s.under, h.since));
                }
            }
        }
        for t in &h.trips {
            match h.desks.get(t.to as usize) {
                Some(d) => crowd.entry((d.town, t.good)).or_default().1 += t.amount.to_f64(),
                None => faults.push(format!("merchant {}: a load on the way to desk {}, which there is not", h.id.0, t.to)),
            }
        }
    }
    // What everybody knows of shelves and roads is the sum of what each knows.
    for row in 0..trade.common.crowd.rows() {
        let town = TownId::new(row);
        for good in look.facts.goods.ids() {
            let known: Crowd = trade.common.crowd(town, good);
            let (shelves, road) = crowd.get(&(town, good)).copied().unwrap_or_default();
            if known.shelves as i64 != shelves {
                faults.push(format!("good {} in town {}: {} shelves are known of and {} are there", good.0, row, known.shelves, shelves));
            }
            // Many small sums; a little may be lost.
            if (known.road - road).abs() > 1e-3 * road.max(known.road) + 0.01 {
                faults.push(format!("good {} in town {}: {} is known to be on the road and {} is", good.0, row, known.road, road));
            }
        }
    }
    if !trade.common.loads.is_sorted_by_key(|l| l.key()) { faults.push("the loads on the road are out of order".to_string()); }
    for l in trade.common.loads.iter().filter(|l| !(l.much.is_finite() && l.much >= 0.0) || l.comes <= l.sent || l.from == l.to) {
        faults.push(format!("a load of good {} from town {} to town {}: {} of it left on {:?} and is due on {:?}", l.good.0, l.from.0, l.to.0, l.much, l.sent, l.comes));
    }
    for c in trade.carriers.iter().filter(|c| c.gone.is_none()) {
        if !(c.waits_h.is_finite() && c.waits_h >= 0.0 && c.fed.is_finite()) {
            faults.push(format!("the carriers of town {} think in no numbers", c.town.0));
        }
    }
    faults
}
