//! Banks (design page 11).
//!
//! Knows: what each bank holds, has lent and owes; what it thinks of each borrower.
//! Does not know: how a mill works.
//! Decides: whom to lend to, the best first, and at what price; when to call a borrower
//! failed, and who takes over; where idle coin goes.
//! Offers: loans, safe and venture. Wants: savings.
//! Writes: `banks`.
//!
//! # How it goes
//!
//! Every bank counts its till once a week, on a weekday of its own, and closes its month
//! once in thirty days, also on a day of its own. In between it only offers coin, on the two
//! days a week on which loans meet in its town.
//!
//! | When | What | Where |
//! |---|---|---|
//! | loans meet in the town | offers what is free, in four parts, each dearer | `lend` |
//! | the night after | reads the papers, sends back what a pledge does not bear | `papers` |
//! | once a week | counts; fills the purses of plants that rise; looks into those behind | `till`, `papers`, `fail` |
//! | once a month | goes through the ledger and takes what it has lost | `ledger` |
//! | the same day | pays savers and owners, learns, moves coin to and from other banks | `till` |
//! | once a month, while it lacks coin of its own | asks people to put some in | `found` |
//! | once a year, each plan | reads it again, on what is still to pay | `papers` |
//!
//! Everything happens by promises in the books: savings are owed by the bank to the saver,
//! loans by the borrower to the bank, shares by the bank to its owners. A bank has no coin
//! that is not in its purse, so what it owes is always what it holds, is owed, and has lost.

mod fail;
mod found;
mod given;
mod ledger;
mod lend;
mod memory;
mod papers;
mod say;
mod till;
mod worth;

pub use given::GIVENS;

use base::keep::Unreadable;
use base::*;
use board::{Board, Call, Card, Done, EditWhat, Look, Night, Opening, Part, Thing, Tray};
use books::Why;
use facts::Ware;
use memory::{Bank, Waiting};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// All that this part remembers. Its insides are its own.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Banks {
    banks: Table<BankId, Bank>,
    /// Plans that wait for somebody to pay for them.
    waiting: Waiting,
}

impl Banks {
    /// As it stands when the old country is laid out. Purses, stores and sites are asked
    /// for on the tray like everything else.
    pub fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Self { Self::open_all(look, opening, tray) }

    /// Borrowers who paid this morning all that was due, after they had been given time.
    fn kept(&mut self, look: &Look, done: &Done) {
        for k in done.kept.iter().filter(|k| k.due.is_some() && k.paid >= k.due) {
            let deal = look.books.deal(k.deal);
            if let (books::Terms::Loan { .. }, Party::Bank(lender)) = (&deal.terms, deal.to)
                && let Some(note) = self.banks.get_mut(lender).and_then(|b| b.loans.get_mut(&k.deal))
            {
                note.waits = false;
            }
        }
    }

    /// Coin that came into the tills today, and what for: interest from banks that have some of
    /// theirs, a part of what is left over in what they own, and coin of new owners. Savings
    /// and what borrowers pay back stand in the ledgers and are counted there.
    fn paid_in(&mut self, done: &Done) {
        let first = done.received.partition_point(|r| r.to < Party::Bank(BankId(0)));
        for r in &done.received[first..] {
            let Party::Bank(id) = r.to else { break };
            let Some(bank) = self.banks.get_mut(id) else { continue };
            match r.why {
                Why::Interest | Why::Share => bank.earned += r.coin.to_f64(),
                // The first coin of the old country comes from nobody. It was written down when
                // it was put in.
                Why::Founded if r.from != Party::Nobody => bank.put_in += r.coin,
                _ => {}
            }
        }
    }
}

impl Bank {
    /// One day of one bank. It touches nothing but itself and its tray, so all of them can
    /// work at once.
    fn day(&mut self, look: &Look, me: BankId, waiting: &Waiting, tray: &mut Tray) {
        if self.gone.is_some() || self.purse.is_none() || look.board.towns.get(self.town).is_none() {
            return;
        }
        let counts = look.chance.who(self.key).why("counting day").below(7) as i32;
        if look.day.of_week() == counts {
            self.count(look, me);
            self.look_into(look, me, tray);
            self.may_fail(look, me, tray);
            self.keep_promises(look, me, waiting, tray);
            self.mind_the_counter(look, me, tray);
            self.call_home(look, me, tray);
        }
        if look.turn(self.key, 30, "closes the month") {
            self.close_month(look, me, tray);
        }
        self.offer(look, me, tray);
        self.hire(look, me, tray);
        self.buy_work(look, me, tray);
    }
}

impl Part for Banks {
    fn name(&self) -> &'static str { "banks" }
    fn givens(&self) -> &'static [&'static Given] { GIVENS }

    fn act(&mut self, look: &Look, tray: &mut Tray) {
        self.move_in(look, tray);
        self.close_gone(look, tray);
        self.find_founders(look, tray);
        papers::follow_plans(look, &mut self.waiting);

        let waiting = &self.waiting;
        let trays: Vec<Tray> = self
            .banks
            .rows_mut()
            .par_iter_mut()
            .enumerate()
            .map(|(i, bank)| {
                let mut tray = Tray::new();
                bank.day(look, BankId::new(i), waiting, &mut tray);
                tray
            })
            .collect();
        for t in trays {
            tray.join(t);
        }
    }

    fn hear(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        self.paid_in(done);
        self.kept(look, done);
        for (who, tag, answer) in &done.book {
            let Party::Bank(by) = who else { continue };
            if *tag >= fail::LETS_GO {
                self.let_go(look, DealId(*tag - fail::LETS_GO), answer);
            } else if *tag >= found::FOUNDS {
                self.founded(*by, *tag, answer);
            }
        }
        for call in &done.calls {
            match call {
                Call::TownFounded { town } => self.town_founded(look, *town, tray),
                Call::TownGone { town, into } => {
                    let gone: Vec<BankId> = self.banks.iter().filter(|(_, b)| b.town == *town && b.gone.is_none()).map(|b| b.0).collect();
                    for bank in gone {
                        self.merge(look, bank, *into, tray);
                    }
                }
                Call::BankStopped { bank, .. } => self.stakes_lost(*bank),
                Call::Built { project, what, site, link, cost, .. } => {
                    for bank in self.banks.rows_mut() {
                        bank.built(*project, what, *site, *link, *cost);
                    }
                }
                _ => {}
            }
        }
        for trade in &done.trades {
            if let (Party::Bank(id), Ware::Good(_)) = (trade.buyer, look.facts.wares[trade.ware])
                && let Some(bank) = self.banks.get_mut(id)
            {
                bank.today += trade.amount.to_f64();
                bank.work += trade.coin.to_f64();
            }
            if let (Party::Bank(id), Some(deal)) = (trade.seller, trade.deal)
                && matches!(look.facts.wares[trade.ware], Ware::Loan(_))
                && let Some(bank) = self.banks.get_mut(id)
            {
                bank.lent(look, id, deal, tray);
            }
        }
    }

    fn post(&self, _night: &Night, board: &mut Board) { self.write(board) }

    fn edit(&mut self, look: &Look, edit: &EditWhat, tray: &mut Tray) -> bool {
        match edit {
            // Its savers and borrowers go to the next bank, and it does not open again.
            EditWhat::Close { thing: Thing::Bank(id) } => self.merge(look, *id, None, tray),
            _ => false,
        }
    }

    fn card(&self, look: &Look, thing: Thing) -> Option<Card> {
        let Thing::Bank(id) = thing else { return None };
        self.banks.get(id).filter(|b| b.gone.is_none()).map(|b| b.card(look, id))
    }

    fn check(&self, look: &Look) -> Vec<String> {
        let mut faults = Vec::new();
        for (id, b) in self.banks.iter().filter(|(_, b)| b.gone.is_none()) {
            // What a bank asks and pays has to be a number, whatever befell it.
            let numbers = [b.pays, b.asks[0], b.asks[1], b.unrest, b.loses[0], b.loses[1], b.earned, b.elsewhere];
            if numbers.iter().any(|n| !n.is_finite() || *n < 0.0) || !b.owners_got.is_finite() {
                faults.push(format!("banks: bank {} reckons with something that is no number: {numbers:?} and {}", id.0, b.owners_got));
            }
            let Some(purse) = b.purse else { continue };
            let p = look.books.purse(purse);
            if p.closed || p.owner != Party::Bank(id) {
                faults.push(format!("banks: the till of bank {} is somebody else's purse", id.0));
            }
        }
        faults
    }

    fn keep(&self) -> Vec<u8> { base::keep::to_bytes(self) }
    fn fetch(&mut self, bytes: &[u8]) -> Result<(), Unreadable> { *self = base::keep::from_bytes(bytes)?; Ok(()) }
}
