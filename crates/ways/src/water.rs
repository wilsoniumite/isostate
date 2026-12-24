//! The ways nobody built: rivers that carry boats, lakes, and the sea.
//!
//! A river carries boats where it is deep and wide enough and falls gently. Both are read
//! from the river itself, stretch by stretch: at rapids the boats stop, and there stands a
//! landing on either side of them, which is a good place for a town. How much of a load a
//! boat takes follows from the water of each month and from the ice.

use crate::given::*;
use crate::ground::{Ground, deep_at, usual_deep};
use crate::ice::{Still, open_months, sky_over};
use crate::lanes::{Port, landings_on_coast, landings_on_lake, lay_lanes};
use crate::net::{Strip, alongs};
use crate::relief::{LAKE, Relief, SEA};
use crate::{NodeWhat, Water, Ways, kinds};
use base::*;
use facts::{Catalogue, Medium, WayKind};
use land::{Land, Reach, ReachEnd, Wet};
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

/// Since when the rivers have been there: before anybody counted.
pub(crate) const LONG_AGO: Day = Day(-1_000_000);

pub(crate) fn from_water(land: &Land, all: &Catalogue) -> Ways {
    let relief = Arc::new(Relief::of(land));
    let ground = Arc::new(Ground::of(land, &relief));
    let mut w = Ways { kinds: kinds::note(all), ground, relief: OnceLock::from(relief.clone()), ..Ways::default() };
    // Kinds are known by what they are: a river falls, a lake is level, and nobody lays
    // anything on either.
    let wild = |m: Medium, falls: bool| all.way_kinds.iter().find(|(_, k)| k.medium == m && (k.steepest > 0.0) == falls && k.metre.is_empty()).map(|k| k.0);
    let mut lake_ports: BTreeMap<LakeId, Vec<Port>> = BTreeMap::new();
    let mut sea_ports: Vec<Port> = Vec::new();
    if let Some(kind) = wild(Medium::River, true) { rivers(&mut w, land, kind, &all.way_kinds[kind], &mut lake_ports, &mut sea_ports); }
    if let Some(kind) = wild(Medium::River, false) {
        for (id, pond) in land.lakes.iter() {
            let mut ports = lake_ports.remove(&id).unwrap_or_default();
            landings_on_lake(&mut w, &relief, pond, &mut ports);
            let open = sky_over(land, &[pond.edge.middle()]).or_else(|| sky_over(land, &pond.edge.0));
            let deep_m = Still::Lake.deep_m();
            let open = open.map_or([255; 12], |t| open_months(&land.tracts[t].warmth_c, deep_m, pond.salt));
            lay_lanes(&mut w, &relief, kind, &ports, LAKE, |_| still(open, deep_m, pond.salt));
        }
    }
    if let Some(kind) = wild(Medium::Sea, false) {
        landings_on_coast(&mut w, &relief, &mut sea_ports);
        let deep_m = Still::Sea.deep_m();
        let ice = |at: Spot| still(sky_over(land, &[at]).map_or([255; 12], |t| open_months(&land.tracts[t].warmth_c, deep_m, true)), deep_m, true);
        lay_lanes(&mut w, &relief, kind, &sea_ports, SEA, ice);
    }
    fords(&mut w, land);
    w
}

/// Water that stands at one height all the year.
fn still(open: [u8; 12], deep_m: f64, salt: bool) -> Water { Water { reach: None, salt, deep_m: deep_m as f32, open, loads: [255; 12], today: 255, shut: None } }

/// Which part of a full load a boat takes on a stretch that carries so much water. Where the tide comes
/// in there is water every day.
pub(crate) fn load(r: &Reach, flow: f64) -> f64 {
    let deep = if r.tidal { r.deep_m as f64 } else { deep_at(r, flow) };
    ((deep - FLOATS_M.value) / (land::BOATS_DEEP_M.value - FLOATS_M.value).max(0.05)).clamp(0.0, 1.0)
}

/// The water of a stretch of river, month by month.
fn water_of(land: &Land, id: ReachId, r: &Reach) -> Water {
    let open = sky_over(land, &r.line.0).map_or([255; 12], |t| open_months(&land.tracts[t].warmth_c, r.deep_m as f64, r.salt));
    let loads = r.flow.map(|flow| Water::loads_at(r, flow as f64));
    Water { reach: Some(id), salt: r.salt, deep_m: r.deep_m, open, loads, today: 255, shut: None }
}

/// How high the water stands along a stretch. The ground beside a bed is higher than the
/// bed, and a river never climbs, so the lowest so far is nearest to the truth.
fn water_level(land: &Land, line: &[Spot]) -> Vec<f64> {
    let mut low = f64::INFINITY;
    line.iter()
        .map(|s| {
            low = low.min(land.terrain.height_at(*s).unwrap_or(low));
            if low.is_finite() { low } else { 0.0 }
        })
        .collect()
}

/// The stretches of a line without rapids, as places in it, first and last.
fn calm(along: &[f64], level: &[f64], steepest: f64) -> Vec<(usize, usize)> {
    let n = along.len();
    if n < 2 { return Vec::new(); }
    let mut rough = vec![false; n - 1];
    let mut far = 0;
    for near in 0..n - 1 {
        while far + 1 < n && along[far] - along[near] < RAPIDS_M.value { far += 1; }
        let long = along[far] - along[near];
        // The last short piece is judged by what lies before it.
        let from = if long < RAPIDS_M.value * 0.75 { along.partition_point(|a| *a < along[far] - RAPIDS_M.value).min(near) } else { near };
        let long = (along[far] - along[from]).max(1.0);
        if (level[from] - level[far]) / long > steepest { rough[near..far].fill(true); }
    }
    let mut out = Vec::new();
    let mut from = None;
    for i in 0..n {
        let goes_on = i < n - 1 && !rough[i];
        match (from, goes_on) {
            (None, true) => from = Some(i),
            (Some(f), false) => {
                out.push((f, i));
                from = None;
            }
            _ => {}
        }
    }
    // Between two rapids nobody launches a boat for a few hundred metres.
    out.retain(|(a, b)| along[*b] - along[*a] >= CALM_KM.value * 1000.0 || *a == 0 && *b == n - 1);
    out
}

fn rivers(w: &mut Ways, land: &Land, kind: WayKindId, k: &WayKind, lakes: &mut BTreeMap<LakeId, Vec<Port>>, sea: &mut Vec<Port>) {
    let wide = land::BOATS_WIDE_M.value;
    let mut heads: BTreeMap<ReachId, NodeId> = BTreeMap::new();
    for (id, r) in land.reaches.iter() {
        if (r.wide_m as f64) < wide || r.line.0.len() < 2 { continue; }
        let water = water_of(land, id, r);
        let share = water.open.iter().zip(&water.loads).map(|(o, l)| *o as f64 * *l as f64).sum::<f64>() / (12.0 * 255.0 * 255.0);
        if share < BOAT_LEAST.value { continue; }
        let line = &r.line.0;
        let along = alongs(line);
        let level = water_level(land, line);
        // One boat's breadth each way, with room between.
        let lanes = (r.wide_m as f64 / (2.0 * wide)).clamp(1.0, 255.0) as u8;
        for (a, b) in calm(&along, &level, k.steepest) {
            let first = if a > 0 { w.add_node(line[a], NodeWhat::Landing, LONG_AGO) } else {
                let node = head(w, land, &mut heads, id);
                // A river that runs out of a lake begins at a landing of that lake.
                if let Some(l) = lake_at(land, line[0]) { port(lakes.entry(l).or_default(), node, line[0]); }
                node
            };
            let last = if b < line.len() - 1 { w.add_node(line[b], NodeWhat::Landing, LONG_AGO) } else {
                match (r.down, r.ends) {
                    (Some(down), _) => head(w, land, &mut heads, down),
                    (None, ReachEnd::Lake(l)) => {
                        let node = w.add_node(line[b], NodeWhat::Landing, LONG_AGO);
                        port(lakes.entry(l).or_default(), node, line[b]);
                        node
                    }
                    (None, ReachEnd::Sea) => {
                        let node = w.add_node(line[b], NodeWhat::Landing, LONG_AGO);
                        port(sea, node, line[b]);
                        node
                    }
                    (None, ReachEnd::LeavesRegion) => w.add_node(line[b], NodeWhat::Edge, LONG_AGO),
                    (None, _) => w.add_node(line[b], NodeWhat::Landing, LONG_AGO),
                }
            };
            // A long stretch has landings on the way.
            let parts = ((along[b] - along[a]) / (LANDING_KM.value * 1000.0)).round().max(1.0) as usize;
            let cuts: Vec<usize> = (0..=parts)
                .map(|p| match p {
                    0 => a,
                    p if p == parts => b,
                    p => along.partition_point(|x| *x < along[a] + (along[b] - along[a]) * p as f64 / parts as f64).clamp(a, b),
                })
                .collect();
            let mut from = first;
            for (p, c) in cuts.windows(2).enumerate() {
                if c[1] <= c[0] { continue; }
                let to = if p == parts - 1 { last } else { w.add_node(line[c[1]], NodeWhat::Landing, LONG_AGO) };
                if to == from { continue; }
                let mut strip = thinned(&line[c[0]..=c[1]], &level[c[0]..=c[1]]);
                strip.reach(w.nodes[from].at, true);
                strip.reach(w.nodes[to].at, false);
                let fall = (level[c[0]] - level[c[1]]).max(0.0) as f32;
                let mut link = w.new_link(kind, [from, to], strip, [0.0, fall], Party::Nobody, lanes, LONG_AGO);
                link.lies_on(water);
                w.add_link(link);
                from = to;
            }
        }
    }
}

/// The node where a stretch of river begins, which is where those above it end.
fn head(w: &mut Ways, land: &Land, heads: &mut BTreeMap<ReachId, NodeId>, reach: ReachId) -> NodeId {
    if let Some(n) = heads.get(&reach) { return *n; }
    let at = land.reaches[reach].line.0.first().copied().unwrap_or_default();
    let id = w.add_node(at, NodeWhat::Landing, LONG_AGO);
    heads.insert(reach, id);
    id
}

fn port(ports: &mut Vec<Port>, node: NodeId, at: Spot) {
    if ports.iter().all(|p| p.node != node) { ports.push(Port { node, at }); }
}

fn lake_at(land: &Land, at: Spot) -> Option<LakeId> {
    let t = land.terrain.triangle_at(at)?;
    land.terrain.triangles[t].iter().find_map(|c| match land.terrain.water[*c as usize] {
        Wet::Lake(l) => Some(l),
        _ => None,
    })
}

/// A line without the corners that nobody would miss from a boat.
pub(crate) fn thinned(line: &[Spot], level: &[f64]) -> Strip {
    const MISSED_M: f64 = 8.0;
    let n = line.len();
    let mut keep = vec![false; n];
    if n > 0 {
        keep[0] = true;
        keep[n - 1] = true;
    }
    let mut open = if n > 2 { vec![(0usize, n - 1)] } else { Vec::new() };
    while let Some((a, b)) = open.pop() {
        if b <= a + 1 { continue; }
        let straight = Line(vec![line[a], line[b]]);
        let (k, off) = (a + 1..b)
            .map(|i| (i, straight.nearest(line[i]).map_or(0.0, |x| x.2)))
            .fold((a, -1.0), |m, x| if x.1 > m.1 { x } else { m });
        if off <= MISSED_M { continue; }
        keep[k] = true;
        open.push((a, k));
        open.push((k, b));
    }
    let mut s = Strip::default();
    for i in 0..n {
        if keep[i] {
            s.line.push(line[i]);
            s.level.push(level[i] as f32);
        }
    }
    s
}

/// The lowest places at which each river can still be waded: from there down one needs a
/// boat or a bridge, so all roads along the valley come there.
fn fords(w: &mut Ways, land: &Land) {
    for (_, r) in land.reaches.iter() {
        let Some(down) = r.down.and_then(|d| land.reaches.get(d)) else { continue };
        if usual_deep(r) > FORD_M.value || usual_deep(down) <= FORD_M.value { continue; }
        let Some(at) = r.line.0.last().copied() else { continue };
        // Where the boats turn round there is a landing already, and it can be waded too.
        let taken = w.near().nodes.nearest(at, 300.0, |n| Some(w.nodes[n].at.far(at))).is_some();
        if !taken { w.add_node(at, NodeWhat::Ford, LONG_AGO); }
    }
}
