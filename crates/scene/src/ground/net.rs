//! The triangles of a patch.
//!
//! From near by they are the land's own, made finer where a river, a bank or a yard asks
//! for it. From afar they are a wider net strewn over the patch. Either way a side is cut in
//! two, or is not, by its own two ends alone. So the triangles on both sides of it agree,
//! in one patch or in two, and no gap opens anywhere.

use super::relief::{Basin, basin, middle, weights};
use super::{LARGEST, Scope, grain, side_m};
use crate::water::FINE_M;
use base::geo::Bounds;
use base::*;
use land::Shape;
use std::collections::BTreeMap;

/// The largest patch made from the land's own triangles.
pub(crate) const LAST_FINE: u8 = 4;
/// The largest patch in which one sees what people dug.
const LAST_DUG: u8 = 2;
/// Sides of a strewn net along one patch.
pub(crate) const STREWN: i32 = 56;
/// The land does not go on for ever: this far below the sea is its floor where it is not
/// known.
const UNKNOWN_M: f64 = -40.0;

pub(crate) struct Knot {
    /// Metres on the sheet.
    pub at: [f64; 2],
    pub spot: Spot,
    /// Height of the land as the planet left it, and as it is drawn.
    pub natural: f64,
    pub up: f64,
    /// Which way the ground looks there: x east, y up, z south.
    pub looks: [f32; 3],
    /// Rise over run, evened out.
    pub steep: f64,
    /// The triangle of the land it lies on.
    pub on: Option<u32>,
}

pub(crate) struct Facet {
    pub knots: [u32; 3],
    pub on: Option<u32>,
    pub water: Option<Basin>,
    /// The middle of the square of a strewn net it is a part of: from afar that is a field.
    pub square: Option<Spot>,
}

#[derive(Default)]
pub(crate) struct Net { pub knots: Vec<Knot>, pub facets: Vec<Facet> }

/// The longest side a triangle keeps where nothing in particular is near. From close by it is
/// short, for hedges and the edges of woods bend with the net.
fn longest_m(size: u8) -> f64 { match size { 0 | 1 => 92.0, 2 => 110.0, _ => f64::MAX } }

/// Ground that was made level or heaped up, where that can be seen.
struct Dug { around: Bounds, sides: Vec<[f64; 2]> }

/// How much finer the net is at the spring of a stream than beside a river.
const FINEST: f64 = 0.2;

struct Wants<'s, 'a> { scope: &'s Scope<'a>, dug: Vec<Dug>, longest: f64, shortest: f64 }

impl Wants<'_, '_> {
    /// Has a side to be cut in two?
    fn cut(&self, a: Spot, b: Spot) -> bool {
        let (a, b) = if a <= b { (a, b) } else { (b, a) };
        let long = a.far(b);
        // Only where a stream is thinner than it will be is the net finer than that.
        if long <= self.shortest * FINEST { return false; }
        if long > self.longest { return true; }
        let m = half(a, b);
        let (x, y) = m.m();
        if let Some(bank) = self.scope.courses.bank([x, y]) {
            // As fine as the river is wide beside it, and coarser the further off. The bank of a
            // wide one is as steep as that of a brook, so there it is no coarser.
            let course = &self.scope.courses.list[bank.course];
            let wide = bank.half;
            let shortest = self.shortest * (bank.half / course.half).clamp(FINEST, 1.0);
            let nearest = (bank.off.abs() - long / 2.0).max(0.0);
            // Beside one that is no more than a line on the land the ground is as it was, and has no bank to be bent over.
            let coarser = if course.is_a_line() { 1.6 } else { 0.7 };
            if long > (wide * 1.2).min(shortest * 3.0).max(shortest) + nearest * coarser { return true; }
        }
        if long <= self.shortest { return false; }
        // Where a river gets shallow for a ford its net is fine enough to show it.
        if long > self.shortest * 1.5 && self.scope.fords.iter().any(|f| super::near::off_stretch(f.ends[0], f.ends[1], [x, y]).0 < f.half + 6.0 + long / 2.0) { return true; }
        for d in &self.dug {
            if !d.around.holds(m) && !d.around.meets(&Bounds::of(&[a, b])) { continue; }
            if long > self.shortest * 5.0 { return true; }
            let near = (0..d.sides.len()).map(|i| super::near::off_stretch(d.sides[i], d.sides[(i + 1) % d.sides.len()], [x, y]).0).fold(f64::MAX, f64::min);
            if near > long { continue; }
            let land = &self.scope.sight.land;
            let bent = land.height(m) as f64 - (land.height(a) as f64 + land.height(b) as f64) / 2.0;
            if bent.abs() > self.shortest * 0.04 { return true; }
        }
        false
    }
}

/// The spot halfway, the same from either end.
fn half(a: Spot, b: Spot) -> Spot {
    Spot::new((a.x as i64 + b.x as i64).div_euclid(2) as i32, (a.y as i64 + b.y as i64).div_euclid(2) as i32)
}

/// A triangle, the one of the land it is cut from, and the middle of the square of a strewn net it lies in.
type Cut = ([Spot; 3], Option<u32>, Option<Spot>);

fn finer(out: &mut Vec<Cut>, t: [Spot; 3], on: Option<u32>, square: Option<Spot>, wants: &Wants, deep: u8) {
    let cut = [wants.cut(t[0], t[1]), wants.cut(t[1], t[2]), wants.cut(t[2], t[0])];
    let n = cut.iter().filter(|c| **c).count();
    if n == 0 || deep > 14 { return out.push((t, on, square)); }
    let mut go = |c: [Spot; 3]| finer(out, c, on, square, wants, deep + 1);
    match n {
        3 => {
            let (ab, bc, ca) = (half(t[0], t[1]), half(t[1], t[2]), half(t[2], t[0]));
            go([t[0], ab, ca]);
            go([ab, t[1], bc]);
            go([ca, bc, t[2]]);
            go([ab, bc, ca]);
        }
        2 => {
            // Turned so that the side left whole is the last.
            let k = (0..3).find(|k| !cut[*k]).unwrap_or(2);
            let (a, b, c) = (t[(k + 1) % 3], t[(k + 2) % 3], t[k]);
            let (ab, bc) = (half(a, b), half(b, c));
            go([ab, b, bc]);
            go([a, ab, bc]);
            go([a, bc, c]);
        }
        _ => {
            let k = (0..3).find(|k| cut[*k]).unwrap_or(0);
            let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
            let ab = half(a, b);
            go([a, ab, c]);
            go([ab, b, c]);
        }
    }
}

fn dug(scope: &Scope) -> Vec<Dug> {
    if scope.size > LAST_DUG { return Vec::new(); }
    let land = &scope.sight.land;
    let mut out = Vec::new();
    for s in &land.shaped {
        // A bank goes out as far as the land lets it.
        let around = s.edge.bounds().grown(60.0);
        if !around.meets(&scope.bounds) || s.edge.0.len() < 3 { continue; }
        let much = match s.to {
            Shape::Level(to) => {
                let off = |p: Spot| land.terrain.height_at(p).map_or(0.0, |h| (h - to as f64).abs());
                s.edge.0.iter().map(|p| off(*p)).fold(off(s.edge.middle()), f64::max)
            }
            Shape::Raise(by) => by.abs() as f64,
            Shape::Smooth => 1.0,
        };
        if much < 0.3 { continue; }
        out.push(Dug { around, sides: s.edge.0.iter().map(|p| { let (x, y) = p.m(); [x, y] }).collect() });
    }
    out
}

/// Where a knot of the strewn net lies. Knots on the edge of a patch stay on it, so that
/// its neighbours of any size can meet it there.
fn strewn(i: i32, j: i32, step: f64, of: Key) -> Spot {
    let k = of.and(i as u32 as u64 | (j as u32 as u64) << 32);
    let off = |edge: bool, why: u64| if edge { 0.0 } else { (grain::unit(k, why) - 0.5) * 0.62 * step };
    let (along, up) = (off(i.rem_euclid(STREWN) == 0, 1), off(j.rem_euclid(STREWN) == 0, 2));
    Spot::from_m(i as f64 * step + along, j as f64 * step + up)
}

pub(crate) fn net(scope: &Scope) -> Net {
    let t = &scope.sight.land.terrain;
    let shortest = FINE_M[scope.size.min(LARGEST) as usize];
    let wants = Wants { scope, dug: dug(scope), longest: longest_m(scope.size), shortest };
    let mut out: Vec<Cut> = Vec::new();
    if scope.size <= LAST_FINE {
        for i in scope.relief.triangles_in(t, &scope.bounds) {
            finer(&mut out, t.triangles[i as usize].map(|c| t.points[c as usize]), Some(i), None, &wants, 0);
        }
        // Whatever fell outside while it was made finer.
        out.retain(|(c, ..)| Bounds::of(c).meets(&scope.bounds));
    } else {
        let side = side_m(scope.size);
        let step = side / STREWN as f64;
        let of = key_of("net from afar").and(scope.size as u64);
        let (i0, j0) = ((scope.area[0] / side).round() as i32 * STREWN, (scope.area[1] / side).round() as i32 * STREWN);
        for j in j0..j0 + STREWN {
            for i in i0..i0 + STREWN {
                let at = |a: i32, b: i32| strewn(i + a, j + b, step, of);
                let (a, b, c, d) = (at(0, 0), at(1, 0), at(1, 1), at(0, 1));
                // Leaning now one way and now the other.
                let two = if grain::unit(of.and(i as u32 as u64).and(j as u32 as u64), 3) < 0.5 { [[a, b, c], [a, c, d]] } else { [[a, b, d], [b, c, d]] };
                for t in two { finer(&mut out, t, None, Some(Spot::from_m((i as f64 + 0.5) * step, (j as f64 + 0.5) * step)), &wants, 0); }
            }
        }
    }

    let mut net = Net::default();
    let mut found: BTreeMap<Spot, u32> = BTreeMap::new();
    for (corners, on, square) in out {
        let known = on.or_else(|| t.triangle_at(middle(corners)).map(|i| i as u32));
        let knots = corners.map(|c| *found.entry(c).or_insert_with(|| {
            net.knots.push(knot(scope, c, known, shortest));
            net.knots.len() as u32 - 1
        }));
        let water = if on.is_some() { known.and_then(|t| basin(&scope.sight.land, t)) } else { water_of(scope, &net, knots, known) };
        net.facets.push(Facet { knots, on: known, water, square });
    }
    net
}

/// From afar one triangle covers many of the land's own, so all of its corners are asked.
fn water_of(scope: &Scope, net: &Net, knots: [u32; 3], known: Option<u32>) -> Option<Basin> {
    let land = &scope.sight.land;
    let under = |t: Option<u32>, high: f64| match t {
        Some(t) => basin(land, t).filter(|b| high < b.level),
        None => Some(Basin { level: 0.0, lake: None }),
    };
    let middle = knots.iter().map(|k| net.knots[*k as usize].natural).sum::<f64>() / 3.0;
    knots.iter().find_map(|k| { let k = &net.knots[*k as usize]; under(k.on, k.natural) }).or_else(|| under(known, middle))
}

fn knot(scope: &Scope, spot: Spot, hint: Option<u32>, shortest: f64) -> Knot {
    let land = &scope.sight.land;
    let t = &land.terrain;
    let (x, y) = spot.m();
    let at = [x, y];
    // A corner of a triangle lies on it, whatever rounding says.
    let on = if scope.size <= LAST_FINE { hint } else { t.triangle_at(spot).map(|i| i as u32) };
    let Some(on) = on else {
        return Knot { at, spot, natural: UNKNOWN_M, up: UNKNOWN_M, looks: [0.0, 1.0, 0.0], steep: 0.0, on: None };
    };
    let natural = scope.height_on(on, spot);
    let up = scope.height(at);
    let w = weights(t, on, spot);
    let c = t.triangles[on as usize];
    let lean = |k: usize| (0..3).map(|i| scope.relief.lean[c[i] as usize][k] as f64 * w[i]).sum::<f64>();
    let (mut east, mut north) = (lean(0), lean(1));
    let steep = maths::hypot(east, north);
    // What people and rivers have cut has a light of its own. The slope of a bank is shared by every corner that stands as near to it as the next one may be: the net does not run
    // along a bank, so one stands on it and the next on the level, and the light between them had teeth that were plain to see on snow. From far off no bank is seen.
    let bank = scope.courses.bank(at);
    let (near, beside) = (shortest.max(3.0) / 2.0, shortest.max(3.0) * 1.5);
    let by_a_bank = scope.size <= LAST_DUG && bank.is_some_and(|b| b.off < beside && !scope.courses.list[b.course].is_a_line());
    if (by_a_bank || (up - natural).abs() > 0.02) && bank.is_none_or(|b| b.off > 0.0) {
        let d = if by_a_bank { beside } else { near };
        let high = |dx: f64, dy: f64| { let at = [x + dx, y + dy]; scope.courses.seen(at, land.height(Spot::from_m(at[0], at[1])) as f64) };
        east = (high(d, 0.0) - high(-d, 0.0)) / (2.0 * d);
        north = (high(0.0, d) - high(0.0, -d)) / (2.0 * d);
    }
    let long = maths::sqrt(east * east + north * north + 1.0);
    Knot { at, spot, natural, up, looks: [(-east / long) as f32, (1.0 / long) as f32, (north / long) as f32], steep, on: Some(on) }
}
