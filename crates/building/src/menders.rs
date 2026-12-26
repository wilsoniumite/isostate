//! Keeping up what stands. Every town has a menders' yard. Once a year the owner of a
//! hall, a station, a stretch of road or a row of houses pays it for a year's wear; the yard buys the slates
//! and hires the hands in the town's own markets, and works its orders off, the oldest
//! first. An owner who cannot pay falls behind, and what is long behind falls down.
//!
//! The yard asks what the work will cost and earns nothing. What prices took from it since
//! the last orders it adds to the next ones, and what they left over it takes off: so its
//! purse goes neither up nor down for long.

use crate::bill::{Stage, put, wear};
use crate::buying::{self, Buyer, Need, WEEKS_AHEAD};
use crate::project::{Job, share_by_hours, spend_hours, stands, tag};
use crate::{Building, SELF, given, prices};
use base::*;
use board::{HousesToMend, Look, RowToMend, Tray};
use books::{BookAct, Terms, Why};
use facts::Ware;
use land::GroundAct;
use market::Habit;
use serde::{Deserialize, Serialize};
use ways::WayAct;

/// Something that somebody keeps up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Minded { Link(LinkId), Site(SiteId), Net(u32), Wall(u32), Houses(StreetId, Party) }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Order {
    pub tag: u32,
    /// The day it was put to the owner.
    pub asked: Day,
    pub what: Minded,
    pub goods: Vec<(GoodId, f64)>,
    pub hours: Vec<(TradeId, f64)>,
    /// Pounds; how many years of wear it makes good; how much sounder a link gets.
    pub price: f64,
    pub years: f32,
    pub sounder: f32,
    /// Of houses, which of them, and how much less far gone they are when it is done.
    pub rows: Vec<RowToMend>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Menders {
    pub id: ProjectId,
    pub key: Key,
    pub town: TownId,
    pub since: Day,
    pub purse: Option<PurseId>,
    pub yard: Option<StoreId>,
    pub asked: Day,
    pub habit: Habit,
    /// Asked for and not yet paid; and paid, the oldest first.
    pub offers: Vec<Order>,
    pub orders: Vec<Order>,
    /// Everything that is still to go into the orders.
    pub goods: Vec<(GoodId, f64)>,
    pub hours: Vec<(TradeId, f64)>,
    pub jobs: Vec<Job>,
    pub rested: Vec<(TradeId, f64)>,
    /// What is going in today: of each good so much of all of it, and the hours' share.
    pub doing: Option<(Vec<(GoodId, f64)>, f64)>,
    /// Pounds of orders in the last year, gliding.
    pub a_year: f64,
    pub serial: u32,
}

const FIRST_ORDER: u32 = 100_000;

impl Menders {
    fn party(&self) -> Party { Party::Project(self.id) }

    /// What is still to be bought and paid, at today's prices.
    fn still_to_pay(&self, look: &Look) -> f64 {
        let has = |g: GoodId| self.yard.map_or(0.0, |y| look.books.has(y, g).to_f64());
        let goods: f64 = self.goods.iter().map(|(g, n)| prices::good(look, self.town, *g).unwrap_or(0.0) * (n - has(*g)).max(0.0)).sum();
        goods + self.hours.iter().map(|(t, h)| prices::wage(look, self.town, *t) * h).sum::<f64>()
    }

    /// Offers to make good so many years of wear, and asks the owner to pay.
    #[allow(clippy::too_many_arguments)]
    pub fn offer(&mut self, look: &Look, tray: &mut Tray, payer: Party, what: Minded, needs: &Stage, times: f64, years: f32, sounder: f32, rows: Vec<RowToMend>) {
        let Some(purse) = self.purse else { return };
        let Some(from) = prices::purse_of(look.books, payer, self.town) else { return };
        let mut goods = Vec::new();
        let mut price = 0.0;
        for (g, n) in &needs.goods {
            // What nobody can bring is mended with what there is.
            if let Some(p) = prices::good(look, self.town, *g) {
                goods.push((*g, n * times));
                price += p * n * times;
            }
        }
        let hours: Vec<(TradeId, f64)> = needs.hours.iter().map(|(t, h)| (*t, h * times)).collect();
        price += hours.iter().map(|(t, h)| prices::wage(look, self.town, *t) * h).sum::<f64>();
        if price <= 0.0 { return; }
        // Dearer than thought last year: a little more; cheaper: a little less.
        let owes = self.still_to_pay(look) - look.books.coin(purse).to_f64();
        let whole = price;
        let price = price * (1.0 + owes / self.a_year.max(price)).max(0.0);
        let most = Coin::from_f64(price);
        self.serial = (self.serial + 1) % 50_000;
        if most.is_none() {
            // What was paid for last year's slates and is left over mends this roof. Such orders were dropped: the yard sat on its coin,
            // since nobody had to pay it anything, and the houses fell down round it.
            let (lies, waits) = (look.books.coin(purse).to_f64(), self.still_to_pay(look));
            if lies - waits < whole { return; }
            goods.iter().for_each(|(g, n)| put(&mut self.goods, *g, *n));
            hours.iter().for_each(|(t, h)| put(&mut self.hours, *t, *h));
            self.a_year += whole;
            self.orders.push(Order { tag: FIRST_ORDER + self.serial, asked: look.day, what, goods, hours, price: whole, years, sounder, rows });
            return;
        }
        let order = Order { tag: FIRST_ORDER + self.serial, asked: look.day, what, goods, hours, price, years, sounder, rows };
        tray.book(self.party(), order.tag, BookAct::Pay { from, to: purse, most, why: mending(look) });
        self.offers.push(order);
    }

    /// An owner has paid, all or some of it.
    pub fn paid(&mut self, which: u32, coin: Coin) {
        let Some(i) = self.offers.iter().position(|o| o.tag == which) else { return };
        let mut o = self.offers.remove(i);
        let share = (coin.to_f64() / o.price).min(1.0);
        if share < 0.02 { return; }
        o.goods.iter_mut().for_each(|g| g.1 *= share);
        o.hours.iter_mut().for_each(|h| h.1 *= share);
        o.price *= share;
        o.years *= share as f32;
        o.sounder *= share as f32;
        for r in &mut o.rows {
            r.work *= share;
            r.by = r.by.map(|b| (b as f64 * share).round() as i32);
        }
        o.goods.iter().for_each(|(g, n)| put(&mut self.goods, *g, *n));
        o.hours.iter().for_each(|(t, h)| put(&mut self.hours, *t, *h));
        self.a_year += o.price;
        self.orders.push(o);
    }

    /// The yard of an old country on the evening on which it is laid out. What stands there takes so much
    /// mending in a `year`, and has always had it: some weeks of orders are paid and in hand, half of the
    /// slates for them lie in the yard, there is coin for the rest and for the wages, and the masons and
    /// carpenters who do it have been with the yard for a while.
    pub fn as_ever(&mut self, look: &Look, year: &board::Takes, tray: &mut Tray) {
        let (Some(purse), Some(yard)) = (self.purse, self.yard) else { return };
        let part = look.given(&given::MENDERS_WEEKS).max(1.0) / 52.0;
        let good = |g: GoodId| prices::good(look, self.town, g);
        let goods: Vec<(GoodId, f64)> = year.goods.iter().filter(|g| good(g.0).is_some()).map(|(g, n)| (*g, n * part)).collect();
        let hours: Vec<(TradeId, f64)> = year.hours.iter().map(|(t, h)| (*t, h * part)).collect();
        let stuff: f64 = goods.iter().map(|(g, n)| good(*g).unwrap_or(0.0) * n).sum();
        let work: f64 = hours.iter().map(|(t, h)| prices::wage(look, self.town, *t) * h).sum();
        // Whose houses they are does not matter any more: they are paid for.
        let Some((street, owner)) = look.land.streets.iter().find(|(_, s)| s.town == self.town && s.gone.is_none() && !s.houses.is_empty()).map(|(id, s)| (id, s.houses[0].owner)) else { return };
        if stuff + work <= 0.0 { return; }
        self.serial += 1;
        self.orders.push(Order { tag: FIRST_ORDER + self.serial, asked: look.day, what: Minded::Houses(street, owner), goods: goods.clone(), hours: hours.clone(), price: stuff + work, years: 0.0, sounder: 0.0, rows: Vec::new() });
        self.a_year = (stuff + work) / part;
        let lies: Vec<(GoodId, Amount)> = goods.iter().map(|(g, n)| (*g, Amount::from_f64(n * 0.5))).filter(|g| g.1.is_some()).collect();
        tray.book(self.party(), tag::OTHER, BookAct::Coin { purse, coin: Coin::from_f64(stuff * 0.5 + work) });
        if !lies.is_empty() { tray.book(self.party(), tag::OTHER, BookAct::Run { store: yard, takes: Vec::new(), gives: lies, why: Why::ByHand, rest: books::Rest::Usual }); }
        let none = (Price::default(), Amount::NONE);
        for (t, h) in &year.hours {
            let a_day = Amount::from_f64(h / cost::WORK_DAYS);
            if !a_day.is_some() { continue; }
            let steps = [(Price::from_f64(prices::wage(look, self.town, *t)), a_day), none, none, none];
            tray.bid(self.town, look.facts.ware(Ware::Hours(*t)), market::Bid { who: self.party(), purse, store: None, steps, spend: Coin::from_f64(work), days: look.given(&given::HIRED_DAYS) as i32, pledge: None });
        }
        (self.goods, self.hours) = (goods, hours);
    }

    /// A day at the yard. Tells what was finished that took no goods.
    pub fn act(&mut self, look: &Look, tray: &mut Tray) -> Vec<(Minded, f32)> {
        let mut done = Vec::new();
        if !prices::stands(look, self.town) { return done; }
        // Every offer had its answer on the evening of the day it was made, or of the next if it
        // was made in the evening, when somebody had called for the menders.
        self.offers.retain(|o| look.day - o.asked < 2);
        let (Some(purse), Some(yard)) = (self.purse, self.yard) else {
            if look.day - self.asked > 4 {
                tray.book(self.party(), tag::OPEN, BookAct::Open { owner: self.party(), town: self.town });
                self.asked = look.day;
            }
            return done;
        };
        let me = self.party();
        let weekday = look.day.of_week() as u64 == self.key.0 % 7;
        if weekday {
            self.jobs.retain(|j| stands(look, me, j));
            self.a_year *= 1.0 - 1.0 / 52.0;
            done = self.mend(look, tray, yard);
        }
        if self.orders.is_empty() { return done; }
        let week = prices::WEEK_DAYS;
        let spoken = 2.0 * week * self.jobs.iter().map(|j| j.a_day * j.wage).sum::<f64>();
        let free = (look.books.coin(purse).to_f64() - spoken).max(0.0);
        if free <= 0.0 { return done; }
        let all_in = look.given(&given::MENDERS_WEEKS).max(1.0);
        let needs: Vec<Need> = self.goods.iter().filter(|g| g.1 > 1e-6).map(|(g, n)| Need { good: *g, soon: WEEKS_AHEAD.map(|w| n * (w / all_in).min(1.0)), whole: *n, weeks_each: 0.0, holds_up: false }).collect();
        let by = Buyer { party: self.party(), town: self.town, purse, yard, habit: &self.habit };
        // A leaking roof can wait a week: nothing is lost by a dear one.
        buying::goods(look, tray, &by, &needs, free, 0.0);
        let wants: Vec<(TradeId, f64, f64)> = self
            .hours
            .iter()
            .map(|(t, h)| {
                let hired: f64 = self.jobs.iter().filter(|j| j.trade == *t && j.until - look.day > 6).map(|j| j.a_day).sum::<f64>() * week;
                (*t, (h / all_in - hired).max(0.0), h / all_in)
            })
            .collect();
        buying::hands(look, tray, &by, &wants, free, 0.0, look.luck(self.key, "how long hired"));
        done
    }

    /// The week's mending. A good that is wanting holds up only itself: the tiler works on
    /// when the glazier has no glass.
    fn mend(&mut self, look: &Look, tray: &mut Tray, yard: StoreId) -> Vec<(Minded, f32)> {
        if self.orders.is_empty() || self.doing.is_some() { return Vec::new(); }
        let hours = share_by_hours(&self.hours, &self.rested, 1.0, look.given(&given::MAKESHIFT));
        if hours <= 1e-6 { return Vec::new(); }
        let goods: Vec<(GoodId, f64)> = self.goods.iter().filter(|g| g.1 > 1e-6).map(|(g, n)| (*g, (look.books.has(yard, *g).to_f64() / n).min(hours))).collect();
        let takes: Vec<(GoodId, Amount)> = goods
            .iter()
            .map(|(g, share)| {
                let all = self.goods.iter().find(|x| x.0 == *g).map_or(0.0, |x| x.1);
                (*g, Amount::from_f64(all * share).min(look.books.has(yard, *g)))
            })
            .filter(|t| t.1.is_some())
            .collect();
        self.doing = Some((goods, hours));
        if takes.is_empty() { return self.did(look, tray, 1.0); }
        // The old gutter comes down when the new one goes up.
        let gives = look.board.leavings(takes.iter().map(|(g, a)| (*g, a.to_f64()))).into_iter().map(|(g, a)| (g, Amount::from_f64(a))).filter(|x| x.1.is_some()).collect();
        tray.book(self.party(), tag::USE, BookAct::Run { store: yard, takes, gives, why: Why::Built, rest: books::Rest::Replaces });
        Vec::new()
    }

    /// Goes through the orders by their worth, and says which are finished.
    pub fn did(&mut self, look: &Look, tray: &mut Tray, ran: f64) -> Vec<(Minded, f32)> {
        let Some((goods, hours)) = self.doing.take() else { return Vec::new() };
        let mut worth = 0.0;
        for (g, share) in goods {
            let Some(all) = self.goods.iter_mut().find(|x| x.0 == g) else { continue };
            worth += prices::good(look, self.town, g).unwrap_or(0.0) * all.1 * share * ran;
            all.1 *= 1.0 - share * ran;
        }
        let share = hours * ran;
        worth += self.hours.iter().map(|(t, h)| prices::wage(look, self.town, *t) * h * share).sum::<f64>();
        spend_hours(&mut self.rested, &self.hours, share, look.given(&given::MAKESHIFT));
        self.hours.iter_mut().for_each(|h| h.1 *= 1.0 - share);
        let keeps = look.given(&given::IDLE_KEEPS);
        self.rested.iter_mut().for_each(|h| h.1 *= keeps);

        let mut done = Vec::new();
        let mut finished = 0;
        for o in &mut self.orders {
            if o.price > worth {
                o.price -= worth;
                break;
            }
            worth -= o.price;
            finished += 1;
            done.push((o.what, o.years));
            if let Minded::Link(link) = o.what { tray.way(SELF, tag::OTHER, WayAct::Mend { link, by: o.sounder }); }
            if let Minded::Houses(street, _) = o.what {
                // If they have passed to somebody else meanwhile nobody finds them under this name,
                // and it was the new landlord's luck.
                for r in &o.rows { tray.ground(SELF, tag::OTHER, GroundAct::Wear { street, row: r.row, by: r.by.map(|b| -b) }); }
            }
        }
        self.orders.drain(..finished);
        if self.orders.is_empty() {
            // Odds and ends of old orders bind nobody.
            self.goods.clear();
            self.hours.clear();
        }
        done
    }

    pub fn bought(&mut self, look: &Look, trade: &board::TradeDone) {
        if let (Ware::Hours(t), Some(deal)) = (look.facts.wares[trade.ware], trade.deal) {
            let d = look.books.deal(deal);
            if let Terms::Job { hours_a_day, wage, .. } = &d.terms {
                let until = d.until.unwrap_or(look.day + look.given(&given::HIRED_DAYS) as i32);
                self.jobs.push(Job { deal, trade: t, a_day: hours_a_day.to_f64(), wage: wage.to_f64(), until });
            }
        }
    }
}

/// Under what name a payment for mending is entered: as mending bought.
fn mending(look: &Look) -> Why { look.facts.good("repair").map_or(Why::Founded, |g| Why::Bought(look.facts.ware(Ware::Good(g)))) }

impl Building {
    /// The menders of a town, called together when there is first something to mend.
    pub(crate) fn menders_of(&mut self, look: &Look, town: TownId, tray: &mut Tray) -> usize {
        if let Some(i) = self.menders.iter().position(|m| m.town == town) { return i; }
        let id = self.new_id();
        let key = look.board.towns.get(town).map_or(key_of("menders"), |t| t.key).and(key_of("menders").0);
        tray.book(Party::Project(id), tag::OPEN, BookAct::Open { owner: Party::Project(id), town });
        self.menders.push(Menders {
            id,
            key,
            town,
            since: look.day,
            purse: None,
            yard: None,
            asked: look.day,
            habit: Habit::draw(look.givens, look.chance.who(key).why("how a builder reckons"), look.given(&cost::WAITING), look.given(&given::PATIENCE_SPREAD)),
            offers: Vec::new(),
            orders: Vec::new(),
            goods: Vec::new(),
            hours: Vec::new(),
            jobs: Vec::new(),
            rested: Vec::new(),
            doing: None,
            a_year: 0.0,
            serial: 0,
        });
        self.fresh.push(id);
        self.menders.len() - 1
    }

    /// A landlord has looked at his houses in a street and wants them mended.
    pub(crate) fn mend_houses(&mut self, look: &Look, tray: &mut Tray, m: &HousesToMend) {
        if !prices::stands(look, m.town) { return; }
        let mut all = Stage { name: "upkeep".to_string(), weeks: 52.0, ..Stage::default() };
        for r in &m.rows {
            let Some(one) = self.wear_of_one(look, m.town, r.row.build, true, m.owner) else { continue };
            one.goods.iter().for_each(|(g, n)| put(&mut all.goods, *g, n * r.work));
            one.hours.iter().for_each(|(t, h)| put(&mut all.hours, *t, h * r.work));
        }
        let at = self.menders_of(look, m.town, tray);
        self.menders[at].offer(look, tray, m.owner, Minded::Houses(m.street, m.owner), &all, 1.0, 0.0, 0.0, m.rows.clone());
    }

    /// What one of a thing wears in a year in a town. Reckoned anew every few months, since
    /// slates and masons do not change their price from one street to the next.
    ///
    /// It matters whose it is. A council builds of what lasts, and its stone is mended with
    /// stone. Ways are of the same stuff for everybody: ask for those in nobody's name.
    pub(crate) fn wear_of_one(&mut self, look: &Look, town: TownId, build: BuildId, minded: bool, whose: Party) -> Option<Stage> {
        let key = (town, build, minded, matches!(whose, Party::Council(_) | Party::State));
        let old = self.wears.get(&key).filter(|w| look.day - w.0 < 120);
        if let Some(w) = old { return Some(w.1.clone()); }
        let new = wear(look, town, build, 1.0, minded, cost::patience_of(look, whose))?;
        self.wears.insert(key, (look.day, new.clone()));
        Some(new)
    }
}
