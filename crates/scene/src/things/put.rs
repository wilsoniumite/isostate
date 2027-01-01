//! Standing pieces on the ground, and laying ground of one's own: the few moves that every
//! part of `things` is made of.

use crate::fields::On;
use crate::ground::lay::Cloth;
use crate::inner::Bench;
use crate::{GroundInk, GroundMesh, LARGER, Lit, Mover, Placed, Smoke};
use base::*;
use board::Thing;
use glam::Vec3;
use kit::{Ink, Piece, PieceWhat};
use land::Wet;

pub(super) const QUARTER: f64 = maths::PI / 2.0;
pub(super) const LARGE: f64 = LARGER as f64;

/// Luck that belongs to a thing and never to a day, so that it looks the same whenever and
/// however one comes to it.
pub(super) fn luck(of: Key, why: &str) -> Chance { Chance::new(0x100c).who(of).why(why) }
/// Small differences between one piece and the next.
pub(super) fn turn_of(luck: Chance) -> u8 { luck.why("a little different").below(8) as u8 }

/// Metres of life to the decimetres of a piece, in steps, so that pieces nearly alike are
/// one piece.
pub(super) fn dm(metres: f64, step_m: f64) -> u16 { ((metres / step_m).round().max(1.0) * step_m * 10.0).round().clamp(1.0, 60_000.0) as u16 }
/// The decade a thing was built, as the kit counts them.
pub(super) fn decade(year: i32) -> u8 { (year.div_euclid(10)).clamp(170, 205) as u8 }

/// A corner of a yard or a street with directions of its own: `u` along, `v` to the left.
/// Metres.
#[derive(Clone, Copy, Debug)]
pub(super) struct Frame { x: f64, y: f64, c: f64, s: f64, pub angle: f64 }

impl Frame {
    pub fn new(at: Spot, angle: f64) -> Frame {
        let (x, y) = at.m();
        Frame { x, y, c: maths::cos(angle), s: maths::sin(angle), angle }
    }
    pub fn spot(&self, u: f64, v: f64) -> Spot { Spot::from_m(self.x + u * self.c - v * self.s, self.y + u * self.s + v * self.c) }
    pub fn uv(&self, at: Spot) -> [f64; 2] { let (x, y) = at.m(); self.local([x, y]) }
    /// The same from metres on the sheet, and the way back.
    pub fn local(&self, at: [f64; 2]) -> [f64; 2] {
        let (dx, dy) = (at[0] - self.x, at[1] - self.y);
        [dx * self.c + dy * self.s, -dx * self.s + dy * self.c]
    }
    pub fn metres(&self, u: f64, v: f64) -> [f64; 2] { [self.x + u * self.c - v * self.s, self.y + u * self.s + v * self.c] }
    pub fn ring(&self, o: Oblong) -> Ring { Ring(vec![self.spot(o.u0, o.v0), self.spot(o.u1, o.v0), self.spot(o.u1, o.v1), self.spot(o.u0, o.v1)]) }
}

/// A piece of ground with four square corners, in the directions of a [`Frame`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Oblong { pub u0: f64, pub v0: f64, pub u1: f64, pub v1: f64 }

impl Oblong {
    pub fn about(u: f64, v: f64, wide: f64, deep: f64) -> Oblong { Oblong { u0: u - wide / 2.0, v0: v - deep / 2.0, u1: u + wide / 2.0, v1: v + deep / 2.0 } }
    pub fn middle(&self) -> [f64; 2] { [(self.u0 + self.u1) / 2.0, (self.v0 + self.v1) / 2.0] }
    pub fn wide(&self) -> f64 { self.u1 - self.u0 }
    pub fn deep(&self) -> f64 { self.v1 - self.v0 }
}

/// One piece before it is put down.
pub(super) struct Item { what: PieceWhat, at: Spot, faces: f64, of: Thing, turn: u8, level: Option<f32>, up: f32, size: [f32; 3], risen: f32 }

impl Item {
    /// Its front looks toward `faces`.
    pub fn new(what: PieceWhat, at: Spot, faces: f64, of: Thing) -> Item {
        Item { what, at, faces, of, turn: 0, level: None, up: 0.0, size: [LARGER; 3], risen: 1.0 }
    }
    pub fn turn(mut self, turn: u8) -> Item { self.turn = turn % 8; self }
    /// Stands at this height above the sea and not on the ground as it is.
    pub fn level(mut self, metres: f32) -> Item { self.level = Some(metres); self }
    /// So many times as large as usual: for what has one size only and must still go into
    /// its yard.
    pub fn scaled(mut self, times: f64) -> Item { self.size = self.size.map(|s| s * times as f32); self }
    /// Metres to each of its own, along it, up and across: for what stands for several of its kind.
    pub fn sized(mut self, size: [f64; 3]) -> Item { self.size = size.map(|s| s as f32); self }
    pub fn risen(mut self, share: f32) -> Item { self.risen = share.clamp(0.0, 1.0); self }
    pub fn put(self, b: &mut Bench) {
        // Cut off at the ground a house would still be there as its roof, flat on the grass.
        if self.risen <= 0.0 || !b.mine(self.at) { return; }
        let (spot, larger) = b.moved.map_or((self.at, 1.0), |m| (m.of(self.at), m.larger as f32));
        let at = match self.level {
            Some(z) if b.moved.is_none() => at_level(b, spot, z + self.up),
            _ => b.place(spot, self.up * larger),
        };
        let piece = b.pieces.row(Piece { what: self.what, turn: self.turn });
        // A piece that is not turned looks north.
        b.placed.push(Placed { piece, at, turn: (self.faces - QUARTER) as f32, size: self.size.map(|s| s * larger), of: self.of, risen: self.risen, lit: Lit::default(), climbs: 0.0 });
    }
}

/// Metres on the ground that a piece takes as drawn, wide and deep.
pub(super) fn takes(b: &Bench, what: &PieceWhat) -> [f64; 2] { b.kit.stands_on(&Piece { what: what.clone(), turn: 0 }).map(|m| m as f64 * LARGE) }

/// A spot at a height above the sea, in the patch's own metres.
pub(super) fn at_level(b: &Bench, at: Spot, level: f32) -> [f32; 3] {
    let (x, y) = at.m();
    [(x - b.from[0]) as f32, level, (b.from[1] - y) as f32]
}

pub(super) fn smoke(b: &mut Bench, at: Spot, ground: f32, top_m: f64, ink: Ink, much: f32) {
    if much <= 0.02 || !b.mine(at) { return; }
    let (at, larger) = match b.moved {
        Some(m) => (b.place(m.of(at), (top_m * LARGE * m.larger) as f32), m.larger as f32),
        None => (at_level(b, at, ground + (top_m * LARGE) as f32), 1.0),
    };
    b.smoke.push(Smoke { at, ink, much: much.clamp(0.0, 1.0), larger });
}

/// Dust where somebody digs. In a wet month there is none (`stage::dress`), and from afar nobody sees it.
pub(super) fn dust(b: &mut Bench, at: Spot, level: f32, much: f32) {
    if b.detail != kit::Detail::Far { smoke(b, at, level, 0.3, Ink::Dust, much); }
}

/// Does something come into this patch? Ground of one's own is laid by every patch that it
/// touches and not by one alone, for each of them has to take away the land beneath it.
/// Where two lay the same piece it lies twice in one place, which nobody sees.
/// From afar none is laid: what is drawn elsewhere than it lies stands on the ground it finds there.
pub(super) fn touches(b: &Bench, spots: &[Spot]) -> bool { b.moved.is_none() && base::geo::Bounds::of(spots).meets(&b.bounds) }

/// How high the water stands at a spot as it is drawn. None on dry land.
pub(super) fn afloat(b: &Bench, at: Spot) -> Option<f32> {
    let land = &b.sight.land;
    match land.under(at)?.wet {
        Wet::Dry => None,
        Wet::Sea => Some(0.0),
        Wet::Lake(l) => land.lakes.get(l).map(|p| p.level_m),
        Wet::River(_) => {
            let (x, y) = at.m();
            // From further than the patch knows its rivers: a little below the banks.
            Some(b.courses.bank([x, y]).map_or(land.height(at) - 0.5, |k| k.level as f32))
        }
    }
}

/// Does a spot lie under water, as that is drawn?
pub(super) fn is_under_water(b: &Bench, at: Spot) -> bool {
    let (x, y) = at.m();
    b.courses.bank([x, y]).is_some_and(|k| k.off < 0.0) || b.sight.land.wet(at).is_some_and(|w| matches!(w, Wet::Sea | Wet::Lake(_)))
}
/// Puts a boat on the water there, which she leaves when it freezes.
pub(super) fn sails(b: &mut Bench, boat: Mover, at: Spot) {
    let tract = TractId(tract_of(b, at));
    let on = match b.sight.land.wet(at) {
        Some(Wet::River(reach)) => On::Open(Cloth::River { reach, tract }),
        Some(Wet::Lake(_)) => On::Open(Cloth::Lake { tract }),
        Some(Wet::Sea) => On::Open(Cloth::Sea { tract, open: false }),
        _ => On::Always,
    };
    b.boats.push((boat, on));
}

/// The tract a spot lies in, which tells the map views how to colour ground of one's own.
pub(super) fn tract_of(b: &Bench, at: Spot) -> u32 { b.sight.land.tract_at(at).map_or(u32::MAX, |t| t.0) }

/// A flat face with its good side toward `toward`, whichever way its corners were given.
pub(super) fn face(mesh: &mut GroundMesh, corners: &[[f32; 3]], ink: GroundInk, tract: u32, toward: Vec3) {
    if corners.len() < 3 { return; }
    let at: Vec<Vec3> = corners.iter().map(|c| Vec3::from_array(*c)).collect();
    let mut out = Vec3::ZERO;
    for i in 1..at.len() - 1 { out += (at[i] - at[0]).cross(at[i + 1] - at[0]); }
    let out = out.normalize_or_zero();
    if out == Vec3::ZERO { return; }
    let turned = out.dot(toward) < 0.0;
    let looks = if turned { -out } else { out };
    let first = mesh.points.len() as u32;
    for p in &at {
        mesh.points.push(p.to_array());
        mesh.faces.push(looks.to_array());
        mesh.inks.push(ink);
        mesh.tract.push(tract);
        if !mesh.tone.is_empty() { mesh.tone.push([0; 2]); }
    }
    for i in 1..at.len() as u32 - 1 {
        mesh.corners.extend(if turned { [first, first + i + 1, first + i] } else { [first, first + i, first + i + 1] });
    }
}

/// A round outline laid flat at one height, from its middle out. Its edge may go in and out: laid from one of its corners
/// it would reach out over every dent.
pub(super) fn round_floor(b: &mut Bench, middle: Spot, ring: &[Spot], level: f32, ink: GroundInk, tract: u32) {
    for i in 0..ring.len() {
        let corners = [middle, ring[i], ring[(i + 1) % ring.len()]].map(|s| at_level(b, s, level));
        face(&mut b.shaped, &corners, ink, tract, Vec3::Y);
    }
}

/// An outline without dents laid flat at one height.
pub(super) fn floor(b: &mut Bench, ring: &Ring, level: f32, ink: GroundInk, tract: u32) {
    let corners: Vec<[f32; 3]> = ring.0.iter().map(|s| at_level(b, *s, level)).collect();
    face(&mut b.shaped, &corners, ink, tract, Vec3::Y);
}

/// The strip between two outlines with as many corners as each other, one inside the other:
/// the side of a pit or of a bank.
pub(super) fn between(b: &mut Bench, outer: &[Spot], outer_level: f32, inner: &[Spot], inner_level: f32, ink: GroundInk, tract: u32) {
    let n = outer.len().min(inner.len());
    for i in 0..n {
        let j = (i + 1) % n;
        let corners = [at_level(b, outer[i], outer_level), at_level(b, outer[j], outer_level), at_level(b, inner[j], inner_level), at_level(b, inner[i], inner_level)];
        // One looks at the sides of a pit from above, and at those of a bank too.
        face(&mut b.shaped, &corners, ink, tract, Vec3::Y);
    }
}

/// What of an edge is to be closed.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Open { Both, Below, Above }

/// Ground of one's own ends along a straight line, and the land is no plane: here it rises over that line and there it lies
/// below. What is open between the two is closed by an upright face.
pub(super) fn hem(b: &mut Bench, [from, to]: [(Spot, f32); 2], open: Open, ink: GroundInk, tract: u32) {
    /// The land bends where two of its triangles meet, and a short line meets few of them.
    const EACH_M: f64 = 25.0;
    const SEEN_M: f32 = 0.03;
    let parts = (from.0.far(to.0) / EACH_M).ceil().clamp(4.0, 40.0) as usize;
    let all: Vec<(Spot, f32, f32)> = (0..=parts).map(|k| {
        let t = k as f64 / parts as f64;
        let (s, line) = (from.0.toward(to.0, t), from.1 + (to.1 - from.1) * t as f32);
        let ground = b.sight.land.height(s);
        (s, line, match open { Open::Both => ground, Open::Below => ground.min(line), Open::Above => ground.max(line) })
    }).collect();
    if all.iter().all(|p| (p.1 - p.2).abs() < SEEN_M) { return; }
    let first = b.shaped.faces.len();
    for w in all.windows(2) {
        let quad = [at_level(b, w[0].0, w[0].1), at_level(b, w[1].0, w[1].1), at_level(b, w[1].0, w[1].2), at_level(b, w[0].0, w[0].2)];
        face(&mut b.shaped, &quad, ink, tract, Vec3::Y);
    }
    // Grass and paving take light and snow there like the ground beside them: a crack is closed, and nobody is to see a wall.
    if ink != GroundInk::Masonry { b.shaped.faces[first..].fill(Vec3::Y.to_array()); }
}

/// A box of masonry from one height to another.
pub(super) fn block(b: &mut Bench, ring: &Ring, from: f32, to: f32, side: GroundInk, top: GroundInk, tract: u32) {
    let middle = ring.middle();
    let m = Vec3::from_array(at_level(b, middle, (from + to) / 2.0));
    let n = ring.0.len();
    for i in 0..n {
        let (p, q) = (ring.0[i], ring.0[(i + 1) % n]);
        let corners = [at_level(b, p, from), at_level(b, q, from), at_level(b, q, to), at_level(b, p, to)];
        let away = (Vec3::from_array(corners[0]) + Vec3::from_array(corners[2])) / 2.0 - m;
        face(&mut b.shaped, &corners, side, tract, away);
    }
    floor(b, ring, to, top, tract);
}

/// How high something stands that has to be level while its ground is not: as high as the
/// highest of its corners, on footings that go down to the others.
pub(super) fn founded(b: &mut Bench, ring: &Ring) -> f32 {
    if b.moved.is_some() { return b.ground(ring.middle()); }
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for s in &ring.0 {
        let h = b.ground(*s);
        (low, high) = (low.min(h), high.max(h));
    }
    let level = high + 0.05;
    if level - low > 0.35 && touches(b, &ring.0) {
        let tract = tract_of(b, ring.middle());
        block(b, ring, low - 0.5, level, GroundInk::Masonry, GroundInk::Masonry, tract);
    }
    level
}

/// The angle from one spot to another.
pub(super) fn toward(from: Spot, to: Spot) -> f64 { maths::atan2(to.y as f64 - from.y as f64, to.x as f64 - from.x as f64) }
/// How far one direction is turned from another, -PI to PI.
pub(super) fn off(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(maths::TAU);
    if d > maths::PI { d - maths::TAU } else { d }
}
