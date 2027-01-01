//! Whoever is over, and how he gets out of the books.
//!
//! A merchant house gives up, a firm has run its last works, a family has moved in with another, a building site is finished. What they had
//! belongs to somebody all the same, and what they owed is owed. There is one way for all of them ([`Books::winds_up`]):
//!
//! 1. **Somebody goes on in his place** ([`After::GoesOn`]): the firm of a works, the family that took the others in. He has everything, and what
//!    was owed as well.
//! 2. **Nobody does.** What he and another owe each other is set off. Then his coin, from whatever purse it lies in, pays what he owes: hands, rent
//!    and taxes, lenders, all of one [`Rank`] by one share. What it does not reach is paid with what others owe him. When everybody has been
//!    paid the rest belongs to those who owned him, by their parts, and what cannot be parted to the one who has most of them.
//!
//! It is asked again and again until the books hold nothing of him, however late the last grain comes in, and then they are closed. Whoever has
//! ended while others who have ended owe him does not wait for them: his claim on them goes to those whom he owes, and theirs to the next, so a ring of
//! dead houses comes apart by itself.
//!
//! Where it is not enough, whoever sits in judgement in the town finds that he cannot pay, and calls on those who owned him, by the law of the day
//! (`banks`). That is given [`A_YEAR_AND_A_DAY`]. What is still owed after it is lost.

use crate::act::{can_pay, finish, link, owe, owed, paid_off, same, shut, unlink, write};
use crate::notes::means;
use crate::{BookAct, Books, Rank, Terms, Why, deal};
use base::*;

/// Whoever has a claim on somebody who is no more brings it within a year and a day, by the old custom. So long his books stay open while
/// something may still be paid.
pub const A_YEAR_AND_A_DAY: i32 = 366;

/// Whose it is what somebody leaves who is no more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    /// This one goes on in his place, and keeps his coin in this town.
    GoesOn(Party, TownId),
    /// Nobody does. What is left belongs to those who owned him; where nobody did, to whoever is named here.
    Nobody(Option<(Party, TownId)>),
}

/// Something he owes: all of it as it stands today, and what of that is not paid yet.
struct Debt { rank: Rank, id: DealId, to: Party, all: i64, left: i64 }
/// Something he is owed.
struct Claim { id: DealId, by: Party, left: i64, comes: bool }

/// What is to be done today so that somebody who is no more gets out of the books. `late`: he has been gone for longer than [`A_YEAR_AND_A_DAY`].
pub(crate) fn winds_up(b: &Books, who: Party, after: After, late: bool, day: Day) -> Vec<BookAct> {
    let all = match after {
        After::GoesOn(to, home) => return vec![BookAct::PassOn { from: who, to, home }, BookAct::Close { owner: who }],
        After::Nobody(all) => all,
    };
    let purses = b.purses_of(who);
    let mut acts = Vec::new();
    let mut debts: Vec<Debt> = b.owes(who).into_iter().filter_map(|id| {
        let d = &b.deals[id];
        let all = match d.terms {
            Terms::Owned { .. } | Terms::Savings { .. } => return None,
            Terms::Loan { owed, rate, .. } => owed.0 + deal::interest(owed.0, rate, d.days_run(day)),
            Terms::Trust { owed, .. } => owed.0,
            Terms::Supply { .. } => d.behind.0,
            _ => d.behind.0 + d.asks(d.days_run(day)),
        };
        Some(Debt { rank: d.terms.rank(), id, to: d.to, all, left: all })
    }).collect();
    debts.sort_by_key(|d| (d.rank, d.id));
    let mut claims: Vec<Claim> = Vec::new();
    for id in b.is_owed(who) {
        let d = &b.deals[id];
        match d.terms {
            // What lies at a bank comes home. As far as its till goes it is counted with what the purse can pay, and the rest is a claim like others.
            Terms::Savings { owed } if !shut(b, id) => {
                acts.push(BookAct::End { deal: id });
                let left = owed.0 - means(b, d.from_purse).clamp(0, owed.0);
                if left > 0 { claims.push(Claim { id, by: d.from, left, comes: true }); }
            }
            Terms::Savings { owed } | Terms::Loan { owed, .. } => claims.push(Claim { id, by: d.from, left: owed.0, comes: false }),
            Terms::Trust { owed, .. } => claims.push(Claim { id, by: d.from, left: owed.0, comes: d.behind.is_none() }),
            _ => {}
        }
    }

    let cedes = |d: &mut Debt, c: &mut Claim, acts: &mut Vec<BookAct>| {
        let much = d.left.min(c.left);
        d.left -= much;
        c.left -= much;
        acts.push(BookAct::Cede { debt: d.id, with: c.id, much: Coin(much) });
    };
    for c in &mut claims {
        for d in &mut debts {
            if d.to == c.by && c.left > 0 && d.left > 0 { cedes(d, c, &mut acts); }
        }
    }

    let mut coin: i64 = purses.iter().map(|p| can_pay(b, *p).0).sum();
    // He hires and rents nothing any more, whether it is paid or not. But a lease that has ended can be paid with nothing, and whoever ends first is paid first out of the
    // same purse: so these end when all that there is has been shared out, coin and claims.
    let mut ends: Vec<BookAct> = Vec::new();
    for rank in debts.chunk_by_mut(|x, y| x.rank == y.rank) {
        let due: i64 = rank.iter().map(|d| d.left).sum();
        if due <= coin {
            coin -= due;
            for d in rank {
                d.left = 0;
                acts.push(BookAct::End { deal: d.id });
            }
            continue;
        }
        let shares = share_out(coin, &rank.iter().map(|d| d.left as f64).collect::<Vec<_>>());
        coin = 0;
        for (d, share) in rank.iter_mut().zip(shares) {
            let share = share.min(d.left);
            if share > 0 { acts.push(BookAct::Settle { deal: d.id, coin: Coin(share) }); }
            d.left -= share;
            if d.rank < Rank::Lenders { ends.push(BookAct::End { deal: d.id }); }
        }
    }

    if debts.iter().any(|d| d.left > 0) {
        for c in &mut claims {
            while c.left > 0 {
                // To whoever has had the least part of what was his, hands before landlords and landlords before lenders.
                let least = |x: &&mut Debt, y: &&mut Debt| x.rank.cmp(&y.rank).then((y.left as i128 * x.all as i128).cmp(&(x.left as i128 * y.all as i128))).then(x.id.cmp(&y.id));
                let Some(d) = debts.iter_mut().filter(|d| d.left > 0).min_by(least) else { break };
                cedes(d, c, &mut acts);
            }
        }
        // What is left of him goes its way when nobody has a claim on it any more, the next time that this is asked.
        acts.extend(ends);
        if late { acts.extend(debts.iter().filter(|d| d.left > 0).map(|d| BookAct::WriteOff { deal: d.id, coin: Coin(d.left) })); }
        return acts;
    }

    let owners = b.owners(who);
    if let (true, Some(home)) = (coin > 0 && !owners.is_empty(), purses.first().copied()) {
        for from in purses.iter().copied().filter(|p| *p != home && can_pay(b, *p).is_some()) {
            acts.push(BookAct::Pay { from, to: home, most: can_pay(b, from), why: Why::Moved });
        }
        for ((_, _, to, _), share) in owners.iter().zip(share_out(coin, &owners.iter().map(|o| o.3 as f64).collect::<Vec<_>>())) {
            if share > 0 { acts.push(BookAct::Pay { from: home, to: *to, most: Coin(share), why: Why::WoundUp }); }
        }
        coin = 0;
    }
    // His customers pay on their day, and that is shared out like the rest.
    if !late && claims.iter().any(|c| c.comes && c.left > 0) { return acts; }
    let things = coin > 0
        || claims.iter().any(|c| c.left > 0)
        || b.stores_of(who).iter().any(|s| !b.stores[*s].goods.is_empty())
        || b.is_owed(who).iter().any(|d| !matches!(b.deals[*d].terms, Terms::Savings { .. } | Terms::Loan { .. } | Terms::Trust { .. }));
    if things {
        let most = owners.into_iter().filter(|o| o.1 != who).max_by_key(|o| (o.3, std::cmp::Reverse(o.1))).map(|o| (o.1, b.purses[o.2].home));
        if let Some((to, home)) = most.or(all) { acts.push(BookAct::PassOn { from: who, to, home }); }
    }
    acts.push(BookAct::Close { owner: who });
    acts
}

/// What of a promise can be paid with something else than coin: a debt, or what is behind.
fn open(b: &Books, id: DealId) -> i64 {
    let d = &b.deals[id];
    if matches!(d.terms, Terms::Loan { .. } | Terms::Trust { .. } | Terms::Savings { .. }) { owed(d) } else { d.behind.0 }
}

/// So much of it is off, and with the last of it the promise.
fn off(b: &mut Books, id: DealId, much: i64, day: Day) {
    match b.deals[id].terms {
        Terms::Loan { .. } => paid_off(b, id, much),
        Terms::Trust { .. } | Terms::Savings { .. } => owe(b, id, -much),
        _ => {
            let d = &mut b.deals[id];
            d.behind.0 -= much;
            if d.behind.is_none() { d.missed = 0; }
            return;
        }
    }
    if owed(&b.deals[id]) == 0 { finish(b, id, day); }
}

/// Pays so much of what somebody owes with what others owe him, late or not. Whoever takes it has the claim from now on, and nobody is good for it but the debtor and
/// those who had put their names to it before. If he is the debtor himself, the two are set off.
pub(crate) fn cede(b: &mut Books, debt: DealId, with: DealId, much: Coin, day: Day) -> Option<Coin> {
    let stands = |id: DealId| b.deals.get(id).filter(|d| d.ended.is_none());
    let (d, w) = (stands(debt)?, stands(with)?);
    if debt == with || w.to != d.from || matches!(w.terms, Terms::Owned { .. }) || matches!(d.terms, Terms::Owned { .. }) { return None; }
    let (taker, purse, by) = (d.to, d.to_purse, w.from);
    let there = owed(w);
    let much = much.0.min(there).min(open(b, debt));
    if much <= 0 { return None; }
    if by == taker {
        off(b, with, much, day);
        if matches!(b.deals[with].terms, Terms::Trust { .. }) { crate::trust::paid_before(b, with, Coin(much), day); }
    } else {
        // The part that goes is a promise of its own, with as much of what was lent and of what is behind.
        let part = |c: Coin| Coin((c.0 as i128 * much as i128 / there as i128) as i64);
        let mut goes = b.deals[with].clone();
        (goes.key, goes.to, goes.to_purse, goes.behind) = (goes.key.and(much as u64), taker, purse, part(goes.behind));
        match &mut goes.terms {
            Terms::Loan { lent, owed, .. } => (*lent, *owed) = (part(*lent), Coin(much)),
            Terms::Trust { owed, .. } | Terms::Savings { owed } => *owed = Coin(much),
            _ => return None,
        }
        if much == there {
            unlink(b, with);
            b.deals[with] = goes;
            link(b, with);
            if let Some(other) = same(b, &b.deals[with], Some(with)) {
                owe(b, other, much);
                owe(b, with, -much);
                finish(b, with, day);
            }
        } else {
            let left = &mut b.deals[with];
            left.behind -= goes.behind;
            match &mut left.terms {
                Terms::Loan { lent, owed, .. } => (*lent, *owed) = (*lent - part(*lent), *owed - Coin(much)),
                Terms::Trust { owed, .. } | Terms::Savings { owed } => *owed -= Coin(much),
                _ => {}
            }
            match same(b, &goes, None) {
                Some(other) => owe(b, other, much),
                None => { write(b, goes, day); }
            }
        }
    }
    off(b, debt, much, day);
    if matches!(b.deals[debt].terms, Terms::Trust { .. }) { crate::trust::paid_before(b, debt, Coin(much), day); }
    Some(Coin(much))
}
