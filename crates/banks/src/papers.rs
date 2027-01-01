//! Loans from the day they are agreed until they run by themselves.
//!
//! # How a market and a careful lender go together
//!
//! Loans meet their takers like any other ware: the plan that would pay most comes first,
//! and all pay one rate. A market does not read papers, though. So a bank reads them the
//! night after. It values the pledge, takes off what would be lost by selling it in a
//! hurry, and what the rest does not bear goes back the next morning, before the borrower
//! can go to market with it. The owner has to put up that part. What a plan should earn is
//! what its asker reckons, and that stands on the board for everybody.
//!
//! # A plant that takes years
//!
//! The first loan on a project makes the bank its lender. From then on what it has promised
//! is the finished plant and not a sum: week by week it keeps the project's purse filled for
//! the next quarter, up to the most it lends on the thing, and dearer bricks raise that most
//! in the same measure as the owners' part. Interest is added to the debt meanwhile, and does
//! not count against the promise, or a plant that takes long would get the less coin for it.
//! If the bank's till is empty the builders wait. A work that has come to a stand for want of
//! coin is still promised the rest, and is served before any new plan as soon as there is
//! coin again. Once a year the plan is read again, on what is still to pay. When the thing
//! stands, the loan is agreed anew against it, and is paid back out of what it earns. What was lent on taxes stays lent on taxes.

use crate::given;
use crate::memory::{Bank, Note, Waiting, at};
use crate::worth;
use base::*;
use std::collections::BTreeMap;
use board::{Call, Door, Halt, Look, ProjectLine, ProjectState, ProjectWhat, Tray};
use books::{BookAct, Pledge, Terms};
use cost::Hope;
use facts::LoanKind;

/// What somebody hopes a plan will bring, seen by a lender.
fn hope(look: &Look, line: &ProjectLine, then: Option<ByMonth<f64>>, patience: f64) -> Hope {
    Hope {
        a_year: worth::brings(look, line, then),
        grows: 0.0,
        years: worth::life_of(look, line),
        wait: (line.ready - look.day).max(0) as f64 / rate::YEAR,
        scrap: 0.0,
        patience,
    }
}

/// Wanted for itself, a town hall or a park, by those who can pay for such things out of
/// taxes. Nobody can say what it earns.
fn for_itself(line: &ProjectLine) -> bool { !line.a_year.is_some() && matches!(line.for_whom, Party::Council(_) | Party::State) }

/// What a finished plant will be worth: no more than its bill, and no more than it earns.
pub(crate) fn plan_worth(look: &Look, line: &ProjectLine, then: Option<ByMonth<f64>>, patience: f64) -> f64 {
    let bill = line.bill.to_f64();
    if for_itself(line) {
        return bill;
    }
    cost::pledge_worth(bill, bill, 0.0, &hope(look, line, then, patience)).max(0.0)
}

/// Loans of the same borrower against the same thing, this one left out: what is owed on
/// them, and the coin of it that was paid out.
pub(crate) fn others_on(look: &Look, who: Party, against: Pledge, but: DealId) -> (Coin, Coin) {
    let mut sum = (Coin::NONE, Coin::NONE);
    for id in look.books.owes(who).into_iter().filter(|id| *id != but) {
        if let Terms::Loan { lent, owed, against: a, .. } = look.books.deal(id).terms
            && a == against
        {
            sum.0 += owed;
            sum.1 += lent;
        }
    }
    sum
}

/// What of the bill of something that is rising has still to be worked off.
fn rest_of(line: &ProjectLine) -> f64 { line.bill.to_f64() * (1.0 - line.share_done as f64).clamp(0.0, 1.0) }

/// What is owed against the taxes behind a loan already, by others than whoever asks: the
/// town or the state itself, and what else is being built for it, whoever lent the coin. For whoever reads the papers of a loan that is agreed (`of`)
/// only what was agreed before it: of two halls that borrow on one day the second gives way to the first, and not both to one another.
pub(crate) fn on_taxes(look: &Look, asks: Party, of: Option<DealId>) -> Coin {
    let behind = match asks {
        Party::Project(p) => look.board.projects.get(p).map_or(asks, |line| line.for_whom),
        _ => asks,
    };
    let built = look.board.projects_alive().filter(|(_, line)| line.for_whom == behind).map(|(p, _)| Party::Project(p));
    let age = |id: DealId| (look.books.deal(id).since, id);
    let loans = std::iter::once(behind).chain(built).filter(|who| *who != asks).flat_map(|who| look.books.owes(who));
    let counts = loans.filter(|id| of.is_none_or(|of| age(*id) < age(of))).map(|id| &look.books.deal(id).terms);
    counts.map(|t| if let Terms::Loan { owed, against: Pledge::Taxes, .. } = t { *owed } else { Coin::NONE }).sum()
}

/// What a bank pays today on what it has promised to builders. Those in another town are paid by somebody of its own there, and what goes to him is silver.
#[derive(Default)]
pub(crate) struct Goes {
    /// Out of the till, in notes as well; and the silver in that which is sent to other towns.
    pub out: Coin,
    pub sent: Coin,
    /// Out of each purse in another town, of what lay in it this morning.
    pub there: BTreeMap<PurseId, Coin>,
    /// Silver that is still to be sent to other towns until another month is over.
    pub to_send: Coin,
}

/// Of a plan that is finished: what it was, its ground or its way, and what it came to.
pub(crate) type Finished<'c> = (&'c ProjectWhat, Option<SiteId>, Option<LinkId>, Coin);

impl Bank {
    /// Notes down a loan that was agreed today and reads the papers.
    pub fn lent(&mut self, look: &Look, me: BankId, id: DealId, tray: &mut Tray) {
        let deal = look.books.deal(id);
        if deal.to != Party::Bank(me) {
            return;
        }
        let Terms::Loan { rate, .. } = deal.terms else {
            // Somebody's promise, bought for less than it says. What was asked for a year of that is what it earns.
            if let Terms::Trust { owed, .. } = deal.terms {
                let agreed = Price::from_f64(self.asks[at(LoanKind::Safe)]);
                self.loans.insert(id, Note { key: deal.key, agreed, read: true, most: owed, looked: look.day, ..Note::default() });
            }
            return;
        };
        self.loans.insert(id, Note { key: deal.key, agreed: rate, looked: look.day, ..Note::default() });
        self.read_papers(look, me, id, tray);
    }

    /// One neighbour has lent to another, and the attorney writes it down for them. He reads the papers as
    /// a banker would, sees to it that no more is lent on a thing than it bears, and goes to law when
    /// it is not paid. The borrower pays him for it.
    pub fn minds(&mut self, look: &Look, me: BankId, id: DealId, tray: &mut Tray) {
        let deal = look.books.deal(id);
        let Terms::Loan { rate, lent, .. } = deal.terms else { return };
        self.loans.insert(id, Note { key: deal.key, minded: true, agreed: rate, looked: look.day, ..Note::default() });
        let stays = lent - self.read_papers(look, me, id, tray);
        if let (Some(purse), true) = (self.purse, stays.is_some()) {
            tray.book(deal.from, 0, BookAct::Pay { from: deal.from_purse, to: purse, most: stays.share(look.given(&given::PAPERS)), why: books::Why::Interest });
        }
    }

    /// Values the pledge and sends back what it does not bear. Tells how much that is.
    pub fn read_papers(&mut self, look: &Look, me: BankId, id: DealId, tray: &mut Tray) -> Coin {
        let who = Party::Bank(me);
        let deal = look.books.deal(id);
        let Terms::Loan { kind, owed, rate, days, against, .. } = deal.terms else { return Coin::NONE };
        let patience = self.patience;
        let lends = if self.lends[at(kind)] > 0.0 { self.lends[at(kind)] } else { 1.0 };
        let one_name = cost::to_one_name(look, self.counted.own());
        // One year's taxes can be promised only once, whatever they are to pay for.
        let promised = if against == Pledge::Taxes { on_taxes(look, deal.from, Some(id)).to_f64() } else { 0.0 };
        let Some(note) = self.loans.get_mut(&id) else { return Coin::NONE };
        let mut bears = match deal.from {
            Party::Project(p) => {
                // Not on the board yet: read tomorrow.
                let Some(line) = look.board.projects.get(p) else { return Coin::NONE };
                note.project = Some(p);
                if against == Pledge::Taxes {
                    worth::taxes(look, line.for_whom) - promised
                } else {
                    note.paid = Some(line.bill.to_f64());
                    note.custom = worth::custom(look, line);
                    note.haste = worth::plan_haste(look, line);
                    plan_worth(look, line, note.custom, patience) * (1.0 - note.haste)
                }
            }
            borrower => {
                let (worth, haste) = worth::pledge(look, against, borrower, note.paid, patience);
                note.haste = haste;
                worth * (1.0 - haste) - promised
            }
        };
        if matches!(against, Pledge::Goods(_)) {
            // The cargo is not on the shelf yet. The coin that will buy it is in the purse.
            bears += look.books.can_pay(deal.from_purse).to_f64();
        }
        // Under a law that caps interest a bank lends less on each thing. And to one name never more than it could
        // bear to lose, whatever he brings; what others have lent him is their affair.
        if !note.minded && against != Pledge::Taxes {
            bears = (bears * lends).min(left_for_him(look, who, one_name, id));
        }
        // What he is behind with to his hands, his landlord and the state comes first.
        bears -= worth::owes(look, deal.from).1;
        note.most = Coin::from_f64(bears).at_least_none();
        note.read = true;
        let rising = note.project.is_some();
        let (others_owe, others_paid) = others_on(look, deal.from, against, id);
        let others = if rising { others_paid } else { others_owe };
        let back = (owed + others - note.most).min(owed);
        if back.is_some() && back >= owed {
            // All of it goes back. It was the bank that lent before it read, so where the purse
            // holds the loan and nothing beside it, the interest of those nights is let go.
            // Otherwise a few pence would stand in the ledger for years as one more loan.
            let nights = (look.day - deal.since).max(0) + 1;
            tray.book(who, 0, BookAct::End { deal: id });
            tray.book(who, 0, BookAct::WriteOff { deal: id, coin: Coin::from_f64(owed.to_f64() * rate.to_f64() * nights as f64 / rate::YEAR) + Coin(1) });
            return owed;
        }
        if back.is_some() {
            tray.book(who, 0, BookAct::Settle { deal: id, coin: back });
        }
        if rising {
            tray.book(who, 0, BookAct::Alter { deal: id, terms: deal.terms.clone(), until: None });
        } else if deal.until.is_none() {
            // Only what is still being built may go without a day on which it is to be paid.
            tray.book(who, 0, BookAct::Alter { deal: id, terms: deal.terms.clone(), until: Some(look.day + days.max(30)) });
        }
        back.at_least_none()
    }

    /// Once a week: fills the purses of plants that are rising, the oldest promise first. Tells what goes out for them.
    pub fn keep_promises(&mut self, look: &Look, me: BankId, waiting: &Waiting, tray: &mut Tray) -> Goes {
        let who = Party::Bank(me);
        let unread: Vec<DealId> = self.loans.iter().filter(|(_, n)| !n.read).map(|l| *l.0).collect();
        for id in unread {
            self.read_papers(look, me, id, tray);
        }

        let ahead = look.given(&given::AHEAD).max(7.0);
        // Builders are paid in notes as readily as in coin. A house that is shut pays nobody but its creditors.
        let open = self.door == Door::Open;
        let has = self.purse.map_or(Coin::NONE, |p| look.books.can_pay(p));
        // What savers and bearers of notes may well come for within the month stays where it is: builders can wait, and
        // they cannot. A bank that paid out its last coin on Saturday for somebody's roof has shut its doors by Monday.
        let stays = self.counted.claims + Coin::from_f64(self.restless());
        let mut till = if open { (has - stays).at_least_none() } else { Coin::NONE };
        let mut soon = Coin::NONE;
        let mut rising: Vec<(Day, DealId)> = self.loans.iter().filter(|(_, n)| n.project.is_some()).map(|(id, _)| (look.books.deal(*id).since, *id)).collect();
        rising.sort_unstable();
        let mut served: Vec<ProjectId> = Vec::new();
        // What lent a plan in another town is the purse of somebody of its own there, and the promise is paid out of that. What he lacks for it is sent to
        // him first, in silver, since there are no notes of a house on itself: so what stays for savers has to be there in silver beside it, and not in notes
        // that could still be written. And where the till is short of that his coin is sent for (`call_home`), and builders have what is over.
        let mut silver = (self.purse.map_or(Coin::NONE, |p| look.books.metal(p)) - stays).at_least_none();
        let mut short = (stays - has).at_least_none();
        let mut with_him: BTreeMap<PurseId, Coin> = BTreeMap::new();
        let mut goes = Goes::default();
        for (_, id) in rising {
            self.read_again(look, me, id, tray);
            let deal = look.books.deal(id);
            let Some(note) = self.loans.get_mut(&id) else { continue };
            let (Some(p), Terms::Loan { lent, owed, against, .. }) = (note.project, &deal.terms) else { continue };
            let Some(line) = look.board.projects.get(p) else { continue };
            // Whoever it was built for holds the debt now, or nobody goes on building.
            let over = matches!(line.state, ProjectState::Finished | ProjectState::GivenUp);
            if deal.from != Party::Project(p) || over {
                // Whether it was finished, and what stands there, is heard a day later than it
                // can be seen in the books.
                if note.over { settle_down(look, me, id, note, tray); } else { note.over = true; }
                continue;
            }
            if owed.is_none() && note.most.is_none() {
                tray.book(who, 0, BookAct::End { deal: id });
                continue;
            }
            // Interest on a thing that is rising is lent like the rest. When the debt has come up
            // to all the thing will be worth, there is nothing left to lend it on: the bank will
            // never see more, so it stops counting, as banks do with a debt gone bad. The rate that
            // was agreed stands in the note, and holds again as soon as the thing is worth more
            // than is owed on it, or stands and can be let.
            let worth = note.most.to_f64() / (1.0 - note.haste).max(0.1);
            if let Terms::Loan { kind, lent, owed, rate: now, days, against } = deal.terms.clone() {
                let rate = if owed.to_f64() >= worth.max(lent.to_f64()) { Price(0) } else { note.agreed };
                if rate != now { tray.book(who, 0, BookAct::Alter { deal: id, terms: Terms::Loan { kind, lent, owed, rate, days, against }, until: deal.until }); }
            }
            let rest = rest_of(line);
            // A month at the least: whoever is nearly done still has everybody to pay.
            let days = f64::from(line.ready - look.day).max(rate::MONTH);
            let month = rest * rate::MONTH / days;
            let has = look.books.can_pay(deal.from_purse).to_f64();
            // What stands still although there is coin for a month waits for something else.
            let waits = line.state == ProjectState::Stopped && has >= month;
            // Two loans on one plant are one promise.
            // Whoever lent of his own has lent once and for all. The builders ask again at the market.
            if note.halted || waits || note.minded || !open || served.contains(&p) {
                continue;
            }
            served.push(p);
            let may = (note.most - *lent - others_on(look, deal.from, *against, id).1).at_least_none();
            let want = Coin::from_f64((rest * (ahead / days).min(1.0) - has).max(0.0)).min(may);
            let (give, out_of_till) = match self.purse.filter(|p| *p != deal.to_purse) {
                None => (want.min(till), want.min(till)),
                Some(home) => {
                    let there = with_him.entry(deal.to_purse).or_insert_with(|| {
                        let coin = look.books.coin(deal.to_purse);
                        let comes_home = coin.min(short);
                        short -= comes_home;
                        coin - comes_home
                    });
                    let sends = (want - *there).at_least_none().min(till).min(silver);
                    if sends.is_some() { tray.book(who, 0, BookAct::Pay { from: home, to: deal.to_purse, most: sends, why: books::Why::Moved }); }
                    let give = want.min(*there + sends);
                    *there += sends - give;
                    *goes.there.entry(deal.to_purse).or_default() += give - sends;
                    goes.sent += sends;
                    silver -= sends;
                    (give, sends)
                }
            };
            if give.is_some() {
                tray.book(who, 0, BookAct::Settle { deal: id, coin: -give });
                till -= out_of_till;
                goes.out += out_of_till;
                // What is paid out today lies in the builders' purse, and is not lost with the rest.
                if let Some(counts) = &mut note.counts { *counts += give; note.owed += give; }
            }
            // What it could not give now, and another month.
            let later = (want - give) + Coin::from_f64(month).min(may - want);
            soon += later;
            if self.purse != Some(deal.to_purse) { goes.to_send += later; }
        }
        self.counted.soon = soon;
        self.find_the_works(look, me, tray);
        self.refused = best_waiting(look, self.town, waiting);
        goes
    }

    /// What is still to be paid out for things that are rising: what their builders lack until they are done, as far as it lends on them. What it would lend
    /// at the most (`Note::most`) is no promise: on a road for the state that is all that the taxes of the country bear.
    pub fn promises(&self, look: &Look) -> Coin {
        // Two loans on one plant are one promise.
        let mut still: BTreeMap<ProjectId, Coin> = BTreeMap::new();
        for (id, note) in self.loans.iter().filter(|(_, n)| !n.minded && !n.halted) {
            let deal = look.books.deal(*id);
            let (Some(p), Terms::Loan { lent, against, .. }) = (note.project, &deal.terms) else { continue };
            let Some(line) = look.board.projects.get(p).filter(|l| !matches!(l.state, ProjectState::Finished | ProjectState::GivenUp)) else { continue };
            if deal.from != Party::Project(p) || deal.ended.is_some() { continue; }
            let may = (note.most - *lent - others_on(look, deal.from, *against, *id).1).at_least_none();
            let lacks = Coin::from_f64((rest_of(line) - look.books.can_pay(deal.from_purse).to_f64()).max(0.0));
            let promised = still.entry(p).or_default();
            *promised = (*promised).max(may.min(lacks));
        }
        still.into_values().sum()
    }

    /// Once a year: is the rest still worth what is still to be paid?
    fn read_again(&mut self, look: &Look, me: BankId, id: DealId, tray: &mut Tray) {
        let patience = self.patience;
        let lends = self.lends;
        let one_name = cost::to_one_name(look, self.counted.own());
        let Some(note) = self.loans.get_mut(&id) else { return };
        if look.day - note.looked < 365 {
            return;
        }
        note.looked = look.day;
        let deal = look.books.deal(id);
        let (Some(p), Terms::Loan { kind, against, .. }) = (note.project, &deal.terms) else { return };
        let Some(line) = look.board.projects.get(p) else { return };
        if *against == Pledge::Taxes || !matches!(line.state, ProjectState::Rising | ProjectState::Stopped | ProjectState::Waiting) {
            return;
        }
        // Bricks that turned out dearer are shared: the bank lends its part of the new bill.
        note.paid = Some(line.bill.to_f64());
        note.haste = worth::plan_haste(look, line);
        let less = if note.minded || lends[at(*kind)] <= 0.0 { 1.0 } else { lends[at(*kind)] };
        let mut bears = plan_worth(look, line, note.custom, patience) * (1.0 - note.haste) * less;
        // Dearer bricks are no reason to put half the bank into one building.
        if !note.minded { bears = bears.min(left_for_him(look, Party::Bank(me), one_name, id)); }
        note.most = note.most.max(Coin::from_f64(bears));
        // A building that stood still a year ago and stands still today earns nobody anything, and the interest on it
        // grows. No lender waits longer. It is given up: what lies in the yard and the ground are sold, that is
        // paid on the debt, and for the rest whoever wanted it built has to answer.
        if line.state == ProjectState::Stopped && note.stood {
            tray.call(Call::Halt { project: p, how: Halt::GiveUp, why: Said::new("banks.halt.stood_too_long").with(Arg::Coin(line.bill)) });
            return;
        }
        note.stood = line.state == ProjectState::Stopped;
        if for_itself(line) {
            return;
        }
        let rest = (line.bill.to_f64() * (1.0 - line.share_done as f64)).max(1.0);
        let earns = hope(look, line, note.custom, patience).earns_on(rest);
        let who = Party::Bank(me);
        if earns < patience && !note.halted && line.state != ProjectState::Waiting {
            note.halted = true;
            let why = Said::new("banks.halt.not_worth_the_rest").with(Arg::Coin(Coin::from_f64(rest))).with(Arg::Number(earns, Unit::ShareAYear));
            tray.call(Call::Halt { project: p, how: Halt::Stop, why });
        } else if earns >= patience && note.halted {
            note.halted = false;
            let why = Said::new("banks.halt.go_on").with(Arg::Number(earns, Unit::ShareAYear));
            tray.call(Call::Halt { project: p, how: Halt::GoOn, why });
            tray.book(who, 0, BookAct::Alter { deal: id, terms: deal.terms.clone(), until: None });
        }
    }

    /// What was finished today, by its plan. From the day its owner has it, the loan is against the thing.
    pub fn built(&mut self, today: &BTreeMap<ProjectId, Vec<Finished>>) {
        for note in self.loans.values_mut() {
            for (what, site, link, cost) in note.project.and_then(|p| today.get(&p)).into_iter().flatten() {
                note.paid = Some(cost.to_f64());
                note.becomes = match what {
                    ProjectWhat::Plant { onto: Some(works), .. } => Some(Pledge::Works(*works)),
                    ProjectWhat::Homes { street: Some(street), .. } => Some(Pledge::Houses(*street)),
                    ProjectWhat::Ground { tract, .. } => Some(Pledge::Ground(*tract)),
                    _ => link.map(Pledge::Link),
                };
                if note.becomes.is_none() && matches!(what, ProjectWhat::Plant { .. }) { note.site = *site; }
            }
        }
    }

    /// The works that has moved onto the ground of a new plant is what the loan is against.
    fn find_the_works(&mut self, look: &Look, me: BankId, tray: &mut Tray) {
        for (id, note) in self.loans.iter_mut().filter(|(_, n)| n.site.is_some() && n.project.is_none()) {
            // It has been given up since, and no works will come there.
            if note.site.is_some_and(|s| look.gone_since(Name::Site(s)).is_some()) { note.site = None; continue; }
            let Some((works, _)) = look.board.works.iter().rev().find(|(_, w)| w.site == note.site) else { continue };
            let deal = look.books.deal(*id);
            let Terms::Loan { kind, lent, owed, rate, days, .. } = deal.terms else { continue };
            note.site = None;
            let terms = Terms::Loan { kind, lent, owed, rate, days, against: Pledge::Works(works) };
            tray.book(Party::Bank(me), 0, BookAct::Alter { deal: *id, terms, until: deal.until });
        }
    }
}

/// The building is over. What was added up while it rose is now paid back in even payments
/// over the time that was agreed, and at the rate that was agreed, also where the bank had stopped
/// counting it meanwhile.
fn settle_down(look: &Look, me: BankId, id: DealId, note: &mut Note, tray: &mut Tray) {
    let deal = look.books.deal(id);
    let Terms::Loan { kind, lent, owed, days, against, .. } = deal.terms else { return };
    let rate = note.agreed;
    let days = days.max(365);
    let against = match deal.from {
        // The plant went to the works that asked for it.
        Party::Works(id) => {
            note.site = None;
            Pledge::Works(id)
        }
        // What was lent on taxes stands on them when the thing is built as well: a road without a toll pays nobody, and next to a debt that was
        // called one on the road the same taxes were promised once more.
        _ if against == Pledge::Taxes => {
            note.site = None;
            against
        }
        _ => note.becomes.unwrap_or(against),
    };
    let terms = Terms::Loan { kind, lent, owed, rate, days, against };
    tray.book(Party::Bank(me), 0, BookAct::Alter { deal: id, terms, until: Some(look.day + days) });
    note.project = None;
    note.over = false;
    note.halted = false;
    note.looked = look.day;
}

/// The plan in a town that has waited long enough to be called refused, and earns most.
fn best_waiting(look: &Look, town: TownId, waiting: &Waiting) -> Option<(Party, f32)> {
    waiting
        .list
        .iter()
        .filter_map(|id| Some((*id, look.board.projects.get(*id)?)))
        .filter(|(_, line)| line.town == town && look.day - line.since > 14)
        .filter(|(id, line)| {
            // A railway company that still gathers its founders' coin asks no lender. Neither
            // does whoever has the coin for all of it, and waits for the ground.
            let who = Party::Project(*id);
            let has: Coin = look.books.purses_of(who).into_iter().map(|p| look.books.can_pay(p)).sum();
            line.for_whom != who && has < line.bill
        })
        // By the name of today. The farms of a town that was given up build nothing any more, though their plan is still on the list.
        .filter_map(|(_, line)| Some((look.who_now(line.for_whom)?, (line.a_year.to_f64().0 / line.bill.to_f64()) as f32)))
        .max_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
}

/// Adds the plans that have come onto the board, and forgets those that have begun or were
/// given up.
pub(crate) fn follow_plans(look: &Look, waiting: &mut Waiting) {
    let all = &look.board.projects;
    let new = waiting.seen as usize;
    waiting.list.extend((new..all.len()).map(ProjectId::new));
    waiting.seen = all.len() as u32;
    waiting.list.retain(|id| all.get(*id).is_some_and(|line| line.state == ProjectState::Waiting));
}

/// The most that a bank may have in the thing behind this loan, others' coin in it counted, so that whoever borrows owes it no
/// more in all than it lends to one name.
fn left_for_him(look: &Look, bank: Party, one_name: f64, id: DealId) -> f64 {
    let deal = look.books.deal(id);
    let Terms::Loan { against, .. } = deal.terms else { return 0.0 };
    let owes_it: Coin = look.books.owes(deal.from).into_iter().filter(|d| *d != id).map(|d| look.books.deal(d)).filter(|d| d.to == bank).map(|d| match d.terms {
        Terms::Loan { owed, .. } => owed,
        _ => Coin::NONE,
    }).sum();
    (one_name - owes_it.to_f64()).max(0.0) + others_on(look, deal.from, against, id).0.to_f64()
}
