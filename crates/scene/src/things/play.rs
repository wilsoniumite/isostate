//! Playing fields: where a park or a school has ground enough for one, and since there were rules to play by.
//!
//! No council of the game buys a field to play on by itself, and none is made up here. A pitch takes a
//! part of the lawn that a park or a school has anyway, at its true size, and where it finds no room between
//! the paths, the bandstand and the houses there is none.

use super::around::off_stretch;
use super::index::Here;
use super::people;
use super::put::*;
use crate::GroundInk;
use crate::inner::Bench;
use base::*;
use board::Thing;
use glam::Vec3;
use kit::{Detail, PersonState, PieceWhat, Public};
use land::Site;

/// Since when clubs and schools play by the same rules as their neighbours.
pub(super) const SINCE: i32 = 1866;
/// Long and wide, in metres, of one for a club, and of those for boys. The first that fits is taken.
const SIZES: [[f64; 2]; 4] = [[100.0, 64.0], [86.0, 55.0], [70.0, 45.0], [58.0, 38.0]];

/// Where a pitch lies: a frame in its middle, with `u` from goal to goal, and its half length and half width.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pitch { pub frame: Frame, pub half: [f64; 2] }

impl Pitch {
    /// As long as grown men play on.
    pub fn is_a_clubs(&self) -> bool { self.half[0] >= 40.0 }
    /// Metres from its lines, below nought on it.
    pub fn off(&self, at: Spot) -> f64 {
        let [u, v] = self.frame.uv(at);
        (u.abs() - self.half[0]).max(v.abs() - self.half[1])
    }
}

/// Looks for the largest pitch that lies within a site, a little inside its edge, and that `free` has nothing
/// against. Of several places it takes the one nearest to the edge, so that the rest of the lawn stays whole.
pub(super) fn room(here: &Here, site: &Site, free: &dyn Fn(Spot) -> bool) -> Option<Pitch> {
    const STEP_M: f64 = 7.0;
    const EDGE_M: f64 = 5.0;
    if here.year < SINCE || site.edge.area_m2() < SIZES[3][0] * SIZES[3][1] * 1.4 { return None; }
    // Nobody plays on a slope.
    if here.sight.land.tracts.get(site.tract).is_some_and(|t| t.slope > 0.09) { return None; }
    let (frame, _, _) = super::public::shape_of(site);
    let middle = site.edge.middle();
    let r = &site.edge.0;
    let round = r.iter().map(|s| s.far(middle)).fold(0.0, f64::max);
    let steps = (round / STEP_M).ceil() as i32;
    let inside = |at: Spot| site.edge.holds(at) && (0..r.len()).all(|k| off_stretch(r[k], r[(k + 1) % r.len()], at) > EDGE_M);
    for [long, wide] in SIZES {
        let half = [long / 2.0, wide / 2.0];
        let mut best: Option<(f64, Pitch)> = None;
        for turned in [false, true] {
            for i in -steps..=steps {
                for j in -steps..=steps {
                    let at = frame.spot(i as f64 * STEP_M, j as f64 * STEP_M);
                    let away = at.far(middle);
                    if best.as_ref().is_some_and(|b| away <= b.0) { continue; }
                    let p = Pitch { frame: Frame::new(at, frame.angle + if turned { QUARTER } else { 0.0 }), half };
                    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
                    if !corners.iter().all(|c| inside(p.frame.spot(c.0 * half[0], c.1 * half[1]))) { continue; }
                    // Asked so closely that no path slips through between two spots.
                    const ASKS_M: f64 = 6.0;
                    let [n, m] = half.map(|h| (h / ASKS_M).ceil() as i32);
                    let open = (-n..=n).all(|a| (-m..=m).all(|c| free(p.frame.spot(half[0] * a as f64 / n as f64, half[1] * c as f64 / m as f64))));
                    if open { best = Some((away, p)); }
                }
            }
        }
        if let Some((_, p)) = best { return Some(p); }
    }
    None
}

/// Mown grass, white lines, two goals and whoever plays.
pub(super) fn put(b: &mut Bench, here: &Here, p: &Pitch, key: Key, of: Thing) {
    let [hu, hv] = p.half;
    let f = p.frame;
    let year = here.year;
    b.taken.push((f.ring(Oblong { u0: -hu - 2.0, u1: hu + 2.0, v0: -hv - 2.0, v1: hv + 2.0 }), GroundInk::Meadow));
    if b.detail == Detail::Far { return; }
    // A mower that is driven to and fro leaves one band lighter than the next.
    if year >= 1925 {
        let n = (hu / 5.0).round() as i32;
        for i in 0..n { if i % 2 == 0 { let w = 2.0 * hu / n as f64; b.taken.push((f.ring(Oblong { u0: -hu + w * i as f64, u1: -hu + w * (i + 1) as f64, v0: -hv, v1: hv }), GroundInk::Garden)); } }
    }
    let share = hu / 50.0;
    let large = |m: f64| m * share;
    // Its lines, in pieces so short that they lie on the ground however it bends.
    let mut line = |a: [f64; 2], z: [f64; 2]| {
        const WIDE_M: f64 = 0.45;
        const PIECE_M: f64 = 7.0;
        let (du, dv) = (z[0] - a[0], z[1] - a[1]);
        let long = maths::hypot(du, dv).max(0.1);
        let n = (long / PIECE_M).ceil() as usize;
        let (nu, nv) = (-dv / long * WIDE_M / 2.0, du / long * WIDE_M / 2.0);
        for k in 0..n {
            let [s, t] = [k, k + 1].map(|k| k as f64 / n as f64);
            let spots = [(s, 1.0), (t, 1.0), (t, -1.0), (s, -1.0)].map(|(t, e)| f.spot(a[0] + du * t + nu * e, a[1] + dv * t + nv * e));
            if !touches(b, &spots) { continue; }
            let quad = spots.map(|s| { let z = b.ground(s) + 0.1; at_level(b, s, z) });
            face(&mut b.shaped, &quad, GroundInk::Salt, u32::MAX, Vec3::Y);
        }
    };
    for (a, z) in [([-hu, -hv], [hu, -hv]), ([-hu, hv], [hu, hv]), ([-hu, -hv], [-hu, hv]), ([hu, -hv], [hu, hv]), ([0.0, -hv], [0.0, hv])] { line(a, z); }
    for s in [-1.0, 1.0] {
        for [deep, wide] in [[16.5, 20.2], [5.5, 9.2]] {
            let (d, w) = (s * (hu - large(deep)), large(wide));
            for (a, z) in [([s * hu, -w], [d, -w]), ([s * hu, w], [d, w]), ([d, -w], [d, w])] { line(a, z); }
        }
    }
    const ROUND: usize = 16;
    let spot = |k: usize| { let a = maths::TAU * k as f64 / ROUND as f64; [maths::cos(a) * large(9.15), maths::sin(a) * large(9.15)] };
    for k in 0..ROUND { line(spot(k), spot(k + 1)); }
    for s in [-1.0, 1.0] {
        // It looks at the other one.
        let faces = f.angle + if s > 0.0 { maths::PI } else { 0.0 };
        Item::new(PieceWhat::Public(Public::Goal { net: year >= 1892 }), f.spot(s * hu, 0.0), faces, of).scaled(share.sqrt()).put(b);
    }
    if b.detail == Detail::Near { people::about(b, f.spot(hu * 0.35, 0.0), 3.0, hv * 0.75, 9, PersonState::Playing, key, None, of); }
}

/// The house of a club stands behind one of the long sides, if there is room for it.
pub(super) fn pavilion(b: &mut Bench, here: &Here, site: &Site, p: &Pitch, free: &dyn Fn(Spot) -> bool, of: Thing) {
    if here.year < 1882 || !p.is_a_clubs() { return; }
    let what = PieceWhat::Public(Public::Pavilion);
    let [w, d] = takes(b, &what);
    let own = luck(site.key, "a pavilion");
    let first = if own.happens(0.5) { 1.0 } else { -1.0 };
    for side in [first, -first] {
        for u in [0.0, 14.0, -14.0, 28.0, -28.0] {
            let v = side * (p.half[1] + 5.0 + d / 2.0);
            let ground = Oblong::about(u, v, w + 2.0, d + 2.0);
            let spots = [(ground.u0, ground.v0), (ground.u1, ground.v0), (ground.u1, ground.v1), (ground.u0, ground.v1), (u, v)].map(|(u, v)| p.frame.spot(u, v));
            if !spots.iter().all(|s| site.edge.holds(*s) && free(*s)) { continue; }
            return Item::new(what, p.frame.spot(u, v), p.frame.angle - side * QUARTER, of).turn(turn_of(own)).put(b);
        }
    }
}
