//! Who makes a good, and where it goes: along the ways it really takes, gathered into
//! streams, with a ring where it is used up.

use crate::colour::{self, Shades};
use crate::lay::{self, LARGEST_DISC, Laid, THINNEST, across, nearness, top_of, wide};
use crate::journeys::{Leg, legs};
use crate::numbers::{fetch, shown};
use crate::places::{NEAR_POINTS, says_number};
use crate::streams::{Load, aside, gather};
use crate::{Asked, ends, key};
use base::*;
use board::{Thing, WorksState};
use record::{At, MeasureId, WHOLE};
use scene::{Colour, Disc, FlowLine, Layer};
use std::collections::BTreeMap;

/// From here on, metres to a point, a town is wide enough for its works to be told apart.
const WORKS_FROM_M: f64 = 220.0;

/// A disc for each town by what it makes, inked by how much that is for each head there;
/// near by, a square on each works and mine that makes it.
pub(crate) fn who_makes(asked: &Asked) -> Laid {
    let (Some(good), Some(shown)) = (asked.good(), shown(asked, asked.view())) else { return Laid::nothing(asked) };
    let sight = asked.sight;
    let rows: Vec<(TownId, f32)> = shown.level.towns().filter(|r| r.1 > 0.0).collect();
    if rows.is_empty() { return Laid::nothing(asked); }
    let mut key = key::bare(asked);
    let Some((ends, ratio)) = ends::ends(asked, asked.view(), &shown.level) else { return Laid::nothing(asked) };
    let shades = Shades::new(asked.view().hooks.inks, ends, ratio);
    let top = top_of(rows.iter().map(|r| r.1), 3);
    key.unit = shown.level.unit;
    key.sizes = key.unit;
    key.discs = key::three_sizes(top).map(|v| (across(v, top, LARGEST_DISC), v)).to_vec();

    let near = asked.metres_a_point < WORKS_FROM_M;
    let discs = rows
        .iter()
        .filter_map(|(t, v)| {
            let ink = colour::solid(shades.of(*v), if near { 0.3 } else { 0.86 });
            Some(Disc { at: sight.board.towns.get(*t)?.middle, across: across(*v, top, LARGEST_DISC), square: false, ring: near, colour: ink, of: Some(Thing::Town(*t)) })
        })
        .filter(|d| d.across >= 1.5)
        .collect();
    let mut layers = vec![Layer::Discs { discs }];

    if near {
        let works = makers(asked, good);
        let squares = works
            .iter()
            .map(|m| {
                let ink = if m.dug { colour::charcoal(0.92) } else { colour::solid(shades.of(ends.1), 0.94) };
                Disc { at: m.at, across: (across(m.a_year, top, LARGEST_DISC) * AS_LARGE).max(4.0), square: true, ring: false, colour: ink, of: Some(m.of) }
            })
            .collect();
        layers.push(Layer::Discs { discs: squares });
        if works.iter().any(|w| !w.dug) { key.kinds.push((Said::new("view.kind.works"), colour::solid(shades.of(ends.1), 1.0))); }
        if works.iter().any(|w| w.dug) { key.kinds.push((Said::new("view.kind.mines"), colour::charcoal(1.0))); }
    }
    Laid { layers, key, towns: rows }
}

/// A square this much less wide than a disc covers as much, so that one scale in the key holds for both.
const AS_LARGE: f32 = 0.886_227;

/// Whoever makes a good: a works on its own ground, or all those together that have none and stand in the town.
struct Maker { of: Thing, at: Spot, a_year: f32, dug: bool }

fn makers(asked: &Asked, good: GoodId) -> Vec<Maker> {
    let (board, facts) = (&asked.sight.board, &asked.sight.facts);
    // Everything of it that leaves one works, by whichever of its recipes.
    let makes = |w: &board::WorksLine| {
        let of = |o: &board::Output| {
            let r = facts.recipes.get(o.recipe)?;
            let main = r.makes.first()?;
            let mine = r.makes.iter().find(|m| m.0 == good)?;
            Some(o.a_month.to_f64().0 * mine.1 / main.1.max(1e-12))
        };
        12.0 * w.makes.iter().filter_map(of).sum::<f64>() as f32
    };
    let mut out = Vec::new();
    let mut in_town: BTreeMap<TownId, Maker> = BTreeMap::new();
    for (id, w) in board.works.iter().filter(|(_, w)| !matches!(w.state, WorksState::Gone | WorksState::Rising)) {
        let a_year = makes(w);
        let Some(at) = lay::works_at(asked, id).filter(|_| a_year > 0.0) else { continue };
        let maker = Maker { of: Thing::Works(id), at, a_year, dug: w.lode.is_some() };
        if w.site.is_some() { out.push(maker); continue; }
        in_town.entry(w.town).and_modify(|m| { m.of = Thing::Town(w.town); m.a_year += a_year; }).or_insert(maker);
    }
    out.extend(in_town.into_values());
    out
}

/// Of a works that one points at what it makes, and elsewhere what the town does.
pub(crate) fn says_maker(asked: &Asked, at: Spot) -> Option<Said> {
    let plain = asked.since().is_none() && !asked.chosen.against && asked.metres_a_point < WORKS_FROM_M;
    let here = asked.good().filter(|_| plain).and_then(|good| {
        let near = |m: &Maker| m.at.far(at) / asked.metres_a_point;
        makers(asked, good).into_iter().filter(|m| near(m) <= NEAR_POINTS).min_by(|a, b| near(a).total_cmp(&near(b)))
    });
    let (Some(Maker { of: Thing::Works(w), a_year, .. }), Some(m)) = (here, MeasureId::of("made")) else { return says_number(asked, at) };
    let unit = m.unit_at(At::Ware(asked.chosen.ware?), &asked.sight.facts);
    Some(Said::new("view.says.maker").with(Arg::Works(w)).with(Arg::Number(a_year as f64, unit)))
}

/// So much from one town to another, by the year.
pub(crate) type Sent = (TownId, TownId, f32);

/// What went from town to town on the day, by one of the measures over pairs of towns: of a
/// ware, or of everything together. With a town chosen only what touches it.
pub(crate) fn sent(asked: &Asked, measure: &str, ware: WareId) -> Vec<Sent> {
    let Some(id) = MeasureId::of(measure) else { return Vec::new() };
    let town = asked.chosen.town;
    fetch(asked.sight, asked.record, id, At::Between(WHOLE, WHOLE, ware), asked.day)
        .into_iter()
        .filter_map(|(at, v)| match at {
            At::Between(a, b, _) if a != b && v > 0.0 && town.is_none_or(|t| a == t || b == t) => Some((a, b, v)),
            _ => None,
        })
        .collect()
}

/// What passes on every way in either direction, and what has no way to be put on: goods
/// that go by wire or pipe, or whose road nobody has worked out yet.
pub(crate) struct OnWays {
    pub by_link: Vec<[f32; 2]>,
    /// What goes over open ground between two nodes where no way leads, the lower one first.
    pub open: BTreeMap<(NodeId, NodeId), [f32; 2]>,
    pub direct: Vec<Sent>,
    /// Amount times kilometres.
    pub all_km: f64,
}

impl OnWays {
    /// What passes at any place, either way.
    pub fn loads(&self) -> impl Iterator<Item = f32> + '_ { self.by_link.iter().chain(self.open.values()).flatten().copied() }
}

/// Kilometres over open ground, as the crow flies.
fn open_km(ways: &ways::Ways, (a, b): (NodeId, NodeId)) -> f64 { ways.nodes[a].at.far(ways.nodes[b].at) / 1000.0 }

pub(crate) fn on_ways(asked: &Asked, rows: &[Sent]) -> OnWays {
    let (ways, board) = (&asked.sight.ways, &asked.sight.board);
    let mut out = OnWays { by_link: vec![[0.0; 2]; ways.links.len()], open: BTreeMap::new(), direct: Vec::new(), all_km: 0.0 };
    let node = |t: TownId| board.towns.get(t).map(|l| l.node);
    for (a, b, v) in rows {
        let (Some(route), Some(from), Some(to)) = (board.load_goes(*a, *b), node(*a), node(*b)) else {
            out.direct.push((*a, *b, *v));
            continue;
        };
        for leg in legs(ways, route, from, to) {
            let (passes, side, km) = match leg {
                Leg::Link(link, forth) => (&mut out.by_link[link.index()], if forth { 0 } else { 1 }, ways.links[link].length_m / 1000.0),
                Leg::Open(x, y) => {
                    let pair = (x.min(y), x.max(y));
                    (out.open.entry(pair).or_default(), if x < y { 0 } else { 1 }, open_km(ways, pair))
                }
            };
            passes[side] += v;
            out.all_km += *v as f64 * km;
        }
    }
    out
}

/// The ink of what goes over open ground, on pack horses or on somebody's back: that of all loads, and paler.
pub(crate) fn over_open_ground(solid: f32) -> Colour { colour::hex(0xb08d5b, solid) }

/// Streams along the ways, two strands where loads pass both ways, and how much of all
/// that is carried they show.
pub(crate) fn strands(asked: &Asked, on: &OnWays, top: f32) -> (Vec<FlowLine>, f32) {
    let ways = &asked.sight.ways;
    let closer = nearness(asked);
    let mut loads = Vec::new();
    let mut drawn_km = 0.0;
    // Each strand keeps to its right by half its own width and a hair between.
    let aside_m = |widths: [f32; 2], side: usize| if widths[1 - side] >= THINNEST { (widths[side] / 2.0 + 0.5) as f64 * asked.metres_a_point } else { 0.0 };
    for (i, both) in on.by_link.iter().enumerate() {
        let widths = both.map(|v| wide(v, top, closer));
        for side in 0..2 {
            if widths[side] < THINNEST { continue; }
            let aside = aside_m(widths, side);
            let link = LinkId::new(i);
            loads.push(Load { link, forth: side == 0, much: both[side], wide: widths[side], aside_m: aside });
            drawn_km += both[side] as f64 * ways.links[link].length_m / 1000.0;
        }
    }
    let mut lines: Vec<FlowLine> = gather(ways, &loads, true, asked.metres_a_point)
        .into_iter()
        .map(|s| FlowLine { line: s.line, wide: s.wide, colour: colour::loads(0.88), moving: true, arc: false, of: Some(Thing::Link(s.of)) })
        .collect();
    for (pair, both) in &on.open {
        let widths = both.map(|v| wide(v, top, closer));
        if widths.iter().all(|w| *w < THINNEST) { continue; }
        let mut line = ways.over_open(pair.0, pair.1).0;
        for side in 0..2 {
            if widths[side] >= THINNEST {
                let strand = aside(&line, aside_m(widths, side));
                lines.push(FlowLine { line: lay::thinned(&strand, asked.metres_a_point), wide: [widths[side]; 2], colour: over_open_ground(0.8), moving: true, arc: false, of: None });
                drawn_km += both[side] as f64 * open_km(ways, *pair);
            }
            line.reverse();
        }
    }
    (lines, if on.all_km > 0.0 { (drawn_km / on.all_km) as f32 } else { 1.0 })
}

/// Where a good goes.
pub(crate) fn where_goes(asked: &Asked) -> Laid {
    let Some(ware) = asked.chosen.ware else { return Laid::nothing(asked) };
    let board = &asked.sight.board;
    let rows = sent(asked, "sent", ware);
    let on = on_ways(asked, &rows);
    // What each town keeps of what comes to it, and what it sends of its own.
    let mut keeps: BTreeMap<TownId, f32> = BTreeMap::new();
    for (from, to, v) in &rows {
        *keeps.entry(*to).or_default() += v;
        *keeps.entry(*from).or_default() -= v;
    }
    if keeps.is_empty() { return Laid::nothing(asked); }

    let top = top_of(on.loads().chain(on.direct.iter().map(|d| d.2)), 10);
    let (mut lines, mut share) = strands(asked, &on, top);
    let closer = nearness(asked);
    let straight = on.direct.iter().filter_map(|(a, b, v)| {
        let w = wide(*v, top, closer);
        let line = vec![board.towns.get(*a)?.middle, board.towns.get(*b)?.middle];
        (w >= THINNEST).then_some(FlowLine { line, wide: [w, w * 0.5], colour: colour::loads(0.7), moving: true, arc: true, of: Some(Thing::Town(*a)) })
    });
    let before = lines.len();
    lines.extend(straight);
    if on.all_km == 0.0 && !on.direct.is_empty() { share = (lines.len() - before) as f32 / on.direct.len() as f32; }

    // A ring where it is used up, a small full disc where it sets out.
    let most = top_of(keeps.values().map(|v| v.abs()), 3);
    let discs = keeps
        .iter()
        .filter_map(|(t, v)| {
            let size = across(v.abs(), most, LARGEST_DISC * 0.8);
            let at = board.towns.get(*t)?.middle;
            (size >= 2.0).then_some(if *v >= 0.0 {
                Disc { at, across: size, square: false, ring: true, colour: colour::loads(0.95), of: Some(Thing::Town(*t)) }
            } else {
                Disc { at, across: size * 0.6, square: false, ring: false, colour: colour::loads(0.55), of: Some(Thing::Town(*t)) }
            })
        })
        .collect();

    let mut key = key::bare(asked);
    key.unit = asked.chosen.ware.zip(MeasureId::of("made")).map_or(Unit::OfGoodAYear, |(w, m)| m.unit_at(At::Ware(w), &asked.sight.facts));
    key.sizes = key.unit;
    key.shown = Some(share.min(1.0));
    key.widths = key::three_sizes(top).map(|v| (wide(v, top, closer), v)).to_vec();
    key.discs = key::three_sizes(most).map(|v| (across(v, most, LARGEST_DISC * 0.8), v)).to_vec();
    key.kinds = vec![(Said::new("view.kind.used_up"), colour::loads(1.0)), (Said::new("view.kind.sends"), colour::loads(0.55))];
    if !on.open.is_empty() { key.kinds.push((Said::new("view.kind.open_ground"), over_open_ground(1.0))); }
    Laid { layers: vec![Layer::Flows { lines }, Layer::Discs { discs }], key, towns: keeps.into_iter().collect() }
}
