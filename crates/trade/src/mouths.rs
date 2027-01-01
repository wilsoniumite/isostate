//! Who uses it in the end? What another load of a thing can bring, by those who eat it, burn it or build with it, and not by what one merchant
//! has just given another.
//!
//! In the spring of 1750 rye went from four pounds a tonne to eight hundred, and hardly anybody ate any. Each merchant saw what the
//! last market had paid in the next town, bought and carried it there; and there every buyer was a merchant who had seen the same of the town where it
//! came from. How *much* a town wanted they had always asked without one another ([`Common::wanted`]). What it *fetched* there they had not.
//!
//! A merchant of 1750 had a correspondent in every town he dealt with, who wrote him what millers, maltsters and bakers gave and how much of it lay in
//! the granaries. Dealers did buy of dealers, and corn went through several hands. But every hand knew of a mouth at the end of the way, and
//! whoever held more than the town would eat before the harvest knew that it would fall, and sold. So every evening is
//! reckoned, for all that met that day:
//!
//! * what it is **worth** in a town to those who use it there: what they paid ([`WareLine::use_paid`]), and more where many of them went without
//!   and had offered more, but no more than what was left on the stalls would have cost them; less the waiting and the rot until all is used that lies there already or is on the road and that will not be
//!   needed before there is new corn;
//! * and what it can **fetch** there at the most: that, or what it is worth in any other town, as far as news has come from it, less the way there.
//!
//! The second is made of the first alone, of all towns, and never of itself. So no hope is fed by a hope, whatever number of hands a load goes
//! through: a town in the middle, where nobody eats any, pays for it what it is worth at the end of the road less the road. Whatever the markets
//! say beyond that was paid by somebody who counts on another merchant, and no merchant goes by it (`common::goes_for`, `sack`).

use crate::common::Common;
use base::*;
use board::{Hears, LivesOn, Look, Night, OffLand, TownLine, WareLine, WaresPage};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// The cheapest way from one town to another, by whatever towns lie between: pounds for a tonne, and days on the road.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Far { pub to: TownId, pub tonne: f32, pub days: f32 }


impl Common {
    /// Every morning, when it is known what carriers ask: from a seventh of the towns, and from every one that is new, the way to all others.
    pub fn how_far(&mut self, look: &Look) {
        let towns = self.asked.len();
        self.far.grow_to(towns, Vec::new());
        // What it takes from each to those next to it, by whoever does it for least.
        let next: Vec<Vec<Far>> = self.asked.iter().map(|row| row.iter().enumerate().filter_map(|(to, a)| {
            let (tonne, days) = a.as_ref()?.least()?;
            Some(Far { to: TownId::new(to), tonne: tonne as f32, days: days as f32 })
        }).collect()).collect();
        let today: Vec<TownId> = (0..towns).map(TownId::new).filter(|t| self.far[*t].is_empty() || (t.0 as i32 - look.day.0).rem_euclid(7) == 0).collect();
        let found: Vec<Vec<Far>> = today.par_iter().map(|t| all_from(&next, *t)).collect();
        for (t, far) in today.into_iter().zip(found) { self.far[t] = far; }
    }
}

/// The way from one town to all that can be reached, in their order, itself among them.
fn all_from(next: &[Vec<Far>], from: TownId) -> Vec<Far> {
    let mut best: Vec<Option<Far>> = vec![None; next.len()];
    // Pence are fine enough for the order, and whole numbers have one.
    let mut open = BinaryHeap::from([(Reverse(0i64), Reverse(from.0))]);
    best[from.index()] = Some(Far { to: from, tonne: 0.0, days: 0.0 });
    let mut done = vec![false; next.len()];
    while let Some((_, Reverse(at))) = open.pop() {
        let at = at as usize;
        if std::mem::replace(&mut done[at], true) { continue; }
        let Some(here) = best[at] else { continue };
        for n in &next[at] {
            let there = Far { to: n.to, tonne: here.tonne + n.tonne, days: here.days + n.days };
            if done[n.to.index()] || best[n.to.index()].is_some_and(|b| b.tonne <= there.tonne) { continue; }
            best[n.to.index()] = Some(there);
            open.push((Reverse((there.tonne as f64 * 240.0) as i64), Reverse(n.to.0)));
        }
    }
    best.into_iter().flatten().collect()
}

/// What another load is worth to those who use it in this town: pounds for a measure. None where nobody has bought any to use and nobody asks for it.
fn worth(common: &Common, night: &Night, off_land: &Table<TownId, Vec<OffLand>>, town: TownId, good: GoodId, l: &WareLine) -> Option<f64> {
    let pounds = |p: Option<Price>| p.map(Price::to_f64).filter(|p| *p > 0.0);
    let offers = pounds(l.or_sown);
    let pays = match pounds(l.use_paid) {
        Some(paid) if offers.is_none_or(|o| o <= paid) => paid,
        // Some went without who had offered more than the others paid. That says as much as they would have bought, beside what the others bought: one man who
        // would give six hundred pounds for the valve of a pump made everybody send pumps there, a hundred and fifty of which lay unsold in the shops.
        Some(paid) => {
            let (lacks, had) = (l.lacking_at(l.lacking_here(), paid), l.to_use.max(l.use_usual).to_f64());
            let share = if lacks.is_some() { lacks / (lacks + had) } else { 0.0 };
            paid * maths::pow(judging::would_pay(offers, Some(paid))? / paid, share)
        }
        None => judging::would_pay(Some(offers?), pounds(l.short_at))?,
    };
    // Where some was left on the stalls everybody who uses it could have had more of it for that, and did not want it. What was paid in the spring, when every new
    // printer fitted out his shop, says nothing any more in autumn.
    let pays = pounds(l.next).map_or(pays, |left| pays.min(left));
    // What lies there, for how many weeks that is, and when there is more. What stands in shops is sold when it is sold.
    let (lies, until) = match board::known_off_land(off_land, town, good) {
        Some(x) => (x.lies as f64, x.until as f64),
        None => (l.offered.a_week().0 + common.crowd(town, good).road, 1.0),
    };
    let a_week = l.used.max(l.to_use).max(l.use_usual).a_week().0;
    let over = if lies <= 0.0 { 0.0 } else { (lies / a_week.max(1e-12) - until).max(0.0) };
    let loses = night.givens.get(&cost::WAITING) + rate::YEAR * night.facts.goods[good].spoils_a_day;
    Some(pays * maths::exp(-(loses * over / rate::WEEKS_IN_YEAR).min(100.0)))
}

/// Every evening, when the lines of the day are written.
pub(crate) fn post(common: &Common, night: &Night, wares: &mut WaresPage, towns: &Table<TownId, TownLine>, off_land: &Table<TownId, Vec<OffLand>>, hears: Hears) {
    let towns: Vec<TownId> = towns.iter().filter(|(t, l)| l.gone.is_none() && t.index() < wares.rows()).map(|t| t.0).collect();
    let goods: Vec<(GoodId, WareId)> = night.facts.find.good_ware.iter().map(|(g, w)| (g, *w)).filter(|(g, _)| common.deals_in(*g)).collect();
    let met = |l: &WareLine| l.met == night.day;
    let price = |p: Option<f64>| p.map(|p| Price::from_f64(p).max(Price(1)));
    let all: &WaresPage = wares;
    let worths: Vec<Vec<(TownId, Option<f64>)>> = goods.par_iter().map(|(g, w)| towns.iter().filter(|t| met(&all[(**t, *w)])).map(|t| (*t, worth(common, night, off_land, *t, *g, &all[(*t, *w)]))).collect()).collect();
    for ((_, w), row) in goods.iter().zip(&worths) {
        for (t, pays) in row { wares.worth(*t, *w, price(*pays)); }
    }
    let all: &WaresPage = wares;
    // Every other town that can be reached from each, and the last day of which anybody in trade knows here how things stood there.
    let far: Vec<(TownId, Vec<(Far, Day)>)> = towns.iter().map(|t| {
        let others = common.far.get(*t).into_iter().flatten().filter(|f| f.to != *t && f.to.index() < all.rows());
        (*t, others.map(|f| (*f, hears.told_until(*t, LivesOn::Business, f.to, f.days as f64))).collect())
    }).collect();
    let brings: Vec<Vec<(TownId, Option<f64>)>> = goods.par_iter().map(|(g, w)| {
        let (pays_t, spoils) = (common.pays_t[*g] as f64, night.facts.goods[*g].spoils_a_day);
        far.iter().filter(|(t, _)| met(&all[(*t, *w)])).map(|(t, far)| {
            let t = *t;
            let there = far.iter().filter(|(f, _)| !common.is_forbidden(f.to, *g)).filter_map(|(f, until)| {
                let heard = hears.ware_as_of(f.to, *w, *until);
                // In the first weeks no letter has come yet, and everybody goes by what has been so for years.
                let worth = heard.worth.or(all[(f.to, *w)].worth.filter(|_| heard == WareLine::default()))?.to_f64();
                Some(worth * maths::exp(-spoils * f.days as f64) - f.tonne as f64 * pays_t)
            });
            let l = &all[(t, *w)];
            let best = there.chain(l.worth.map(Price::to_f64)).max_by(f64::total_cmp).map(|b| b.max(0.0));
            // Only merchants have had any of it, and nobody is known who would use it.
            (t, best.or((l.sold.is_some() && !l.used.is_some()).then_some(0.0)))
        }).collect()
    }).collect();
    for ((_, w), row) in goods.iter().zip(&brings) {
        for (t, b) in row { wares.fetches(*t, *w, price(*b)); }
    }
}

/// What a sack goes for in a town, as far as somebody stands behind it who uses it there or further on.
pub(crate) fn as_far_as_used(l: &WareLine, goes: f64) -> f64 { l.fetches.map_or(goes, |f| goes.min(f.to_f64())) }

/// Of all that merchants buy in a town, the part that does not leave it again: it goes from one shelf to another in the same street, and neither of them has a
/// customer more for it.
pub(crate) fn stays_here(l: &WareLine) -> f64 { if l.carried.is_some() { (1.0 - l.went.to_f64() / l.carried.to_f64()).clamp(0.0, 1.0) } else { 0.0 } }
