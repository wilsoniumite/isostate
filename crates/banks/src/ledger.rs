//! Once a month a banker goes through the ledger and asks of every debt: will I see this again?
//!
//! | The debt | The bank counts on |
//! |---|---|
//! | is paid as agreed, out of something that is at work | all of it |
//! | is paid, though what it stands on is idle: a cold works, a house nobody lives in | what all that the borrower has would fetch, shared among all lenders |
//! | is not paid | the same |
//! | is a bill that was not paid on its day, and somebody has passed it on who is still there | all of it: it goes back to him, and he is good for it |
//! | grows with a building that goes up | what is laid and bought, at no more than was paid for it, as far as the finished thing will be worth it by the custom of today |
//! | grows with one that stands still | the same, less what is lost by finding somebody else for it |
//! | is owed out of taxes | some years of those taxes, shared among all who lent on them |
//!
//! What is missing is lost on that day and not on the day on which the borrower is at last wound
//! up. The debt itself stays as it is in the books, since nobody has let the borrower off. Only
//! the bank's own coin is less from now on: it asks more for the next loan (`lend`), it pays its
//! owners less, those who hear of it may come for their savings, and if it owes more than it has
//! left it has failed (`fail`). If the borrower recovers, so does the bank: what he pays beyond what was still counted on is taken off what
//! the bank has lost on such loans, at the next look or when the loan ends, whichever comes first.
//!
//! Interest on a debt that is not counted on in full is nobody's income (`till`), and what is
//! added to such a debt while nothing is paid adds nothing to what the bank owns.

use crate::given;
use crate::memory::{Bank, at};
use crate::on_trust;
use crate::papers::{on_taxes, others_on};
use crate::worth;
use base::*;
use board::{Happening, Look, ProjectState, Thing, Tray, What};
use books::{Deal, Pledge, Terms};
use facts::LoanKind;
use std::collections::BTreeMap;

/// Whatever a bank is owed by borrowers, by kind and how much: its loans, and promises for goods that it bought, which are as good as
/// loans on goods.
pub(crate) fn lent_as(deal: &Deal) -> Option<(LoanKind, Coin)> {
    match deal.terms {
        Terms::Loan { kind, owed, .. } => Some((kind, owed)),
        Terms::Trust { owed, .. } => Some((LoanKind::Safe, owed)),
        _ => None,
    }
}

/// What the banker has found out this evening. A firm with nine loans is looked into once.
#[derive(Default)]
struct Asked {
    /// Of a pound owed by somebody, what they could be made to pay.
    could_pay: BTreeMap<Party, f64>,
    /// Of a pound lent on a building that goes up, or stands half built.
    rising: BTreeMap<ProjectId, f64>,
    /// How long a building of a kind lasts in a town, by who builds: a hundred half-built cottages
    /// are one question.
    lasts: BTreeMap<(TownId, BuildId, u64), f64>,
    lets: worth::Lets,
}

impl Bank {
    /// Values everything it is owed by borrowers, and takes what it has lost.
    pub fn look_through(&mut self, look: &Look, me: BankId, tray: &mut Tray) {
        let mut asked = Asked::default();
        let had = self.counted.own();
        let mut fell: Vec<(f64, Party)> = Vec::new();
        let ids: Vec<DealId> = self.loans.keys().copied().collect();
        for id in ids {
            let deal = look.books.deal(id);
            let Some((kind, owed)) = lent_as(deal) else { continue };
            if deal.ended.is_some() || deal.to != Party::Bank(me) || self.loans[&id].key != deal.key { continue; }
            let good = Coin::from_f64(owed.to_f64() * self.good_for(look, id, deal, &mut asked)).min(owed);
            let Some(note) = self.loans.get_mut(&id) else { continue };
            let lost = note.counts_on(owed, good).to_f64();
            self.loses_on(kind, lost);
            if lost > 0.0 { fell.push((lost, worth::head(look, deal.from))); }
        }
        self.count_doubts(look);
        self.tell_lost(look, me, had, fell, tray);
    }

    /// Of everything borrowers owe, what it no longer counts on.
    pub fn count_doubts(&mut self, look: &Look) {
        let mut doubt = [Coin::NONE; 2];
        for (id, note) in &self.loans {
            let deal = look.books.deal(*id);
            if let Some((kind, owed)) = lent_as(deal)
                && !note.minded
                && deal.ended.is_none()
                && deal.key == note.key
            {
                doubt[at(kind)] += owed - note.good(owed);
            }
        }
        self.counted.doubt = doubt;
    }

    /// Of every pound that is owed on a loan, how much will come: from nought to 1.
    fn good_for(&self, look: &Look, id: DealId, deal: &Deal, asked: &mut Asked) -> f64 {
        let (owed, against) = match deal.terms {
            Terms::Loan { owed, against, .. } => (owed, against),
            Terms::Trust { owed, .. } => (owed, Pledge::Promise(id)),
            _ => return 0.0,
        };
        if owed.is_none() { return 1.0; }
        let project = match deal.from {
            Party::Project(p) => look.board.projects.get(p).filter(|l| !matches!(l.state, ProjectState::Finished | ProjectState::GivenUp)).map(|l| (p, l)),
            _ => None,
        };
        if against == Pledge::Taxes {
            // What a town takes in is owed to all who lent to it and to what is built for it.
            let payer = project.map_or(deal.from, |(_, l)| l.for_whom);
            let all = (on_taxes(look, deal.from, None) + others_on(look, deal.from, against, id).0 + owed).to_f64();
            return (worth::taxes(look, payer) / all.max(1e-9)).clamp(0.0, 1.0);
        }
        if let Some((p, line)) = project {
            if let Some(share) = asked.rising.get(&p) { return *share; }
            let patience = cost::patience_of(look, line.for_whom).to_bits();
            let years = match worth::build_of(line) {
                Some(build) => *asked.lasts.entry((line.town, build, patience)).or_insert_with(|| worth::life_of(look, line)),
                None => worth::life_of(look, line),
            };
            return *asked.rising.entry(p).or_insert_with(|| {
                let (loans, first) = worth::owes(look, deal.from);
                let all: f64 = loans.iter().map(|l| l.1.to_f64()).sum();
                ((worth::half_built(look, p, line, self.loans.get(&id).and_then(|n| n.custom), years, self.patience) - first) / all.max(1e-9)).clamp(0.0, 1.0)
            });
        }
        // Whoever pays on time is left alone, as long as what they borrowed for is at work.
        if self.is_paid(id, deal) && worth::at_work(look, against, deal.from) { return 1.0; }
        if matches!(deal.terms, Terms::Trust { .. }) && on_trust::stands_for(look, id).0 != deal.to { return 1.0; }
        let who = worth::head(look, deal.from);
        let lets = &mut asked.lets;
        *asked.could_pay.entry(who).or_insert_with(|| {
            let (mut has, mut all, mut first) = (worth::Has::default(), 0.0, 0.0);
            for p in worth::family(look, who) {
                has.join(worth::has(look, p, self.patience, lets));
                let (loans, before) = worth::owes(look, p);
                all += loans.iter().map(|l| l.1.to_f64()).sum::<f64>();
                first += before;
            }
            ((has.hurried - first) / all.max(1e-9)).clamp(0.0, 1.0)
        })
    }

    /// Does the borrower keep up? Not whoever was given time and has shown nothing for it yet, and
    /// not whoever still builds.
    pub fn is_paid(&self, id: DealId, deal: &Deal) -> bool { deal.missed == 0 && deal.until.is_some() && self.loans.get(&id).is_none_or(|n| !n.waits) }

    /// A month that took a good part of what a bank owns is news, with whoever cost it most.
    fn tell_lost(&self, look: &Look, me: BankId, had: Coin, mut fell: Vec<(f64, Party)>, tray: &mut Tray) {
        let now = self.counted.own();
        let lost = (had - now).to_f64();
        let share = lost / had.to_f64().max(1.0);
        // Of a house whose doors are shut nobody expects anything else.
        if self.door != board::Door::Open || lost <= 0.0 || share < look.given(&given::TOLD_FROM) { return; }
        fell.sort_by(|a, b| a.1.cmp(&b.1));
        fell.dedup_by(|b, a| {
            let same = a.1 == b.1;
            if same { a.0 += b.0; }
            same
        });
        let Some((most, whom)) = fell.into_iter().max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1))) else { return };
        tray.tell(Happening {
            day: look.day,
            what: What::BankLost,
            of: vec![Thing::Bank(me), Thing::Town(self.town)],
            at: look.board.towns.get(self.town).map(|t| t.middle),
            said: Said::new("banks.lost").with(Arg::Town(self.town)).with(Arg::Coin(Coin::from_f64(lost))).with(Arg::Coin(now.at_least_none())),
            because: Some(Said::new("banks.lost.most").with(crate::fail::name_of(whom)).with(Arg::Coin(Coin::from_f64(most)))),
            weight: (share * 5.0).min(5.0) as f32,
        });
    }
}
