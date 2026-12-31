//! Where a village sells, and its fields with it.
//!
//! Whoever works a field has his house in the village next to it or on the farm itself, and takes to market on one cart what all his fields have borne. So
//! no field chooses a market by itself: a village does, with all that belongs to it ([`board::Board::belongs`]), and a field next to a town sells there. Only a
//! farm that lies by itself, further from any village than one is from the next, decides alone.
//!
//! It is thought about once a year, when the harvest is in and the rent is due, and by all villages and farms of a town within one evening: by what
//! all their fields would leave in each market at the prices of ordinary years, less what the way there costs everybody who lives out there. Nobody changes the
//! market where he is known for a little more, and nobody twice within two years.
//!
//! They hear of one another. What so many more bring to a market will fetch less there, and what is left where they sell now will fetch more; so whoever gains most by it
//! goes first, and it ends when the next would gain no more. When each reckoned as if it alone went, half of the land of a town went over in one evening after a cheap year.
//!
//! Until 29 December 2026 every tract decided for itself, each on a day of its own, by the prices of the season. As all of them had sold in one market for
//! two years by the end of 1751, from then on some field changed its market on nearly every day, five hundred to two thousand in a year, and every time all who live from the land in both
//! towns were cut in two and put together again.

use crate::Fields;
use crate::choose::{self, Eye};
use crate::given::*;
use crate::plot::*;
use crate::town::TownFarm;
use base::*;
use board::{Look, Tray};
use rayon::prelude::*;
use std::collections::BTreeMap;

/// Is this the evening on which the villages of a town think about where to sell? Some weeks after most of their bread has come in, each town on an evening of its own.
fn is_it(look: &Look, tf: &TownFarm) -> bool {
    if tf.small.reaps == NONE { return look.turn(tf.key, 365, "where to sell"); }
    let wait = look.given(&AFTER_HARVEST_DAYS);
    let own = look.chance.who(tf.key).why("where to sell").between(wait, 2.0 * wait) as i32;
    // What most of their bread is may change from year to year, and with it the month in which it comes in: some years the evening came three times, and some years never. So
    // they think as soon as it has come and half a year lies between this time and the last.
    let since = (look.day.of_year() - tf.small.reaps as i32 - own).rem_euclid(calendar::DAYS_IN_YEAR);
    let half = calendar::DAYS_IN_YEAR / 2;
    tf.asked_where.map_or(since == 0, |last| since < half && look.day - last > half)
}

/// What a village knows of a market when it thinks about where to sell: pounds a year that all its fields would leave there less what the way costs everybody who lives out there, pounds
/// for which all of it would go, and what a farmed hectare of each field would leave, which stands on its card beside the rent.
struct There { town: usize, leaves: f64, sold: f64, each: Vec<f64> }

/// A village with its fields, or a farm by itself: the tract on which the houses stand, those that are farmed, and what they know of the markets within reach.
struct Village { at: usize, fields: Vec<usize>, farmed: Vec<usize>, now: TownId, knows: Vec<There> }

/// How many times what it fetches now everything will fetch in a market to which in place of so many pounds in a year (`was`) so many come. The town spends on more of it no more than it did
/// on less; and whoever lives in the villages eats of his own, there as here.
fn fetches(was: f64, now: f64) -> f64 { was.max(1.0) / now.max(0.01 * was.max(1.0)) }

pub(crate) fn evening(f: &mut Fields, look: &Look, tray: &mut Tray) {
    let today: Vec<bool> = f.towns.iter().map(|tf| tf.alive && is_it(look, tf)).collect();
    if !today.iter().any(|t| *t) { return; }
    for (tf, _) in f.towns.iter_mut().zip(&today).filter(|x| *x.1) { tf.asked_where = Some(look.day); }
    // By the tract on which the houses stand.
    let mut fields: BTreeMap<usize, (TownId, Vec<usize>)> = BTreeMap::new();
    // Pounds for which the land sells in a year in each market.
    let mut was = vec![0.0f64; f.towns.len()];
    for (i, farm) in f.farms.iter().enumerate().filter(|x| !x.1.gone) {
        if let Some(t) = was.get_mut(f.town_of[i] as usize) { *t += (farm.parts[0] * farmed(&f.ground[i])).max(0.0) as f64; }
        let id = TractId(i as u32);
        let own = (f.town_of[i] != NOWHERE).then_some(TownId(f.town_of[i]));
        let next = look.board.belongs.get(id).copied().flatten().map(|v| &look.board.villages[v]);
        // Next to a town nobody has a choice. Whoever took up ground there from elsewhere has sold where he came from, and sells here from now on like his neighbours.
        if let Some(market) = next.and_then(|v| v.market) {
            if let Some(from) = own.filter(|t| *t != market && today.get(t.index()) == Some(&true)) && f.towns.get(market.index()).is_some_and(|t| t.alive) { tray.call(choose::moved(i, Some(from), market)); }
            continue;
        }
        let Some(now) = next.map_or(own, |v| v.town) else { continue };
        if today.get(now.index()) == Some(&true) { fields.entry(look.board.asked_for(id).index()).or_insert_with(|| (now, Vec::new())).1.push(i); }
    }
    let fields: Vec<(usize, (TownId, Vec<usize>))> = fields.into_iter().collect();
    let mut villages: Vec<Village> = { let f = &*f; fields.into_par_iter().map(|(at, (now, list))| Village::of(f, look, at, now, list)).collect() };
    villages.sort_by(|a, b| b.gains().total_cmp(&a.gains()).then(a.at.cmp(&b.at)));
    let mut now = was.clone();
    for v in villages {
        let to = v.chooses(f, look, &was, &mut now);
        for (n, i) in v.farmed.iter().enumerate() {
            let next = v.knows.iter().filter(|t| t.town != to.index()).max_by(|a, b| a.each[n].total_cmp(&b.each[n]).then(b.town.cmp(&a.town)));
            f.farms[*i].beside = next.map(|t| (TownId(t.town as u32), t.each[n] as f32));
        }
        // Told today and carried out by everybody tomorrow. What nobody farms goes the way of the village itself (`towns`).
        let from = |i: usize| (f.town_of[i] != NOWHERE).then_some(TownId(f.town_of[i]));
        for i in v.fields.iter().copied().filter(|i| from(*i).is_some_and(|t| t != to)) { tray.call(choose::moved(i, from(i), to)); }
        if to != v.now && from(v.at).is_none() { tray.call(choose::moved(v.at, Some(v.now), to)); }
    }
}

impl Village {
    fn of(f: &Fields, look: &Look, at: usize, now: TownId, fields: Vec<usize>) -> Village {
        let mut v = Village { at, farmed: fields.iter().copied().filter(|i| farmed(&f.ground[*i]) >= 1.0).collect(), fields, now, knows: Vec::new() };
        for (to, _) in choose::markets(f, look, at, Some(now)) {
            let road = |i: usize| choose::road_to(f, look, i, TownId(to as u32));
            let mut there = There { town: to, leaves: 0.0, sold: 0.0, each: Vec::with_capacity(v.farmed.len()) };
            for i in &v.farmed {
                let r = Eye::of(f, look, *i).in_ordinary_years(to, road(*i));
                there.leaves += r.worth;
                there.sold += choose::sells(&r, &f.ground[*i]);
                there.each.push(choose::of_the_farmed(&r, look, &f.ground[*i]).leaves() / farmed(&f.ground[*i]) as f64);
            }
            for i in &v.fields { there.leaves -= choose::errands(f, look, *i, now, road(*i).km as f64); }
            v.knows.push(there);
        }
        v
    }

    fn here(&self) -> Option<&There> { self.knows.iter().find(|t| t.town == self.now.index()) }

    /// How much more the best market would leave than this one, as a share of all that they sell.
    fn gains(&self) -> f64 {
        let Some(here) = self.here() else { return f64::INFINITY };
        (self.knows.iter().map(|t| t.leaves).fold(f64::NEG_INFINITY, f64::max) - here.leaves) / here.sold.max(1.0)
    }

    /// Where it sells from tomorrow, now that those have spoken who gain more by it.
    fn chooses(&self, f: &Fields, look: &Look, was: &[f64], now: &mut [f64]) -> TownId {
        let settled = look.day - f.farms[self.at].sells_since > look.given(&MARKET_KEPT_DAYS) as i32;
        let leaves = |t: &There| t.leaves + t.sold * (fetches(was[t.town], now[t.town] + if t.town == self.now.index() { 0.0 } else { t.sold }) - 1.0);
        let Some(best) = self.knows.iter().max_by(|a, b| leaves(a).total_cmp(&leaves(b)).then(b.town.cmp(&a.town))) else { return self.now };
        // How much better is a share of all that they sell. What is left to them of it is a small rest of two large sums and
        // often next to nothing, and a share of nothing would send a whole village thirty kilometres further for a few shillings.
        if self.here().is_some_and(|here| !settled || leaves(best) < leaves(here) + look.given(&MARKET_WORTH) * here.sold.max(1.0)) { return self.now; }
        now[self.now.index()] -= self.here().map_or(best.sold, |h| h.sold);
        now[best.town] += best.sold;
        TownId(best.town as u32)
    }
}
