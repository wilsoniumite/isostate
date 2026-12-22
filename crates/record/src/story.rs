//! The past of one thing on one page: its line, the points at which it turned, and at each
//! of them what else had changed.
//!
//! What happened to a thing and was told with its reason is a turn by itself: a works that
//! grew, a law that changed. Where the line bends and nobody told why, `causes` looks for
//! what the record shows.

use crate::turns::{Bend, bends};
use crate::{At, Figure, Record, Sight, Story, Turn, causes};
use base::*;
use board::{Happening, Thing, What};
use facts::Ware;

/// So many happenings of a thing that has no other story, the largest of them.
const HAPPENINGS: usize = 14;

pub(crate) fn story(r: &Record, s: &Sight, of: Thing) -> Story {
    let figure = chief(s, of);
    let line = match of {
        // What all its works earn, together.
        Thing::Firm(f) => r.sum_line(&s.board.firms.get(f).map_or(Vec::new(), |f| f.works.iter().filter_map(|w| Figure::of("earns", At::Works(*w))).collect())),
        _ => figure.map_or(Vec::new(), |f| r.line(f)),
    };
    let mut turns = match of {
        Thing::Town(t) => town(r, s, t, figure),
        Thing::Good(g) => good(r, s, g, figure),
        Thing::Region => region(r, s, figure),
        Thing::Idea(i) => idea(r, s, i),
        _ => told(r, of),
    };
    turns.sort_by_key(|t| t.day);
    Story { of, line, turns }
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
    let line: Vec<(i32, f32)> = r.yearly(f).into_iter().filter_map(|(y, v)| Some((y, v?))).collect();
    bends(&line, true)
}

fn turn(of: Option<Arg>, f: Figure, b: &Bend, because: Vec<Said>) -> Turn {
    let unit = f.measure.measure().unit;
    // A place without a name of its own is "it".
    let of = of.unwrap_or(Arg::Phrase(Word::new("story.word.region")));
    let said = Said::new(b.way.word()).with(of).with(Arg::Number(b.value as f64, unit)).with(Arg::Year(b.year));
    Turn { day: year_end(b.year), said, because }
}

fn as_told(h: &Happening) -> Turn { Turn { day: h.day, said: h.said.clone(), because: h.because.iter().cloned().collect() } }

fn town(r: &Record, s: &Sight, t: TownId, figure: Option<Figure>) -> Vec<Turn> {
    let mut out = Vec::new();
    if let Some(line) = s.board.towns.get(t) {
        // It may be older than the game, and then nobody told of its founding.
        out.push(Turn { day: line.founded, said: Said::new("story.turn.founded").with(Arg::Town(t)).with(Arg::Year(line.founded.year())), because: vec![line.why_here.clone()] });
    }
    if let Some(f) = figure {
        out.extend(turned(r, f).iter().map(|b| turn(Some(Arg::Town(t)), f, b, causes::town(r, s, t, b))));
    }
    out.extend(r.about(Thing::Town(t)).into_iter().filter(|h| h.what == What::TownGone && h.of.first() == Some(&Thing::Town(t))).map(as_told));
    out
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

fn region(r: &Record, s: &Sight, figure: Option<Figure>) -> Vec<Turn> {
    let mut out: Vec<Turn> = r.greats(s).into_iter().map(|i| Turn { day: i.day, said: i.head, because: i.body.into_iter().collect() }).collect();
    if let Some(f) = figure { out.extend(turned(r, f).iter().map(|b| turn(None, f, b, causes::region(r, b)))); }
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
