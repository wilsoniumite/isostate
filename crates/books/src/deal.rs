//! What a promise asks for, and when. Only reckoning; nothing moves here.

use crate::{Deal, Rank, Terms, WORKING_DAYS, Why, trust};
use base::calendar::DAYS_IN_YEAR;
use base::*;

pub(crate) fn rank(terms: &Terms) -> Rank {
    match terms {
        Terms::Job { .. } => Rank::Wages,
        Terms::Lease { .. } | Terms::Dues { .. } => Rank::RentAndTax,
        Terms::Loan { .. } | Terms::Supply { .. } | Terms::Trust { .. } => Rank::Lenders,
        Terms::Savings { .. } => Rank::Savers,
        Terms::Owned { .. } => Rank::Owners,
    }
}

pub(crate) fn why(terms: &Terms) -> Why {
    match terms {
        Terms::Job { .. } => Why::Wages,
        Terms::Lease { .. } => Why::Rent,
        Terms::Loan { .. } => Why::Repaid,
        Terms::Supply { .. } => Why::Sold,
        Terms::Trust { .. } => Why::OnTrust,
        Terms::Savings { .. } => Why::Drawn,
        Terms::Owned { .. } => Why::Share,
        Terms::Dues { why, .. } => *why,
    }
}

pub(crate) fn a_year(deal: &Deal) -> f64 {
    let year = DAYS_IN_YEAR;
    match deal.terms {
        Terms::Loan { lent, owed, rate, .. } => {
            let Some(until) = deal.until.filter(|_| owed.0 > 0) else { return 0.0 };
            // The payment is the same from the first to the last, so it is reckoned from
            // the first.
            let every = deal.every.max(1);
            let payments = payments_left(deal.since + every, until, every);
            let payment = level(lent.0 + interest(lent.0, rate, every), rate, every, payments);
            Coin(payment).to_f64() * (year as f64 / every as f64).min(payments as f64)
        }
        Terms::Trust { owed, .. } => owed.to_f64(),
        _ => Coin(deal.asks(year)).to_f64(),
    }
}

/// Pounds that so much owed earns in so many days.
pub(crate) fn interest(owed: i64, rate: Price, days: i32) -> i64 {
    let v = owed.max(0) as i128 * rate.0.max(0) as i128 * days.max(0) as i128;
    (v / (ONE as i128 * DAYS_IN_YEAR as i128)).min(i64::MAX as i128 / 4) as i64
}

/// How much of a debt so much coin takes away when it has to bring the interest of so many
/// days on itself along.
pub(crate) fn without_interest(coin: i64, rate: Price, days: i32) -> i64 {
    let year = ONE as i128 * DAYS_IN_YEAR as i128;
    let with = year + rate.0.max(0) as i128 * days.max(0) as i128;
    (coin.max(0) as i128 * year / with) as i64
}

/// The payment that clears what is owed, interest already added, in so many equal
/// payments, the first of them now.
pub(crate) fn level(owed: i64, rate: Price, every: i32, left: i32) -> i64 {
    if left <= 1 || owed <= 0 {
        return owed.max(0);
    }
    let r = rate.to_f64() * every as f64 / DAYS_IN_YEAR as f64;
    let share = if r < 1e-9 { 1.0 / left as f64 } else { r / ((1.0 + r) * (1.0 - maths::discount(r, left as f64))) };
    Coin(owed).share(share).0
}

/// Payments still to come from a day on which one falls due, that one counted.
pub(crate) fn payments_left(day: Day, until: Day, every: i32) -> i32 {
    let days = (until - day).max(0);
    1 + (days + every - 1) / every
}

impl Deal {
    /// The next day after `after` on which something has to be done about it. None when
    /// nothing will by itself.
    pub(crate) fn when(&self, after: Day) -> Option<Day> {
        match self.terms {
            // Asked for in vain: tried again every morning.
            Terms::Savings { .. } => (self.behind.0 > 0).then(|| after + 1),
            Terms::Owned { .. } => self.until.map(|u| u.max(after + 1)),
            // Nothing before its day, and then every month until it is paid.
            Terms::Trust { .. } => {
                let last = self.until.unwrap_or(self.since);
                Some(if last > after { last } else { last + ((after - last) / trust::AGAIN + 1) * trust::AGAIN })
            }
            _ => {
                let every = self.every.max(1);
                let gone = (after - self.since).max(0) / every;
                let next = self.since + (gone + 1) * every;
                Some(match self.until {
                    Some(u) if u > after && u < next => u,
                    _ => next,
                })
            }
        }
    }

    /// The last day up to `day` on which it fell due, or the one on which it was agreed. Its own last day is one of them, for a loan that was
    /// not paid off on it and stands on.
    pub(crate) fn fell_due(&self, day: Day) -> Day {
        let every = self.every.max(1);
        let regular = self.since + (day - self.since).max(0) / every * every;
        self.until.filter(|u| *u <= day).map_or(regular, |u| u.max(regular))
    }

    /// How many days a payment on a day it falls due is for.
    pub(crate) fn days_to(&self, day: Day) -> i32 { (day - self.fell_due(day - 1)).max(0) }

    /// How many days have run since it last fell due, for whoever ends it early.
    pub(crate) fn days_run(&self, day: Day) -> i32 { (day - self.fell_due(day)).max(0) }

    /// What so many days of it come to, for promises that ask the same every day. A
    /// supply asks for all it was agreed for.
    pub(crate) fn asks(&self, days: i32) -> i64 {
        let days = days.max(0) as i128;
        match self.terms {
            Terms::Job { hours_a_day, wage, .. } => {
                let hours = hours_a_day.0.max(0) as i128 * days * WORKING_DAYS as i128 / 7;
                wage.of(Amount(hours as i64)).0
            }
            Terms::Lease { a_month, .. } | Terms::Dues { a_month, .. } => {
                (a_month.0.0.max(0) as i128 * 12 * days / DAYS_IN_YEAR as i128) as i64
            }
            Terms::Supply { price, .. } => price.of(self.brings(days as i32)).0,
            Terms::Loan { .. } | Terms::Savings { .. } | Terms::Owned { .. } | Terms::Trust { .. } => 0,
        }
    }

    /// How much a supply brings in so many days.
    pub(crate) fn brings(&self, days: i32) -> Amount {
        match self.terms {
            Terms::Supply { a_week, .. } => Amount((a_week.0.max(0) as i128 * days.max(0) as i128 / 7) as i64),
            _ => Amount::NONE,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Deal, Pledge, Terms};
    use base::*;

    /// Two hundred days are no whole number of months, and he does not pay on the last of them.
    #[test]
    fn no_day_of_a_loan_is_paid_for_twice() {
        let terms = Terms::Loan { kind: facts::LoanKind::Safe, lent: Coin(ONE), owed: Coin(ONE), rate: Price(0), days: 200, against: Pledge::Taxes };
        let loan = Deal { key: Key(0), from: Party::State, from_purse: PurseId(0), to: Party::State, to_purse: PurseId(0), terms, since: Day(0), until: Some(Day(200)), every: 30, behind: Coin::NONE, missed: 0, ended: None };
        let mut falls_due = Vec::new();
        while let Some(day) = loan.when(falls_due.last().copied().unwrap_or(Day(0))).filter(|d| d.0 <= 240) { falls_due.push(day); }
        assert_eq!(falls_due.iter().map(|d| (d.0, loan.days_to(*d))).collect::<Vec<_>>(), [(30, 30), (60, 30), (90, 30), (120, 30), (150, 30), (180, 30), (200, 20), (210, 10), (240, 30)]);
        for (day, runs) in [(199, 19), (200, 0), (205, 5), (210, 0), (211, 1)] { assert_eq!((loan.days_run(Day(day)), loan.fell_due(Day(day))), (runs, Day(day - runs))); }
    }
}
