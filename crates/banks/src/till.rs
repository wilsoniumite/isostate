//! The till: counting it, paying savers and owners out of it, keeping clerks, and sending
//! what nobody here needs to a town where it is wanted.
//!
//! # What keeps the coin from sloshing
//!
//! Each bank does this once a month on a day of its own, looks at a few banks it knows, and
//! moves half of what would make two tills equally full. It sends only where the till is
//! emptier than its own *and* savers are paid enough to be worth the trouble. The first
//! condition points one way between any two banks, so coin never runs in a ring, and it
//! vanishes as the tills draw level.

use crate::found::nearness;
use crate::given;
use crate::memory::{Bank, Counted, Note, at};
use crate::worth::line;
use base::*;
use board::{Look, Tray};
use books::{BookAct, Deal, Terms, WORKING_DAYS, Why};
use facts::Ware;
use market::Bid;

/// Working days in a year.
/// Design page 7 names it.
const BANKING: &str = "banking_insurance";
const DAYS_OF_WORK: f64 = WORKING_DAYS as f64 * 365.0 / 7.0;

impl Bank {
    /// Counts the till and goes through the ledgers, once a week.
    pub fn count(&mut self, look: &Look, me: BankId) {
        let who = Party::Bank(me);
        let Some(purse) = self.purse else { return };
        let before = self.counted;
        let days = (look.day - before.day).max(0) as f64;
        self.lost_month *= 1.0 - (days / 30.0).min(1.0);
        // The ledgers that others kept this week.
        self.bought += (std::mem::take(&mut self.today) - self.bought) / 4.0;
        self.went_under(look, who);
        let mut now = Counted { day: look.day, till: look.books.coin(purse), ..Counted::default() };
        let mut stakes = Vec::new();
        for id in look.books.is_owed(who) {
            let deal = look.books.deal(id);
            match deal.terms {
                Terms::Loan { kind, owed, rate, .. } => {
                    now.lent[at(kind)] += owed;
                    now.loans[at(kind)] += 1;
                    let note = self.loans.entry(id).or_default();
                    if note.key != deal.key {
                        // Not lent by this bank: it came with another that has gone. Its papers
                        // were read long ago.
                        let project = if let Party::Project(p) = deal.from { Some(p) } else { None };
                        *note = Note { key: deal.key, agreed: rate, read: true, most: owed, project, looked: look.day, ..Note::default() };
                    }
                    now.doubt[at(kind)] += owed - note.good(owed);
                    // Interest counts as earned while a borrower keeps up, on a debt that the bank
                    // expects to see again. On a plant that is still rising it is added to the
                    // debt, and nobody can be paid with it yet.
                    if deal.missed == 0 && deal.until.is_some() && !note.waits && note.counts.is_none() {
                        self.earned += owed.to_f64() * rate.to_f64() * days / 365.0;
                    }
                }
                // What it earns there is counted when it is paid.
                Terms::Savings { owed } => now.to_banks += owed,
                Terms::Owned { of: Party::Bank(child), .. } => stakes.push(child),
                _ => {}
            }
        }
        // A loan that is paid, or was passed on, leaves the ledger.
        self.loans.retain(|id, note| {
            let deal = look.books.deal(*id);
            deal.ended.is_none() && deal.to == who && deal.key == note.key
        });
        // Coin put into a young bank counts as long as its shares do, and is lost with them.
        let lost: Coin = self.stakes.iter().filter(|s| !stakes.contains(&s.0)).map(|s| s.1).sum();
        self.lost_month += lost.to_f64();
        self.lost_there += lost.to_f64();
        self.stakes.retain(|s| stakes.contains(&s.0));
        now.to_banks += self.stakes.iter().map(|s| s.1).sum::<Coin>();

        for id in look.books.owes(who) {
            let deal = look.books.deal(id);
            match deal.terms {
                Terms::Savings { owed } => {
                    now.savers += owed;
                    now.claims += deal.behind;
                    now.heads += match deal.to {
                        Party::Group(g) => look.board.groups.get(g).map_or(1.0, |g| (g.women + g.men) as f64),
                        _ => 1.0,
                    };
                }
                Terms::Job { hours_a_day, .. } => {
                    now.hired += hours_a_day;
                    now.wages += deal.a_year();
                }
                _ => {}
            }
        }
        now.soon = before.soon;
        // How restless savings are is learnt from what went, over half a year. What comes in
        // frightens nobody, or the first savers of a young bank would scare it for a decade.
        // Coming and going being alike, twice what the goings say is the whole of it.
        if days > 0.0 && before.savers.is_some() {
            let went = ((before.savers - now.savers).to_f64() / before.savers.to_f64()).max(0.0);
            let week = days / 7.0;
            self.unrest += (2.0 * went * went / week - self.unrest) * (week / 26.0).min(1.0);
        }
        self.counted = now;
    }

    /// Loans that ended with something still owed on them: the borrower was wound up, and a
    /// claim on an empty purse is worth nothing. What is written off while a borrower goes on
    /// is heard on the day itself (`fail`). Of either only that is lost now which the bank had
    /// still counted on.
    fn went_under(&mut self, look: &Look, who: Party) {
        let mut lost = Vec::new();
        for (id, note) in &self.loans {
            let deal = look.books.deal(*id);
            if let Terms::Loan { kind, owed, .. } = deal.terms
                && deal.key == note.key
                && deal.to == who
                && deal.ended.is_some()
            {
                lost.push((kind, note.good(owed).to_f64()));
            }
        }
        for (kind, coin) in lost { self.loses_on(kind, coin); }
    }

    /// Pounds of savings that may well be asked for in a month.
    pub fn restless(&self) -> f64 { self.counted.savers.to_f64() * maths::sqrt(self.unrest * 30.0 / 7.0) }

    /// Closes the month: the ledger is gone through, savers and owners are paid, and the bank
    /// learns from its losses.
    pub fn close_month(&mut self, look: &Look, me: BankId, tray: &mut Tray) {
        let who = Party::Bank(me);
        let Some(purse) = self.purse else { return };
        self.look_through(look, me, tray);
        let days = (look.day - self.paid_on).max(1) as f64;
        let (savers, own) = (self.counted.savers.to_f64(), self.counted.own().to_f64().max(0.0));

        // What borrowers paid, less the clerks. Savers and owners share it in the measure of
        // what each asks for waiting, because the owners' coin is lost first.
        let left = (self.earned - self.counted.wages * days / 365.0 - std::mem::take(&mut self.work)).max(0.0);
        let weight = own * self.patience / look.given(&given::SAVERS_ASK).max(1e-6);
        let part = if savers > 0.0 { left * savers / (savers + weight) } else { 0.0 };
        if savers > 0.0 {
            let rate = part / savers * 365.0 / days;
            self.pays += (rate - self.pays) / 3.0;
            let each = part / savers;
            for id in look.books.owes(who) {
                let deal = look.books.deal(id);
                let Terms::Savings { owed } = deal.terms else { continue };
                let most = owed.times(each);
                if most.is_some() {
                    tray.book(who, 0, BookAct::Pay { from: purse, to: deal.to_purse, most, why: Why::Interest });
                }
            }
        }
        self.earned = 0.0;
        self.paid_on = look.day;
        if own > 0.0 {
            let got = (left - part - self.lost[0] - self.lost[1] - self.lost_there) / own * 365.0 / days;
            self.owners_got += (got - self.owners_got) * (days / 365.0).min(1.0);
        }
        self.lost_there = 0.0;

        for kind in 0..2 {
            // Beside what there was to lose: what is counted on today, and what is gone since.
            let had = (self.counted.lent[kind] - self.counted.doubt[kind]).to_f64() + self.lost[kind].max(0.0);
            if had > 0.0 {
                let share = self.lost[kind] / had * 365.0 / days;
                let learnt = self.loses[kind] + (share - self.loses[kind]) * (days / (365.0 * look.given(&given::LEARNS_YEARS).max(0.1))).min(1.0);
                // A year in which old debts are paid after all teaches nobody to expect a gain.
                self.loses[kind] = learnt.max(0.0);
            }
            self.lost[kind] = 0.0;
        }

        self.pay_owners(look, me, purse, part, tray);
        self.send(look, me, purse, tray);
    }

    /// Owners leave in the bank what they put in and what its loans ask for. A twelfth of
    /// what lies there beyond that goes to them each month.
    fn pay_owners(&mut self, look: &Look, me: BankId, purse: PurseId, paid: f64, tray: &mut Tray) {
        let who = Party::Bank(me);
        let owners = look.books.owners(who);
        if owners.is_empty() {
            // A young bank that nobody has put anything into yet is nobody's. Whoever puts
            // coin in later writes down their share themselves.
            if self.put_in.is_some() { self.first_owners(look, me, purse, tray); }
            return;
        }
        let keeps = self.at_stake(look).max(self.put_in.to_f64());
        let over = (self.counted.own().to_f64() - keeps) / 12.0;
        let over = over.min(self.counted.free().to_f64() - paid);
        if over <= 0.0 || self.counted.claims.is_some() {
            return;
        }
        let shares = share_out(Coin::from_f64(over).0, &owners.iter().map(|o| o.3 as f64).collect::<Vec<_>>());
        for (owner, share) in owners.iter().zip(shares) {
            if share > 0 {
                tray.book(who, 0, BookAct::Settle { deal: owner.0, coin: Coin(share) });
            }
        }
    }

    /// In the old country nobody remembers who began it: the landlords of the place hold it,
    /// by what they have.
    fn first_owners(&self, look: &Look, me: BankId, purse: PurseId, tray: &mut Tray) {
        use board::LivesOn::{Business, Property};
        let here = |lives: board::LivesOn| -> Vec<(GroupId, f64)> {
            look.board.groups.iter()
                .filter(|(_, g)| g.town == self.town && g.gone.is_none() && g.lives_on == lives && g.women + g.men > 0)
                .map(|(id, g)| (id, 1.0 + g.coin.to_f64().max(0.0)))
                .collect()
        };
        let mut landlords = here(Property);
        if landlords.is_empty() { landlords = here(Business); }
        let parts = share_out(1000, &landlords.iter().map(|l| l.1).collect::<Vec<_>>());
        for ((group, _), parts) in landlords.iter().zip(parts) {
            if parts > 0 { self.give_shares(look, me, purse, Party::Group(*group), parts as u32, tray); }
        }
    }

    pub fn give_shares(&self, look: &Look, me: BankId, purse: PurseId, to: Party, parts: u32, tray: &mut Tray) {
        let who = Party::Bank(me);
        let Some(to_purse) = look.books.purses_of(to).first().copied() else { return };
        let terms = Terms::Owned { of: who, parts };
        tray.book(who, 0, BookAct::Agree(promise(self.key.and(books::key_of_party(to).0), who, purse, to, to_purse, terms, look.day, 30)));
    }

    // ------------------------------------------------------------ other banks

    /// Lets idle coin go where it is wanted, and calls it back when it is wanted here.
    fn send(&mut self, look: &Look, me: BankId, purse: PurseId, tray: &mut Tray) {
        let who = Party::Bank(me);
        let all = |till: Coin, savers: Coin, own: Coin| (till.to_f64(), (savers + own.at_least_none()).to_f64().max(1.0));
        let (till, held) = all(self.counted.till, self.counted.savers, self.counted.own());
        let cost = look.given(&given::SENDING);

        // From a house of which people begin to talk another bank fetches its coin like any saver.
        let mut fled = false;
        for id in look.books.is_owed(who) {
            let deal = look.books.deal(id);
            let (Terms::Savings { owed }, Party::Bank(there)) = (&deal.terms, deal.from) else { continue };
            if owed.is_some() && look.luck(self.key, "is it safe there").who(books::key_of_party(deal.from)).happens(cost::fear_for(look, there)) {
                tray.book(who, 0, BookAct::Settle { deal: id, coin: -*owed });
                fled = true;
            }
        }
        if fled { return; }

        self.elsewhere = 0.0;
        let mut known: Vec<(BankId, PurseId, f64)> = Vec::new();
        let mut weights: Vec<f64> = Vec::new();
        for (there, l) in look.board.banks.iter() {
            if there == me || l.gone.is_some() || l.stopped || cost::fear_for(look, there) > 0.0 {
                continue;
            }
            let Some(nearness) = nearness(look, self.town, l.town) else { continue };
            let gains = l.pays as f64 - cost;
            if gains <= 0.0 {
                continue;
            }
            self.elsewhere = self.elsewhere.max(gains * nearness);
            let (their_till, their_held) = all(l.till, l.owes_savers, l.own);
            let gap = till / held - their_till / their_held;
            if gap <= 0.0 {
                continue;
            }
            let Some(to) = look.books.purses_of(Party::Bank(there)).first().copied() else { continue };
            // So much would make both tills equally full.
            let level = (till * their_held - their_till * held) / (held + their_held);
            known.push((there, to, level / 2.0));
            weights.push(gains * nearness * gap);
        }

        let idle = self.counted.free().to_f64() - 2.0 * self.restless() - self.lent_in_a_month(look);
        if idle > 0.0
            && let Some(at) = look.luck(self.key, "whom to send coin").pick(&weights)
        {
            let (there, to, much) = known[at];
            self.put_with(look, me, purse, there, to, Coin::from_f64(much.min(idle)), tray);
            return;
        }
        // Whoever is emptier than those it has lent to fetches some of it home again.
        for id in look.books.is_owed(who) {
            let deal = look.books.deal(id);
            let (Terms::Savings { owed }, Party::Bank(there)) = (&deal.terms, deal.from) else { continue };
            let Some(l) = look.board.banks.get(there) else { continue };
            let (their_till, their_held) = all(l.till, l.owes_savers, l.own);
            let level = (their_till * held - till * their_held) / (held + their_held);
            if level > 0.0 {
                let back = Coin::from_f64(level / 2.0).min(*owed);
                tray.book(who, 0, BookAct::Settle { deal: id, coin: -back });
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn put_with(&self, look: &Look, me: BankId, purse: PurseId, there: BankId, to: PurseId, coin: Coin, tray: &mut Tray) {
        if !coin.is_some() {
            return;
        }
        let who = Party::Bank(me);
        // Coin of theirs that lies here goes back first: two banks do not both owe each other.
        if let Some(theirs) = look.books.owes(who).into_iter().find(|d| {
            let deal = look.books.deal(*d);
            deal.to == Party::Bank(there) && matches!(deal.terms, Terms::Savings { owed } if owed.is_some())
        }) {
            tray.book(who, 0, BookAct::Settle { deal: theirs, coin: -coin });
            return;
        }
        let terms = Terms::Savings { owed: coin };
        tray.book(who, 0, BookAct::Agree(promise(self.key.and(there.0 as u64), Party::Bank(there), to, who, purse, terms, look.day, 30)));
    }

    /// When savers or builders stand waiting and the till is empty, what other banks owe is
    /// asked for at once, the largest first.
    pub fn call_home(&self, look: &Look, me: BankId, tray: &mut Tray) {
        let c = &self.counted;
        let mut lacks = c.claims + c.soon - c.till;
        if !lacks.is_some() {
            return;
        }
        let mut there: Vec<(Coin, DealId)> = look.books.is_owed(Party::Bank(me)).into_iter().filter_map(|id| match look.books.deal(id).terms {
            Terms::Savings { owed } if owed.is_some() => Some((owed, id)),
            _ => None,
        }).collect();
        there.sort_unstable_by(|a, b| b.cmp(a));
        for (owed, id) in there {
            if !lacks.is_some() { break; }
            let coin = lacks.min(owed);
            tray.book(Party::Bank(me), 0, BookAct::Settle { deal: id, coin: -coin });
            lacks -= coin;
        }
    }

    /// Pounds of loans agreed in this town in the last month.
    fn lent_in_a_month(&self, look: &Look) -> f64 {
        Ware::LOANS.iter().filter_map(|kind| line(look, self.town, look.facts.ware(Ware::Loan(*kind)))).map(|l| l.sold.to_f64()).sum()
    }

    // ------------------------------------------------------------ clerks

    /// Hours of ledgers in a year: so many for each saver and each loan.
    fn ledgers(&self, look: &Look) -> f64 {
        let c = &self.counted;
        (c.heads * look.given(&given::HOURS_A_SAVER)
            + c.loans[0] as f64 * look.given(&given::HOURS_SAFE)
            + c.loans[1] as f64 * look.given(&given::HOURS_VENTURE))
            * look.board.effects.times(Some(self.town), "office.hours", None)
    }

    /// A bank is a till and its promises. Its counting house can be somebody else's: whoever
    /// keeps a parlour or a house with a counter and ten desks for such work sells hours of it
    /// in the town (design page 7, "Banking and insurance"), and the bank buys there what its own
    /// clerks do not do.
    pub fn buy_work(&self, look: &Look, me: BankId, tray: &mut Tray) {
        let (Some(purse), Some(store), Some(good), Some(clerk)) = (self.purse, look.books.stores_of(Party::Bank(me)).first().copied(), look.facts.good(BANKING), look.facts.trade("clerk")) else { return };
        let ware = look.facts.ware(Ware::Good(good));
        if !look.meets(self.town, ware) { return; }
        let c = &self.counted;
        let week = self.ledgers(look) / 52.0 - c.hired.to_f64() * DAYS_OF_WORK / 52.0;
        if week < 0.5 { return; }
        // An hour of somebody who has the desk and the ledgers is worth no less than a clerk's.
        let worth = line(look, self.town, ware).and_then(|l| l.price.or(l.slow)).unwrap_or_else(|| Price::from_f64(cost::wage(look, self.town, clerk)));
        let spend = (worth.to_f64() * 2.0 * week).min(c.till.to_f64() / 52.0);
        tray.bid(self.town, ware, Bid {
            who: Party::Bank(me),
            purse,
            store: Some(store),
            steps: market::steps(worth, Amount::from_f64(week), 0.5),
            spend: Coin::from_f64(spend),
            days: 0,
            pledge: None,
        });
    }

    /// Hires a clerk where the ledgers have grown, on the day clerks are hired in this town.
    pub fn hire(&self, look: &Look, me: BankId, tray: &mut Tray) {
        let (Some(purse), Some(clerk)) = (self.purse, look.facts.trade("clerk")) else { return };
        let ware = look.facts.ware(Ware::Hours(clerk));
        if !look.meets(self.town, ware) {
            return;
        }
        let c = &self.counted;
        let gap = (self.ledgers(look) - self.bought * 52.0) / DAYS_OF_WORK - c.hired.to_f64();
        // Less than a morning a week the banker does alone.
        if gap < 0.5 {
            return;
        }
        let worth = Price::from_f64(cost::wage(look, self.town, clerk));
        // Nobody is hired whose first month cannot be paid.
        let spend = (worth.to_f64() * 2.0 * gap).min(c.till.to_f64() * 12.0 / DAYS_OF_WORK);
        let days = look.given(&given::JOB_DAYS) * look.luck(self.key, "how long a clerk stays").between(0.5, 1.5);
        tray.bid(self.town, ware, Bid {
            who: Party::Bank(me),
            purse,
            store: None,
            steps: market::steps(worth, Amount::from_f64(gap), 0.5),
            spend: Coin::from_f64(spend),
            days: days as i32,
            pledge: None,
        });
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn promise(key: Key, from: Party, from_purse: PurseId, to: Party, to_purse: PurseId, terms: Terms, since: Day, every: i32) -> Deal {
    Deal { key: key.and(since.0 as i64 as u64), from, from_purse, to, to_purse, terms, since, until: None, every, behind: Coin::NONE, missed: 0, ended: None }
}
