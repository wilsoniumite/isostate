//! What a living costs, and what all that is made costs, beside the first day: the two figures for which one day is not
//! enough.
//!
//! A price level holds one list of things at the prices of today against the same list at those of another day. No list
//! lasts for three hundred years: in 1750 it is bread and tallow, and in 1950 nobody buys tallow. So each year is held against
//! the year before and stands on the level which that had, as the offices of statistics do it (the "annual overlap":
//! Eurostat, Handbook on Prices and Volume Measures in National Accounts, 2016).
//!
//! There are always two lists, what was bought then and what is bought now, and both are asked: in a dear year people buy
//! something else, so by the old list everything seems to rise and by the new one little does. Linked for a hundred
//! years either of them would run away. The middle between them does not (Irving Fisher, The Making of Index Numbers, 1922).
//!
//! * What families buy is told month by month, against the mean prices of the year before. The old list is that of the same
//!   month, so that nobody asks in January what cherries cost. But no year stands on its months: when it is over, all twelve of them together
//!   are held against all twelve of the year before, coin over pieces on both sides ([`close`]). Whoever takes the mean of the twelve levels takes that
//!   of twelve prices, each month counting alike, and holds it against what was paid, which leans to the weeks in which a thing was cheap. That lies
//!   some hundredths higher every year, and the next year stands on it: in a hundred years the level had grown fivefold by it alone.
//! * Their rooms are among it as the bread is: those that they have from somebody else on a lease, at what they pay for them. Counted at what
//!   a room is let for today, all rooms of a country hung on the three that somebody moved into, and in one town of a hundred people that was 677 pounds a month.
//! * What is made is told for the last twelve months together that are over, since a year has one harvest.

use crate::gather::Figures;
use crate::{At, Figure, MeasureId, Page, Record, Sight, ask};
use base::*;

/// The level of the first month, and for what is made of the first year.
const FIRST: f64 = 100.0;
/// Rents are told by the month, and what is bought by the year.

/// One figure for every ware in the whole region, nought where there is none, and behind them one for the rooms that people live in.
type Wares = Vec<f64>;

struct Lists { many: usize }

impl Lists {
    fn on(&self, r: &Record, page: &Page, key: &str) -> Wares {
        let mut out = vec![0.0; self.many + 1];
        let Some(id) = MeasureId::of(key) else { return out };
        for (at, v) in ask::every(r, page, id, At::Region) { if let At::Ware(w) = at && let Some(to) = out.get_mut(w.index()) { *to = v as f64; } }
        out
    }
    fn now(&self, all: &[Figures], key: &str) -> Wares {
        let mut out: Wares = MeasureId::of(key).map(|id| &all[id.0 as usize]).map_or(Vec::new(), |f| if f.whole.is_empty() { &f.places } else { &f.whole }.iter().map(|v| if v.is_finite() { *v as f64 } else { 0.0 }).collect());
        out.resize(self.many + 1, 0.0);
        out
    }
    /// How much families buy of each ware in a year, and what they pay for one.
    fn bought(&self, wares: impl Fn(&str) -> Wares, one: impl Fn(&str) -> Option<f64>, price: &str) -> [Wares; 2] {
        let mut many = wares("bought_many");
        let mut each = wares(price);
        if price != "price" { for (p, q) in each.iter_mut().zip(&many) { *p = if *q > 0.0 { *p / *q } else { 0.0 }; } }
        many[self.many] = one("rooms_let").unwrap_or(0.0) * rate::MONTHS_IN_YEAR;
        each[self.many] = one("rent_paid").unwrap_or(0.0);
        [many, each]
    }
}

/// By how much one lot of prices lies above another, by the middle of two lists. Where a thing has no price on either side it is left out.
fn between(then: &Wares, now: &Wares, lists: [&Wares; 2]) -> Option<f64> {
    let mut sums = [[0.0f64; 2]; 2];
    for (w, (was, is)) in then.iter().zip(now).enumerate().filter(|(_, (was, is))| **was != 0.0 && **is != 0.0) {
        for (sum, list) in sums.iter_mut().zip(lists) { sum[0] += list[w] * was; sum[1] += list[w] * is; }
    }
    sums.iter().flatten().all(|s| *s > 0.0).then(|| (sums[0][1] / sums[0][0] * sums[1][1] / sums[1][0]).sqrt())
}

/// Fills in both levels, for the page of a day whose other figures are there already. The page is not among those of the record yet.
pub(crate) fn fill(r: &Record, s: &Sight, all: &mut [Figures]) {
    let (Some(living), Some(making)) = (MeasureId::of("price_level"), MeasureId::of("deflator")) else { return };
    let lists = Lists { many: s.facts.wares.len() };
    let on = |p: &Page, measure| Some(ask::on_page(r, Figure { measure, at: At::Region }, p) as f64).filter(|v| v.is_finite() && *v > 0.0);
    let one_on = |p: &Page, key: &str| MeasureId::of(key).and_then(|id| on(p, id));
    let one_now = |all: &[Figures], key: &str| MeasureId::of(key).and_then(|id| all[id.0 as usize].whole.first().copied()).filter(|v| v.is_finite()).map(f64::from);
    let last_year = r.years.iter().rev().find(|p| p.day.year() < s.day.year());

    // ------------------------------------------------------------ what families buy
    let [buy, cost] = lists.bought(|k| lists.now(all, k), |k| one_now(all, k), "price");
    let is = if let Some(year) = last_year {
        let [of_year, was] = lists.bought(|k| lists.on(r, year, k), |k| one_on(year, k), "bought_by_people");
        let month = r.months.iter().find(|p| p.day.year() == year.day.year() && p.day.date().month == s.day.date().month);
        let bought = month.map_or(of_year, |p| lists.bought(|k| lists.on(r, p, k), |k| one_on(p, k), "price")[0].clone());
        on(year, living).zip(between(&was, &cost, [&bought, &buy])).map(|(level, by)| level * by)
    } else if let Some(month) = r.months.first() {
        // In the first year against its first month. From month to month every whim of a market would stay in the level for good.
        let [bought, was] = lists.bought(|k| lists.on(r, month, k), |k| one_on(month, k), "price");
        on(month, living).zip(between(&was, &cost, [&bought, &buy])).map(|(level, by)| level * by)
    } else { Some(FIRST) };
    let towns = by_town(s, all, &buy, &cost);
    let to = &mut all[living.0 as usize];
    for (place, beside) in to.places.iter_mut().zip(towns) { *place = is.zip(beside).map_or(f32::NAN, |(is, beside)| (is * beside) as f32); }
    to.whole = vec![is.map_or(f32::NAN, |v| v as f32)];

    // ------------------------------------------------------------ what is made
    let is = match last_year {
        None => Some(FIRST),
        Some(year) => {
            let over = s.day.is_month_end();
            let [mut made, mut adds] = ["made", "adds"].map(|key| if over { lists.now(all, key) } else { vec![0.0; lists.many + 1] });
            for p in r.months.iter().rev().take(rate::MONTHS_IN_YEAR as usize - usize::from(over)) {
                for (sum, key) in [(&mut made, "made"), (&mut adds, "adds")] { for (to, v) in sum.iter_mut().zip(lists.on(r, p, key)) { *to += v; } }
            }
            let (made_then, adds_then) = (lists.on(r, year, "made"), lists.on(r, year, "adds"));
            let each = |adds: &Wares, made: &Wares| -> Wares { adds.iter().zip(made).map(|(a, m)| if *m > 0.0 { a / m } else { 0.0 }).collect() };
            on(year, making).zip(between(&each(&adds_then, &made_then), &each(&adds, &made), [&made_then, &made])).map(|(level, by)| level * by)
        }
    };
    if let (Some(v), Some(place)) = (is, all[making.0 as usize].places.first_mut()) { *place = v as f32; }
}

/// The level of a year that is over, by all that was bought in it, and how many times the mean of its months that is: they stand as they were told, and
/// each town as far above the country as in the mean of them. None for the first year, which the months tell by themselves.
pub(crate) fn close(r: &Record, year: &Page, wares: usize) -> Option<f64> {
    let living = MeasureId::of("price_level")?;
    let on = |p: &Page, key: &str| Figure::of(key, At::Region).map(|f| ask::on_page(r, f, p) as f64).filter(|v| v.is_finite() && *v > 0.0);
    let before = r.years.iter().rev().find(|p| p.day.year() < year.day.year())?;
    let lists = Lists { many: wares };
    let [then, now] = [before, year].map(|p| lists.bought(|k| lists.on(r, p, k), |k| on(p, k), "bought_by_people"));
    let level = on(before, living.measure().key)? * between(&then[1], &now[1], [&then[0], &now[0]])?;
    Some(level / on(year, living.measure().key)?)
}

/// A month long gone by that is lived again. The months round it are no longer written down, and it has the levels of its year.
pub(crate) fn of_its_year(r: &Record, s: &Sight, all: &mut [Figures]) {
    let Some(year) = r.years.iter().find(|p| p.day.year() == s.day.year()) else { return fill(r, s, all) };
    for id in ["price_level", "deflator"].into_iter().filter_map(MeasureId::of) {
        let of = |at| ask::on_page(r, Figure { measure: id, at }, year);
        let towns = id.measure().over == crate::Over::Towns;
        let to = &mut all[id.0 as usize];
        for (t, place) in to.places.iter_mut().enumerate() { *place = of(if towns { At::Town(TownId::new(t)) } else { At::Region }); }
        if towns { to.whole = vec![of(At::Region)]; }
    }
}

/// What families buy now costs in each town beside the country. What nobody sells there is taken at the country's price: whoever wants
/// it has it brought.
fn by_town(s: &Sight, all: &[Figures], buy: &Wares, cost: &Wares) -> Vec<Option<f64>> {
    let towns = s.board.towns.len();
    let of = |key: &str| MeasureId::of(key).map(|id| &all[id.0 as usize].places[..]).unwrap_or_default();
    let (here, rents) = (of("price"), of("rent_paid"));
    let rooms = buy.len() - 1;
    let mut sums = vec![0.0; towns];
    let mut whole = 0.0;
    for (w, (q, usual)) in buy.iter().zip(cost).enumerate().filter(|(_, (q, p))| **q > 0.0 && **p > 0.0) {
        whole += q * usual;
        for (t, sum) in sums.iter_mut().enumerate() {
            let own = if w == rooms { rents.get(t) } else { here.get(w * towns + t) };
            *sum += q * own.copied().filter(|v| v.is_finite()).map_or(*usual, f64::from);
        }
    }
    sums.into_iter().enumerate().map(|(t, sum)| (whole > 0.0 && s.board.towns[TownId::new(t)].gone.is_none()).then_some(sum / whole)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A country in which nothing gets dearer for a hundred years: each month every price is up to three times or a third of what it
    /// usually is, and people buy more of what is cheap. Told year by year the
    /// level has to come to where the last year stands when it is held against the first.
    #[test]
    fn a_century_of_whims_leaves_no_trace() {
        const GOODS: usize = 40;
        let whim = |n: usize| ((n * 7919 % 1009) as f64 / 1009.0 - 0.5) * 2.0;
        let year = |y: usize| -> [Wares; 2] {
            let (mut coin, mut many) = (vec![0.0; GOODS], vec![0.0; GOODS]);
            for m in 0..12 {
                for g in 0..GOODS {
                    let price = (g + 1) as f64 * maths::exp(maths::ln(3.0) * whim(y * 12 * GOODS + m * GOODS + g + 1));
                    let bought = 100.0 / price;
                    (coin[g], many[g]) = (coin[g] + price * bought, many[g] + bought);
                }
            }
            let each = coin.iter().zip(&many).map(|(c, n)| c / n).collect();
            [many, each]
        };
        let first = year(0);
        let (mut level, mut last) = (FIRST, first.clone());
        for y in 1..100 {
            let now = year(y);
            level *= between(&last[1], &now[1], [&last[0], &now[0]]).unwrap();
            last = now;
        }
        let straight = between(&first[1], &last[1], [&first[0], &last[0]]).unwrap();
        // By the mean of twelve monthly levels it was a hundred thousand times as high.
        assert!((level / FIRST / straight - 1.0).abs() < 0.25, "{level} and {straight}");
    }
}
