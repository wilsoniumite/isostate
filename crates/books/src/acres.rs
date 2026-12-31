//! Fields that are let: what a landlord has let to the farms of a town, or the farms to a family, is one lease that
//! grows and shrinks.
//!
//! Every letting used to write a lease of its own beside the old one. In a long game 197 of them became 973,000 in a
//! hundred years, up to 4,500 between one landlord and the farms of one town, and whatever went through the promises of
//! those farms went through all of them, every day. Now there is the lease that runs, and beside it at the most the one
//! that runs out and is being let afresh piece by piece.
//!
//! The tract that stands in a lease is only where the town lies: the land of a town's farms is one, and nobody has this
//! field or that.

use crate::act::{deal_stands, enter, finish, stands, write};
use crate::{BookDone, Books, Deal, Leased, Terms};
use base::*;

/// Square metres of fields that a town's farms have of somebody, or somebody of them. None for all else: a site is a
/// place, and so are rooms.
fn fields(d: &Deal) -> Option<i64> {
    match d.terms {
        Terms::Lease { what: Leased::Farm { m2, .. }, .. } if matches!(d.from, Party::Farms(_)) || matches!(d.to, Party::Farms(_)) => Some(m2),
        _ => None,
    }
}

/// All leases of fields between the two of `deal`, those first that run out first.
fn between(b: &Books, deal: &Deal) -> Vec<DealId> {
    let (Some(from), Some(to)) = (b.index.of(deal.from), b.index.of(deal.to)) else { return Vec::new() };
    let short = if from.owes.len() < to.owed.len() { &from.owes } else { &to.owed };
    let mut out: Vec<DealId> = short.iter().copied().filter(|id| { let d = &b.deals[*id]; d.from == deal.from && d.to == deal.to && d.ended.is_none() && fields(d).is_some() }).collect();
    out.sort_by_key(|id| (b.deals[*id].until.unwrap_or(Day(i32::MAX)), *id));
    out
}

/// The lease to which these fields are put: of those between the same two the one that runs longest.
pub(crate) fn beside(b: &Books, deal: &Deal, but: Option<DealId>) -> Option<DealId> {
    fields(deal)?;
    between(b, deal).into_iter().rfind(|id| Some(*id) != but)
}

/// Puts the fields of `more` to a lease: so many more, at so much more rent. It runs out on the mean of both days, each by its
/// fields. What is behind on the one is behind on the other.
pub(crate) fn put_to(b: &mut Books, id: DealId, more: &Deal) {
    let (Some(has), Some(comes)) = (fields(&b.deals[id]), fields(more)) else { return };
    let d = &mut b.deals[id];
    d.until = match (d.until, more.until) {
        (Some(a), Some(z)) if has.max(0) + comes.max(0) > 0 => Some(a + ((z - a) as i128 * comes.max(0) as i128 / (has.max(0) + comes.max(0)) as i128) as i32),
        (a, z) => if a.is_none() || z.is_none() { None } else { a.max(z) },
    };
    if let (Terms::Lease { what: Leased::Farm { m2, .. }, a_month }, Terms::Lease { a_month: rent, .. }) = (&mut d.terms, &more.terms) {
        *m2 += comes;
        *a_month += *rent;
    }
    d.behind += more.behind;
    d.missed = d.missed.max(more.missed);
    enter(b, id);
}

/// Two leases of one landlord become one, when the one has come to him by inheritance or marriage.
pub(crate) fn join(b: &mut Books, into: DealId, id: DealId) {
    let of = b.deals[id].clone();
    put_to(b, into, &of);
    b.deals[id].behind = Coin::NONE;
}

pub(crate) fn grows(b: &mut Books, id: DealId, [by, rent]: [i64; 2], until: Option<Day>, day: Day) -> BookDone {
    if !deal_stands(b, id) || fields(&b.deals[id]).is_none() { return BookDone::Refused; }
    let Terms::Lease { what: Leased::Farm { m2, .. }, a_month } = &mut b.deals[id].terms else { return BookDone::Refused };
    (*m2, a_month.0.0) = ((*m2 + by).max(0), (a_month.0.0 + rent).max(0));
    let none_left = *m2 == 0;
    if until.is_some() {
        b.deals[id].until = until;
        enter(b, id);
    }
    if none_left { finish(b, id, day); }
    BookDone::Done
}

pub(crate) fn let_anew(b: &mut Books, mut deal: Deal, day: Day) -> BookDone {
    let Terms::Lease { what: Leased::Farm { m2: wants, .. }, .. } = deal.terms else { return BookDone::Refused };
    if wants <= 0 || !stands(b, deal.from_purse) || !stands(b, deal.to_purse) { return BookDone::Refused; }
    // One without a last day has not run out and is not let again.
    let his: Vec<DealId> = between(b, &deal).into_iter().filter(|id| b.deals[*id].until.is_some()).collect();
    let (mut left, mut gives) = (wants, Vec::new());
    for id in &his {
        let n = fields(&b.deals[*id]).unwrap_or(0).min(left).max(0);
        if n > 0 { gives.push((*id, n)); }
        left -= n;
        if left <= 0 { break; }
    }
    let Some((first, _)) = gives.first().copied() else { return BookDone::Refused };
    // Nobody lets more than he has.
    if left > 0 && let Terms::Lease { what: Leased::Farm { m2, .. }, a_month } = &mut deal.terms {
        *m2 = wants - left;
        a_month.0.0 = part(a_month.0.0, *m2, wants);
    }
    // It is paid for from the day on which the old one was last paid.
    (deal.every, deal.since) = (b.deals[first].every, b.deals[first].fell_due(day));
    (deal.behind, deal.missed, deal.ended) = (Coin::NONE, 0, None);
    let runs = his.last().copied().filter(|id| gives.iter().all(|g| g.0 != *id));
    for (id, n) in &gives {
        let old = &mut b.deals[*id];
        let Terms::Lease { what: Leased::Farm { m2, .. }, a_month } = &mut old.terms else { continue };
        // What the tenant is behind with for these fields he owes the same landlord as before.
        let behind = Coin(part(old.behind.0, *n, *m2));
        (deal.behind, old.behind) = (deal.behind + behind, old.behind - behind);
        deal.missed = deal.missed.max(old.missed);
        (a_month.0.0, *m2) = (part(a_month.0.0, *m2 - n, *m2), *m2 - n);
        if *m2 > 0 { continue; }
        // Where nothing else of his runs there the lease itself is renewed.
        if runs.is_none() && *id == first { continue; }
        finish(b, *id, day);
    }
    if let Some(id) = runs {
        put_to(b, id, &deal);
        return BookDone::Agreed(id);
    }
    if fields(&b.deals[first]) == Some(0) {
        let old = &mut b.deals[first];
        (old.terms, old.until, old.behind, old.missed) = (deal.terms.clone(), deal.until, deal.behind, deal.missed);
        enter(b, first);
        return BookDone::Agreed(first);
    }
    BookDone::Agreed(write(b, deal, day))
}

fn part(of: i64, n: i64, all: i64) -> i64 { (of as i128 * n.max(0) as i128 / all.max(1) as i128) as i64 }
