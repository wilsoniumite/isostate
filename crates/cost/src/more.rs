//! What a thing would fetch if somebody came with so much more of it, and what it would cost if somebody came wanting so much more. One answer for everybody who asks: a founder of what he makes, of
//! what he has left over beside it and of the stuff he takes; a promoter of what would go through his pipe.
//!
//! The price of today is what the *next* one fetches. Whoever comes with a thousand and counts on it for all of them is as wrong as he who sees a high price for a nail and builds a nail works for the whole country. So one looks at how much is
//! bought and how much is lacking, and at what one's own load does to both.
//!
//! **He sees one step ahead and no further.** If it costs less, more of it is bought ([`BENDS`]), others bring less of it ([`OTHERS_BEND`]), and those who go without today take theirs ([`lacking`]). What people would turn to instead, what the others
//! would do about it, and what would become of the price of what they turn to, nobody reckons: that comes about when they do it, and then everybody sees it.

use crate::given::{BENDS, HORIZON, ON_THEIR_WORD, OTHERS_BEND};
use base::*;
use board::{Look, WareLine};

/// Prices, each lower than the one before, and how many measures a month would be bought at each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curve(pub Vec<(f64, ByMonth<f64>)>);

impl Curve {
    /// Measures at a price. Between two steps on a straight line; nothing above the first
    /// step, and below the last no more than there.
    pub fn at(&self, price: f64) -> ByMonth<f64> {
        let Some(n) = self.0.iter().position(|s| s.0 <= price) else { return self.0.last().map_or(ByMonth::NONE, |s| s.1) };
        if n == 0 { return if self.0[0].0 >= price { self.0[0].1 } else { ByMonth::NONE }; }
        let ((dear, few), (cheap, many)) = (self.0[n - 1], self.0[n]);
        ByMonth::of(maths::lerp(few.0, many.0, ((dear - price) / (dear - cheap).max(1e-12)).clamp(0.0, 1.0)))
    }
    /// The step at which most coin comes in.
    pub fn best(&self) -> (f64, ByMonth<f64>) { self.0.iter().copied().fold((0.0, ByMonth::NONE), |best, s| if s.0 * s.1 > best.0 * best.1 { s } else { best }) }
    pub fn coin(&self) -> ByMonth<f64> { let (price, month) = self.best(); price * month }
}

/// How much another maker could sell, for years, because they were lacking, at the price at which the board counts them.
///
/// What is eaten or used up is wanted again every week. What lasts is wanted once: somebody
/// who waits for fifteen looms asks for the same fifteen every week, and an order that was
/// not filled is not added to the next (design page 10). So such a want is taken for one
/// order that is filled in the course of a year, and for the few that will wear out. And so is whatever is only to lie in a larder or a yard.
///
/// **Nobody builds for thirty years on words.** What was asked for in vain counts for no more than as much again as is bought here now, for a market can double, and whoever comes when it has can double it once more; and
/// where none is bought for one order. A bid costs nothing as long as nobody comes with any: a family that has never worked up iron asks for a week's worth to see what comes of it, ten merchants ask for weeks of what lacks
/// in the next town, and those who would work it up for these ask for coal. In a country of 1836 five sixths of all that founders laid out was for such wishes, for a works that was to make fifty times what the whole region
/// had ever used, and half of all works had no orders.
///
/// **But what was never made has never been bought either.** Where hardly any is bought a part of what people need to use it themselves, week after week, counts all the same ([`ON_THEIR_WORD`]), until the first has opened. Then it is
/// again as above: when that part counted everywhere, homes in an old country had a hundredth less in every one of twelve years. Without that nothing could begin that has to begin large: on new land nine hundred tonnes of
/// cast iron a month were asked for in vain, by some at thirty times what it costs to make, and in a hundred and sixty-eight years nobody built the smallest furnace, for he reckoned with five tonnes. So there was no
/// steam engine either, no rail and no current.
pub fn lacking(look: &Look, line: &WareLine, good: GoodId) -> ByMonth<f64> {
    // What merchants would carry off is wanted in another town, and is counted there.
    let once = line.once_a_year(line.lacking_here());
    let needed = line.needed_for_years();
    let bought = (line.sold - line.went).to_f64();
    /// So small a part of what is needed is hardly any.
    const HARDLY: f64 = 0.05;
    let counts = if bought < HARDLY * needed { needed * look.given(&ON_THEIR_WORD) } else { bought };
    lasts(look, good).map_or_else(|| needed.min(counts).max(once), |years| once * (1.0 + 1.0 / years))
}

/// How many years a good serves, if it is something that is bought once and kept: what a
/// home keeps, and what goes into walls, machines and carriages and into nothing else.
fn lasts(look: &Look, good: GoodId) -> Option<f64> {
    let g = &look.facts.goods[good];
    if g.lasts_years >= 1.0 { return Some(g.lasts_years); }
    // Half of it gone within a week.
    let quick = g.spoils_a_day > 0.1;
    let used_up = quick || g.burns.is_some() || !g.serves.is_empty() || look.facts.find.used_by[good].iter().any(|r| look.facts.recipes[*r].takes.iter().any(|t| t.0 == good && t.1 > 0.0));
    (!used_up).then(|| look.given(&HORIZON))
}

/// Those who go without would buy at the price at which they were counted, and as many fewer above that as say so themselves
/// ([`WareLine::would_buy`]).
pub fn without(look: &Look, line: &WareLine, good: GoodId) -> Option<Curve> { asked(line, lacking(look, line, good)) }

/// The same, if there are so many of them.
pub fn asked(line: &WareLine, much: ByMonth<f64>) -> Option<Curve> {
    let (at, most) = (line.short_at.map(Price::to_f64), line.keenest());
    let (Some(least), Some(most)) = (at.or(most), most.or(at)) else { return None };
    much.is_some().then(|| Curve(falls(least, most).map(|p| (p, much * line.would_buy(p))).to_vec()))
}

/// Four prices from the highest down to the least, each by the same ratio below the last.
fn falls(least: f64, most: f64) -> [f64; 4] { std::array::from_fn(|n| most.max(least) * maths::pow((least / most.max(least)).max(1e-9), n as f64 / 3.0)) }

/// One good in one town, for whoever thinks of bringing some there or of taking some away.
#[derive(Clone, Debug, Default)]
pub struct Market {
    /// What one goes for. Nought where nobody has any.
    pub price: f64,
    /// Bought to be used there, and brought to be sold.
    pub used: ByMonth<f64>,
    pub comes: ByMonth<f64>,
    /// Those who would have it and have none.
    pub without: Vec<Curve>,
    bends: f64,
    others: f64,
}

impl Market {
    pub fn new(look: &Look, price: f64, used: ByMonth<f64>, comes: ByMonth<f64>, without: Vec<Curve>) -> Market { Market { price, used, comes, without, bends: look.given(&BENDS), others: look.given(&OTHERS_BEND) } }

    /// As it stands on the board. None where the town has no such line.
    pub fn at(look: &Look, town: TownId, good: GoodId) -> Option<Market> {
        if town.index() >= look.board.wares.rows() { return None; }
        let line = &look.board.wares[(town, look.facts.ware(facts::Ware::Good(good)))];
        let price = line.went_for().or(line.next).map_or(0.0, Price::to_f64);
        Some(Market::new(look, price, (line.sold - line.went).to_f64().at_least_none(), line.sold.to_f64().at_least_none(), without(look, line, good).into_iter().collect()))
    }

    /// How much would be bought in all if one cost so much, whoever brings it.
    pub fn bought(&self, at: f64) -> ByMonth<f64> {
        let here = if self.price > 0.0 { self.used * maths::pow(at.max(1e-9) / self.price, -self.bends) } else { ByMonth::NONE };
        here + self.without.iter().map(|c| c.at(at)).sum()
    }

    /// How much would be bought of somebody new if one cost so much: more is bought because it is cheaper, others bring less, and those who had none take theirs.
    pub fn room(&self, at: f64) -> ByMonth<f64> {
        let at = at.max(1e-9);
        let here = if self.price > 0.0 && at < self.price { self.used * maths::pow(at / self.price, -self.bends) - self.used * maths::pow(at / self.price, self.others) } else { ByMonth::NONE };
        here + self.without.iter().map(|c| c.at(at)).sum()
    }

    /// The most that anybody would give for one.
    pub fn best(&self) -> f64 { self.without.iter().filter_map(|c| c.0.first()).map(|s| s.0).fold(self.price, f64::max) }

    /// What one would fetch if somebody came with so many more of them each month.
    pub fn fetches(&self, more: ByMonth<f64>) -> f64 {
        let best = self.best();
        if best <= 0.0 || self.room(best) >= more { return best; }
        let (mut lo, mut hi) = (0.0, best);
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if self.room(mid) >= more { lo = mid } else { hi = mid }
        }
        lo
    }

    /// How much somebody could carry off from here if he paid so much for one: whoever makes it makes more, and those who use it here use less.
    pub fn spares(&self, at: f64) -> ByMonth<f64> {
        if self.price <= 0.0 || at <= self.price { return ByMonth::NONE; }
        let by = at / self.price;
        self.comes.max(self.used) * (maths::pow(by, self.others) - 1.0) + self.used * (1.0 - maths::pow(by, -self.bends))
    }

    /// By what the price goes up for somebody who wants so many more of them each month than are bought now.
    pub fn dearer(&self, more: ByMonth<f64>) -> f64 {
        if self.price <= 0.0 || !more.is_some() || !self.comes.max(self.used).is_some() { return 1.0; }
        let (mut lo, mut hi) = (1.0f64, 1.0e4f64);
        if self.spares(self.price * hi) < more { return hi; }
        for _ in 0..24 {
            let mid = maths::sqrt(lo * hi);
            if self.spares(self.price * mid) < more { lo = mid } else { hi = mid }
        }
        hi
    }
}
