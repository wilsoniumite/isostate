//! What people gave up when it grew dear, and what they took in its place.
//!
//! For one want of a town the record has what was used of every good that serves it, and what each
//! cost. The last twelve months are set beside those before them, and before those, as far back as
//! there are months: a good that lost a good part of its place while its price rose beside the
//! others', and the one that won most of what it lost. What a town as a whole turned to is known; who
//! turned first is not written down.

use crate::{At, Figure, Record, Sight, ask};
use base::*;
use facts::Ware;

/// A good given up for another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaveUp {
    pub want: WantId,
    pub less: GoodId,
    /// The last day of the month from which on less than the middle between then and now was used.
    pub since: Day,
    /// What it cost in the year before and costs in the last, and how much of it is used a year.
    pub price: [f32; 2],
    pub used: [f32; 2],
    /// What came in its place, with how much of that. None where nothing did: they go without.
    pub more: Option<(GoodId, [f32; 2])>,
}

/// So much of a want that it met has to have gone, and its price to have risen so many times.
const LOST: f32 = 0.05;
const DEARER: f32 = 1.15;
const YEAR: usize = 12;

pub(crate) fn turned(r: &Record, s: &Sight, town: TownId, want: WantId) -> Option<GaveUp> {
    let pages = ask::pages(r);
    if pages.len() < 2 * YEAR || pages[pages.len() - 2 * YEAR].year { return None; }
    let (now, before) = (pages.len() - YEAR..pages.len(), pages.len() - 2 * YEAR..pages.len() - YEAR);
    struct One { good: GoodId, used: [f32; 2], price: [f32; 2], met: [f32; 2], line: Vec<f32> }
    let mut all: Vec<One> = Vec::new();
    for good in s.facts.find.serves.get(want).into_iter().flatten() {
        let gives = s.facts.goods.get(*good)?.serves.iter().find(|x| x.0 == want).map_or(0.0, |x| x.1) as f32;
        let ware = s.facts.ware(Ware::Good(*good));
        let line = |key: &str| Figure::of(key, At::TownWare(town, ware)).map(|f| r.line(f).into_iter().map(|p| p.1.unwrap_or(f32::NAN)).collect::<Vec<f32>>());
        let (Some(used), Some(price)) = (line("used"), line("price")) else { continue };
        let mean = |v: &[f32]| { let (sum, n) = v.iter().filter(|x| !x.is_nan()).fold((0.0, 0), |a, x| (a.0 + x, a.1 + 1)); if n > 0 { sum / n as f32 } else { f32::NAN } };
        let two = |v: &[f32]| [mean(&v[before.clone()]), mean(&v[now.clone()])];
        let of_use = two(&used).map(|x| if x.is_nan() { 0.0 } else { x });
        all.push(One { good: *good, used: of_use, price: two(&price), met: of_use.map(|x| x * gives), line: used });
    }
    let whole = all.iter().map(|x| x.met[0]).sum::<f32>();
    if whole <= 0.0 { return None; }
    let less = all
        .iter()
        .filter(|x| (x.met[0] - x.met[1]) / whole >= LOST && x.price[0] > 0.0 && x.price[1] / x.price[0] >= DEARER)
        .max_by(|a, b| (a.met[0] - a.met[1]).total_cmp(&(b.met[0] - b.met[1])))?;
    let more = all.iter().filter(|x| x.good != less.good && x.met[1] - x.met[0] >= 0.2 * (less.met[0] - less.met[1])).max_by(|a, b| (a.met[1] - a.met[0]).total_cmp(&(b.met[1] - b.met[0])));
    let half = (less.used[0] + less.used[1]) / 2.0;
    // From the end backward: the last month in which still more than half way between was used.
    let since = (before.start..now.end).rev().find(|i| less.line.get(*i).is_some_and(|v| *v > half)).map_or(before.end - 1, |i| i + 1).min(now.end - 1);
    Some(GaveUp { want, less: less.good, since: pages[since].day, price: less.price, used: less.used, more: more.map(|m| (m.good, m.used)) })
}
