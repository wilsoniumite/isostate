//! The water side of a street that runs along a quay: a wall down into the water, paving from the
//! street to its edge, a crane or two, and the boats that belong to the town.
//!
//! A harbour with a yard of its own is drawn in `stations`. This is what a town had before it
//! built one: carts drew up between the houses and the boats.

use super::around::{apart, half_way};
use super::course::Course;
use super::index::Here;
use super::places;
use super::put::*;
use crate::GroundInk;
use crate::inner::Bench;
use base::*;
use board::Thing;
use facts::Medium;
use kit::{Load, PieceWhat, Vehicle, VehicleWhat, WayPart};
use land::Wet;

/// Metres between the places at which the edge of the water is looked for.
const EACH_M: f64 = 10.0;
/// The water may be so far from the paving for there to be a quay.
const FAR_M: f64 = 34.0;
/// A boat that lies there for so many people, and never more than so many boats.
const PEOPLE_A_BOAT: f64 = 1800.0;
const BOATS: usize = 7;
const PEOPLE_A_CRANE: f64 = 6000.0;
/// So far off a harbour of the town may lie.
const HARBOUR_M: f64 = 4000.0;

/// A place along it: on the edge of the paving, on the edge of the water, how high the quay is
/// and how high the water.
#[derive(Clone, Copy)]
struct At { inner: Spot, outer: Spot, along: f64, level: f32, water: f32 }

pub(super) fn put(b: &mut Bench, here: &Here, id: StreetId) {
    let land = &here.sight.land;
    let s = &land.streets[id];
    if b.size > 3 || !s.line.bounds().grown(FAR_M + 60.0).meets(&b.bounds) { return; }
    let side = -places::dry_side(here, &s.line);
    let half = s.half_m as f64 - 0.5;
    let wet = |at: Spot| land.under(at).is_some_and(|u| u.wet != Wet::Dry);
    let over = Crossings::near(here, &s.line.bounds().grown(FAR_M + 40.0));
    let many = (s.line.length_m() / EACH_M) as usize;
    let at = |i: usize| -> Option<At> {
        let (on, along) = s.line.at(i as f64 * EACH_M)?;
        let out = along + side * QUARTER;
        let inner = on.step(out, half);
        let mut far = half + 1.0;
        while !wet(on.step(out, far)) { far += 1.0; if far > half + FAR_M { return None; } }
        // The wall stands a little way out, where a boat still floats at low water.
        let outer = on.step(out, far + 2.0);
        // A road goes down to its bridge or its ford there.
        if over.comes_near(inner, outer, EACH_M / 2.0) { return None; }
        let water = afloat(b, on.step(out, far + 6.0)).or_else(|| afloat(b, outer))?;
        Some(At { inner, outer, along, level: (0..=4).map(|k| b.ground(on.step(out, maths::lerp(half, far, k as f64 / 4.0)))).fold(water + 1.6, f32::max) + 0.12, water })
    };
    let found: Vec<Option<At>> = (0..=many).map(at).collect();
    let tract = tract_of(b, s.line.at(s.line.length_m() / 2.0).map_or(s.line.0[0], |x| x.0));
    let up = glam::Vec3::Y;
    let toward_water = |a: f64| { let out = a + side * QUARTER; glam::Vec3::new(maths::cos(out) as f32, 0.0, -maths::sin(out) as f32) };
    let rows: Vec<&[Option<At>]> = found.split(|a| a.is_none()).filter(|r| r.len() > 2).collect();
    for row in &rows {
        let row: Vec<At> = row.iter().flatten().copied().collect();
        for w in row.windows(2) {
            let (p, q) = (w[0], w[1]);
            if !touches(b, &[p.inner, q.inner, p.outer, q.outer]) { continue; }
            b.quays.push(Ring(vec![p.inner, q.inner, q.outer, p.outer]));
            b.taken.push((Ring(if side > 0.0 { vec![p.inner, q.inner, q.outer, p.outer] } else { vec![p.outer, q.outer, q.inner, p.inner] }), GroundInk::Paving));
            let corner = |s: Spot, z: f32| at_level(b, s, z);
            let top = [corner(p.inner, p.level), corner(q.inner, q.level), corner(q.outer, q.level), corner(p.outer, p.level)];
            let wall = [corner(p.outer, p.water - 5.0), corner(q.outer, q.water - 5.0), corner(q.outer, q.level), corner(p.outer, p.level)];
            face(&mut b.shaped, &top, GroundInk::Paving, tract, up);
            face(&mut b.shaped, &wall, GroundInk::Masonry, tract, toward_water(p.along));
        }
        // Closed at both ends.
        for (end, way) in [(row[0], maths::PI), (row[row.len() - 1], 0.0)] {
            if !touches(b, &[end.inner, end.outer]) { continue; }
            let corners = [at_level(b, end.inner, end.water - 5.0), at_level(b, end.outer, end.water - 5.0), at_level(b, end.outer, end.level), at_level(b, end.inner, end.level)];
            let a = end.along + way;
            face(&mut b.shaped, &corners, GroundInk::Masonry, tract, glam::Vec3::new(maths::cos(a) as f32, 0.0, -maths::sin(a) as f32));
        }
    }
    let people = here.sight.board.towns.get(s.town).map_or(0.0, |t| t.people as f64);
    furnish(b, here, id, &rows, side, people, &over);
}

/// Roads and rails where they go over water near a quay, on a bridge, on a boat or through it, each with half its width.
struct Crossings(Vec<(Spot, Spot, f64)>);

impl Crossings {
    fn near(here: &Here, box_: &base::geo::Bounds) -> Crossings {
        let sight = here.sight;
        let mut out = Vec::new();
        for id in sight.ways.links_in(box_, sight.day) {
            if !sight.facts.way_kinds.get(sight.ways.links[id].kind).is_some_and(|k| matches!(k.medium, Medium::Road | Medium::Rail)) { continue; }
            let Some(course) = Course::of(here, id) else { continue };
            let half = half_way(sight, id);
            for s in course.spans.iter().filter(|s| !s.over_a_way && s.what != ::ways::PieceWhat::Tunnel) {
                // Of a ferry only where she lands.
                if s.what == ::ways::PieceWhat::Ferry {
                    const LANDS_M: f64 = 25.0;
                    let far = LANDS_M.min((s.to - s.from) / 2.0);
                    out.extend([(s.from, s.from + far), (s.to, s.to - far)].map(|(a, z)| (course.at(a).0, course.at(z).0, half)));
                    continue;
                }
                let n = s.bays.max(((s.to - s.from) / 50.0).ceil() as usize).max(1);
                let at = |k: usize| course.at(maths::lerp(s.from, s.to, k as f64 / n as f64)).0;
                out.extend((0..n).map(|k| (at(k), at(k + 1), half)));
            }
        }
        Crossings(out)
    }
    /// Does one of them come so near to a stretch, over and above its own width?
    fn comes_near(&self, p: Spot, q: Spot, by: f64) -> bool { self.0.iter().any(|(a, b, half)| apart(p, q, *a, *b) < half + by) }
}

#[allow(clippy::too_many_arguments)]
fn furnish(b: &mut Bench, here: &Here, id: StreetId, rows: &[&[Option<At>]], side: f64, people: f64, over: &Crossings) {
    let Some(row) = rows.iter().max_by_key(|r| r.len()) else { return };
    let row: Vec<At> = row.iter().flatten().copied().collect();
    let (land, year) = (&here.sight.land, here.year);
    let of = Thing::Town(land.streets[id].town);
    let own = luck(land.streets[id].key, "a quay");
    let long = (row.len() - 1) as f64 * EACH_M;
    let place = |m: f64| row[((m / EACH_M).round() as usize).min(row.len() - 1)];
    let at_sea = land.boats_within(row[row.len() / 2].outer, 60.0).is_some_and(|w| matches!(w.0, Wet::Sea)) || near_sea(land, row[row.len() / 2].outer);
    // Where a harbour has been built the ships load there, at its cranes. Before the houses lie the few boats of those who live in them.
    let town = land.streets[id].town;
    let harbour = land.sites_in(&base::geo::Bounds::of(&[row[row.len() / 2].inner]).grown(HARBOUR_M), here.sight.day).into_iter().any(|id| here.rise(id).is_none() && land.sites.get(id).is_some_and(|x| x.what == land::SiteUse::Harbour && x.town == Some(town)));
    let kind = |i: usize| match (at_sea, year, if harbour { 0 } else { i % 3 }) {
        (false, ..1940, _) => VehicleWhat::Barge,
        (false, ..) => VehicleWhat::Rowboat,
        (true, ..1905, 1) if people > 15_000.0 => VehicleWhat::Sailer,
        (true, ..1895, _) => VehicleWhat::Smack,
        // The fleet went over to steam and then to motors.
        (true, ..1960, _) => VehicleWhat::Trawler,
        (true, ..) => if i == 0 && people > 15_000.0 { VehicleWhat::MotorShip } else { VehicleWhat::Trawler },
    };
    // The great crane for steel boxes stands in a port of its own and in no street.
    let crane = PieceWhat::Way(WayPart::HarbourCrane { decade: decade((year - 15).min(1960)) });
    let mut cranes = if harbour { 0 } else { ((people / PEOPLE_A_CRANE) as usize).min(4) };
    let many = ((people / PEOPLE_A_BOAT).ceil() as usize).clamp(1, if harbour { 2 } else { BOATS });
    // One after the other along the edge: each has a berth as long as she is, and where one ends and
    // the next begins there is room for a crane, clear of both.
    let mut from = own.why("the first").between(6.0, 26.0);
    for i in 0..many {
        let what = kind(i);
        let boat = PieceWhat::Vehicle(Vehicle { what, decade: decade(year - 10), load: if i % 2 == 0 { Load::Crates } else { Load::Barrels } });
        let [wide, whole] = takes(b, &boat);
        if from + whole > long - 2.0 { break; }
        let p = place(from + whole / 2.0);
        let ends = [place(from), place(from + whole)];
        from += whole;
        // Along a bend she lies between its two ends and not in it.
        let along = toward(ends[0].outer, ends[1].outer);
        let bow = (0..=4).map(|k| { let m = place(from - whole + whole * k as f64 / 4.0).outer; Frame::new(p.outer, along).uv(m)[1] * side }).fold(0.0, f64::max);
        let out = along + side * QUARTER;
        let at = p.outer.step(out, wide / 2.0 + 1.5 + bow);
        let floats = [-0.48, -0.25, 0.0, 0.25, 0.48].iter().all(|t| land.under(at.step(along, whole * t)).is_some_and(|u| u.wet != Wet::Dry));
        // Where a bridge lands, or a ferry, nobody makes fast.
        let clear = !over.comes_near(at.step(along, -whole / 2.0), at.step(along, whole / 2.0), wide / 2.0 + 1.0);
        if floats && clear {
            let turned = own.why("which way she lies").nth(i as i64).happens(0.5);
            // With her sails furled, if she has any: they are drawn so in the second half of the turns.
            Item::new(boat, at, along + if turned { maths::PI } else { 0.0 }, of).turn(4 + i as u8 % 4).level(p.water).put(b);
        }
        let gap = if cranes > 0 && (i % 2 == 0 || i + 1 == many) { 24.0 } else { own.why("a gap").nth(i as i64).between(9.0, 30.0) };
        if cranes > 0 && gap >= 24.0 && from + gap < long {
            cranes -= 1;
            let c = place(from + gap / 2.0);
            let out = c.along + side * QUARTER;
            Item::new(crane.clone(), c.outer.step(out, -5.0), out, of).turn(turn_of(own.nth(i as i64))).scaled(0.7).level(c.level).put(b);
        }
        from += gap;
    }
}

/// Ships come up a river mouth as well.
fn near_sea(land: &land::Land, at: Spot) -> bool {
    (0..12).any(|k| [250.0, 600.0].iter().any(|far| land.under(at.step(maths::TAU * k as f64 / 12.0, *far)).is_some_and(|u| u.wet == Wet::Sea)))
}
