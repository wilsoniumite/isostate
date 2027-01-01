//! The ways: what passes on them, what kinds they are and since when, how full, who trades
//! with whom, and how many hours it takes from a town to everywhere.

use crate::colour::{self, Inks, Shades};
use crate::folk::{Arc, arcs};
use crate::goods::{on_ways, over_open_ground, sent, strands};
use crate::journeys::{Leg, legs};
use crate::lay::{Laid, THINNEST, ground_layer, nearness, top_of, wide};
use crate::numbers::shown;
use crate::places::link_at;
use crate::streams::{Load, gather};
use crate::{Asked, ends, key};
use base::*;
use board::Thing;
use facts::Medium;
use land::Land;
use record::{ALL, At};
use scene::{Colour, FlowLine, Layer};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};
use std::sync::{self, Mutex};
use ways::PieceWhat;

// ---------------------------------------------------------------- kinds of way

const KINDS: [&str; 5] = ["view.way.road", "view.way.canal", "view.way.rail", "view.way.water", "view.way.pipe"];

fn kind_of(medium: Medium) -> usize {
    match medium {
        Medium::Road => 0,
        Medium::Canal => 1,
        Medium::Rail => 2,
        Medium::River | Medium::Sea => 3,
        Medium::Pipe | Medium::Wire | Medium::Air => 4,
    }
}
/// Brown earth, green-blue canals, black iron, blue water, plum for what runs in a pipe.
fn kind_ink(kind: usize, solid: f32) -> Colour {
    colour::hex([0x9a5f33, 0x1f8f8a, 0x2b2724, 0x3f77b5, 0x8a5aa5][kind.min(4)], solid)
}

/// Links standing on the day, narrowed to a kind of way if one is chosen, with their kind.
fn standing<'b>(asked: &'b Asked) -> impl Iterator<Item = (LinkId, &'b ways::Link, WayKindId)> + 'b {
    let sight = asked.sight;
    let day = asked.day;
    sight
        .ways
        .links
        .iter()
        .filter(move |(_, l)| l.opened <= day && l.closed.is_none_or(|c| c > day))
        .map(move |(id, l)| (id, l, sight.ways.kind_on(id, day).unwrap_or(l.kind)))
        .filter(move |(_, _, k)| asked.chosen.way_kind.is_none_or(|w| w == *k))
}

fn medium(asked: &Asked, kind: WayKindId) -> Medium { asked.sight.facts.way_kinds.get(kind).map_or(Medium::Road, |k| k.medium) }

/// Lines for loads that have no direction, each with the ink of the link that leads it.
fn streams(asked: &Asked, loads: &[Load], ink: &dyn Fn(LinkId) -> Colour) -> Vec<FlowLine> {
    gather(&asked.sight.ways, loads, false, asked.metres_a_point)
        .into_iter()
        .map(|s| FlowLine { line: s.line, wide: s.wide, colour: ink(s.of), moving: false, arc: false, of: Some(Thing::Link(s.of)) })
        .collect()
}

/// A ferry is a piece of a road, and by its look on a map one would drive over the sea there.
const FERRY: u32 = 0x86c5dd;

/// The ferries on these links laid over their lines, those that are long enough to be seen, and their word in the key.
fn ferries(asked: &Asked, loads: &[Load], solid: f32, key: &mut crate::KeyCard) -> Vec<FlowLine> {
    let mut lines = Vec::new();
    for l in loads {
        let link = &asked.sight.ways.links[l.link];
        for p in link.pieces.iter().filter(|p| p.what == PieceWhat::Ferry && (p.to_m - p.from_m) as f64 > l.wide as f64 * asked.metres_a_point) {
            lines.push(FlowLine { line: part(&link.line, p.from_m as f64, p.to_m as f64), wide: [l.wide; 2], colour: colour::hex(FERRY, solid), moving: false, arc: false, of: Some(Thing::Link(l.link)) });
        }
    }
    let named = (Said::new("view.way.ferry"), colour::hex(FERRY, 1.0));
    if !lines.is_empty() && !key.kinds.contains(&named) { key.kinds.push(named); }
    lines
}

/// So much of a line, from so many metres along it to so many.
fn part(line: &Line, from_m: f64, to_m: f64) -> Vec<Spot> {
    let mut out: Vec<Spot> = line.at(from_m).map(|a| a.0).into_iter().collect();
    let mut along = 0.0;
    for w in line.0.windows(2) {
        along += w[0].far(w[1]);
        if along > from_m && along < to_m { out.push(w[1]); }
    }
    out.extend(line.at(to_m).map(|a| a.0));
    out
}

/// Every way as wide as its load, all goods or one, on a kind of way or on all.
pub(crate) fn traffic(asked: &Asked) -> Laid {
    let sight = asked.sight;
    let mut key = key::bare(asked);
    let closer = nearness(asked);
    let pounds = asked.chosen.count == crate::Count::Pounds;
    // One good, or the worth of all: what is sent from town to town, laid on the ways that it takes. What a farmer brings to his own market is no such trade, and counts only in tonnes.
    let one = asked.good().zip(asked.chosen.ware);
    if one.is_some() || pounds {
        let mut rows = match one { Some((_, ware)) => sent(asked, if pounds { "sent_value" } else { "sent" }, ware), None => sent(asked, "trade", ALL) };
        if let Some((good, _)) = one.filter(|_| !pounds) {
            let weight = sight.facts.goods.get(good).map_or(1.0, |g| g.weight_t) as f32;
            for r in &mut rows { r.2 *= weight; }
        }
        let mut on = on_ways(asked, &rows);
        if let Some(only) = asked.chosen.way_kind {
            for (i, both) in on.by_link.iter_mut().enumerate() {
                if sight.ways.links[LinkId::new(i)].kind != only { *both = [0.0; 2]; }
            }
            on.open.clear();
        }
        let top = top_of(on.loads(), 12);
        let (lines, share) = strands(asked, &on, top);
        if lines.is_empty() { return Laid::nothing(asked); }
        key.unit = if pounds { Unit::PoundsAYear } else { Unit::TonnesAYear };
        key.sizes = key.unit;
        key.shown = Some(share.min(1.0));
        key.widths = key::three_sizes(top).map(|v| (wide(v, top, closer), v)).to_vec();
        if !on.open.is_empty() { key.kinds.push((Said::new("view.kind.open_ground"), over_open_ground(1.0))); }
        return Laid { layers: vec![Layer::Flows { lines }], key, towns: Vec::new() };
    }
    // All goods: what the record has for the day.
    let Some(shown) = shown(asked, asked.view()) else { return Laid::nothing(asked) };
    let rows: Vec<(LinkId, f32, f64, usize)> = standing(asked)
        .filter_map(|(id, l, k)| Some((id, shown.level.get(At::Link(id)).filter(|v| *v > 0.0)?, l.length_m, kind_of(medium(asked, k)))))
        .collect();
    let top = top_of(rows.iter().map(|r| r.1), 12);
    let all_km: f64 = rows.iter().map(|r| r.1 as f64 * r.2).sum();
    let mut drawn_km = 0.0;
    let (mut lines, mut over_water) = (Vec::new(), Vec::new());
    // Kind by kind, so that a stream of carts does not run on along the rails.
    for kind in 0..KINDS.len() {
        let loads: Vec<Load> = rows
            .iter()
            .filter(|r| r.3 == kind && wide(r.1, top, closer) >= THINNEST)
            .map(|r| Load { link: r.0, forth: true, much: r.1, wide: wide(r.1, top, closer), aside_m: 0.0 })
            .collect();
        if loads.is_empty() { continue; }
        drawn_km += rows.iter().filter(|r| r.3 == kind && wide(r.1, top, closer) >= THINNEST).map(|r| r.1 as f64 * r.2).sum::<f64>();
        lines.extend(streams(asked, &loads, &|_| kind_ink(kind, 0.92)));
        key.kinds.push((Said::new(KINDS[kind]), kind_ink(kind, 1.0)));
        over_water.extend(ferries(asked, &loads, 0.95, &mut key));
    }
    lines.extend(over_water);
    if lines.is_empty() { return Laid::nothing(asked); }
    // Marks move along the ways where the most passes, and say that this is not a map of
    // roads but of what goes on them.
    for l in &mut lines { l.moving = l.wide[0].max(l.wide[1]) > 3.0; }
    key.unit = shown.level.unit;
    key.sizes = key.unit;
    key.shown = (all_km > 0.0).then_some((drawn_km / all_km) as f32);
    key.widths = key::three_sizes(top).map(|v| (wide(v, top, closer), v)).to_vec();
    Laid { layers: vec![Layer::Flows { lines }], key, towns: Vec::new() }
}

/// Load against what a way can carry: wide where much passes, dark where it is full.
pub(crate) fn full(asked: &Asked) -> Laid {
    let Some(shown) = shown(asked, asked.view()) else { return Laid::nothing(asked) };
    let load = |l: &ways::Link| l.tonnes[0] + l.tonnes[1] + (l.people[0] + l.people[1]) * 0.1;
    let rows: Vec<(LinkId, f32, f32)> = standing(asked).filter_map(|(id, l, _)| Some((id, shown.level.get(At::Link(id))?, load(l)))).filter(|r| r.1 > 0.0).collect();
    if rows.is_empty() { return Laid::nothing(asked); }
    // From empty to full. What is over full stays at the darkest.
    let ends = (0.0, 1.0);
    let shades = Shades::new(asked.view().hooks.inks, ends, false);
    let top = top_of(rows.iter().map(|r| r.2), 12);
    let closer = nearness(asked);
    let lines = rows
        .iter()
        .filter_map(|(id, full, load)| {
            // A lane that is stuck is worth seeing however little it carries.
            let w = wide(*load, top, closer).max(if *full > 0.5 { 2.0 } else { 0.0 });
            let line = crate::lay::thinned(&asked.sight.ways.links[*id].line.0, asked.metres_a_point);
            (w >= THINNEST).then(|| FlowLine { line, wide: [w, w], colour: shades.mark(*full), moving: false, arc: false, of: Some(Thing::Link(*id)) })
        })
        .collect();
    let mut key = key::bare(asked);
    key::scale(&mut key, &shades, ends, false, Unit::Share);
    Laid { layers: vec![Layer::Flows { lines }], key, towns: Vec::new() }
}

/// The ways by kind; with one kind chosen, by the year they were built. What was there
/// before anybody built is left out: a river has no year.
pub(crate) fn kinds(asked: &Asked) -> Laid {
    let ways = &asked.sight.ways;
    let rows: Vec<(LinkId, usize, f32)> = standing(asked)
        .filter(|(id, _, _)| !ways.is_natural(*id))
        .map(|(id, l, k)| (id, kind_of(medium(asked, k)), l.kind_since(asked.day).year() as f32))
        .collect();
    if rows.is_empty() { return Laid::nothing(asked); }
    let closer = nearness(asked).sqrt();
    // Rails and canals stand out among the roads, which are many.
    let width = |kind: usize| closer * [1.1, 2.4, 2.4, 1.4, 1.4][kind.min(4)];
    let mut key = key::bare(asked);
    let load = |r: &(LinkId, usize, f32)| Load { link: r.0, forth: true, much: width(r.1), wide: width(r.1), aside_m: 0.0 };
    let (mut lines, mut over_water) = (Vec::new(), Vec::new());
    if asked.chosen.way_kind.is_some() {
        let Some((lo, hi)) = ends::of_values(rows.iter().map(|r| r.2), false, 0.0) else { return Laid::nothing(asked) };
        let ends = (lo.min(hi - 1.0), hi);
        // The oldest darkest, as on an old map the first lines are drawn over most often.
        let ink = |year: f32| colour::solid(colour::ink(Inks::Amount(2), ends.0 + ends.1 - year, ends, false), 0.95);
        let mut by_year: BTreeMap<i32, Vec<Load>> = BTreeMap::new();
        for r in &rows { by_year.entry(r.2 as i32).or_default().push(load(r)); }
        for (year, loads) in &by_year { lines.extend(streams(asked, loads, &|_| ink(*year as f32))); }
        key.unit = Unit::Year;
        key.ends = Some(ends);
        key.steps = key::round_steps(ends, false).into_iter().filter(|y| y.fract() == 0.0).map(|y| (y, ink(y))).collect();
    } else {
        for kind in 0..KINDS.len() {
            let loads: Vec<Load> = rows.iter().filter(|r| r.1 == kind).map(load).collect();
            if loads.is_empty() { continue; }
            lines.extend(streams(asked, &loads, &|_| kind_ink(kind, 0.95)));
            key.kinds.push((Said::new(KINDS[kind]), kind_ink(kind, 1.0)));
            over_water.extend(ferries(asked, &loads, 1.0, &mut key));
        }
        lines.extend(over_water);
        key.unit = Unit::Kilometres;
    }
    Laid { layers: vec![Layer::Flows { lines }], key, towns: Vec::new() }
}

/// What lies in the streets of the towns: one line beside the other in each of them.
pub(crate) fn in_the_streets(asked: &Asked) -> Laid {
    let sight = asked.sight;
    // Flame, spark, voice, water, what comes after it, and warmth.
    const INKS: [u32; 7] = [0xd9772b, 0xe2b714, 0x8a5aa5, 0x3f77b5, 0x7a5a3c, 0x2b2724, 0xb03a48];
    let mut builds: Vec<BuildId> = sight.board.nets.iter().map(|n| n.build).collect();
    builds.sort_unstable();
    builds.dedup();
    let ink = |build: BuildId| {
        let good = sight.facts.goods.iter().find(|(_, g)| g.laid_as == Some(build)).map(|g| g.1);
        let of = match good.map(|g| g.travels) {
            Some(facts::Travels::Pipe) => 0,
            Some(facts::Travels::Wire) => 1,
            Some(facts::Travels::Never) => 6,
            Some(_) => 2,
            // What nobody buys by the home, the council has laid: first what comes, then what goes.
            None => 3 + builds.iter().filter(|b| !sight.facts.goods.iter().any(|(_, g)| g.laid_as == Some(**b))).position(|b| *b == build).unwrap_or(0).min(2),
        };
        colour::hex(INKS[of], 0.95)
    };
    let closer = nearness(asked).sqrt();
    let mut key = key::bare(asked);
    let mut lines = Vec::new();
    for (n, build) in builds.iter().enumerate() {
        for net in sight.board.nets.iter().filter(|l| l.build == *build) {
            for id in &net.streets {
                let Some(s) = sight.land.streets.get(*id) else { continue };
                // Each a little beside the others, so that all can be seen where all lie.
                let aside = (n as f64 - (builds.len() - 1) as f64 / 2.0) * 2.5 * asked.metres_a_point;
                let line: Vec<Spot> = s.line.0.iter().enumerate().map(|(i, p)| {
                    let (a, b) = (s.line.0[i.saturating_sub(1)], s.line.0[(i + 1).min(s.line.0.len() - 1)]);
                    if a == b { return *p; }
                    p.step(maths::atan2(b.y as f64 - a.y as f64, b.x as f64 - a.x as f64) + maths::PI / 2.0, aside)
                }).collect();
                let w = 1.6 * closer;
                lines.push(FlowLine { line, wide: [w, w], colour: ink(*build), moving: false, arc: false, of: Some(Thing::Street(*id)) });
            }
        }
        key.kinds.push((Said::new("view.streets.of").with(Arg::Build(*build)), ink(*build)));
    }
    if lines.is_empty() { return Laid::nothing(asked); }
    key.unit = Unit::Kilometres;
    Laid { layers: vec![Layer::Flows { lines }], key, towns: Vec::new() }
}

pub(crate) fn says_way(asked: &Asked, at: Spot) -> Option<Said> {
    let (id, l) = link_at(asked, at)?;
    let kind = asked.sight.ways.kind_on(id, asked.day).unwrap_or(l.kind);
    let full = asked.sight.ways.full(id, &asked.sight.facts);
    let natural = asked.sight.ways.is_natural(id);
    let along = l.line.nearest(at).map_or(0.0, |n| n.1 as f32);
    let ferry = l.pieces.iter().any(|p| p.what == PieceWhat::Ferry && (p.from_m..=p.to_m).contains(&along));
    let said = Said::new(if natural { "view.says.water_way" } else if ferry { "view.says.ferry" } else { "view.says.way" })
        .with(Arg::WayKind(kind))
        .with(Arg::Number((l.tonnes[0] + l.tonnes[1]) as f64 * rate::YEAR, Unit::Tonnes))
        .with(Arg::Number(full, Unit::Share));
    Some(if natural { said } else { said.with(Arg::Year(l.kind_since(asked.day).year())) })
}

// ---------------------------------------------------------------- trade between towns

/// Arcs between towns by the worth of what they send each other, all goods or one. The
/// wide end stands at the town that sells more.
pub(crate) fn trade(asked: &Asked) -> Laid {
    let board = &asked.sight.board;
    let rows = match asked.chosen.ware {
        Some(ware) => sent(asked, "sent_value", ware),
        None => sent(asked, "trade", ALL),
    };
    // For each pair what went from the first to the second, and back.
    let mut pairs: BTreeMap<(TownId, TownId), [f32; 2]> = BTreeMap::new();
    for (a, b, v) in rows {
        let (pair, side) = if a < b { ((a, b), 0) } else { ((b, a), 1) };
        pairs.entry(pair).or_default()[side] += v;
    }
    let mut sums: BTreeMap<TownId, f32> = BTreeMap::new();
    let all: Vec<Arc> = pairs
        .iter()
        .filter_map(|((a, b), v)| {
            *sums.entry(*a).or_default() += v[0] + v[1];
            *sums.entry(*b).or_default() += v[0] + v[1];
            let (from, to) = if v[0] >= v[1] { (*a, *b) } else { (*b, *a) };
            Some(Arc { from: board.towns.get(from)?.middle, to: board.towns.get(to)?.middle, much: v[0] + v[1], ink: colour::loads(0.8), of: Some(Thing::Town(from)) })
        })
        .collect();
    if all.is_empty() { return Laid::nothing(asked); }
    let mut laid = Laid::new(asked, Vec::new());
    let layer = arcs(asked, all, &mut laid.key);
    laid.layers.push(layer);
    laid.key.unit = Unit::PoundsAYear;
    laid.key.sizes = laid.key.unit;
    laid.towns = sums.into_iter().collect();
    laid
}

// ---------------------------------------------------------------- hours from here

/// Hours on foot for a kilometre of open ground, where nobody has told what a pack horse
/// takes; and metres climbed in the time of an hour, an old walker's rule (W. W. Naismith,
/// 1892).
const ON_FOOT_H_KM: f32 = 0.25;
const CLIMBED_IN_AN_HOUR_M: f32 = 600.0;

/// The last answer: a pointer asks for it many times, and it takes some milliseconds.
static HOURS: Mutex<Option<((TownId, Day, u64), sync::Arc<Vec<f32>>)>> = Mutex::new(None);

/// Hours from a town to every tract: with whatever goes to the other towns, and from there
/// or from any road on the way on foot. A train is left only where it stops.
fn hours_from(asked: &Asked, town: TownId) -> sync::Arc<Vec<f32>> {
    let sight = asked.sight;
    let name = (town, sight.day, ends::history_until(asked.record, sight.day));
    if let Ok(last) = HOURS.lock() {
        if let Some((n, hours)) = last.as_ref() { if *n == name { return hours.clone(); } }
    }
    let land: &Land = &sight.land;
    let mut best = vec![f32::INFINITY; land.tracts.len()];
    // Tenths of a second, so that the queue can put them in order.
    let ticks = |h: f32| (h * 36_000.0).min(u32::MAX as f32 / 2.0) as u32;
    let mut queue: BinaryHeap<Reverse<(u32, TractId)>> = BinaryHeap::new();
    let mut set_down = |at: Spot, h: f32, best: &mut Vec<f32>| {
        if let Some(t) = land.tract_at(at) {
            if h < best[t.index()] {
                best[t.index()] = h;
                queue.push(Reverse((ticks(h), t)));
            }
        }
    };
    if let Some(line) = sight.board.towns.get(town) { set_down(line.middle, 0.0, &mut best); }
    let open = sight.board.rates.open.hours_km as f32;
    let open = if open > 0.0 { open } else { ON_FOOT_H_KM };
    let from = sight.board.towns.get(town).map(|l| l.node);
    if let Some(routes) = sight.board.routes.get(town) {
        for (there, route) in routes.people.iter() {
            let (Some(route), Some(line)) = (route, sight.board.towns.get(there)) else { continue };
            if line.gone.is_some() { continue; }
            set_down(line.middle, route.hours, &mut best);
            // The hours of a journey are shared out over its kilometres by how fast each kind
            // of way is, and made to add up to what the whole takes.
            let legs: Vec<(Leg, f32)> = from
                .map(|from| legs(&sight.ways, route, from, line.node))
                .unwrap_or_default()
                .into_iter()
                .map(|leg| {
                    (leg, match leg {
                        Leg::Link(id, _) => {
                            let l = &sight.ways.links[id];
                            sight.board.rates.by_kind.get(l.kind).map_or(0.0, |r| r.hours_km as f32).max(0.005) * (l.to_go_m() / 1000.0) as f32
                        }
                        Leg::Open(a, b) => open * (sight.ways.over_open(a, b).length_m() / 1000.0) as f32,
                    })
                })
                .collect();
            let all: f32 = legs.iter().map(|l| l.1).sum();
            if all <= 0.0 { continue; }
            let mut hour = 0.0;
            for (leg, pace) in legs {
                let takes = pace / all * route.hours;
                // Over open ground one spreads out from wherever one is, which is reckoned below.
                let Leg::Link(id, forth) = leg else { hour += takes; continue };
                let l = &sight.ways.links[id];
                // One can step down anywhere from a coach or a barge, not from a train.
                if matches!(medium(asked, l.kind), Medium::Road | Medium::Canal | Medium::River) {
                    let stops = (l.length_m / 1500.0).ceil().max(1.0) as usize;
                    for s in 0..=stops {
                        let along = s as f64 / stops as f64;
                        let on_line = if forth { along } else { 1.0 - along };
                        if let Some((at, _)) = l.line.at(on_line * l.length_m) { set_down(at, hour + takes * along as f32, &mut best); }
                    }
                }
                hour += takes;
            }
        }
    }
    while let Some(Reverse((t, id))) = queue.pop() {
        let here = best[id.index()];
        if t > ticks(here) { continue; }
        let tract = &land.tracts[id];
        for b in &tract.beside {
            let next = &land.tracts[b.tract];
            if next.is_water() { continue; }
            let up = (next.height_m - tract.height_m).max(0.0);
            let h = here + tract.middle.far(next.middle) as f32 / 1000.0 * open + up / CLIMBED_IN_AN_HOUR_M;
            if h < best[b.tract.index()] {
                best[b.tract.index()] = h;
                queue.push(Reverse((ticks(h), b.tract)));
            }
        }
    }
    for h in &mut best { if !h.is_finite() { *h = f32::NAN; } }
    let best = sync::Arc::new(best);
    if let Ok(mut last) = HOURS.lock() { *last = Some((name, best.clone())); }
    best
}

/// Lines of equal time from the chosen town, closer together where the going is slow.
pub(crate) fn hours(asked: &Asked) -> Laid {
    let Some(town) = asked.chosen.town else { return Laid::nothing(asked) };
    let values = hours_from(asked, town);
    let Some((_, far)) = ends::of_values(values.iter().copied(), false, 0.02) else { return Laid::nothing(asked) };
    let steps = steps_of_hours(far);
    let last = steps.last().copied().unwrap_or(far).max(far);
    let ends = (0.0, last);
    let shades = Shades::new(asked.view().hooks.inks, ends, false);
    let mut key = key::bare(asked);
    key.unit = Unit::Hours;
    key.ends = Some(ends);
    key.steps = steps.iter().map(|h| (*h, shades.of(*h))).collect();
    let towns = asked
        .sight
        .board
        .towns_alive()
        .filter_map(|(t, l)| Some((t, *values.get(asked.sight.land.tract_at(l.middle)?.index())?)))
        .filter(|t| t.1.is_finite())
        .collect();
    let tint = ground_layer(&values, &shades, 600.0);
    let lines = Layer::Contours { by_tract: values.to_vec(), steps, colour: colour::charcoal(0.85) };
    Laid { layers: vec![tint, lines], key, towns }
}

/// Whole hours while a day is enough, and then days: the lines one would really speak of.
fn steps_of_hours(far: f32) -> Vec<f32> {
    let every = [0.25, 0.5, 1.0, 2.0, 3.0, 6.0, 12.0, 24.0, 48.0, 120.0].into_iter().find(|s| far / s <= 9.0).unwrap_or(240.0);
    (1..=10).map(|i| i as f32 * every).take_while(|h| *h <= far * 1.02).collect()
}

pub(crate) fn says_hours(asked: &Asked, at: Spot) -> Option<Said> {
    let town = asked.chosen.town?;
    let hours = *hours_from(asked, town).get(asked.sight.land.tract_at(at)?.index())?;
    hours.is_finite().then(|| Said::new("view.says.hours").with(Arg::Number(hours as f64, Unit::Hours)).with(Arg::Town(town)))
}
