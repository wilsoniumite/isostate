//! Looking round: once a month, on a day of their own, a merchant compares prices at home
//! with those in the towns near by, and begins to deal where a gap is worth the way.
//!
//! Of the other town he knows what the last letter told, and that is days or weeks old (design page 22). So a gap between two
//! towns stays open longer where news is slow, and a cart may come too late.
//!
//! A gap in prices is seen by everybody. So each reckons how much more would close it, takes
//! off what is on the road already, and goes for a share: one of all who deal in it there,
//! themselves included. Those who look a week later see the shelves of those who looked first.
//!
//! Whoever sells a thing somewhere already looks at it no less than he who does not. A shelf that is
//! filled for the custom it has never finds out that ten times as much would sell there, nor that the
//! same thing lies cheaper in the next town but one. So he means to sell his share of what is missing
//! as well, a quarter of it each week ([`House::hears`]), and buys where it is cheap beside where he has always bought.
//!
//! How much one house can take in hand in a month goes by how many live from it. The few houses with which a
//! country begins stand for all the merchants of a town in one kind of goods.

use crate::common::{Common, WEEKS_IN_MONTH, goes_for, heard, line, price_of};
use crate::gaps::{Says, neighbours};
use crate::given::*;
use crate::house::{Desk, House, Out};
use crate::sack::{counter, keeping};
use base::*;
use board::{LivesOn, Look, WareLine};
use facts::Ware;

/// Something that might be worth beginning.
pub(crate) struct Gap {
    pub good: GoodId,
    /// Bought in the first town and sold in the second. One of the two is home.
    pub from: TownId,
    pub to: TownId,
    /// Measures a week, and pounds gained by it in a week.
    pub a_week: f64,
    pub gains: f64,
    pub lands_at: f64,
    pub fetches: f64,
    /// On the way.
    pub weeks: f64,
}

/// How much more a week would close a gap. Each more sold there lowers the price there and raises it
/// here. So much makes a sack worth the same in both.
///
/// `there` and `here` are what is used and what is lacking in a month ([`Common::wanted`]), `offered` what is for sale here.
///
/// `bends` says for both towns how much more is bought there when it grows cheaper ([`Common::bends`]).
pub(crate) fn closes(gap: f64, fetches: f64, there: [f64; 2], costs: f64, here: [f64; 2], offered: Amount, bends: [f64; 2]) -> f64 {
    let use_of = |l: [f64; 2]| (l[0] + l[1]) / WEEKS_IN_MONTH;
    let slope = |price: f64, uses: f64, bend: f64| price / (bend * uses.max(1e-9));
    let closes = gap / (slope(fetches, use_of(there), bends[0]) + slope(costs, use_of(here).max(offered.to_f64() / WEEKS_IN_MONTH), bends[1]));
    // And what was lacking there before the price climbed is missing beside that.
    closes + there[1] / WEEKS_IN_MONTH
}

impl House {
    pub fn look_round(&mut self, look: &Look, common: &Common, out: &mut Out) {
        self.clear_shelves(look, out);
        let home = self.home();
        let near = neighbours(common, look, home);
        for good in self.trades_in(common) {
            if common.stirs[good] && !common.is_forbidden(home, good) { self.keep_for_season(look, common, good, out); }
        }
        let mut found = self.finds(look, common, &near);
        found.truncate(self.starts(look, common));
        // The best of them first, each with a part of what there is to lay out.
        let mut coin = self.lays_out(look);
        for c in &found {
            coin -= self.begin(c, coin / look.given(&STARTS).max(1.0), look, common, out);
        }
        self.try_something(look, common, &near, out);
    }

    /// The goods it knows about.
    fn trades_in(&self, common: &Common) -> Vec<GoodId> { self.families.iter().filter_map(|f| common.families.get(*f as usize)).flat_map(|f| f.goods.iter().copied()).collect() }

    /// Does it bring a good from one town to another already?
    pub fn brings(&self, good: GoodId, from: TownId, to: TownId) -> bool {
        let shelf = |t: TownId| self.desk_in(t).and_then(|d| self.find(good, d as u8).ok()).map(|s| &self.shelves[s]);
        shelf(to).is_some_and(|s| s.sells > 0.0) && shelf(from).is_some_and(|s| s.buys)
    }

    /// On the day on which a good meets where it sells it. With every cart that comes home a merchant hears what the other
    /// market paid last week. So where he brings a thing already he need not wait until he looks round again: he
    /// means to sell a week's part more of it, or leaves it.
    pub fn hears(&mut self, at: usize, look: &Look, common: &Common) {
        let s = self.shelves[at];
        if s.sells <= 0.0 { return; }
        // Whoever has not half of what he means to have there gets nothing for meaning to have more: it is coin, carts or the corn itself that he lacks.
        if var("BM_BLOCK", 1.0) > 0.0 && self.lies(look, at) + s.road < 0.5 * s.want as f64 { return; }
        let to = self.desks[s.desk as usize].town;
        let home = self.home();
        let price = |t: TownId| heard(look, home, t, look.facts.ware(Ware::Good(s.good)));
        let there = price(to);
        let from: Vec<TownId> = self.shelves[self.of(s.good)].iter().filter(|o| o.buys && o.desk != s.desk && (o.desk == 0 || s.desk == 0)).map(|o| self.desks[o.desk as usize].town).collect();
        let best = from.into_iter().filter_map(|f| self.gap(look, common, s.good, f, &price(f), to, &there).ok()).max_by(|a, b| a.gains.total_cmp(&b.gains).then(b.from.cmp(&a.from)));
        let Some(g) = best else { return };
        let (papers, coin) = self.first_weeks(&g, self.lays_out(look) / look.given(&STARTS).max(1.0), look, common);
        if papers * coin < 1.0 { return; }
        self.shelves[at].sells += (g.a_week * coin * var("BM_PART", 1.0)) as f32;
        if var("BM_COIN", 1.0) > 0.0 && let Some(d) = self.desk_in(g.from) { self.desks[d].outlay += (g.a_week * coin * var("BM_PART", 1.0) * g.lands_at) as f32; }
    }

    /// Every gap between home and one of the towns near by that would pay it to begin something new, the best first.
    pub fn finds(&self, look: &Look, common: &Common, near: &[TownId]) -> Vec<Gap> {
        let home = self.home();
        let mut found: Vec<Gap> = Vec::new();
        for good in self.trades_in(common) {
            if !common.stirs[good] || common.is_forbidden(home, good) {
                continue;
            }
            let ware = look.facts.ware(Ware::Good(good));
            let here = line(look, home, ware);
            for &there in near {
                if common.is_forbidden(there, good) {
                    continue;
                }
                let away = heard(look, home, there, ware);
                if !self.brings(good, home, there) { found.extend(self.gap(look, common, good, home, &here, there, &away).ok()); }
                if !self.brings(good, there, home) { found.extend(self.gap(look, common, good, there, &away, home, &here).ok()); }
            }
        }
        found.sort_by(|a, b| b.gains.total_cmp(&a.gains).then((a.good, a.from, a.to).cmp(&(b.good, b.from, b.to))));
        found
    }

    /// Is a good so much dearer there than here that it pays to carry it, and how much of it? Or what
    /// speaks against it.
    #[allow(clippy::too_many_arguments)]
    pub fn gap(&self, look: &Look, common: &Common, good: GoodId, from: TownId, here: &WareLine, to: TownId, there: &WareLine) -> Result<Gap, Says> {
        // It has to be for sale here, not only quoted. Where nobody has bought any yet it can
        // be had for what the first who sells it asks.
        let costs = here.told.or(here.price).or(here.next).filter(|_| here.offered.is_some() || here.sold.is_some()).ok_or(Says::NoneOffered)?.to_f64();
        let fetches = goes_for(look, self.home(), good, there).ok_or(Says::NoPrice)?;
        if fetches <= costs || costs <= 0.0 {
            return Err(Says::WontLast);
        }
        let way = common.way(look, from, to, good, fetches).ok_or(Says::NoWay)?;
        let keeps = keeping(look, common, &self.habit, to, good, fetches);
        let safe = self.safe_new(look, common, to, good, fetches, costs + way.pounds);
        let lands_at = (costs + way.pounds) * (1.0 + keeps * (way.weeks + safe)) + counter(look, common, to, good);
        let asks = lands_at * (1.0 + self.habit.margin.max(0.0));
        let gap = fetches - asks;
        if gap <= 0.0 {
            return Err(Says::WontLast);
        }
        // Those who go without over there would buy at what he will ask.
        let (wants, uses) = (common.wanted(there, asks), common.wanted(here, costs));
        let closes = closes(gap, fetches, wants, costs, uses, here.offered, [common.bends(look, to, good, wants[0]), common.bends(look, from, good, uses[0])]);
        // More than all that is brought to market here nobody can carry off. Where a hundred would buy and one is for sale
        // it is a maker who is wanted, and not a cart.
        let closes = closes.min(here.offered.to_f64() / WEEKS_IN_MONTH);
        let coming = common.coming(look, self.home(), self.id, to, good, way.weeks);
        let a_week = if var("BM_OLD", 0.0) > 0.0 {
            let crowd = common.crowd(to, good);
            let missing = closes - crowd.road / (way.weeks + 1.0);
            // One of the shelves may be his own.
            let own = self.desk_in(to).is_some_and(|d| self.find(good, d as u8).is_ok());
            look.given(&ENTRY) * missing / (crowd.shelves as f64 + if own { 0.0 } else { 1.0 }).max(1.0)
        } else {
            let own = self.desk_in(to).is_some_and(|d| self.find(good, d as u8).is_ok());
            let shelves = common.crowd(to, good).shelves as f64 + if own { 0.0 } else { 1.0 };
            let part = if var("BM_SHELVES", 0.0) > 0.0 { 1.0 / shelves.max(1.0) } else { coming.part };
            look.given(&ENTRY) * (closes - coming.more) * part
        };
        if a_week <= 0.0 { return Err(Says::OthersAtIt); }
        Ok(Gap { good, from, to, a_week, gains: gap * a_week, lands_at, fetches, weeks: way.weeks })
    }

    /// How many new things it can take in hand in a month: so many for each family that lives by it.
    pub fn starts(&self, look: &Look, common: &Common) -> usize {
        let living = crate::common::wage(look, common, self.home(), common.labourer) * cost::year_hours(look, self.home());
        let brings: f64 = self.shelves.iter().map(|s| s.sells as f64 * s.worth as f64).sum::<f64>() * self.habit.margin.max(0.0) * crate::common::WEEKS_IN_YEAR;
        (look.given(&STARTS) * (brings / living.max(1e-9)).max(1.0)) as usize
    }

    /// Pounds that it can lay out on something new: its coin, and what others would let it have on trust.
    pub fn lays_out(&self, look: &Look) -> f64 {
        let t = &self.trust;
        let trusted = (t.a_month.to_f64() * t.days as f64 / 30.0).min(t.worth.to_f64()) - self.owes as f64;
        self.coin(look).to_f64() + trusted.max(0.0)
    }

    /// How many times over the first weeks of a new thing would pay for their waybill, and how much of them
    /// so much coin is enough for.
    pub fn first_weeks(&self, c: &Gap, coin: f64, look: &Look, common: &Common) -> (f64, f64) {
        let weeks = 2.0 + self.safe_new(look, common, c.to, c.good, c.fetches, c.lands_at);
        let papers = look.given(&LOT_HOURS) * crate::common::wage(look, common, c.to, common.labourer);
        (c.a_week * c.fetches * weeks / papers.max(1e-9), (coin / (weeks * c.lands_at * c.a_week).max(1e-9)).min(1.0))
    }

    /// Puts up the shelves at both ends, and the desk if there is none; or means to sell more on one that stands.
    /// Says how much coin it will take.
    fn begin(&mut self, c: &Gap, most: f64, look: &Look, common: &Common, out: &mut Out) -> f64 {
        // Not more at a time than there is coin for: some weeks of it have to be paid for
        // before the first sack is sold.
        let weeks = 2.0 + self.safe_new(look, common, c.to, c.good, c.fetches, c.lands_at);
        let (papers, coin) = self.first_weeks(c, most, look, common);
        let a_week = c.a_week * coin;
        if papers * coin < 1.0 {
            // It would not pay for the waybill.
            return 0.0;
        }
        let from = self.desk_for(look, common, c.from, &mut out.tray);
        let to = self.desk_for(look, common, c.to, &mut out.tray);
        let buys = self.shelf_for(look, c.good, from as u8, &mut out.events);
        self.shelves[buys].buys = true;
        let sells = self.shelf_for(look, c.good, to as u8, &mut out.events);
        let s = &mut self.shelves[sells];
        s.sells += a_week as f32;
        s.worth = c.fetches as f32;
        s.want += (a_week * weeks) as f32;
        s.asked += a_week * weeks;
        s.lead = s.lead.max((c.weeks + 1.0 / 7.0) as f32);
        if s.paid <= 0.0 {
            s.paid = c.lands_at as f32;
        }
        s.stirred = look.day;
        s.is_meant(look.day);
        // The desk that buys has to have coin before its first market day.
        self.desks[from].outlay += (a_week * c.lands_at) as f32;
        a_week * weeks * c.lands_at
    }

    /// A good that comes in once a year is worth keeping at home, bought when there is much
    /// of it. Whoever begins goes for a share like everybody else.
    fn keep_for_season(&mut self, look: &Look, common: &Common, good: GoodId, out: &mut Out) {
        if self.find(good, 0).is_ok_and(|s| self.shelves[s].sells > 0.0) { return; }
        let home = self.home();
        let l = line(look, home, look.facts.ware(Ware::Good(good)));
        let Some(price) = l.price else { return };
        // A season is what lasts longer than any shelf would.
        if common.seasons.peak(good) <= 2.0 * (2.0 + self.safe_new(look, common, home, good, price.to_f64(), price.to_f64())) { return; }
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
        // Of a town from which no news comes nobody can say what it lacks.
        if look.board.news_takes(home, LivesOn::Business, there).is_none() { return; }
        // What people might like, that can be bought here and has no price there, as far as is known.
        let goods: Vec<(GoodId, f64)> = self
            .families
            .iter()
            .filter_map(|f| common.families.get(*f as usize))
            .flat_map(|f| f.goods.iter().copied())
            .filter(|g| common.stirs[*g] && !look.facts.goods[*g].serves.is_empty() && !common.is_forbidden(home, *g) && !common.is_forbidden(there, *g))
            .filter(|g| heard(look, home, there, look.facts.ware(Ware::Good(*g))).price.is_none())
            .filter_map(|g| Some((g, price_of(look, home, g)?)))
            .collect();
        if goods.is_empty() {
            return;
        }
        let (good, costs) = goods[luck.nth(2).below(goods.len() as u64) as usize];
        // Nor where no cart is to be had for weeks: nothing would leave ([`House::send_on`]). The freight went by how long one waits, and a
        // carrier who had not used a way for years said a million years, and in the end one without end. That stood on the new
        // shelf as what the thing had cost, and the world stopped.
        let Some(way) = common.way(look, home, there, good, costs).filter(|w| w.waits <= look.given(&CLEARS_DAYS)) else { return };
        let lands_at = costs + way.pounds + counter(look, common, there, good);
        let coin = self.coin(look).to_f64() * look.given(&TRIAL);
        let fetches = lands_at * (1.0 + 2.0 * self.habit.margin.max(0.0));
        let weeks = 2.0 + self.safe_new(look, common, there, good, fetches, lands_at);
        let c = Gap { good, from: home, to: there, a_week: coin / (weeks * lands_at).max(1e-9), gains: 0.0, lands_at, fetches, weeks: way.weeks };
        self.begin(&c, coin, look, common, out);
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

pub(crate) fn var(name: &str, or: f64) -> f64 {
    static ALL: std::sync::OnceLock<Vec<(String, f64)>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| std::env::vars().filter(|v| v.0.starts_with("BM_")).filter_map(|v| Some((v.0, v.1.parse().ok()?))).collect()).iter().find(|v| v.0 == name).map_or(or, |v| v.1)
}
