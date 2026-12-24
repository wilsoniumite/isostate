//! Graphs with the years along their foot: lines, lines from one start, and shares of a
//! whole.

use super::{Asking, LIVES, Plotted, named, place_name};
use base::*;
use board::Thing;
use facts::Ware;
use record::{At, Figure, WHOLE};
use std::collections::BTreeMap;

type Line = Vec<(Day, Option<f32>)>;

/// Whatever was asked for, each line named by what sets it apart from the others: the town
/// where the towns differ, the good where the goods do, the measure where that does.
pub(super) fn lines(ask: &Asking) -> Plotted {
    let mut out = Plotted::default();
    let first = ask.of.first();
    let one_measure = ask.of.iter().all(|f| Some(f.measure) == first.map(|f| f.measure));
    let one_ware = ask.of.iter().all(|f| ware_of(f.at) == first.and_then(|f| ware_of(f.at)));
    for f in ask.of {
        let (place, of) = place_name(ask.sight, short(f.at, one_ware && ask.of.len() > 1));
        let name = if one_measure { place } else { Said::new("graph.name_of").with(Arg::Phrase(f.measure.measure().word())).with(place_arg(&place)) };
        out.lines.push((name, ask.cut(*f)));
        out.line_of.push(of);
    }
    out.unit = first.map(|f| f.measure.unit_at(f.at, &ask.sight.facts));
    out
}

fn ware_of(at: At) -> Option<WareId> {
    match at {
        At::Ware(w) | At::TownWare(_, w) | At::Between(_, _, w) => Some(w),
        _ => None,
    }
}
/// Coal in Blackford is "Blackford" among other towns' coal, and the region is the region.
fn short(at: At, one_ware: bool) -> At {
    match at {
        At::TownWare(t, _) if one_ware => At::Town(t),
        At::Ware(_) if one_ware => At::Region,
        _ => at,
    }
}
fn place_arg(place: &Said) -> Arg { place.args.first().cloned().unwrap_or(Arg::Phrase(Word::new("graph.region"))) }

/// Each line set to a hundred at the start. A good that nobody sold then begins on the
/// first day it was sold: it stands at a hundred there, and its name is the same.
pub(super) fn from_one_start(ask: &Asking) -> Plotted {
    let key = ask.spec.measures.first().copied().unwrap_or("price");
    let mut out = Plotted { unit: Some(Unit::Count), ..Plotted::default() };
    for f in ask.of {
        // Whatever the good was asked with, it is this measure that is compared.
        let at = match (key, f.at) {
            ("hours_in", At::TownWare(_, w)) => At::Ware(w),
            _ => f.at,
        };
        let Some(figure) = Figure::of(key, at) else { continue };
        let line = ask.cut(figure);
        // The mean of the first year known, so that one dear month does not tilt it all.
        let Some(first) = line.iter().find(|p| p.1.is_some_and(|v| v > 0.0)).map(|p| p.0) else { continue };
        let year: Vec<f32> = line.iter().filter(|p| p.0 >= first && p.0 < first + calendar::DAYS_IN_YEAR).filter_map(|p| p.1).filter(|v| *v > 0.0).collect();
        let start = year.iter().sum::<f32>() / year.len().max(1) as f32;
        let (name, of) = place_name(ask.sight, at);
        out.lines.push((name, line.into_iter().map(|(d, v)| (d, v.map(|v| v / start * 100.0))).collect()));
        out.line_of.push(of);
    }
    out
}

// ---------------------------------------------------------------- shares

/// How many parts stand by themselves in a picture of shares. The rest are one part.
const PARTS: usize = 7;

pub(super) fn shares(ask: &Asking) -> Plotted {
    let one = ask.spec.measures.first().copied().unwrap_or_default();
    let mut parts: Vec<(Said, Option<Thing>, Line)> = match one {
        "living_people" => (0..LIVES.len() as u8).map(|k| (named(Arg::Phrase(Word::new(LIVES[k as usize]))), None, ask.line(one, At::Living(ask.town().unwrap_or(WHOLE), k)))).collect(),
        "workers" => trades(ask),
        "used" => fuels(ask),
        "bought_by_people" if ask.spec.measures.len() == 1 => spending(ask),
        // Several measures, each a part of the whole: at a town, for a good, or everywhere.
        _ => {
            let at = if one.starts_with("bought_by") { ask.ware().map_or(At::Region, At::Ware) } else { ask.place() };
            ask.spec.measures.iter().map(|m| (Said::new(measure_word(m)), None, ask.line(m, at))).collect()
        }
    };
    parts.retain(|p| p.2.iter().any(|v| v.1.is_some_and(|v| v > 0.0)));
    let mut out = Plotted { unit: Some(Unit::Share), ..Plotted::default() };
    // What the whole was on each day. A day on which nothing at all is known stays a gap.
    let mut whole: BTreeMap<Day, f32> = BTreeMap::new();
    for (_, _, line) in &parts {
        for (d, v) in line { if let Some(v) = v { *whole.entry(*d).or_default() += v.max(0.0); } }
    }
    for (name, of, line) in gathered(parts) {
        let mut at: BTreeMap<Day, f32> = line.into_iter().filter_map(|(d, v)| v.map(|v| (d, v.max(0.0)))).collect();
        // Shares lie on one another, so each part has a figure on every day, if only nought.
        out.lines.push((name, whole.iter().map(|(d, all)| (*d, (*all > 0.0).then(|| at.remove(d).unwrap_or(0.0) / all))).collect()));
        out.line_of.push(of);
    }
    out
}

fn measure_word(key: &str) -> Word { Word::from(format!("measure.{key}")) }

/// The parts that were largest at any time by themselves, in the order given, and the rest
/// as one.
fn gathered(parts: Vec<(Said, Option<Thing>, Line)>) -> Vec<(Said, Option<Thing>, Line)> {
    if parts.len() <= PARTS + 1 { return parts; }
    let size = |l: &Line| l.iter().filter_map(|p| p.1).fold(0.0, f32::max);
    let mut order: Vec<(usize, f32)> = parts.iter().enumerate().map(|(i, p)| (i, size(&p.2))).collect();
    order.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let kept: Vec<usize> = order.iter().take(PARTS).map(|o| o.0).collect();
    let mut rest: BTreeMap<Day, f32> = BTreeMap::new();
    let mut out = Vec::new();
    for (i, p) in parts.into_iter().enumerate() {
        if kept.contains(&i) { out.push(p); continue; }
        for (d, v) in p.2 { if let Some(v) = v { *rest.entry(d).or_default() += v.max(0.0); } }
    }
    out.push((Said::new("graph.the_rest"), None, rest.into_iter().map(|(d, v)| (d, Some(v))).collect()));
    out
}

fn ware_at(ask: &Asking, w: WareId) -> At { ask.town().map_or(At::Ware(w), |t| At::TownWare(t, w)) }

/// People by the trade they work in.
fn trades(ask: &Asking) -> Vec<(Said, Option<Thing>, Line)> {
    let all = &ask.sight.facts;
    all.trades.ids().map(|t| (named(Arg::Trade(t)), Some(Thing::Trade(t)), ask.line("workers", ware_at(ask, all.ware(Ware::Hours(t)))))).collect()
}

/// What is burnt, by the heat in it: a tonne of peat is not a tonne of oil.
fn fuels(ask: &Asking) -> Vec<(Said, Option<Thing>, Line)> {
    let all = &ask.sight.facts;
    all.goods
        .iter()
        .filter_map(|(id, g)| g.burns.map(|b| (id, b.mj as f32)))
        .filter(|f| f.1 > 0.0)
        .map(|(id, mj)| {
            let mut line = ask.line("used", ware_at(ask, all.ware(Ware::Good(id))));
            for p in &mut line { p.1 = p.1.map(|v| v * mj); }
            (named(Arg::Good(id)), Some(Thing::Good(id)), line)
        })
        .collect()
}

/// What households spend, by the want it goes on. A good that serves several counts for
/// each by how well it does; rooms are bought like bread.
fn spending(ask: &Asking) -> Vec<(Said, Option<Thing>, Line)> {
    let all = &ask.sight.facts;
    let mut by_want: Vec<BTreeMap<Day, f32>> = vec![BTreeMap::new(); all.wants.len()];
    let home = all.want("room").map(|w| vec![(w, 1.0)]).unwrap_or_default();
    for (w, ware) in all.wares.iter() {
        let serves: Vec<(WantId, f64)> = match ware {
            Ware::Good(g) => all.goods[*g].serves.clone(),
            Ware::Room(_) => home.clone(),
            _ => continue,
        };
        // Units of different wants cannot be weighed against each other, so each is taken
        // beside what is enough of it.
        let worth: Vec<(WantId, f64)> = serves.iter().filter_map(|(k, n)| all.wants.get(*k).map(|x| (*k, n / x.enough.max(1e-9)))).collect();
        let sum: f64 = worth.iter().map(|s| s.1).sum();
        if sum <= 0.0 { continue; }
        for (d, v) in ask.line("bought_by_people", At::Ware(w)) {
            let Some(v) = v else { continue };
            for (k, n) in &worth { *by_want[k.index()].entry(d).or_default() += v * (n / sum) as f32; }
        }
    }
    let mut order: Vec<WantId> = all.wants.ids().collect();
    order.sort_by_key(|w| all.wants[*w].order);
    order.into_iter().map(|w| (named(Arg::Want(w)), Some(Thing::Want(w)), std::mem::take(&mut by_want[w.index()]).into_iter().map(|(d, v)| (d, Some(v))).collect())).collect()
}
