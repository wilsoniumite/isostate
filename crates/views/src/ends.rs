//! The two ends of a scale: this year's, those of thirty years, or of the whole game.
//!
//! A disc or a line goes by today alone: it is as large as today's figure, and no darker than it is large. So does what only ever spreads, which
//! would always be ahead of the years before.
//!
//! The few most extreme places are left out, so that one very dear town does not flatten
//! the rest. Over thirty years each year counts in full only once it is two years old, and
//! counts less and less in its last ten, so an extreme year comes into the scale and leaves
//! it by degrees: the colours drift and do not jump.
//!
//! What a past year held never changes, so it is looked up once and remembered. Histories
//! share the years before they part, and here they share the memory of them too.

use crate::numbers::{Numbers, is_gathered, measure_of, narrowed, on};
use crate::{Asked, Drawn, Per, Range, View};
use base::*;
use record::{At, Record, Scale};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// Share of the places left out at either end.
const LEFT_OUT: f32 = 0.03;
/// More years than this are looked at only every so many, when the whole game is asked for.
const YEARS_LOOKED_AT: i32 = 60;

type Kept = BTreeMap<(u64, u16, u64, i32), Option<(f32, f32)>>;
static KEPT: Mutex<Kept> = Mutex::new(BTreeMap::new());

/// Has the player a choice of the years by which the ends go? Not of what no measure is kept of: for that there is today alone. Nor of a disc:
/// it is as large as today's figure, and as dark. By the worst of thirty years a town that lacked all it used stood there in the colour of enough.
pub(crate) fn by_years(view: &View) -> bool { view.hooks.own.is_none() && !view.hooks.whole_extent && matches!(view.drawn, Drawn::Ground | Drawn::Contours | Drawn::Hatch) }

/// The ends for the numbers of a view, and whether its steps go by ratio.
pub(crate) fn ends(asked: &Asked, view: &View, now: &Numbers) -> Option<((f32, f32), bool)> {
    let scale = now.scale;
    let ratio = match scale {
        Scale::Sides => middle(now) > 0.0,
        _ => asked.chosen.ratio.unwrap_or(scale == Scale::Ratio),
    };
    let found = if view.hooks.whole_extent {
        of_values(now.at.iter().map(|a| a.1), ratio, 0.0)
    } else if by_years(view) {
        over_years(asked, view, ratio).or_else(|| of_numbers(now, ratio))
    } else {
        of_numbers(now, ratio)
    };
    let found = settle(found?, scale, middle(now), ratio);
    let found = match scale {
        _ if ratio => found,
        Scale::Sides => sides(found.1, now.unit, view.hooks.of_itself),
        _ => no_narrower(found, now.unit),
    };
    Some((found, ratio))
}

/// The ends for change, from today alone. `of_itself`: each place by a share of what it was.
pub(crate) fn of_change(change: &Numbers, of_itself: bool) -> (f32, f32) {
    let sizes = change.at.iter().map(|a| a.1.abs()).filter(|v| v.is_finite());
    sides(of_values(sizes, false, LEFT_OUT).map_or(0.0, |e| e.1), change.unit, of_itself)
}

/// Two ends as far to the one side as to the other. But a thing that grows eight times over can never lose more than all of itself: there the one
/// side ends, and its colours are spread over what there can be ([`crate::colour`]).
fn sides(far: f32, unit: Unit, of_itself: bool) -> (f32, f32) {
    // What is too small to be told from none is not blown up into red and blue.
    let far = far.max(told_apart(unit).unwrap_or(1e-6));
    (if of_itself { -far.min(1.0) } else { -far }, far)
}

/// The least by which two figures of a unit have to differ for a map to paint the one pale and the other dark: of shares one in a hundred, since
/// the labels are not much finer.
fn told_apart(unit: Unit) -> Option<f32> { matches!(unit, Unit::Share | Unit::ShareAYear).then_some(0.01) }

/// Where all places are nearly alike the map says so. Towns that feared to lose 1.0 and 1.1 in a hundred stood there in the palest and the darkest colour,
/// and every label said the same.
fn no_narrower((lo, hi): (f32, f32), unit: Unit) -> (f32, f32) {
    let Some(least) = told_apart(unit).filter(|l| hi - lo < *l) else { return (lo, hi) };
    let from = not_below_nought((lo + hi - least) / 2.0, lo);
    (from, from + least)
}

/// An end moved down to make room for a scale: of what is never less than nought it stays there. Where nobody rode a tram yet the key began at minus 0.5%.
fn not_below_nought(moved: f32, was: f32) -> f32 { if was >= 0.0 { moved.max(0.0) } else { moved } }

/// What lies between the two sides: 1 for a number beside another, else nought.
pub(crate) fn middle(numbers: &Numbers) -> f32 { if numbers.unit == Unit::Ratio { 1.0 } else { 0.0 } }

/// The ends of some values, so large a share of them left out at either side.
pub(crate) fn of_values(values: impl Iterator<Item = f32>, ratio: bool, leave_out: f32) -> Option<(f32, f32)> { of_sorted(&sorted(values, ratio), leave_out) }

fn sorted(values: impl Iterator<Item = f32>, ratio: bool) -> Vec<f32> {
    let mut v: Vec<f32> = values.filter(|v| v.is_finite() && (!ratio || *v > 0.0)).collect();
    v.sort_unstable_by(f32::total_cmp);
    v
}

fn of_sorted(v: &[f32], leave_out: f32) -> Option<(f32, f32)> {
    if v.is_empty() { return None; }
    let at = |share: f32| {
        let i = share * (v.len() - 1) as f32;
        let (a, b) = (v[i as usize], v[(i as usize + 1).min(v.len() - 1)]);
        a + (b - a) * i.fract()
    };
    Some((at(leave_out), at(1.0 - leave_out)))
}

/// The ends of the numbers of a view, with the few most extreme places left out.
///
/// Of what is counted on the ground (people, hands, beasts) the thinnest places are left out that hold as small a share of them all. Half of
/// the land has next to nobody at work on it, and by ratio a tract with a hundredth of a hand took as many steps of the scale as a full valley.
fn of_numbers(numbers: &Numbers, ratio: bool) -> Option<(f32, f32)> {
    let v = sorted(numbers.at.iter().map(|a| a.1), ratio);
    let (lo, hi) = of_sorted(&v, LEFT_OUT)?;
    if !ratio || !matches!(numbers.unit, Unit::PerSquareKm | Unit::PerHectare) { return Some((lo, hi)); }
    let all: f64 = v.iter().map(|x| *x as f64).sum();
    let mut thin = 0.0;
    let from = v.iter().copied().find(|x| { thin += *x as f64; thin >= all * LEFT_OUT as f64 });
    Some((from.map_or(lo, |f| f.clamp(lo, hi)), hi))
}

fn over_years(asked: &Asked, view: &View, ratio: bool) -> Option<(f32, f32)> {
    let (first, last) = (asked.record.first()?, asked.record.last()?);
    let day = asked.day.max(first).min(last);
    let year = day.year();
    match asked.chosen.range {
        Range::ThisYear => of_year(asked, view, ratio, day),
        Range::WholeGame => {
            let (a, b) = (first.year(), last.year());
            let every = ((b - a) / YEARS_LOOKED_AT + 1).max(1);
            (a..=b)
                .filter(|y| *y == b || y.rem_euclid(every) == 0)
                .filter_map(|y| of_year(asked, view, ratio, year_end(y).min(last)))
                .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
        }
        Range::ThirtyYears => {
            let years: Vec<(f32, (f32, f32))> = (0..30)
                .filter(|ago| year - ago >= first.year())
                .filter_map(|ago| {
                    let d = if ago == 0 { day } else { year_end(year - ago) };
                    // How old this year is, counted with the days, so that nothing happens on
                    // the first of January.
                    let old = if ago == 0 { 0.0 } else { (day - d) as f32 / calendar::DAYS_IN_YEAR as f32 };
                    // And how long the country had been lived by then. In its first two years people still leave the places where the plan of the
                    // first day put them, by 60 in a hundred a year out of some towns: no year after them is like that, and for thirty years
                    // the map of growth was white.
                    let lived = (d - first) as f32 / calendar::DAYS_IN_YEAR as f32;
                    let weight = ((old + 1.0) / 3.0).min((30.0 - old) / 10.0).min(lived - 2.0).clamp(0.0, 1.0);
                    of_year(asked, view, ratio, d).map(|e| (weight, e))
                })
                .collect();
            let all: f32 = years.iter().map(|y| y.0).sum();
            if all <= 0.0 { return None; }
            let f = |v: f32| if ratio { v.max(f32::MIN_POSITIVE).ln() } else { v };
            let mean = |of: fn(&(f32, f32)) -> f32| years.iter().map(|(w, e)| w * f(of(e))).sum::<f32>() / all;
            let (lo, hi) = (mean(|e| e.0), mean(|e| e.1));
            let lo = years.iter().map(|(w, e)| lo + w * (f(e.0) - lo)).fold(lo, f32::min);
            let hi = years.iter().map(|(w, e)| hi + w * (f(e.1) - hi)).fold(hi, f32::max);
            Some(if ratio { (lo.exp(), hi.exp()) } else { (lo, hi) })
        }
    }
}

fn year_end(year: i32) -> Day { Day::of(year, Month(11), 31) }

/// The ends in the twelve months that a day closes.
fn of_year(asked: &Asked, view: &View, ratio: bool, day: Day) -> Option<(f32, f32)> {
    let (id, measure) = measure_of(view)?;
    let of = narrowed(asked, measure.over)?;
    let slot = (history_until(asked.record, day), id.0, name_of(view, of, ratio), day.0);
    if let Some(found) = KEPT.lock().ok().and_then(|k| k.get(&slot).copied()) { return found; }
    let as_kept = view.per == Per::AsIs && view.hooks.more.is_none() && !is_gathered(measure.over);
    let found = if as_kept && !ratio {
        asked.record.range(id, of, day - (calendar::DAYS_IN_YEAR - 1), day, LEFT_OUT)
    } else {
        // By ratio nothing at nought may count, and an amount for each km² or a figure added
        // up by town is not what the record has the ends of: these are worked out from the
        // places themselves.
        on(asked, view, day).and_then(|n| of_numbers(&n, ratio))
    };
    if let Ok(mut kept) = KEPT.lock() {
        if kept.len() > 40_000 { kept.clear(); }
        kept.insert(slot, found);
    }
    found
}

fn name_of(view: &View, of: At, ratio: bool) -> u64 {
    let of = match of {
        At::Ware(w) | At::TownWare(_, w) | At::Between(_, _, w) => w.0 as u64 + 1,
        At::TownIdea(_, i) | At::Idea(i) => (1 << 40) + i.0 as u64,
        At::Living(_, k) => (2 << 40) + k as u64,
        _ => 0,
    };
    key_of(view.key).and(of).and(ratio as u64).0
}

/// A name for the course of a history up to a day: the edits before it, and how much had
/// happened, and what last. Two histories have the same one as long as they are one.
pub(crate) fn history_until(record: &Record, day: Day) -> u64 {
    let edits = record.edits().iter().filter(|d| **d <= day);
    let mut name = edits.fold(key_of("history"), |k, d| k.and(d.0 as u32 as u64));
    let told = record.happenings();
    let n = told.partition_point(|h| h.day <= day);
    name = name.and(n as u64);
    if let Some(h) = n.checked_sub(1).and_then(|i| told.get(i)) {
        name = name.and(h.day.0 as u32 as u64).and(h.what as u64);
        if let Some(s) = h.at { name = name.and(s.x as u32 as u64).and(s.y as u32 as u64); }
    }
    // The last page may still be the day's own.
    if record.last().is_some_and(|l| l <= day) { name = name.and(record.last().map_or(0, |l| l.0 as u32 as u64)); }
    name.0
}

/// Makes two ends that can carry a scale out of what was found.
fn settle((lo, hi): (f32, f32), scale: Scale, middle: f32, ratio: bool) -> (f32, f32) {
    match scale {
        Scale::Sides if middle > 0.0 => {
            // As many times more on the one side as less on the other.
            let far = (hi / middle).max(middle / lo.max(1e-6)).clamp(1.02, 1e3);
            (middle / far, middle * far)
        }
        Scale::Sides => {
            let far = hi.abs().max(lo.abs()).max(1e-6);
            (-far, far)
        }
        _ if ratio => {
            let lo = lo.max(f32::MIN_POSITIVE);
            if hi >= lo * 1.2 { (lo, hi) } else { let mid = (lo * hi).sqrt(); (mid / 1.1, mid * 1.1) }
        }
        _ if hi - lo > 1e-6 * hi.abs().max(1e-6) => (lo, hi),
        _ => (not_below_nought(lo - 0.05 * lo.abs().max(1e-3), lo), hi + 0.05 * hi.abs().max(1e-3)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colour::{Inks, Shades};

    #[test]
    fn remainders_do_not_stretch_a_scale() {
        // Half the land with a millionth of a hand, and the rest with a half to fifty.
        let at = (0..1000usize).map(|i| (At::Tract(TractId::new(i)), if i < 500 { 1e-6 } else { (i - 499) as f32 / 10.0 })).collect();
        let numbers = Numbers { over: record::Over::Tracts, unit: Unit::PerSquareKm, scale: Scale::Ratio, at };
        let (lo, hi) = of_numbers(&numbers, true).unwrap();
        assert!(lo > 1.0 && hi > 40.0, "{lo} {hi}");
    }

    #[test]
    fn a_key_begins_at_nought_or_at_what_it_says() {
        use crate::key::round_ends;
        assert_eq!(round_ends((0.000_005, 240.0), false, Unit::PerHectare), (0.0, 240.0));
        assert_eq!(round_ends((-1.0, 140.0), false, Unit::Share), (-1.0, 140.0));
        assert_eq!(round_ends((0.005, 0.28), false, Unit::Share), (0.005, 0.28));
        assert_eq!(round_ends((1.9, 440.0), true, Unit::PerSquareKm), (1.9, 440.0));
    }

    #[test]
    fn a_share_that_is_nought_everywhere_has_a_key_from_nought() {
        assert_eq!(no_narrower(settle((0.0, 0.0), Scale::Even, 0.0, false), Unit::Share), (0.0, 0.01));
    }

    /// Steel at seventy times its cost made a key that ran down to minus 7,200 per cent, and a loss of a tenth was white on it.
    #[test]
    fn nobody_loses_more_than_all_of_it() {
        let (lo, hi) = sides(72.0, Unit::Share, true);
        assert_eq!((lo, hi), (-1.0, 72.0));
        let shades = Shades::new(Inks::Sides, (lo, hi), false);
        let (none, all, most) = (shades.of(0.0), shades.of(-1.0), shades.of(72.0));
        assert!(none[2] > all[2] && all[0] > all[2] && most[2] > most[0]);
        // Minus a half is as far along the red as half the most along the blue.
        assert_eq!(shades.of(-0.5), shades.bar()[2]);
        assert_eq!(shades.of(36.0), shades.bar()[6]);
    }
}
