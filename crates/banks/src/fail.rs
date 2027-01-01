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
//! A firm that has no works left is no longer passed on. Its things are sold on their market days, by whoever ran it, and
//! that takes as long as it takes: a barn of yarn in a small town goes by the bale. Lenders get what comes in, month by
//! month, and only when there is nothing left, or after some years, is the rest given up for lost.
//!
//! # Who pays the rest
//!
//! A loss does not end at the door of the works. By the old law whoever owned a part of it answers for its debts with
//! all he has. So what the things did not bring is asked of the owners, each for his part, month after month for some
//! years: whatever they have beyond a bare living, and what comes in to them later from their rents and their work. That
//! is what a lender lent on, in a time when nobody knew what a mill was worth. A law of limited companies ends it: from
//! that day on owners lose what they put in and no more, and lenders have to look at the mill.
//!
//! # When a bank fails
//!
//! It owes more than it has, or people have been coming for coin in vain for some time. Then the doors shut. The notes
//! in everybody's purse are paper from that morning on, and a claim like a savings book (`books::Paper`). Nobody
//! gets anything out, and nobody puts anything in. What borrowers pay, what lies at other banks and what the owners
//! are called on for comes into the till, and from time to time it is shared out, to everybody by one share. After some years
//! what is still owed to it is sold to another bank, that is shared out as well, and the rest is lost.
//! If its loans turn out better than people feared, or its owners pay up, it opens again.
//!
//! The coin that cannot be got at does as much harm as the coin that is lost: whoever had a hundred pounds there
//! has no hundred pounds to pay the harvesters with. That is what makes a bank's failure a bad year for a whole town.
//!
//! # Why failures should not run in a chain without end
//!
//! A loss lands once. Where several banks wait for one borrower, one of them asks the question
//! for all, and each reads in the books what it has lost by it. The lender's own coin takes
//! the loss first, and only when that is gone do savers lose. A chain can still run: a small bank whose balance lies at
//! a large one that has shut its doors has no coin for its own savers. That is a crash, and it is
//! meant to be possible.

use crate::Banks;
use crate::given;
use crate::memory::{Bank, Called, Hurt, Winding, at};
use crate::on_trust;
use crate::worth;
use base::*;
use board::{Call, Door, Happening, LivesOn, Look, Thing, Tray, What};
use books::{BookAct, BookDone, Pledge, Terms, Why};
use cost::OwnersOwe;
use cost::roll::Roll;
use std::collections::BTreeMap;

/// Tag of a debt that is written off: this, and the number of the promise. The answer says how
/// much it really was. The world uses it as well, for what a bank was owed by somebody who is no more.
pub const LETS_GO: u32 = 1 << 31;

impl Banks {
    /// So much of a debt was let go today, and whoever was owed it has lost it. A bank learns
    /// from it whether it judged the borrower itself or another bank did.
    pub(crate) fn let_go(&mut self, look: &Look, id: DealId, answer: &BookDone) {
        let BookDone::Paid(lost) = answer else { return };
        let Some(deal) = look.books.get_deal(id) else { return };
        let Party::Bank(lender) = deal.to else { return };
        let Some(bank) = self.banks.get_mut(lender) else { return };
        match crate::ledger::lent_as(deal) {
            // A part of it may have been given up for lost before.
            Some((kind, owed)) => {
                let coin = bank.loans.get_mut(&id).filter(|n| n.key == deal.key).map_or(*lost, |n| n.lets_go(owed + *lost, owed));
                bank.loses_on(kind, coin.to_f64());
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

/// Days for which people can come in vain before a house has to shut its doors.
const WAITED: i32 = 60;

/// What somebody who is called on for a debt can spare today, and out of which purse. Families keep what they
/// live on for some months. Another bank answers with its own coin and never with that of its savers.
fn can_spare(look: &Look, who: Party) -> Option<(PurseId, Coin)> {
    let purse = look.books.purses_of(who).first().copied()?;
    let has = look.books.can_pay(purse);
    let spares = match who {
        Party::Group(g) => {
            // The board says it by the head.
            let g = look.board.groups.get(g)?;
            let heads = (g.women + g.men + g.children) as f64;
            let a_year = g.income.iter().map(|i| i.to_f64()).sum::<ByYear<f64>>() * heads;
            has - Coin::from_f64((a_year * look.given(&given::LEFT_TO_LIVE)).a_month().0)
        }
        Party::Bank(b) => look.board.banks.get(b).map_or(Coin::NONE, |b| b.own).min(look.books.coin(purse)),
        _ => has,
    };
    Some((purse, spares.at_least_none()))
}

/// Has somebody, and what hangs together with him, the coin for all that they are behind with? Then it is paid today, each debt out of the purses of whoever owes it
/// and, where these are short, out of those of the others: a works that is behind while its firm has a full chest.
fn pays_now(look: &Look, family: &[Party], court: Party, first: f64, tray: &mut Tray) -> bool {
    // A few days' interest comes on top of what is behind on a loan.
    let behind = |id: DealId| {
        let d = look.books.deal(id);
        let rate = match d.terms { Terms::Loan { rate, .. } => rate.to_f64(), Terms::Trust { .. } => 0.0, _ => return None };
        d.behind.is_some().then(|| Coin::from_f64(d.behind.to_f64() * (1.0 + rate * d.every as f64 / rate::YEAR)) + Coin(1))
    };
    let due: Vec<(DealId, Party, Coin)> = family.iter().flat_map(|p| look.books.owes(*p).into_iter().filter_map(move |id| Some((id, *p, behind(id)?)))).collect();
    let mut purses: Vec<(Party, PurseId, Coin)> = family.iter().flat_map(|p| look.books.purses_of(*p).into_iter().map(move |x| (*p, x, look.books.can_pay(x)))).collect();
    let has: Coin = purses.iter().map(|p| p.2).sum();
    if due.is_empty() || has.to_f64() < first + due.iter().map(|d| d.2.to_f64()).sum::<f64>() { return false; }
    for (id, who, much) in due {
        let mut left = much;
        // His own the books find by themselves.
        purses.sort_by_key(|p| p.0 != who);
        for (whose, purse, has) in purses.iter_mut().filter(|p| p.2.is_some()) {
            let pays = left.min(*has);
            if !pays.is_some() { break; }
            (*has, left) = (*has - pays, left - pays);
            if *whose != who { tray.book(court, 0, BookAct::Pay { from: *purse, to: look.books.deal(id).from_purse, most: pays, why: Why::Moved }); }
        }
        tray.book(court, 0, BookAct::Settle { deal: id, coin: much });
    }
    true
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

/// Why somebody could not pay: another took him along, or he owed more than he had.
fn because(has: f64, owes: f64, along: Option<&Hurt>) -> Said {
    match along {
        Some(h) => Said::new("banks.failed.taken_along").with(name_of(h.by)).with(Arg::Coin(h.coin)),
        None => Said::new("banks.failed.owes_more").with(Arg::Coin(Coin::from_f64(has))).with(Arg::Coin(Coin::from_f64(owes))),
    }
}

/// What a house that is wound up owes to nobody else goes to those who own it, by their parts.
fn to_owners(look: &Look, who: Party, purse: PurseId, coin: Coin, tray: &mut Tray) {
    let owners = look.books.owners(who);
    let shares = share_out(coin.0, &owners.iter().map(|o| o.3 as f64).collect::<Vec<_>>());
    for ((_, _, to, _), share) in owners.into_iter().zip(shares) {
        if share > 0 { tray.book(who, 0, BookAct::Pay { from: purse, to, most: Coin(share), why: Why::WoundUp }); }
    }
}

/// Whoever takes over a stranger's debtors pays for them what they would bring if they had to pay now.
fn ledger_goes_for(look: &Look, good: Coin) -> Coin { good.share(1.0 - worth::haste(look, &given::HASTE_GOING)) }

impl Banks {
    /// Whoever would buy the ledger of a house that is wound up: the nearest open bank that has the coin for it lying
    /// idle. None of them empties its till for a stranger's debtors, or his failure would be its own.
    pub(crate) fn buyer_for(&self, look: &Look, shut: &Bank) -> Option<(BankId, PurseId)> {
        let here = look.board.towns.get(shut.town)?.middle;
        let price = ledger_goes_for(look, (shut.counted.all_lent() - shut.counted.all_doubt()).at_least_none()).to_f64();
        let far = |b: &Bank| look.board.towns.get(b.town).map_or(f64::MAX, |t| t.middle.far(here));
        self.banks
            .iter()
            .filter(|(_, b)| b.gone.is_none() && b.door == Door::Open && b.counted.own().is_some() && b.counted.free().to_f64() - b.restless() >= price)
            .filter_map(|(id, b)| Some((far(b), id, b.purse?)))
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|b| (b.1, b.2))
    }
}

impl Bank {
    /// Looks into every borrower who has missed a payment, each about once a month.
    pub fn look_into(&mut self, look: &Look, me: BankId, hurt: &[Hurt], tray: &mut Tray) {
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
            self.judge(look, me, id, who, hurt, tray);
        }
    }

    /// Those of its town who have been waited for in vain for the price of goods.
    pub fn wait_in_vain(&mut self, look: &Look, me: BankId, late: &[(TownId, DealId)], hurt: &[Hurt], tray: &mut Tray) {
        let town = self.town;
        let from = late.partition_point(|l| l.0 < town);
        let here = late[from..].iter().take_while(|l| l.0 == town);
        let mut done: Vec<Party> = Vec::new();
        for (_, id) in here {
            if done.is_empty() && !on_trust::on_duty(look, me, self.town) { return; }
            let who = worth::head(look, look.books.deal(*id).from);
            if done.contains(&who) { continue; }
            done.push(who);
            self.judge(look, me, *id, who, hurt, tray);
        }
    }

    fn judge(&mut self, look: &Look, me: BankId, id: DealId, who: Party, hurt: &[Hurt], tray: &mut Tray) {
        let family = worth::family(look, who);
        let mut has = worth::Has::default();
        let (mut loans, mut first, mut lets) = (Vec::new(), 0.0, worth::Lets::new());
        for p in &family {
            has.join(worth::has(look, *p, self.patience, &mut lets));
            let (l, f) = worth::owes(look, *p);
            loans.extend(l);
            first += f;
        }
        let owed: f64 = loans.iter().map(|l| l.1.to_f64()).sum();
        let me_party = Party::Bank(me);
        // A family that borrowed on its field has not paid when its corn was sold, was given half as long again, and has not paid then either.
        // He lent on the field and on nothing else: he has as much of it as the debt comes to, however much else is theirs.
        if let (Party::Group(g), Terms::Loan { against: Pledge::Ground(_), owed, .. }) = (who, &look.books.deal(id).terms)
            && self.loans.get(&id).is_some_and(|n| n.waits)
            && let Some(town) = look.board.groups.get(g).map(|g| g.town)
        {
            let deal = look.books.deal(id);
            tray.book(me_party, LETS_GO + id.0, BookAct::WriteOff { deal: id, coin: *owed });
            tray.call(Call::GroundTaken { by: deal.to, purse: deal.to_purse, from: who, town, coin: *owed });
            return;
        }
        // Has he the coin by now, in whatever drawer? Then he pays what is due, and nobody has to give him time for it.
        if pays_now(look, &family, me_party, first, tray) { return; }
        // Whoever has been given time already, and has let it go by, is worth what a hurried sale brings, and is given no more of it.
        let missed = look.books.deal(id).missed;
        let again = match look.books.deal(id).terms {
            Terms::Trust { .. } => missed > on_trust::IN_VAIN,
            _ => self.loans.get(&id).is_some_and(|n| n.waits),
        };
        // A payment on a loan is due again within the month. Whoever has just been given time for it has it: he is asked as often as one who had goods on trust.
        if again && missed < on_trust::IN_VAIN { return; }
        if !again && has.kept >= first + owed {
            let deal = look.books.deal(id);
            // Whoever sold him goods waits another quarter, all of them alike.
            for (id, _) in &loans {
                let d = look.books.deal(*id);
                if matches!(d.terms, Terms::Trust { .. }) && d.behind.is_some() {
                    tray.book(me_party, 0, BookAct::Alter { deal: *id, terms: d.terms.clone(), until: Some(look.day + on_trust::GIVEN_TIME) });
                }
            }
            let Terms::Loan { days, .. } = deal.terms else { return };
            // Half as long again as it was to run, from today; or until its own last day, if that is later still.
            let until = look.day + (days / 2).max(90);
            tray.book(me_party, 0, BookAct::Alter { deal: id, terms: deal.terms.clone(), until: Some(deal.until.map_or(until, |u| u.max(until))) });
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

        // A firm that is being wound up sells its last things, and pays as they go.
        if let Party::Firm(f) = who
            && look.board.firms.get(f).is_some_and(|f| f.works.is_empty())
            && has.kept > first
            && (look.books.deal(id).missed as f64) < 12.0 * look.given(&given::WINDS_UP)
        {
            return;
        }

        let bears = if owed > 0.0 { ((has.hurried - first) / owed).clamp(0.0, 1.0) } else { 0.0 };
        let mut lost_here = 0.0;
        let mut lost_by: Vec<(Party, f64)> = Vec::new();
        let mut takes: Vec<(Party, PurseId, Coin)> = Vec::new();
        for (loan, owed) in &loans {
            let deal = look.books.deal(*loan);
            let lost = *owed - owed.share(bears);
            // A promise that was passed on goes back to whoever is good for it, and he loses by it.
            let (loser, _) = on_trust::stands_for(look, *loan);
            // A lender on farmland has the land for what it does not get back, and sells it.
            let has_the_land = matches!((who, &deal.terms), (Party::Farms(_) | Party::Group(_), Terms::Loan { against: Pledge::Ground(_), .. }));
            // What the land does not cover of a loan to the farms only `fields` knows, and tells the lender. So their owners are called on for
            // what a lender is told he has lost, on the evening on which he is told (`lib.rs`, hear), and here for the rest.
            let told = matches!((who, &deal.terms), (Party::Farms(_), Terms::Loan { .. })) && (has_the_land || !matches!(deal.to, Party::Bank(_)));
            if !told { lost_by.push((loser, lost.to_f64())); }
            if matches!(deal.terms, Terms::Trust { .. }) {
                if loser != deal.to { tray.book(me_party, 0, BookAct::GoesBack { deal: *loan }); }
                if lost.is_some() { tray.call(Call::NotPaid { who: deal.from, to: loser, lost, lent: None }); }
                if bears > 0.0 { tray.book(me_party, 0, BookAct::Alter { deal: *loan, terms: deal.terms.clone(), until: Some(look.day + on_trust::GIVEN_TIME) }); }
            }
            tray.book(me_party, LETS_GO + loan.0, BookAct::WriteOff { deal: *loan, coin: lost });
            // A neighbour who lent has to be told. A bank reads it in its own ledger (`let_go`). Of what was lent on land
            // `fields` tells him, who knows how much of it the land covers.
            if let Terms::Loan { kind, .. } = deal.terms && !matches!(deal.to, Party::Bank(_)) && lost.is_some() && !has_the_land {
                tray.call(Call::NotPaid { who: deal.from, to: deal.to, lost, lent: Some(kind) });
            }
            // An attorney has lost nothing himself. He tells what those lost whose papers he minds.
            if deal.to == me_party || self.door == Door::Notary { lost_here += lost.to_f64(); }
            // One piece of land for all it had lent.
            if has_the_land && lost.is_some() {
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

        self.call_on_owners(look, who, lost_by);
        let where_it_lies = match who { Party::Farms(town) => Some(town), Party::Group(g) => look.board.groups.get(g).map(|g| g.town), _ => None };
        if let Some(town) = where_it_lies {
            for (by, purse, coin) in takes { tray.call(Call::GroundTaken { by, purse, from: who, town, coin }); }
        }

        // Somebody who has given up already has nothing left that anybody could take over, and it was told when he did.
        if look.board.gone_since(who).is_some() { return; }
        let against = if let Terms::Loan { against, .. } = look.books.deal(id).terms { Some(against) } else { None };
        // A firm, a merchant or a company has owners, and they change. A town, the state, the
        // farms of a district and a household stay who they are, with less debt.
        let to = match who {
            Party::Firm(_) | Party::Works(_) | Party::Merchant(_) | Party::Project(_) => self.new_owner(look, me, who),
            _ => who,
        };
        // Nobody loses anything by it and nobody takes anything over: a family that has more than it owes and no coin has a new agreement, and has not failed.
        if to == who && bears >= 1.0 { return; }
        tray.call(Call::Failed { who, to, pledge: against });
        let along = on_trust::taken_along(hurt, who, first + owed - has.kept, first + owed);
        if against.is_none() {
            let waited: Vec<Party> = loans.iter().filter(|l| matches!(look.books.deal(l.0).terms, Terms::Trust { .. })).map(|l| on_trust::stands_for(look, l.0).0).collect();
            let lost: f64 = loans.iter().map(|l| l.1.to_f64()).sum::<f64>() * (1.0 - bears);
            return self.tell_not_paid(look, me, who, [if again { has.hurried } else { has.kept }, first + owed, lost], waited, (along, again), tray);
        }
        self.tell_failed(look, me, who, has.kept, first + owed, lost_here, along, tray);
    }

    /// Whoever takes over: somebody of this town who lives by business, or by what they own,
    /// or by work, in that order. Among them luck decides, and those with more coin come up
    /// more often. The bank itself where there is nobody.
    fn new_owner(&self, look: &Look, me: BankId, who: Party) -> Party {
        let old: Vec<Party> = look.books.owners(who).into_iter().map(|o| o.1).collect();
        for lives in [LivesOn::Business, LivesOn::Property, LivesOn::Shopwork, LivesOn::Office] {
            let (mut people, mut weights) = (Vec::new(), Vec::new());
            for (id, g) in look.board.groups_in(self.town) {
                if g.lives_on == lives && g.women + g.men > 0 && !old.contains(&Party::Group(id)) {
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
    fn tell_failed(&self, look: &Look, me: BankId, who: Party, has: f64, owes: f64, lost: f64, along: Option<&Hurt>, tray: &mut Tray) {
        // The borrower's own story is told by whoever runs it. This is the bank's side of it,
        // so that a crash can be followed from the loan that failed first.
        let what = if matches!(who, Party::State | Party::Council(_)) { What::TreasuryShort } else { What::FirmFailed };
        let word = match (self.door == Door::Notary, matches!(who, Party::Council(_))) {
            (false, false) => "banks.failed.borrower",
            (true, false) => "banks.failed.neighbour",
            (false, true) => "banks.failed.council",
            (true, true) => "banks.failed.council.neighbour",
        };
        tray.tell(Happening {
            day: look.day,
            what,
            of: vec![Thing::Bank(me), Thing::Town(self.town)],
            at: look.board.towns.get(self.town).map(|t| t.middle),
            said: Said::new(word).with(name_of(who)).with(Arg::Town(self.town)).with(Arg::Coin(Coin::from_f64(owes))).with(Arg::Coin(Coin::from_f64(lost))),
            because: Some(because(has, owes, along)),
            weight: self.weighs(look, lost),
        });
    }

    /// Somebody failed who owed for goods. It is the town's news and not the bank's: who waited, and whether he himself was
    /// taken along by another.
    #[allow(clippy::too_many_arguments)]
    fn tell_not_paid(&self, look: &Look, me: BankId, who: Party, [has, owes, lost]: [f64; 3], mut waited: Vec<Party>, (along, again): (Option<&Hurt>, bool), tray: &mut Tray) {
        waited.sort_unstable();
        waited.dedup();
        let mut of = vec![Thing::Bank(me), Thing::Town(self.town)];
        of.extend(waited.iter().chain([&who]).filter_map(|p| match p { Party::Works(w) => Some(Thing::Works(*w)), Party::Firm(f) => Some(Thing::Firm(*f)), _ => None }));
        tray.tell(Happening {
            day: look.day,
            what: What::FirmFailed,
            of,
            at: look.board.towns.get(self.town).map(|t| t.middle),
            said: Said::new("banks.failed.on_trust").with(name_of(who)).with(Arg::Town(self.town)).with(Arg::Coin(Coin::from_f64(owes))).with(Arg::Number(waited.len() as f64, Unit::Count)).with(Arg::Coin(Coin::from_f64(lost))),
            because: Some(if again && along.is_none() { Said::new("banks.failed.had_time").with(Arg::Coin(Coin::from_f64(has))).with(Arg::Coin(Coin::from_f64(owes))) } else { because(has, owes, along) }),
            // More so where many lose by it.
            weight: (self.weighs(look, lost) * (1.0 + 0.2 * waited.len() as f32)).min(10.0),
        });
    }

    /// Ordinary news is what costs the town and its land fivepence a head. A bank that has next to nothing
    /// of its own may fall over a few pounds, and that it fell is told by itself.
    fn weighs(&self, look: &Look, lost: f64) -> f32 {
        let people = look.board.towns.get(self.town).map_or(1.0, |t| (t.people + t.country) as f64).max(1.0);
        (lost / (people * 0.02)).min(10.0) as f32
    }

    // ------------------------------------------------------------ those who owned it

    /// What a firm could not pay is asked of those who owned it, as far as the law lets anybody.
    pub fn call_on_owners(&mut self, look: &Look, who: Party, lost_by: Vec<(Party, f64)>) {
        let all: f64 = lost_by.iter().map(|l| l.1).sum();
        let owners = look.books.owners(who);
        let law = cost::owners_owe(look);
        if all < 1.0 || owners.is_empty() || law == OwnersOwe::TheirPart { return; }
        let parts: u32 = owners.iter().map(|o| o.3).sum();
        // What they once put into it nobody wrote down. It is taken to be what the thing was worth when it still
        // paid: as much as was lent on it, since a lender asks for the half.
        let most = |part: u32| (law == OwnersOwe::AsMuchAgain).then(|| Coin::from_f64(all * part as f64 / parts.max(1) as f64 / 2.0));
        self.called.push(Called {
            since: look.day,
            left: Coin::from_f64(all),
            owners: owners.iter().map(|o| (o.1, o.3, most(o.3))).collect(),
            lenders: lost_by.into_iter().filter(|l| l.1 > 0.0).map(|(who, lost)| (who, lost / all)).collect(),
        });
    }

    /// Once a month: whoever still owes for something he owned pays what he can spare.
    pub fn call_in(&mut self, look: &Look, me: BankId, tray: &mut Tray) {
        let who = Party::Bank(me);
        let years = look.given(&given::WINDS_UP);
        // Whoever owned two things that failed can spare his coin once.
        let mut gave: BTreeMap<Party, Coin> = BTreeMap::new();
        for c in &mut self.called {
            // What a lender has lost who has moved in with others is theirs, and so is what an owner owed who has. Where nobody goes on in a lender's place his part is asked of
            // nobody any more, and is no other lender's.
            let gone = |who: Party| look.books.purses_of(who).is_empty();
            let now = |who: Party| if gone(who) { look.last_of(who) } else { who };
            for l in &mut c.lenders { l.0 = now(l.0); }
            for (owner, part, most) in std::mem::take(&mut c.owners) {
                let owner = now(owner);
                // Two that have become one are asked once, for both.
                match c.owners.iter_mut().find(|o| o.0 == owner) {
                    Some(o) => (o.1, o.2) = (o.1 + part, o.2.zip(most).map(|(a, b)| a + b)),
                    None => c.owners.push((owner, part, most)),
                }
            }
            let sum = |of: &[(Party, f64)]| of.iter().map(|l| l.1).sum::<f64>();
            let all = sum(&c.lenders);
            c.lenders.retain(|l| !gone(l.0));
            c.left = c.left.share(sum(&c.lenders) / all);
            let parts: u32 = c.owners.iter().map(|o| o.1).sum();
            let left = c.left.to_f64();
            for (owner, part, most) in &mut c.owners {
                let theirs = Coin::from_f64(left * *part as f64 / parts.max(1) as f64);
                let Some((from, spares)) = can_spare(look, *owner) else { continue };
                let gave = gave.entry(*owner).or_default();
                let pays = theirs.min(spares - *gave).min(most.unwrap_or(Coin(i64::MAX)));
                if !pays.is_some() { continue; }
                *gave += pays;
                let shares = share_out(pays.0, &c.lenders.iter().map(|l| l.1).collect::<Vec<_>>());
                for ((to, _), share) in c.lenders.iter().zip(shares) {
                    if let (true, Some(to)) = (share > 0, look.books.purses_of(*to).first().copied()) { tray.book(who, 0, BookAct::Pay { from, to, most: Coin(share), why: Why::Called }); }
                }
                c.left -= pays;
                if let Some(most) = most { *most -= pays; }
            }
        }
        self.called.retain(|c| c.left >= Coin(ONE) && !c.lenders.is_empty() && look.day.years_since(c.since) < years);
    }

    // ------------------------------------------------------------ the bank itself

    /// Does it owe more than it has, or have people come in vain for too long? Then the doors shut.
    pub fn may_fail(&mut self, look: &Look, me: BankId, tray: &mut Tray) {
        let c = self.counted;
        let hollow = !c.own().is_some() && c.on_demand().is_some();
        // Whoever cannot give coin for his note within some weeks has broken his word, and a court says so. What is asked for is off already in `ready`.
        let broke = self.short_since.is_some_and(|d| look.day - d > WAITED) && self.ready() < 0.0;
        if !hollow && !broke { return; }
        // Before a door is shut the partners are asked. By the old law they are good for it with all they have, and that is
        // why people took the paper of such a house.
        if hollow && !broke && self.partners_pay(look, me, tray) { return; }
        let missing = -c.own();
        let because = if hollow && self.lost_month < missing.to_f64() / 2.0 {
            // No single blow: loan by loan, and year by year.
            Said::new("banks.shut.worn_down").with(Arg::Coin(missing))
        } else if hollow {
            Said::new("banks.shut.lost_on_loans").with(Arg::Coin(missing)).with(Arg::Coin(Coin::from_f64(self.lost_month)))
        } else {
            Said::new("banks.shut.no_coin").with(Arg::Coin(c.claims)).with(Arg::Coin(c.till))
        };
        self.shuts(look, me, true, because, tray);
    }

    /// Partners put in what the bank lacks, if together they can and the law lets anybody ask them; and beyond that as
    /// much of what it needs to go on as they can spare. By the old law they are good for the last shilling, so no house shuts its
    /// doors for want of a few pounds that its partners have in their pockets. Those who can spare more pay more: each
    /// is good for all of it. It is their money in the bank from then on, like what they began with.
    fn partners_pay(&mut self, look: &Look, me: BankId, tray: &mut Tray) -> bool {
        let Some(purse) = self.purse else { return false };
        if cost::owners_owe(look) == OwnersOwe::TheirPart { return false; }
        let hole = -self.counted.own() + Coin(ONE);
        let mut lacks = hole + Coin::from_f64(self.at_stake(look) / 2.0);
        if cost::owners_owe(look) == OwnersOwe::AsMuchAgain { lacks = lacks.min(self.good_for); }
        let can: Vec<(PurseId, Coin)> = look.books.owners(Party::Bank(me)).into_iter().filter_map(|o| can_spare(look, o.1)).filter(|o| o.1.is_some()).collect();
        let all: Coin = can.iter().map(|c| c.1).sum();
        lacks = lacks.min(all);
        if lacks < hole { return false; }
        let asked = lacks;
        for (from, spares) in can {
            let pays = Coin((asked.0 as i128 * spares.0 as i128 / all.0.max(1) as i128) as i64 + 1).min(spares).min(lacks);
            if !pays.is_some() { continue; }
            tray.book(Party::Bank(me), 0, BookAct::Pay { from, to: purse, most: pays, why: Why::Founded });
            lacks -= pays;
        }
        self.called_for = asked - lacks;
        self.good_for = (self.good_for - self.called_for).at_least_none();
        tray.tell(self.said_of(look, me, Said::new("banks.partners_pay").with(Arg::Town(self.town)).with(Arg::Coin(asked)), None, 1.5));
        true
    }

    /// The doors shut, and what it owes becomes a claim on what it has: because it has failed, or because somebody closed it or its town has ended.
    pub fn shuts(&mut self, look: &Look, me: BankId, failed: bool, because: Said, tray: &mut Tray) {
        let who = Party::Bank(me);
        let c = self.counted;
        let claims = c.on_demand();
        self.door = Door::Shut;
        self.winding = Some(Winding { since: look.day, claims, ..Winding::default() });
        self.failed = failed.then_some(look.day);
        self.owners_wait = Coin::NONE;
        self.asks = [0.0; 2];
        tray.book(who, 0, BookAct::Shut { bank: me });
        // The clerks go. What is still to be written the partners write themselves.
        Roll::of(look.books, who).all_go(|act| tray.book(who, 0, act));
        let missing = -c.own();
        let lose = (missing.to_f64() / claims.to_f64().max(1.0)).clamp(0.0, 1.0);
        tray.call(Call::BankStopped { bank: me, savers_lose: lose as f32 });
        tray.tell(Happening {
            day: look.day,
            what: What::BankFailed,
            of: vec![Thing::Bank(me), Thing::Town(self.town)],
            at: look.board.towns.get(self.town).map(|t| t.middle),
            said: Said::new(if failed { "banks.shut" } else { "banks.closed" }).with(Arg::Town(self.town)).with(Arg::Coin(claims)).with(Arg::Number(lose, Unit::Share)),
            because: Some(because),
            // It is news by what lay there: beside a pound for everybody in the town. A bank with nothing of its own and
            // next to nothing of others is a crumb short now and then, and nobody but its clerk would ever hear of it.
            weight: ((5.0 + 5.0 * lose) * claims.to_f64() / (claims.to_f64() + look.board.towns.get(self.town).map_or(1.0, |t| t.people as f64).max(1.0))) as f32,
        });
    }

    /// Once a month a house with its doors shut calls in what it can and shares out what has come.
    pub fn wind_up(&mut self, look: &Look, me: BankId, buyer: Option<(BankId, PurseId)>, tray: &mut Tray) {
        let who = Party::Bank(me);
        let (Some(purse), Some(mut w)) = (self.purse, self.winding) else { return };
        self.look_through(look, me, tray);
        let claims: Vec<(DealId, Coin)> = look.books.owes(who).into_iter().filter_map(|id| match look.books.deal(id).terms {
            Terms::Savings { owed } if owed.is_some() => Some((id, owed)),
            _ => None,
        }).collect();
        let owes: Coin = claims.iter().map(|c| c.1).sum();
        if w.claims < owes { w.claims = owes; }
        w.paid = w.claims - owes;
        let till = look.books.coin(purse);
        let c = self.counted;
        let good = (c.all_lent() - c.all_doubt()).at_least_none();
        let old = look.day.years_since(w.since);

        // The owners answer for what is missing.
        let missing = owes - till - good - c.to_banks;
        if missing.is_some() && old < look.given(&given::WINDS_UP) { self.call_on_partners(look, me, purse, missing, &mut w, tray); }

        // Better than people feared: with what the owners have paid up it can meet everybody, and has as much coin
        // at hand as a careful house would.
        let solvent = -missing.to_f64() > self.at_stake(look) / 2.0;
        let sound = solvent && till.to_f64() > owes.to_f64() * self.month_share() * 2.0;
        if owes.is_some() && sound && self.failed.is_some() && old < look.given(&given::WINDS_UP) / 2.0 {
            self.winding = None;
            self.door = Door::Open;
            self.short_since = None;
            tray.book(who, 0, BookAct::Unshut { bank: me });
            tray.tell(self.said_of(look, me, Said::new("banks.opens_again").with(Arg::Town(self.town)).with(Arg::Coin(owes)), None, 3.0));
            return;
        }

        // To everybody by one share, when there is enough to be worth the walk.
        // A house that has more than it owes and was only out of coin keeps together what comes in, for some two
        // years, and means to open again. Of those that broke in England in 1825 a third were paying by 1828.
        if solvent && owes.is_some() && self.failed.is_some() && old < look.given(&given::HOPES) {
            self.winding = Some(w);
            return;
        }
        let from = if old >= look.given(&given::WINDS_UP) { 0.0 } else { look.given(&given::SHARED_FROM) };
        let mut left = till;
        if till.to_f64() >= owes.to_f64() * from && owes.is_some() && till.is_some() {
            let pays = till.min(owes);
            let shares = share_out(pays.0, &claims.iter().map(|c| c.1.to_f64()).collect::<Vec<_>>());
            for ((deal, _), share) in claims.iter().zip(shares) {
                if share > 0 { tray.book(who, 0, BookAct::PayOut { deal: *deal, coin: Coin(share) }); }
            }
            let first = !w.paid.is_some();
            w.paid += pays;
            left -= pays;
            if first {
                let part = Arg::Number(pays.to_f64() / w.claims.to_f64().max(1.0), Unit::Share);
                tray.tell(self.said_of(look, me, Said::new("banks.first_dividend").with(Arg::Town(self.town)).with(part).with(Arg::Coin(pays)), None, 1.5));
            }
        }
        self.winding = Some(w);

        // The end: everybody is paid, or it has been long enough; and somebody buys what is left or there is hardly
        // anything left to buy. Where no other bank has the coin for it, the ledger stays open for as long as borrowers pay, and
        // what comes in when nobody is owed anything any more is the owners'.
        let crumbs = good.to_f64() + c.to_banks.to_f64() <= w.claims.to_f64() * look.given(&given::SHARED_FROM);
        let over = !owes.is_some() || old >= look.given(&given::WINDS_UP);
        if (over && (buyer.is_some() || crumbs)) || (crumbs && !till.is_some()) {
            self.close_the_ledger(look, me, purse, owes - (till - left), good, left, buyer, tray);
        } else if !owes.is_some() {
            to_owners(look, who, purse, left, tray);
        }
    }

    /// Owners of a bank are called on for what it lacks, by the law of the day.
    fn call_on_partners(&mut self, look: &Look, me: BankId, purse: PurseId, missing: Coin, w: &mut Winding, tray: &mut Tray) {
        let owners = look.books.owners(Party::Bank(me));
        let parts: u32 = owners.iter().map(|o| o.3).sum();
        let left = match cost::owners_owe(look) {
            OwnersOwe::AllTheyHave => missing,
            OwnersOwe::AsMuchAgain => missing.min(self.good_for),
            OwnersOwe::TheirPart => return,
        };
        for (_, owner, _, part) in owners {
            let Some((from, spares)) = can_spare(look, owner) else { continue };
            let pays = Coin::from_f64(left.to_f64() * part as f64 / parts.max(1) as f64).min(spares);
            if !pays.is_some() { continue; }
            w.called += pays;
            self.good_for = (self.good_for - pays).at_least_none();
            tray.book(Party::Bank(me), 0, BookAct::Pay { from, to: purse, most: pays, why: Why::Called });
        }
    }

    /// What it is still owed goes to another bank for what that gives. The last share is paid out of it, the claims that are
    /// left are lost, and the house is gone: all on one day, or the other bank would stand there for a week with
    /// neither its coin nor the loans.
    #[allow(clippy::too_many_arguments)]
    fn close_the_ledger(&mut self, look: &Look, me: BankId, purse: PurseId, owes: Coin, good: Coin, left: Coin, buyer: Option<(BankId, PurseId)>, tray: &mut Tray) {
        let who = Party::Bank(me);
        // What lies at other banks comes home first.
        if look.books.is_owed(who).iter().any(|d| matches!(look.books.deal(*d).terms, Terms::Savings { owed } if owed.is_some() && !matches!(look.books.deal(*d).from, Party::Bank(b) if look.books.is_shut(b)))) { return; }
        let mut w = self.winding.unwrap_or_default();
        let mut left = left;
        if let (true, Some((_, from))) = (good.is_some(), buyer) {
            let price = ledger_goes_for(look, good).min(look.books.can_pay(from));
            if price.is_some() {
                tray.book(who, 0, BookAct::Pay { from, to: purse, most: price, why: Why::WoundUp });
                left += price;
            }
        }
        // What was shared out this morning is off the claims already, in the order of the tray.
        let claims: Vec<(DealId, f64)> = look.books.owes(who).into_iter().filter_map(|id| match look.books.deal(id).terms {
            Terms::Savings { owed } if owed.is_some() => Some((id, owed.to_f64())),
            _ => None,
        }).collect();
        let last = left.min(owes);
        for ((deal, _), share) in claims.iter().zip(share_out(last.0, &claims.iter().map(|c| c.1).collect::<Vec<_>>())) {
            if share > 0 { tray.book(who, 0, BookAct::PayOut { deal: *deal, coin: Coin(share) }); }
        }
        w.paid += last;
        tray.book(who, 0, BookAct::WoundUp { bank: me });
        // Where everybody has been paid what is over belongs to those who owned it.
        to_owners(look, who, purse, (left - last).at_least_none(), tray);
        for (deal, ..) in look.books.owners(who) { tray.book(who, 0, BookAct::End { deal }); }
        match buyer {
            Some((bank, till)) => tray.book(who, 0, BookAct::PassOn { from: who, to: Party::Bank(bank), home: look.books.purse(till).home }),
            None => {
                // Nobody is left who would take over a debtor. They are let off.
                for id in look.books.is_owed(who) {
                    if let Terms::Loan { owed, .. } | Terms::Savings { owed } | Terms::Trust { owed, .. } = look.books.deal(id).terms { tray.book(who, 0, BookAct::WriteOff { deal: id, coin: owed }); }
                }
            }
        }
        self.into = buyer.map(|b| b.0);
        self.gone = Some(look.day);
        self.winding = None;
        let paid = Arg::Number((w.paid.to_f64() / w.claims.to_f64().max(1.0)).clamp(0.0, 1.0), Unit::Share);
        tray.tell(self.said_of(look, me, Said::new("banks.wound_up").with(Arg::Town(self.town)).with(paid).with(Arg::Coin((w.claims - w.paid).at_least_none())), Some(Said::new("banks.wound_up.took").with(Arg::Year(w.since.year()))), 2.0));
    }

    fn said_of(&self, look: &Look, me: BankId, said: Said, because: Option<Said>, weight: f32) -> Happening {
        Happening { day: look.day, what: What::BankFailed, of: vec![Thing::Bank(me), Thing::Town(self.town)], at: look.board.towns.get(self.town).map(|t| t.middle), said, because, weight }
    }

    /// A house where it kept its balance has shut: how much of its coin lies there, and beside what it has of its own.
    pub fn tell_shut_in(&self, look: &Look, me: BankId, tray: &mut Tray) {
        let c = self.counted;
        let lies: Coin = self.shut_in.iter().map(|s| s.owed).sum();
        let because = Said::new("banks.shut_in.lost").with(Arg::Coin(lies - c.shut_in)).with(Arg::Coin(c.own().at_least_none()));
        let weight = (lies.to_f64() / c.on_demand().to_f64().max(1.0) * 10.0).min(5.0) as f32;
        tray.tell(Happening { what: What::BankShort, ..self.said_of(look, me, Said::new("banks.shut_in").with(Arg::Town(self.town)).with(Arg::Coin(lies)), Some(because), weight) });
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
        // Of all that lay there: what is asked for stands no longer among what is still saved, and beside that alone a queue had no upper end.
        let share = self.counted.claims.to_f64() / (self.counted.claims + self.counted.savers).to_f64().max(1.0);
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
