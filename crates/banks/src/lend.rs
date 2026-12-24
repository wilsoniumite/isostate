//! What a bank asks for a pound (design page 11, "What a bank does").
//!
//! A pound that is lent is partly a saver's and partly the owners', because savers do not
//! want to lose anything and some of every loan may be lost. So the ask is
//!
//! * what savers want for their part, or what the pound would earn at another bank;
//! * what the owners want for theirs, about ten in a hundred, and more when the bank has
//!   already lent many times what it owns;
//! * what is lost on such loans in a usual year, by the bank's own books;
//! * the clerk's hours; and
//! * what it would cost to be without this pound when a saver comes for it. That is next to
//!   nothing while the till is full, and dear when it is nearly empty.
//!
//! Safe loans come out at four to five in a hundred, ventures at seven to eight, and neither
//! number is written anywhere.
//!
//! # What keeps lending from running away
//!
//! No share of the till is set aside by decree. The till is offered in four parts, each a
//! little dearer than the one before, because each leaves less behind for savers and more
//! at stake for the owners. So a rush of plans raises the rate before it empties the bank,
//! and sorts out the plans that earn least. After losses the owners have less, their part
//! of every ask rises, and lending slows by itself until they have earned it back. That is
//! what a bad year does to a town, and nothing here softens it.

use crate::given;
use crate::memory::{Bank, at};
use crate::worth::line;
use base::*;
use board::{Look, Tray};
use facts::{LoanKind, Ware};
use market::Ask;

/// Parts in which the till is offered.
const PARTS: i64 = 4;

/// The five things an ask is made of. They add up to it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Rate {
    pub savers: f64,
    pub owners: f64,
    pub losses: f64,
    pub clerks: f64,
    pub empty_till: f64,
}

impl Rate {
    pub fn whole(&self) -> f64 { self.savers + self.owners + self.losses + self.clerks + self.empty_till }
}

fn at_risk(look: &Look, kind: LoanKind) -> f64 {
    match kind {
        LoanKind::Safe => look.given(&given::AT_RISK_SAFE),
        LoanKind::Venture => look.given(&given::AT_RISK_VENTURE),
    }
}

impl Bank {
    /// Pounds that could be lost on everything it has lent, in a bad year.
    pub fn at_stake(&self, look: &Look) -> f64 {
        // What is lost already is at stake no more.
        Ware::LOANS.iter().map(|k| self.counted.good(*k).to_f64() * at_risk(look, *k)).sum()
    }

    /// What it asks for a loan after which it will have lent so many pounds more than it had
    /// at its last count, and so many are left in the till. None for a bank that owns
    /// nothing: whoever has nothing to lose must not lend other people's savings.
    pub fn rate(&self, look: &Look, kind: LoanKind, more: f64, left: f64) -> Option<Rate> {
        let own = self.counted.own().to_f64();
        if own <= 0.0 {
            return None;
        }
        let part = at_risk(look, kind);
        let savers = look.given(&given::SAVERS_ASK).max(self.elsewhere);
        // At once what it owns, their patience. At twice, twice that: a loss would now take
        // twice as much of what they have. With hardly anything lent their coin lies idle
        // beside the savers', and earns no less than that.
        let geared = (self.at_stake(look) + more * part) / own;
        let owners = (self.patience * geared).max(savers);

        let i = at(kind);
        let loans = self.counted.loans[i] as f64;
        let usual = if loans > 0.0 { self.counted.lent[i].to_f64() / loans } else { look.given(&given::LOAN_USUAL) };
        let hours = match kind {
            LoanKind::Safe => look.given(&given::HOURS_SAFE),
            LoanKind::Venture => look.given(&given::HOURS_VENTURE),
        };
        let wage = look.facts.trade("clerk").map_or(0.0, |clerk| cost::wage(look, self.town, clerk));

        // How likely it is that savers ask for more in a month than is left, if what they ask
        // for is spread like the usual bell. 1.7 fits this curve to that one.
        let restless = self.restless();
        let caught = if restless > 0.0 { 1.0 / (1.0 + maths::exp(1.7 * left / restless)) } else { 0.0 };
        Some(Rate {
            savers: savers * (1.0 - part),
            owners: owners * part,
            losses: self.loses[i],
            clerks: hours * wage / usual.max(1.0),
            empty_till: caught * look.given(&given::SHORT_COSTS),
        })
    }

    /// Offers what is free on the days on which loans meet in this town.
    pub fn offer(&mut self, look: &Look, me: BankId, tray: &mut Tray) {
        let Some(purse) = self.purse else { return };
        for kind in Ware::LOANS {
            let ware = look.facts.ware(Ware::Loan(kind));
            if !look.meets(self.town, ware) {
                continue;
            }
            // The coin of last night, and not of the last count: nobody can lend what went
            // out yesterday.
            let c = self.counted;
            let mut free = (look.books.coin(purse) - c.claims - c.soon).at_least_none();
            if kind == LoanKind::Venture {
                // Merchants come before new plans: what they will want until next week stays.
                let safe = line(look, self.town, look.facts.ware(Ware::Loan(LoanKind::Safe)));
                let week = safe.map_or(0.0, |l| l.sold.to_f64() * 7.0 / 30.0);
                free = (free - Coin::from_f64(week)).at_least_none();
            }
            let part = free.0 / PARTS;
            if part <= 0 {
                continue;
            }
            for i in 1..=PARTS {
                let lent = Coin(part * i);
                let Some(rate) = self.rate(look, kind, lent.to_f64(), (free - lent).to_f64()) else { break };
                if i == 1 { self.asks[at(kind)] = rate.whole(); }
                tray.ask(self.town, ware, Ask {
                    who: Party::Bank(me),
                    purse,
                    store: None,
                    // One of a loan is one pound.
                    amount: Amount(part),
                    least: Price::from_f64(rate.whole()),
                    what: None,
                });
            }
        }
    }
}
