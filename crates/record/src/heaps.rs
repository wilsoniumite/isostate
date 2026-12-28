//! What happens so often that no single one of it is news: fields of half an acre that change hands, a dealer who gives up over three pounds, a borrower who
//! owes his neighbour forty. Until its month is over each stands by itself. Then all the small ones of a kind and a town become one line that says how many
//! they were and what they came to, and only what is large enough for the paper keeps its own.
//!
//! In a hundred years of a grown country they were two of its three happenings: 1.5 million of 2.5, of which one ever reached a headline.

use crate::scale::NEWS;
use base::*;
use board::{Happening, Thing, What};
use std::collections::BTreeMap;

/// The kinds of what is added up, each with the phrase for many of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind { Land, Taken, Debts, Merchants, NewMerchants }

fn kind(h: &Happening) -> Option<Kind> {
    let word = &*h.said.word.0;
    match h.what {
        What::LandSold => Some(Kind::Land),
        What::LandTaken => Some(Kind::Taken),
        What::FirmFailed if word.starts_with("banks.failed") => Some(Kind::Debts),
        What::FirmFailed if word.starts_with("merchant.house") => Some(Kind::Merchants),
        What::FirmFounded if word.starts_with("merchant.house") => Some(Kind::NewMerchants),
        _ => None,
    }
}

/// How the words begin of a line that stands for many small ones.
pub const MANY: &str = "record.many.";

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Kind::Land => "record.many.land_sold",
            Kind::Taken => "record.many.land_taken",
            Kind::Debts => "record.many.failed",
            Kind::Merchants => "record.many.merchants_ended",
            Kind::NewMerchants => "record.many.merchants_began",
        }
    }
}

/// The month as it stays. `size` says how large a piece of news each of its happenings is by itself; `day` is the last of the month.
pub(crate) fn add_up(month: Vec<Happening>, size: impl Fn(&Happening) -> f32, day: Day) -> Vec<Happening> {
    let mut heaps: BTreeMap<(Kind, TownId), Vec<Happening>> = BTreeMap::new();
    let mut out = Vec::with_capacity(month.len());
    for h in month {
        let town = h.of.iter().find_map(|t| if let Thing::Town(t) = t { Some(*t) } else { None });
        match kind(&h).zip(town).filter(|_| size(&h) < NEWS) { Some(key) => heaps.entry(key).or_default().push(h), None => out.push(h) }
    }
    for ((kind, town), mut some) in heaps {
        if some.len() == 1 { out.extend(some.pop()); continue; }
        out.push(many(kind, town, &some, day));
    }
    out
}

fn many(kind: Kind, town: TownId, some: &[Happening], day: Day) -> Happening {
    let hectares: f64 = some.iter().flat_map(|h| &h.said.args).map(|a| if let Arg::Number(n, Unit::Hectares) = a { *n } else { 0.0 }).sum();
    // The last coin that is told is what was paid, or what was lost.
    let coin: f64 = some.iter().filter_map(|h| h.said.args.iter().rev().find_map(|a| if let Arg::Coin(c) = a { Some(c.to_f64()) } else { None })).sum();
    let said = Said::new(kind.word()).with(Arg::Town(town)).with(Arg::Number(some.len() as f64, Unit::Count));
    let coin = Arg::Coin(Coin::from_f64(coin));
    let said = match kind {
        Kind::Land | Kind::Taken => said.with(Arg::Number(hectares, Unit::Hectares)).with(coin),
        Kind::Debts => said.with(coin),
        Kind::Merchants | Kind::NewMerchants => said,
    };
    // The reason that most of them had, if it is that of more than half.
    let mut reasons: BTreeMap<&str, (usize, &Said)> = BTreeMap::new();
    for b in some.iter().filter_map(|h| h.because.as_ref()) { reasons.entry(&b.word.0).or_insert((0, b)).0 += 1; }
    let because = reasons.into_values().max_by_key(|r| r.0).filter(|r| r.0 * 2 > some.len()).map(|r| r.1.clone());
    Happening { day, what: some[0].what, of: vec![Thing::Town(town)], at: some[0].at, said, because, weight: some.iter().map(|h| h.weight).sum() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_ones_become_one_and_nothing_is_lost() {
        let sale = |day: i32, town: u32, ha: f64, pounds: f64| Happening {
            day: Day(day), what: What::LandSold, of: vec![Thing::Town(TownId(town))], at: None,
            said: Said::new("fields.land.sold").with(Arg::Number(ha, Unit::Hectares)).with(Arg::Town(TownId(town))).with(Arg::Coin(Coin::from_f64(pounds))),
            because: Some(Said::new("fields.sells.behind")), weight: 0.1,
        };
        // Whoever pays a thousand pounds is in the paper by himself.
        let size = |h: &Happening| if h.said.args.iter().any(|a| matches!(a, Arg::Coin(c) if c.to_f64() >= 1000.0)) { 1.5 } else { 0.1 };
        let out = add_up(vec![sale(1, 0, 0.5, 10.0), sale(2, 0, 1.5, 30.0), sale(3, 0, 90.0, 1000.0), sale(4, 1, 1.0, 5.0)], size, Day(30));
        let coin: f64 = out.iter().flat_map(|h| &h.said.args).map(|a| if let Arg::Coin(c) = a { c.to_f64() } else { 0.0 }).sum();
        assert_eq!((out.len(), coin), (3, 1045.0));
        let two = out.iter().find(|h| h.said.word.0 == "record.many.land_sold").unwrap();
        assert!(two.day == Day(30) && two.because.is_some() && two.said.args[1] == Arg::Number(2.0, Unit::Count) && two.said.args[2] == Arg::Number(2.0, Unit::Hectares));
    }
}
