//! What somebody sends for to another town because he stands still for want of it (`board::Order`).
//!
//! A master whose loom waits for yarn gives the carrier the order when he drives to the next market town, or writes there. Nothing of it is there sooner than a letter and a cart can be: the order is
//! served on the first market day after those could have been on the road, when everybody in that town has bought what he wanted, from what is left on the
//! stalls. Whoever sells it gets what he asked. It goes on a cart like every other load: the carriers have the hours and the horses for it, are paid for
//! the way, and where they have no room it waits.

use crate::World;
use crate::market_day::{Coins, Hall};
use base::*;
use board::{Errand, LivesOn, Order, TradeDone, Tray, look};
use books::{BookAct, BookDone, Why};
use facts::Ware;

impl World {
    /// Takes the orders of today from the trays. Where no letter comes from or nobody drives to nothing is sent for.
    pub(crate) fn take_orders(&mut self, trays: &[Tray]) {
        let look = look!(self);
        let mut new: Vec<Order> = trays.iter().flat_map(|t| &t.orders).filter_map(|o| {
            let cart = self.parts.trade.fetches(&look, o.from, o.home, o.good, o.most.to_f64())?;
            // A carrier of his own town takes the order along and has it with him when he comes back; those of the other town have to be written to.
            let letter = if cart.by == o.home { 0.0 } else { look.board.news_takes(o.home, LivesOn::Business, o.from)? };
            Some(Order { written: self.day, due: self.day + (letter + cart.days).ceil().max(1.0) as i32, ..*o })
        }).collect();
        // Nobody goes to a town that is no more, nor home to one.
        let alive = |t: TownId| self.board.towns.get(t).is_some_and(|t| t.gone.is_none());
        let gone = |o: &Order| !alive(o.from) || !alive(o.home);
        if new.is_empty() && !self.board.orders.iter().any(gone) { return; }
        let mut orders = std::mem::take(&mut self.board.orders);
        orders.append(&mut new);
        orders.retain(|o| !gone(o));
        self.board.orders = orders;
        self.board.orders.sort_by_key(|o| (o.who, o.good, o.written));
    }

    /// Where something was sent for that meets its buyers today: what is left there is looked through when the market is over.
    pub(crate) fn sent_for(&self) -> Vec<(TownId, WareId)> {
        let look = look!(self);
        let mut out: Vec<(TownId, WareId)> = self.board.orders.iter().filter(|o| o.due <= self.day).map(|o| (o.from, self.facts.ware(Ware::Good(o.good)))).filter(|(t, w)| look.meets(*t, *w)).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Serves the orders whose day it is: whoever gives most first, from the cheapest that is left.
    pub(crate) fn serve_orders(&mut self, sent_for: &[(TownId, WareId)], halls: &mut [Hall], errands: &mut Vec<Errand>) {
        if sent_for.is_empty() { return; }
        let ware = |o: &Order| self.facts.ware(Ware::Good(o.good));
        let (mut today, mut stay): (Vec<Order>, Vec<Order>) = std::mem::take(&mut self.board.orders).into_iter().partition(|o| o.due <= self.day && sent_for.binary_search(&(o.from, ware(o))).is_ok());
        today.sort_by(|a, b| (a.from, a.good).cmp(&(b.from, b.good)).then(b.most.cmp(&a.most)).then(a.who.cmp(&b.who)));
        // Tonnes that a carrier has promised room for already, by whose cart it is, from where and to where.
        let mut taken: Vec<((TownId, bool, bool, TownId, TownId), f64)> = Vec::new();
        for order in today {
            let stands = self.books.get_store(order.store).is_some_and(|s| !s.closed && s.owner == order.who) && self.books.get_purse(order.purse).is_some_and(|p| !p.closed && p.owner == order.who);
            if !stands { continue; }
            let Some(cart) = self.parts.trade.fetches(&look!(self), order.from, order.home, order.good, order.most.to_f64()) else { continue };
            let weighs = cart.load.max(1e-9);
            let key = (cart.by, cart.home, cart.round, order.from, order.home);
            let gone = taken.iter().find(|t| t.0 == key).map_or(0.0, |t| t.1);
            let room = Amount::from_f64((cart.room - gone / weighs).clamp(0.0, 1e9));
            if !room.is_some() {
                // The carts are full. It waits for the next market, but no longer than the letter and the cart took: after that he writes anew if he still needs it.
                if self.day - order.due < order.due - order.written { stay.push(order); }
                continue;
            }
            let (mut lacks, mut spend) = (order.much.min(room), order.spend.min(self.books.can_pay(order.purse)));
            let (mut much, mut cost, mut coins) = (Amount::NONE, Coin::NONE, Coins::default());
            let hall = &mut halls[order.from.index()];
            let what = self.facts.ware(Ware::Good(order.good));
            let mut left = std::mem::take(&mut hall.left);
            for (_, ask) in left.iter_mut().filter(|l| l.0 == what && l.1.who != order.who) {
                let each = ask.least.to_f64() + cart.pounds;
                if each > order.most.to_f64() { break; }
                let some = lacks.min(ask.amount).min(Amount::from_f64(spend.to_f64() / each.max(1e-9)));
                let (Some(from), true) = (ask.store, some.is_some()) else { continue };
                let BookDone::Moved(moved) = self.books.act(BookAct::Move { from, to: order.store, good: order.good, most: some, why: Why::Shipped }, self.day) else { continue };
                if !moved.is_some() { continue; }
                let costs = ask.least.of(moved);
                let paid = match self.books.act(BookAct::Pay { from: order.purse, to: ask.purse, most: costs, why: Why::Bought(what) }, self.day) { BookDone::Paid(p) => p, _ => Coin::NONE };
                hall.trades.push(TradeDone { town: order.from, ware: what, buyer: order.who, seller: ask.who, amount: moved, coin: paid, later: Coin::NONE, deal: None, to_work_up: false });
                hall.paid(ask.who, ask.purse, order.who, Why::Bought(what), paid, &self.bench.crowd, &mut coins);
                if let Some((_, met)) = hall.met.iter_mut().find(|m| m.0 == what) { met.sent(moved, ask.least); }
                self.figures.flow(order.from, order.good, crate::wares::Flow::Went, moved.0);
                self.figures.flow(order.home, order.good, crate::wares::Flow::Came, moved.0);
                (ask.amount, lacks, much, cost) = (ask.amount - moved, lacks - moved, much + moved, cost + paid);
                spend = (spend - paid - Coin::from_f64(moved.to_f64() * cart.pounds)).at_least_none();
            }
            left.retain(|l| l.1.amount.is_some());
            hall.left = left;
            if much.is_some() {
                let freight = match self.books.act(BookAct::Pay { from: order.purse, to: cart.purse, most: Coin::from_f64(much.to_f64() * cart.pounds), why: Why::Freight }, self.day) { BookDone::Paid(p) => p, _ => Coin::NONE };
                if let Some(owner) = self.books.get_purse(cart.purse).map(|p| p.owner) { hall.paid(owner, cart.purse, order.who, Why::Freight, freight, &self.bench.crowd, &mut coins); }
                errands.push(Errand { who: order.who, from: order.from, to: order.home, good: order.good, much, coin: cost, freight, by: cart.by, place: cart.place, home: cart.home, round: cart.round });
                match taken.iter_mut().find(|t| t.0 == key) { Some(t) => t.1 += much.to_f64() * weighs, None => taken.push((key, much.to_f64() * weighs)) }
            }
            hall.coin.append(&mut coins.0);
        }
        stay.sort_by_key(|o| (o.who, o.good, o.written));
        self.board.orders = stay;
    }
}
