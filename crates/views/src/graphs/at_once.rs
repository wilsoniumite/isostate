//! Graphs of one moment: rankings, a price and its parts, spreads, ages, and dots.

use super::{About, Asking, Plotted, named, place_name};
use crate::key::nice;
use base::*;
use board::Thing;
use record::{At, Figure, MeasureId};
use std::collections::BTreeMap;

fn now_and_then(ask: &Asking) -> Vec<Said> { vec![Said::new("graph.on").with(Arg::Day(ask.to)), Said::new("graph.on").with(Arg::Day(ask.from))] }

// ---------------------------------------------------------------- rankings

/// How many rows a ranking has. Beyond that nobody reads it, and the page has the whole.
const ROWS: usize = 30;

/// The largest first, each with what it had at the beginning beside what it has now.
pub(super) fn ranking(ask: &Asking) -> Plotted {
    let key = ask.spec.measures.first().copied().unwrap_or_default();
    // Without a ware of its own a measure over wares ranks them: all of a town, or all of the
    // region. Works are ranked by the firm they belong to.
    let at = |day: Day| -> BTreeMap<At, f32> { ask.everywhere(key, ask.place(), day).into_iter().collect() };
    let (now, then) = (at(ask.to), at(ask.from));
    let mut rows: Vec<(Said, Option<Thing>, f32, f32)> = if key == "works_makes" {
        firms(ask, &now, &then)
    } else {
        now.iter()
            .map(|(at, v)| {
                let short = match at { At::TownWare(_, w) => At::Ware(*w), _ => *at };
                let (name, of) = place_name(ask.sight, short);
                (name, of, *v, then.get(at).copied().unwrap_or(0.0))
            })
            .collect()
    };
    rows.sort_by(|a, b| b.2.total_cmp(&a.2));
    rows.truncate(ROWS);
    Plotted {
        bars: rows.iter().map(|r| (r.0.clone(), vec![r.2, r.3])).collect(),
        bar_of: rows.iter().map(|r| r.1).collect(),
        unit: unit(ask, key),
        columns: now_and_then(ask),
        ..Plotted::default()
    }
}

fn firms(ask: &Asking, now: &BTreeMap<At, f32>, then: &BTreeMap<At, f32>) -> Vec<(Said, Option<Thing>, f32, f32)> {
    let mut sums: BTreeMap<FirmId, (f32, f32)> = BTreeMap::new();
    let firm = |at: &At| match at {
        At::Works(w) => ask.sight.board.works.get(*w).map(|l| l.firm),
        _ => None,
    };
    for (at, v) in now { if let Some(f) = firm(at) { sums.entry(f).or_default().0 += v; } }
    for (at, v) in then { if let Some(f) = firm(at) { sums.entry(f).or_default().1 += v; } }
    sums.into_iter().filter(|s| s.1.0 > 0.0).map(|(f, (a, b))| (named(Arg::Firm(f)), Some(Thing::Firm(f)), a, b)).collect()
}

fn unit(ask: &Asking, key: &str) -> Option<Unit> { MeasureId::of(key).map(|m| m.unit_at(ask.ware().map_or(ask.place(), At::Ware), &ask.sight.facts)) }

// ---------------------------------------------------------------- parts

/// What one is paying for, now and at the beginning: a bar for each part, and a last one
/// for what the owners get, which is what the price leaves over.
pub(super) fn parts(ask: &Asking) -> Plotted {
    let mut out = Plotted { unit: Some(Unit::PoundsEach), columns: now_and_then(ask), ..Plotted::default() };
    match ask.spec.about {
        About::Land => {
            out.unit = Some(Unit::PoundsAHectare);
            out.columns.truncate(1);
            out.bars = rent(ask);
        }
        About::Works => {
            out.unit = Some(Unit::PoundsAYear);
            out.columns.truncate(1);
            out.bars = works(ask);
        }
        _ => {
            let Some(ware) = ask.ware() else { return out };
            // In one town, the board has the parts as they stand; for the region the record
            // has them for every year.
            if let (Some(town), Some(good)) = (ask.town(), good_of(ask, ware)) {
                let board = &ask.sight.board;
                if town.index() >= board.costs.rows() || town.index() >= board.wares.rows() { return out; }
                let p = board.costs[(town, good)].shown.parts;
                let each = [p.goods, p.fuel, p.wages, p.ground, p.wear, p.waiting, p.carriage];
                out.columns.truncate(1);
                out.bars = ask.spec.measures.iter().zip(each).map(|(m, v)| (part_name(m), vec![v])).collect();
                if let Some(price) = board.wares[(town, ware)].went_for() { left_over(&mut out.bars, &[price.to_f64() as f32]); }
            } else {
                let on = |key: &str, day: Day| Figure::of(key, At::Ware(ware)).and_then(|f| ask.record.value(f, day));
                let known = |day: Day| ask.spec.measures.iter().any(|m| on(m, day).is_some());
                let days: Vec<Day> = [ask.to, ask.from].into_iter().filter(|d| known(*d)).collect();
                out.columns = days.iter().map(|d| Said::new("graph.on").with(Arg::Day(*d))).collect();
                out.bars = ask.spec.measures.iter().map(|m| (part_name(m), days.iter().map(|d| on(m, *d).unwrap_or(0.0)).collect())).collect();
                let prices: Vec<f32> = days.iter().map(|d| on("price", *d).unwrap_or(0.0)).collect();
                left_over(&mut out.bars, &prices);
            }
        }
    }
    out.bars.retain(|b| b.1.iter().any(|v| v.abs() > 1e-9));
    out
}

fn good_of(ask: &Asking, ware: WareId) -> Option<GoodId> {
    match ask.sight.facts.wares.get(ware) {
        Some(facts::Ware::Good(g)) => Some(*g),
        _ => None,
    }
}
fn part_name(measure: &str) -> Said { Said::new(Word::from(format!("measure.{measure}"))) }

/// The price less all its parts. Below nought it says that the makers sell at a loss.
fn left_over(bars: &mut Vec<(Said, Vec<f32>)>, prices: &[f32]) {
    let left = prices.iter().enumerate().map(|(i, p)| if *p > 0.0 { p - bars.iter().map(|b| b.1.get(i).copied().unwrap_or(0.0)).sum::<f32>() } else { 0.0 }).collect();
    bars.push((Said::new("graph.owners_get"), left));
}

/// Sales, work and carriage of a hectare: of one tract, or in the mean of a town's land.
fn rent(ask: &Asking) -> Vec<(Said, Vec<f32>)> {
    let sight = ask.sight;
    let tract = ask.of.iter().find_map(|f| if let At::Tract(t) = f.at { Some(t) } else { None });
    let town = ask.town();
    let mut sums = [0.0f64; 5];
    for (id, line) in sight.board.tracts.iter() {
        let mine = match (tract, town) {
            (Some(t), _) => t == id,
            (None, Some(t)) => line.market == Some(t),
            (None, None) => line.market.is_some(),
        };
        if !mine || line.rent <= 0.0 { continue; }
        let m2 = sight.land.tracts.get(id).map_or(0.0, |t| t.area_m2 as f64);
        for (s, v) in sums.iter_mut().zip(line.rent_parts) { *s += v as f64 * m2; }
        sums[4] += m2;
    }
    if sums[4] <= 0.0 { return Vec::new(); }
    let names = ["graph.rent.sales", "graph.rent.work", "graph.rent.carriage", "graph.rent.else"];
    // Drawn as they add up: what is sold upwards, what it takes downwards.
    names.iter().zip(sums).map(|(n, v)| (Said::new(*n), vec![(v / sums[4]) as f32])).collect()
}

/// What a works sells in a year, and what goes into it by the cheapest way known in its
/// town. Its card has what it really paid.
fn works(ask: &Asking) -> Vec<(Said, Vec<f32>)> {
    let (board, all) = (&ask.sight.board, &ask.sight.facts);
    let Some(w) = ask.of.iter().find_map(|f| if let At::Works(w) = f.at { board.works.get(w) } else { None }) else { return Vec::new() };
    if w.town.index() >= board.costs.rows() || w.town.index() >= board.wares.rows() { return Vec::new(); }
    let months = calendar::DAYS_IN_YEAR as f64 / 30.0;
    let (mut sales, mut parts) = (0.0f64, [0.0f64; 7]);
    for o in &w.makes {
        let Some(good) = all.recipes.get(o.recipe).and_then(|r| r.makes.first()).map(|m| m.0) else { continue };
        let a_year = o.a_month as f64 * months;
        let line = &board.wares[(w.town, all.ware(facts::Ware::Good(good)))];
        sales += a_year * line.went_for().or(line.slow).map_or(0.0, |p| p.to_f64());
        let p = board.costs[(w.town, good)].shown.parts;
        for (s, v) in parts.iter_mut().zip([p.goods, p.fuel, p.wages, p.ground, p.wear, p.waiting, p.carriage]) { *s += v as f64 * a_year; }
    }
    let names = ["cost_goods", "cost_fuel", "cost_wages", "cost_ground", "cost_wear", "cost_waiting", "cost_carriage"];
    let mut bars: Vec<(Said, Vec<f32>)> = names.iter().zip(parts).map(|(n, v)| (part_name(n), vec![v as f32])).collect();
    left_over(&mut bars, &[sales as f32]);
    bars
}

// ---------------------------------------------------------------- spreads

/// How many there are in each class, from the smallest to the largest; and over time the
/// poorest tenth, the middle and the richest tenth. Classes go by ratio: from 10 to 20 is
/// as far as from 100 to 200.
pub(super) fn spread(ask: &Asking) -> Plotted {
    let key = ask.spec.measures.first().copied().unwrap_or_default();
    let mut out = Plotted { unit: unit(ask, key), ..Plotted::default() };
    let rows = weighed(ask, key, ask.to);
    let Some((lo, hi)) = crate::ends::of_values(rows.iter().map(|r| r.0), true, 0.0) else { return out };
    // Two to a doubling is fine enough for incomes and leaves no class of works empty.
    let wide = if hi / lo > 30.0 { 2.0f32 } else if hi / lo > 4.0 { 2.0f32.sqrt() } else { (hi / lo).powf(1.0 / 12.0).max(1.005) };
    let first = nice(lo) / if hi / lo > 4.0 { 2.0 } else { 1.0 };
    let class = |v: f32| ((v / first).ln() / wide.ln()).floor() as i32;
    let mut many: BTreeMap<i32, f32> = (class(lo)..=class(hi)).map(|c| (c, 0.0)).collect();
    for (v, n) in &rows { *many.entry(class(*v)).or_default() += n; }
    let unit = out.unit.unwrap_or(Unit::Count);
    let from = |c: i32| (first * wide.powi(c)) as f64;
    out.bars = many.iter().map(|(c, n)| (Said::new("graph.class").with(Arg::Number(from(*c), unit)).with(Arg::Number(from(*c + 1), unit)), vec![*n])).collect();
    out.columns = vec![Said::new(match key {
        "income" => "graph.people",
        "hands" => "graph.works",
        _ => "graph.towns",
    })];

    let marks = [(0.9, "graph.upper_tenth"), (0.5, "graph.middle"), (0.1, "graph.lower_tenth")];
    let mut lines = marks.map(|m| (Said::new(m.1), Vec::new()));
    for day in days(ask) {
        let mut rows = weighed(ask, key, day);
        rows.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        for (line, (share, _)) in lines.iter_mut().zip(marks) { line.1.push((day, at_share(&rows, share))); }
    }
    out.lines = lines.into();
    out.line_of = vec![None; 3];
    out
}

/// So many days through the time asked for that a spread is worked out for: each of them
/// asks for every place there is.
const DAYS: i32 = 30;
fn days(ask: &Asking) -> Vec<Day> {
    let (from, to) = (ask.from.max(ask.record.first().unwrap_or(ask.from)), ask.to.min(ask.record.last().unwrap_or(ask.to)));
    let years = to.year() - from.year();
    let every = (years / DAYS).max(1);
    let mut out: Vec<Day> = (from.year()..to.year()).filter(|y| y.rem_euclid(every) == 0).map(|y| Day::of(y, Month(11), 31)).filter(|d| *d >= from).collect();
    out.push(to);
    out
}

/// Each value with how many it stands for: people for incomes, one for a works or a town.
fn weighed(ask: &Asking, key: &str, day: Day) -> Vec<(f32, f32)> {
    let sight = ask.sight;
    let of = ask.ware().map_or(At::Region, |w| At::TownWare(record::WHOLE, w));
    let town = ask.town();
    let here = |at: At| match at {
        At::Group(g) => sight.board.groups.get(g).map(|l| l.town),
        At::Works(w) => sight.board.works.get(w).map(|l| l.town),
        // One good's price in all towns is asked about every town, whichever was named.
        _ => town,
    };
    let weights: BTreeMap<At, f32> = ask.spec.measures.get(1).map(|m| ask.everywhere(m, At::Region, day).into_iter().collect()).unwrap_or_default();
    ask.everywhere(key, of, day)
        .into_iter()
        .filter(|(at, v)| *v > 0.0 && (town.is_none() || here(*at) == town) && matches!(at, At::Group(_) | At::Works(_) | At::TownWare(..)))
        .map(|(at, v)| (v, if weights.is_empty() { 1.0 } else { weights.get(&at).copied().unwrap_or(0.0) }))
        .collect()
}

/// The value under which so large a share of a sorted list lies.
fn at_share(rows: &[(f32, f32)], share: f32) -> Option<f32> {
    let all: f32 = rows.iter().map(|r| r.1).sum();
    let mut sum = 0.0;
    rows.iter().find(|r| {
        sum += r.1;
        sum >= all * share && r.1 > 0.0
    })
    .map(|r| r.0)
}

// ---------------------------------------------------------------- ages

/// Women and men by steps of five years, the youngest first.
pub(super) fn ages(ask: &Asking) -> Plotted {
    let living = &ask.sight.board.living;
    let mut many = [[0u64; 2]; 20];
    let town = ask.town();
    for (_, line) in living.iter().filter(|(t, _)| town.is_none_or(|o| o == *t)) {
        for (m, a) in many.iter_mut().zip(line.ages) {
            m[0] += a[0] as u64;
            m[1] += a[1] as u64;
        }
    }
    let name = |i: usize| {
        let years = |n: usize| Arg::Number(n as f64, Unit::Count);
        if i == 19 { Said::new("graph.age_and_over").with(years(95)) } else { Said::new("graph.age").with(years(i * 5)).with(years(i * 5 + 4)) }
    };
    Plotted {
        bars: many.iter().enumerate().map(|(i, m)| (name(i), vec![m[0] as f32, m[1] as f32])).collect(),
        unit: Some(Unit::Count),
        columns: vec![Said::new("graph.women"), Said::new("graph.men")],
        ..Plotted::default()
    }
}

// ---------------------------------------------------------------- dots

/// A dot for each town, one number against another, as large as the town.
pub(super) fn dots(ask: &Asking) -> Plotted {
    let [x, y] = [0, 1].map(|i| ask.spec.measures.get(i).copied().unwrap_or("people"));
    let of = ask.ware().map_or(At::Region, |w| At::TownWare(record::WHOLE, w));
    let by_town = |key: &str| -> BTreeMap<TownId, f32> { ask.everywhere(key, of, ask.to).into_iter().filter_map(|(at, v)| crate::numbers::town_of(at).map(|t| (t, v))).collect() };
    let (xs, ys, size) = (by_town(x), by_town(y), by_town("people"));
    let mut out = Plotted { unit: unit(ask, y), across: unit(ask, x), ..Plotted::default() };
    for (t, x) in xs {
        let Some(y) = ys.get(&t) else { continue };
        out.dots.push((named(Arg::Town(t)), x, *y, size.get(&t).copied().unwrap_or(0.0)));
        out.dot_of.push(Some(Thing::Town(t)));
    }
    out
}
