//! Who lives from what: how many people each trade feeds, what they earn and what they buy with it.
//!
//! What somebody buys, how long he works and for how little he still lifts a hand is asked of `people` ([`Households`]). Here the hours that are wanted
//! are parted among those who have them, and the pounds that are paid among those who are owed them.

use super::Plan;
use crate::given::MASTERS_LIVE;
use base::*;
use board::{HandHours, Households, LivesOn, Look, SpentHours, YearAsks};
use cost::FIRST_WAGE;
use rayon::prelude::*;
use works::plan::good_line;

/// Whoever works on the land.
pub(super) const FIELD: &str = "farmhand";

/// People who live in one way.
#[derive(Clone, Debug)]
pub(super) struct Living {
    pub(super) lives: LivesOn,
    pub(super) trade: Option<TradeId>,
    pub(super) school: f64,
    pub(super) share: f64,
    pub(super) hours: HandHours,
    /// What a pound more is worth to them, pounds that an hour of rest is, and what they have for hire and for the bench by that.
    pub(super) worth: f64,
    pub(super) rest: f64,
    /// How much likelier than in the best conditions they die.
    pub(super) dangers: [f64; 3],
    pub(super) offers: HandHours,
    pub(super) spent: SpentHours,
    pub(super) income: [f64; 3],
    /// Hours a year of servants that a head of them keeps.
    pub(super) keeps: Option<(TradeId, f64)>,
}

impl Living {
    /// Does he live from what belongs to him?
    pub(super) fn owns(&self) -> bool { self.trade.is_none() && self.lives != LivesOn::Savings }
}

/// Everybody who could live in a town, by what they would live from. To begin with all who own nothing work on the land.
pub(super) fn all_livings(look: &Look, folk: &dyn Households, town: TownId, first: &board::FirstTown) -> Vec<Living> {
    let country = first.country_people as f64 / ((first.people + first.country_people) as f64).max(1.0);
    let [landlords, masters] = folk.owners(look, country);
    let at_rest = folk.at_rest(look, town)[0] * (1.0 - landlords - masters);
    let mut list = vec![(LivesOn::Property, None, 7.0, landlords), (LivesOn::Business, None, 5.0, masters), (LivesOn::Savings, None, 1.0, at_rest)];
    let rest = 1.0 - landlords - masters - at_rest;
    list.extend(look.facts.trades.iter().map(|(k, trade)| {
        let (lives, school) = folk.lives(k);
        // Everybody on the land to begin with.
        (lives, Some(k), school, if trade.name == FIELD { rest } else { 0.0 })
    }));
    list.into_iter().map(|(lives, trade, school, share)| Living { lives, trade, school, share, hours: folk.hours(look, town, lives, trade, school), worth: 0.0, rest: 0.0, dangers: [1.0; 3], offers: HandHours::default(), spent: SpentHours::default(), income: [0.0; 3], keeps: None }).collect()
}

/// What a head of people who live in one way buys in a year, and the servants they keep.
pub(super) fn lives_on(look: &Look, asks: &YearAsks, town: TownId, w: &Living) -> (board::Basket, Option<(TradeId, f64)>) {
    let pounds: f64 = w.income.iter().sum();
    let of = |pounds: f64| asks.folk.basket(look, town, w.lives, w.trade, w.school, pounds);
    let first = of(pounds);
    let Some((k, hours)) = asks.folk.servants(look, town, w.lives, pounds, first.rooms).filter(|k| k.1 > 0.0) else { return (first, None) };
    (of(pounds - hours * cost::wage(look, town, k)), Some((k, hours)))
}

/// How much more an owner's household lives on than another owner's: landlords beside masters.
pub(super) fn rich(look: &Look, lives: LivesOn) -> f64 { if lives == LivesOn::Property { 1.0 } else { look.given(&MASTERS_LIVE) } }

impl Plan<'_> {
    /// What everybody buys for themselves, by town and good; with what the farms use up, and what
    /// halls, houses and roads do. And pounds that households pay for all they buy, rent and all.
    ///
    /// What is asked for in vain costs nobody anything. And an owner lives in a house of his own: if
    /// he paid himself for it, owners would grow rich by living in larger ones.
    pub(super) fn bought(&mut self) -> (Vec<Vec<f64>>, f64) {
        let (look, asks, people, owners) = (self.look, self.asks, &self.people, self.y.owners);
        // Nor what they have brought: that was paid for elsewhere.
        let comes = self.made_here();
        let first = self.y.need.iter().all(|t| t.iter().all(|n| *n <= 0.0));
        let heads: f64 = self.y.folk.iter().zip(people).map(|(f, n)| f.iter().map(|w| if w.owns() { w.share * n * rich(look, w.lives) } else { 0.0 }).sum::<f64>()).sum();
        let each = owners / heads.max(1e-9);
        let rows: Vec<(Vec<f64>, f64)> = self.y.folk
            .par_iter_mut()
            .enumerate()
            .map(|(t, folk)| {
                let id = TownId::new(t);
                let mut row = vec![0.0; look.facts.goods.len()];
                let mut sold = 0.0;
                for w in folk.iter_mut().filter(|w| w.share > 0.0) {
                    if w.owns() { w.income[2] = each * rich(look, w.lives); }
                    let (basket, keeps) = lives_on(look, asks, id, w);
                    w.keeps = keeps;
                    (w.worth, w.rest, w.dangers) = (basket.worth, basket.rest, basket.dangers);
                    if let Some((k, hours)) = keeps { sold += hours * cost::wage(look, id, k) * w.share * people[t]; }
                    let mut paid = if w.owns() { 0.0 } else { basket.rent.0 };
                    for (g, n) in basket.uses.into_iter().map(|(g, n)| (g, n.0)) {
                        row[g.index()] += n * w.share * people[t];
                        paid += n * good_line(look, id, g).price.map_or(0.0, Price::to_f64) * if first { 1.0 } else { comes[g.index()] };
                    }
                    sold += paid * w.share * people[t];
                }
                for (g, n) in asks.land[t].takes.goods.iter().chain(&asks.upkeep[t].goods) { row[g.index()] += n.0; }
                (row, sold)
            })
            .collect();
        let sold = rows.iter().map(|r| r.1).sum();
        (rows.into_iter().map(|r| r.0).collect(), sold)
    }

    /// Puts so many people into each trade as have the hours it is wanted for, and says what they
    /// earn by it. Tells for each town how many that would be beside all there are: over 1 where
    /// hands are short.
    pub(super) fn share_out(&mut self, hours: &[[Vec<f64>; 2]]) -> Vec<f64> {
        let (asks, look) = (self.asks, self.look);
        let common = self.common.map_or(look.given(&FIRST_WAGE), |c| self.wages[c.index()]);
        let trades = look.facts.trades.len();
        let mut sums = Vec::with_capacity(self.towns());
        for t in 0..self.towns() {
            let n = self.people[t].max(1.0);
            let folk = &mut self.y.folk[t];
            let [hire, bench] = &hours[t];
            // Hours between meals, of all households: at the wheel, the loom, the wash tub. Those of
            // other trades take longer over it, and have so much less for an hour.
            let could: f64 = (0..trades).filter_map(|k| Some(bench[k] * asks.folk.slowness(TradeId::new(k))?)).sum();
            let at_home = |k: usize| asks.folk.at_home(look, TradeId::new(k), self.wages[k], common);
            let paid: f64 = (0..trades).filter(|k| asks.folk.slowness(TradeId::new(*k)).is_some()).map(|k| bench[k] * at_home(k)).sum();
            let home = if could > 0.0 { paid / could } else { common };
            // Nobody lifts a hand for less than his rest is worth to him, and whoever lives from what he owns
            // does nothing for such pay.
            for w in folk.iter_mut() {
                w.offers = w.trade.map_or(HandHours { house: w.hours.house, ..HandHours::default() }, |k| asks.folk.offers(look, w.hours, [self.wages[k.index()], common, home], w.rest));
            }
            let kitchens: f64 = folk.iter().map(|w| w.share * w.offers.kitchen).sum::<f64>() * n;
            let taken = if could > 0.0 { (kitchens / could).min(1.0) } else { 0.0 };
            // Where everybody has ground of his own to live from nobody lives by the wheel or the wash tub: those who farm have the evenings
            // for it, and the months in which nothing grows.
            let farm = |w: &Living| w.trade.is_some() && w.trade == self.field;
            let slack = if asks.folk.farmers(look) >= 1.0 { folk.iter().filter(|w| farm(w)).map(|w| w.share * w.offers.own).sum::<f64>() * n - self.field.map_or(0.0, |f| hire[f.index()]) } else { 0.0 };
            let on_farms = if could > 0.0 { (slack / could).clamp(0.0, 1.0 - taken) } else { 0.0 };
            let evenings = on_farms * could / (folk.iter().filter(|w| farm(w)).map(|w| w.share).sum::<f64>() * n).max(1e-9);
            let taken = taken + on_farms;
            let busy = (could / kitchens.max(1e-9)).min(1.0);
            let own_bench: Vec<f64> = (0..trades).map(|k| bench[k] * if asks.folk.slowness(TradeId::new(k)).is_some() { 1.0 - taken } else { 1.0 }).collect();
            // Work that anybody can take up is done by sons and by those who find no place in their
            // trade, before anybody lives by it.
            let quick: f64 = (0..trades).filter(|k| asks.folk.quick(TradeId::new(*k))).map(|k| hire[k] + own_bench[k]).sum();
            let others: f64 = folk.iter().map(|w| w.share * w.offers.other).sum::<f64>() * n;
            let by_others = if quick > 0.0 { (others / quick).min(0.9) } else { 0.0 };
            let called = if others > 0.0 { (quick * by_others / others).min(1.0) } else { 0.0 };
            let mut sum = 0.0;
            for w in folk.iter_mut() {
                let Some(k) = w.trade else {
                    sum += w.share;
                    continue;
                };
                let wants = (hire[k.index()] + own_bench[k.index()]) * if asks.folk.quick(k) { 1.0 - by_others } else { 1.0 };
                let share = if w.offers.own > 0.0 { wants / w.offers.own / n } else { 0.0 };
                w.share = share;
                sum += share;
            }
            // In a town with more work than hands everybody has a part of what they would do. Hands
            // that are left over have no trade that would feed them: they are the villagers with too
            // little land and the day labourers of the town, who wait for the harvest.
            let owners: f64 = folk.iter().filter(|w| w.trade.is_none()).map(|w| w.share).sum();
            let times = ((1.0 - owners) / (sum - owners).max(1e-9)).min(1.0);
            for w in folk.iter_mut().filter(|w| w.trade.is_some()) { w.share *= times; }
            let over = (1.0 - sum).max(0.0);
            // Where everybody can have ground, nobody waits in the town for a day's work.
            let country = if asks.folk.farmers(look) >= 1.0 { 1.0 } else { self.y.country[t] };
            for (trade, part) in [(self.field, country), (self.common, 1.0 - country)] {
                if let Some(w) = folk.iter_mut().find(|w| w.trade.is_some() && w.trade == trade) { w.share += over * part; }
            }
            let (home_pays, mut earned) = (home, 0.0);
            for w in folk.iter_mut() {
                let h = w.offers;
                let [other, kitchen] = [h.other * called, h.kitchen * busy];
                let mut out = SpentHours { house: h.house, bench: kitchen, hire: other, ..SpentHours::default() };
                let mut income = [other * common, kitchen * home, w.income[2]];
                if let Some(k) = w.trade {
                    let there = (w.share * h.own * n).max(1e-9);
                    let wants = [hire[k.index()], own_bench[k.index()]].map(|x| x * if asks.folk.quick(k) { 1.0 - by_others } else { 1.0 });
                    let less = (there / wants.iter().sum::<f64>().max(1e-9)).min(1.0);
                    let [away, home] = wants.map(|x| x * less / there * h.own);
                    if self.field == Some(k) { out.land += away } else { out.hire += away }
                    out.bench += home;
                    // Those evenings.
                    let spins = if self.field == Some(k) { evenings.min((h.own - away - home).max(0.0)) } else { 0.0 };
                    out.bench += spins;
                    // What their own ground leaves is theirs.
                    let left = if self.field == Some(k) { asks.land[t].owned.0 * self.y.pays_rent / (w.share * n).max(1e-9) } else { 0.0 };
                    let bench = if away + home > 0.0 { home / (away + home) } else { 0.0 };
                    income = [income[0] + (h.own * (1.0 - bench) - spins).max(0.0) * self.wages[k.index()], income[1] + h.own * bench * at_home(k.index()) + spins * home_pays, left];
                }
                w.income = income;
                if w.trade.is_some() { earned += w.share * income.iter().sum::<f64>(); }
                out.left = (w.hours.own + w.hours.other + w.hours.kitchen - out.bench - out.hire - out.land).max(0.0);
                w.spent = out;
            }
            // Those at rest live on what those who work give up, by the law or for their parents.
            let [_, lives_on] = asks.folk.at_rest(look, TownId::new(t));
            let at_rest: f64 = folk.iter().filter(|w| w.lives == LivesOn::Savings).map(|w| w.share).sum();
            let gives = (at_rest * lives_on / earned.max(1e-9)).min(0.5);
            for w in folk.iter_mut() {
                if w.lives == LivesOn::Savings { w.income = [0.0, 0.0, gives * earned / at_rest.max(1e-9)]; } else if w.trade.is_some() { w.income = w.income.map(|x| x * (1.0 - gives)); }
            }
            sums.push(sum);
        }
        sums
    }

    /// Those who live from the land are of two kinds, which the ring need not tell apart: families with
    /// ground enough to live from, who do the work on what families hold, and those who hire
    /// themselves out for the rest. What the first live from is no wage.
    pub(super) fn farmers_and_hands(&self, t: usize, w: &Living) -> Vec<Living> {
        let (part, own) = (self.asks.folk.farmers(self.look).clamp(0.0, 1.0), self.asks.land[t].own.clamp(0.0, 1.0));
        let (mut farmers, mut hands) = (w.clone(), w.clone());
        (farmers.trade, farmers.share, hands.share) = (None, w.share * part, w.share * (1.0 - part));
        // Nobody can do more than he has hours for: what is over the others do.
        let all = w.spent.land + w.spent.left;
        let theirs = (w.spent.land * own / part.max(1e-9)).clamp(((w.spent.land - all * (1.0 - part)) / part.max(1e-9)).clamp(0.0, all.max(0.0)), all.max(0.0));
        let others = (w.spent.land - theirs * part) / (1.0 - part).max(1e-9);
        (farmers.spent.land, farmers.spent.left) = (theirs, all - theirs);
        (hands.spent.land, hands.spent.left) = (others, all - others);
        // The rent of ground of their own is the farmers', and the hire of others is not.
        farmers.income = [0.0, w.income[0] + w.income[1] + w.income[2] / part.max(1e-9), 0.0];
        hands.income[2] = 0.0;
        [farmers, hands].into_iter().filter(|w| w.share > 0.0).collect()
    }
}
