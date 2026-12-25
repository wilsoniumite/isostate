//! What a group has out with others, and what became of it: loans to neighbours, and shares in works, banks and
//! lines. The books hold the promises. What a group remembers of them is how much of its coin stands in
//! each, which for a share is written nowhere else, and how much of it never came back
//! ([`judging::Lived`]). By that it asks more or less the next time ([`crate::lends`], [`crate::stakes`]).
//!
//! | What happens | What it takes for lost |
//! |---|---|
//! | A borrower fails, and a part of the debt is let go | that part, on the day (`Call::NotPaid`) |
//! | A loan ends with something still owed on it | what was owed |
//! | A share ends: the firm was wound up, or went to somebody else for its debts | the coin put into it, less what had come back of that |
//! | It is called on for the debts of what it owned | what it pays |
//! | Whoever owned the borrower is called on, and pays (`Why::Called`) | that is taken off again |
//! | A bank shuts its doors | all that it had there, savings and notes, on that day |
//! | It shares out what has come in, or opens again | that much is taken off again |
//!
//! Coin at a bank is out with nobody as long as anybody can fetch it on any day, so it is coin and not a thing lent. But it can be lost, and it is
//! remembered in the same way ([`AtBank`]).
//!
//! What a share pays year by year is income and not coin that comes back. What comes back has a name of its own
//! (`Why::WoundUp`, `Why::Founded`, `Why::Moved`): a list that did not fill, a share that somebody else bought, or what
//! the last things of a firm, a house or a line have fetched. Whoever lent on farmland has the ground for it when it is not
//! paid, and has lost only what the ground does not cover (`fields::estates::taken`). A promise that is kept badly, a share that pays four in a hundred
//! where twelve were promised, is no loss here: nobody has written down what was promised.

use crate::given::{RECKONS_DAYS, TO_THE_BANK};
use crate::group::Group;
use crate::town::Ctx;
use base::*;
use board::{Block, Fact, Look, Value};
use books::{Terms, Why};
use facts::LoanKind;
use judging::On;
use serde::{Deserialize, Serialize};

/// Coin that is out with somebody.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Placed {
    pub on: On,
    pub deal: DealId,
    pub key: Key,
    pub with: Party,
    pub coin: Coin,
}

/// Coin that was put into something since the group last looked. Its share stands in the books by tomorrow, or, of
/// what is inherited, when both purses are open.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct PutIn { pub with: Party, pub coin: Coin, pub day: Day }

/// A claim of a group on a bank, and how much of it is given up for lost, because the doors are shut.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct AtBank { pub deal: DealId, pub key: Key, pub given_up: Coin }

/// A group looks at what it has out once a week.
const WEEK: f64 = 7.0 / calendar::DAYS_IN_YEAR as f64;
/// Shares that have not come by then never will: the list was closed, or nothing came of it.
const COMES: i32 = 60;

pub(crate) fn sort_of(kind: LoanKind) -> On { if kind == LoanKind::Safe { On::Safe } else { On::Venture } }

/// What attorneys have always said is lost of a pound in a year: lent on ground, houses and goods, and on what has yet to be built. Of a
/// share they say nothing, and one believes what is promised until it has cost somebody something of whom one hears.
fn hears(givens: &Givens, on: On) -> f64 {
    match on {
        On::Safe => givens.get(&cost::LOSES_SAFE),
        On::Venture => givens.get(&cost::LOSES_VENTURE),
        On::Share => 0.0,
        // The same of a bank: it promises that the coin is there on any day, and people believe that until one of whom they hear has shut its doors.
        On::Bank => 0.0,
        On::Trust => givens.get(&cost::BAD_DEBTS),
    }
}

impl Group {
    /// All the coin it owns: at hand, with a bank, and out with others.
    pub fn owns_in_all(&self) -> f64 { (self.last_coin.at_least_none() + self.placed.iter().map(|p| p.coin).sum::<Coin>()).to_f64() }

    /// Of every pound that is out for a year, what it reckons to lose. A loss is measured by all it owned before, or, by whoever
    /// has put by nothing, by what comes in in a year: twenty pounds are no fright to people who earn five thousand.
    pub fn fears(&self, givens: &Givens, day: Day, on: On) -> f64 {
        self.lived.loses(givens, day, on, self.believes.map_or_else(|| hears(givens, on), |b| b[on as usize] as f64), self.had(givens, day))
    }

    /// All it owned before it lost any of it; or, of whoever has put by nothing, what comes in in a year.
    pub fn had(&self, givens: &Givens, day: Day) -> f64 { (self.owns_in_all() + self.lived.lost_in_all(givens, day)).max(self.yearly()) }

    /// Somebody has given back coin that was put into something of his: he had too little together, or somebody else
    /// bought the share.
    pub fn has_back(&mut self, with: Party, mut coin: Coin) {
        let placed = self.placed.iter_mut().filter(|p| p.on == On::Share && p.with == with).map(|p| &mut p.coin);
        for stands in placed.chain(self.put_in.iter_mut().filter(|p| p.with == with).map(|p| &mut p.coin)) {
            let back = coin.min(*stands);
            *stands -= back;
            coin -= back;
        }
    }

    /// Is so much coin better off with a bank that gives so much a year on it than in the drawer, where it brings nothing? What they fear to lose there
    /// beyond what the bank pays, until they reckon again, has to be worth the errand ([`TO_THE_BANK`]), in the time in which they earn what they earn.
    /// So nobody walks to the bank for a word from two towns off who has ten pounds there, and whoever has some years' income there does.
    pub fn keeps_at_bank(&self, look: &Look, pays: f64, coin: Coin) -> bool {
        let until_then = look.given(&RECKONS_DAYS) / calendar::DAYS_IN_YEAR as f64;
        let errand = look.given(&TO_THE_BANK) * self.yearly() / cost::year_hours(look, self.kind.town).max(1.0);
        (self.fears(look.givens, look.day, On::Bank) - pays) * coin.to_f64() * until_then <= errand
    }

    /// So much of what it had out is gone for good.
    pub fn loses(&mut self, look: &Look, on: On, coin: Coin) { self.lived.risks(look.givens, look.day, on, 0.0, coin.to_f64()); }

    /// Something of a loan that it had given up for lost has come after all. Nobody says of which: it is taken off where
    /// more was lost.
    pub fn regains(&mut self, look: &Look, coin: Coin) {
        let lost = |on: On| self.lived.lost(look.givens, look.day, on);
        let on = if lost(On::Safe) > lost(On::Venture) { On::Safe } else { On::Venture };
        self.lived.risks(look.givens, look.day, on, 0.0, -coin.to_f64());
    }

    /// So large a part of a share goes to somebody else, and as much of the coin that stands in it.
    pub fn gives_share(&mut self, deal: DealId, part: f64) -> Coin {
        if part >= 1.0 { return self.hands_share(deal); }
        let Some(p) = self.placed.iter_mut().find(|p| p.deal == deal && p.on == On::Share) else { return Coin::NONE };
        let gone = p.coin.share(part);
        p.coin -= gone;
        gone
    }

    /// A share goes to somebody else, and the coin that stands in it with it.
    pub fn hands_share(&mut self, deal: DealId) -> Coin {
        let Some(n) = self.placed.iter().position(|p| p.deal == deal && p.on == On::Share) else { return Coin::NONE };
        self.placed.remove(n).coin
    }
}

/// What a share would be if everything were sold: for one that was always there, or was inherited from somebody
/// who never said what he gave for it. None while nobody has made up the books of it.
fn by_its_books(look: &Look, of: Party, parts: u32) -> Option<Coin> {
    let own = match of {
        Party::Firm(id) => look.board.firms.get(id).map(|f| f.worth - f.owes)?,
        Party::Bank(id) => look.board.banks.get(id).map(|b| b.own)?,
        _ => return None,
    };
    let all: u32 = look.books.owners(of).iter().map(|o| o.3).sum();
    Some(own.share(parts as f64 / all.max(1) as f64)).filter(|c| c.is_some())
}

/// What a card says of coin that is out with others: how much of it, on what, and what the family asks for a year of it, its
/// patience and what it has learnt to fear. Nothing where none is out and none was lost.
pub(crate) fn card(ctx: &Ctx, g: &Group) -> Vec<Block> {
    let fears = |on: On| g.fears(ctx.look.givens, ctx.day, on);
    let out = |on: On| g.placed.iter().filter(|p| p.on == on).map(|p| p.coin.to_f64()).sum::<f64>();
    let all: f64 = judging::ON.iter().map(|on| out(*on)).sum();
    // A shilling in a hundred pounds is not worth a line.
    if all < 1.0 && fears(On::Share).max(fears(On::Bank)) < 0.0005 { return Vec::new(); }
    let fact = |term: &'static str, value: f64, unit: Unit, parts: Vec<(&'static str, f64)>| {
        let parts = parts.into_iter().filter(|p| p.1 > 0.0).map(|(w, x)| (Word::new(w), x)).collect();
        Block::Fact(Fact { term: Word::new(term), value: Value::Number(value, unit), parts, measure: None })
    };
    let asks = |on: On| judging::asks(g.temper.patience(), fears(on));
    let mut card = vec![
        Block::Heading(Word::new("people.card.coin_out")),
        fact("people.card.out", all, Unit::Pounds, vec![("people.out.shares", out(On::Share)), ("people.out.ventures", out(On::Venture)), ("people.out.safe", out(On::Safe))]),
        fact("people.card.asks_share", asks(On::Share), Unit::ShareAYear, vec![("people.asks.patience", g.temper.patience()), ("people.asks.fear", fears(On::Share))]),
    ];
    if g.temper.hopes > 0.0 { card.push(Block::Fact(Fact { term: Word::new("people.card.hopes"), value: Value::Said(Said::new("people.card.times").with(Arg::Number(g.temper.hopes, Unit::Ratio))), parts: Vec::new(), measure: None })); }
    if fears(On::Bank) > 0.0005 { card.push(fact("people.card.loses_bank", fears(On::Bank), Unit::ShareAYear, Vec::new())); }
    if out(On::Safe) + out(On::Venture) > 0.0 { card.push(fact("people.card.loses_loans", fears(On::Venture), Unit::ShareAYear, Vec::new())); }
    card
}

/// Coin that comes back out of something, and is no gain.
pub(crate) fn comes_back(from: Party, why: Why) -> bool { matches!(why, Why::Founded | Why::Moved | Why::WoundUp) && !matches!(from, Party::Nobody | Party::Hand | Party::Group(_)) }

/// Goes through all that it has out: what stands was at risk for one more week, and what stands no more has come
/// back or is lost.
pub(crate) fn week(ctx: &Ctx, g: &mut Group) {
    let (look, who) = (&ctx.look, g.party());
    // What it believes of such things without having been through them: what the attorney says, and by now what others have lost
    // of whom it hears.
    g.believes = Some(judging::ON.map(|on| look.board.first_lost(look.givens, g.kind.town, g.kind.lives, on, hears(look.givens, on), g.lived.risked(on)) as f32));
    let was = std::mem::take(&mut g.placed);
    let mut now: Vec<Placed> = Vec::with_capacity(was.len());
    for id in look.books.is_owed(who) {
        let deal = look.books.deal(id);
        // A house that has moved writes its shares down anew, and the coin in them stays where it was.
        let before = |of: Party| was.binary_search_by_key(&id, |p| p.deal).ok().map(|n| was[n]).filter(|p| p.key == deal.key).or_else(|| was.iter().find(|p| p.on == On::Share && p.with == of && look.books.get_deal(p.deal).is_none_or(|d| d.key != p.key || d.ended.is_some())).copied());
        let (on, coin) = match deal.terms {
            Terms::Loan { kind, owed, .. } => (sort_of(kind), owed),
            Terms::Owned { of, parts } => {
                let new: Coin = g.put_in.iter().filter(|p| p.with == of).map(|p| p.coin).sum();
                g.put_in.retain(|p| p.with != of);
                let there = before(of).map(|p| p.coin);
                if there.is_none() && !new.is_some() {
                    let Some(coin) = by_its_books(look, of, parts) else { continue };
                    (On::Share, coin)
                } else {
                    (On::Share, there.unwrap_or(Coin::NONE) + new)
                }
            }
            _ => continue,
        };
        now.push(Placed { on, deal: id, key: deal.key, with: deal.from, coin });
    }
    g.put_in.retain(|p| ctx.day - p.day < COMES);

    let (mut risked, mut lost) = ([0.0; judging::ON.len()], [0.0; judging::ON.len()]);
    (risked[On::Bank as usize], lost[On::Bank as usize]) = at_bank(ctx, g);
    for p in &now { risked[p.on as usize] += p.coin.to_f64() * WEEK; }
    for p in was.iter().filter(|p| now.binary_search_by_key(&p.deal, |n| n.deal).is_err()) {
        let Some(deal) = look.books.get_deal(p.deal).filter(|d| d.key == p.key && d.to == who && d.ended.is_some()) else { continue };
        lost[p.on as usize] += match deal.terms {
            Terms::Loan { owed, .. } => owed.to_f64(),
            // The state has taken it over, and owes them what it was worth. Or the share is theirs still, on another paper.
            _ if look.books.owners(p.with).iter().any(|o| o.1 == Party::State || o.1 == who) => 0.0,
            _ => p.coin.to_f64(),
        };
    }
    for on in judging::ON {
        let n = on as usize;
        if risked[n] > 0.0 || lost[n] != 0.0 { g.lived.risks(look.givens, ctx.day, on, risked[n], lost[n]); }
    }
    g.placed = now;
}

/// What lay at a bank for one more week, savings and notes, and what of it is lost since the last look or has come back.
fn at_bank(ctx: &Ctx, g: &mut Group) -> (f64, f64) {
    let (look, who) = (&ctx.look, g.party());
    let was = std::mem::take(&mut g.at_bank);
    let (mut risked, mut lost) = (Coin::NONE, Coin::NONE);
    let mut now: Vec<AtBank> = Vec::with_capacity(was.len());
    for id in look.books.is_owed(who) {
        let deal = look.books.deal(id);
        let (Terms::Savings { owed }, Party::Bank(bank)) = (&deal.terms, deal.from) else { continue };
        let before = was.iter().find(|w| w.deal == id && w.key == deal.key);
        let shut = look.books.is_shut(bank);
        if shut {
            // Its notes became such a claim on the day the doors were shut. An older one that is new here was inherited, or came with
            // somebody who has moved in: he lost it then, and brought that along too.
            if before.map_or(ctx.day - deal.since <= 2 * ROUND, |b| !b.given_up.is_some()) { lost += *owed; }
        } else {
            // It has opened again.
            lost -= before.map_or(Coin::NONE, |b| b.given_up);
            risked += *owed;
        }
        now.push(AtBank { deal: id, key: deal.key, given_up: if shut { *owed } else { Coin::NONE } });
    }
    // What is owed no longer has come back; and of a house that was wound up with something still owed that much never will. All that lies behind the
    // same doors is one sum, since two claims become one when two households do. If more is owed than was given up, somebody else had lost it.
    let mut behind: Vec<(Party, Coin, Coin)> = Vec::new();
    for b in was.iter().filter(|b| b.given_up.is_some()) {
        let Some(deal) = look.books.get_deal(b.deal).filter(|d| d.key == b.key && d.to == who) else { continue };
        let Terms::Savings { owed } = deal.terms else { continue };
        if now.iter().any(|n| n.deal == b.deal && n.key == b.key && !n.given_up.is_some()) { continue; }
        match behind.iter_mut().find(|x| x.0 == deal.from) {
            Some(x) => (x.1, x.2) = (x.1 + b.given_up, x.2 + owed),
            None => behind.push((deal.from, b.given_up, owed)),
        }
    }
    for (_, given_up, owed) in behind { lost -= (given_up - owed).at_least_none(); }
    if let Some(p) = g.purse.and_then(|p| look.books.get_purse(p)) { risked += p.paper.iter().map(|n| n.1).sum::<Coin>(); }
    g.at_bank = now;
    (risked.to_f64() * WEEK, lost.to_f64())
}

/// Days between two looks.
const ROUND: i32 = 7;
