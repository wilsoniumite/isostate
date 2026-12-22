//! Parting the books by town, so that all towns can hold their markets at once.
//!
//! A desk has the purses, the stores and the savings books of one town and nobody else
//! has them while it stands. When all desks are gone the books are whole again; there is
//! nothing to hand back.

use crate::{Books, Deal, Desk, Purse, Terms, stock};
use base::*;
use rayon::prelude::*;

/// Promises looked through by one thread at a time.
const PIECE: usize = 16_384;

pub(crate) fn desks(b: &mut Books, towns: usize) -> Vec<Desk<'_>> {
    let Books { purses, stores, deals, index, .. } = b;
    let mut books = savings_by_town(deals, purses, &index.savings, towns);
    let (purses, stores) = rayon::join(
        move || {
            let all = purses;
            by_town(all.iter_mut().map(|(id, p)| ((!p.closed).then_some(p.home), id, p)), towns)
        },
        move || {
            let all = stores;
            by_town(all.iter_mut().map(|(id, s)| ((!s.closed).then_some(s.town), id, s)), towns)
        },
    );
    purses
        .into_iter()
        .zip(stores)
        .enumerate()
        .map(|(town, (purses, stores))| {
            let mut savings = books.get_mut(town).map(std::mem::take).unwrap_or_default();
            savings.sort_by_key(|s| s.0);
            Desk { town: TownId::new(town), purses, stores, savings }
        })
        .collect()
}

fn by_town<I, T>(rows: impl Iterator<Item = (Option<TownId>, I, T)>, towns: usize) -> Vec<Vec<(I, T)>> {
    let mut out: Vec<Vec<(I, T)>> = (0..towns).map(|_| Vec::new()).collect();
    for (town, id, row) in rows {
        if let Some(here) = town.and_then(|t| out.get_mut(t.index())) {
            here.push((id, row));
        }
    }
    out
}

/// Savings books of people whose bank keeps its till in their own town.
fn savings_by_town<'a>(deals: &'a mut Table<DealId, Deal>, purses: &Table<PurseId, Purse>, savings: &[DealId], towns: usize) -> Vec<Vec<(PurseId, &'a mut Deal)>> {
    if savings.is_empty() {
        return Vec::new();
    }
    let found: Vec<Vec<(Option<TownId>, PurseId, &'a mut Deal)>> = deals
        .rows_mut()
        .par_chunks_mut(PIECE)
        .enumerate()
        .map(|(piece, mut rows)| {
            let mut at = piece * PIECE;
            let from = savings.partition_point(|d| d.index() < at);
            let to = savings.partition_point(|d| d.index() < at + rows.len());
            let mut here = Vec::with_capacity(to - from);
            for id in &savings[from..to] {
                // Cuts the row out of the piece, so that it can be lent by itself.
                let all = std::mem::take(&mut rows);
                let Some((deal, after)) = all[id.index() - at..].split_first_mut() else { break };
                rows = after;
                at = id.index() + 1;
                let (bank, saver) = (&purses[deal.from_purse], &purses[deal.to_purse]);
                let together = bank.home == saver.home && !bank.closed && !saver.closed;
                if together && !matches!(saver.owner, Party::Bank(_)) {
                    here.push((Some(bank.home), deal.to_purse, deal));
                }
            }
            here
        })
        .collect();
    by_town(found.into_iter().flatten(), towns)
}

fn purse_at(desk: &Desk, id: PurseId) -> Option<usize> { desk.purses.binary_search_by_key(&id, |p| p.0).ok() }
fn store_at(desk: &Desk, id: StoreId) -> Option<usize> { desk.stores.binary_search_by_key(&id, |s| s.0).ok() }

fn savings_of(desk: &Desk, id: PurseId) -> std::ops::Range<usize> {
    let from = desk.savings.partition_point(|s| s.0 < id);
    let many = desk.savings[from..].iter().take_while(|s| s.0 == id).count();
    from..from + many
}

pub(crate) fn coin(desk: &Desk, id: PurseId) -> Coin {
    let Some(at) = purse_at(desk, id) else { return Coin::NONE };
    let drawn: i64 = desk.savings[savings_of(desk, id)]
        .iter()
        .map(|(_, book)| match book.terms {
            Terms::Savings { owed } => owed.0.min(purse_at(desk, book.from_purse).map_or(0, |bank| desk.purses[bank].1.coin.0)),
            _ => 0,
        })
        .sum();
    Coin(desk.purses[at].1.coin.0 + drawn)
}

pub(crate) fn has(desk: &Desk, id: StoreId, good: GoodId) -> Amount {
    store_at(desk, id).map_or(Amount::NONE, |at| stock::has(&desk.stores[at].1.goods, good))
}

pub(crate) fn pay(desk: &mut Desk, from: PurseId, to: PurseId, most: Coin) -> Coin {
    let (Some(payer), Some(paid)) = (purse_at(desk, from), purse_at(desk, to)) else { return Coin::NONE };
    if most.0 <= 0 {
        return Coin::NONE;
    }
    let mut short = most.0 - desk.purses[payer].1.coin.0;
    if short > 0 {
        for at in savings_of(desk, from) {
            let Some(bank) = purse_at(desk, desk.savings[at].1.from_purse) else { continue };
            let Terms::Savings { owed } = &mut desk.savings[at].1.terms else { continue };
            let coin = short.min(owed.0).min(desk.purses[bank].1.coin.0);
            if coin <= 0 {
                continue;
            }
            owed.0 -= coin;
            // They wait for no more than is still theirs, as in `act::owe`.
            let left = *owed;
            let book = &mut desk.savings[at].1;
            book.behind = book.behind.min(left);
            desk.purses[bank].1.coin.0 -= coin;
            desk.purses[payer].1.coin.0 += coin;
            short -= coin;
            if short == 0 {
                break;
            }
        }
    }
    let coin = most.min(desk.purses[payer].1.coin);
    desk.purses[payer].1.coin -= coin;
    desk.purses[paid].1.coin += coin;
    coin
}

pub(crate) fn shift(desk: &mut Desk, from: StoreId, to: StoreId, good: GoodId, most: Amount) -> Amount {
    let (Some(from), Some(to)) = (store_at(desk, from), store_at(desk, to)) else { return Amount::NONE };
    let moved = stock::take(&mut desk.stores[from].1.goods, good, most);
    stock::put(&mut desk.stores[to].1.goods, good, moved);
    moved
}
