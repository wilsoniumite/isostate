//! Paper that goes from hand to hand like coin.
//!
//! A bank writes "I promise to pay the bearer five pounds" and lends that. Whoever gets such a note
//! pays the baker with it, as long as the baker believes that the bank would give coin for it.
//! So there can be more in all purses together than there is coin, and the difference is what
//! banks owe to whoever has their paper. That has to add up like everything else here:
//!
//! * [`Purse::coin`] is all that a purse can pay with, [`Purse::paper`] the part of it that is
//!   notes, bank by bank. What is left is metal, and never less than nothing.
//! * [`Paper::out`] is what a bank has in other people's purses. The same notes, added up purse by
//!   purse, come to the same, to the penny (`check`).
//! * All purses together less all paper is the coin there is.
//!
//! **A note is born** when a bank pays with it, for a loan, a clerk or a saver who comes for his
//! money, as long as fewer are out than the bank means to have ([`Paper::most`]). **It dies** when it
//! comes back into the purse of the bank that wrote it: a promise to oneself is worth nothing, and the
//! bank owes so much less.
//!
//! **What somebody pays with.** Where a note passes it goes first, and people keep their silver. A bank's
//! notes pass in its own town, and in towns round about that have no bank ([`Paper::passes`]). Anywhere
//! else silver is wanted. Whoever has not enough of that takes his notes to the bank that wrote them, and
//! it pays from its till. So a town that buys more elsewhere than it sells there draws the coin out
//! of its own bank, and that is what keeps a bank from writing as much as it likes. Where the till is empty the
//! notes go as they are, for want of anything better.
//!
//! **A run** is people who bring notes and want coin ([`BookAct::Cash`](crate::BookAct::Cash)).
//!
//! **When the doors shut** ([`BookAct::Shut`](crate::BookAct::Shut)) no paper of that bank passes any
//! more. Every note becomes a claim on it in the same moment, as if its bearer had savings there, and
//! all of them wait together for what the bank's things bring.

use crate::act::{finish, link, owe, same};
use crate::{Books, Deal, Purse, Terms};
use base::*;
use serde::{Deserialize, Serialize};

/// The paper of one bank.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Paper {
    /// The purse out of which it is paid.
    pub till: Option<PurseId>,
    /// In other people's purses.
    pub out: Coin,
    /// So much of it the bank means to have out. Beyond that it pays in coin.
    pub most: Coin,
    /// The towns in which it goes from hand to hand.
    pub passes: Vec<TownId>,
    /// Brought back for coin since the first day. Whoever looks twice knows how much it was in between.
    pub cashed: Coin,
    /// Notes that somebody brought and went home with, because there was no coin for them. Since the first day too.
    pub refused: Coin,
    /// The doors are shut. Nobody draws, nothing is lent and nothing written; what comes in is shared out
    /// among all who have a claim ([`BookAct::PayOut`](crate::BookAct::PayOut)).
    pub shut: bool,
}

impl Paper {
    /// Pounds of new notes that it could pay with today.
    pub fn room(&self) -> i64 { if self.shut { 0 } else { (self.most.0 - self.out.0).max(0) } }
}

impl Purse {
    /// Silver, copper and gold.
    pub fn metal(&self) -> Coin { Coin(self.coin.0 - self.paper.iter().map(|p| p.1.0).sum::<i64>()) }
    /// Notes of one bank.
    pub fn notes_of(&self, bank: BankId) -> Coin { self.paper.iter().find(|p| p.0 == bank).map_or(Coin::NONE, |p| p.1) }

    fn put(&mut self, bank: BankId, coin: i64) {
        if coin == 0 { return; }
        match self.paper.binary_search_by_key(&bank, |p| p.0) {
            Ok(at) => {
                self.paper[at].1.0 += coin;
                if self.paper[at].1.0 == 0 { self.paper.remove(at); }
            }
            Err(at) => self.paper.insert(at, (bank, Coin(coin))),
        }
    }
}

/// Moves so much from one purse to another, which is known to be there. `passes` says whether the
/// notes of a bank go from hand to hand where the second purse is; `own` is the bank whose till the first
/// one is, if it may write notes, with how much it still may. Tells how much was written new, and how much came home to
/// the bank that wrote it.
pub(crate) fn pass(from: &mut Purse, to: &mut Purse, coin: i64, passes: impl Fn(BankId) -> bool, own: Option<(BankId, i64)>) -> (i64, i64) {
    if from.paper.is_empty() && own.is_none() {
        from.coin.0 -= coin;
        to.coin.0 += coin;
        return (0, 0);
    }
    let into = if let Party::Bank(bank) = to.owner { Some(bank) } else { None };
    let (mut left, mut written, mut home) = (coin, 0, 0);
    let mut give = |from: &mut Purse, to: &mut Purse, bank: BankId, much: i64| {
        from.put(bank, -much);
        from.coin.0 -= much;
        if into == Some(bank) { home += much } else { to.put(bank, much); to.coin.0 += much; }
    };
    let mut write = |to: &mut Purse, bank: BankId, much: i64| {
        written += much;
        to.put(bank, much);
        to.coin.0 += much;
    };
    // To the bank that wrote them, and where they pass.
    for (bank, there) in from.paper.clone() {
        if left == 0 { break; }
        if into != Some(bank) && !passes(bank) { continue; }
        let much = left.min(there.0);
        give(from, to, bank, much);
        left -= much;
    }
    let mut room = own.map_or(0, |o| o.1);
    if let Some((bank, _)) = own.filter(|o| passes(o.0)) {
        let much = left.min(room);
        write(to, bank, much);
        (left, room) = (left - much, room - much);
    }
    let metal = left.min(from.metal().0);
    from.coin.0 -= metal;
    to.coin.0 += metal;
    left -= metal;
    // For want of silver: whoever wants to be paid today takes what there is.
    for (bank, there) in from.paper.clone() {
        if left == 0 { break; }
        let much = left.min(there.0);
        give(from, to, bank, much);
        left -= much;
    }
    if let Some((bank, _)) = own.filter(|_| left > 0) {
        let much = left.min(room);
        write(to, bank, much);
        left -= much;
    }
    debug_assert_eq!(left, 0, "more was handed on than was there");
    (written, home)
}

/// The bank whose till a purse is.
pub(crate) fn bank_of(b: &Books, purse: PurseId) -> Option<BankId> {
    let Party::Bank(bank) = b.purses.get(purse)?.owner else { return None };
    b.paper.get(bank).filter(|p| p.till == Some(purse)).map(|_| bank)
}

/// Do both purses belong to one bank?
pub(crate) fn within(b: &Books, from: PurseId, to: PurseId) -> bool {
    matches!((b.purses.get(from).map(|p| p.owner), b.purses.get(to).map(|p| p.owner)), (Some(Party::Bank(a)), Some(Party::Bank(b))) if a == b)
}

/// What a purse can pay without drawing on anything: what lies in it, and what its bank may still write.
pub(crate) fn means(b: &Books, purse: PurseId) -> i64 {
    b.purses.get(purse).map_or(0, |p| p.coin.0) + bank_of(b, purse).map_or(0, |bank| b.paper[bank].room())
}

/// Coin and notes from one purse to another, already known to be there ([`means`]).
pub(crate) fn hand(b: &mut Books, from: PurseId, to: PurseId, coin: i64) {
    if coin <= 0 || from == to { return; }
    let own = bank_of(b, from).filter(|_| !within(b, from, to)).map(|bank| (bank, b.paper[bank].room()));
    if !b.purses[from].paper.is_empty() {
        // Silver is wanted there. What is lacking of it is fetched first from the banks whose notes do not pass: the others go as they are.
        let home = b.purses[to].home;
        let into = b.purses[to].owner;
        let takes = |bank: BankId| into == Party::Bank(bank) || b.paper[bank].passes.contains(&home);
        let good: i64 = b.purses[from].paper.iter().filter(|p| takes(p.0)).map(|p| p.1.0).sum();
        let mut lacks = coin - good - b.purses[from].metal().0;
        let strange: Vec<BankId> = if lacks > 0 { b.purses[from].paper.iter().map(|p| p.0).filter(|bank| !takes(*bank)).collect() } else { Vec::new() };
        for bank in strange {
            if lacks <= 0 { break; }
            lacks -= cash(b, from, Some(bank), lacks);
        }
    }
    let (written, home) = {
        let Books { purses, paper, .. } = b;
        let (a, z) = (from.index().min(to.index()), from.index().max(to.index()));
        let (low, high) = purses.rows_mut().split_at_mut(z);
        let (one, two) = (&mut low[a], &mut high[0]);
        let (from, to) = if from.index() == a { (one, two) } else { (two, one) };
        let town = to.home;
        pass(from, to, coin, |bank| paper[bank].passes.contains(&town), own)
    };
    if let Some((bank, _)) = own { b.paper[bank].out.0 += written; }
    if home > 0 && let Party::Bank(bank) = b.purses[to].owner { b.paper[bank].out.0 -= home; }
}

/// Takes notes to the banks that wrote them, or to one of them, and brings home coin, up to so much, as far as they have any.
pub(crate) fn cash(b: &mut Books, purse: PurseId, of: Option<BankId>, most: i64) -> i64 {
    let mut got = 0;
    for (bank, there) in b.purses[purse].paper.clone() {
        if of.is_some_and(|only| only != bank) { continue; }
        let Some(till) = b.paper[bank].till.filter(|t| *t != purse) else { continue };
        let much = there.0.min(most - got).min(b.purses[till].metal().0);
        if much <= 0 { continue; }
        b.purses[till].coin.0 -= much;
        b.purses[purse].put(bank, -much);
        b.paper[bank].out.0 -= much;
        b.paper[bank].cashed.0 += much;
        got += much;
    }
    got
}

/// The doors shut, and every note becomes a claim. Tells how much that was.
pub(crate) fn shut(b: &mut Books, bank: BankId, day: Day) -> Option<Coin> {
    let till = b.paper.get(bank).filter(|p| !p.shut)?.till?;
    let bearers: Vec<(PurseId, i64)> = b.purses.iter().filter_map(|(id, p)| Some((id, p.notes_of(bank).0)).filter(|n| n.1 > 0)).collect();
    let mut all = 0;
    for (purse, much) in bearers {
        all += much;
        let p = &mut b.purses[purse];
        p.put(bank, -much);
        p.coin.0 -= much;
        let owner = p.owner;
        let deal = Deal {
            key: crate::key_of_party(owner).and(crate::key_of_party(Party::Bank(bank)).0).and(day.0 as i64 as u64),
            from: Party::Bank(bank),
            from_purse: till,
            to: owner,
            to_purse: purse,
            terms: Terms::Savings { owed: Coin::NONE },
            since: day,
            until: None,
            every: 30,
            behind: Coin::NONE,
            missed: 0,
            ended: None,
        };
        let id = same(b, &deal, None).unwrap_or_else(|| {
            let id = b.deals.add(deal);
            link(b, id);
            id
        });
        owe(b, id, much);
    }
    let paper = &mut b.paper[bank];
    (paper.out, paper.most, paper.shut) = (Coin::NONE, Coin::NONE, true);
    paper.passes.clear();
    // Nobody stands in line any more: all wait together.
    let waits: Vec<DealId> = b.index.of(Party::Bank(bank)).map(|o| o.owes.clone()).unwrap_or_default();
    for id in waits {
        if matches!(b.deals[id].terms, Terms::Savings { .. }) { b.deals[id].behind = Coin::NONE; }
    }
    Some(Coin(all))
}

/// One bank takes over another, and with it what that one has put its name to.
pub(crate) fn take_over(b: &mut Books, old: BankId, new: BankId) {
    let most = old.index().max(new.index()) + 1;
    b.paper.grow_to(most, Paper::default());
    let mut home = 0;
    for p in b.purses.rows_mut() {
        let much = p.notes_of(old).0;
        if much == 0 { continue; }
        p.put(old, -much);
        if p.owner == Party::Bank(new) {
            p.coin.0 -= much;
            home += much;
        } else {
            p.put(new, much);
        }
    }
    let gone = std::mem::take(&mut b.paper[old]);
    b.paper[new].out.0 += gone.out.0 - home;
}

/// Whatever is left of a claim on a house that is shut is let go of when it is wound up.
pub(crate) fn wound_up(b: &mut Books, bank: BankId, day: Day) {
    let claims: Vec<DealId> = b.index.of(Party::Bank(bank)).map(|o| o.owes.clone()).unwrap_or_default();
    for id in claims {
        if matches!(b.deals[id].terms, Terms::Savings { .. }) { finish(b, id, day); }
    }
}

#[cfg(test)]
mod tests {
    use crate::{BookAct, Books, Why};
    use base::*;

    /// Somebody has a hundred pounds of the notes of his own town, a hundred of another town's, and no silver. He pays a hundred and fifty at home.
    #[test]
    fn silver_is_fetched_for_the_notes_that_do_not_pass() {
        let mut b = Books::default();
        let pounds = |n: i64| Coin(n * ONE);
        let tills = [0, 1].map(|n| b.open_purse(Party::Bank(BankId(n)), TownId(n)));
        let [payer, paid] = [0, 1].map(|n| b.open_purse(Party::Merchant(MerchantId(n)), TownId(0)));
        // Until the other town's notes pass here no more he has been paid with both.
        for away in [vec![TownId(0), TownId(1)], vec![TownId(1)]] {
            for (n, passes) in [vec![TownId(0)], away].into_iter().enumerate() {
                b.act(BookAct::Paper { bank: BankId(n as u32), till: tills[n], most: pounds(100), passes }, Day(0));
                if b.purse(tills[n]).coin.is_none() {
                    b.act(BookAct::Coin { purse: tills[n], coin: pounds(1000) }, Day(0));
                    b.act(BookAct::Pay { from: tills[n], to: payer, most: pounds(100), why: Why::Lent }, Day(0));
                }
            }
        }
        assert_eq!(b.purse(payer).metal(), Coin::NONE);
        b.act(BookAct::Pay { from: payer, to: paid, most: pounds(150), why: Why::Freight }, Day(1));
        assert_eq!((b.purse(paid).notes_of(BankId(0)), b.purse(paid).notes_of(BankId(1)), b.purse(paid).metal()), (pounds(100), Coin::NONE, pounds(50)));
        assert_eq!((b.purse(payer).notes_of(BankId(1)), tills.map(|t| b.coin(t))), (pounds(50), [pounds(1000), pounds(950)]));
    }
}
