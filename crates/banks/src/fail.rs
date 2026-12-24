//! When a loan fails, and when a bank does (design page 11).
//!
//! A borrower who pays is left alone, whatever their plant would fetch. One who has missed
//! a payment and has more than they owe is given time: the rest is spread over longer, and
//! costs them interest and nothing else. Only one who has missed a payment *and* owes more
//! than everything they have is worth has failed.
//!
//! Then nothing is torn down. The wages, rents and taxes they are behind with keep their full
//! claim, and the lenders share what is left, all by one share. What is left is what the
//! thing fetches in a hurry, because the lenders have to find somebody for it now. The debt is
//! written down to that, and the bank names somebody of the town who takes the thing on with
//! it. They pay nothing. What the thing is worth beyond the debt is what a forced sale costs
//! the lenders, and what the new owner can run it on and borrow against: with a debt as large
//! as everything it has, it would fail again in the next slack month.
//!
//! Farmland is the other way about: the farmers stay who they are, and the ground goes. Whoever
//! lent on it has as much of it as the debt was short by, is paid its rent, and sells it to
//! somebody in the town who has the coin (`fields::estates`).
//!
//! That is said once, as a call. Whichever part runs the thing (a works, a merchant house, a
//! railway company) ends the shares of those who owned it and writes down the new owner's,
//! since only it knows what hangs on them. So the shop opens the next day, and a works that
//! nobody needs is closed by whoever runs it, for want of orders and not for old debts.
//!
//! # Why failures should not run in a chain without end
//!
//! A loss lands once. Where several banks wait for one borrower, one of them asks the question
//! for all, and each reads in the books what it has lost by it. The lender's own coin takes
//! the loss first, and only when that is gone do savers lose. A bank that failed is left with
//! some coin of its own again, which its savers gave up for shares in it, so it can lend, a
//! little and dearly, and it asks people for more (`found`). A chain can still run: a failed
//! bank stops paying builders, builders stop paying bricklayers. That is a crash, and it is
//! meant to be possible.

use crate::Banks;
use crate::memory::{Bank, at};
use crate::till::promise;
use crate::worth;
use base::*;
use board::{Call, Happening, LivesOn, Look, Thing, Tray, What};
use books::{BookAct, BookDone, Pledge, Terms};

/// Tag of a debt that is written off: this, and the number of the promise. The answer says how
/// much it really was.
pub(crate) const LETS_GO: u32 = 1 << 31;

impl Banks {
    /// So much of a debt was let go today, and whoever was owed it has lost it. A bank learns
    /// from it whether it judged the borrower itself or another bank did.
    pub(crate) fn let_go(&mut self, look: &Look, id: DealId, answer: &BookDone) {
        let BookDone::Paid(lost) = answer else { return };
        let Some(deal) = look.books.get_deal(id) else { return };
        let Party::Bank(lender) = deal.to else { return };
        let Some(bank) = self.banks.get_mut(lender) else { return };
        match deal.terms {
            // A part of it may have been given up for lost before.
            Terms::Loan { kind, owed, .. } => {
                let good = |owed: Coin| bank.loans.get(&id).filter(|n| n.key == deal.key).map_or(owed, |n| n.good(owed));
                let coin = (good(owed + *lost) - good(owed)).to_f64();
                bank.loses_on(kind, coin);
            }
            _ => {
                bank.lost_there += lost.to_f64();
                bank.lost_month += lost.to_f64();
            }
        }
    }

    /// The owners of a bank that has failed have lost what they put in, and other banks may be
    /// among them.
    pub(crate) fn stakes_lost(&mut self, failed: BankId) {
        for bank in self.banks.rows_mut() {
            let lost: Coin = bank.stakes.iter().filter(|s| s.0 == failed).map(|s| s.1).sum();
            if lost.is_some() {
                bank.stakes.retain(|s| s.0 != failed);
                bank.lost_month += lost.to_f64();
                bank.lost_there += lost.to_f64();
            }
        }
    }
}

/// A borrower, for the news.
pub(crate) fn name_of(who: Party) -> Arg {
    match who {
        Party::Firm(f) => Arg::Firm(f),
        Party::Works(w) => Arg::Works(w),
        Party::Group(g) => Arg::Group(g),
        Party::Project(p) => Arg::Project(p),
        Party::Council(t) => Arg::Town(t),
        Party::Farms(_) => Arg::Phrase(Word::new("banks.who.farms")),
        Party::State => Arg::Phrase(Word::new("banks.who.state")),
        _ => Arg::Phrase(Word::new("banks.who.merchant")),
    }
}

impl Bank {
    /// Looks into every borrower who has missed a payment, each about once a month.
    pub fn look_into(&mut self, look: &Look, me: BankId, tray: &mut Tray) {
        let late: Vec<DealId> = self
            .loans
            .iter()
            .filter(|(id, n)| {
                let deal = look.books.deal(**id);
                n.project.is_none() && deal.behind.is_some() && deal.missed > 0 && look.day - n.looked >= 28
            })
            .map(|l| *l.0)
            .collect();
        let mut done: Vec<Party> = Vec::new();
        for id in late {
            if let Some(note) = self.loans.get_mut(&id) { note.looked = look.day; }
            let who = worth::head(look, look.books.deal(id).from);
            // Two loans of one borrower are one question.
            if done.contains(&who) { continue; }
            done.push(who);
            self.judge(look, me, id, who, tray);
        }
    }

    fn judge(&mut self, look: &Look, me: BankId, id: DealId, who: Party, tray: &mut Tray) {
        let family = worth::family(look, who);
        let mut has = worth::Has::default();
        let (mut loans, mut first) = (Vec::new(), 0.0);
        for p in &family {
            has.join(worth::has(look, *p, self.patience));
            let (l, f) = worth::owes(look, *p);
            loans.extend(l);
            first += f;
        }
        let owed: f64 = loans.iter().map(|l| l.1.to_f64()).sum();
        let me_party = Party::Bank(me);
        if has.kept >= first + owed {
            let deal = look.books.deal(id);
            let Terms::Loan { days, .. } = deal.terms else { return };
            // Half as long again as it was to run, from today.
            let from = deal.until.map_or(look.day, |u| Day(u.0.max(look.day.0)));
            tray.book(me_party, 0, BookAct::Alter { deal: id, terms: deal.terms.clone(), until: Some(from + (days / 2).max(90)) });
            if let Some(note) = self.loans.get_mut(&id) { note.waits = true; }
            return;
        }

        // Others may be waiting for them too. The one that stands first among the banks asks for
        // all, within the month, or each of them would write everything down once.
        let late = loans.iter().map(|l| look.books.deal(l.0)).filter(|d| d.behind.is_some() && d.missed > 0);
        let asks = late.map(|d| d.to).filter(|to| matches!(to, Party::Bank(_))).min();
        if asks.is_some_and(|bank| bank != me_party) {
            return;
        }

        let bears = if owed > 0.0 { ((has.hurried - first) / owed).clamp(0.0, 1.0) } else { 0.0 };
        let mut lost_here = 0.0;
        let mut takes: Vec<(Party, PurseId, Coin)> = Vec::new();
        for (loan, owed) in &loans {
            let deal = look.books.deal(*loan);
            let lost = *owed - owed.share(bears);
            tray.book(me_party, LETS_GO + loan.0, BookAct::WriteOff { deal: *loan, coin: lost });
            if deal.to == me_party { lost_here += lost.to_f64(); }
            // A lender on farmland has the land for what it does not get back, and sells it. One
            // piece for all it had lent.
            if matches!((who, &deal.terms), (Party::Farms(_), Terms::Loan { against: Pledge::Ground(_), .. })) && lost.is_some() {
                match takes.iter_mut().find(|t| t.0 == deal.to) {
                    Some(t) => t.2 += lost,
                    None => takes.push((deal.to, deal.to_purse, lost)),
                }
            }
            if bears > 0.0
                && let Terms::Loan { kind, lent, owed, rate, days, against } = deal.terms.clone()
            {
                // Whoever takes it on begins without anything behind, and it is a new agreement: at
                // what a loan costs today, if that is less. At the old one they would fail again
                // within the month, if it was made when nobody had coin to lend.
                let today = self.asks[at(kind)];
                let rate = if today > 0.0 { rate.min(Price::from_f64(today)) } else { rate };
                let terms = Terms::Loan { kind, lent, owed, rate, days, against };
                tray.book(me_party, 0, BookAct::Alter { deal: *loan, terms, until: Some(look.day + days.max(365)) });
                if let Some(note) = self.loans.get_mut(loan) { (note.waits, note.agreed) = (true, rate); }
            }
        }

        if let Party::Farms(town) = who {
            for (by, purse, coin) in takes { tray.call(Call::GroundTaken { by, purse, from: who, town, coin }); }
        }

        let deal = look.books.deal(id);
        let Terms::Loan { against, .. } = deal.terms else { return };
        // A firm, a merchant or a company has owners, and they change. A town, the state, the
        // farms of a district and a household stay who they are, with less debt.
        let to = match who {
            Party::Firm(_) | Party::Works(_) | Party::Merchant(_) | Party::Project(_) => self.new_owner(look, me, who),
            _ => who,
        };
        tray.call(Call::Failed { who, to, pledge: Some(against) });
        self.tell_failed(look, me, who, has.kept, first + owed, lost_here, tray);
    }

    /// Whoever takes over: somebody of this town who lives by business, or by what they own,
    /// or by work, in that order. Among them luck decides, and those with more coin come up
    /// more often. The bank itself where there is nobody.
    fn new_owner(&self, look: &Look, me: BankId, who: Party) -> Party {
        let old: Vec<Party> = look.books.owners(who).into_iter().map(|o| o.1).collect();
        for lives in [LivesOn::Business, LivesOn::Property, LivesOn::Shopwork, LivesOn::Office] {
            let (mut people, mut weights) = (Vec::new(), Vec::new());
            for (id, g) in look.board.groups.iter() {
                if g.town == self.town && g.gone.is_none() && g.lives_on == lives && g.women + g.men > 0 && !old.contains(&Party::Group(id)) {
                    people.push(id);
                    weights.push(1.0 + g.coin.to_f64().max(0.0));
                }
            }
            if let Some(at) = look.luck(self.key.and(books::key_of_party(who).0), "who takes over").pick(&weights) {
                return Party::Group(people[at]);
            }
        }
        Party::Bank(me)
    }

    #[allow(clippy::too_many_arguments)]
    fn tell_failed(&self, look: &Look, me: BankId, who: Party, has: f64, owes: f64, lost: f64, tray: &mut Tray) {
        // The borrower's own story is told by whoever runs it. This is the bank's side of it,
        // so that a crash can be followed from the loan that failed first.
        let what = if matches!(who, Party::State | Party::Council(_)) { What::TreasuryShort } else { What::FirmFailed };
        let own = self.counted.own().to_f64().max(1.0);
        tray.tell(Happening {
            day: look.day,
            what,
            of: vec![Thing::Bank(me), Thing::Town(self.town)],
            at: look.board.towns.get(self.town).map(|t| t.middle),
            said: Said::new("banks.failed.borrower").with(name_of(who)).with(Arg::Town(self.town)).with(Arg::Coin(Coin::from_f64(owes))).with(Arg::Coin(Coin::from_f64(lost))),
            because: Some(Said::new("banks.failed.owes_more").with(Arg::Coin(Coin::from_f64(has))).with(Arg::Coin(Coin::from_f64(owes)))),
            // A loss of a tenth of what the bank owns is ordinary news.
            weight: (lost / own * 10.0).min(10.0) as f32,
        });
    }

    // ------------------------------------------------------------ the bank itself

    /// Does it owe more than it has? Then its owners lose what they had in it, and savers
    /// lose by one share. Its doors stay open.
    pub fn may_fail(&mut self, look: &Look, me: BankId, tray: &mut Tray) {
        let who = Party::Bank(me);
        let (own, savers) = (self.counted.own().to_f64(), self.counted.savers.to_f64());
        if own >= 0.0 || savers <= 0.0 {
            return;
        }
        let Some(purse) = self.purse else { return };
        // A little more than what is missing, so that the bank owns something again and can
        // lend. For that part savers become its owners, each by what they gave up.
        let again = self.at_stake(look) / 2.0;
        let lose = ((again - own) / savers).clamp(0.0, 1.0);
        let old = look.books.owners(who);
        let mut savers: Vec<(Party, PurseId, f64)> = Vec::new();
        for id in look.books.owes(who) {
            let deal = look.books.deal(id);
            let Terms::Savings { owed } = deal.terms else { continue };
            let lost = owed.share(lose);
            if lost.is_some() {
                tray.book(who, LETS_GO + id.0, BookAct::WriteOff { deal: id, coin: lost });
                savers.push((deal.to, deal.to_purse, lost.to_f64()));
            }
        }
        let parts = share_out(1000, &savers.iter().map(|s| s.2).collect::<Vec<_>>());
        // Whoever owned a part before and is a saver too keeps the promise, with new parts.
        for (deal, owner, ..) in &old {
            let now = savers.iter().zip(&parts).find(|(s, _)| s.0 == *owner).map_or(0, |(_, p)| *p);
            if now > 0 {
                tray.book(who, 0, BookAct::Alter { deal: *deal, terms: Terms::Owned { of: who, parts: now as u32 }, until: None });
            } else {
                tray.book(who, 0, BookAct::End { deal: *deal });
            }
        }
        for ((saver, to_purse, _), parts) in savers.iter().zip(&parts) {
            if *parts > 0 && !old.iter().any(|o| o.1 == *saver) {
                let terms = Terms::Owned { of: who, parts: *parts as u32 };
                tray.book(who, 0, BookAct::Agree(promise(self.key.and(books::key_of_party(*saver).0), who, purse, *saver, *to_purse, terms, look.day, 30)));
            }
        }

        let missing = Coin::from_f64(-own);
        let had = self.counted.savers.to_f64();
        self.counted.savers = self.counted.savers - self.counted.savers.share(lose);
        self.put_in = Coin::from_f64(again);
        self.failed = Some(look.day);
        tray.call(Call::BankStopped { bank: me, savers_lose: lose as f32 });
        tray.tell(Happening {
            day: look.day,
            what: What::BankFailed,
            of: vec![Thing::Bank(me), Thing::Town(self.town)],
            at: look.board.towns.get(self.town).map(|t| t.middle),
            said: Said::new("banks.failed.bank").with(Arg::Town(self.town)).with(Arg::Number(lose, Unit::Share)),
            because: Some(Said::new("banks.failed.lost_on_loans").with(Arg::Coin(missing)).with(Arg::Coin(Coin::from_f64(self.lost_month)))),
            // It is news by what savers lose, and by whether they had anything there: beside a pound for
            // everybody in the town. A bank with nothing of its own and next to nothing of others is a
            // crumb short now and then, and nobody but its clerk would ever hear of it.
            weight: (10.0 * lose * had / (had + look.board.towns.get(self.town).map_or(1.0, |t| t.people as f64).max(1.0))) as f32,
        });
    }

    /// Says once when savers begin to ask in vain, and forgets it when they are served.
    pub fn mind_the_counter(&mut self, look: &Look, me: BankId, tray: &mut Tray) {
        if self.counted.claims.is_none() {
            self.short_since = None;
            return;
        }
        if self.short_since.is_some() {
            return;
        }
        self.short_since = Some(look.day);
        let share = self.counted.claims.to_f64() / self.counted.savers.to_f64().max(1.0);
        tray.tell(Happening {
            day: look.day,
            what: What::BankShort,
            of: vec![Thing::Bank(me), Thing::Town(self.town)],
            at: look.board.towns.get(self.town).map(|t| t.middle),
            said: Said::new("banks.short").with(Arg::Town(self.town)).with(Arg::Coin(self.counted.claims)),
            because: Some(Said::new("banks.short.lent_out").with(Arg::Coin(self.counted.all_lent())).with(Arg::Coin(self.counted.till))),
            weight: (share * 10.0) as f32,
        });
    }
}
