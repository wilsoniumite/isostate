//! What each good usually costs, in the pounds of the first year: the price in the middle of all its years, once the
//! rise of all prices together is taken out of each.
//!
//! By this, times how much of it there is, goods are held against one another. A price of the day will not do: in 1826 a
//! horse cost six hundred thousand pounds, and a graph of what is made was a graph of horses. A mean would not do either,
//! since one such year lifts it for good. The one in the middle does not care how mad the maddest year was.

use crate::{At, Figure, MeasureId, Page, Record, ask};
use base::*;
use std::collections::BTreeMap;

/// With fewer years than this a good is known by its months as well.
const YEARS: usize = 3;
const MONTHS: usize = 24;

pub(crate) fn prices(r: &Record) -> BTreeMap<WareId, f64> {
    let Some(price) = MeasureId::of("price") else { return BTreeMap::new() };
    let told = |pages: &mut dyn Iterator<Item = &Page>| {
        let mut all: BTreeMap<WareId, Vec<f64>> = BTreeMap::new();
        for page in pages {
            let by = level(r, page);
            for (at, v) in ask::every(r, page, price, At::Region) {
                if let At::Ware(w) = at && v.is_finite() && v > 0.0 { all.entry(w).or_default().push(f64::from(v) / by); }
            }
        }
        all
    };
    let mut all = told(&mut r.years.iter());
    for (w, months) in told(&mut r.months.iter().rev().take(MONTHS)) {
        let years = all.entry(w).or_default();
        if years.len() < YEARS { years.extend(months); }
    }
    all.into_iter().filter_map(|(w, v)| Some((w, middle(v)?))).collect()
}

/// How many pounds of that day bought what one bought in the beginning. One, where nobody knows.
pub(crate) fn level(r: &Record, page: &Page) -> f64 {
    MeasureId::of("price_level").map(|measure| f64::from(ask::on_page(r, Figure { measure, at: At::Region }, page)) / 100.0).filter(|l| l.is_finite() && *l > 0.0).unwrap_or(1.0)
}

/// The one in the middle, or between the two in the middle.
fn middle(mut all: Vec<f64>) -> Option<f64> {
    all.sort_unstable_by(f64::total_cmp);
    let n = all.len();
    if n == 0 { return None; }
    Some((all[(n - 1) / 2] + all[n / 2]) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::middle;

    #[test]
    fn one_mad_year_moves_nothing() {
        assert_eq!(middle(vec![40.0, 41.0, 39.0, 40.0, 618_791.0]), Some(40.0));
        assert_eq!(middle(vec![3.0, 1.0]), Some(2.0));
        assert_eq!(middle(Vec::new()), None);
    }
}
