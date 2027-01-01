//! A morning: everything that falls due today is paid, purse by purse.
//!
//! All purses pay at once. Each pays from the coin it had when the day began, so it does
//! not matter which is looked at first, and nobody's wage waits on whether somebody else's
//! rent has come in yet. A purse that is short draws on its savings. If that is not enough,
//! the first [`Rank`] is paid whole before the second gets anything, and within the rank for
//! which it no longer suffices everybody gets the same share of what they are owed.
//!
//! A debt is owed by somebody and not by one of his purses. What the purse is short of that a promise names his others
//! bring, as far as they have it over when their own are paid: a merchant's bill is made out in the town where he bought.
//!
//! What a saver draws in this way is a claim on the bank like any other: it ranks behind
//! the bank's own wages and rent, and shares the till fairly when the till is short.

use crate::act::{beside, finish, owe, owed, savings_into, shift, wait_for_wages};
use crate::notes::{hand, means};
use crate::{Books, Kept, Rank, Terms, Through, deal};
use base::*;
use rayon::prelude::*;
use std::collections::BTreeMap;

/// One thing that one purse has to pay today.
struct Owing {
    purse: PurseId,
    rank: Rank,
    deal: DealId,
    /// Set when it is a saver's own coin, fetched because this purse of theirs is short.
    for_purse: Option<PurseId>,
    due: i64,
    paid: i64,
    /// Added to what is owed on a loan before it is paid.
    interest: i64,
}

impl Owing {
    fn order(&self) -> (PurseId, Rank, DealId, bool) { (self.purse, self.rank, self.deal, self.for_purse.is_some()) }
}

pub(crate) fn fall_due(b: &mut Books, day: Day) -> Vec<Kept> {
    if day >= Day::FIRST && b.tally.since < Day::FIRST {
        count_afresh(b, day);
    }
    let mut kept = Vec::new();
    while let Some(first) = b.index.due.first_entry() {
        if *first.key() > day {
            break;
        }
        let (on, deals) = first.remove_entry();
        b.morning = b.morning.max(on);
        pay_all(b, on, deals, &mut kept);
    }
    b.morning = b.morning.max(day);
    b.still.note(&b.purses, day);
    kept
}

/// On the first day of a game the tally starts again from what is there. How the years
/// before it filled the barns is nobody's question.
fn count_afresh(b: &mut Books, day: Day) {
    for t in b.tally.goods.rows_mut() {
        *t = Through::default();
    }
    for (_, store) in b.stores.iter() {
        for (good, amount) in &store.goods {
            b.tally.goods.grow_to(good.index() + 1, Through::default());
            b.tally.goods[*good].at_start += *amount;
        }
    }
    b.tally.coin_at_start = b.purses.iter().map(|(_, p)| p.metal()).sum();
    b.tally.coin_added = Coin::NONE;
    b.tally.since = day;
}

fn pay_all(b: &mut Books, on: Day, mut deals: Vec<DealId>, kept: &mut Vec<Kept>) {
    // A promise can stand in the calendar twice when it was changed meanwhile.
    deals.sort_unstable();
    deals.dedup();
    let seen: &Books = b;
    let mut owing: Vec<Owing> = deals.par_iter().with_min_len(256).filter_map(|id| falls_due(seen, *id, on)).collect();
    owing.par_sort_unstable_by_key(Owing::order);

    // What comes from elsewhere is brought first, and then everybody reckons with what has come. As long as they reckoned with what had been said
    // to them, a bank down to its last pence could pay one of its savers less than that, and he handed on more than he had.
    // Between the purses of one owner first: nobody goes to the bank who has the coin in another drawer.
    for (from, to, coin) in brings(b, &owing) { hand(b, from, to, coin); }
    let drawn = draws(b, &owing);
    if !drawn.is_empty() {
        owing.extend(drawn);
        owing.par_sort_unstable_by_key(Owing::order);
        // The banks first, because what they pay out is what the savers then pay with.
        // Banks draw on nobody here, so none of them waits for another.
        for purse in owing.chunk_by_mut(|x, y| x.purse == y.purse) {
            if purse.iter().any(|o| o.for_purse.is_some()) { serve(means(b, purse[0].purse), purse); }
        }
        for o in &mut owing {
            let Some(to) = o.for_purse else { continue };
            // Whoever was paid before him may have had notes of this house, and it gave coin for them: then there is so much less in its till.
            o.paid = o.paid.min(means(b, o.purse));
            hand(b, o.purse, to, o.paid);
            owe(b, o.deal, -o.paid);
            kept.push(Kept { deal: o.deal, into: to, due: Coin(o.due), paid: Coin(o.paid) });
        }
    }
    for purse in owing.chunk_by_mut(|x, y| x.purse == y.purse) {
        if purse.iter().all(|o| o.for_purse.is_none()) { serve(means(b, purse[0].purse), purse); }
    }

    let mut next: Vec<(Day, DealId)> = Vec::with_capacity(owing.len());
    for o in owing.iter().filter(|o| o.for_purse.is_none()) {
        carry_out(b, o, on, kept);
        if b.deals[o.deal].ended.is_none()
            && let Some(day) = b.deals[o.deal].when(on)
        {
            next.push((day, o.deal));
        }
    }
    // Mostly one long run of the same day a week from now.
    for run in next.chunk_by(|x, y| x.0 == y.0) {
        b.index.due.entry(run[0].0).or_default().extend(run.iter().map(|n| n.1));
    }
}

/// What is to be paid on a promise today, or None if nothing is to be done about it.
fn falls_due(b: &Books, id: DealId, on: Day) -> Option<Owing> {
    let d = b.deals.get(id)?;
    if d.ended.is_some() || d.when(on - 1) != Some(on) {
        return None;
    }
    let days = d.days_to(on);
    let mut interest = 0;
    let due = match d.terms {
        Terms::Loan { owed, rate, .. } => {
            interest = deal::interest(owed.0, rate, days);
            let owed = owed.0 + interest;
            match d.until {
                None => 0,
                Some(until) => {
                    // What was missed comes first, and the rest is spread evenly again.
                    let behind = d.behind.0.min(owed);
                    let every = d.every.max(1);
                    behind + deal::level(owed - behind, rate, every, deal::payments_left(on, until, every))
                }
            }
        }
        Terms::Savings { owed } => if crate::act::shut(b, id) { 0 } else { d.behind.0.min(owed.0) },
        Terms::Trust { owed, .. } => owed.0,
        Terms::Supply { good, .. } => supply(b, id).map_or(0, |(from, _, price)| price.of(d.brings(days).min(b.has(from, good))).0),
        _ => d.behind.0 + d.asks(days),
    };
    Some(Owing { purse: d.from_purse, rank: d.terms.rank(), deal: id, for_purse: None, due: due.max(0), paid: 0, interest })
}

/// The stores that a supply goes from and to, in the town of whoever pays.
fn supply(b: &Books, id: DealId) -> Option<(StoreId, StoreId, Price)> {
    let d = &b.deals[id];
    let Terms::Supply { price, .. } = d.terms else { return None };
    let town = b.purses[d.from_purse].home;
    Some((b.store_at(d.to, town)?, b.store_at(d.from, town)?, price))
}

/// What purses that are short today are brought out of others of the same owner: from, to and how much. Only what those have over when all is
/// paid that is due from them today.
fn brings(b: &Books, owing: &[Owing]) -> Vec<(PurseId, PurseId, i64)> {
    let due_from = |purse: PurseId| -> i64 {
        let first = owing.partition_point(|o| o.purse < purse);
        owing[first..].iter().take_while(|o| o.purse == purse).map(|o| o.due).sum()
    };
    let mut out = Vec::new();
    let mut given: BTreeMap<PurseId, i64> = BTreeMap::new();
    for purse in owing.chunk_by(|x, y| x.purse == y.purse) {
        let to = purse[0].purse;
        let mut short = purse.iter().map(|o| o.due).sum::<i64>() - means(b, to);
        for from in beside(b, to) {
            if short <= 0 { break; }
            let gave = given.entry(from).or_default();
            let coin = short.min(means(b, from) - due_from(from) - *gave);
            if coin <= 0 { continue; }
            *gave += coin;
            short -= coin;
            out.push((from, to, coin));
        }
    }
    out
}

/// What the savers among today's payers fetch from their banks, as claims on the banks: out of the books that are paid into this purse first,
/// and then out of those that belong to another of theirs.
fn draws(b: &Books, owing: &[Owing]) -> Vec<Owing> {
    let mut out = Vec::new();
    // Two purses of one owner may be short on one day, and what stands in a book is there once.
    let mut asked: BTreeMap<DealId, i64> = BTreeMap::new();
    for purse in owing.chunk_by(|x, y| x.purse == y.purse) {
        let into = purse[0].purse;
        let due: i64 = purse.iter().map(|o| o.due).sum();
        let mut short = due - means(b, into);
        if short <= 0 {
            continue;
        }
        for id in savings_into(b, into).chain(beside(b, into).flat_map(|p| savings_into(b, p))) {
            if short <= 0 { break; }
            let book = &b.deals[id];
            let had = asked.entry(id).or_default();
            // What they had asked for before is on its way already.
            let ask = short.min(owed(book) - book.behind.0 - *had);
            if ask <= 0 {
                continue;
            }
            *had += ask;
            out.push(Owing { purse: book.from_purse, rank: Rank::Savers, deal: id, for_purse: Some(into), due: ask, paid: 0, interest: 0 });
            short -= ask;
        }
    }
    out
}

/// Shares out what a purse has over what it has to pay. The list is in the order of the
/// ranks.
fn serve(coin: i64, owing: &mut [Owing]) {
    let mut left = coin.max(0);
    for rank in owing.chunk_by_mut(|x, y| x.rank == y.rank) {
        let due: i64 = rank.iter().map(|o| o.due).sum();
        if due <= left {
            for o in rank.iter_mut() {
                o.paid = o.due;
            }
            left -= due;
            continue;
        }
        let had = left;
        for o in rank.iter_mut() {
            o.paid = (had as i128 * o.due as i128 / due as i128) as i64;
            left -= o.paid;
        }
        // Rounding leaves less than one smallest coin for each of them.
        for o in rank.iter_mut() {
            if left == 0 { break; }
            if o.paid < o.due {
                o.paid += 1;
                left -= 1;
            }
        }
    }
}

fn carry_out(b: &mut Books, o: &Owing, on: Day, kept: &mut Vec<Kept>) {
    let mut paid = o.paid.min(means(b, o.purse));
    if let Terms::Supply { good, .. } = b.deals[o.deal].terms
        && paid > 0
    {
        // Two buyers may have counted on the same sacks. Whoever comes second pays only
        // for what is left.
        paid = supply(b, o.deal).map_or(0, |(from, to, price)| {
            let brought = shift(b, from, to, good, price.buys(Coin(paid)));
            price.of(brought).0.min(paid)
        });
    }
    let deal = &mut b.deals[o.deal];
    let to = deal.to_purse;
    let mut over = deal.until.is_some_and(|u| u <= on);
    match &mut deal.terms {
        Terms::Loan { owed, .. } => {
            owed.0 += o.interest - paid;
            deal.behind = Coin((o.due - paid).min(owed.0));
            over = owed.0 <= 0 && deal.until.is_some();
        }
        Terms::Savings { owed } => {
            owed.0 -= paid;
            deal.behind = Coin((deal.behind.0 - paid).clamp(0, owed.0));
            over = false;
        }
        Terms::Supply { .. } => deal.behind = Coin::NONE,
        Terms::Trust { owed, .. } => {
            owed.0 -= paid;
            deal.behind = *owed;
            over = owed.0 <= 0;
        }
        // Whoever lets something could have it back from a tenant who was half a year behind. If he leaves him there all the same nobody
        // else would pay more for it, and what is older than that he gives up for lost.
        Terms::Lease { a_month, .. } => deal.behind = Coin((o.due - paid).min(a_month.0.0.max(0).saturating_mul(crate::RENT_STANDS))),
        _ => deal.behind = Coin(o.due - paid),
    }
    let again = deal.missed > 0;
    deal.missed = if paid < o.due { deal.missed.saturating_add(1) } else { 0 };
    if let Terms::Job { hours_a_day, .. } = &deal.terms {
        // Its last day has come, or had come long ago and only wages were waited for.
        over = (over || hours_a_day.is_none()) && !wait_for_wages(deal);
    }
    hand(b, o.purse, to, paid);
    if o.due > 0 {
        kept.push(Kept { deal: o.deal, into: to, due: Coin(o.due), paid: Coin(paid) });
    }
    let trust = matches!(b.deals[o.deal].terms, Terms::Trust { .. });
    if trust { crate::trust::fell_due(b, o.deal, Coin(o.due), Coin(paid), again, on); }
    if over {
        finish(b, o.deal, on);
    }
}

#[cfg(test)]
mod tests {
    use crate::{BookAct, BookDone, Books, Deal, Terms};
    use base::*;

    /// A merchant has passed on what a customer owes him, and a month after its day the customer has half of it. The holder gets that half, and the promise goes back.
    #[test]
    fn who_was_paid_is_who_got_the_coin() {
        let mut b = Books::default();
        let [customer, merchant, holder] = [0, 1, 2].map(|n| Party::Group(GroupId(n)));
        let [from_purse, to_purse, into] = [customer, merchant, holder].map(|p| b.open_purse(p, TownId(0)));
        let terms = Terms::Trust { owed: Coin(10 * ONE), good: GoodId(0), backs: Vec::new() };
        let deal = Deal { key: Key(1), from: customer, from_purse, to: merchant, to_purse, terms, since: Day(0), until: Some(Day(30)), every: 30, behind: Coin::NONE, missed: 0, ended: None };
        let BookDone::Agreed(id) = b.act(BookAct::Agree(deal), Day(0)) else { panic!("the books refuse a promise") };
        assert_eq!(b.act(BookAct::HandOn { deal: id, purse: into, much: Coin(10 * ONE) }, Day(1)), BookDone::Agreed(id));
        for day in 2..60 { b.fall_due(Day(day)); }
        b.act(BookAct::Coin { purse: from_purse, coin: Coin(5 * ONE) }, Day(59));
        let kept = b.fall_due(Day(60));
        assert_eq!(kept.iter().map(|k| (k.deal, k.into, k.paid)).collect::<Vec<_>>(), [(id, into, Coin(5 * ONE))]);
        assert_eq!((b.deal(id).to, b.coin(into)), (merchant, Coin(5 * ONE)));
    }
}
