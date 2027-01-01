//! What a carrier's beasts eat, and which beasts he puts before the cart.
//!
//! The facts say oats and hay, and that is what a horse on the road gets while they are to be had. But
//! nobody lets a horse worth ten pounds stand still beside a full barn because oats have run out in
//! May: it gets barley, beans or maize, as the plough teams of the farms do, or more hay and less work.
//! So whoever counts what a kilometre costs goes by the cheapest thing that does as well, and whoever
//! buys for the yard bids for each only as much as the cheapest of the others would come to. The list is
//! the farms' own ([`cost::feed`]).
//!
//! With the horses it is much the same. In 1750 there was a yoke of oxen before many carts of Europe, and
//! any steer can be broken to it in a winter. But a team of oxen is another carrier: more of them
//! draw the same cart, they go at two thirds of a horse's pace and for fewer hours, so the man beside them is
//! paid for longer, the cart is home later and the yard wants more carts. They eat little corn, and in the end the butcher has them.
//! What each beast does says the facts (`draught` in `facts/living/herds.toml`); here a team of each is written out for
//! every carrier that has horses before it, and is reckoned with like any other.

use crate::given::*;
use base::*;
use board::Look;
use cost::Puller;
use facts::Carrier as Kind;
use serde::{Deserialize, Serialize};

/// Goods that do for one another in a manger, with the measures of each that do as much as a tonne of
/// oats, or of hay; and the beasts that draw, the horse first.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Manger {
    #[serde(skip)]
    corn: Vec<(GoodId, f64)>,
    #[serde(skip)]
    rough: Vec<(GoodId, f64)>,
    #[serde(skip)]
    pub beasts: Vec<Puller>,
    /// By kind of way and carrier: the same with each of the beasts before it. Empty for whoever needs none.
    #[serde(skip)]
    teams: Vec<Vec<Vec<Kind>>>,
    /// Whatever goes with a load or a traveller on any way: carts, boats, engines.
    #[serde(skip)]
    vehicles: Vec<GoodId>,
}

impl Manger {
    pub fn new(look: &Look) -> Manger {
        let all = look.facts;
        let feed = cost::feed(all, look.givens);
        let measures = |list: &[(GoodId, f64)], more: f64| list.iter().map(|(g, dry)| (*g, more / dry.max(1e-9))).collect::<Vec<_>>();
        let rough = measures(&feed.rough, 1.0);
        let corn = measures(&feed.corn, 1.0).into_iter().chain(measures(&feed.rough, look.given(&HAY_FOR_OATS))).collect();
        let mut out = Manger { corn, rough, beasts: cost::pullers(all), teams: Vec::new(), vehicles: all.way_kinds.rows().iter().flat_map(|k| k.carriers.iter().filter_map(|c| c.vehicle)).collect() };
        out.vehicles.sort_unstable();
        out.vehicles.dedup();
        out.teams = all.way_kinds.rows().iter().map(|k| k.carriers.iter().map(|c| out.teams_of(look, c)).collect()).collect();
        out
    }
    /// It follows from the facts and is not kept with a game.
    pub fn is_ready(&self) -> bool { !self.teams.is_empty() }

    /// A carrier as the facts have it, with each beast before it in turn. Only what goes at a walk: oxen do not
    /// draw a mail coach.
    fn teams_of(&self, look: &Look, c: &Kind) -> Vec<Kind> {
        let Some((horse, n)) = c.burns.iter().find(|(g, _)| self.is_beast(*g)).copied() else { return Vec::new() };
        let years = |g: GoodId| cost::works_years(look, g).unwrap_or(1.0).max(0.1);
        self.beasts.iter().filter(|b| b.good == horse || c.km_an_hour <= look.given(&WALKS_BEFORE_A_CART)).map(|b| {
            if b.good == horse { return c.clone(); }
            let mut team = c.clone();
            team.km_an_hour *= b.pace;
            team.hours_a_day *= b.hours;
            // Days of one beast for each kilometre, beside those of a horse.
            let days = 1.0 / b.does().max(1e-6);
            team.burns.retain(|x| !look.facts.goods[horse].uses_up.iter().any(|u| u.0 == x.0));
            let worn = n * days * years(horse) / years(b.good);
            team.burns.extend(look.facts.goods[b.good].uses_up.iter().map(|(g, much)| (*g, worn * much)));
            for (g, much) in &mut team.burns {
                if *g == horse {
                    (*g, *much) = (b.good, worn);
                } else if self.rough.iter().any(|f| f.0 == *g) {
                    *much *= days * b.rough;
                } else if self.corn.iter().any(|f| f.0 == *g) {
                    *much *= days * b.corn;
                }
            }
            team
        }).collect()
    }

    /// The teams that a carrier could have, each with the place of its beast in the list.
    pub fn teams(&self, kind: usize, at: usize) -> &[Kind] { self.teams.get(kind).and_then(|k| k.get(at)).map_or(&[], |t| t.as_slice()) }
    pub fn vehicles(&self) -> &[GoodId] { &self.vehicles }
    pub fn beast(&self, good: GoodId) -> Option<&Puller> { self.beasts.iter().find(|b| b.good == good) }
    pub fn is_beast(&self, good: GoodId) -> bool { self.beast(good).is_some() }
    /// The beasts that are made of another in a winter, each with what it is made of and how many of those one counts for in a market or a yard of this town: oxen of steers.
    pub fn broken(&self, look: &Look, town: TownId) -> impl Iterator<Item = (&Puller, GoodId, f64)> {
        self.beasts.iter().filter_map(move |b| { let from = b.from?; Some((b, from, look.facts.herds.rows().iter().find(|h| h.good == from).map_or(1.0, |h| cost::counts_for(look, town, h)))) })
    }
    /// What fills a beast that does no work yet, by the first name on the list: hay.
    pub fn hay(&self) -> Option<(GoodId, f64)> { self.rough.first().copied() }

    /// What does as well as one measure of a good, itself first: a list of one for a cart or a rope. For a beast by
    /// the work that it does in a day.
    pub fn instead(&self, good: GoodId) -> Vec<(GoodId, f64)> {
        let mut out = vec![(good, 1.0)];
        if let Some(own) = self.beast(good) {
            out.extend(self.beasts.iter().filter(|b| b.good != good).map(|b| (b.good, own.does() / b.does().max(1e-6))));
            return out;
        }
        // Hay stands in both lists, and what is asked for as hay is not made up with corn.
        let list = if self.rough.iter().any(|f| f.0 == good) { &self.rough } else { &self.corn };
        if let Some(own) = list.iter().find(|f| f.0 == good).map(|f| f.1) { out.extend(list.iter().filter(|f| f.0 != good).map(|f| (f.0, f.1 / own))); }
        out
    }

    /// Pounds for one measure of a good, or for what does as much by the cheapest that is to be had. Of beasts each has its own
    /// price, since a yoke of oxen costs more than its price beside a horse.
    pub fn costs(&self, good: GoodId, price: impl Fn(GoodId) -> Option<f64>) -> Option<f64> {
        if self.is_beast(good) { price(good) } else { self.cheapest(good, price) }
    }
    /// The same of beasts too: what it takes to have the work of so many horses in the yard, by whichever costs least.
    pub fn cheapest(&self, good: GoodId, price: impl Fn(GoodId) -> Option<f64>) -> Option<f64> {
        self.instead(good).into_iter().filter_map(|(g, times)| price(g).map(|p| p * times)).min_by(f64::total_cmp)
    }

    /// How many measures of a good lie in a yard, everything counted that does as well.
    pub fn lies(&self, good: GoodId, has: impl Fn(GoodId) -> f64) -> f64 { self.instead(good).into_iter().map(|(g, times)| has(g) / times).sum() }

    /// Which part of the work each of the beasts does that stand in a yard. Empty where there are none.
    pub fn drawn(&self, has: impl Fn(GoodId) -> f64) -> Vec<f64> {
        let work: Vec<f64> = self.beasts.iter().map(|b| has(b.good).max(0.0) * b.does()).collect();
        let all: f64 = work.iter().sum();
        if all > 1e-6 { work.into_iter().map(|w| w / all).collect() } else { Vec::new() }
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
