//! What lies in a store: a short list of goods in the order of their ids, and what spoils
//! of it in a day.

use crate::Books;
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
pub(crate) fn spoil(books: &mut Books, all: &Catalogue, met: &(dyn Fn(TownId, GoodId) -> bool + Sync)) {
    // And whether that is what a week takes, on the day after the market ([`Books::spoil`]).
    let rates: Vec<(f64, bool)> = all
        .goods
        .rows()
        .iter()
        .map(|g| g.spoils_a_day.clamp(0.0, 1.0))
        .map(|x| if x > crate::FRESH[0] && x <= crate::FRESH[1] { (1.0 - maths::pow(1.0 - x, 7.0), true) } else { (x, false) })
        .collect();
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
                    let (mut emptied, town) = (false, store.town);
                    for (good, amount) in &mut store.goods {
                        let (rate, by_the_week) = rates.get(good.index()).copied().unwrap_or_default();
                        if rate <= 0.0 || by_the_week && !met(town, *good) {
                            continue;
                        }
                        let gone = round_up(amount.0 as f64 * rate).min(amount.0);
                        amount.0 -= gone;
                        lost[good.index()] += gone;
                        emptied |= amount.0 <= 0;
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
