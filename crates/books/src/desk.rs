//! Parting the books by town, so that all towns can hold their markets at once.
//!
//! A desk has the purses, the stores and the savings books of one town and nobody else
//! has them while it stands. When all desks are gone the books are whole again; there is
//! nothing to hand back.

use crate::notes::pass;
use crate::{Books, Deal, Desk, Paper, Purse, Terms, stock};
use base::*;
use rayon::prelude::*;
use std::sync::Arc;

/// Promises looked through by one thread at a time.
const PIECE: usize = 16_384;

pub(crate) fn desks(b: &mut Books, towns: usize) -> Vec<Desk<'_>> {
    let Books { purses, stores, deals, paper, index, .. } = b;
    let mut books = savings_by_town(deals, purses, paper, &index.savings, towns);
    let mut passes: Vec<Vec<BankId>> = vec![Vec::new(); towns];
    for (bank, p) in paper.iter() {
        for town in &p.passes {
            if let Some(here) = passes.get_mut(town.index()) { here.push(bank); }
        }
    }
    let homes: Vec<Option<TownId>> = paper.rows().iter().map(|p| p.till.and_then(|t| purses.get(t)).map(|p| p.home)).collect();
    let mut papers = by_town(paper.iter_mut().map(|(id, p)| (homes[id.index()], id, p)), towns);
    let (of_purses, of_stores) = (purses.len(), stores.len());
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
    let (purse_at, store_at) = rayon::join(|| places(&purses, of_purses, PurseId::index), || places(&stores, of_stores, StoreId::index));
    purses
        .into_iter()
        .zip(stores)
        .enumerate()
        .map(|(town, (purses, stores))| {
            let mut savings = books.get_mut(town).map(std::mem::take).unwrap_or_default();
            savings.sort_by_key(|s| s.0);
            Desk { town: TownId::new(town), purses, stores, savings, paper: std::mem::take(&mut papers[town]), passes: std::mem::take(&mut passes[town]), purse_at: purse_at.clone(), store_at: store_at.clone() }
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

/// At which place in the list of its town each one stands. A market looks into some hundred thousand purses a day, and to halve a list of
/// ten thousand each time was a fifth of its work.
fn places<I: Copy, T>(by_town: &[Vec<(I, T)>], all: usize, index: impl Fn(I) -> usize) -> Arc<Vec<u32>> {
    let mut at = vec![u32::MAX; all];
    for (n, (id, _)) in by_town.iter().flat_map(|here| here.iter().enumerate()) { at[index(*id)] = n as u32; }
    Arc::new(at)
}

/// Savings books of people whose bank keeps its till in their own town.
fn savings_by_town<'a>(deals: &'a mut Table<DealId, Deal>, purses: &Table<PurseId, Purse>, paper: &Table<BankId, Paper>, savings: &[DealId], towns: usize) -> Vec<Vec<(PurseId, &'a mut Deal)>> {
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
                let shut = if let Party::Bank(b) = bank.owner { paper.get(b).is_some_and(|p| p.shut) } else { false };
                let together = bank.home == saver.home && !bank.closed && !saver.closed && !shut;
                if together && !matches!(saver.owner, Party::Bank(_)) {
                    here.push((Some(bank.home), deal.to_purse, deal));
                }
            }
            here
        })
        .collect();
    by_town(found.into_iter().flatten(), towns)
}

// Of another town there may be another at that place.
fn purse_at(desk: &Desk, id: PurseId) -> Option<usize> { desk.purse_at.get(id.index()).map(|at| *at as usize).filter(|at| desk.purses.get(*at).is_some_and(|p| p.0 == id)) }
fn store_at(desk: &Desk, id: StoreId) -> Option<usize> { desk.store_at.get(id.index()).map(|at| *at as usize).filter(|at| desk.stores.get(*at).is_some_and(|s| s.0 == id)) }

fn savings_of(desk: &Desk, id: PurseId) -> std::ops::Range<usize> {
    let from = desk.savings.partition_point(|s| s.0 < id);
    let many = desk.savings[from..].iter().take_while(|s| s.0 == id).count();
    from..from + many
}

/// Where the notes of the bank stand whose till this is.
fn paper_at(desk: &Desk, at: usize) -> Option<usize> {
    let (id, purse) = &desk.purses[at];
    let Party::Bank(bank) = purse.owner else { return None };
    desk.paper.binary_search_by_key(&bank, |p| p.0).ok().filter(|n| desk.paper[*n].1.till == Some(*id))
}

/// What lies in a purse, and what its bank may still write.
fn means(desk: &Desk, at: usize) -> i64 { desk.purses[at].1.coin.0 + paper_at(desk, at).map_or(0, |n| desk.paper[n].1.room()) }

/// As `notes::hand`, among the purses of one town.
fn hand(desk: &mut Desk, from: usize, to: usize, coin: i64) {
    if coin <= 0 || from == to { return; }
    let own = paper_at(desk, from);
    let may = own.map(|n| (desk.paper[n].0, desk.paper[n].1.room()));
    let Desk { purses, paper, passes, .. } = desk;
    let (low, high) = purses.split_at_mut(from.max(to));
    let (one, two) = (&mut *low[from.min(to)].1, &mut *high[0].1);
    let (payer, paid) = if from < to { (one, two) } else { (two, one) };
    let (written, home) = pass(payer, paid, coin, |bank| passes.contains(&bank), may);
    if let Some(n) = own { paper[n].1.out.0 += written; }
    if home > 0
        && let Party::Bank(bank) = paid.owner
        && let Ok(n) = paper.binary_search_by_key(&bank, |p| p.0)
    {
        paper[n].1.out.0 -= home;
    }
}

pub(crate) fn coin(desk: &Desk, id: PurseId) -> Coin {
    let Some(at) = purse_at(desk, id) else { return Coin::NONE };
    let drawn: i64 = desk.savings[savings_of(desk, id)]
        .iter()
        .map(|(_, book)| match book.terms {
            Terms::Savings { owed } => owed.0.min(purse_at(desk, book.from_purse).map_or(0, |bank| means(desk, bank))),
            _ => 0,
        })
        .sum();
    Coin(means(desk, at) + drawn)
}

pub(crate) fn has(desk: &Desk, id: StoreId, good: GoodId) -> Amount {
    store_at(desk, id).map_or(Amount::NONE, |at| stock::has(&desk.stores[at].1.goods, good))
}

pub(crate) fn pay(desk: &mut Desk, from: PurseId, to: PurseId, most: Coin) -> Coin {
    let (Some(payer), Some(paid)) = (purse_at(desk, from), purse_at(desk, to)) else { return Coin::NONE };
    if most.0 <= 0 {
        return Coin::NONE;
    }
    let mut short = most.0 - means(desk, payer);
    if short > 0 {
        for at in savings_of(desk, from) {
            let Some(bank) = purse_at(desk, desk.savings[at].1.from_purse) else { continue };
            let has = means(desk, bank);
            let Terms::Savings { owed } = &mut desk.savings[at].1.terms else { continue };
            let coin = short.min(owed.0).min(has);
            if coin <= 0 {
                continue;
            }
            owed.0 -= coin;
            // They wait for no more than is still theirs, as in `act::owe`.
            let left = *owed;
            let book = &mut desk.savings[at].1;
            book.behind = book.behind.min(left);
            hand(desk, bank, payer, coin);
            short -= coin;
            if short == 0 {
                break;
            }
        }
    }
    let coin = most.min(Coin(means(desk, payer)));
    hand(desk, payer, paid, coin.0);
    coin
}

pub(crate) fn shift(desk: &mut Desk, from: StoreId, to: StoreId, good: GoodId, most: Amount) -> Amount {
    let (Some(from), Some(to)) = (store_at(desk, from), store_at(desk, to)) else { return Amount::NONE };
    let moved = stock::take(&mut desk.stores[from].1.goods, good, most);
    stock::put(&mut desk.stores[to].1.goods, good, moved);
    moved
}
