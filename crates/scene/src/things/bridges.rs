//! What carries a way where the ground does not: bridges and viaducts as high as the way is,
//! the mouths of tunnels, the locks of a canal, and ferries. And what stands beside a way:
//! signals, a toll house, a lock keeper's cottage, gates where a road crosses the rails.
//!
//! The kit's bridges lie along x with their deck as high as they say, and the drawing makes
//! them taller with the hills, because they stand between two heights of the land. So each
//! is asked for by its true length and height in metres, and made as wide as the way.

use super::around::{Around, all_of};
use super::course::{Course, Lock, Span};
use super::index::Here;
use super::put::*;
use super::{inks, people};
use crate::inner::Bench;
use crate::{Lit, Mover, Placed};
use base::geo::Bounds;
use base::*;
use board::Thing;
use facts::Medium;
use kit::{Detail, Ink, Load, PersonState, Piece, PieceWhat, PlantPart, PlantWhat, State, Vehicle, VehicleWhat, WayPart};
use std::sync::Arc;
use ::ways::{Link, NodeWhat, PieceWhat as Holds};

/// The deck of the kit's bridges, and the size of its lock, in metres.
const DECK_M: f64 = 6.0;
const LOCK_M: [f64; 2] = [30.0, 9.0];
/// So far up the bank a landing stage begins.
const ASHORE_M: f64 = 2.5;
/// The dark arch of its tunnel mouth, and how high the wall round it stands: for a railway, and for the lower one of whatever else.
const ARCH_M: f64 = 7.0;
const FACE_M: [f64; 2] = [7.4, 3.8];

pub(super) fn put(b: &mut Bench, here: &Here, id: LinkId, course: &Course, half: f64) {
    let of = Thing::Link(id);
    let link = &here.sight.ways.links[id];
    for s in &course.spans {
        match s.what {
            Holds::Bridge | Holds::Viaduct => if !s.on_another { over(b, here, link, course, s, half, of) },
            Holds::Tunnel => {
                mouth(b, here, Some(link), course, s.from, half, of);
                mouth(b, here, Some(link), course, s.to, half, of);
            }
            Holds::Ferry => ferry(b, here, link, course, s, of),
            Holds::Ford => super::fords::put(b, course, s, half),
            _ => {}
        }
    }
    if b.detail == Detail::Far { return; }
    for (n, l) in course.locks.iter().enumerate() { lock(b, here, link, course, l, n, half, of); }
    match course.medium {
        Medium::Rail => {
            if half > 4.0 { signals(b, here, link, course, half, of); super::stations::drops_by_the_line(b, here, id, course, half, of); }
            super::overhead::put(b, here, link, course, half, of);
        }
        Medium::Road => beside_a_road(b, here, link, course, half, of),
        _ => {}
    }
}

/// A piece with a height of the land in it: sizes in true metres, not larger than life.
/// `climbs`: how many metres it goes up in one along itself.
#[allow(clippy::too_many_arguments)]
fn stand_true(b: &mut Bench, what: WayPart, at: Spot, base: f32, along: f64, size: [f32; 3], climbs: f32, of: Thing) {
    if !b.mine(at) { return; }
    let place = at_level(b, at, base);
    let piece = b.pieces.row(Piece { what: PieceWhat::Way(what), turn: 0 });
    b.placed.push(Placed { piece, at: place, turn: along as f32, size, of, risen: 1.0, lit: Lit::default(), climbs });
}

// ---------------------------------------------------------------- over

/// How a bridge of a way is built, from the builds the way's kind names and from its year.
#[derive(Clone, Copy, PartialEq)]
enum Built { Timber, Stone, Iron, Truss, Concrete, Hung }

fn built(here: &Here, link: &Link, by: Option<BuildId>, high: bool) -> Built {
    let all = &here.sight.facts;
    let kind = &all.way_kinds[link.kind];
    let named = if by.is_some() { by } else if high { kind.viaduct.or(kind.bridge) } else { kind.bridge.or(kind.viaduct) };
    // The word before the first line of its name says what it is of.
    let name = named.and_then(|b| all.builds.get(b)).map_or("", |b| b.name.as_str());
    let year = link.opened.year();
    match name {
        n if n.starts_with("timber") => Built::Timber,
        n if n.starts_with("iron") => if year < 1865 { Built::Iron } else { Built::Truss },
        n if n.starts_with("concrete") || n.starts_with("road_span") || n.starts_with("motorway") => Built::Concrete,
        n if n.starts_with("steel") || n.starts_with("girder") || n.starts_with("rail_bridge") || n.starts_with("great") => Built::Truss,
        _ => if year >= 1930 { Built::Concrete } else { Built::Stone },
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn over(b: &mut Bench, here: &Here, link: &Link, course: &Course, s: &Span, half: f64, of: Thing) {
    let land = &here.sight.land;
    let long = s.to - s.from;
    let middle = ((s.from + s.to) / 2.0) as f32;
    let by = link.pieces.iter().find(|p| p.what == Holds::Bridge && p.from_m <= middle && middle <= p.to_m).and_then(|p| p.by);
    // Over a motorway every road goes on a bridge of the motorway's years, however old it is itself.
    let how = if s.by_a_way { Built::Concrete } else { built(here, link, by, s.what == Holds::Viaduct || long > 90.0) };
    // Over wide water, where no pier can stand, a road hangs on cables.
    let deep = |m: f64| land.under(course.at(m).0).is_some_and(|u| u.wet != land::Wet::Dry);
    let wet = (0..12).filter(|k| deep(s.from + long * (*k as f64 + 0.5) / 12.0)).count() as f64 / 12.0 * long;
    let how = if matches!(how, Built::Truss | Built::Concrete) && course.medium == Medium::Road && wet > 190.0 && s.bays < 2 && link.opened.year() >= 1880 { Built::Hung } else { how };
    // One piece reaches about so far. Where the bridge bends they end at its joints.
    let each: f64 = match how { Built::Timber => 24.0, Built::Stone => 48.0, Built::Iron => 32.0, Built::Truss => 44.0, Built::Concrete => 44.0, Built::Hung => long.min(420.0) };
    let bays = s.bays.max(1);
    let n = bays * (long / bays as f64 / each).ceil().max(1.0) as usize;
    let step = long / n as f64;
    let wide = (half * 2.0 / DECK_M) as f32;
    // All of it is built of one stone, whatever lies under its far end.
    let arches = inks::arches(here, course.at(middle as f64).0, link.opened.year().min(1929));
    for i in 0..n {
        let (m0, m1) = (s.from + step * i as f64, s.from + step * (i + 1) as f64);
        let (p, q) = (course.at(m0).0, course.at(m1).0);
        let middle = p.toward(q, 0.5);
        if !b.mine(middle) { continue; }
        let (a, z) = (course.level(m0), course.level(m1));
        let (level, climbs) = ((a + z) / 2.0, (z - a) / p.far(q).max(1.0) as f32);
        // Down to the ground where that is deepest under it, and a little way into it.
        let deepest = (0..=6).map(|k| { let t = k as f64 / 6.0; a + (z - a) * t as f32 - land.height(p.toward(q, t)) }).fold(f32::MIN, f32::max) + 1.0;
        let high = (deepest.max(2.0) * 2.0).ceil() / 2.0;
        let (l, h) = (dm(p.far(q) + 0.4, 0.1), dm(high as f64, 0.5));
        let what = match how {
            Built::Timber => WayPart::TimberBridge { long: l, high: h },
            Built::Stone => WayPart::StoneArch { long: l, high: h, ink: arches },
            Built::Iron => WayPart::IronBridge { long: l, high: h },
            Built::Truss => WayPart::Truss { long: l, high: h },
            Built::Concrete => WayPart::ConcreteBridge { long: l, high: h },
            Built::Hung => WayPart::Cable { long: l, high: h, stayed: link.opened.year() >= 1970 },
        };
        // Its deck lies just where the way does.
        let along = toward(p, q);
        stand_true(b, what, middle, level + 0.05 - high, along, [1.0, 1.0, wide], climbs, of);
        if course.medium == Medium::Canal && link.closed.is_none_or(|c| c > here.sight.day) {
            // An aqueduct: the water goes over in a trough.
            let trough = PlantPart { what: PlantWhat::Pond, decade: 180, wide: l, deep: dm(half * 1.4, 0.1), tall: 6, wall: Ink::GreyStone, state: State::InUse };
            let at = at_level(b, middle, level);
            let piece = b.pieces.row(Piece { what: PieceWhat::Plant(trough), turn: 0 });
            b.placed.push(Placed { piece, at, turn: along as f32, size: [1.0; 3], of, risen: 1.0, lit: Lit::default(), climbs: 0.0 });
        }
    }
}

/// The piers of a bridge that is being built, each as high as its deck will be.
pub(super) fn piers(b: &mut Bench, here: &Here, course: &Course, s: &Span, half: f64, of: Thing) {
    let land = &here.sight.land;
    let long = s.to - s.from;
    let n = (long / 40.0).ceil().max(2.0) as usize;
    for i in 1..n {
        let m = s.from + long * i as f64 / n as f64;
        let (at, angle) = course.at(m);
        let foot = land.height(at) - 1.0;
        let high = ((course.level(m) - foot).max(2.0) * 2.0).floor() / 2.0;
        stand_true(b, WayPart::Pier { high: dm(high as f64, 0.5), ink: inks::arches(here, at, here.year) }, at, foot, angle, [1.0, 1.0, (half * 2.0 / DECK_M) as f32], 0.0, of);
    }
}

// ---------------------------------------------------------------- under

/// How many times as large as the kit's the mouth of a tunnel is, for half the width of its way.
fn times(half: f64) -> f64 { (half * 2.0 / ARCH_M).clamp(1.0, 5.0) }

/// How high the wall round the mouth at so many metres stands. Under a road it is no higher than that.
pub(super) fn mouth_m(here: &Here, course: &Course, m: f64, half: f64) -> f64 {
    let whole = FACE_M[usize::from(course.medium != Medium::Rail)] * times(half);
    let under_a_way = course.spans.iter().any(|s| s.what == Holds::Tunnel && s.by_a_way && (s.from == m || s.to == m));
    if under_a_way { whole.min((here.sight.land.height(course.at(m).0) - course.level(m)).max(1.0) as f64 + 0.3) } else { whole }
}

/// The mouth of a tunnel that begins or ends so many metres along, looking out along the
/// cutting that leads to it.
pub(super) fn mouth(b: &mut Bench, here: &Here, link: Option<&Link>, course: &Course, m: f64, half: f64, of: Thing) {
    // A tunnel that begins at a station or a street has its mouth hidden there.
    if m < 1.0 || m > course.long - 1.0 { return; }
    let (at, angle) = course.at(m);
    let rail = course.medium == Medium::Rail;
    let high = mouth_m(here, course, m, half) / FACE_M[usize::from(!rail)];
    // One that is being dug has no year of its own yet.
    let year = link.map_or(here.year, |l| l.opened.year());
    // Where the way goes on into the hill, out is back the way one came.
    let out = if course.span(m + 0.5) == Some(Holds::Tunnel) { angle + maths::PI } else { angle };
    Item::new(PieceWhat::Way(WayPart::TunnelMouth { rail, decade: decade(year), ink: inks::arches(here, at, year) }), at, out, of).sized([times(half), high, times(half)]).level(course.level(m)).put(b);
}

// ---------------------------------------------------------------- water

#[allow(clippy::too_many_arguments)]
fn lock(b: &mut Bench, here: &Here, link: &Link, course: &Course, l: &Lock, n: usize, half: f64, of: Thing) {
    let (at, angle) = course.at(l.at);
    let (low, high) = (l.from.min(l.to), l.from.max(l.to));
    let rise = (high - low).max(1.0);
    // Its upper gate is on the side of x, so it is turned to look uphill along the way.
    let uphill = if l.to >= l.from { angle } else { angle + maths::PI };
    let size = [(l.half * 2.0 / LOCK_M[0]) as f32, 1.0, (half * 2.0 / LOCK_M[1]) as f32];
    let f = Frame::new(at, angle);
    let ground = f.ring(Oblong { u0: -l.half, u1: l.half, v0: -half - 1.0, v1: half + 1.0 });
    b.taken.push((ground.clone(), crate::GroundInk::Paving));
    if touches(b, &ground.0) {
        // The floor of the chamber, let into the slope, and its sides up to the land.
        let tract = tract_of(b, at);
        floor(b, &ground, low - 0.3, crate::GroundInk::Mud, tract);
        let outer: Vec<Spot> = f.ring(Oblong { u0: -l.half, u1: l.half, v0: -half - 4.0, v1: half + 4.0 }).0;
        for side in [0usize, 2] {
            let (i, j) = (side, side + 1);
            let land = &here.sight.land;
            let quad = [at_level(b, ground.0[i], high + 0.3), at_level(b, ground.0[j], high + 0.3), at_level(b, outer[j], land.height(outer[j])), at_level(b, outer[i], land.height(outer[i]))];
            face(&mut b.shaped, &quad, crate::GroundInk::Grass, tract, glam::Vec3::Y);
        }
    }
    stand_true(b, WayPart::Lock { high: dm(rise as f64, 0.1) }, at, low - 0.25, uphill, size, 0.0, of);
    if n % 3 != 0 { return; }
    let side = if luck(link.key, "the keeper's side").happens(0.5) { 1.0 } else { -1.0 };
    let door = f.spot(l.half * 0.5, side * (half + 14.0));
    let around = Around::of(here, &Bounds::of(&[door]).grown(30.0));
    if around.is_free(here.sight, door, f.spot(-l.half * 0.3, side * (half + 14.0)), &|s| if s.of == super::around::Runs::Link(link_of(of)) { 0.0 } else { all_of(s) }) {
        b.taken.push((f.ring(Oblong::about(l.half * 0.5, side * (half + 14.0), 26.0, 20.0)), crate::GroundInk::Garden));
        Item::new(PieceWhat::Way(WayPart::LockCottage), door, angle - side * QUARTER, of).turn(turn_of(luck(link.key, "a lock keeper").nth(n as i64))).put(b);
    }
}
fn link_of(of: Thing) -> LinkId { if let Thing::Link(l) = of { l } else { LinkId(u32::MAX) } }

/// A boat that goes over and comes back: rowed, then under steam or a motor where the water
/// is wide enough for it.
fn ferry(b: &mut Bench, here: &Here, link: &Link, course: &Course, s: &Span, of: Thing) {
    let long = s.to - s.from;
    let middle = course.at((s.from + s.to) / 2.0).0;
    // Each landing stage belongs to the patch in which it lies, and the boat to that of the middle of the water.
    if long < 12.0 || !(b.mine(middle) || touches(b, &[course.at(s.from).0]) || touches(b, &[course.at(s.to).0])) { return; }
    let year = here.year;
    let what = if long < 400.0 || year < 1830 { VehicleWhat::Rowboat } else { VehicleWhat::Ferry };
    let boat = PieceWhat::Vehicle(Vehicle { what, decade: decade(year - 10), load: Load::Empty });
    // One for a narrow water is a small one, or she would lie from bank to bank, and those that carry a
    // hundred cars came with the cars. She stops with her bow at the bank and not on it.
    let whole = takes(b, &boat).into_iter().fold(1.0, f64::max);
    let larger = if what == VehicleWhat::Ferry { (long / 12.0 / whole).clamp(0.2, if year < 1955 { 0.45 } else { 1.0 }) } else { 1.0 };
    // From one bank to the other, on the water and not up the beach.
    let level = afloat(b, middle).unwrap_or(course.level(s.from).min(course.level(s.to)) - 0.4);
    // Where the way itself ends in the water that is seen, she goes straight on.
    let place = |m: f64| {
        let (at, angle) = course.at(m.clamp(0.0, course.long));
        (at.step(angle, m - m.clamp(0.0, course.long)), angle)
    };
    let wet = |m: f64| { let (x, y) = place(m).0.m(); b.courses.bank([x, y]).is_some_and(|k| k.off < 0.0) };
    // Where she only meets another way out on the water there is no shore, and she goes as far as they do.
    let ashore = |end: f64, by: f64| (0..60).map(|k| end + by * k as f64).find(|m| !wet(m + by));
    let shores = [ashore(s.from, -1.5), ashore(s.to, 1.5)];
    let (from, to) = (shores[0].unwrap_or(s.from), shores[1].unwrap_or(s.to));
    let over = to - from;
    // A landing stage on either bank, smaller by a narrow water, with its top a step over that. She turns round before it and not on it.
    let stage = (over / 60.0).clamp(0.35, 1.0);
    let reach = takes(b, &PieceWhat::Way(WayPart::Quay { long: 40 }))[1] * stage - ASHORE_M;
    let keeps = (whole * larger * 0.55 + reach).min(over * 0.42);
    let steps = (over / 25.0).ceil().max(2.0) as usize;
    let line: Vec<[f32; 3]> = (0..=steps).map(|k| at_level(b, place(from + keeps + (over - 2.0 * keeps) * k as f64 / steps as f64).0, level)).collect();
    if b.detail != Detail::Far {
        let middle = (reach - ASHORE_M) / 2.0;
        for (m, back, shore) in [(from + middle, maths::PI, shores[0]), (to - middle, 0.0, shores[1])] {
            if shore.is_none() { continue; }
            let (at, angle) = place(m);
            let long = if what == VehicleWhat::Ferry { 90 } else { 40 };
            // The water is as high as the hills are drawn, and the stage itself is not.
            Item::new(PieceWhat::Way(WayPart::Quay { long }), at, angle + back + maths::PI, of).scaled(stage).level(level - 1.4 * (LARGE * stage) as f32 / crate::HILLS).put(b);
        }
    }
    if !b.mine(middle) { return; }
    // She draws no wake: it would lie on the quay behind her whenever she sets out.
    let pieces = vec![b.pieces.row(Piece { what: boat, turn: 0 })];
    let boat = Mover { pieces, line: Arc::new(line), metres_a_second: if what == VehicleWhat::Ferry { 7.0 } else { 2.5 }, begins: luck(link.key, "the ferry").unit() as f32, back: true, fades: [false; 2], larger: larger as f32, home: Vec::new(), dust: 0.0, of };
    sails(b, boat, middle);
}

// ---------------------------------------------------------------- beside

fn signals(b: &mut Bench, here: &Here, link: &Link, course: &Course, half: f64, of: Thing) {
    const APART_M: f64 = 1100.0;
    let n = (course.long / APART_M).floor() as usize;
    for i in 0..n {
        let m = APART_M * (i as f64 + 0.5);
        if course.span(m).is_some() { continue; }
        let (at, angle) = course.at(m);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let spot = at.step(angle + side * QUARTER, half + 0.6);
        Item::new(PieceWhat::Way(WayPart::Signal { decade: decade(here.year - 12) }), spot, angle + if side > 0.0 { maths::PI } else { 0.0 }, of).turn(i as u8 % 8).level(course.level(m)).put(b);
    }
    // A box where a line parts from another.
    let ways = &here.sight.ways;
    for (end, m) in [(0usize, 40.0f64), (1, course.long - 40.0)] {
        if course.long < 200.0 { continue; }
        let node = &ways.nodes[link.ends[end]];
        let rails = || node.links.iter().filter(|l| ways.links[**l].closed.is_none_or(|c| c > here.sight.day) && here.sight.facts.way_kinds.get(ways.links[**l].kind).is_some_and(|k| k.medium == Medium::Rail && k.wide_m > 5.0));
        // Only one of the lines that meet there has it.
        if rails().count() < 3 || rails().min() != Some(&link_of(of)) || here.year > 1985 { continue; }
        let (at, angle) = course.at(m);
        Item::new(PieceWhat::Way(WayPart::SignalBox), at.step(angle + QUARTER, half + 8.0), angle - QUARTER, of).level(course.level(m)).put(b);
    }
    crossings(b, here, link, course, of);
    helpers(b, here, link, course, half, of);
}

/// Where a line climbs more than an engine can pull: a house with an engine that winds the trains
/// up on a rope, and in later years the shed of the one that pushes from behind.
fn helpers(b: &mut Bench, here: &Here, link: &Link, course: &Course, half: f64, of: Thing) {
    const OVER_M: f64 = 700.0;
    let year = here.year;
    // Where the way itself says that there is a rope, its engine stands at the head of that slope.
    let ropes: Vec<&ways::Piece> = link.pieces.iter().filter(|p| p.what == ways::PieceWhat::Rope).collect();
    if !ropes.is_empty() {
        for p in ropes {
            let (a, c) = (p.from_m as f64, p.to_m as f64);
            let head = if course.level(a) > course.level(c) { a } else { c };
            let (at, angle) = course.at(head);
            let [_, deep] = takes(b, &PieceWhat::Way(WayPart::WindingHouse));
            // On whichever side there is room, and else at the end of the rails.
            let sides = [QUARTER, -QUARTER].map(|q| at.step(angle + q, half + deep / 2.0 + 3.0));
            let free = |s: &Spot| {
                let around = Around::of(here, &Bounds::of(&[*s]).grown(60.0));
                around.is_free(here.sight, at.toward(*s, 0.5), *s, &|s| if s.of == super::around::Runs::Link(link_of(of)) { 0.0 } else { all_of(s) })
            };
            let spot = sides.into_iter().find(|s| free(s)).unwrap_or(sides[0]);
            let faces = toward(spot, at);
            Item::new(PieceWhat::Way(WayPart::WindingHouse), spot, faces, of).turn(turn_of(luck(link.key, "the engine of the rope"))).level(course.level(head)).put(b);
            smoke(b, spot, course.level(head), 13.9, Ink::Smoke, 0.4);
        }
        return;
    }
    if !(1825..1970).contains(&year) || course.long < OVER_M * 1.5 { return; }
    let n = ((course.long - OVER_M) / 200.0).ceil() as usize;
    let steepest = (0..=n).map(|i| (course.long - OVER_M) * i as f64 / n.max(1) as f64).map(|m| (m, (course.level(m + OVER_M) - course.level(m)) as f64 / OVER_M)).max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
    let Some((m, grade)) = steepest else { return };
    let old = link.opened.year() < 1860 && year < 1890;
    // One in thirty for a rope, one in fifty for a helper.
    if grade.abs() < if old { 0.033 } else { 0.02 } { return; }
    let up = grade > 0.0;
    // The rope is wound at the head of the slope, and the helper waits at its foot.
    let at_m = if old == up { m + OVER_M } else { m };
    if course.span(at_m).is_some() { return; }
    let (at, angle) = course.at(at_m);
    let what = if old { WayPart::WindingHouse } else { WayPart::EngineShed };
    let [_, deep] = takes(b, &PieceWhat::Way(what.clone()));
    let spot = at.step(angle + QUARTER, half + deep / 2.0 + 3.0);
    let around = Around::of(here, &Bounds::of(&[spot]).grown(60.0));
    if !around.is_free(here.sight, at.step(angle + QUARTER, half + 1.5), at.step(angle + QUARTER, half + deep + 4.0), &|s| if s.of == super::around::Runs::Link(link_of(of)) { 0.0 } else { all_of(s) }) { return; }
    Item::new(PieceWhat::Way(what), spot, angle - QUARTER, of).turn(turn_of(luck(link.key, "a helper on the slope"))).level(course.level(at_m)).put(b);
    // Out of its chimney, which stands over the roof.
    if old { smoke(b, spot, course.level(at_m), 13.9, Ink::Smoke, 0.4); }
}

/// Gates where a road goes over the rails on the level.
fn crossings(b: &mut Bench, here: &Here, link: &Link, course: &Course, of: Thing) {
    let ways = &here.sight.ways;
    for other in ways.links_in(&b.bounds, here.sight.day) {
        let road = here.sight.facts.way_kinds.get(ways.links[other].kind).is_some_and(|k| k.medium == Medium::Road);
        if !road || !ways.links[other].line.bounds().meets(&link.line.bounds()) { continue; }
        let Some(o) = Course::of(here, other) else { continue };
        let mut m = 0.0;
        for w in link.line.0.windows(2) {
            let whole = w[0].far(w[1]);
            let near = Bounds::of(w);
            for v in ways.links[other].line.0.windows(2) {
                if !near.meets(&Bounds::of(v)) || !base::geo::cross(w[0], w[1], v[0], v[1]) { continue; }
                // Where along the rails the two lines meet.
                let (d0, d1) = (w[0].side(v[0], v[1]) as f64, w[1].side(v[0], v[1]) as f64);
                let t = if (d0 - d1).abs() > 1.0 { (d0 / (d0 - d1)).clamp(0.0, 1.0) } else { 0.5 };
                let at = w[0].toward(w[1], t);
                let on = ways.links[other].line.nearest(at).map_or(0.0, |n| n.1);
                let (rails, wheels) = (course.level(m + whole * t), o.level(on));
                if (rails - wheels).abs() as f64 > ways::GATE_M.value || course.span(m + whole * t).is_some() { continue; }
                Item::new(PieceWhat::Way(WayPart::Crossing { decade: decade(here.year - 12) }), at, toward(v[0], v[1]), of).level(rails).put(b);
            }
            m += whole;
        }
    }
    // The streets of a town go over it as well, on planks between the rails.
    let land = &here.sight.land;
    let half = super::around::half_way(here.sight, link_of(of));
    for id in land.streets_in(&b.bounds.grown(20.0), here.sight.day) {
        let s = &land.streets[id];
        if !s.line.bounds().meets(&link.line.bounds()) { continue; }
        for w in link.line.0.windows(2) {
            for v in s.line.0.windows(2) {
                if !base::geo::cross(w[0], w[1], v[0], v[1]) { continue; }
                let (d0, d1) = (w[0].side(v[0], v[1]) as f64, w[1].side(v[0], v[1]) as f64);
                let at = w[0].toward(w[1], if (d0 - d1).abs() > 1.0 { (d0 / (d0 - d1)).clamp(0.0, 1.0) } else { 0.5 });
                let along = link.line.nearest(at).map_or(0.0, |n| n.1);
                if course.span(along).is_some() || (course.level(along) - land.height(at)).abs() > 1.2 { continue; }
                let (on, _) = course.at(along);
                let runs = toward(v[0], v[1]);
                b.taken.push((Frame::new(on, runs).ring(Oblong::about(0.0, 0.0, half * 2.0 + 3.0, 2.0 * s.half_m as f64)), crate::GroundInk::Paving));
                // A road that runs along the street has its gates already.
                let road = ways.links_in(&Bounds::of(&[at]).grown(12.0), here.sight.day).into_iter().any(|l| here.sight.facts.way_kinds.get(ways.links[l].kind).is_some_and(|k| k.medium == Medium::Road));
                if !road { Item::new(PieceWhat::Way(WayPart::Crossing { decade: decade(here.year - 12) }), on, runs, of).level(course.level(along)).put(b); }
            }
        }
    }
}

/// A toll house where a road that asks a toll begins, and a petrol station on a tarred road
/// at the edge of a town with cars.
fn beside_a_road(b: &mut Bench, here: &Here, l: &Link, course: &Course, half: f64, of: Thing) {
    let sight = here.sight;
    let year = here.year;
    let mut wanted: Vec<(WayPart, f64, f64)> = Vec::new();
    if l.toll.iter().any(|t| t.0 > 0) && year < 1920 { wanted.push((WayPart::TollHouse, course.long.min(400.0) * 0.4, 13.0)); }
    let tarred = sight.facts.way_kinds.get(l.kind).is_some_and(|k| inks::surface(&sight.facts, k) == crate::GroundInk::Tar && k.wide_m < 20.0);
    if tarred && course.long > 2500.0 {
        for (end, m) in [(0usize, 1000.0), (1, course.long - 1000.0)] {
            let NodeWhat::Town(t) = sight.ways.nodes[l.ends[end]].what else { continue };
            let Some(face) = here.face(t) else { continue };
            // One to every few hundred cars, on the roads that lead out.
            if face.cars as f64 * face.people as f64 > 300.0 && luck(l.key, "a petrol station").nth(end as i64).happens(0.6) { wanted.push((WayPart::PetrolStation { decade: decade(year - 12) }, m, 30.0)); }
        }
    }
    for (what, m, off_m) in wanted {
        if course.span(m).is_some() { continue; }
        let (at, angle) = course.at(m);
        let side = if luck(l.key, "which side of the road").nth(m as i64).happens(0.5) { 1.0 } else { -1.0 };
        let out = angle + side * QUARTER;
        let spot = at.step(out, half + off_m);
        let around = Around::of(here, &Bounds::of(&[spot]).grown(60.0));
        let free = around.is_free(sight, at.step(out, half + 2.0), at.step(out, half + off_m * 1.8), &|s| if s.of == super::around::Runs::Link(link_of(of)) { 0.0 } else { all_of(s) });
        if !free { continue; }
        let level = sight.land.height(spot);
        if matches!(what, WayPart::PetrolStation { .. }) {
            let f = Frame::new(spot, angle);
            b.taken.push((f.ring(Oblong::about(0.0, 0.0, 60.0, off_m * 2.0)), crate::GroundInk::Tar));
        }
        Item::new(PieceWhat::Way(what.clone()), spot, out + maths::PI, of).level(level).put(b);
        if b.detail == Detail::Near && what == WayPart::TollHouse { people::about(b, at.step(out, half + 3.0), 0.5, 1.5, 1, PersonState::Walking, l.key, Some(level), of); }
    }
}

// ---------------------------------------------------------------- wires

/// Pylons along a line of wires, and a yard of transformers at either end.
pub(super) fn wires(b: &mut Bench, here: &Here) {
    if b.detail == Detail::Far && (b.bounds.hi.x as f64 - b.bounds.lo.x as f64) / geo::CM_IN_KM > 17.0 { return; }
    let sight = here.sight;
    for id in sight.ways.links_in(&b.bounds.grown(300.0), sight.day) {
        let l = &sight.ways.links[id];
        if !sight.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == Medium::Wire) { continue; }
        let Some(course) = Course::of(here, id) else { continue };
        let of = Thing::Link(id);
        const APART_M: f64 = 260.0;
        let n = (course.long / APART_M).ceil().max(1.0) as usize;
        for i in 1..n {
            let (at, angle) = course.at(course.long * i as f64 / n as f64);
            // Nobody sets one down in a yard, a street or a river: it goes a little further on.
            let around = Around::of(here, &Bounds::of(&[at]).grown(80.0));
            let free = [0.0, 25.0, -25.0, 50.0, -50.0].into_iter().map(|m| at.step(angle, m)).find(|s| around.is_free(sight, *s, *s, &|x| all_of(x) + 8.0));
            let Some(at) = free else { continue };
            Item::new(PieceWhat::Way(WayPart::Pylon { decade: decade(l.opened.year()) }), at, angle, of).put(b);
        }
        if b.detail == Detail::Far { continue; }
        for (end, m) in [(0usize, 0.0), (1, course.long)] {
            // At a works the transformers stand in its own yard.
            if matches!(sight.ways.nodes[l.ends[end]].what, NodeWhat::Gate(_)) { continue; }
            let (at, angle) = course.at(m);
            let around = Around::of(here, &Bounds::of(&[at]).grown(260.0));
            let in_ = if end == 0 { angle } else { angle + maths::PI };
            let Some(spot) = (0..12).map(|k| at.step(in_, 20.0 * k as f64)).find(|s| {
                let ring = Frame::new(*s, angle).ring(Oblong::about(0.0, 0.0, 66.0, 50.0));
                around.is_free_ring(sight, &ring, &all_of)
            }) else { continue };
            b.taken.push((Frame::new(spot, angle).ring(Oblong::about(0.0, 0.0, 62.0, 47.0)), crate::GroundInk::Gravel));
            Item::new(PieceWhat::Way(WayPart::Substation), spot, angle - QUARTER, of).put(b);
        }
    }
}
