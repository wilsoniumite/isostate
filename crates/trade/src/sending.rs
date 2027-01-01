//! Sending goods on their way. After the market of the day a merchant looks at what lies at
//! the desk and at where it is missing, and hands to the carriers what is worth the freight.

use crate::common::{Common, Load};
use crate::house::{Event, House, Out, Trip};
use base::*;
use board::Look;
use books::{BookAct, Why};

impl House {
    /// How much of what lies at a desk is to go to a shelf that lacks it: one consignment, or all that is missing if that is
    /// less. What is needed here stays, unless a sack is worth more there. Nought if it is not worth a cart yet.
    pub(crate) fn consignment(&self, at: usize, p: &crate::sack::Pull, have: f64) -> f64 {
        let here = &self.shelves[at];
        let kept = if p.top > here.worth as f64 { 0.0 } else { here.want as f64 };
        let amount = p.lacks.min(have - kept);
        if amount < 0.25 * p.lot.min(p.lacks) { 0.0 } else { amount.max(0.0) }
    }

    /// Sends one good from one desk to the others that lack it, the best place first. What
    /// is needed here stays, unless a sack is worth more there than here.
    pub fn send_on(&mut self, at: usize, look: &Look, common: &Common, out: &mut Out) {
        let here = self.shelves[at];
        let desk = &self.desks[here.desk as usize];
        let Some((purse, store)) = desk.open() else { return };
        let from = desk.town;
        if common.is_forbidden(from, here.good) {
            return;
        }
        let mut have = self.lies(look, at);
        if have <= 0.0 {
            return;
        }
        let mut coin = look.books.can_pay(purse).to_f64();
        for p in self.pulls(at, look, common) {
            let to = self.desks[p.desk as usize].town;
            let Some(there) = self.desks[p.desk as usize].store else { continue };
            // Whoever does it best goes first, and what he has no room for is given to the next, as long as a sack is worth its way with him.
            let mut rest = self.consignment(at, &p, have);
            let first = common.way(look, from, to, here.good, p.worth).map_or(0.0, |w| w.pounds);
            let crumb = look.given(&crate::given::HANDFUL_T) / (common.load_t[here.good] as f64).max(1e-9);
            for way in common.ways(look, from, to, here.good, p.worth) {
                if rest <= 0.0 { break; }
                // A carrier takes no load for which he has neither cart nor boat for weeks. It stays
                // where it is and can still be sold; under seal it would be neither here nor there.
                if way.waits > look.given(&crate::given::CLEARS_DAYS) || p.top <= way.pounds - first { continue; }
                // Without anybody to carry it nothing leaves.
                let Some(hauler) = common.hauler(way.by) else { continue };
                // And no more than he has carts for; a handful is not worth a waybill of its own.
                let mut amount = rest.min(way.room);
                if amount < crumb.min(rest) { continue; }
                let mut freight = way.pounds * amount;
                if freight > coin {
                    // The carter is paid before the cart leaves.
                    amount *= coin / freight;
                    freight = coin;
                }
                let load = Amount::from_f64(amount);
                if !load.is_some() {
                    continue;
                }
                let amount = load.to_f64();
                rest = (rest - amount).max(0.0);
                have -= amount;
                coin -= freight;
                let landed = here.paid as f64 + way.pounds;
                let trip = Trip {
                    id: self.next_trip,
                    good: here.good,
                    from: here.desk,
                    to: p.desk,
                    by: way.by,
                    amount: load,
                    coin: Coin::from_f64(landed * amount),
                    // It leaves tomorrow.
                    comes: look.day + 1 + (way.weeks * 7.0).ceil().max(1.0) as i32,
                    round: way.round,
                    ice: way.ice,
                    left: false,
                };
                self.next_trip = if self.next_trip >= crate::house::RUN - 1 { 1 } else { self.next_trip + 1 };
                self.trips.push(trip);
                out.tray.book(self.party(), trip.id, BookAct::Move { from: store, to: there, good: here.good, most: load, why: Why::Shipped });
                let freight = Coin::from_f64(freight);
                if freight.is_some() {
                    out.tray.book(self.party(), 0, BookAct::Pay { from: purse, to: hauler.purse, most: freight, why: Why::Freight });
                }
                if let Ok(s) = self.find(here.good, p.desk) {
                    let before = self.at_hand(look, s);
                    let s = &mut self.shelves[s];
                    s.takes_in(before, amount, landed);
                    s.lead = (way.weeks + 1.0 / 7.0) as f32;
                    s.road += amount;
                    s.sent += amount;
                }
                self.shelves[at].stirred = look.day;
                self.desks[here.desk as usize].meant += freight.to_f64() as f32;
                // An order, a waybill and an answer.
                self.desks[here.desk as usize].due[1] += 0.5 * look.given(&crate::given::LOT_HOURS) as f32;
                self.desks[p.desk as usize].due[1] += 0.5 * look.given(&crate::given::LOT_HOURS) as f32;
                self.desks[here.desk as usize].due[2] += look.given(&crate::given::LETTERS) as f32;
                out.events.push(Event::Road { town: to, good: here.good, by: amount });
                let load = Load { to, good: here.good, from, sent: look.day, comes: trip.comes, by: self.id, trip: trip.id, much: amount as f32 };
                out.events.push(Event::Sent { load, way, tonnes: amount * common.load_t[here.good] as f64 });
            }
            // What nobody had room for would have gone. He asks again next week, and has no use for more of it in a week than he sells there.
            let sells = self.find(here.good, p.desk).map_or(0.0, |s| self.shelves[s].sells as f64);
            if rest > crumb && coin > 0.0 { out.events.push(Event::Stays { from, to, good: here.good, tonnes: rest.min(sells) * common.load_t[here.good] as f64 }); }
        }
    }
}
