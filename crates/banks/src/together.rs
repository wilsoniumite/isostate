//! Large plans that the banks of several towns carry together (design page 11, "Paying for what takes years to build").
//!
//! No bank lends one name more than a part of what it owns itself, and it is right not to. So a canal or a power station
//! finds in its own town a quarter of what it needs, at the best, and waits for ever for the rest, with coin enough lying in
//! the towns round about. There the banks do what they have always done: each sends somebody with some coin to the
//! town where the plan is read out, who bids for a part of it on the day on which loans meet. Each reads the papers with its own
//! eyes, each has a loan of its own with the same pledge behind it, and if the thing fails they share by one share
//! (`fail`). Nobody has to lead and nobody signs for the others.
//!
//! What the plan pays back is paid to him there, and comes home with him. He asks a little more than at home, the more the further it is, for the
//! riding and because he does not see the thing every day. What nobody wanted comes home too.
//!
//! A purse that a bank has in another town is all that is kept of this. Its coin is the bank's, and is not counted on for whoever
//! comes to the counter today: if there is too little for them it is sent for ([`Bank::call_home`]).

use crate::memory::{Bank, at};
use crate::papers::Goes;
use base::*;
use board::{Look, ProjectState, Tray};
use books::{BookAct, Terms, Why};
use facts::{LoanKind, Ware};
use market::Ask;

/// A town in which something is to be built that is more than its own bank may lend to one name, and pounds still wanted for it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Large {
    pub town: TownId,
    pub kind: LoanKind,
    pub wants: f64,
    /// Since when the first of them is read out there.
    pub since: Day,
}

/// Days for which somebody has asked whom no bank serves: long enough that the banker of the next town has heard of it.
const ASKED_LONG: i32 = 60;

/// Which plans of which towns are too large for the bank there. Looked up once for all banks that count on a day.
pub(crate) fn large(look: &Look) -> Vec<Large> {
    // What the bank of a town lends to one name, and what lies in its till.
    let mut theirs = vec![(0.0f64, 0.0f64); look.board.towns.len()];
    for (_, b) in look.board.banks.iter().filter(|(_, b)| b.serves()) {
        if let Some(n) = theirs.get_mut(b.town.index()) { *n = (n.0.max(cost::to_one_name(look, b.own)), n.1.max(b.till.to_f64())); }
    }
    let mut out: Vec<Large> = Vec::new();
    for (id, p) in look.board.projects_alive().filter(|(_, p)| matches!(p.state, ProjectState::Waiting | ProjectState::Rising | ProjectState::Stopped)) {
        let rest = (p.bill - p.spent).to_f64();
        let (one, till) = theirs.get(p.town.index()).copied().unwrap_or_default();
        // Most things that are built are small, and their purses need not be looked into.
        if p.bill.to_f64() <= one.max(cost::least_deed(look) * 10.0) { continue; }
        // What the bank of the place has lent it is gone from what it may. On taxes it lends as much as they bear, whatever it owns (`papers`), and only its till sets an
        // end to that: coin of other banks would lie in the town for years beside a hall for which the bank there pays.
        let lent = || look.books.owes(Party::Project(id)).into_iter().map(|d| look.books.deal(d)).filter_map(|d| match (d.to, &d.terms) {
            (Party::Bank(b), Terms::Loan { owed, .. }) if look.board.banks.get(b).is_some_and(|b| b.town == p.town) => Some(owed.to_f64()),
            _ => None,
        }).sum::<f64>();
        let on_taxes = matches!(p.for_whom, Party::Council(_) | Party::State);
        let may = if on_taxes { till } else { (one - lent()).max(0.0) };
        let has: f64 = look.books.purses_of(Party::Project(id)).into_iter().map(|x| look.books.can_pay(x).to_f64()).sum();
        let wants = rest - has;
        // And what the one hall will have out of it is not there for the next.
        if let (true, Some(n)) = (on_taxes, theirs.get_mut(p.town.index())) { n.1 -= wants.min(may).max(0.0); }
        if wants <= may { continue; }
        let kind = cost::lent_on_as(p.for_whom, &p.what);
        match out.iter_mut().find(|l| l.town == p.town && l.kind == kind) {
            Some(l) => (l.wants, l.since) = (l.wants + wants - may, l.since.min(p.since)),
            None => out.push(Large { town: p.town, kind, wants: wants - may, since: p.since }),
        }
    }
    // Where no bank serves, the attorney of the place writes to the bank of the next town for those who ask him in vain and have land or a house to pledge: that is what
    // attorneys carried from town to town, for anybody can go and look at it. A shopkeeper has to be known. A bank that sent its man round with ten pounds for each of them
    // had lost a third of it within two years, and its savers' coin with it. What a month asks for is told once a week.
    for (town, _) in look.board.towns_alive().filter(|t| !look.board.banks.iter().any(|(_, b)| b.town == t.0 && b.serves())) {
        for kind in [LoanKind::Safe] {
            let wants = crate::worth::line(look, town, look.facts.ware(Ware::Loan(kind))).map_or(ByMonth::NONE, |l| l.lacking().to_f64()).a_week().0;
            if wants < cost::least_deed(look) { continue; }
            match out.iter_mut().find(|l| l.town == town && l.kind == kind) {
                Some(l) => l.wants += wants,
                None => out.push(Large { town, kind, wants, since: look.day - ASKED_LONG }),
            }
        }
    }
    out
}

impl Bank {
    /// What lies in its purses in other towns.
    pub fn away(&self, look: &Look, me: BankId) -> Coin { self.purses_away(look, me).into_iter().map(|(p, _)| look.books.coin(p)).sum() }

    pub(crate) fn purses_away(&self, look: &Look, me: BankId) -> Vec<(PurseId, TownId)> {
        look.books.purses_of(Party::Bank(me)).into_iter().filter(|p| Some(*p) != self.purse).map(|p| (p, look.books.purse(p).home)).collect()
    }

    /// Once a week: who is sent where with how much, and who comes home.
    pub fn send_agents(&mut self, look: &Look, me: BankId, large: &[Large], goes: &Goes, tray: &mut Tray) {
        let (Some(till), who) = (self.purse, Party::Bank(me)) else { return };
        let away = self.purses_away(look, me);
        // However far it is, as long as a road leads there and the ride is paid for. A longer one is a dearer loan, so whoever is near
        // is asked first.
        // Nobody rides before he has heard of it.
        let heard = |l: &Large| look.board.has_heard(self.town, board::LivesOn::Business, l.town, l.since);
        let rides = |l: &Large| l.town != self.town && heard(l) && self.asks_there(look, l.town, l.kind).is_some();
        let sound = cost::fear_for(look, me) <= 0.0;
        // Coin that is not wanted there any more, and what was paid back there.
        for (purse, town) in &away {
            let wanted: f64 = if sound { large.iter().filter(|l| l.town == *town && rides(l)).map(|l| l.wants).sum() } else { 0.0 };
            let over = look.books.coin(*purse) - Coin::from_f64(wanted);
            if over.is_some() { tray.book(who, 0, BookAct::Pay { from: *purse, to: till, most: over, why: Why::Moved }); }
        }
        if !sound { return; }
        // The coin that a usual month at home does not ask for, and half of that at once at the most.
        let c = self.counted;
        let mut idle = (self.metal_left(look, goes) - c.claims - c.soon - self.owners_wait).to_f64() - self.restless();
        let mut plans: Vec<&Large> = large.iter().filter(|l| rides(l)).collect();
        plans.sort_by(|a, b| b.wants.total_cmp(&a.wants).then(a.town.cmp(&b.town)));
        let one_name = cost::to_one_name(look, self.counted.own());
        for l in plans {
            if idle < cost::least_deed(look) * 10.0 { break; }
            let Some((purse, _)) = away.iter().find(|a| a.1 == l.town) else {
                // Somebody takes a room at the inn there. He can be sent coin from tomorrow on.
                tray.book(who, 0, BookAct::Open { owner: who, town: l.town });
                continue;
            };
            let there = look.books.coin(*purse).to_f64();
            let sends = (l.wants - there).min(one_name - there).min(idle / 2.0);
            if sends < cost::least_deed(look) { continue; }
            idle -= sends;
            tray.book(who, 0, BookAct::Pay { from: till, to: *purse, most: Coin::from_f64(sends), why: Why::Moved });
        }
    }

    /// What a loan has to bring in another town: what the bank asks at home, and the ride. None where it lends nothing on such things, and
    /// where that is more than the law lets it take or than a partner there would want: then nobody rides.
    fn asks_there(&self, look: &Look, town: TownId, kind: LoanKind) -> Option<f64> {
        let asks = cost::bank_asks(look, self.town, self.asks[at(kind)], town)?;
        // It has to be better than to leave the coin in the till, when the ride is paid.
        (self.rate(look, kind, 0.0, 0.0, self.lends[at(kind)])?.at_least + cost::ride(look, self.town, town)? <= asks).then_some(asks)
    }

    /// On the day on which loans meet there: he offers what he has with him, a little dearer than the bank does at home.
    pub fn offer_away(&self, look: &Look, me: BankId, goes: &Goes, tray: &mut Tray) {
        for (purse, town) in self.purses_away(look, me) {
            for kind in Ware::LOANS {
                let ware = look.facts.ware(Ware::Loan(kind));
                let has = look.books.coin(purse) - goes.there.get(&purse).copied().unwrap_or_default();
                if !has.is_some() || !look.meets(town, ware) { continue; }
                let Some(least) = self.asks_there(look, town, kind) else { continue };
                let one = Amount(Coin::from_f64(cost::to_one_name(look, self.counted.own())).0);
                // He has not come for the loans of shopkeepers, whom only the bank of the place knows. Where there is none he lends small sums as well, on land and houses.
                let serves = look.board.banks.iter().any(|(_, b)| b.town == town && b.serves());
                let from = Amount::from_f64(self.least[at(kind)].max(cost::least_deed(look) * if serves || kind == LoanKind::Venture { 10.0 } else { 1.0 }));
                tray.ask(town, ware, Ask { who: Party::Bank(me), purse, store: None, amount: Amount(has.0), least: Price::from_f64(least), each: Some([from, one]), what: None });
            }
        }
    }
}
