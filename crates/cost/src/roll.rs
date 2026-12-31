//! Who is in somebody's pay: one record and one list for whoever hires, be it a works, a builder, a carrier, a bank, a hall, a farm or a house with servants
//! (`TREATIES.md`, *Who is in somebody's pay*). What he bids for the next one stands in [`crate::hiring`].
//!
//! A bargain about work stands in the books, and they alone know whether it still stands: a family finds something better and leaves, or gives fewer hours, and the place
//! of a promise that has ended is given to another one after a while. So a list of one's own is a copy, and grows old. Whoever keeps one
//!
//! * writes down whom he [took on](Roll::took_on) at the market of the day,
//! * asks the books who is [still here](Roll::still_here) before he goes by it, or reads all of it [anew](Roll::of),
//! * and where he has too many sends home [whoever came last](Roll::fewer).

use base::*;
use board::{Look, TradeDone};
use books::{BookAct, Books, Deal, Terms};
use facts::Ware;
use serde::{Deserialize, Serialize};

/// One promise of somebody to work for him.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub deal: DealId,
    pub trade: TradeId,
    /// Hours a day, every working day. Whoever has gone and waits for his last wages has none any more.
    pub hours: f64,
    /// Pounds for one of them, all told; and what of that is no coin and stands in no book: his bed and board at his master's, or corn out of the barn.
    pub wage: f64,
    pub in_kind: f64,
    /// Which part of those who hold it live in the house of whom they work for, where he has asked.
    pub lives_in: f64,
    pub since: Day,
    /// Its last day. None where nobody has named one.
    pub until: Option<Day>,
}

impl Place {
    /// What came of a bargain that was struck at the market today.
    pub fn of(look: &Look, trade: &TradeDone) -> Option<Place> {
        if !matches!(look.facts.wares[trade.ware], Ware::Hours(_)) { return None; }
        Place::in_books(look.books, trade.deal?)
    }
    /// As it stands in the books: with the coin alone.
    pub fn in_books(books: &Books, id: DealId) -> Option<Place> { Place::read(id, books.get_deal(id)?) }
    fn read(id: DealId, deal: &Deal) -> Option<Place> {
        let Terms::Job { trade, hours_a_day, wage } = deal.terms else { return None };
        Some(Place { deal: id, trade, hours: hours_a_day.to_f64(), wage: wage.to_f64(), in_kind: 0.0, lives_in: 0.0, since: deal.since, until: deal.until })
    }
    /// Pounds of coin for an hour.
    pub fn coin(&self) -> f64 { self.wage - self.in_kind }
    /// Is it promised for longer than until this day?
    pub fn stays(&self, after: Day) -> bool { self.until.is_none_or(|u| u > after) }
    /// What is to stand in the books of it.
    pub fn terms(&self) -> Terms { Terms::Job { trade: self.trade, hours_a_day: Amount::from_f64(self.hours), wage: Price::from_f64(self.coin()) } }
}

/// How somebody sends hands home of whom he has too many.
#[derive(Clone, Copy, Debug)]
pub enum Goes {
    /// Nobody comes for half of his hours: whoever has more of them than are over, and so many beside, stays, and one goes who came before him and has fewer.
    Whole { beside: f64 },
    /// The last one goes for whom there is nothing to do, and the one before him comes for fewer hours, from now until that day.
    Cut { until: Day },
}

/// All who are in somebody's pay, in the order in which he took them on; or, read [out of the books](Roll::of), in the order of their numbers there.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Roll(Vec<Place>);

impl std::ops::Deref for Roll {
    type Target = [Place];
    fn deref(&self) -> &[Place] { &self.0 }
}
impl std::ops::DerefMut for Roll {
    fn deref_mut(&mut self) -> &mut [Place] { &mut self.0 }
}

impl Roll {
    /// Everybody whom somebody pays, by the books; those too who have gone and wait for their last wages ([`Roll::at_work`]).
    pub fn of(books: &Books, who: Party) -> Roll { Roll(books.owes(who).into_iter().filter_map(|id| Place::read(id, books.deal(id))).collect()) }
    /// Only those who still work for him.
    pub fn at_work(mut self) -> Roll {
        self.0.retain(|p| p.hours > 0.0);
        self
    }

    /// Somebody came to him at the market today.
    pub fn took_on(&mut self, look: &Look, trade: &TradeDone) -> Option<&mut Place> {
        self.0.push(Place::of(look, trade)?);
        self.0.last_mut()
    }

    /// Strikes out whoever has left, of the trades that he asks for, and reads in the books how many hours the others give him and for how much coin. A promise without
    /// hours is over, and stands there only for wages that are still owed.
    pub fn still_here(&mut self, books: &Books, who: Party, asks: impl Fn(TradeId) -> bool) {
        self.0.retain_mut(|p| {
            if !asks(p.trade) { return true; }
            let deal = books.deal(p.deal);
            if deal.ended.is_some() || deal.from != who { return false; }
            let Some(now) = Place::read(p.deal, deal).filter(|now| now.trade == p.trade && now.hours > 0.0) else { return false };
            *p = Place { wage: now.wage + p.in_kind, in_kind: p.in_kind, lives_in: p.lives_in, ..now };
            true
        });
    }

    /// The same for whoever goes by what was agreed on the first day, for as long as was agreed then. He does not see it when somebody gives him fewer hours, nor that one
    /// who has gone waits only for his wages.
    pub fn as_agreed(&mut self, books: &Books, who: Party, today: Day) {
        self.0.retain(|p| {
            let deal = books.deal(p.deal);
            p.stays(today) && deal.ended.is_none() && deal.from == who
        });
    }

    pub fn clear(&mut self) { self.0.clear(); }
    pub fn retain(&mut self, stays: impl FnMut(&Place) -> bool) { self.0.retain(stays); }
    /// One that came to him in another way than by the market.
    pub fn comes(&mut self, place: Place) { self.0.push(place); }
    /// Those of another are his from now on.
    pub fn joins(&mut self, other: &Roll) { self.0.extend(&other.0); }
    pub fn oldest_first(&mut self) { self.0.sort_by_key(|p| (p.since, p.deal)); }

    /// Hours a day of all of them, of one trade, and of one trade for longer than until a day.
    pub fn hours(&self) -> f64 { self.iter().map(|p| p.hours).sum() }
    pub fn hours_of(&self, trade: TradeId) -> f64 { self.iter().filter(|p| p.trade == trade).map(|p| p.hours).sum() }
    pub fn hours_after(&self, trade: TradeId, day: Day) -> f64 { self.iter().filter(|p| p.trade == trade && p.stays(day)).map(|p| p.hours).sum() }
    /// Pounds of coin that they cost on a working day.
    pub fn a_day(&self) -> f64 { self.iter().map(|p| p.hours * p.coin()).sum() }
    pub fn a_day_of(&self, trade: TradeId) -> f64 { self.iter().filter(|p| p.trade == trade).map(|p| p.hours * p.coin()).sum() }

    /// So many hours a day of a trade fewer. Whoever came last goes first; and in any case those go of whom `anyway` says so. `says` hears what is to be written in the books.
    pub fn fewer(&mut self, trade: TradeId, mut over: f64, how: Goes, anyway: impl Fn(&Place) -> bool, mut says: impl FnMut(BookAct)) {
        /// Less than a hundredth of a second a day is a slip of the sum.
        const NONE: f64 = 1e-6;
        for n in (0..self.0.len()).rev() {
            let p = &mut self.0[n];
            if p.trade != trade { continue; }
            let (some, goes) = (over > NONE, match how { Goes::Whole { beside } => p.hours <= over + beside, Goes::Cut { .. } => p.hours <= over * 1.02 });
            if anyway(p) || (some && goes) {
                over -= p.hours;
                says(BookAct::End { deal: p.deal });
                self.0.remove(n);
            } else if let (true, Goes::Cut { until }) = (some, how) {
                (p.hours, p.until) = (p.hours - over, Some(until));
                over = 0.0;
                says(BookAct::Alter { deal: p.deal, terms: p.terms(), until: Some(until) });
            }
        }
    }
    /// The last who came of those whom he could do without, and he alone.
    pub fn last_goes(&mut self, of: impl Fn(&Place) -> bool, mut says: impl FnMut(BookAct)) -> Option<Place> {
        let p = self.0.remove(self.iter().rposition(of)?);
        says(BookAct::End { deal: p.deal });
        Some(p)
    }
    /// Everybody goes home.
    pub fn all_go(&mut self, mut says: impl FnMut(BookAct)) { for p in self.0.drain(..) { says(BookAct::End { deal: p.deal }); } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_is_cut_stays_as_long_as_the_books_say() {
        let place = |n: usize, hours: f64| Place { deal: DealId::new(n), trade: TradeId::new(0), hours, wage: 0.01, in_kind: 0.0, lives_in: 0.0, since: Day(0), until: Some(Day(30)) };
        let mut roll = Roll(vec![place(0, 10.0), place(1, 10.0)]);
        let mut said = Vec::new();
        roll.fewer(TradeId::new(0), 13.0, Goes::Cut { until: Day(50) }, |_| false, |act| said.push(act));
        assert!(matches!(said[..], [BookAct::End { .. }, BookAct::Alter { until: Some(Day(50)), .. }]));
        assert_eq!((roll.len(), roll[0].hours, roll[0].until), (1, 7.0, Some(Day(50))));
    }
}
