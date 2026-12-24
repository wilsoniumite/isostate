//! Looking round: once a month, on a day of their own, a merchant compares prices at home
//! with those in the towns near by, and begins to deal where a gap is worth the way.
//!
//! A gap in prices is seen by everybody. So each reckons how much more would close it, takes
//! off what is on the road already, and goes for a share: one of all who deal in it there,
//! themselves included. Those who look a week later see the shelves of those who looked first.

use crate::common::{Common, WEEKS_IN_MONTH, alive, line, price_of};
use crate::given::*;
use crate::house::{Desk, House, Out};
use crate::sack::{counter, keeping};
use base::*;
use board::{Look, WareLine};
use facts::Ware;

/// Something that might be worth beginning.
struct Gap {
    good: GoodId,
    /// Bought in the first town and sold in the second. One of the two is home.
    from: TownId,
    to: TownId,
    /// Measures a week, and pounds gained by it in a week.
    a_week: f64,
    gains: f64,
    lands_at: f64,
    fetches: f64,
    /// On the way.
    weeks: f64,
}

impl House {
    pub fn look_round(&mut self, look: &Look, common: &Common, out: &mut Out) {
        self.clear_shelves(look, out);
        let home = self.home();
        let near: Vec<TownId> = common.legs.get(home).map_or(Vec::new(), |l| {
            let mut t: Vec<TownId> = l.iter().map(|l| TownId(l.to)).filter(|t| alive(look, *t)).collect();
            t.sort();
            t.dedup();
            t
        });
        let mut found: Vec<Gap> = Vec::new();
        for f in self.families.clone() {
            let Some(family) = common.families.get(f as usize) else { continue };
            for &good in &family.goods {
                if !common.stirs[good] || common.is_forbidden(home, good) {
                    continue;
                }
                self.keep_for_season(look, common, good, out);
                let ware = look.facts.ware(Ware::Good(good));
                let here = line(look, home, ware);
                for &there in &near {
                    if common.is_forbidden(there, good) {
                        continue;
                    }
                    let away = line(look, there, ware);
                    found.extend(self.gap(look, common, good, home, &here, there, &away));
                    found.extend(self.gap(look, common, good, there, &away, home, &here));
                }
            }
        }
        found.sort_by(|a, b| b.gains.total_cmp(&a.gains).then((a.good, a.from, a.to).cmp(&(b.good, b.from, b.to))));
        found.truncate(look.given(&STARTS).max(0.0) as usize);
        for c in &found {
            self.begin(c, look, common, out);
        }
        self.try_something(look, common, &near, out);
    }

    /// Is a good so much dearer there than here that it pays to carry it, and how much of it?
    fn gap(&self, look: &Look, common: &Common, good: GoodId, from: TownId, here: &WareLine, to: TownId, there: &WareLine) -> Option<Gap> {
        // It has to be for sale here, not only quoted. Where nobody has bought any yet it can
        // be had for what the first who sells it asks.
        let costs = here.price.or(here.next).filter(|_| here.offered.is_some() || here.sold.is_some())?.to_f64();
        let fetches = there.price.and(there.going).or(there.price).or(there.turned_away)?.to_f64();
        if fetches <= costs || costs <= 0.0 {
            return None;
        }
        if self.desk_in(to).is_some_and(|d| self.find(good, d as u8).is_ok_and(|s| self.shelves[s].sells > 0.0)) {
            return None;
        }
        let way = common.way(look, from, to, good)?;
        let keeps = keeping(look, common, &self.habit, to, good, fetches);
        let lands_at = (costs + way.pounds) * (1.0 + keeps * (way.weeks + look.given(&SAFETY))) + counter(look, common, to, good);
        let asks = lands_at * (1.0 + self.habit.margin.max(0.0));
        let gap = fetches - asks;
        if gap <= 0.0 {
            return None;
        }
        // Each more sold there lowers the price there and raises it here. So much a week
        // makes a sack worth the same in both.
        let use_of = |l: &WareLine| (l.used.to_f64().max(l.sold.to_f64()) + l.lacking().to_f64()) / WEEKS_IN_MONTH;
        let bend = look.given(&BEND);
        let slope = |price: f64, uses: f64| price / (bend * uses.max(1e-9));
        let closes = gap / (slope(fetches, use_of(there)) + slope(costs, use_of(here).max(here.offered.to_f64() / WEEKS_IN_MONTH)));
        // And what was lacking there before the price climbed is missing beside that.
        let closes = closes + there.lacking().to_f64() / WEEKS_IN_MONTH;
        let crowd = common.crowd(to, good);
        let missing = closes - crowd.road / (way.weeks + 1.0);
        let a_week = look.given(&ENTRY) * missing / (crowd.shelves as f64 + 1.0);
        (a_week > 0.0).then_some(Gap { good, from, to, a_week, gains: gap * a_week, lands_at, fetches, weeks: way.weeks })
    }

    /// Puts up the shelves at both ends, and the desk if there is none.
    fn begin(&mut self, c: &Gap, look: &Look, common: &Common, out: &mut Out) {
        // Not more at a time than there is coin for: some weeks of it have to be paid for
        // before the first sack is sold.
        let weeks = 2.0 + look.given(&SAFETY);
        let coin = self.coin(look).to_f64() / look.given(&STARTS).max(1.0);
        let a_week = c.a_week.min(coin / (weeks * c.lands_at).max(1e-9));
        if a_week * c.fetches * weeks < look.given(&LOT_HOURS) * crate::common::wage(look, common, c.to, common.labourer) {
            // It would not pay for the waybill.
            return;
        }
        let from = self.desk_for(look, common, c.from, &mut out.tray);
        let to = self.desk_for(look, common, c.to, &mut out.tray);
        let buys = self.shelf_for(look, c.good, from as u8, &mut out.events);
        self.shelves[buys].buys = true;
        let sells = self.shelf_for(look, c.good, to as u8, &mut out.events);
        let s = &mut self.shelves[sells];
        s.sells = a_week as f32;
        s.worth = c.fetches as f32;
        s.want = (a_week * weeks) as f32;
        s.lead = (c.weeks + 1.0 / 7.0) as f32;
        if s.paid <= 0.0 {
            s.paid = c.lands_at as f32;
        }
        s.stirred = look.day;
        // The desk that buys has to have coin before its first market day.
        self.desks[from].outlay += (a_week * c.lands_at) as f32;
    }

    /// A good that comes in once a year is worth keeping at home, bought when there is much
    /// of it. Whoever begins goes for a share like everybody else.
    fn keep_for_season(&mut self, look: &Look, common: &Common, good: GoodId, out: &mut Out) {
        // A season is what lasts longer than any shelf would.
        if common.seasons.peak(good) < 4.0 * look.given(&SAFETY) || self.find(good, 0).is_ok_and(|s| self.shelves[s].sells > 0.0) {
            return;
        }
        let home = self.home();
        let l = line(look, home, look.facts.ware(Ware::Good(good)));
        let Some(price) = l.price else { return };
        let uses = l.used.to_f64().max(l.sold.to_f64()) / WEEKS_IN_MONTH;
        if uses <= 0.0 {
            return;
        }
        let share = look.given(&ENTRY) / (common.crowd(home, good).shelves as f64 + 1.0);
        let at = self.shelf_for(look, good, 0, &mut out.events);
        let s = &mut self.shelves[at];
        s.buys = true;
        s.sells = (uses * share) as f32;
        s.worth = price.to_f64() as f32;
    }

    /// Now and then something is tried that is sold at home and that nobody has offered over
    /// there. This is how a new good gets from town to town.
    fn try_something(&mut self, look: &Look, common: &Common, near: &[TownId], out: &mut Out) {
        let luck = look.luck(self.key, "try something");
        if near.is_empty() || !luck.nth(0).happens(look.given(&TRIES)) {
            return;
        }
        let home = self.home();
        let there = near[luck.nth(1).below(near.len() as u64) as usize];
        // What people might like, that can be bought here and has no price there.
        let goods: Vec<(GoodId, f64)> = self
            .families
            .iter()
            .filter_map(|f| common.families.get(*f as usize))
            .flat_map(|f| f.goods.iter().copied())
            .filter(|g| common.stirs[*g] && !look.facts.goods[*g].serves.is_empty() && !common.is_forbidden(home, *g) && !common.is_forbidden(there, *g))
            .filter(|g| price_of(look, there, *g).is_none())
            .filter_map(|g| Some((g, price_of(look, home, g)?)))
            .collect();
        if goods.is_empty() {
            return;
        }
        let (good, costs) = goods[luck.nth(2).below(goods.len() as u64) as usize];
        let Some(way) = common.way(look, home, there, good) else { return };
        let lands_at = costs + way.pounds + counter(look, common, there, good);
        let coin = self.coin(look).to_f64() * look.given(&TRIAL);
        let weeks = 2.0 + look.given(&SAFETY);
        let fetches = lands_at * (1.0 + 2.0 * self.habit.margin.max(0.0));
        let c = Gap { good, from: home, to: there, a_week: coin / (weeks * lands_at).max(1e-9), gains: 0.0, lands_at, fetches, weeks: way.weeks };
        self.begin(&c, look, common, out);
    }

    /// Takes down shelves on which nothing has moved for a long time.
    fn clear_shelves(&mut self, look: &Look, out: &mut Out) {
        let days = look.given(&GIVES_UP_DAYS) as i32;
        let mut at = 0;
        while at < self.shelves.len() {
            let s = self.shelves[at];
            let desk: &Desk = &self.desks[s.desk as usize];
            let empty = desk.store.is_none_or(|st| look.books.has(st, s.good).is_none());
            let quiet = look.day - s.stirred > days && s.road < 1e-6 && empty;
            if quiet && !self.trips.iter().any(|t| t.good == s.good && t.to == s.desk) {
                out.events.push(crate::house::Event::Shelf { town: desk.town, good: s.good, by: -1 });
                self.shelves.remove(at);
            } else {
                at += 1;
            }
        }
    }
}
