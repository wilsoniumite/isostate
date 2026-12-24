//! Does everything add up? Purse by purse and good by good, at the end of a month.
//!
//! The sum of all coin is not enough: a purse below nothing hides behind one above it. An
//! earlier version of this game was right in the sum every month while works spent coin
//! that nobody had (design page 20).

use crate::act::owed;
use crate::{Books, Fault, Terms};
use base::*;
use facts::Catalogue;
use rayon::prelude::*;

/// No more than so many faults of one kind are told. After that they say nothing new.
const TOLD: usize = 20;

fn fault(what: &str, who: Option<Party>, good: Option<GoodId>, by: i64) -> Fault {
    Fault { what: format!("books.fault.{what}"), who, good, by }
}

pub(crate) fn check(b: &Books, all: &Catalogue) -> Vec<Fault> {
    let mut out = Vec::new();
    let mut tell = |faults: Vec<Fault>| out.extend(faults.into_iter().take(TOLD));

    let mut faults = Vec::new();
    let mut coin = 0i64;
    let mut paper = vec![0i64; b.paper.len()];
    for (_, p) in b.purses.iter() {
        coin += p.metal().0;
        if p.metal().0 < 0 { faults.push(fault("paper_without_a_purse", Some(p.owner), None, p.metal().0)); }
        for (bank, much) in &p.paper {
            if much.0 <= 0 || p.owner == Party::Bank(*bank) { faults.push(fault("paper_out_of_place", Some(p.owner), None, much.0)); }
            match paper.get_mut(bank.index()) {
                Some(sum) => *sum += much.0,
                None => faults.push(fault("paper_of_nobody", Some(p.owner), None, much.0)),
            }
        }
        if p.coin.0 < 0 { faults.push(fault("purse_below_nought", Some(p.owner), None, p.coin.0)); }
        if p.closed && p.coin.0 != 0 { faults.push(fault("coin_in_closed_purse", Some(p.owner), None, p.coin.0)); }
    }
    // What people have of a bank's paper is what the bank says that it owes them for it.
    for ((id, p), there) in b.paper.iter().zip(&paper) {
        if p.out.0 != *there { faults.push(fault("paper_does_not_add_up", Some(Party::Bank(id)), None, *there - p.out.0)); }
        if p.shut && p.out.0 != 0 { faults.push(fault("paper_of_a_shut_bank", Some(Party::Bank(id)), None, p.out.0)); }
    }
    tell(faults);
    let should = b.tally.coin_at_start + b.tally.coin_added;
    if coin != should.0 { tell(vec![fault("coin_out_of_nowhere", None, None, coin - should.0)]); }

    tell(stores(b, all));
    tell(deals(b));
    out
}

fn stores(b: &Books, all: &Catalogue) -> Vec<Fault> {
    let kinds = all.goods.len().max(b.tally.goods.len());
    let (there, mut faults) = b
        .stores
        .rows()
        .par_chunks(4096)
        .map(|stores| {
            let mut there = vec![0i64; kinds];
            let mut faults = Vec::new();
            for s in stores {
                if s.closed && !s.goods.is_empty() { faults.push(fault("goods_in_closed_store", Some(s.owner), s.goods.first().map(|g| g.0), 0)); }
                if !s.goods.is_sorted_by(|x, y| x.0 < y.0) { faults.push(fault("store_out_of_order", Some(s.owner), None, 0)); }
                for (good, amount) in &s.goods {
                    if amount.0 <= 0 { faults.push(fault("store_below_nought", Some(s.owner), Some(*good), amount.0)); }
                    match there.get_mut(good.index()) {
                        Some(sum) => *sum += amount.0,
                        None => faults.push(fault("unknown_good", Some(s.owner), Some(*good), amount.0)),
                    }
                }
            }
            (there, faults)
        })
        // Pieces are joined from left to right, so the list of faults is always the same.
        .reduce(|| (vec![0i64; kinds], Vec::new()), |(mut a, mut x), (c, y)| {
            for (a, c) in a.iter_mut().zip(c) { *a += c; }
            x.extend(y);
            (a, x)
        });
    for (good, t) in b.tally.goods.iter() {
        let should = t.at_start + t.came - t.went;
        let is = there[good.index()];
        if is != should.0 { faults.push(fault("goods_out_of_nowhere", None, Some(good), is - should.0)); }
    }
    faults
}

fn deals(b: &Books) -> Vec<Fault> {
    b.deals
        .rows()
        .par_iter()
        .with_min_len(4096)
        .filter(|d| d.ended.is_none())
        .flat_map_iter(|d| {
            let mut faults = Vec::new();
            for purse in [d.from_purse, d.to_purse] {
                if b.purses.get(purse).is_none_or(|p| p.closed) { faults.push(fault("promise_on_closed_purse", Some(d.from), None, 0)); }
            }
            let owes = owed(d);
            if owes < 0 || d.behind.0 < 0 { faults.push(fault("debt_below_nought", Some(d.from), None, owes.min(d.behind.0))); }
            if matches!(d.terms, Terms::Loan { .. } | Terms::Savings { .. } | Terms::Trust { .. }) && d.behind.0 > owes {
                faults.push(fault("behind_with_more_than_owed", Some(d.from), None, d.behind.0 - owes));
            }
            faults
        })
        .collect()
}
