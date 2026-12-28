//! What goes from town to town, and what it costs.

use super::Plan;
use crate::given::SENT_FOR;
use base::*;
use board::{Look, YearAsks};
use cost::fleeting;
use facts::Travels;
use rayon::prelude::*;
use works::plan::{WINDS, good_line};

/// Pounds for a tonne and a kilometre from town to town.
pub(super) fn tonne_km(look: &Look, asks: &YearAsks) -> f64 {
    let goods: f64 = asks.carts.goods.iter().map(|(g, n)| n * cost::to_have(look, TownId(0), *g).unwrap_or(0.0)).sum();
    goods + asks.carts.hours.iter().map(|(k, h)| h * cost::wage(look, TownId(0), *k)).sum::<f64>()
}

/// Is it worth while to send a good to the next town? Of what is cheap for its weight the cart eats up the price, and every town has its own.
pub(super) fn sent(look: &Look, asks: &YearAsks, at: &[Spot]) -> Vec<bool> {
    // To the next town, on the middle.
    let towns = at.len();
    let mut next: Vec<f64> = (0..towns).map(|a| (0..towns).filter(|b| *b != a).map(|b| at[a].far(at[b])).fold(f64::INFINITY, f64::min)).collect();
    next.sort_by(f64::total_cmp);
    let next_km = next.get(towns / 2).copied().unwrap_or(f64::INFINITY) / 1000.0 * look.given(&WINDS);
    let cart = tonne_km(look, asks);
    look.facts
        .goods
        .iter()
        .map(|(id, good)| {
            let price = good_line(look, TownId(0), id).price.map_or(0.0, Price::to_f64);
            !matches!(good.travels, Travels::Never | Travels::Pipe | Travels::Wire) && !fleeting(good) && good.weight_t * next_km * cart <= look.given(&SENT_FOR) * price
        })
        .collect()
}

impl Plan<'_> {
    /// Is it sent from town to town ([`sent`])?
    pub(super) fn travels(&self, g: usize) -> bool { self.sent[g] }

    /// What goes from one town to another in a year: good, from, to, measures.
    pub(super) fn flows(&self) -> Vec<(GoodId, usize, usize, f64)> {
        let towns = self.towns();
        let one = |g: usize| -> Vec<(GoodId, usize, usize, f64)> {
            if !self.travels(g) || self.felled[g] > 0.0 { return Vec::new(); }
            let mut spare: Vec<f64> = (0..towns).map(|t| self.comes(t, g) + self.y.make[t][g] - self.y.need[t][g]).collect();
            for (pit, much) in self.pits[g].iter().zip(self.y.digs.get(g).into_iter().flatten()) { spare[pit.at.town] += much; }
            // The nearest pairs first: nobody passes by a full shelf.
            let mut pairs: Vec<(f64, usize, usize)> = (0..towns)
                .filter(|a| spare[*a] > 0.0)
                .flat_map(|a| (0..towns).filter(|b| spare[*b] < 0.0).map(move |b| (a, b)))
                .map(|(a, b)| (self.at[a].far(self.at[b]), a, b))
                .collect();
            pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
            let mut out = Vec::new();
            for (_, a, b) in pairs {
                let much = spare[a].min(-spare[b]);
                if much <= 0.0 { continue; }
                spare[a] -= much;
                spare[b] += much;
                out.push((GoodId::new(g), a, b, much));
            }
            out
        };
        (0..self.look.facts.goods.len()).into_par_iter().flat_map_iter(one).collect()
    }

    /// Tonnes and kilometres on the roads out of each town in a year.
    pub(super) fn hauls(&self) -> Vec<f64> {
        let mut out = vec![0.0; self.towns()];
        for (good, from, to, much) in self.flows() {
            let tonnes = much * self.look.facts.goods[good].weight_t;
            out[from] += tonnes * self.at[from].far(self.at[to]) / 1000.0 * self.look.given(&WINDS);
        }
        out
    }
}
