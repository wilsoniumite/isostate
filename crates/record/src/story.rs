//! The past of one thing on one page: its line, the points at which it turned, and at each
//! of them what else had changed.
//!
//! What happened to a thing and was told with its reason is a turn by itself: a works that
//! grew, a law that changed. Where the line bends and nobody told why, `causes` looks for
//! what the record shows.

use crate::turns::{Bend, Step, bends};
use crate::{At, Figure, Record, Sight, Story, Turn, causes};
use base::*;
use board::{Happening, Thing, What};
use facts::Ware;

/// So many happenings of a thing that has no other story, the largest of them.
const HAPPENINGS: usize = 14;

pub(crate) fn story(r: &Record, s: &Sight, of: Thing) -> Story {
    let figure = chief(s, of);
    let line = match of {
        Thing::Firm(f) => s.board.firms.get(f).map_or(Vec::new(), |line| firm_earned(r, f, line, |list| r.sum_line(list))),
        _ => figure.map_or(Vec::new(), |f| r.line(f)),
    };
    let mut turns = match of {
        Thing::Town(t) => town(r, s, t, figure),
        Thing::Good(g) => good(r, s, g, figure),
        Thing::Region => region(r, figure),
        Thing::Idea(i) => idea(r, s, i),
        _ => told(r, of),
    };
    turns.sort_by_key(|t| t.day);
    Story { of, line, turns }
}

/// What all works of a firm earned together, each as long as it was the firm's: an old mill has its losses under those who had it then, and whoever sold it has them still.
pub(crate) fn firm_earned(r: &Record, id: FirmId, firm: &board::FirmLine, line: impl Fn(&[Figure]) -> Vec<(Day, Option<f32>)>) -> Vec<(Day, Option<f32>)> {
    // Each sale names who bought before who sold. A firm that puts something new into empty walls of its own is told of as both, and has had them all along.
    let sales: Vec<(WorksId, Day, bool)> = r
        .told
        .about(Thing::Firm(id))
        .into_iter()
        .filter(|h| h.what == What::WorksSold)
        .filter_map(|h| {
            let works = h.of.iter().find_map(|t| if let Thing::Works(w) = t { Some(*w) } else { None })?;
            let mut firms = h.of.iter().filter(|t| matches!(t, Thing::Firm(_)));
            let (bought, sold) = (firms.next()?, firms.next()?);
            (bought != sold).then_some((works, h.day, *bought == Thing::Firm(id)))
        })
        .collect();
    let mut all: Vec<WorksId> = firm.works.iter().copied().chain(sales.iter().map(|s| s.0)).collect();
    all.sort_unstable();
    all.dedup();
    let mut out = line(&[]);
    for works in all {
        let Some(earns) = Figure::of("earns", At::Works(works)) else { continue };
        let of_it: Vec<(Day, bool)> = sales.iter().filter(|s| s.0 == works).map(|s| (s.1, s.2)).collect();
        let had = |day: Day| match of_it.partition_point(|s| s.0 <= day) {
            0 => day >= firm.founded && of_it.first().is_none_or(|s| !s.1),
            n => of_it[n - 1].1,
        };
        for (to, (day, v)) in out.iter_mut().zip(line(&[earns])) { if let Some(v) = v.filter(|_| had(day)) { *to.1.get_or_insert(0.0) += v; } }
    }
    out
}

/// The figure that tells most about a thing.
pub(crate) fn chief(s: &Sight, of: Thing) -> Option<Figure> {
    match of {
        Thing::Region => Figure::of("all_people", At::Region),
        Thing::Town(t) => Figure::of("people", At::Town(t)),
        Thing::Tract(t) => Figure::of("rent", At::Tract(t)),
        Thing::Link(l) => Figure::of("traffic", At::Link(l)),
        Thing::Bed(b) => Figure::of("ore_known", At::Bed(b)),
        Thing::Works(w) => Figure::of("hands", At::Works(w)),
        Thing::Group(g) => Figure::of("income", At::Group(g)),
        Thing::Bank(b) => Figure::of("lent", At::Bank(b)),
        Thing::Good(g) => Figure::of("made", At::Ware(s.facts.find.good_ware[g])),
        Thing::Trade(t) => Figure::of("workers", At::Ware(s.facts.ware(Ware::Hours(t)))),
        Thing::Idea(i) => Figure::of("towns_that_know", At::Idea(i)),
        // The tract it stands on, before and after it.
        Thing::Site(x) => s.land.sites.get(x).and_then(|x| Figure::of("rent", At::Tract(x.tract))),
        _ => None,
    }
}

fn year_end(year: i32) -> Day { Day::of(year, Month(11), 31) }

/// The bends of a figure, by whole years.
fn turned(r: &Record, f: Figure) -> Vec<Bend> {
    let line: Vec<(Day, f32)> = r.yearly(f).into_iter().filter_map(|(y, v)| Some((year_end(y), v?))).collect();
    bends(&line, true, Step::Year)
}

/// Years from which on a past is long enough to be read by its years ([`bends`] wants as many).
const LONG: usize = 11;

/// The bends of a number of people: of a past of a few years by its months, for in those years a
/// region finds its feet, and a town can lose two thirds of its people between two harvests. Other
/// figures go up and down with the seasons, and their months turn all the time.
fn people_turned(r: &Record, f: Figure) -> Vec<Bend> {
    if r.years.len() >= LONG { return turned(r, f); }
    let line: Vec<(Day, f32)> = r.line(f).into_iter().filter(|p| p.0.is_month_end()).filter_map(|(d, v)| Some((d, v?))).collect();
    bends(&line, true, Step::Month)
}

fn turn(of: Option<Arg>, f: Figure, b: &Bend, because: Vec<Said>) -> Turn {
    let unit = f.measure.measure().unit;
    // A place without a name of its own is "it".
    let of = of.unwrap_or(Arg::Phrase(Word::new("story.word.region")));
    let said = Said::new(b.way.word()).with(of).with(Arg::Number(b.value as f64, unit)).with(b.by.arg(b.day));
    Turn { day: b.day, said, because }
}

fn as_told(h: &Happening) -> Turn { Turn { day: h.day, said: h.said.clone(), because: h.because.iter().cloned().collect() } }

fn town(r: &Record, s: &Sight, t: TownId, figure: Option<Figure>) -> Vec<Turn> {
    let mut out = Vec::new();
    if let Some(line) = s.board.towns.get(t) {
        // It may be older than the game, and then nobody told of its founding.
        out.push(Turn { day: line.founded, said: Said::new("story.turn.founded").with(Arg::Town(t)).with(Arg::Year(line.founded.year())), because: vec![line.why_here.clone()] });
    }
    if let Some(f) = figure {
        let bends = people_turned(r, f);
        out.extend(bends.iter().map(|b| turn(Some(Arg::Town(t)), f, b, causes::town(r, s, t, b))));
        // A past too short to have bends can still have emptied a town: then it is told from its
        // best year to today, with whatever changed on the way.
        if !bends.iter().any(|b| !b.up) { out.extend(emptied(r, s, t, f)); }
    }
    out.extend(hard_years(r, t));
    out.extend(r.about(Thing::Town(t)).into_iter().filter(|h| h.what == What::TownGone && h.of.first() == Some(&Thing::Town(t))).map(as_told));
    out
}

/// A town that has lost a fifth of its people or more since its best year.
fn emptied(r: &Record, s: &Sight, t: TownId, f: Figure) -> Option<Turn> {
    const LOST: f32 = 0.2;
    // Every page there is and not only the ends of years: the best month may have been the first.
    let line: Vec<(Day, f32)> = r.line(f).into_iter().filter_map(|(d, v)| Some((d, v?))).collect();
    let (best, most) = line.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))?;
    let now = r.months.last().map(|p| crate::ask::on_page(r, f, p)).filter(|v| !v.is_nan()).or(line.last().map(|l| l.1))?;
    let until = r.months.last().map_or(best, |p| p.day);
    let by = if r.years.len() >= LONG { Step::Year } else { Step::Month };
    if most < 50.0 || now > most * (1.0 - LOST) || until - best < by.days() { return None; }
    // Where the best month was the first there is, it stands for what was before.
    let turned = if line.first()?.0 == best { best + 1 } else { best };
    let bend = Bend { day: turned, value: most, way: crate::turns::Way::Falls, up: false, since: line.first()?.0.min(best - by.days()), until, by };
    let said = Said::new("story.turn.emptied").with(Arg::Town(t)).with(Arg::Number(most as f64, Unit::Count)).with(by.arg(best)).with(Arg::Number(now as f64, Unit::Count)).with(by.arg(until));
    let mut because = causes::town(r, s, t, &bend);
    // The figures of a few months may show nothing, and still everybody knew what it was.
    if because.is_empty() {
        let worst = |what: What| r.about(Thing::Town(t)).into_iter().filter(|h| h.what == what && h.day >= best - calendar::DAYS_IN_YEAR).max_by(|a, b| a.weight.total_cmp(&b.weight));
        for (what, word) in [(What::Hunger, "story.word.hunger"), (What::Sickness, "story.word.fever")] {
            if let Some(h) = worst(what) { because.push(Said::new("story.why.told_then").with(Arg::Year(h.day.year())).with(Arg::Phrase(Word::new(word)))); }
        }
    }
    Some(Turn { day: best, said, because })
}

/// The hungers and fevers a town went through, the worst few, each once: its deaths if they were
/// told, and otherwise how it began. A town without them would seem to have had only good years.
fn hard_years(r: &Record, t: TownId) -> Vec<Turn> {
    const MOST: usize = 5;
    const APART: i32 = 2 * calendar::DAYS_IN_YEAR;
    let died = |h: &Happening| h.said.word.0.starts_with("record.died");
    let fell = |h: &Happening| ["record.once.town_f", "record.once.town_h", "record.once.seat_"].iter().any(|w| h.said.word.0.starts_with(w));
    let mut all: Vec<&Happening> = r.about(Thing::Town(t)).into_iter().filter(|h| matches!(h.what, What::Hunger | What::Sickness) || (h.what == What::TownOvertook && fell(h))).collect();
    all.sort_by(|a, b| (died(b) || fell(b)).cmp(&(died(a) || fell(a))).then(b.weight.total_cmp(&a.weight)).then(a.day.cmp(&b.day)));
    let mut taken: Vec<&Happening> = Vec::new();
    for h in all {
        if taken.len() == MOST { break; }
        if taken.iter().any(|x| x.what == h.what && (x.day - h.day).abs() < APART) { continue; }
        taken.push(h);
    }
    taken.into_iter().map(as_told).collect()
}

fn good(r: &Record, s: &Sight, g: GoodId, figure: Option<Figure>) -> Vec<Turn> {
    let mut out: Vec<Turn> = Vec::new();
    let about = r.about(Thing::Good(g));
    // A kitchen table may have been first and a works second. The first is the one that counts.
    out.extend(about.iter().find(|h| h.what == What::GoodFirst).map(|h| as_told(h)));
    out.extend(about.iter().filter(|h| h.what == What::GoodGone).map(|h| as_told(h)));
    if let Some(f) = figure {
        out.extend(turned(r, f).iter().map(|b| turn(Some(Arg::Good(g)), f, b, causes::good(r, s, g, b))));
    }
    out
}

fn region(r: &Record, figure: Option<Figure>) -> Vec<Turn> {
    let mut out: Vec<Turn> = r.greats().into_iter().map(|i| Turn { day: i.day, said: i.head, because: i.body.into_iter().collect() }).collect();
    if let Some(f) = figure { out.extend(people_turned(r, f).iter().map(|b| turn(None, f, b, causes::region(r, b)))); }
    out
}

/// Where an idea came from, when half of the towns could do it, and where it was lost.
fn idea(r: &Record, s: &Sight, i: IdeaId) -> Vec<Turn> {
    let mut out: Vec<Turn> = r.about(Thing::Idea(i)).into_iter().filter(|h| h.what == What::IdeaFirst).map(as_told).collect();
    let lost = r.about(Thing::Idea(i)).into_iter().filter(|h| h.what == What::IdeaForgotten).max_by(|a, b| a.weight.total_cmp(&b.weight));
    out.extend(lost.filter(|h| h.weight >= 1.0).map(as_told));
    let towns = s.board.towns_alive().count();
    if let Some(knows) = Figure::of("towns_that_know", At::Idea(i)).filter(|_| towns > 0) {
        // Half of the towns there are today.
        let half = r.yearly(knows).into_iter().find(|y| y.1.is_some_and(|n| n as f64 * 2.0 >= towns as f64));
        if let Some((year, Some(n))) = half {
            out.push(Turn { day: year_end(year), said: Said::new("story.turn.half_know").with(Arg::Idea(i)).with(Arg::Number(n as f64, Unit::Count)).with(Arg::Year(year)), because: Vec::new() });
        }
    }
    out
}

/// What was told of a thing, with the reason given at the time.
fn told(r: &Record, of: Thing) -> Vec<Turn> {
    let mut all: Vec<&Happening> = r.about(of);
    if all.len() > HAPPENINGS {
        // The first one is how it began, and is kept however small.
        let rest = all.split_off(1);
        let mut largest = rest;
        largest.sort_by(|a, b| b.weight.total_cmp(&a.weight).then(a.day.cmp(&b.day)));
        largest.truncate(HAPPENINGS - 1);
        all.extend(largest);
    }
    all.into_iter().map(as_told).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mill of 1780 is sold in 1790, and both firms have its years as long as it was theirs. In 1795 the buyer puts something new into the same walls, and has lost none of it by that.
    #[test]
    fn a_mill_earns_for_whoever_has_it() {
        let (mill, old, new) = (WorksId(0), FirmId(0), FirmId(1));
        let firm = |founded: i32, works: Vec<WorksId>| board::FirmLine {
            key: Key::default(), name: String::new(), home: TownId(0), founded: year_end(founded), gone: None, lived: Default::default(), had: 0.0, came: Vec::new(),
            now: Life::new(board::FirmNow { works, ..Default::default() }),
        };
        let sold = |year: i32, to: FirmId, from: FirmId| Happening { day: year_end(year), what: What::WorksSold, of: vec![Thing::Works(mill), Thing::Firm(to), Thing::Firm(from)], at: None, said: Said::new("works.sold"), because: None, weight: 1.0 };
        let mut r = Record::default();
        r.told.add(vec![sold(1790, new, old), sold(1795, new, new)]);
        let years = [1785, 1789, 1792, 1797];
        let line = |list: &[Figure]| years.iter().map(|y| (year_end(*y), (!list.is_empty()).then_some(*y as f32))).collect::<Vec<_>>();
        let has = |id: FirmId, f: &board::FirmLine| firm_earned(&r, id, f, line).into_iter().map(|p| p.1.is_some()).collect::<Vec<_>>();
        assert_eq!(has(old, &firm(1780, Vec::new())), [true, true, false, false]);
        assert_eq!(has(new, &firm(1788, vec![mill])), [false, false, true, true]);
    }
}
