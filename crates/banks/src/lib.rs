//! Banks, and the attorneys before them (design page 11).
//!
//! Knows: what each bank holds, has lent and owes; what it thinks of each borrower.
//! Does not know: how a mill works.
//! Decides: whom to lend to, the best first, and at what price; when to call a borrower
//! failed, and who takes over; where idle coin goes; when there is enough lending in a town for a bank.
//! Offers: loans, safe and venture. Wants: savings.
//! Writes: `banks`.
//!
//! # How it goes
//!
//! Every town has one house for such things. In most it is an attorney's: he brings neighbours together who
//! lend to one another, and minds their papers. In some it is a bank. It may shut its doors, and then another
//! attorney sets up beside it.
//!
//! Every bank counts its till once a week, on a weekday of its own, and closes its month
//! once in thirty days, also on a day of its own. In between it only offers coin, on the two
//! days a week on which loans meet in its town.
//!
//! | When | What | Where |
//! |---|---|---|
//! | loans meet in the town | offers what it can lend, in four parts, each dearer | `lend` |
//! | the night after | reads the papers, sends back what a pledge does not bear; an attorney does it for his neighbours | `papers` |
//! | once a week | counts; says how many notes it means to have out; fills the purses of plants that rise; looks into those behind | `till`, `papers`, `fail` |
//! | once a month | goes through the ledger and takes what it has lost; calls on owners of what failed | `ledger`, `fail` |
//! | the same day | pays savers and owners, learns, moves coin to and from other banks | `till` |
//! | once a month, with its doors shut | calls in what it can and shares it out | `fail` |
//! | once a month, while it lacks coin of its own | asks people to put some in | `found` |
//! | once a year, each attorney | asks himself whether there is enough to do for a bank | `found` |
//! | once a week, each purse | takes what lay idle for months to the bank, but for families', who do it at home | `savers` |
//! | once a year, each plan | reads it again, on what is still to pay | `papers` |
//!
//! Everything happens by promises in the books: savings are owed by the bank to the saver, and notes to whoever has them;
//! loans by the borrower to the bank, shares by the bank to its owners. What lies in its purse is coin or the
//! paper of others, so what it owes is always what it holds, is owed, and has lost.

mod fail;
mod found;
mod given;
mod ledger;
mod lend;
mod memory;
mod on_trust;
mod papers;
mod savers;
mod say;
#[cfg(test)]
mod tests;
mod till;
mod together;
mod worth;

pub use fail::LETS_GO;
pub use given::GIVENS;
pub use lend::{Read, read};

use base::keep::Unreadable;
use base::*;
use board::{Call, Card, Done, Door, EditWhat, Look, Opening, Part, Thing, Tray};
use books::Why;
use facts::{LoanKind, Ware};
use memory::{Bank, Hurt, Waiting};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// All that this part remembers. Its insides are its own.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Banks {
    banks: Table<BankId, Bank>,
    /// Plans that wait for somebody to pay for them.
    waiting: Waiting,
    /// Who lost what in the last years by whom, on goods had on trust.
    hurt: Vec<Hurt>,
}

impl Banks {
    /// As it stands when the old country is laid out. Purses, stores and sites are asked
    /// for on the tray like everything else.
    pub fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Self { Self::open_all(look, opening, tray) }

    /// Borrowers who paid this morning all that was due, after they had been given time: whether a house lent to them itself or minds what a
    /// neighbour did. Those who were given time are few, so they are looked for among those who paid.
    fn kept(&mut self, look: &Look, done: &Done) {
        let mut waits = self.banks.rows_mut().iter_mut().flat_map(|b| &mut b.loans).filter(|(_, n)| n.waits).peekable();
        if waits.peek().is_none() { return; }
        let paid: BTreeSet<DealId> = done.kept.iter().filter(|k| k.due.is_some() && k.paid >= k.due && matches!(look.books.deal(k.deal).terms, books::Terms::Loan { .. })).map(|k| k.deal).collect();
        for (id, note) in waits { if paid.contains(id) && look.books.deal(*id).key == note.key { note.waits = false; } }
    }

    /// Coin that came into the tills today, and what for: interest from banks that have some of
    /// theirs, a part of what is left over in what they own, and coin of new owners. Savings
    /// and what borrowers pay back stand in the ledgers and are counted there.
    fn paid_in(&mut self, look: &Look, done: &Done) {
        let farmland = Why::Bought(look.facts.ware(Ware::Ground(facts::GroundKind::Farm)));
        let first = done.received.partition_point(|r| r.to < Party::Bank(BankId(0)));
        for r in &done.received[first..] {
            let Party::Bank(id) = r.to else { break };
            // The till of a house that went over to this one. What it owed its savers came along, so nothing of it is earned.
            let came_over = r.why == Why::WoundUp && matches!(r.from, Party::Bank(old) if self.heir(old) == Some(id));
            let Some(bank) = self.banks.get_mut(id).filter(|_| !came_over) else { continue };
            match r.why {
                Why::Interest | Why::Share | Why::WoundUp => bank.earned += r.coin.to_f64(),
                // The first coin of the old country comes from nobody. It was written down when
                // it was put in.
                Why::Founded if r.from != Party::Nobody => {
                    bank.put_in += r.coin;
                    // It lies in the till from tonight. By the count of last week alone it was taken for lost the next morning, and asked for once more.
                    bank.counted.till += r.coin;
                    let called = r.coin.min(bank.called_for);
                    bank.called_for -= called;
                    bank.good_for += r.coin - called;
                }
                // Something that was given up for lost comes back after all. While a house winds itself up it is
                // its own owners who pay, and that is counted there.
                Why::Called if bank.door == Door::Open => bank.regains(look, r.coin.to_f64()),
                // The ground that it took for a debt has found a buyer. All that was owed on it was given up on that day.
                why if why == farmland && bank.door == Door::Open => bank.loses_on(LoanKind::Safe, -r.coin.to_f64()),
                _ => {}
            }
        }
    }
}

impl Bank {
    /// Its first coin is put into the till on the evening of the first day. A bank that counted that morning found nothing,
    /// owed everybody everything, and shut its doors before it had opened them: one in seven did.
    fn counts_today(&self, look: &Look) -> bool { look.day - self.since > 1 && look.day.of_week() == look.chance.who(self.key).why("counting day").below(7) as i32 }

    /// One day of one bank. It touches nothing but itself and its tray, so all of them can
    /// work at once.
    #[allow(clippy::too_many_arguments)]
    fn day(&mut self, look: &Look, me: BankId, waiting: &Waiting, late: &[(TownId, DealId)], hurt: &[Hurt], buyer: Option<(BankId, PurseId)>, large: &[together::Large], tray: &mut Tray) {
        if self.gone.is_some() || self.purse.is_none() || look.board.towns.get(self.town).is_none() {
            return;
        }
        let counts = self.counts_today(look);
        let month = look.turn(self.key, 30, "closes the month");
        if counts {
            if self.count(look, me) { self.tell_shut_in(look, me, tray); }
            self.look_into(look, me, hurt, tray);
            self.wait_in_vain(look, me, late, hurt, tray);
        }
        match self.door {
            Door::Open => {
                let mut goes = papers::Goes::default();
                if counts {
                    self.mind_the_counter(look, me, tray);
                    self.may_fail(look, me, tray);
                    if self.door == Door::Shut { return; }
                    self.write_notes(look, me, tray);
                    goes = self.keep_promises(look, me, waiting, tray);
                    self.call_home(look, me, &goes, tray);
                    self.send_agents(look, me, large, &goes, tray);
                }
                if month {
                    self.call_in(look, me, tray);
                    self.close_month(look, me, &goes, tray);
                }
                self.offer(look, me, &goes, tray);
                self.offer_away(look, me, &goes, tray);
                self.hire(look, me, tray);
                self.buy_work(look, me, tray);
            }
            Door::Notary => {
                if counts { self.keep_promises(look, me, waiting, tray); }
                if month {
                    self.call_in(look, me, tray);
                    self.live_on_fees(look, me, tray);
                }
            }
            Door::Shut => {
                if counts {
                    let goes = self.keep_promises(look, me, waiting, tray);
                    self.call_home(look, me, &goes, tray);
                }
                if month {
                    self.call_in(look, me, tray);
                    self.wind_up(look, me, buyer, tray);
                }
            }
        }
    }
}

impl Part for Banks {
    fn name(&self) -> &'static str { "banks" }
    fn givens(&self) -> &'static [&'static Given] { GIVENS }

    fn act(&mut self, look: &Look, tray: &mut Tray) {
        base::timed!("act/banks/move in", self.move_in(look, tray));
        // First, so that what a house that is gone had minded finds somebody in its town.
        base::timed!("act/banks/fill places", self.fill_places(look, tray));
        base::timed!("act/banks/follow gone", self.follow_gone(look));
        base::timed!("act/banks/find founders", self.find_founders(look, tray));
        base::timed!("act/banks/become banks", self.become_banks(look, tray));
        base::timed!("act/banks/follow plans", papers::follow_plans(look, &mut self.waiting));
        // Whoever would take over the debtors of a house that is wound up.
        let buyers: Vec<Option<(BankId, PurseId)>> = self.banks.rows().iter().map(|b| if b.door == Door::Shut && b.gone.is_none() { self.buyer_for(look, b) } else { None }).collect();

        // Each bank counts on a weekday of its own, and on that day it asks what is too large for others.
        let large = if self.banks.rows().iter().any(|b| b.gone.is_none() && b.door == Door::Open && b.counts_today(look)) { together::large(look) } else { Vec::new() };
        let (waiting, hurt) = (&self.waiting, self.hurt.as_slice());
        let late = base::timed!("act/banks/late on trust", on_trust::late(look));
        let trays: Vec<Tray> = self
            .banks
            .rows_mut()
            .par_iter_mut()
            .enumerate()
            .map(|(i, bank)| {
                let mut tray = Tray::new();
                let _step = base::watch!("act/banks/a bank its day");
                bank.day(look, BankId::new(i), waiting, &late, hurt, buyers[i], &large, &mut tray);
                tray
            })
            .collect();
        for t in trays {
            tray.join(t);
        }
        base::timed!("act/banks/savers come", savers::come(look, tray));
    }

    fn thinks(&self, look: &Look, who: Party) -> Vec<(String, f64)> { if let Party::Bank(b) = who { self.banks.get(b).map_or(Vec::new(), |b| b.thinks(look)) } else { Vec::new() } }

    fn hear(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        base::timed!("hear/banks/paid in", self.paid_in(look, done));
        base::timed!("hear/banks/kept", self.kept(look, done));
        let mut finished: BTreeMap<ProjectId, Vec<papers::Finished>> = BTreeMap::new();
        for call in &done.calls { if let Call::Built { project, what, site, link, cost, .. } = call { finished.entry(*project).or_default().push((what, *site, *link, *cost)); } }
        base::timed!("hear/banks/what was built", if !finished.is_empty() { for bank in self.banks.rows_mut() { bank.built(&finished); } });
        base::timed!("hear/banks/who was hurt", on_trust::remember(&mut self.hurt, look, done));
        let step = base::watch!("hear/banks/answers and calls");
        // Loans that the farms of a town have not paid, as far as no land was taken for them: their owners answer for that.
        let mut farms_owe: BTreeMap<TownId, Vec<(Party, f64)>> = BTreeMap::new();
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
                Call::TownGone { town, into } => {
                    let gone: Vec<BankId> = self.banks.iter().filter(|(_, b)| b.town == *town && b.gone.is_none()).map(|b| b.0).collect();
                    for bank in gone {
                        self.merge(look, bank, *into, tray);
                    }
                }
                Call::BankStopped { bank, .. } => self.stakes_lost(*bank),
                Call::NotPaid { who: Party::Farms(town), to, lost, lent: Some(_) } => farms_owe.entry(*town).or_default().push((*to, lost.to_f64())),
                _ => {}
            }
        }
        for (town, lost_by) in farms_owe {
            if let Some(house) = self.house_of(on_trust::judged_in(look, town)) { self.banks[house].call_on_owners(look, Party::Farms(town), lost_by); }
        }
        drop(step);
        let _step = base::watch!("hear/banks/trades");
        for trade in &done.trades {
            if let (Party::Bank(id), Ware::Good(_)) = (trade.buyer, look.facts.wares[trade.ware])
                && let Some(bank) = self.banks.get_mut(id)
            {
                bank.today += trade.amount.to_f64();
                bank.work += trade.coin.to_f64();
            }
            if let (Ware::Loan(_), Some(deal)) = (look.facts.wares[trade.ware], trade.deal) {
                if let Party::Bank(id) = trade.seller {
                    if let Some(bank) = self.banks.get_mut(id) { bank.lent(look, id, deal, tray); }
                } else if let Some(id) = self.house_of(trade.town) {
                    self.banks[id].minds(look, id, deal, tray);
                }
            }
        }
    }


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

    fn goes_by(&self, name: Name) -> Option<Option<Name>> {
        let Name::Party(Party::Bank(id)) = name else { return None };
        Some(self.heir(id).map(|b| Name::Party(Party::Bank(b))))
    }
    fn names(&self, each: &mut dyn FnMut(&base::leaves::Place, Name)) { base::leaves::names(self, each) }
    fn remembers(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("banks.rows.loans.becomes", "what was built with the loan, for the day on which it is settled"),
            ("hurt", "who lost what by whom in the last two years"),
            ("banks.rows.town", "a bank that has shut its doors with its town is wound up where it stood"),
            ("banks.rows.called.lenders", "a lender who is being wound up himself has his part as long as his books are open"),
        ]
    }
    fn keep(&self) -> Vec<u8> { base::keep::to_bytes(self) }
    fn fetch(&mut self, bytes: &[u8]) -> Result<(), Unreadable> { *self = base::keep::from_bytes(bytes)?; Ok(()) }
}
