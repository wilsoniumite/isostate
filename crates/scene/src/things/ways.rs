//! Roads, railways and canals on the ground: where each lies on it, is cut into it or is
//! banked up over it (design pages 8, 16 and 17).
//!
//! What lies on the ground is an outline with an ink. What does not is ground of its own: a
//! bed at the way's own height, and slopes from its edges to the land on either side, down
//! where it is banked and up where it is cut. Before a tunnel the earth is held by walls.
//! Whatever stands in the air or goes under the earth is in `bridges`.

use super::around::{half_of, half_way};
use super::course::Course;
use super::index::Here;
use super::put::*;
use super::{bridges, given, inks, junctions, people, seen};
use crate::GroundInk;
use crate::inner::Bench;
use base::geo::Bounds;
use base::*;
use board::{ProjectState, ProjectWhat, Thing};
use facts::Medium;
use glam::Vec3;
use kit::{Detail, Ink, PersonState, PieceWhat as Kit};
use ways::PieceWhat;

/// Metres before a tunnel in which walls hold the earth.
const WALLED_M: f64 = 46.0;
/// How far beyond a patch a way is looked at: its banks and cuttings reach over the edge.
pub(super) const REACH_M: f64 = 90.0;

/// Of the half of a railway's ground, what its ballast takes.
const BED: f64 = 0.76;

/// Less sound than this, and grass has it.
pub(super) const GROWN_OVER: f32 = 0.22;

/// How a way is laid: what it is made of on top, and how wide it is drawn.
///
/// `paved` says where it runs among houses, from the one metre to the other, and with what the streets of that
/// town are laid.
struct Laid { ink: GroundInk, half: f64, medium: Medium, rails: usize, line: bool, parted: bool, paved: Vec<([f32; 2], GroundInk)> }

pub(super) fn put(b: &mut Bench, here: &Here) {
    let sight = here.sight;
    let reach = b.bounds.grown(REACH_M);
    let mut found: Vec<(u8, LinkId)> = Vec::new();
    for id in sight.ways.links_in(&reach, sight.day) {
        if sight.ways.is_natural(id) { continue; }
        let Some(k) = sight.facts.way_kinds.get(sight.ways.links[id].kind) else { continue };
        // What is put down last lies on top where two of them meet.
        let order = match k.medium {
            Medium::Pipe => 0,
            Medium::Canal => 1,
            Medium::Rail => 2,
            Medium::Road => 3 + inks::worth(inks::surface(&sight.facts, k)),
            Medium::River | Medium::Sea | Medium::Wire | Medium::Air => continue,
        };
        found.push((order, id));
    }
    found.sort_unstable();
    for (_, id) in &here.ix.closed { old_line(b, here, *id, &reach); }
    for (_, id) in found {
        let Some(course) = (if b.detail == Detail::Far { Course::from_afar(here, id) } else { Course::of(here, id) }) else { continue };
        let laid = how(b, here, id);
        let [own, rest] = here.ix.junctions(here).parts(id, course.long);
        // A canal ends in the basin before its wharf.
        let basins = if laid.medium == Medium::Canal { sight.ways.links[id].ends.map(|n| match sight.ways.nodes.get(n).map(|n| &n.what) { Some(ways::NodeWhat::Quay(site)) => sight.land.sites.get(*site).and_then(|s| super::stations::basin(sight, s)).map_or(0.0, |k| k.from_end_m), _ => 0.0 }) } else { [0.0; 2] };
        for part in own { lay(b, here, &course, &laid, &reach, [part[0].max(basins[0]), part[1].min(course.long - basins[1])]); }
        // Between the last roundabout and the town a motorway is a road like any other.
        for part in rest { lay(b, here, &course, &Laid { half: laid.half.min(junctions::GOES_ON_M), parted: false, paved: laid.paved.clone(), ..laid }, &reach, part); }
        // Not as wide as the line is drawn from very far, or a brook would lie under a roof.
        opens_the_wall(b, &course, laid.half);
        bridges::put(b, here, id, &course, laid.half.min(25.0));
    }
    let line = b.detail == Detail::Near;
    let slip = Laid { ink: GroundInk::Tar, half: junctions::SLIP_M, medium: Medium::Road, rails: 0, line, parted: false, paved: Vec::new() };
    here.ix.junctions(here).put(b, here, &mut |b, course| lay(b, here, course, &slip, &reach, [0.0, course.long]));
}

/// Where a way comes to the water in a town nobody has put the town's wall across it.
fn opens_the_wall(b: &mut Bench, course: &Course, half: f64) {
    /// The wall is as straight between two spots as the net of the ground is fine.
    const BESIDE_M: f64 = 2.0;
    const ALONG_M: f64 = 12.0;
    if b.size > 3 { return; }
    for m in course.spans.iter().filter(|s| !s.over_a_way && s.what != PieceWhat::Tunnel).flat_map(|s| [s.from, s.to]) {
        let (at, along) = course.at(m);
        let f = Frame::new(at, along);
        let ring = f.ring(Oblong { u0: -ALONG_M, u1: ALONG_M, v0: -half - BESIDE_M, v1: half + BESIDE_M });
        if touches(b, &ring.0) { b.quays.push(ring); }
    }
}

/// Half the width that a railway has at least in a patch of a size.
pub(super) fn least_half_m(size: u8) -> f64 { if size < 3 { 0.0 } else { crate::ground::side_m(size) / 700.0 } }

fn how(b: &Bench, here: &Here, id: LinkId) -> Laid {
    let sight = here.sight;
    let l = &sight.ways.links[id];
    let k = &sight.facts.way_kinds[l.kind];
    let mut ink = inks::surface(&sight.facts, k);
    // What nobody mends or uses grows over.
    if l.sound < GROWN_OVER { ink = if k.medium == Medium::Road { GroundInk::DryGrass } else { ink }; }
    let mut half = half_way(sight, id);
    // From afar a line has to be told from a hedge.
    let side = (b.bounds.hi.x as f64 - b.bounds.lo.x as f64) / geo::CM_IN_M;
    if b.detail == Detail::Far { half = half.max(if k.medium == Medium::Road { side / 900.0 } else { least_half_m(b.size) }); }
    let near = b.detail == Detail::Near;
    Laid {
        ink,
        half,
        medium: k.medium,
        rails: if k.medium == Medium::Rail && b.detail != Detail::Far { if l.lanes < 2 { 1 } else { l.lanes.min(4) as usize } } else { 0 },
        line: near && k.medium == Medium::Road && ink == GroundInk::Tar,
        parted: k.wide_m > 20.0 && b.detail != Detail::Far,
        paved: l.among.iter().filter_map(|p| {
            let middle = l.line.at((p[0] + p[1]) as f64 / 2.0)?.0;
            let street = sight.land.streets_in(&Bounds::of(&[middle]).grown(40.0), sight.day).into_iter().next()?;
            Some((*p, here.face(sight.land.streets[street].town)?.paving))
        }).collect(),
    }
}

/// How the way stands to the land at one place.
#[derive(Clone, Copy)]
struct Section { m: f64, at: Spot, angle: f64, level: f32, half: f64, feet: [(Spot, f32); 2], off: f32, paving: Option<GroundInk> }

fn section(b: &Bench, here: &Here, course: &Course, m: f64, half: f64) -> Section {
    let land = &here.sight.land;
    let (at, angle) = course.at(m);
    // Between the houses of a street a road is no wider than the street, and nobody has left it as mud there
    // while the streets on either side of it were paved.
    let street = in_a_street(here, at);
    let half = half.min(street.map_or(f64::INFINITY, |s| s.0));
    let paving = street.and_then(|s| here.face(s.1)).map(|f| f.paving);
    let level = level_at(b, course, m);
    let ground = land.height(at);
    // Within a metre of the land a canal is said to lie on it, and the land is as it was before anybody dug. It would lie over the water, so that stands a hand higher.
    let level = if course.medium == Medium::Canal {
        let top = [-half, 0.0, half].map(|by| land.height(at.step(angle + QUARTER, by))).into_iter().fold(f32::MIN, f32::max);
        if level < top + 0.05 && level > top - 1.1 { top + 0.05 } else { level }
    } else {
        level
    };
    let feet = [1.0, -1.0].map(|side| {
        let out = angle + side * QUARTER;
        // On the ground as it is drawn: beside a river that is its bank.
        let mut far = half + 0.5;
        for _ in 0..3 { far = half + 0.5 + ((level - b.ground(at.step(out, far))).abs() as f64 * given::LEANS.value).min(70.0); }
        let foot = at.step(out, far);
        (foot, b.ground(foot))
    });
    let edges = [1.0, -1.0].map(|side| level - land.height(at.step(angle + side * QUARTER, half)));
    let off = [level - ground, edges[0], edges[1]].into_iter().fold(0.0f32, |a, b| if b.abs() > a.abs() { b } else { a });
    Section { m, at, angle, level, half, feet, off, paving }
}

/// How high a way is at a place. To a boat and into a ford a road comes down the bank, which is lower as it is drawn than the land
/// knows, and it begins with that early enough that a cart can do it.
pub(super) fn level_at(b: &Bench, course: &Course, m: f64) -> f32 {
    const GENTLE: f64 = 1.0 / 8.0;
    const STEEP: f64 = 0.4;
    const FAR_M: f64 = 90.0;
    let mut level = course.level(m);
    if course.medium != Medium::Road { return level; }
    for (i, s) in course.spans.iter().enumerate().filter(|s| matches!(s.1.what, PieceWhat::Ferry | PieceWhat::Ford)) {
        for (shore, out) in [(s.from, -1.0), (s.to, 1.0)] {
            let (far, end) = ((m - shore) * out, if out < 0.0 { i.checked_sub(1).map_or(0.0, |k| course.spans[k].to) } else { course.spans.get(i + 1).map_or(course.long, |n| n.from) });
            let room = (end - shore).abs();
            if !(0.0..=FAR_M.min(room)).contains(&far) || room < 1.0 { continue; }
            let foot = b.ground(course.at(shore).0);
            let slope = GENTLE.max((course.level(end) - foot) as f64 / room);
            if slope < STEEP { level = level.min(foot + (far * slope) as f32); }
        }
    }
    level
}

/// Half of the street that runs here, if one does, and whose street it is.
pub(super) fn in_a_street(here: &Here, at: Spot) -> Option<(f64, TownId)> {
    let land = &here.sight.land;
    land.streets_in(&Bounds::of(&[at]).grown(4.0), here.sight.day).into_iter().map(|s| &land.streets[s]).filter(|s| s.line.nearest(at).is_some_and(|n| n.2 < 4.0)).map(|s| (s.half_m as f64, s.town)).reduce(|a, b| if b.0 > a.0 { b } else { a })
}

/// What a road is made of at a place: in a street whatever that is paved with, if it is better.
fn ink_at(laid: &Laid, s: &Section) -> GroundInk {
    match s.paving { Some(p) if laid.medium == Medium::Road && inks::worth(p) > inks::worth(laid.ink) => p, _ => laid.ink }
}

/// Lays a stretch of a way, from so many metres along to so many.
fn lay(b: &mut Bench, here: &Here, course: &Course, laid: &Laid, reach: &Bounds, [begins, upto]: [f64; 2]) {
    let step = match b.detail { Detail::Near => 12.0, Detail::Usual => 24.0, Detail::Far => ((reach.hi.x as f64 - reach.lo.x as f64) / geo::CM_IN_M / 60.0).clamp(48.0, 400.0) };
    let count = (course.long / step).ceil().max(1.0) as usize;
    let mut places: Vec<f64> = (0..=count).map(|k| course.long * k as f64 / count as f64).collect();
    // It is cut where a bridge or the water begins, and at each joint of a bridge: what lies on that runs just as it does.
    if b.detail != Detail::Far { for s in &course.spans { let n = s.bays.max(1); places.extend((0..=n).map(|k| maths::lerp(s.from, s.to, k as f64 / n as f64))); } }
    places.retain(|m| *m > begins && *m < upto);
    places.extend([begins, upto.max(begins)]);
    places.sort_by(f64::total_cmp);
    places.dedup_by(|b, a| *b - *a < 0.05);
    let mut run: Vec<Section> = Vec::new();
    let mut last: Option<Section> = None;
    // Whether the stretch before this one has a bed of its own height.
    let mut bedded = false;
    for m in places {
        let (at, _) = course.at(m);
        // A run ends where the way leaves this patch, and where something else holds it.
        if !reach.holds(at) {
            flat(b, laid, &mut run);
            last = None;
            continue;
        }
        let mut now = section(b, here, course, m, laid.half);
        now.paving = now.paving.or(laid.paved.iter().find(|p| p.0[0] as f64 <= m && m <= p.0[1] as f64).map(|p| p.1));
        if let Some(before) = last.take() {
            let middle = (before.m + now.m) / 2.0;
            let span = course.spans.iter().find(|s| middle > s.from && middle < s.to);
            let held = span.is_some();
            let lock = course.locks.iter().any(|l| (l.at - middle).abs() < l.half);
            // From afar a bank is not seen, and what lies on the land is all there is.
            let formed = course.formed.iter().any(|f| f[0] < middle && middle < f[1]);
            // Before a roundabout it leaves the land by so little at first that nobody sees a step there.
            const NO_STEP_M: f32 = 0.15;
            let least = if formed { NO_STEP_M } else { given::LIES_M.value as f32 };
            let lies = b.detail == Detail::Far || (laid.medium != Medium::Canal && before.off.abs() < least && now.off.abs() < least);
            let raises = !held && !lock && !lies;
            // Where it comes to the water on a bank of its own one looks at the end of that.
            if raises != bedded && b.detail != Detail::Far { faced(b, &before, if bedded { 1.0 } else { -1.0 }); }
            bedded = raises;
            if held || lock {
                flat(b, laid, &mut run);
                // What is laid on the land goes on over a bridge, as wide and in the same bend.
                if span.is_some_and(|s| matches!(s.what, PieceWhat::Bridge | PieceWhat::Viaduct) && !s.on_another) && laid.medium != Medium::Canal && b.detail != Detail::Far { decked(b, laid, &before, &now); }
            } else if lies {
                // Where the houses begin so does the paving.
                if run.last().is_some_and(|r| ink_at(laid, r) != ink_at(laid, &now)) { flat(b, laid, &mut run); }
                if run.is_empty() { run.push(before); }
                run.push(now);
            } else {
                flat(b, laid, &mut run);
                raised(b, here, course, laid, &before, &now);
            }
        }
        last = Some(now);
    }
    flat(b, laid, &mut run);
}

/// The end of a bed that lies higher than the land. `way` is 1 where the bed ends here, and -1 where it begins.
fn faced(b: &mut Bench, s: &Section, way: f64) {
    let ground = b.ground(s.at);
    if s.level - ground < 0.1 || !touches(b, &[s.at]) { return; }
    let edge = |by: f64| s.at.step(s.angle + QUARTER, by);
    let quad = [at_level(b, edge(s.half), s.level + 0.06), at_level(b, edge(-s.half), s.level + 0.06), at_level(b, s.feet[1].0, s.feet[1].1.min(ground) - 0.5), at_level(b, s.feet[0].0, s.feet[0].1.min(ground) - 0.5)];
    let out = Vec3::new(maths::cos(s.angle) as f32, 0.0, -maths::sin(s.angle) as f32) * way as f32;
    face(&mut b.shaped, &quad, GroundInk::Grass, u32::MAX, out);
}

/// The bed of a way on its bridge.
fn decked(b: &mut Bench, laid: &Laid, from: &Section, to: &Section) {
    if !touches(b, &[from.at, to.at]) { return; }
    // A bay is straight, and turns only where the next begins.
    let along = toward(from.at, to.at);
    let edge = |s: &Section, by: f64| s.at.step(along + QUARTER, by);
    let half = from.half.min(to.half) * 0.93;
    let (la, lb) = (from.level + 0.12, to.level + 0.12);
    let quad = [at_level(b, edge(from, half), la), at_level(b, edge(to, half), lb), at_level(b, edge(to, -half), lb), at_level(b, edge(from, -half), la)];
    face(&mut b.shaped, &quad, laid.ink, u32::MAX, Vec3::Y);
    let (start, whole) = (from.at, from.at.far(to.at).max(0.1));
    on_top(b, laid, from, to, move |_, s| la + (lb - la) * (start.far(s) / whole).min(1.0) as f32 + 0.08);
}

/// A stretch that lies on the land: an outline, and what is painted or bolted on it.
fn flat(b: &mut Bench, laid: &Laid, run: &mut Vec<Section>) {
    if run.len() > 1 {
        // A bed of broken stone has a paler shoulder of what the frost and the wheels have spread.
        if laid.rails > 0 {
            b.taken.push((strip(run, |s| (s.half, -s.half)), GroundInk::Gravel));
            b.taken.push((strip(run, |s| (s.half * BED, -s.half * BED)), laid.ink));
        } else {
            b.taken.push((strip(run, |s| (s.half, -s.half)), run.last().map_or(laid.ink, |s| ink_at(laid, s))));
        }
        if laid.parted { b.taken.push((strip(run, |s| (s.half * 0.09, -s.half * 0.09)), GroundInk::Grass)); }
        for w in run.windows(2) { on_top(b, laid, &w[0], &w[1], |b, s| b.sight.land.height(s) + 0.1); }
    }
    run.clear();
}

fn strip(run: &[Section], sides: impl Fn(&Section) -> (f64, f64)) -> Ring {
    let mut right: Vec<Spot> = run.iter().map(|s| s.at.step(s.angle + QUARTER, sides(s).1)).collect();
    right.extend(run.iter().rev().map(|s| s.at.step(s.angle + QUARTER, sides(s).0)));
    Ring(right)
}

/// A stretch with a height of its own.
fn raised(b: &mut Bench, here: &Here, course: &Course, laid: &Laid, from: &Section, to: &Section) {
    let corners = [from.feet[0].0, from.feet[1].0, to.feet[0].0, to.feet[1].0];
    let ring = Ring(vec![from.feet[1].0, to.feet[1].0, to.feet[0].0, from.feet[0].0]);
    b.taken.push((ring, GroundInk::Grass));
    if !touches(b, &corners) { return; }
    let tract = tract_of(b, from.at);
    let walled = course.by_a_mouth((from.m + to.m) / 2.0, WALLED_M);
    let edge = |s: &Section, by: f64| s.at.step(s.angle + QUARTER, by);
    let lift = 0.06;
    let band = |b: &mut Bench, u: f64, v: f64, up: f32, ink: GroundInk| {
        let quad = [at_level(b, edge(from, u), from.level + up), at_level(b, edge(to, u), to.level + up), at_level(b, edge(to, v), to.level + up), at_level(b, edge(from, v), from.level + up)];
        face(&mut b.shaped, &quad, ink, tract, Vec3::Y);
    };
    let half = from.half.min(to.half);
    if laid.medium == Medium::Canal {
        // Water between two banks, and a path on each for the horse and for the hedge.
        let water = half * 0.7;
        // While it is dug it is a trench of bare earth.
        band(b, water, -water, 0.0, if laid.ink == GroundInk::Dirt { GroundInk::Mud } else { GroundInk::River });
        for side in [1.0, -1.0] {
            band(b, side * water, side * half, 0.55, GroundInk::Dirt);
            let rim = [at_level(b, edge(from, side * water), from.level - 0.1), at_level(b, edge(to, side * water), to.level - 0.1), at_level(b, edge(to, side * water), to.level + 0.55), at_level(b, edge(from, side * water), from.level + 0.55)];
            let inward = Vec3::from_array(at_level(b, from.at, 0.0)) - Vec3::from_array(at_level(b, edge(from, side * water), 0.0));
            face(&mut b.shaped, &rim, GroundInk::Masonry, tract, inward);
        }
    } else if laid.parted {
        band(b, half, half * 0.09, lift, laid.ink);
        band(b, -half * 0.09, -half, lift, laid.ink);
        band(b, half * 0.09, -half * 0.09, lift, GroundInk::Grass);
    } else {
        band(b, half, -half, lift, if laid.rails > 0 { GroundInk::Gravel } else { ink_at(laid, to) });
        if laid.rails > 0 { band(b, half * BED, -half * BED, lift + 0.03, laid.ink); }
    }
    // The slopes on either side, or the walls that stand for them.
    let up = if laid.medium == Medium::Canal { 0.55 } else { lift };
    for (k, side) in [1.0, -1.0].into_iter().enumerate() {
        let (a, c) = (edge(from, side * half), edge(to, side * half));
        let (fa, fc) = (from.feet[k], to.feet[k]);
        // Nor does its bank lie on a roundabout, or on another road that comes to that beside this one.
        if !course.formed.is_empty() && course.of.is_some_and(|id| here.ix.junctions(here).is_paved(here, id, a.toward(c, 0.5).toward(fa.0.toward(fc.0, 0.5), 0.3))) { continue; }
        if walled && fa.1 > from.level + 1.0 {
            let tops = [here.sight.land.height(a).max(from.level + 0.5) + 0.8, here.sight.land.height(c).max(to.level + 0.5) + 0.8];
            let wall = [at_level(b, a, from.level), at_level(b, c, to.level), at_level(b, c, tops[1]), at_level(b, a, tops[0])];
            let inward = Vec3::from_array(at_level(b, from.at, 0.0)) - Vec3::from_array(at_level(b, a, 0.0));
            face(&mut b.shaped, &wall, GroundInk::Masonry, tract, inward);
            continue;
        }
        let steep = fa.0.far(a) > 0.0 && ((fa.1 - from.level).abs() as f64) > fa.0.far(a) * 1.1;
        let ink = if steep { inks::rock(&here.sight.facts, here.sight.land.under(a).map_or(RockId(0), |u| u.rock)) } else { GroundInk::Grass };
        let slope = [at_level(b, a, from.level + up), at_level(b, c, to.level + up), at_level(b, fc.0, fc.1), at_level(b, fa.0, fa.1)];
        // Two flat halves: its four corners seldom lie in one plane.
        face(&mut b.shaped, &[slope[0], slope[1], slope[2]], ink, tract, Vec3::Y);
        face(&mut b.shaped, &[slope[0], slope[2], slope[3]], ink, tract, Vec3::Y);
    }
    let (la, lb) = (from.level, to.level);
    let (sa, sb) = (from.at, to.at);
    let whole = sa.far(sb).max(0.1);
    on_top(b, laid, from, to, move |_, s| la + (lb - la) * (sa.far(s) / whole).min(1.0) as f32 + 0.14);
}

/// Rails, and the line down the middle of a tarred road.
fn on_top(b: &mut Bench, laid: &Laid, from: &Section, to: &Section, height: impl Fn(&Bench, Spot) -> f32) {
    if (laid.rails == 0 && !laid.line) || !touches(b, &[from.at, to.at]) { return; }
    let tract = u32::MAX;
    let mut ribbon = |u: f64, wide: f64, t0: f64, t1: f64, ink: GroundInk| {
        let at = |t: f64, by: f64| from.at.step(from.angle + QUARTER, u + by).toward(to.at.step(to.angle + QUARTER, u + by), t);
        let spots = [at(t0, wide / 2.0), at(t1, wide / 2.0), at(t1, -wide / 2.0), at(t0, -wide / 2.0)];
        let quad = spots.map(|s| { let z = height(b, s); at_level(b, s, z) });
        face(&mut b.shaped, &quad, ink, tract, Vec3::Y);
    };
    if laid.line {
        // Dashes as long as a stride of the road's own measure, wherever the stretch begins.
        ribbon(if laid.parted { from.half * 0.5 } else { 0.0 }, 0.4, 0.15, 0.6, GroundInk::Salt);
        if laid.parted { ribbon(-from.half * 0.5, 0.4, 0.15, 0.6, GroundInk::Salt); }
    }
    // As far apart as the wheels of what is drawn on them.
    const GAUGE_M: f64 = 1.435 * LARGE;
    for t in 0..laid.rails {
        let middle = track(laid.half, laid.rails, t);
        for side in [-0.5, 0.5] { ribbon(middle + side * GAUGE_M, 0.42, 0.0, 1.0, GroundInk::Concrete); }
    }
}

/// How far to the left of the middle of its bed a track lies.
pub(super) fn track(half: f64, tracks: usize, n: usize) -> f64 { if tracks < 2 { 0.0 } else { half * ((n as f64 + 0.5) / tracks as f64 * 2.0 - 1.0) * 0.82 } }

/// Navvies on a line that is being built. As far as they have come it is cut into the land and
/// banked up over it just as it will be when it opens, but of bare earth, without rails or
/// water; and hands, heaps and a digger are at the head of it. Under a hill nothing is seen but
/// the mouths, and as long as the head of the work is in there, or over water, they are at
/// whichever end is nearer. The line has no number of its own before it is open, so it is drawn
/// from its plan.
pub(super) fn being_built(b: &mut Bench, here: &Here) {
    if b.detail == Detail::Far { return; }
    let sight = here.sight;
    let reach = b.bounds.grown(REACH_M);
    for pid in &here.ix.rising_ways {
        let p = &sight.board.projects[*pid];
        let ProjectWhat::Way { line: plan, lanes, .. } = &p.what else { continue };
        if !plan.line.bounds().meets(&reach) { continue; }
        // One that is bettered where it lies goes on being used; nothing new is dug.
        if plan.in_place { continue; }
        let Some(kind) = sight.facts.way_kinds.get(plan.kind) else { continue };
        let Some(mut course) = Course::planned(sight, plan) else { continue };
        if kind.worn { course.wades(here); }
        let of = Thing::Project(*pid);
        let come = course.long * seen::done(p.share_done) as f64;
        // Wires and what goes through the air have no bed.
        let half = half_of(kind, *lanes);
        if half > 0.0 && come > 0.0 {
            let laid = Laid { ink: GroundInk::Dirt, half, medium: if kind.medium == Medium::Canal { Medium::Canal } else { Medium::Road }, rails: 0, line: false, parted: false, paved: Vec::new() };
            lay(b, here, &course, &laid, &reach, [0.0, come]);
            for s in course.spans.iter().filter(|s| s.what == PieceWhat::Tunnel) {
                for m in [s.from, s.to] { if come >= m { bridges::mouth(b, here, None, &course, m, half.min(25.0), of); } }
            }
        }
        if !matches!(p.state, ProjectState::Rising) { continue; }
        // The piers of a bridge stand in the valley before anything lies on them.
        if half > 0.0 { for s in course.spans.iter().filter(|s| matches!(s.what, PieceWhat::Bridge | PieceWhat::Viaduct) && s.to - s.from > 40.0 && come > s.from - 150.0 && come < s.to) { bridges::piers(b, here, &course, s, half, of); } }

        // Where they are at work, and which way the bed they came on lies.
        let under = course.spans.iter().find(|s| come > s.from && come < s.to);
        let (m, back) = match under {
            Some(s) if s.to - come < come - s.from => (s.to, 0.0),
            Some(s) => (s.from, maths::PI),
            None => (come.max(1.0), maths::PI),
        };
        let (head, angle) = course.at(m);
        if !b.bounds.grown(40.0).holds(head) { continue; }
        let back = angle + back;
        // They stand on the bed, which may lie deep in a cutting or high on a bank. At the far
        // end of a tunnel or a bridge there is no bed yet, and they stand on the land.
        let level = course.level(m);
        let level = (m <= come.max(1.0) && (level - sight.land.height(head)).abs() >= given::LIES_M.value as f32).then_some(level);
        let own = luck(p.key, "navvies");
        let stand = |b: &mut Bench, what: Kit, at: Spot, turn: u8| {
            let item = Item::new(what, at, back + maths::PI, of).turn(turn);
            match level { Some(z) => item.level(z).put(b), None => item.put(b) }
        };
        let side = half.clamp(3.0, 9.0) * 0.55;
        for i in 0..3 {
            let at = head.step(back, 19.0 + 7.0 * i as f64).step(back + QUARTER, side * (i as f64 - 1.0));
            stand(b, Kit::Heap { ink: if i == 1 { Ink::Gravel } else { Ink::Mud }, wide: 26 + 6 * i as u16 }, at, turn_of(own.nth(i as i64)));
        }
        dust(b, head.step(back, 4.0), level.unwrap_or_else(|| sight.land.height(head)), if here.year >= 1865 { 0.8 } else { 0.4 });
        if here.year >= 1865 { stand(b, Kit::Mine(kit::MinePart::Digger { decade: decade(here.year - 6) }), head.step(back, 7.0), turn_of(own)); }
        if b.detail == Detail::Near { people::about(b, head.step(back, 12.0), 2.0, half.clamp(5.0, 11.0), if here.year < 1900 { 12 } else { 4 }, PersonState::Working, p.key, level, of); }
    }
}

/// A railway or a canal that was given up: its bed in the grass, for as long as one can
/// find it.
fn old_line(b: &mut Bench, here: &Here, id: LinkId, reach: &Bounds) {
    let l = &here.sight.ways.links[id];
    if !l.line.bounds().meets(reach) { return; }
    let Some(course) = Course::plain(here.sight, id) else { return };
    let laid = Laid { ink: if course.medium == Medium::Canal { GroundInk::Mud } else { GroundInk::Scree }, half: half_way(here.sight, id) * 0.8, medium: Medium::Road, rails: 0, line: false, parted: false, paved: Vec::new() };
    lay(b, here, &course, &laid, reach, [0.0, course.long]);
}
