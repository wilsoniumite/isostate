//! What a carrier's horses eat.
//!
//! The facts say oats and hay, and that is what a horse on the road gets while they are to be had. But
//! nobody lets a horse worth ten pounds stand still beside a full barn because oats have run out in
//! May: it gets barley, beans or maize, as the plough teams of the farms do (`fields`), or more hay and less work.
//! So whoever counts what a kilometre costs goes by the cheapest thing that does as well, and whoever
//! buys for the yard bids for each only as much as the cheapest of the others would come to.

use crate::given::*;
use base::*;
use board::Look;
use serde::{Deserialize, Serialize};

/// Goods that do for one another in a manger, with the measures of each that do as much as a tonne of
/// oats, or of hay.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Manger { corn: Vec<(GoodId, f64)>, rough: Vec<(GoodId, f64)> }

impl Manger {
    pub fn new(look: &Look) -> Manger {
        let all = look.facts;
        let tonne = |g: GoodId| 1.0 / all.goods[g].weight_t.max(1e-9);
        let hay: Vec<GoodId> = ["hay", "clover_roots"].iter().filter_map(|n| all.good(n)).collect();
        let food = cost::food_in(all);
        let mut corn: Vec<GoodId> = all.good("cattle_feed").into_iter().collect();
        for (_, c) in all.crops.iter() {
            let Some(&(g, _)) = c.gives.first() else { continue };
            let good = &all.goods[g];
            // Corn and beans: dry, and eaten by people too. What weighs many tonnes on a hectare is mostly water.
            let dry = good.family == "food" && food[g.index()] > 0.0 && c.waits_years <= 0.0 && c.yields_t_ha <= look.given(&WATERY_T_HA) && good.spoils_a_day < look.given(&KEEPS_AS_FEED);
            if dry && !corn.contains(&g) && !hay.contains(&g) { corn.push(g); }
        }
        let rough: Vec<(GoodId, f64)> = hay.iter().map(|g| (*g, tonne(*g))).collect();
        let more = look.given(&HAY_FOR_OATS);
        let corn = corn.into_iter().map(|g| (g, tonne(g))).chain(rough.iter().map(|(g, n)| (*g, n * more))).collect();
        Manger { corn, rough }
    }

    /// What does as well as one measure of a good, itself first: a list of one for what is no feed.
    pub fn instead(&self, good: GoodId) -> Vec<(GoodId, f64)> {
        // Hay stands in both lists, and what is asked for as hay is not made up with corn.
        let list = if self.rough.iter().any(|f| f.0 == good) { &self.rough } else { &self.corn };
        let mut out = vec![(good, 1.0)];
        if let Some(own) = list.iter().find(|f| f.0 == good).map(|f| f.1) { out.extend(list.iter().filter(|f| f.0 != good).map(|f| (f.0, f.1 / own))); }
        out
    }
    pub fn is_feed(&self, good: GoodId) -> bool { self.corn.iter().chain(&self.rough).any(|f| f.0 == good) }

    /// Pounds for what does as much as one measure of a good, by the cheapest that is to be had.
    pub fn costs(&self, good: GoodId, price: impl Fn(GoodId) -> Option<f64>) -> Option<f64> {
        if !self.is_feed(good) { return price(good); }
        self.instead(good).into_iter().filter_map(|(g, times)| price(g).map(|p| p * times)).min_by(f64::total_cmp)
    }

    /// What is taken out of a yard in place of so much of a good, by what lies there. When there is not enough of
    /// all of it together each is asked for in the measure in which it is there, so that what the books
    /// can give is the part that was fed.
    pub fn takes(&self, good: GoodId, amount: f64, has: impl Fn(GoodId) -> f64) -> Vec<(GoodId, Amount)> {
        let lies: Vec<(GoodId, f64, f64)> = self.instead(good).into_iter().map(|(g, times)| (g, times, has(g) / times)).filter(|l| l.2 > 0.0).collect();
        let all: f64 = lies.iter().map(|l| l.2).sum();
        if all <= 0.0 { return vec![(good, Amount::from_f64(amount))]; }
        lies.into_iter().map(|(g, times, n)| (g, Amount::from_f64(n * times * amount / all))).collect()
    }
}
