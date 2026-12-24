//! What lies in a store: a short list of goods in the order of their ids, and what spoils
//! of it in a day.

use crate::{Books, Store};
use base::*;
use facts::Catalogue;
use rayon::prelude::*;

/// Stores looked over by one thread at a time.
const PIECE: usize = 2048;

pub(crate) fn has(goods: &[(GoodId, Amount)], good: GoodId) -> Amount {
    goods.binary_search_by_key(&good, |g| g.0).map(|at| goods[at].1).unwrap_or(Amount::NONE)
}

pub(crate) fn put(goods: &mut Vec<(GoodId, Amount)>, good: GoodId, amount: Amount) {
    if amount.0 <= 0 {
        return;
    }
    match goods.binary_search_by_key(&good, |g| g.0) {
        Ok(at) => goods[at].1 += amount,
        Err(at) => goods.insert(at, (good, amount)),
    }
}

/// Takes as much of `most` as there is, and says how much that was.
pub(crate) fn take(goods: &mut Vec<(GoodId, Amount)>, good: GoodId, most: Amount) -> Amount {
    if most.0 <= 0 {
        return Amount::NONE;
    }
    let Ok(at) = goods.binary_search_by_key(&good, |g| g.0) else { return Amount::NONE };
    let taken = most.min(goods[at].1);
    goods[at].1 -= taken;
    if goods[at].1.0 <= 0 {
        goods.remove(at);
    }
    taken
}

/// A day's spoiling. What is lost is rounded up to the next grain, so that the last crumb
/// goes as well and no shelf fills with dust.
pub(crate) fn spoil(books: &mut Books, all: &Catalogue) {
    let rates: Vec<f64> = all.goods.rows().iter().map(|g| g.spoils_a_day.clamp(0.0, 1.0)).map(|x| if within_days(x) { 0.0 } else { x }).collect();
    lose(books, &rates, &|_, good, there| (there as f64, rates[good.index()]));
}

/// A week's worth of what goes bad within days, in the towns where it met today.
pub(crate) fn sour(books: &mut Books, all: &Catalogue, met: &(dyn Fn(TownId, GoodId) -> bool + Sync), bought: &[(Party, TownId, GoodId, Amount)]) {
    let rates: Vec<f64> = all.goods.rows().iter().map(|g| g.spoils_a_day.clamp(0.0, 1.0)).map(|x| if within_days(x) { 1.0 - maths::pow(1.0 - x, 7.0) } else { 0.0 }).collect();
    let new = |s: &Store, good: GoodId| {
        let from = bought.partition_point(|b| (b.0, b.1, b.2) < (s.owner, s.town, good));
        bought[from..].iter().take_while(|b| (b.0, b.1, b.2) == (s.owner, s.town, good)).map(|b| b.3.0).sum::<i64>()
    };
    lose(books, &rates, &|s, good, there| if met(s.town, good) { ((there - new(s, good)).max(0) as f64, rates[good.index()]) } else { (0.0, 0.0) });
}

fn within_days(a_day: f64) -> bool { a_day > crate::FRESH[0] && a_day <= crate::FRESH[1] }

/// Of every good that has a rate, so much is lost of what `old` says there is of it.
fn lose(books: &mut Books, rates: &[f64], old: &(dyn Fn(&Store, GoodId, i64) -> (f64, f64) + Sync)) {
    if rates.is_empty() {
        return;
    }
    let lost: Vec<i64> = books
        .stores
        .rows_mut()
        .par_chunks_mut(PIECE)
        .fold(
            || vec![0i64; rates.len()],
            |mut lost, stores| {
                for store in stores.iter_mut().filter(|s| !s.goods.is_empty()) {
                    let mut emptied = false;
                    for n in 0..store.goods.len() {
                        let (good, there) = store.goods[n];
                        if rates.get(good.index()).copied().unwrap_or(0.0) <= 0.0 { continue; }
                        let (of, rate) = old(store, good, there.0);
                        let gone = round_up(of * rate).min(there.0);
                        store.goods[n].1.0 -= gone;
                        lost[good.index()] += gone;
                        emptied |= store.goods[n].1.0 <= 0;
                    }
                    if emptied {
                        store.goods.retain(|g| g.1.0 > 0);
                    }
                }
                lost
            },
        )
        // Whole numbers add up to the same in any order.
        .reduce(|| vec![0i64; rates.len()], |mut a, b| {
            for (a, b) in a.iter_mut().zip(b) {
                *a += b;
            }
            a
        });
    books.tally.goods.grow_to(rates.len(), crate::Through::default());
    for (through, lost) in books.tally.goods.rows_mut().iter_mut().zip(lost) {
        through.went.0 += lost;
    }
}

/// Rounded up, for numbers that are not below nought. A cast cuts off alike everywhere.
fn round_up(x: f64) -> i64 {
    let whole = x as i64;
    if (whole as f64) < x { whole + 1 } else { whole }
}
