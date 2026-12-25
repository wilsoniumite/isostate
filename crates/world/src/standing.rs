//! The bargains that an old country opens with (design page 15; `TREATIES.md`, 112).
//!
//! On the first morning of a country that has stood for centuries nobody goes from door to door for
//! work: a farm has its servants by the year and its threshers for the winter, a mill its miller's
//! men, a hall its clerk. How many hours each trade is hired for is in the plan of the first day.
//! Whoever keeps hands says how many the plan gives him ([`board::Part::engage`]), whoever goes out
//! to work says what he has, and here they are brought together, once.
//!
//! It is no market. Nobody haggles: the wage is the one that the plan was made with. Where there are
//! more hands than places everybody has as large a part of his hours at work as the next one, since
//! in every village some are hired and some wait; where there are fewer each place has so much less.
//! The bargains were struck on all the days of the year before, so they run out on as many, and
//! wages are paid on different weekdays.
//!
//! Families live in their rooms in the same way, by leases that began in one year or another ([`house`]).

use crate::World;
use crate::market_day::in_order;
use crate::paid::key_of;
use crate::parts::{MANY, take_calls};
use crate::wares::Met;
use base::*;
use board::{Done, Happening, Opening, TradeDone};
use books::{BookAct, BookDone, Deal, Leased, Terms};
use facts::Ware;
use market::{Ask, Bid};
use std::collections::BTreeMap;

/// Days between two paydays, and between two rents.
const WEEK: i32 = 7;
const MONTH: i32 = 30;

/// What stands at one stall: whoever hires, with hours a day, and whoever has some; or whoever looks for
/// rooms, and whoever lets some.
struct Stall { town: TownId, ware: WareId, places: Vec<(Bid, i64)>, hands: Vec<(Ask, i64)> }

/// A bargain that has stood for a while.
struct Struck { ware: WareId, town: TownId, bid: Bid, ask: Ask, much: Amount, price: Price }

impl World {
    /// One more round of the evening on which a country is laid out: what everybody wanted done
    /// about it is done, and heard.
    pub(crate) fn once_more(&mut self, news: &mut Vec<Happening>) {
        let mut trays = std::mem::take(&mut self.carried);
        let mut done = Done::default();
        done.calls.append(&mut self.calls);
        let mut tomorrow = Vec::new();
        take_calls(&mut trays, &mut tomorrow);
        trays.iter_mut().for_each(|t| news.append(&mut t.tells));
        self.carry_out(&mut trays, &mut done);
        self.evening(done, tomorrow, news, true);
    }

    /// What a usual month has looked like on the markets of an old country, by the plan of its first day.
    /// Whoever reads the board tomorrow morning sees what has been sold, made, used and brought there for
    /// as long as anybody remembers, and prices are remembered from some of those months. What
    /// farmers eat and burn of their own never came to market.
    pub(crate) fn usual_months(&mut self, opening: &Opening) {
        const WEEKS: f64 = 365.0 / 7.0;
        let goods = self.facts.goods.len();
        for (t, year) in opening.year.iter().enumerate() {
            let town = TownId::new(t);
            let heads = opening.towns.get(t).map_or(0.0, |f| (f.people + f.country_people) as f64);
            let row = |list: &[(GoodId, f64)]| { let mut out = vec![0.0f64; goods]; for (g, n) in list { out[g.index()] += n / WEEKS; } out };
            let (uses, makes) = (row(&year.uses), row(&year.makes));
            let came = row(&year.comes.iter().map(|c| (c.0, c.2)).collect::<Vec<_>>());
            let mut went = vec![0.0f64; goods];
            for other in &opening.year { for (g, from, n) in &other.comes { if *from == town { went[g.index()] += n / WEEKS; } } }
            // Those who have ground enough to live from.
            let mut own = vec![0.0f64; goods];
            for f in year.folk.iter().filter(|f| f.lives == board::LivesOn::Land && f.trade.is_none()) { for (g, n) in &f.uses { own[g.index()] += n * f.share * heads / WEEKS; } }
            let off_the_land: Vec<bool> = { let mut out = vec![false; goods]; for (g, _) in &year.land { out[g.index()] = true; } out };
            for g in 0..goods {
                if uses[g] <= 0.0 && makes[g] <= 0.0 { continue; }
                // Nobody uses what is not there.
                let used = uses[g].min(makes[g] + came[g]);
                let sold = (used - if off_the_land[g] { own[g].min(used) } else { 0.0 } + went[g]).max(0.0);
                let ware = self.facts.find.good_ware[GoodId::new(g)];
                let line = &mut self.board.wares[(town, ware)];
                line.raw = self.facts.find.raw[GoodId::new(g)];
                self.figures.stands_good(line, town, ware, sold, [makes[g], used, came[g], went[g]], self.day, self.givens.get(&judging::REMEMBERS));
            }
        }
    }

    /// Everybody has the hands in his pay that the plan gives him.
    pub(crate) fn standing_jobs(&mut self, opening: &Opening, news: &mut Vec<Happening>) {
        let mut trays: Vec<board::Tray> = (0..MANY).map(|_| board::Tray::new()).collect();
        {
            let look = look!(self);
            cost::make_ready(&look);
            self.parts.engage(&look, opening, &mut trays);
        }
        self.old_debts(&trays);
        let mut trades = Vec::new();
        self.settle_stalls(&trays, &mut trades);
        // Everybody lives where his work is, so the rooms come when it stands in the books who works for whom.
        let mut homes: Vec<board::Tray> = (0..MANY).map(|_| board::Tray::new()).collect();
        self.parts.house(&look!(self), opening, &mut homes);
        self.settle_stalls(&homes, &mut trades);
        trays.append(&mut homes);
        let mut done = Done::default();
        done.calls.append(&mut self.calls);
        in_order(&trades, |t| books::key_of_party(t.buyer).0, &mut self.bench.marks, &mut done.trades);
        // What else they put there is carried out with the rest of the evening.
        trays.append(&mut self.carried);
        let mut tomorrow = Vec::new();
        take_calls(&mut trays, &mut tomorrow);
        trays.iter_mut().for_each(|t| news.append(&mut t.tells));
        self.carry_out(&mut trays, &mut done);
        self.evening(done, tomorrow, news, true);
    }

    /// Brings those together who have put something about hours or rooms on these trays, and writes down what they have agreed on.
    fn settle_stalls(&mut self, trays: &[board::Tray], trades: &mut Vec<TradeDone>) {
        let luck = Chance::new(self.seed).on(self.day).why("who works for whom");
        for s in self.stalls(trays) {
            let here = luck.who(self.board.towns[s.town].key).who(self.facts.ware_key(s.ware));
            let (struck, met) = if let Ware::Hours(trade) = self.facts.wares[s.ware] {
                let look = look!(self);
                bring_together(&s, Price::from_f64(cost::wage(&look, s.town, trade)).max(Price(1)), here)
            } else {
                house(&s, here)
            };
            for one in struck {
                if let Some(done) = self.write_down_old(one, luck) { trades.push(done); }
            }
            let line = &mut self.board.wares[(s.town, s.ware)];
            self.figures.stands(line, s.town, s.ware, &met, self.day, self.givens.get(&judging::REMEMBERS));
        }
    }

    /// All that was put on the trays about hours and rooms, by town and trade.
    fn stalls(&self, trays: &[board::Tray]) -> Vec<Stall> {
        let mut out: BTreeMap<(TownId, WareId), Stall> = BTreeMap::new();
        let hours = |town: TownId, ware: WareId| matches!(self.facts.wares.get(ware), Some(Ware::Hours(_) | Ware::Room(_))) && self.board.towns.get(town).is_some();
        let new = |town, ware| Stall { town, ware, places: Vec::new(), hands: Vec::new() };
        for (town, ware, bid) in trays.iter().flat_map(|t| &t.bids).filter(|b| hours(b.0, b.1)) {
            let much: i64 = bid.steps.iter().map(|s| s.1.0.max(0)).sum();
            if much > 0 { out.entry((*town, *ware)).or_insert_with(|| new(*town, *ware)).places.push((*bid, much)); }
        }
        for (town, ware, ask) in trays.iter().flat_map(|t| &t.asks).filter(|a| hours(a.0, a.1) && a.2.amount.is_some()) {
            out.entry((*town, *ware)).or_insert_with(|| new(*town, *ware)).hands.push((*ask, ask.amount.0));
        }
        out.into_values().collect()
    }

    /// Enters a bargain in the books as if it had stood for some weeks.
    fn write_down_old(&mut self, one: Struck, luck: Chance) -> Option<TradeDone> {
        let key = key_of(&self.board, one.bid.who).and(key_of(&self.board, one.ask.who).0).and(one.ware.0 as u64).and(one.bid.days as u64);
        let key = if let Some(Leased::Rooms { street, .. }) = one.ask.what { key.and(self.land.streets.get(street)?.key.0) } else { key };
        let luck = luck.who(key);
        let (every, terms) = match self.facts.wares[one.ware] {
            Ware::Hours(trade) => (WEEK, Terms::Job { trade, hours_a_day: one.much, wage: one.price }),
            Ware::Room(_) => {
                let Some(Leased::Rooms { street, .. }) = one.ask.what else { return None };
                (MONTH, Terms::Lease { what: Leased::Rooms { street, rooms: (one.much.0 / ONE) as u32 }, a_month: one.price.of(one.much) })
            }
            _ => return None,
        };
        let deal = Deal {
            key,
            from: one.bid.who,
            from_purse: one.bid.purse,
            to: one.ask.who,
            to_purse: one.ask.purse,
            terms,
            since: self.day - luck.why("payday").below(every as u64) as i32,
            // Of bargains that are struck anew as they run out as many end on one day as on another.
            until: (one.bid.days > 0).then(|| self.day + 1 + (luck.why("how long it still runs").unit() * one.bid.days as f64) as i32),
            every,
            behind: Coin::NONE,
            missed: 0,
            ended: None,
        };
        let BookDone::Agreed(id) = self.books.act(BookAct::Agree(deal), self.day) else { return None };
        Some(TradeDone { town: one.town, ware: one.ware, buyer: one.bid.who, seller: one.ask.who, amount: one.much, coin: one.price.of(one.much), later: Coin::NONE, deal: Some(id) })
    }
}

/// Who lives where in one town: landlords and tenants each stand in the order in which they were named,
/// from the market place out to the last village. Where there are fewer rooms than all of them together
/// would have, everybody has so many less; where there are more the last ones stand empty. Rooms are let
/// whole.
fn house(s: &Stall, luck: Chance) -> (Vec<Struck>, Met) {
    let (wanted, there): (i64, i64) = (s.places.iter().map(|p| p.1).sum(), s.hands.iter().map(|h| h.1 / ONE).sum());
    let share = (there as f64 * ONE as f64 / wanted.max(1) as f64).min(1.0);
    let mut struck: Vec<Struck> = Vec::new();
    let mut rooms = s.hands.iter().map(|h| (h.0, h.1 / ONE));
    let mut room = rooms.next();
    let (mut let_out, mut again, mut price) = (0i64, 0.0, None);
    for (n, (bid, much)) in s.places.iter().enumerate() {
        let wish = *much as f64 * share / ONE as f64;
        let mut open = wish as i64 + i64::from(luck.why("one room more").nth(n as i64).happens(wish.fract()));
        price = price.or(Some(bid.steps[0].0));
        while open > 0 && let Some((ask, left)) = &mut room {
            let many = open.min(*left);
            // A landlord lives in a house of his own.
            if many > 0 && ask.who != bid.who {
                struck.push(Struck { ware: s.ware, town: s.town, bid: *bid, ask: *ask, much: Amount(many * ONE), price: bid.steps[0].0 });
                again += many as f64 * WEEK as f64 / bid.days.max(WEEK) as f64;
            }
            let_out += many;
            open -= many;
            *left -= many;
            if *left <= 0 { room = rooms.next(); }
        }
    }
    let again = Amount::from_f64(again);
    let lacks = Amount((wanted - there * ONE).max(0));
    (struck, Met { price, sold: again, unmet: Amount::NONE, kept: Amount::NONE, to_keep: Amount::NONE, short: lacks.min(again), offered: Amount((there - let_out) * ONE) + again, next: None, turned_away: None })
}

/// Who works for whom at one stall, and what a usual month there looks like.
fn bring_together(s: &Stall, wage: Price, luck: Chance) -> (Vec<Struck>, Met) {
    let (wanted, there): (i64, i64) = (s.places.iter().map(|p| p.1).sum(), s.hands.iter().map(|h| h.1).sum());
    let mut struck = Vec::new();
    let sold = wanted.min(there);
    let part = |n: i64, all: i64| if all > 0 { (n as i128 * sold as i128 / all as i128) as i64 } else { 0 };
    // Everybody in an order of luck, and each takes on whoever is next with hours left: so most have
    // few masters and most masters few bargains.
    let mut places: Vec<(u64, usize)> = s.places.iter().enumerate().map(|(n, p)| (luck.who(books::key_of_party(p.0.who)).why("place").nth(n as i64).draw(), n)).collect();
    let mut hands: Vec<(u64, usize)> = s.hands.iter().enumerate().map(|(n, h)| (luck.who(books::key_of_party(h.0.who)).why("hand").nth(n as i64).draw(), n)).collect();
    places.sort_unstable();
    hands.sort_unstable();
    let mut hands = hands.into_iter().map(|(_, n)| (n, part(s.hands[n].1, there))).filter(|h| h.1 > 0);
    let mut hand = hands.next();
    // What comes round again each week: a bargain that has run out is struck anew.
    let mut again = 0.0;
    for (_, p) in places {
        let (bid, hours) = &s.places[p];
        let mut open = part(*hours, wanted);
        while open > 0 && let Some((n, left)) = &mut hand {
            let ask = s.hands[*n].0;
            let hours = open.min(*left);
            // A quarter of an hour a day is nobody's bargain.
            if ask.who != bid.who && hours > ONE / 4 {
                struck.push(Struck { ware: s.ware, town: s.town, bid: *bid, ask, much: Amount(hours), price: wage });
                again += hours as f64 * WEEK as f64 / bid.days.max(WEEK) as f64;
            }
            open -= hours;
            *left -= hours;
            if *left <= 0 { hand = hands.next(); }
        }
    }
    let again = again as i64;
    let met = Met {
        price: Some(wage),
        sold: Amount(again),
        unmet: Amount((wanted - sold).max(0)),
        kept: Amount::NONE,
        to_keep: Amount::NONE,
        short: Amount((wanted - sold).max(0)),
        offered: Amount(there - sold + again),
        next: None,
        turned_away: None,
    };
    (struck, met)
}
