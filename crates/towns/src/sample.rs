//! A town of any size in any year, laid out for looking at (`iso-run view --town`).
//!
//! No game lives long enough yet to show a town of 1950. This one goes through the same ages as
//! the old towns of the first day, by the same rules and with what was known in each, only
//! further. What a game finds out for itself has to be said here: how fast it grew, how many
//! rooms people had, how fast they got about, and how much one builder put up at once. These
//! figures are read by nobody else, but for a game that opens later than the calendar begins: the past
//! of its towns is a guess as well (`plan`), and goes by the same ones.

use crate::ages::{Ages, Heart, Known, Past, Where, Yard, steps};
use crate::given::*;
use crate::layout::{self, Laid};
use crate::premises::{self, Premises};
use base::*;
use board::{FirstStreet, OldYard};
use facts::Catalogue;
use land::Land;

/// What is asked for.
pub struct Sample<'a> {
    pub at: Spot,
    pub people: f64,
    pub year: i32,
    pub chance: Chance,
    /// The roads that come to it, each from the town outward.
    pub roads: Vec<Line>,
    /// Railways and canals, and half the width that each keeps.
    pub barriers: Vec<(Line, f64)>,
    /// Ground that no street or house may take: a station's.
    pub kept: Vec<Ring>,
    pub yards: &'a [SampleYard],
}

/// Where something with a yard of its own stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands { Middle, Quarter, Edge, Water }

#[derive(Clone, Copy, Debug)]
pub struct SampleYard { pub year: i32, pub what: BuildId, pub m2: f64, pub stands: Stands }

/// A figure between those of known years.
fn between(list: &[(i32, f64)], year: i32) -> f64 {
    let Some(first) = list.first() else { return 0.0 };
    if year <= first.0 { return first.1; }
    for w in list.windows(2) {
        if year <= w[1].0 { return maths::lerp(w[0].1, w[1].1, (year - w[0].0) as f64 / (w[1].0 - w[0].0) as f64); }
    }
    list[list.len() - 1].1
}

/// How many years after somebody first builds in a new way it is how houses are built everywhere.
/// Between two wars, and for some years after the second, they went on being built as before.
pub(crate) fn behind(year: i32) -> f64 { between(&[(1750, 0.0), (1850, 28.0), (1920, 36.0), (1950, 36.0), (1966, 12.0), (2000, 8.0)], year) }

/// How many times as many rooms a head has as in 1750.
pub(crate) fn rooms(year: i32) -> f64 { between(&[(1850, 1.0), (1900, 1.15), (1950, 1.5), (2000, 2.3), (2050, 2.5)], year) }

/// What a kilometre in the town costs beside walking it.
pub(crate) fn pace(year: i32) -> f64 { between(&[(1865, 1.0), (1885, 0.75), (1910, 0.55), (1935, 0.42), (1965, 0.3), (2000, 0.28)], year) }

/// Houses that one builder puts up at a time.
pub(crate) fn at_once(year: i32) -> f64 { between(&[(1770, 2.6), (1820, 9.0), (1860, 24.0), (1900, 42.0), (1935, 60.0), (1965, 80.0), (2000, 45.0)], year) }

/// How many times as many people it had in a year as in 1750, if nothing is said about it: towns
/// hardly grew before then, fast in the age of steam, and slowly since.
fn grown(year: i32) -> f64 { maths::exp(between(&[(1200, -0.9), (1750, 0.0), (1800, 0.45), (1900, 2.6), (1950, 3.05), (2000, 3.15), (2050, 3.2)], year)) }

/// The people it had in the years before.
pub fn people_in(s: &Sample, year: i32) -> f64 { (s.people * grown(year) / grown(s.year)).max(180.0) }

/// How many people a town of any size had for one that worked at a desk, and how much floor.
fn desks_m2(people: f64, year: i32) -> f64 {
    // From memory: a clerk to every hundred people in 1850, fourteen in 1950 and nearly thirty since,
    // of whom a large town has more than its share; ten square metres each, later twenty.
    let a_head = between(&[(1780, 0.0), (1850, 0.10), (1900, 0.42), (1950, 1.3), (1990, 3.2), (2020, 3.6), (2050, 3.2)], year);
    people * a_head * maths::ease(1500.0, 120_000.0, people).max(0.25)
}

/// Floor of shops that are more than the front room of a house.
fn shops_m2(people: f64, year: i32) -> f64 {
    // From memory: a square metre and a half of shop to a head about 2000, a third of it in great
    // stores; from there some of it went out to where one can park.
    let a_head = between(&[(1846, 0.0), (1880, 0.08), (1910, 0.22), (1955, 0.42), (1985, 0.6), (2020, 0.5), (2050, 0.42)], year);
    people * a_head
}

/// What is laid out: its streets with their houses, its yards by their place on the list that was
/// given, its shops and offices, the bridges it built for itself, and how far it reaches.
pub struct Laidout { pub streets: Vec<FirstStreet>, pub kept: Vec<(usize, OldYard)>, pub premises: Vec<Premises>, pub bridges: Vec<Line>, pub reach_m: f64 }

pub fn sample(land: &Land, all: &Catalogue, g: &Givens, day: Day, s: &Sample) -> Laidout {
    const FROM: i32 = 1250;
    let known = Known::of(all, steps(FROM, s.year).into_iter().map(|y| y - behind(y) as i32));
    let a_head = g.get(&ROOMS_A_HEAD);
    let past = Past {
        from: FROM,
        to: s.year,
        people: &|y| people_in(s, y),
        rooms_a_head: &|y| a_head * rooms(y),
        pace: &pace,
        at_once: &at_once,
        behind: &behind,
    };
    let mut roads: Vec<(f64, Option<Line>)> = s
        .roads
        .iter()
        .filter(|l| l.length_m() > 400.0)
        .filter_map(|l| Some((layout::angle_to(s.at, l.at(260.0)?.0), Some(l.clone()))))
        .collect();
    // Where fewer than three come in, the lanes to the next villages lead on.
    let there: Vec<f64> = roads.iter().map(|r| r.0).collect();
    for h in crate::plan::roads_out(s.at, &[], s.chance) {
        let apart = |a: f64| { let d = (a - h).rem_euclid(maths::TAU); d.min(maths::TAU - d) };
        if roads.len() < 4 && there.iter().all(|a| apart(*a) > 0.7) { roads.push((h, None)); }
    }
    let heart = Heart { at: s.at, roads, market: true, quay: crate::place::has_landing(land, s.at), barriers: s.barriers.iter().map(|(l, half)| Laid::new(l.clone(), *half, 0.0)).collect(), kept: s.kept.clone() };
    let yards: Vec<Yard> = s
        .yards
        .iter()
        .map(|y| Yard { year: y.year, what: y.what, m2: y.m2, where_: match y.stands { Stands::Middle => Where::Middle, Stands::Quarter => Where::Quarter, Stands::Edge => Where::Edge, Stands::Water => Where::Water } })
        .collect();
    let ages = Ages { all, g, land, day, known: &known, luck: s.chance.why("its past"), surveyed: false };
    // Offices are built by those who hear of new things first.
    let soon = |y: i32| behind(y) * 0.5;
    let wanted = premises::Wanted {
        floor: &|y| { let p = people_in(s, y); [desks_m2(p, y), shops_m2(p, y)] },
        // One that is drawn stands for two or three, as with houses, and so they are asked for by
        // the piece of a street.
        at_once: &|y| [between(&[(1800, 350.0), (1880, 1400.0), (1920, 5000.0), (1960, 14_000.0), (2000, 26_000.0)], y), between(&[(1850, 1200.0), (1900, 5000.0), (1960, 14_000.0), (2000, 20_000.0)], y)],
        behind: &soon,
    };
    let grown = ages.grow_with(&heart, &past, &yards, Some(&wanted));
    Laidout { streets: grown.streets, kept: grown.kept, premises: grown.premises, bridges: grown.bridges, reach_m: grown.reach_m }
}
