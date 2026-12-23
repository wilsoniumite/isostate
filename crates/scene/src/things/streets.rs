//! A street: its paving, the plots along it with their yards and gardens, and the houses that
//! `places` has found room for.
//!
//! The ground of a street is what the books say it is: so wide between the walls, and plots so
//! deep on either side. All of it is drawn as the town's, so that no field comes up to a back
//! door, and whatever is not built on is somebody's yard or garden.

use super::index::{Face, Here};
use super::places::{self, Place};
use super::afar::{self, Seen};
use super::put::*;
use super::{houses, people, quays};
use crate::GroundInk;
use crate::inner::{Bench, Tree};
use base::geo::Bounds;
use base::*;
use board::Thing;
use kit::{Detail, PieceWhat, Style, WayPart};
use land::{Street, StreetPlan};
use std::collections::BTreeMap;

pub(super) fn put(b: &mut Bench, here: &Here) {
    let land = &here.sight.land;
    // No house is seen from further off its street than this.
    let reach = b.bounds.grown(120.0);
    let found = here.places_in(&reach);
    let mut streets: Vec<StreetId> = Vec::new();
    for (ids, _) in &found { streets.extend(ids.iter().copied().filter(|s| { let s = &land.streets[*s]; s.line.bounds().grown((s.half_m + s.deep_m) as f64 + 10.0).meets(&b.bounds) })); }
    let all: Vec<_> = found.iter().map(|(ids, around)| places::place(here, ids, around)).collect();
    for id in &streets { ground(b, here, *id); }
    for p in &all { yards(b, here, p); }
    for p in &all { stand(b, here, p, &reach); }
    // What is put down last lies on top: the paving of one street over the yards of another.
    for id in &streets { pave(b, *id, here); }
    for id in &streets { if land.streets[*id].plan == StreetPlan::Quay { quays::put(b, here, *id); } }
}

/// The houses of a place that a patch has to put up.
fn stand(b: &mut Bench, here: &Here, place: &Place, reach: &Bounds) {
    let mut today: BTreeMap<StreetId, (houses::Today, Option<std::sync::Arc<Face>>, usize)> = BTreeMap::new();
    for p in &place.plots {
        if !reach.holds(p.at) { continue; }
        let (t, face, lived_in) = today.entry(p.street).or_insert_with(|| {
            let face = here.face(here.sight.land.streets[p.street].town);
            (houses::Today::of(here, p.street, face.as_deref()), face, 0)
        });
        houses::put(b, here, face.as_deref(), t, p);
        if p.rising.is_none() && !t.is_empty(p) { *lived_in += 1; }
    }
    if b.detail == Detail::Near { for (id, (_, _, n)) in today { people::in_the_street(b, here, id, n); } }
}

// ---------------------------------------------------------------- the ground

/// The strip on one side of a street, from so many metres off its middle to so many.
fn strip(line: &Line, side: f64, from: f64, to: f64) -> Ring {
    let p = &line.0;
    let n = p.len();
    if n < 2 { return Ring::default(); }
    // At a corner the strip is as wide as along the stretches on either side of it.
    let at = |i: usize, off: f64| {
        let (a, c) = (p[i.saturating_sub(1)], p[(i + 1).min(n - 1)]);
        let (before, after) = (if i > 0 { toward(a, p[i]) } else { toward(p[i], c) }, if i + 1 < n { toward(p[i], c) } else { toward(a, p[i]) });
        let half = super::put::off(after, before) / 2.0;
        p[i].step(before + half + side * QUARTER, off / maths::cos(half).max(0.6))
    };
    let mut ring: Vec<Spot> = (0..n).map(|i| at(i, from)).collect();
    ring.extend((0..n).rev().map(|i| at(i, to)));
    if side < 0.0 { ring.reverse(); }
    // An outline turns left.
    let ring = Ring(ring);
    if ring.twice_area() < 0 { Ring(ring.0.into_iter().rev().collect()) } else { ring }
}

/// Share of the front of a street that has houses, as drawn, or a house of business, a church or a
/// school with ground of its own.
fn built(here: &Here, s: &Street) -> f64 {
    let sight = here.sight;
    let near = s.line.bounds().grown(s.half_m as f64 + 4.0);
    let yards: f64 = sight.land.sites_in(&near, sight.day).into_iter().map(|id| &sight.land.sites[id])
        .filter(|y| !matches!(y.what, land::SiteUse::Way(_) | land::SiteUse::Park) && s.line.nearest_within(y.gate, s.half_m as f64 + 4.0).is_some())
        .map(|y| maths::sqrt(y.edge.area_m2()))
        .sum();
    let front: f64 = yards + s.houses.iter().filter_map(|h| Some(land::plot_of(here.sight.facts.builds.get(h.build)?).front_m * h.count as f64)).sum::<f64>();
    front / (s.line.length_m() * s.plan.sides() as f64).max(1.0)
}

/// Is this street so closely built that nobody has room for cabbages?
fn is_close(here: &Here, s: &Street) -> bool { matches!(s.plan, StreetPlan::Market | StreetPlan::Quay) || (built(here, s) > 0.75 && s.deep_m < 34.0) || built(here, s) > 1.15 }

fn ground(b: &mut Bench, here: &Here, id: StreetId) {
    let s = &here.sight.land.streets[id];
    if s.houses.is_empty() && !here.ix.rising_in.contains_key(&id) { return; }
    let close = is_close(here, s);
    let ink = if close { GroundInk::Yard } else { GroundInk::Meadow };
    let deep = s.deep_m as f64;
    let sides: &[f64] = if s.plan == StreetPlan::Quay { &[places::dry_side(here, &s.line)] } else { &[1.0, -1.0] };
    for side in sides {
        let ring = strip(&s.line, *side, s.half_m as f64 - 0.5, s.half_m as f64 + deep);
        if ring.0.len() >= 3 && ring.bounds().meets(&b.bounds) { b.taken.push((ring, ink)); }
    }
}

/// Yards and gardens from the paving to the end of the plots.
fn yards(b: &mut Bench, here: &Here, place: &Place) {
    let near = b.bounds.grown(90.0);
    let mut close: BTreeMap<StreetId, bool> = BTreeMap::new();
    for p in &place.plots {
        if !near.holds(p.at) { continue; }
        let close = *close.entry(p.street).or_insert_with(|| is_close(here, &here.sight.land.streets[p.street]));
        let f = p.frame();
        let half = p.body.front / 2.0;
        let own = luck(p.key, "what is behind the house");
        let lay = |b: &mut Bench, u0: f64, u1: f64, from: f64, to: f64, ink: GroundInk| {
            let (v0, v1) = (p.side * from, p.side * to);
            b.taken.push((f.ring(Oblong { u0, u1, v0: v0.min(v1), v1: v0.max(v1) }), ink));
        };
        if p.behind > 0.0 {
            let g = p.ground();
            b.taken.push((f.ring(Oblong { u0: g.u0 - 1.2, u1: g.u1 + 1.2, v0: g.v0 - 1.2, v1: g.v1 + 1.2 }), GroundInk::Yard));
            continue;
        }
        let open = p.deep - p.body.reach;
        let gardened = matches!(p.body.style, Style::Cottage | Style::Villa | Style::Pair | Style::Detached | Style::Bungalow | Style::Farmhouse | Style::SteepNorth | Style::Estate | Style::Cabin | Style::Sod | Style::RaisedDeepEaves);
        // The house and the trodden ground about it.
        lay(b, -half, half, 0.0, p.body.back, if gardened && p.body.back > 2.0 { GroundInk::Grass } else { GroundInk::Yard });
        lay(b, -half, half, p.body.back, p.body.reach + 2.5f64.min(open.max(0.0)), GroundInk::Yard);
        if open < 5.0 { continue; }
        // Behind it a garden, or in town as often a paved yard.
        let green = own.why("a garden").happens(if gardened { 0.9 } else if close { 0.4 } else { 0.7 });
        if !green {
            if !close { lay(b, -half, half, p.body.reach + 2.5, p.deep, GroundInk::Yard); }
            continue;
        }
        let dug = own.why("cabbages").happens(if p.built < 1920 { 0.6 } else { 0.3 });
        lay(b, -half + 0.4, half - 0.4, p.body.reach + 2.5, p.deep - 0.4, if dug { GroundInk::Garden } else { GroundInk::Grass });
        // A tree or two at the end of it.
        let trees = own.why("trees").between(0.0, if gardened { 2.4 } else { 1.3 }) as i64;
        for k in 0..trees {
            let own = own.why("a tree").nth(k);
            let at = f.spot(own.why("along").between(-half * 0.7, half * 0.7), p.side * own.why("back").between(p.body.reach + 5.0, (p.deep - 1.0).max(p.body.reach + 5.5)));
            b.trees.push(Tree { at, key: p.key.and(0x7ee).and(k as u64), tall_m: own.why("how tall").between(4.0, if gardened { 8.0 } else { 6.0 }), larger: 1.0 });
        }
    }
}

// ---------------------------------------------------------------- the paving

/// What a street is laid with.
fn paving(here: &Here, s: &Street) -> GroundInk {
    match (here.face(s.town).map_or(GroundInk::Dirt, |f| f.paving), s.plan) {
        // A back lane is mended last, and a market place is the first that is paved.
        (GroundInk::Paving, StreetPlan::Lane) => GroundInk::Gravel,
        (GroundInk::Dirt | GroundInk::Gravel, StreetPlan::Market | StreetPlan::Quay) => GroundInk::Paving,
        (ink, _) => ink,
    }
}

fn pave(b: &mut Bench, id: StreetId, here: &Here) {
    let s = &here.sight.land.streets[id];
    let ink = paving(here, s);
    let half = s.half_m as f64;
    let ring = s.line.strip(half * 2.0);
    if ring.0.len() < 3 || !ring.bounds().grown(half).meets(&b.bounds) { return; }
    // Round where it ends, so that no gap is left where two of them meet at an angle.
    if b.detail != Detail::Far && s.plan != StreetPlan::Market {
        for end in [s.line.0.first(), s.line.0.last()].into_iter().flatten() {
            b.taken.push((Ring((0..10).map(|k| end.step(maths::TAU * k as f64 / 10.0, half)).collect()), ink));
        }
    }
    b.taken.push((ring, ink));
    // Lamps, each on its own side by turns.
    let Some(kind) = here.face(s.town).and_then(|f| f.lamp) else { return };
    if b.detail == Detail::Far || s.houses.is_empty() { return; }
    const APART_M: f64 = 35.0;
    // Only so far as the houses reach.
    let lit = s.line.length_m() * places::full(s).max(0.25);
    let mut m = APART_M / 2.0;
    let mut n = 0;
    while m < lit {
        if let Some((at, angle)) = s.line.at(m) {
            let side = if n % 2 == 0 { 1.0 } else { -1.0 };
            let at = at.step(angle + side * QUARTER, half - 0.6);
            Item::new(PieceWhat::Way(WayPart::Lamp { kind }), at, angle - side * QUARTER, Thing::Street(id)).put(b);
        }
        m += APART_M * 2.0;
        n += 1;
    }
}

// ---------------------------------------------------------------- from afar

/// The places that a patch has to do with where towns are seen from afar, and what is seen of each.
pub(super) fn seen_from_afar(b: &Bench, here: &Here) -> Vec<(std::sync::Arc<Place>, std::sync::Arc<Seen>)> {
    let found = here.places_in(&b.bounds.grown(afar::SHIFTS_M + 200.0));
    let all = found.iter().map(|(ids, around)| places::place(here, ids, around));
    // From where a region is a hand wide no village is seen.
    all.filter(|p| b.size < 7 || p.reach.town.is_some()).map(|p| { let s = afar::of(here, &p, b.size); (p, s) }).collect()
}

/// Towns and villages as one ground each, with their main streets and their roofs.
pub(super) fn from_afar(b: &mut Bench, here: &Here, all: &[(std::sync::Arc<Place>, std::sync::Arc<Seen>)]) {
    let land = &here.sight.land;
    let size = b.size;
    for (place, seen) in all {
        let town = place.reach.town.is_some();
        for ring in &seen.ground {
            if !ring.bounds().grown(400.0).meets(&b.bounds) { continue; }
            b.towns.push(ring.clone());
            // A village lies in its gardens, and from higher up its few roofs are all of it. The grey
            // ground is the towns' alone.
            let ink = match (town, size) { (true, 3) => GroundInk::Yard, (true, _) => GroundInk::Town, (false, ..=4) => GroundInk::Meadow, _ => continue };
            if ring.bounds().meets(&b.bounds) { b.taken.push((ring.clone(), ink)); }
        }
        if size <= 4 {
            let streets: std::collections::BTreeSet<StreetId> = place.plots.iter().map(|p| p.street).collect();
            // The first size from afar still has the ground as it is from near by, so that no line is
            // seen through a town where the two meet.
            for id in &streets { if size == 3 { ground(b, here, *id) } else { gardens(b, here, place, *id) } }
            for id in streets {
                let s = &land.streets[id];
                // From higher up only the roads through a town are told from its lanes.
                if size > 3 && !matches!(s.plan, StreetPlan::OldRoad | StreetPlan::Market | StreetPlan::Quay) { continue; }
                let line = Line(s.line.0.iter().map(|p| place.reach.moved(*p, size)).collect());
                let ring = line.strip(2.0 * (s.half_m as f64).max(if size > 3 { 7.0 } else { 0.0 }));
                if ring.0.len() >= 3 && ring.bounds().meets(&b.bounds) { b.taken.push((ring, paving(here, s))); }
            }
        }
        let mut faces: BTreeMap<TownId, Option<std::sync::Arc<Face>>> = BTreeMap::new();
        for block in &seen.blocks {
            if !b.mine(block.at) { continue; }
            let p = &place.plots[block.plot as usize];
            let of = land.streets[p.street].town;
            let face = faces.entry(of).or_insert_with(|| here.face(of)).clone();
            houses::from_afar(b, here, face.as_deref(), p, block, afar::larger(size), place.reach.town.is_none());
        }
    }
}

/// Where a street has gardens behind its houses one sees green between the roofs.
fn gardens(b: &mut Bench, here: &Here, place: &Place, id: StreetId) {
    let s = &here.sight.land.streets[id];
    if s.deep_m < 30.0 || is_close(here, s) { return; }
    let line = Line(s.line.0.iter().map(|p| place.reach.moved(*p, b.size)).collect());
    if !line.bounds().grown((s.half_m + s.deep_m) as f64 * 2.0).meets(&b.bounds) { return; }
    let grows = place.reach.grows(b.size);
    let (from, to) = ((s.half_m as f64 + s.deep_m as f64 * 0.5) * grows, (s.half_m as f64 + s.deep_m as f64) * grows);
    let sides: &[f64] = if s.plan == StreetPlan::Quay { &[places::dry_side(here, &s.line)] } else { &[1.0, -1.0] };
    for side in sides {
        let ring = strip(&line, *side, from, to);
        if ring.0.len() >= 3 && ring.bounds().meets(&b.bounds) { b.taken.push((ring, GroundInk::Meadow)); }
    }
}
