//! A street: its paving, the plots along it with their yards and gardens, and the houses that
//! `places` has found room for.
//!
//! The ground of a street is what the books say it is: so wide between the walls, and plots so
//! deep on either side. All of it is drawn as the town's, so that no field comes up to a back
//! door, and whatever is not built on is somebody's yard or garden.

use super::index::{Face, Here};
use super::places::{self, Place};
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
    let larger = places::larger(b.size);
    // No house is seen from further off its street than this, larger as it is.
    let reach = b.bounds.grown(120.0 * larger);
    let found = here.places_in(&reach);
    let mut streets: Vec<StreetId> = Vec::new();
    for (ids, _) in &found { streets.extend(ids.iter().copied().filter(|s| { let s = &land.streets[*s]; s.line.bounds().grown((s.half_m + s.deep_m) as f64 + 10.0).meets(&b.bounds) })); }
    let all: Vec<_> = found.iter().map(|(ids, around)| places::place(here, ids, around)).collect();
    for id in &streets { ground(b, here, *id); }
    if larger <= 1.0 { for p in &all { yards(b, here, p); } }
    for p in &all { stand(b, here, p, &reach, larger); }
    // What is put down last lies on top: the paving of one street over the yards of another.
    for id in &streets { pave(b, *id, here); }
    for id in &streets { if land.streets[*id].plan == StreetPlan::Quay { quays::put(b, here, *id); } }
}

/// The houses of a place that a patch has to put up.
fn stand(b: &mut Bench, here: &Here, place: &Place, reach: &Bounds, larger: f64) {
    let mut today: BTreeMap<StreetId, (houses::Today, Option<std::sync::Arc<Face>>, usize)> = BTreeMap::new();
    let chosen = place.from_afar(b.size);
    for i in chosen.iter() {
        let p = &place.plots[*i as usize];
        if !reach.holds(p.at) { continue; }
        let (t, face, lived_in) = today.entry(p.street).or_insert_with(|| {
            let face = here.face(here.sight.land.streets[p.street].town);
            (houses::Today::of(here, p.street, face.as_deref()), face, 0)
        });
        houses::put(b, here, face.as_deref(), t, p, larger);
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

/// Share of the front of a street that has houses, as drawn.
fn built(here: &Here, s: &Street) -> f64 {
    let front: f64 = s.houses.iter().filter_map(|h| Some(land::plot_of(here.sight.facts.builds.get(h.build)?).front_m * h.count as f64)).sum();
    front / (s.line.length_m() * s.plan.sides() as f64).max(1.0)
}

/// Is this street so closely built that nobody has room for cabbages?
fn is_close(here: &Here, s: &Street) -> bool { matches!(s.plan, StreetPlan::Market | StreetPlan::Quay) || (built(here, s) > 0.75 && s.deep_m < 34.0) || built(here, s) > 1.15 }

fn ground(b: &mut Bench, here: &Here, id: StreetId) {
    let s = &here.sight.land.streets[id];
    if s.houses.is_empty() && s.fallen.is_empty() && !here.ix.rising_in.contains_key(&id) { return; }
    let close = is_close(here, s);
    let ink = if close { GroundInk::Yard } else { GroundInk::Meadow };
    // From afar a town is one patch of ground, and its gardens are no more than its green.
    // Its roofs are larger and reach further out, and trees keep off all of it, or a village
    // would be lost in its woods.
    let deep = s.deep_m as f64 + 9.0 * (places::larger(b.size) - 1.0);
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
        if p.fell.is_some() {
            // Grass comes back over the yard before the walls are gone.
            lay(b, -half, half, 0.0, p.deep, GroundInk::Meadow);
            continue;
        }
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
            b.trees.push(Tree { at, key: p.key.and(0x7ee).and(k as u64), tall_m: own.why("how tall").between(4.0, if gardened { 8.0 } else { 6.0 }) });
        }
    }
}

// ---------------------------------------------------------------- the paving

fn pave(b: &mut Bench, id: StreetId, here: &Here) {
    let s = &here.sight.land.streets[id];
    let face = here.face(s.town);
    let ink = match (face.as_ref().map_or(GroundInk::Dirt, |f| f.paving), s.plan) {
        // A back lane is mended last, and a market place is the first that is paved.
        (GroundInk::Paving, StreetPlan::Lane) => GroundInk::Gravel,
        (GroundInk::Dirt | GroundInk::Gravel, StreetPlan::Market | StreetPlan::Quay) => GroundInk::Paving,
        (ink, _) => ink,
    };
    // Nobody has gone along it for some years: grass between two rows of fallen walls.
    const GROWS_OVER: f64 = 8.0;
    let left = s.houses.is_empty() && !here.ix.rising_in.contains_key(&id) && !s.fallen.is_empty() && s.fallen.iter().all(|f| here.sight.day.years_since(f.fell) > GROWS_OVER);
    let ink = if left { GroundInk::DryGrass } else { ink };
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
    let Some(kind) = face.and_then(|f| f.lamp) else { return };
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

/// Towns as patches of roof, half as large again as the ground they cover, or a small one would
/// be lost among the fields.
pub(super) fn from_very_far(b: &mut Bench, here: &Here) {
    const LARGER_TOWNS: f64 = 1.5;
    for (_, t) in here.sight.board.towns_alive() {
        let round = maths::sqrt(super::seen::steps(t.built_m2.max(20_000) as f64) / maths::PI) * LARGER_TOWNS;
        if !b.bounds.grown(round * 1.4).holds(t.middle) { continue; }
        let own = luck(t.key, "its outline from afar");
        let corners = 9;
        let ring = Ring((0..corners).map(|k| t.middle.step(maths::TAU * k as f64 / corners as f64, round * own.nth(k).between(0.7, 1.3))).collect());
        b.taken.push((ring, GroundInk::Roofs));
    }
}
