//! What a bank asks for a pound (design page 11, "What a bank does").
//!
//! A pound that is lent is partly a saver's and partly the owners', because savers do not
//! want to lose anything and some of every loan may be lost. So the ask is
//!
//! * what savers want for their part, which is more where banks have shut of which people hear, or what the pound would earn at
//!   another bank;
//! * what the owners want for theirs, about ten in a hundred, and more when the bank has
//!   already lent many times what it owns;
//! * what is lost on such loans in a usual year, by the bank's own books;
//! * the clerk's hours; and
//! * what it would cost to be without this pound when a saver comes for it. That is next to
//!   nothing while the till is full, and dear when it is nearly empty.
//!
//! # In notes and not in coin
//!
//! What a bank lends is mostly its own paper (`books::Paper`). A pound of that costs it nothing to
//! make. It costs what may come of it: one more pound for which somebody may want coin some morning. So the
//! last line of the sum asks how much ready money there is beside all that can be asked for on demand,
//! savings and notes together. Ready money is the coin in the till and what lies at a larger bank, which
//! comes with the next coach. A bank that has a tenth of its promises ready pays next to nothing for the
//! fear of a run, and one that has a twentieth pays dearly. That tenth is written nowhere. How restless the people
//! are it learns from what they fetch.
//!
//! # What keeps lending from running away
//!
//! What can be lent is offered in four parts, each a little dearer than the one before, because each
//! leaves less behind for whoever comes with a note and more at stake for the owners. So a rush of plans
//! raises the rate before it empties the bank,
//! and sorts out the plans that earn least. After losses the owners have less, their part
//! of every ask rises, and lending slows by itself until they have earned it back. That is
//! what a bad year does to a town, and nothing here softens it.
//!
//! And notes come home. Whatever is bought elsewhere is paid in silver, and that is fetched from the till
//! of the bank whose paper it was.
//!
//! # The most that anybody is asked
//!
//! There is an end to what a bank asks, also where no law says so. Whoever risks his own money wants about ten in
//! a hundred for it, and as much more as he has learnt to lose. If a loan cost more than that, a sound borrower would look for a
//! partner instead, and only those would still come who do not mean to pay, or who have nothing left to lose. So a banker asks no
//! more than those of his town ask who would come in as partners (`cost::partners_ask`): after a crash that is more, since they
//! are afraid too.
//! Without this one bank, after some bad years, asked 110 in a hundred of whoever came with a plan, because it had
//! learnt to lose as much; and there were always some with a roof half on who took it.
//!
//! # Where the law caps interest
//!
//! The law may put that end lower. A bank that may take no more than five in a hundred does not lend at a loss. Nor
//! does it turn away everybody who is a greater risk. It lends them less: on half a mill nobody loses who gets half
//! the mill. So it asks how much less it would have to lend on a thing until the lawful rate pays for what is
//! still at risk ([`Bank::lends`]), and the owner puts up more. And as more people want coin at five than there is coin,
//! it takes those it likes best ([`Read::likes`]).

use crate::given;
use crate::memory::{Bank, at};
use crate::papers::Goes;
use crate::worth::{self, line};
use base::*;
use board::{Look, Tray};
use books::{Pledge, Terms};
use facts::{LoanKind, Ware};
use market::Ask;

/// Parts in which the till is offered.
const PARTS: i64 = 4;

/// The six things an ask is made of. They add up to it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Rate {
    pub savers: f64,
    pub owners: f64,
    pub losses: f64,
    pub clerks: f64,
    pub empty_till: f64,
    /// What a pound will buy less when it comes back: savers and owners mean their part in bread and not in coin. Below
    /// nought where everything becomes cheaper.
    pub dearer: f64,
    /// What a loan has to bring if it is to be better than leaving the coin in the till: the risk of its owners, losses, clerks, the empty till, and what
    /// another house would give for it. Not what savers would like, nor that a pound will buy less: it buys less in the till as well. Without end where a bad year would
    /// take more than its owners have.
    pub at_least: f64,
}

impl Rate {
    pub fn whole(&self) -> f64 { (self.savers + self.owners + self.losses + self.clerks + self.empty_till + self.dearer).max(0.0) }
    /// What it asks where no more than so much may be asked. Whoever may not take what he would like takes what he may, as long as that is better than nothing.
    pub fn asks(&self, most: f64) -> Option<f64> { if self.whole() <= most + 1e-9 { Some(self.whole()) } else if self.at_least <= most { Some(most) } else { None } }
}

fn at_risk(look: &Look, kind: LoanKind) -> f64 {
    match kind {
        LoanKind::Safe => look.given(&given::AT_RISK_SAFE),
        LoanKind::Venture => look.given(&given::AT_RISK_VENTURE),
    }
}

/// The same where no more than a share of the usual is lent on the thing. In a bad year it is worth so
/// much less, and what is lent beyond that is lost.
fn at_risk_of(part: f64, lends: f64) -> f64 { (1.0 - (1.0 - part) / lends.max(1e-6)).clamp(0.0, part) }

/// What a lender sees in the papers that somebody brings to the market with him.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Read {
    /// The most that he can have on that pledge, beside what is lent on it already.
    pub most: f64,
    /// How well a lender likes it, where he cannot sort them out by what they would pay: what the pledge
    /// would bring him in a hurry beside all that would be owed on it.
    pub likes: f64,
    /// Those who have lent to him already, and what each of them still lets him have: to one name a house lends so much and no more.
    pub rooms: Vec<(Party, f64)>,
}

/// Reads the papers of somebody who comes for a loan, before anything is lent. The lender he finds reads them
/// once more with his own eyes (`papers`).
///
/// This was once done the night after, and what a pledge did not bear was sent back in the morning. As long as a bank
/// had little coin that was a small matter. A bank that writes notes would lend a whole town's plans on
/// Tuesday and have them back on Wednesday, every week.
pub fn read(look: &Look, town: TownId, who: Party, kind: LoanKind, against: Pledge, asks: f64) -> Read {
    if let Pledge::Promise(deal) = against { return promise(look, town, who, deal); }
    let patience = look.given(&cost::WAITING);
    // How much less the bank of the town lends on a thing because of a law on interest.
    let less = look.board.banks.iter().find(|(_, b)| b.town == town && b.serves()).map_or(1.0, |(_, b)| b.lends[at(kind)] as f64);
    // Where the bank lends nothing on such things a neighbour may still, and as much as is usual.
    let less = if less > 0.0 { less } else { 1.0 };
    let bears = match who {
        Party::Project(p) if against != Pledge::Taxes => match look.board.projects.get(p) {
            Some(line) => crate::papers::plan_worth(look, line, None, patience) * (1.0 - worth::plan_haste(look, line)) * less,
            None => 0.0,
        },
        Party::Project(p) => look.board.projects.get(p).map_or(0.0, |line| worth::taxes(look, line.for_whom)),
        _ => {
            let (worth, haste) = worth::pledge(look, against, who, None, patience);
            let cargo = match against {
                // What is on its way is not on the shelf. The coin that will buy it lies in the purse, and so will
                // what is lent for it.
                Pledge::Goods(_) => look.books.purses_of(who).first().map_or(0.0, |p| look.books.can_pay(*p).to_f64()) + asks,
                _ => 0.0,
            };
            worth * (1.0 - haste) * if against == Pledge::Taxes { 1.0 } else { less } + cargo
        }
    };
    let others = crate::papers::others_on(look, who, against, DealId(u32::MAX));
    // Of a building that rises only the coin counts that was paid out, as in the promise to it.
    let owed = if matches!(against, Pledge::Project(_)) { others.1 } else { others.0 }.to_f64();
    // And what others owe on the same taxes, as when they are read the second time: else a bank lends today what it has back tomorrow, every week.
    let owed = owed + if against == Pledge::Taxes { crate::papers::on_taxes(look, who, None).to_f64() } else { 0.0 };
    let waits = look.books.owes(who).into_iter().any(|d| {
        let deal = look.books.deal(d);
        matches!(deal.terms, Terms::Loan { .. }) && deal.missed > 0
    });
    // Wages, rents and taxes that he is behind with come before every lender, today as on the day on which he fails
    // (`fail`). Whoever did not ask for them lent on a barn that was his hands' already.
    // And whoever sold him goods on trust has the same right to them as a lender.
    let [had, comes, ..] = cost::both_ways(look, who, None);
    let first = worth::owes(look, who).1 + (had - comes).max(0.0);
    let most = (bears - first - owed).max(0.0);
    let likes = if waits { 0.0 } else { bears / (bears + first + owed + asks.min(most)).max(1e-9) };
    Read { most, likes, rooms: if against == Pledge::Taxes { Vec::new() } else { rooms(look, who) } }
}

/// How much more the banks that have lent to somebody would lend him.
fn rooms(look: &Look, who: Party) -> Vec<(Party, f64)> {
    let mut out: Vec<(Party, f64)> = Vec::new();
    for d in look.books.owes(who).into_iter().map(|d| look.books.deal(d)) {
        let (Terms::Loan { owed, .. }, Party::Bank(b)) = (&d.terms, d.to) else { continue };
        let Some(bank) = look.board.banks.get(b) else { continue };
        let at = out.iter().position(|x| x.0 == d.to).unwrap_or_else(|| {
            out.push((d.to, cost::to_one_name(look, bank.own)));
            out.len() - 1
        });
        out[at].1 -= owed.to_f64();
    }
    out
}

/// Somebody comes with a promise that others made him for goods, and wants coin for it today. That is the safest thing that a banker of 1750
/// could put his coin into: it runs for some months, a trade that is over already pays it, and two houses are good for it, the one who signed it and the
/// one who brings it. So nobody asks what lies on the shelves of either, only whether they are known to pay.
fn promise(look: &Look, town: TownId, who: Party, id: DealId) -> Read {
    let bank = look.board.banks.iter().find(|(_, b)| b.town == town && b.serves());
    let lender = bank.map_or(Party::Nobody, |b| Party::Bank(b.0));
    let Some(deal) = look.books.get_deal(id).filter(|d| d.to == who) else { return Read::default() };
    let (Terms::Trust { owed, .. }, Some(until)) = (&deal.terms, deal.until) else { return Read::default() };
    if cost::takes_word(look, lender, id).is_none() { return Read::default(); }
    // What is taken off is the wait at what the lender asks. Which of them he finds is not known yet, so it is reckoned at the bank's.
    let asks = bank.map_or(look.given(&cost::WAITING), |(_, b)| b.asks[at(LoanKind::Safe)] as f64);
    let most = owed.to_f64() * (1.0 - asks * (until - look.day).max(0) as f64 / rate::YEAR);
    Read { most: most.max(0.0), likes: 1.0, rooms: Vec::new() }
}

impl Bank {
    /// Pounds that could be lost on everything it has lent, in a bad year.
    pub fn at_stake(&self, look: &Look) -> f64 {
        // What is lost already is at stake no more.
        Ware::LOANS.iter().map(|k| self.counted.good(*k).to_f64() * at_risk(look, *k)).sum()
    }

    /// Pounds that it could give for its promises within some days: what is in the till, and what lies
    /// at other banks that are open; less what is asked for already. Coin that it put into a younger bank for good is not there to be fetched.
    pub fn ready(&self) -> f64 { (self.counted.till + self.counted.to_banks - self.stakes.iter().map(|s| s.1).sum::<Coin>() - self.counted.away - self.counted.shut_in - self.counted.claims).to_f64() }

    /// What people want for coin that they can have back on any day, and beside that what they fear to lose of it.
    pub fn savers_ask(&self, look: &Look) -> f64 { judging::asks(look.given(&given::SAVERS_ASK), self.savers_fear) }

    /// What it asks for a loan after which it will have lent so many pounds more than it had
    /// at its last count, some of them in coin and the rest in its own notes. `lends` is how much it
    /// lends on a thing beside the usual. None for a bank that owns
    /// nothing: whoever has nothing to lose must not lend other people's savings.
    pub fn rate(&self, look: &Look, kind: LoanKind, more: f64, in_notes: f64, lends: f64) -> Option<Rate> {
        let own = self.counted.own().to_f64();
        if own <= 0.0 {
            return None;
        }
        let part = at_risk_of(at_risk(look, kind), lends);
        let savers = self.savers_ask(look).max(self.elsewhere);
        // At once what it owns, their patience. At twice, twice that: a loss would now take
        // twice as much of what they have. With hardly anything lent their coin lies idle
        // beside the savers', and earns no less than that.
        let geared = (self.at_stake(look) + more * part) / own;
        let owners = (self.patience * geared).max(savers);

        let i = at(kind);
        // How likely it is that more is asked for in a month than is ready, if what is asked
        // for is spread like the usual bell. 1.7 fits this curve to that one.
        let left = self.ready() - (more - in_notes);
        let restless = self.restless() + in_notes * self.month_share();
        let caught = if restless > 0.0 { 1.0 / (1.0 + maths::exp(1.7 * left / restless)) } else { 0.0 };
        let (losses, clerks, empty_till) = (self.loses[i] * part / at_risk(look, kind).max(1e-9), self.papers(look, kind) / cost::of_today(look, look.given(&given::LOAN_USUAL)).max(1e-6), caught * look.given(&given::SHORT_COSTS));
        Some(Rate {
            savers: savers * (1.0 - part),
            owners: owners * part,
            losses,
            clerks,
            empty_till,
            dearer: cost::dearer(look),
            // Beyond what its owners could make good in a bad year it is other people's coin that he puts at risk, and for that he has to have his whole price.
            at_least: if geared <= 1.0 { self.elsewhere * (1.0 - part) + self.patience * geared * part + losses + clerks + empty_till } else { f64::INFINITY },
        })
    }

    /// Pounds a year for the clerk who minds one loan, however large it is.
    fn papers(&self, look: &Look, kind: LoanKind) -> f64 {
        let hours = match kind {
            LoanKind::Safe => look.given(&given::HOURS_SAFE),
            LoanKind::Venture => look.given(&given::HOURS_VENTURE),
        };
        hours * look.facts.trade("clerk").map_or(0.0, |clerk| cost::wage(look, self.town, clerk))
    }

    /// The smallest loan of a kind that is worth its papers, where no more than so much can be asked for it. Whoever
    /// wants less goes to a neighbour.
    fn smallest(&self, look: &Look, kind: LoanKind, rate: Rate, most: f64) -> f64 {
        // A small loan only has to be better than the coin in the till, as a large one has. By all that a banker would like to have nobody got less than a hundred pounds as soon as
        // the law held his rate down, and half of what was asked for in his own town was less.
        let whole = rate.whole().min(rate.at_least);
        let over = most - (whole - rate.clerks);
        if over > 0.0 && most.is_finite() { self.papers(look, kind) / over } else { cost::of_today(look, look.given(&given::LOAN_USUAL)) }
    }

    /// How much it lends on a thing, beside the usual, so that a loan pays for itself
    /// at the most that can be asked. If not even the safest would, it asks that all the same as long as it is better than nothing: in the till the coin brings none.
    /// None where it is not.
    ///
    /// Until 26 December 2026 it then lent to nobody. The law of 1750 lets nobody take more than five in a hundred, and as soon as people had seen prices rise for some
    /// years a banker who added that to his rate would have had to ask six.
    fn at_that_rate(&self, look: &Look, kind: LoanKind, more: f64, in_notes: f64, most: f64) -> Option<f64> {
        let rate = |lends: f64| self.rate(look, kind, more, in_notes, lends);
        // On less than this there is nothing at risk any more, and less would help nobody.
        let safest = 1.0 - at_risk(look, kind);
        let as_much_as = |fits: &dyn Fn(f64) -> bool| {
            if fits(1.0) { return Some(1.0); }
            if !fits(safest) { return None; }
            let (mut lo, mut hi) = (safest, 1.0);
            for _ in 0..20 {
                let middle = (lo + hi) / 2.0;
                if fits(middle) { lo = middle } else { hi = middle }
            }
            Some(lo)
        };
        as_much_as(&|lends| rate(lends).is_some_and(|r| r.whole() <= most)).or_else(|| as_much_as(&|lends| rate(lends).is_some_and(|r| r.asks(most).is_some())))
    }

    /// Of what is free, so much as it can lend on things as it usually does before the next pound would risk more of its owners' coin than the rate pays them for. It
    /// offers this in parts, each a little dearer than the last.
    ///
    /// Until 26 December 2026 the first part was a quarter of the whole till, and of all the notes that a full till lets it write beside. A small house with half a million of
    /// other people's savings would have had to begin with a million, forty times what stood behind it, found that too much, and lent nothing: the more was brought to a bank the less it lent.
    fn lends_at_all(&self, look: &Look, kind: LoanKind, free: f64, room: f64, most: f64) -> f64 {
        let fits = |more: f64| self.rate(look, kind, more, more.min(room), 1.0).is_some_and(|r| r.asks(most).is_some());
        if fits(free) || !fits(cost::least_deed(look).min(free)) { return free; }
        let (mut lo, mut hi) = (0.0, free);
        for _ in 0..30 {
            let middle = (lo + hi) / 2.0;
            if fits(middle) { lo = middle } else { hi = middle }
        }
        lo
    }

    /// More than a partner would want no banker asks, and no more than the law lets him.
    pub fn most_asked(&self, look: &Look) -> f64 { cost::interest_most(look).unwrap_or(f64::INFINITY).min(cost::in_coin(look, cost::partners_ask(look, self.town))) }

    /// Offers what is free on the days on which loans meet in this town.
    pub(crate) fn offer(&mut self, look: &Look, me: BankId, goes: &Goes, tray: &mut Tray) {
        let Some(purse) = self.purse else { return };
        // A house that people talk about keeps its coin for those who will come.
        if cost::fear_for(look, me) > 0.0 {
            self.asks = [0.0; 2];
            return;
        }
        let most = self.most_asked(look);
        for kind in Ware::LOANS {
            let ware = look.facts.ware(Ware::Loan(kind));
            if !look.meets(self.town, ware) {
                continue;
            }
            // As it is tonight, and not at the last count: nobody can lend what went
            // out yesterday, or goes to builders this morning. What its owners have earned is theirs, and is not lent to anybody.
            let c = self.counted;
            let mut free = (look.books.can_pay(purse) - goes.out - c.claims - c.soon - self.owners_wait).at_least_none();
            if kind == LoanKind::Venture {
                // Merchants come before new plans: what they will want until next week stays.
                let safe = line(look, self.town, look.facts.ware(Ware::Loan(LoanKind::Safe)));
                let week = safe.map_or(ByWeek::NONE, |l| l.sold.a_week());
                free = (free - Coin::from_f64(week.0)).at_least_none();
            }
            let room = look.books.paper(me).map_or(0, |p| p.room());
            free = free.min(Coin::from_f64(self.lends_at_all(look, kind, free.to_f64(), Coin(room).to_f64(), most)));
            let part = free.0 / PARTS;
            if part <= 0 {
                continue;
            }
            let notes = |lent: Coin| Coin(lent.0.min(room)).to_f64();
            let first = Coin(part);
            self.lends[at(kind)] = self.at_that_rate(look, kind, first.to_f64(), notes(first), most).unwrap_or(0.0);
            for i in 1..=PARTS {
                let lent = Coin(part * i);
                let lends = self.lends[at(kind)];
                // Where not even the safest loan would pay for itself at that, it lends to nobody and asks nothing.
                if lends <= 0.0 { self.asks[at(kind)] = 0.0; break; }
                let Some(rate) = self.rate(look, kind, lent.to_f64(), notes(lent), lends) else { break };
                if i == 1 {
                    self.asks[at(kind)] = rate.asks(most).unwrap_or(rate.whole());
                    self.least[at(kind)] = self.smallest(look, kind, rate, most);
                }
                let least = self.least[at(kind)];
                let Some(asks) = rate.asks(most) else { break };
                tray.ask(self.town, ware, Ask {
                    who: Party::Bank(me),
                    purse,
                    store: None,
                    // One of a loan is one pound.
                    amount: Amount(part),
                    least: Price::from_f64(asks),
                    // One name is good for so much and no more, over all four parts.
                    each: Some([Amount::from_f64(least), Amount(Coin::from_f64(cost::to_one_name(look, self.counted.own())).0 / PARTS)]),
                    what: None,
                });
            }
        }
    }
}
