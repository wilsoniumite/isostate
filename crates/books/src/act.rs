//! The one door through which coin, goods and promises change. Every act looks first
//! whether it can be done and only then does it, so nothing is left half done.

use crate::notes::{self, hand, means};
use crate::{BookAct, BookDone, Books, Deal, Paper, Pledge, Purse, Store, Terms, deal, index, stock};
use base::*;

pub(crate) fn act(b: &mut Books, act: BookAct, day: Day) -> BookDone {
    b.morning = b.morning.max(day);
    match act {
        BookAct::Open { owner, town } => {
            let purse = open_purse(b, owner, town);
            BookDone::Opened(purse, open_store(b, owner, town))
        }
        BookAct::Close { owner } => if close(b, owner, day) { BookDone::Done } else { BookDone::Refused },
        BookAct::Rehome { owner, home } => {
            rehome(b, owner, home);
            BookDone::Done
        }
        BookAct::Pay { from, to, most, why: _ } => {
            if !stands(b, from) || !stands(b, to) { return BookDone::Refused; }
            BookDone::Paid(pay(b, from, to, most))
        }
        BookAct::Move { from, to, good, most, why: _ } => {
            if !store_stands(b, from) || !store_stands(b, to) { return BookDone::Refused; }
            BookDone::Moved(shift(b, from, to, good, most))
        }
        BookAct::Run { store, takes, gives, why: _, .. } => run(b, store, &takes, &gives),
        BookAct::Agree(deal) => agree(b, deal, day),
        BookAct::Alter { deal, terms, until } => alter(b, deal, terms, until),
        BookAct::Fields { deal, m2, a_month, until } => crate::acres::grows(b, deal, [m2, a_month.0.0], until, day),
        BookAct::LetAnew(deal) => crate::acres::let_anew(b, deal, day),
        BookAct::End { deal } => end(b, deal, day),
        BookAct::Settle { deal, coin } => settle(b, deal, coin, day),
        BookAct::PassOn { from, to, home } => {
            pass_on(b, from, to, home, day);
            BookDone::Done
        }
        BookAct::Coin { purse, coin } => {
            if !stands(b, purse) { return BookDone::Refused; }
            // What a player takes away can only be what is there, and coin and not paper.
            let coin = Coin(coin.0.max(-b.purses[purse].metal().0));
            b.purses[purse].coin += coin;
            b.tally.coin_added += coin;
            BookDone::Paid(coin)
        }
        BookAct::Paper { bank, till, most, passes } => {
            if !stands(b, till) || b.purses[till].owner != Party::Bank(bank) || b.is_shut(bank) { return BookDone::Refused; }
            b.paper.grow_to(bank.index() + 1, Paper::default());
            let paper = &mut b.paper[bank];
            (paper.till, paper.most, paper.passes) = (Some(till), Coin(most.0.max(0)), passes);
            BookDone::Done
        }
        BookAct::Cash { purse, of, most } => {
            if !stands(b, purse) { return BookDone::Refused; }
            let got = notes::cash(b, purse, of, most.0);
            let mut left = most.0 - got;
            for (bank, there) in b.purses[purse].paper.clone() {
                if of.is_some_and(|only| only != bank) { continue; }
                let sent_away = left.min(there.0).max(0);
                b.paper[bank].refused.0 += sent_away;
                left -= sent_away;
            }
            BookDone::Paid(Coin(got))
        }
        BookAct::Shut { bank } => {
            // One that never wrote a note can shut its doors as well.
            if b.paper.get(bank).is_none_or(|p| p.till.is_none()) {
                let Some(till) = b.purses_of(Party::Bank(bank)).first().copied() else { return BookDone::Refused };
                b.paper.grow_to(bank.index() + 1, Paper::default());
                b.paper[bank].till = Some(till);
            }
            notes::shut(b, bank, day).map_or(BookDone::Refused, BookDone::Paid)
        }
        BookAct::Unshut { bank } => match b.paper.get_mut(bank).filter(|p| p.shut) {
            Some(paper) => {
                paper.shut = false;
                BookDone::Done
            }
            None => BookDone::Refused,
        },
        BookAct::PayOut { deal, coin } => pay_out(b, deal, coin),
        BookAct::WoundUp { bank } => {
            if !b.is_shut(bank) { return BookDone::Refused; }
            notes::wound_up(b, bank, day);
            BookDone::Done
        }
        BookAct::WriteOff { deal, coin } => write_off(b, deal, coin, day),
        BookAct::Cede { debt, with, much } => crate::over::cede(b, debt, with, much, day).map_or(BookDone::Refused, BookDone::Paid),
        BookAct::HandOn { deal, purse, much } => crate::trust::hand_on(b, deal, purse, much, day).map_or(BookDone::Refused, BookDone::Agreed),
        BookAct::PayWith { debt, with, worth } => crate::trust::pay_with(b, debt, with, worth, day).map_or(BookDone::Refused, BookDone::Paid),
        BookAct::GoesBack { deal } => {
            if !deal_stands(b, deal) { return BookDone::Refused; }
            crate::trust::send_back(b, deal, day);
            BookDone::Done
        }
        BookAct::Anew { who } => {
            b.trust.anew(who);
            BookDone::Done
        }
        BookAct::TakeOver { deal, by, purse } => if take_over(b, deal, by, purse) { BookDone::Done } else { BookDone::Refused },
        BookAct::Bequeath { deal, to, purse } => if bequeath(b, deal, to, purse) { BookDone::Done } else { BookDone::Refused },
    }
}

pub(crate) fn stands(b: &Books, purse: PurseId) -> bool { b.purses.get(purse).is_some_and(|p| !p.closed) }
fn store_stands(b: &Books, store: StoreId) -> bool { b.stores.get(store).is_some_and(|s| !s.closed) }
pub(crate) fn deal_stands(b: &Books, deal: DealId) -> bool { b.deals.get(deal).is_some_and(|d| d.ended.is_none()) }

// ---------------------------------------------------------------- who is there

pub(crate) fn open_purse(b: &mut Books, owner: Party, home: TownId) -> PurseId {
    if let Some(id) = b.purse_at(owner, home) {
        return id;
    }
    let new = Purse { owner, home, coin: Coin::NONE, paper: Vec::new(), closed: false };
    let first = b.index.of(owner).and_then(|o| o.purses.first().copied());
    let id = match b.places.0.take(first, b.morning) {
        Some(id) => {
            b.purses[id] = new;
            b.still.anew(id);
            id
        }
        None => b.purses.add(new),
    };
    index::put_in(&mut b.index.of_mut(owner).purses, id);
    id
}

pub(crate) fn open_store(b: &mut Books, owner: Party, town: TownId) -> StoreId {
    if let Some(id) = b.store_at(owner, town) {
        return id;
    }
    let new = Store { owner, town, goods: Vec::new(), closed: false };
    let first = b.index.of(owner).and_then(|o| o.stores.first().copied());
    let id = match b.places.1.take(first, b.morning) {
        Some(id) => {
            b.stores[id] = new;
            id
        }
        None => b.stores.add(new),
    };
    index::put_in(&mut b.index.of_mut(owner).stores, id);
    id
}

/// True when it is done. Not while anything is left that somebody would lose without
/// having been asked.
pub(crate) fn close(b: &mut Books, owner: Party, day: Day) -> bool {
    let Some(of) = b.index.of(owner).cloned() else { return true };
    let empty = of.purses.iter().all(|p| b.purses[*p].coin.is_none()) && of.stores.iter().all(|s| b.stores[*s].goods.is_empty());
    let has_claims = of.owed.iter().any(|d| match b.deals[*d].terms {
        Terms::Loan { owed, .. } | Terms::Savings { owed } | Terms::Trust { owed, .. } => owed.0 > 0,
        Terms::Owned { of: thing, parts } => parts > 0 && thing != owner,
        _ => false,
    });
    if !empty || has_claims {
        return false;
    }
    for id in of.owes.into_iter().chain(of.owed) {
        if let Terms::Trust { owed, .. } = b.deals[id].terms {
            let (to, from) = (b.deals[id].to, b.deals[id].from);
            b.trust.loses(to, from, owed, day);
        }
        finish(b, id, day);
    }
    b.trust.forget(owner);
    for id in of.purses {
        b.purses[id].closed = true;
        b.places.0.closed(id, day);
    }
    for id in of.stores {
        b.stores[id].closed = true;
        b.places.1.closed(id, day);
    }
    let of = b.index.of_mut(owner);
    of.purses.clear();
    of.stores.clear();
    true
}

pub(crate) fn rehome(b: &mut Books, owner: Party, home: TownId) {
    let purses = b.purses_of(owner);
    let stores = b.stores_of(owner);
    let Some(old) = purses.first().map(|p| b.purses[*p].home).or_else(|| stores.first().map(|s| b.stores[*s].town)) else { return };
    if old == home {
        return;
    }
    for id in purses {
        if b.purses[id].home == old {
            b.purses[id].home = home;
        }
    }
    for id in stores {
        if b.stores[id].town == old {
            b.stores[id].town = home;
        }
    }
}

pub(crate) fn pass_on(b: &mut Books, from: Party, to: Party, home: TownId, day: Day) {
    if from == to {
        return rehome(b, from, home);
    }
    // Coin can travel, and debts are paid from one purse only. So both go where the new owner
    // keeps their coin, and not into a new purse that nobody would fill.
    let theirs = b.purse_at(to, home).or_else(|| b.purses_of(to).first().copied());
    let purse = theirs.unwrap_or_else(|| open_purse(b, to, home));
    // And a bank's word is now that of whoever took the bank over.
    if let (Party::Bank(old), Party::Bank(new)) = (from, to) { notes::take_over(b, old, new); }
    for id in b.purses_of(from) {
        let coin = b.purses[id].coin;
        hand(b, id, purse, coin.0);
    }

    // A loan against a shelf follows the goods to the shelf they are put on.
    let mut poured: Vec<(StoreId, StoreId)> = Vec::new();
    for id in b.stores_of(from) {
        let town = b.stores[id].town;
        if let Some(there) = b.store_at(to, town) {
            for (good, amount) in std::mem::take(&mut b.stores[id].goods) {
                stock::put(&mut b.stores[there].goods, good, amount);
            }
            poured.push((id, there));
        } else {
            index::take_out(&mut b.index.of_mut(from).stores, id);
            b.stores[id].owner = to;
            index::put_in(&mut b.index.of_mut(to).stores, id);
        }
    }

    for id in b.owes(from) {
        let shares_in_it = matches!(b.deals[id].terms, Terms::Owned { of, .. } if of == from);
        if b.deals[id].to == to || shares_in_it {
            finish(b, id, day);
            continue;
        }
        unlink(b, id);
        let deal = &mut b.deals[id];
        deal.from = to;
        deal.from_purse = purse;
        if let Terms::Loan { against: Pledge::Goods(store), .. } = &mut deal.terms
            && let Some((_, there)) = poured.iter().find(|p| p.0 == *store)
        {
            *store = *there;
        }
        link(b, id);
        join(b, id, day);
    }
    for id in b.is_owed(from) {
        if b.deals[id].from == to {
            finish(b, id, day);
            continue;
        }
        unlink(b, id);
        let deal = &mut b.deals[id];
        deal.to = to;
        deal.to_purse = purse;
        link(b, id);
        join(b, id, day);
    }
}

/// The same promise under another name: whoever hears of it by its number finds it where it was.
fn take_over(b: &mut Books, id: DealId, by: Party, purse: PurseId) -> bool {
    if !deal_stands(b, id) || !stands(b, purse) || b.purses[purse].owner != by { return false; }
    if !matches!(b.deals[id].terms, Terms::Lease { .. } | Terms::Job { .. } | Terms::Dues { .. } | Terms::Supply { .. }) { return false; }
    // Nobody promises themselves anything: the landlord moves into a house of his own.
    if b.deals[id].to == by { return false; }
    unlink(b, id);
    let deal = &mut b.deals[id];
    (deal.from, deal.from_purse) = (by, purse);
    link(b, id);
    true
}

fn bequeath(b: &mut Books, id: DealId, to: Party, purse: PurseId) -> bool {
    if !deal_stands(b, id) || !stands(b, purse) || b.purses[purse].owner != to { return false; }
    if !matches!(b.deals[id].terms, Terms::Loan { .. }) || b.deals[id].from == to { return false; }
    unlink(b, id);
    let deal = &mut b.deals[id];
    (deal.to, deal.to_purse) = (to, purse);
    link(b, id);
    true
}

// ---------------------------------------------------------------- coin and goods

/// Savings that are paid out into this purse. A bank's own coin at other banks is not
/// among them: it asks for that itself, because whoever has to be paid today should not
/// empty the till of a bank three valleys away. Nor are those at a house with its doors shut.
pub(crate) fn savings_into(b: &Books, purse: PurseId) -> impl Iterator<Item = DealId> + '_ {
    let owner = b.purses[purse].owner;
    let list = if matches!(owner, Party::Bank(_)) { None } else { b.index.of(owner) };
    list.into_iter()
        .flat_map(|of| of.saves.iter().copied())
        .filter(move |id| matches!(b.deals[*id].terms, Terms::Savings { .. }) && b.deals[*id].to_purse == purse && !shut(b, *id))
}

/// Is this a claim on a house whose doors are shut?
pub(crate) fn shut(b: &Books, id: DealId) -> bool {
    matches!((&b.deals[id].terms, b.deals[id].from), (Terms::Savings { .. }, Party::Bank(bank)) if b.is_shut(bank))
}

/// What a house that is shut pays on a claim.
fn pay_out(b: &mut Books, id: DealId, coin: Coin) -> BookDone {
    if !deal_stands(b, id) || !shut(b, id) { return BookDone::Refused; }
    let (from, to) = (b.deals[id].from_purse, b.deals[id].to_purse);
    let paid = coin.0.min(owed(&b.deals[id])).min(b.purses[from].coin.0).max(0);
    hand(b, from, to, paid);
    owe(b, id, -paid);
    BookDone::Paid(Coin(paid))
}

pub(crate) fn can_pay(b: &Books, purse: PurseId) -> Coin {
    if b.purses.get(purse).is_none() { return Coin::NONE; }
    let drawn: i64 = savings_into(b, purse).map(|id| owed(&b.deals[id]).min(means(b, b.deals[id].from_purse))).sum();
    Coin(means(b, purse) + drawn)
}

/// Fetches up to so much from savings into the purse they belong to.
fn draw(b: &mut Books, purse: PurseId, mut need: i64) {
    if need <= 0 {
        return;
    }
    let books: Vec<DealId> = savings_into(b, purse).collect();
    for id in books {
        let bank = b.deals[id].from_purse;
        let coin = need.min(owed(&b.deals[id])).min(means(b, bank));
        if coin <= 0 {
            continue;
        }
        hand(b, bank, purse, coin);
        owe(b, id, -coin);
        need -= coin;
    }
}

/// The other purses of whoever has this one. Not those of a bank: what lies in the till of a house three valleys away is its savers', and it
/// asks for it by itself ([`savings_into`]).
pub(crate) fn beside(b: &Books, purse: PurseId) -> impl Iterator<Item = PurseId> + '_ {
    let owner = b.purses[purse].owner;
    let list = if matches!(owner, Party::Bank(_)) { None } else { b.index.of(owner) };
    list.into_iter().flat_map(|of| of.purses.iter().copied()).filter(move |p| *p != purse)
}

/// Brings up to so much into a purse out of the others of the same owner, savings and all.
fn gather(b: &mut Books, purse: PurseId, mut need: i64) {
    if need <= 0 { return; }
    for other in beside(b, purse).collect::<Vec<_>>() {
        if need <= 0 { return; }
        need -= pay(b, other, purse, Coin(need)).0;
    }
}

/// Pays what was promised. A debt is owed by somebody and not by one of his purses: the one that is named in it pays first, and what it is short of
/// comes out of his others.
fn pay_owed(b: &mut Books, from: PurseId, to: PurseId, most: Coin) -> Coin {
    if most.0 > means(b, from) {
        let short = most.0 - can_pay(b, from).0;
        gather(b, from, short);
    }
    pay(b, from, to, most)
}

/// Pays as much of `most` as the purse can, savings and all.
pub(crate) fn pay(b: &mut Books, from: PurseId, to: PurseId, most: Coin) -> Coin {
    if most.0 <= 0 {
        return Coin::NONE;
    }
    let short = most.0 - means(b, from);
    if short > 0 { draw(b, from, short); }
    let coin = most.min(Coin(means(b, from)));
    // Somebody of a bank's own in another town is sent what lies in the till. A note that a bank writes to itself is worth nothing.
    let coin = if crate::notes::within(b, from, to) { coin.min(b.purses[from].coin) } else { coin };
    hand(b, from, to, coin.0);
    coin
}

pub(crate) fn shift(b: &mut Books, from: StoreId, to: StoreId, good: GoodId, most: Amount) -> Amount {
    let moved = stock::take(&mut b.stores[from].goods, good, most);
    stock::put(&mut b.stores[to].goods, good, moved);
    moved
}

fn run(b: &mut Books, store: StoreId, takes: &[(GoodId, Amount)], gives: &[(GoodId, Amount)]) -> BookDone {
    let known = b.tally.goods.len();
    if !store_stands(b, store) || takes.iter().chain(gives).any(|g| g.0.index() >= known) {
        return BookDone::Refused;
    }
    let (goods, tally) = (&mut b.stores[store].goods, &mut b.tally.goods);
    BookDone::Ran(run_in(goods, takes, gives, |good, went, came| {
        tally[good].went += went;
        tally[good].came += came;
    }))
}

/// The run itself, in the store where it happens. Says which share of it could be done, and tells of
/// each good how much went and how much came.
pub(crate) fn run_in(goods: &mut Vec<(GoodId, Amount)>, takes: &[(GoodId, Amount)], gives: &[(GoodId, Amount)], mut moved: impl FnMut(GoodId, Amount, Amount)) -> f64 {
    // The scarcest thing decides, as a fraction of two whole numbers: so many there of so
    // many wanted. With it nothing can come out a grain above what is there.
    let (mut there, mut wanted) = (1i64, 1i64);
    for (i, (good, _)) in takes.iter().enumerate() {
        if takes[..i].iter().any(|t| t.0 == *good) {
            continue;
        }
        let needs: i64 = takes[i..].iter().filter(|t| t.0 == *good).map(|t| t.1.0.max(0)).sum();
        if needs <= 0 {
            continue;
        }
        let has = stock::has(goods, *good).0.min(needs);
        if (has as i128) * (wanted as i128) < (there as i128) * (needs as i128) {
            (there, wanted) = (has, needs);
        }
    }
    let part = |amount: Amount| Amount((amount.0.max(0) as i128 * there as i128 / wanted as i128) as i64);
    for (good, amount) in takes {
        let taken = stock::take(goods, *good, part(*amount));
        moved(*good, taken, Amount::NONE);
    }
    for (good, amount) in gives {
        let given = part(*amount);
        stock::put(goods, *good, given);
        moved(*good, Amount::NONE, given);
    }
    there as f64 / wanted as f64
}

// ---------------------------------------------------------------- promises

/// What is owed on a loan or on savings; nought for the rest.
pub(crate) fn owed(deal: &Deal) -> i64 {
    match deal.terms {
        Terms::Loan { owed, .. } | Terms::Savings { owed } | Terms::Trust { owed, .. } => owed.0,
        _ => 0,
    }
}

/// Changes what is owed on a loan or on savings.
pub(crate) fn owe(b: &mut Books, id: DealId, by: i64) {
    let deal = &mut b.deals[id];
    match &mut deal.terms {
        Terms::Loan { owed, .. } => owed.0 = (owed.0 + by).max(0),
        Terms::Trust { owed, .. } => {
            owed.0 = (owed.0 + by).max(0);
            deal.behind = deal.behind.min(*owed);
        }
        Terms::Savings { owed } => {
            owed.0 = (owed.0 + by).max(0);
            // Whoever stands in line for all of it and then spends some of it at the market
            // waits for the rest only.
            deal.behind = deal.behind.min(*owed);
        }
        _ => {}
    }
}

pub(crate) fn link(b: &mut Books, id: DealId) { b.index.link(id, &b.deals[id]) }
pub(crate) fn unlink(b: &mut Books, id: DealId) { b.index.unlink(id, &b.deals[id]) }

/// Looks at a promise again on the next day that something is to be done about it.
pub(crate) fn enter(b: &mut Books, id: DealId) {
    let on = b.deals[id].when(b.morning);
    b.index.enter(id, on);
}

/// Ends a promise. What is still owed on it stays written on it, for whoever wants to know
/// what they lost, until its place is used again.
pub(crate) fn finish(b: &mut Books, id: DealId, day: Day) {
    if b.deals[id].ended.is_some() {
        return;
    }
    unlink(b, id);
    b.deals[id].ended = Some(day);
    b.index.resting.insert((day, id));
}

/// A job that is over while wages are still owed on it stands on for those wages alone:
/// without hours, without a last day, and due every week like any other until they are paid.
/// Otherwise whoever cannot pay their hands would be rid of the debt by sending them home,
/// and those who come first (design page 11) would be the first to lose. True if anything
/// is still to come.
pub(crate) fn wait_for_wages(deal: &mut Deal) -> bool {
    let Terms::Job { hours_a_day, .. } = &mut deal.terms else { return false };
    if !deal.behind.is_some() {
        return false;
    }
    *hours_a_day = Amount::NONE;
    deal.until = None;
    true
}

/// The book, the shares or the fields that would make this one a second of the same.
pub(crate) fn same(b: &Books, deal: &Deal, but: Option<DealId>) -> Option<DealId> {
    // Of nothing else can two be one, and whoever lets rooms has a thousand promises to look through.
    let list = match deal.terms {
        Terms::Lease { .. } => return crate::acres::beside(b, deal, but),
        Terms::Savings { .. } => &b.index.of(deal.to)?.saves,
        Terms::Owned { .. } => &b.index.of(deal.to)?.owed,
        _ => return None,
    };
    list.iter().copied().filter(|id| Some(*id) != but).find(|id| {
        let d = &b.deals[*id];
        d.from == deal.from && d.to_purse == deal.to_purse && match (&d.terms, &deal.terms) {
            (Terms::Savings { .. }, Terms::Savings { .. }) => d.from_purse == deal.from_purse,
            (Terms::Owned { of: a, .. }, Terms::Owned { of: b, .. }) => a == b,
            _ => false,
        }
    })
}

/// Two savings books at one bank, two lots of the same shares, or two leases of the fields of one town, become one.
fn join(b: &mut Books, id: DealId, day: Day) {
    let Some(other) = same(b, &b.deals[id], Some(id)) else { return };
    match b.deals[id].terms {
        Terms::Lease { .. } => crate::acres::join(b, other, id),
        Terms::Savings { owed } => {
            owe(b, other, owed.0);
            let behind = b.deals[id].behind;
            b.deals[other].behind += behind;
            owe(b, id, -owed.0);
            b.deals[id].behind = Coin::NONE;
            enter(b, other);
        }
        Terms::Owned { parts, .. } => {
            if let Terms::Owned { parts: has, .. } = &mut b.deals[other].terms { *has += parts; }
        }
        _ => return,
    }
    finish(b, id, day);
}

fn agree(b: &mut Books, mut deal: Deal, day: Day) -> BookDone {
    if !stands(b, deal.from_purse) || !stands(b, deal.to_purse) || deal.from == deal.to {
        return BookDone::Refused;
    }
    deal.every = deal.every.max(1);
    deal.behind = Coin::NONE;
    deal.missed = 0;
    deal.ended = None;
    let mut first = 0;
    match &mut deal.terms {
        Terms::Savings { owed } => first = std::mem::take(owed).0.max(0),
        Terms::Loan { lent, owed, .. } => {
            lent.0 = lent.0.max(0);
            owed.0 = owed.0.max(0);
        }
        Terms::Trust { owed, .. } => {
            owed.0 = owed.0.max(0);
            deal.every = crate::trust::AGAIN;
            let (owed, until) = (*owed, deal.until.unwrap_or(day + crate::trust::AGAIN));
            deal.until = Some(until);
            b.trust.gives(deal.to, deal.from, owed, day);
            if let Some(id) = crate::trust::open_bill(b, &deal, day) {
                owe(b, id, owed.0);
                return BookDone::Agreed(id);
            }
        }
        _ => {}
    }
    let id = match same(b, &deal, None) {
        Some(id) => {
            match (&mut b.deals[id].terms, &deal.terms) {
                (Terms::Owned { parts: has, .. }, Terms::Owned { parts, .. }) => *has += *parts,
                (Terms::Lease { .. }, Terms::Lease { .. }) => crate::acres::put_to(b, id, &deal),
                _ => {}
            }
            id
        }
        None => write(b, deal, day),
    };
    if first > 0 {
        settle(b, id, Coin(first), day);
    }
    BookDone::Agreed(id)
}

/// Gives a promise a place in the books.
pub(crate) fn write(b: &mut Books, deal: Deal, day: Day) -> DealId {
    let id = match b.index.free_place(day) {
        Some(id) => {
            b.deals[id] = deal;
            id
        }
        None => b.deals.add(deal),
    };
    link(b, id);
    enter(b, id);
    id
}

fn alter(b: &mut Books, id: DealId, mut terms: Terms, until: Option<Day>) -> BookDone {
    if !deal_stands(b, id) {
        return BookDone::Refused;
    }
    let today = b.morning;
    let deal = &mut b.deals[id];
    let fell_due = deal.fell_due(today);
    match (&deal.terms, &mut terms) {
        (Terms::Loan { lent, owed, .. }, Terms::Loan { lent: new_lent, owed: new_owed, .. }) => {
            (*new_lent, *new_owed) = (*lent, *owed);
            deal.behind = Coin::NONE;
            deal.missed = 0;
            if until.is_some() {
                // It is paid back from here on, in even payments of all that is owed now. The
                // days on which it falls due stay the same, or are counted from its last day if that has gone by.
                *new_lent = *owed;
                deal.since = fell_due;
            }
        }
        (Terms::Savings { owed }, Terms::Savings { owed: new_owed }) => *new_owed = *owed,
        // Given time: what he owes, for what and by whose word stays as it was.
        (Terms::Trust { .. }, Terms::Trust { .. }) => {
            deal.behind = Coin::NONE;
            // How often he could not pay stays written there: nobody lets him have more before this is paid.
            deal.until = until.or(deal.until);
            enter(b, id);
            return BookDone::Done;
        }
        // A debt cannot be turned into a job, nor a job into a debt: what is owed would be
        // lost, or come from nowhere.
        (Terms::Loan { .. } | Terms::Savings { .. } | Terms::Trust { .. }, _) | (_, Terms::Loan { .. } | Terms::Savings { .. } | Terms::Trust { .. }) => return BookDone::Refused,
        // The job is over, and only its wages are still to come. Nobody goes back to work by a
        // change of the hours.
        (Terms::Job { hours_a_day, .. }, _) if hours_a_day.is_none() => return BookDone::Refused,
        _ => {}
    }
    deal.terms = terms;
    deal.until = until;
    enter(b, id);
    BookDone::Done
}

fn end(b: &mut Books, id: DealId, day: Day) -> BookDone {
    if !deal_stands(b, id) {
        return BookDone::Refused;
    }
    let deal = &b.deals[id];
    let (from, to) = (deal.from_purse, deal.to_purse);
    match deal.terms {
        Terms::Loan { .. } | Terms::Trust { .. } => {
            // More than anybody owes: all of it, with the interest up to today.
            let done = settle(b, id, Coin(i64::MAX / 4), day);
            if self::owed(&b.deals[id]) == 0 {
                finish(b, id, day);
            }
            done
        }
        Terms::Savings { owed } => {
            let done = settle(b, id, Coin(-owed.0), day);
            if self::owed(&b.deals[id]) == 0 {
                finish(b, id, day);
            }
            done
        }
        Terms::Owned { .. } => {
            finish(b, id, day);
            BookDone::Done
        }
        // What was worked, lived in or owed since the last payday, and what was behind. Goods
        // are paid when they are brought, so of those nothing is open.
        Terms::Job { .. } | Terms::Lease { .. } | Terms::Dues { .. } | Terms::Supply { .. } => {
            let run = if matches!(deal.terms, Terms::Supply { .. }) { 0 } else { deal.asks(deal.days_run(day)) };
            let due = Coin(deal.behind.0 + run);
            let paid = pay_owed(b, from, to, due);
            let deal = &mut b.deals[id];
            deal.behind = due - paid;
            if wait_for_wages(deal) { enter(b, id); } else { finish(b, id, day); }
            BookDone::Paid(paid)
        }
    }
}

/// Lowers what was lent by the share of a loan that is gone before its time, paid back early
/// or lost: what is still to be paid is less by the same share. What only makes good for
/// payments that were missed changes nothing.
fn gone_early(deal: &mut Deal, coin: i64) {
    let behind = deal.behind.0;
    if let Terms::Loan { lent, owed, .. } = &mut deal.terms {
        let (due, early) = (owed.0 - behind, coin - coin.min(behind));
        if due > 0 && early > 0 {
            lent.0 = (lent.0 as i128 * (due - early).max(0) as i128 / due as i128) as i64;
        }
    }
}

/// Takes a payment off a loan, and off what was behind on it.
pub(crate) fn paid_off(b: &mut Books, id: DealId, coin: i64) {
    gone_early(&mut b.deals[id], coin);
    owe(b, id, -coin);
    let left = owed(&b.deals[id]);
    let deal = &mut b.deals[id];
    deal.behind.0 = (deal.behind.0 - coin).clamp(0, left);
    if deal.behind.is_none() {
        deal.missed = 0;
    }
}

fn settle(b: &mut Books, id: DealId, coin: Coin, day: Day) -> BookDone {
    if !deal_stands(b, id) {
        return BookDone::Refused;
    }
    let deal = &b.deals[id];
    let (from, to, until) = (deal.from_purse, deal.to_purse, deal.until);
    let paid = match deal.terms {
        // Interest is added on the day a payment falls due, for all the days before it. So
        // coin that comes back in between brings the interest on itself along, or somebody
        // could borrow for all but the last day of every month and pay nothing.
        Terms::Loan { owed, rate, .. } if coin.0 >= 0 => {
            let run = deal.days_run(day);
            // Whoever brings all that is owed means to be rid of it. The interest of the days
            // since goes with it, as far as the purse has that too, or a few pence would stay
            // owed for years.
            let all = owed.0 + deal::interest(owed.0, rate, run);
            let most = if coin >= owed { all } else { coin.0 };
            let short = most - means(b, from);
            draw(b, from, short);
            let short = most - means(b, from);
            gather(b, from, short);
            let can = most.min(means(b, from));
            let back = if can >= all { owed.0 } else { deal::without_interest(can, rate, run).min(owed.0) };
            let paid = pay(b, from, to, Coin(back + deal::interest(back, rate, run)));
            paid_off(b, id, back);
            if self::owed(&b.deals[id]) == 0 && until.is_some() && coin.0 > 0 {
                finish(b, id, day);
            }
            paid
        }
        // And coin that goes out in between is entered for less by the interest it has not
        // earned yet.
        Terms::Loan { rate, .. } => {
            let paid = Coin(-coin.0).min(Coin(means(b, to)));
            // Never more than the coin itself: nobody owes less for having borrowed.
            let not_yet = deal::interest(paid.0, rate, deal.days_run(day)).min(paid.0);
            hand(b, to, from, paid.0);
            owe(b, id, paid.0 - not_yet);
            if let Terms::Loan { lent, .. } = &mut b.deals[id].terms { *lent += paid; }
            paid
        }
        // Before its day or after it: whoever brings what he owes is rid of so much of it.
        Terms::Trust { owed, .. } => {
            let paid = pay_owed(b, from, to, coin.min(owed));
            owe(b, id, -paid.0);
            crate::trust::paid_before(b, id, paid, day);
            if self::owed(&b.deals[id]) == 0 { finish(b, id, day); }
            paid
        }
        // Nobody gets in or out while the doors are shut.
        Terms::Savings { .. } if shut(b, id) => Coin::NONE,
        Terms::Savings { .. } if coin.0 >= 0 => {
            let paid = coin.min(b.purses[to].coin);
            hand(b, to, from, paid.0);
            owe(b, id, paid.0);
            // Whoever pays in has thought better of what they asked for.
            b.deals[id].behind = Coin::NONE;
            paid
        }
        Terms::Savings { owed } => {
            let asked = Coin(-coin.0).min(owed);
            let paid = asked.min(Coin(means(b, from)));
            hand(b, from, to, paid.0);
            owe(b, id, -paid.0);
            // The newest wish counts and not the sum of all: an order that was not filled
            // lapses when the next one comes.
            b.deals[id].behind = asked - paid;
            enter(b, id);
            paid
        }
        Terms::Owned { .. } => pay_owed(b, from, to, coin),
        Terms::Job { .. } | Terms::Lease { .. } | Terms::Dues { .. } | Terms::Supply { .. } => {
            let due = coin.min(deal.behind);
            let paid = pay_owed(b, from, to, due);
            let deal = &mut b.deals[id];
            deal.behind -= paid;
            if deal.behind.is_none() { deal.missed = 0; }
            paid
        }
    };
    BookDone::Paid(paid)
}

fn write_off(b: &mut Books, id: DealId, coin: Coin, day: Day) -> BookDone {
    if !deal_stands(b, id) || coin.0 < 0 {
        return BookDone::Refused;
    }
    if let Terms::Trust { owed, .. } = b.deals[id].terms {
        let (lost, to) = (coin.min(owed), b.deals[id].to);
        owe(b, id, -lost.0);
        let from = b.deals[id].from;
        b.trust.loses(to, from, lost, day);
        if lost == owed { finish(b, id, day); }
        return BookDone::Paid(lost);
    }
    let is_loan = matches!(b.deals[id].terms, Terms::Loan { .. });
    if !is_loan && !matches!(b.deals[id].terms, Terms::Savings { .. }) {
        // On wages, rents and dues it is what is behind that can be let go.
        let lost = coin.min(b.deals[id].behind);
        b.deals[id].behind -= lost;
        if b.deals[id].behind.is_none() { b.deals[id].missed = 0; }
        return BookDone::Paid(lost);
    }
    let lost = coin.0.min(owed(&b.deals[id]));
    gone_early(&mut b.deals[id], lost);
    owe(b, id, -lost);
    let left = owed(&b.deals[id]);
    let deal = &mut b.deals[id];
    deal.behind = deal.behind.min(Coin(left));
    if is_loan && deal.behind.is_none() { deal.missed = 0; }
    if is_loan && left == 0 && deal.until.is_some() {
        finish(b, id, day);
    }
    BookDone::Paid(Coin(lost))
}
