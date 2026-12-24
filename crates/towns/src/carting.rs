//! What it takes to bring a tonne to market, in work and not in coin.
//!
//! A market is weighed in hours: those that it saves the country on the way against those of the
//! hands that keep it. So the way has to be counted in hours too, the carter's own, the horse's,
//! which are those of whoever grew its oats, and those of the wheelwright; half of the days there is no
//! load. The same sum serves the plan of the old country and every year after it.
//!
//! What a carter asks in pounds, set against what an hour of common work is paid, is not that number.
//! When wages fell while the oats stayed as dear, carting seemed to take ten times the work it did, and
//! a market to pay in every third village.

use base::*;
use facts::{Carrier, Catalogue, Medium, WayKind};

/// Hours of common work for a tonne: for each kilometre, and to put it on and take it off.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Work { pub km: f64, pub load: f64 }

impl Work {
    /// Over a usual way to market.
    fn whole(&self, g: &Givens) -> f64 { self.km * g.get(&crate::given::MARKET_KM) + self.load }
}

/// With one carrier. `hours` are those in a measure of each good. None for one who carries nothing.
pub(crate) fn of(c: &Carrier, hours: &[f64], g: &Givens) -> Option<Work> {
    if c.carries_t <= 0.0 { return None; }
    let crew: f64 = c.crew.iter().map(|x| x.1).sum::<f64>() / c.km_an_hour.max(0.01) / g.get(&cost::given::UNDER_WAY);
    let goods: f64 = c.burns.iter().map(|(good, n)| hours[good.index()] * n).sum::<f64>() + c.vehicle.map_or(0.0, |v| hours[v.index()] / c.life_km.max(1.0));
    Some(Work { km: (crew + goods) * (1.0 + g.get(&cost::given::CARRIER_KEEPS)) / c.carries_t, load: 2.0 * c.load_hours_t })
}

/// The roads that feet and wheels wear for themselves: a new market has no other.
pub(crate) fn worn(all: &Catalogue) -> impl Iterator<Item = (WayKindId, &WayKind)> { all.way_kinds.iter().filter(|(_, k)| k.worn && k.medium == Medium::Road) }

/// By whichever carrier takes the least work, of those that are known.
pub(crate) fn least(all: &Catalogue, hours: &[f64], knows: &dyn Fn(IdeaId) -> bool, g: &Givens) -> Work {
    let some = worn(all).flat_map(|(_, k)| &k.carriers).filter(|c| c.knows.iter().all(|i| knows(*i))).filter_map(|c| of(c, hours, g));
    some.min_by(|a, b| a.whole(g).total_cmp(&b.whole(g))).unwrap_or_default()
}

/// In the first year, before anybody has carted anything.
pub(crate) fn first(all: &Catalogue, g: &Givens) -> Work {
    let knew = |i: IdeaId| all.ideas[i].year <= calendar::FIRST_YEAR;
    least(all, &crate::feeds::hours_in(all, &knew), &knew, g)
}
