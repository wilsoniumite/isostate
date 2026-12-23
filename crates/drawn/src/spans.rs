//! Bridges of timber, stone, iron, steel, concrete and cable, the piers under them, and the lock of
//! a canal. The earlier version had one of stone, which was made for low water and not for a valley.
//!
//! A bridge lies along x with its middle on nought, and the top of its deck is as high as it is
//! told. The scene makes the deck as wide as the way, and stands one behind the other where a
//! river is wide, so each ends in half of what the next begins with.

use crate::hand::*;
use crate::old::Rgba;
use crate::old::colour::shade;
use kit::{Detail, Ink, Mesh, WayPart};
use std::f32::consts::{PI, TAU};

/// The scene reckons every deck as wide as this and widens it.
const DECK: f32 = 6.0;

fn dm(v: u16, usual: f32) -> f32 { if v > 0 { f32::from(v) / 10.0 } else { usual } }

pub(crate) fn make(w: &WayPart, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    match w {
        WayPart::StoneArch { long, high, ink } => arches(&mut h, dm(*long, 40.0).max(2.0), dm(*high, 6.0).max(0.8), *ink),
        WayPart::TimberBridge { long, high } => timber(&mut h, dm(*long, 20.0), dm(*high, 5.0)),
        WayPart::IronBridge { long, high } => iron(&mut h, dm(*long, 30.0), dm(*high, 8.0)),
        WayPart::Truss { long, high } => truss(&mut h, dm(*long, 44.0), dm(*high, 8.0)),
        WayPart::ConcreteBridge { long, high } => concrete(&mut h, dm(*long, 40.0), dm(*high, 8.0)),
        WayPart::Cable { long, high, stayed } => cable(&mut h, dm(*long, 240.0), dm(*high, 16.0), *stayed),
        WayPart::Pier { high, ink } => pier(&mut h, dm(*high, 8.0), *ink),
        WayPart::Lock { high } => lock(&mut h, dm(*high, 3.0)),
        _ => return None,
    }
    h.done()
}

/// The way over it: a slab with what one drives on, and a rail at either side.
fn deck(h: &mut Hand, long: f32, top: f32, thick: f32, side: Rgba, road: Rgba) {
    h.capped([0.0, top - thick, 0.0], [long, DECK, thick], side, road);
    if h.far() { return; }
    let e = 0.24;
    for z in [-1.0f32, 1.0] { h.block([0.0, top, z * (DECK * 0.5 - e * 0.5)], [long, e, 0.16], shade(side, 1.08)); }
}

/// Trestles of round poles under a floor of planks: what a village can build by itself.
fn timber(h: &mut Hand, long: f32, high: f32) {
    let p = h.pal;
    let (pole, beam, plank) = (*p.timber.logs, *p.timber.headframe, *p.timber.planks);
    deck(h, long, high, 0.22, beam, shade(plank, 0.94));
    for z in [-0.36f32, 0.0, 0.36] { h.block([0.0, high - 0.62, z * DECK], [long, 0.34, 0.42], beam); }
    if h.near() {
        let (n, step) = share(long, 1.25);
        for i in 1..n { let x = -long * 0.5 + step * i as f32; h.face(&[[x - 0.045, high + 0.012, 2.7], [x + 0.045, high + 0.012, 2.7], [x + 0.045, high + 0.012, -2.7], [x - 0.045, high + 0.012, -2.7]], shade(plank, 0.68), [0.0, 1.0, 0.0]); }
    }
    let (n, step) = share(long, 5.2);
    let t = h.by(0.34, 0.38, 0.5);
    let head = high - 0.62;
    for i in 0..=n {
        let x = -long * 0.5 + step * i as f32;
        let spread = 0.44 + 0.03 * head.min(6.0);
        for z in [-1.0f32, 1.0] { h.tube([x, 0.0, z * DECK * spread], [x, head, z * DECK * 0.38], t * 0.5, t * 0.42, h.by(7, 5, 4), pole, None); }
        h.block([x, head - 0.34, 0.0], [0.4, DECK * 0.94, 0.36], beam);
        if h.far() { continue; }
        h.tube([x, 0.0, 0.0], [x, head, 0.0], t * 0.46, t * 0.42, h.by(7, 5, 4), pole, None);
        if head > 1.6 {
            // Two braces crossed over the poles, and in a high one a second pair.
            let tiers = (head / 4.5).ceil().max(1.0) as usize;
            for k in 0..tiers {
                let (y0, y1) = (0.4 + (head - 0.8) * k as f32 / tiers as f32, 0.2 + (head - 0.8) * (k + 1) as f32 / tiers as f32);
                for s in [-1.0f32, 1.0] { h.bar([x + s * 0.2, y0, -s * DECK * 0.42], [x + s * 0.2, y1, s * DECK * 0.4], h.by(0.14, 0.2, 0.3), beam); }
                if k > 0 { h.bar([x, y0, -DECK * 0.44], [x, y0, DECK * 0.44], h.by(0.2, 0.26, 0.3), beam); }
            }
        }
    }
    for z in [-1.0f32, 1.0] {
        let zz = z * (DECK * 0.5 - 0.12);
        h.bar([-long * 0.5, high + 1.0, zz], [long * 0.5, high + 1.0, zz], h.by(0.12, 0.18, 0.26), beam);
        if h.far() { continue; }
        h.bar([-long * 0.5, high + 0.55, zz], [long * 0.5, high + 0.55, zz], h.by(0.09, 0.14, 0.2), beam);
        let (n, step) = share(long, h.by(2.6, 5.2, 9.0));
        for i in 0..=n { let x = -long * 0.5 + step * i as f32; h.bar([x, high - 0.3, zz], [x, high + 1.06, zz], h.by(0.14, 0.2, 0.26), beam); if h.near() && i > 0 && i < n { h.bar([x, high + 0.9, zz], [x, high - 0.2, zz + z * 0.8], 0.09, beam); } }
    }
}

/// Arches of stone or brick: round and tall where the valley is deep, flat over a stream, with a ring
/// of larger stones to each and a wall on top as high as a man's chest.
fn arches(h: &mut Hand, long: f32, high: f32, ink: Ink) {
    let p = h.pal;
    let (stone, ring) = match ink {
        Ink::RedBrick | Ink::DarkBrick => (*p.rail.viaduct_brick, *p.stone.works),
        Ink::PaleStone => (*p.stone.limestone, shade(*p.stone.limestone, 1.08)),
        Ink::Concrete => (*p.modern.concrete, shade(*p.modern.concrete, 1.08)),
        _ => (*p.rail.stone, shade(*p.stone.works, 1.1)),
    };
    let half = DECK * 0.5;
    let crown = (high * 0.16).clamp(0.35, 1.1);
    let span = (high * 1.15).clamp(4.6, 13.5);
    let many = (long / span).round().max(1.0) as usize;
    let step = long / many as f32;
    let pier = (step * 0.17 + high * 0.012).clamp(0.6, 2.8).min(step * 0.42);
    let r = (step - pier) * 0.5;
    let rise = r.min((high - crown) * if high > 8.0 { 1.0 } else { 0.72 });
    let spring = high - crown - rise;
    let n = h.by(12, 8, 4);
    let curve = |i: usize, k: f32| { let a = PI * (1.0 - i as f32 / n as f32); [a.cos() * r * k, spring + a.sin() * (rise + r * (k - 1.0))] };
    let shadow = shade(stone, 0.62);
    for m in 0..many {
        let x = -long * 0.5 + step * (m as f32 + 0.5);
        for i in 0..n {
            let (a, b) = (curve(i, 1.0), curve(i + 1, 1.0));
            for z in [-1.0f32, 1.0] { h.face(&[[x + a[0], a[1], z * half], [x + b[0], b[1], z * half], [x + b[0], high, z * half], [x + a[0], high, z * half]], shade(stone, if z > 0.0 { 1.0 } else { 0.88 }), [0.0, 0.0, z]); }
            h.face(&[[x + a[0], a[1], half], [x + b[0], b[1], half], [x + b[0], b[1], -half], [x + a[0], a[1], -half]], shadow, [-a[0] - b[0], -1.0, 0.0]);
            if h.far() { continue; }
            let k = 1.0 + (0.5 / r).min(0.16);
            let (c, d) = (curve(i, k), curve(i + 1, k));
            for z in [-1.0f32, 1.0] { let zz = z * (half + 0.07); h.face(&[[x + a[0], a[1], zz], [x + b[0], b[1], zz], [x + d[0], d[1].min(high), zz], [x + c[0], c[1].min(high), zz]], shade(ring, if h.near() && i % 2 == 0 { 0.96 } else { 1.04 }), [0.0, 0.0, z]); }
        }
    }
    for m in 0..=many {
        let x = -long * 0.5 + step * m as f32;
        // Each is a little thicker at its foot, and half of one where the next bridge begins.
        let grow = 1.0 + 0.012 * spring.max(0.0);
        let side = |s: f32, y: f32| { let w = pier * 0.5 * if y < 0.01 { grow } else { 1.0 }; (x + s * w).clamp(-long * 0.5, long * 0.5) };
        let hz = |y: f32| half * if y < 0.01 { 1.0 + 0.008 * spring.max(0.0) } else { 1.0 };
        let base = shade(stone, 0.84);
        for z in [-1.0f32, 1.0] {
            h.shaded([[side(-1.0, 0.0), 0.0, z * hz(0.0)], [side(1.0, 0.0), 0.0, z * hz(0.0)], [side(1.0, spring), spring, z * half], [side(-1.0, spring), spring, z * half]], [base, base, stone, stone], [0.0, 0.0, z]);
            h.face(&[[side(-1.0, 1.0), spring, z * half], [side(1.0, 1.0), spring, z * half], [side(1.0, 1.0), high, z * half], [side(-1.0, 1.0), high, z * half]], shade(stone, if z > 0.0 { 1.0 } else { 0.88 }), [0.0, 0.0, z]);
        }
        for s in [-1.0f32, 1.0] { h.shaded([[side(s, 0.0), 0.0, half], [side(s, 0.0), 0.0, -half], [side(s, spring), spring, -half], [side(s, spring), spring, half]], [shade(base, 0.9), shade(base, 0.9), shade(stone, 0.9), shade(stone, 0.9)], [s, 0.0, 0.0]); }
        if h.far() || m == 0 || m == many { continue; }
        if spring > 1.2 { h.block([x, spring - 0.28, 0.0], [pier + 0.36, DECK + 0.36, 0.3], ring); }
        if high < 9.0 {
            // In a river it parts the water, and there is a place to step aside from a cart above it.
            for z in [-1.0f32, 1.0] {
                let top = (spring + 0.4).max(0.8).min(high - 0.3);
                let tip = [x, z * (half + pier * 0.75)];
                for s in [-1.0f32, 1.0] { h.face(&[[x + s * pier * 0.5, 0.0, z * half], [tip[0], 0.0, tip[1]], [tip[0], top, tip[1]], [x + s * pier * 0.5, top, z * half]], shade(stone, 0.94), [s, 0.0, z]); h.face(&[[x + s * pier * 0.5, top, z * half], [tip[0], top, tip[1]], [x, top + 0.5, z * half]], ring, [0.0, 1.0, z * 0.3]); }
            }
        } else {
            for z in [-1.0f32, 1.0] { h.block([x, spring, z * (half + 0.12)], [pier * 0.7, 0.3, high - spring + 0.9], shade(stone, 1.04)); }
        }
    }
    h.face(&[[-long * 0.5, high, half], [long * 0.5, high, half], [long * 0.5, high, -half], [-long * 0.5, high, -half]], *p.ground.road_gravel, [0.0, 1.0, 0.0]);
    for z in [-1.0f32, 1.0] {
        h.block([0.0, high - 0.05, z * (half - 0.16)], [long, 0.46, 0.95], stone);
        if h.far() { continue; }
        h.block([0.0, high + 0.86, z * (half - 0.16)], [long, 0.62, 0.16], ring);
        h.face(&[[-long * 0.5, high - 0.26, z * (half + 0.12)], [long * 0.5, high - 0.26, z * (half + 0.12)], [long * 0.5, high, z * (half + 0.12)], [-long * 0.5, high, z * (half + 0.12)]], ring, [0.0, 0.0, z]);
        h.face(&[[-long * 0.5, high, z * (half + 0.12)], [long * 0.5, high, z * (half + 0.12)], [long * 0.5, high, z * half], [-long * 0.5, high, z * half]], ring, [0.0, 1.0, 0.0]);
    }
}

/// The first bridges of iron were bows of castings between towers of stone, with rings where a
/// mason would have put a wall.
fn iron(h: &mut Hand, long: f32, high: f32) {
    let p = h.pal;
    let (stone, cast) = (*p.stone.works, [*p.rail.girder, *p.roofs.sheet_iron, *p.vehicles.engine_jacket][(long * 7.0) as usize % 3]);
    deck(h, long, high, 0.4, cast, *p.ground.road_gravel);
    let end = 1.4;
    for s in [-1.0f32, 1.0] {
        h.block([s * (long - end) * 0.5, 0.0, 0.0], [end, DECK * 1.06, high - 0.4], stone);
        if h.near() { let mut y = 1.0; while y < high - 1.0 { h.block([s * (long - end) * 0.5, y, 0.0], [end + 0.08, DECK * 1.06 + 0.08, 0.08], shade(stone, 0.86)); y += 1.4; } }
        for z in [-1.0f32, 1.0] { h.block([s * (long - end) * 0.5, high, z * (DECK * 0.5 - 0.1)], [end, 0.7, 1.5], shade(stone, 1.05)); }
    }
    let half = long * 0.5 - end;
    let rise = (half * 0.92).min(high - 1.4).max(0.6);
    let foot = high - 0.6 - rise;
    let n = h.by(14, 9, 6);
    let at = |i: f32, z: f32| { let a = PI * (1.0 - i / n as f32); [a.cos() * half, foot + a.sin() * rise, z] };
    let ribs: &[f32] = if h.far() { &[-0.45, 0.45] } else { &[-0.45, 0.0, 0.45] };
    let t = h.by(0.3, 0.36, 0.5);
    for r in ribs {
        let z = r * DECK;
        for i in 0..n { h.bar(at(i as f32, z), at(i as f32 + 1.0, z), t, cast); }
        if h.far() { continue; }
        // A second ring under the first, and struts between the two and the deck.
        let inner = |i: f32| { let q = at(i, z); [q[0] * 0.93, foot + (q[1] - foot) * 0.92, z] };
        if h.near() { for i in 0..n { h.bar(inner(i as f32), inner(i as f32 + 1.0), t * 0.6, cast); h.bar(at(i as f32 + 0.5, z), inner(i as f32 + 0.5), t * 0.5, cast); } }
        for i in 1..n { let q = at(i as f32, z); if high - 0.4 - q[1] > 0.5 { h.bar(q, [q[0], high - 0.3, z], t * 0.55, cast); } }
        // The great ring in each corner.
        let r0 = (rise * 0.27).min(half * 0.2);
        if r0 > 0.5 { for s in [-1.0f32, 1.0] {
            let c = [s * (half - r0 * 1.05), high - 0.55 - r0];
            let m = h.by(12, 8, 6);
            for i in 0..m { let (a, b) = (TAU * i as f32 / m as f32, TAU * (i + 1) as f32 / m as f32); h.bar([c[0] + a.cos() * r0, c[1] + a.sin() * r0, z], [c[0] + b.cos() * r0, c[1] + b.sin() * r0, z], t * 0.5, cast); }
        } }
    }
    for z in [-1.0f32, 1.0] { rail(h, long - 2.0 * end, high, z * (DECK * 0.5 - 0.1), 1.05, 1.1, cast, true); }
}

/// A parapet of iron: a rail, posts, and close to crossed bars between them.
#[allow(clippy::too_many_arguments)]
fn rail(h: &mut Hand, long: f32, y: f32, z: f32, high: f32, every: f32, col: Rgba, crossed: bool) {
    let t = h.by(0.07, 0.13, 0.24);
    h.bar([-long * 0.5, y + high, z], [long * 0.5, y + high, z], t * 1.3, col);
    if h.far() { return; }
    let (n, step) = share(long, every * h.by(1.0, 2.6, 4.0));
    for i in 0..=n {
        let x = -long * 0.5 + step * i as f32;
        h.bar([x, y, z], [x, y + high, z], t, col);
        if crossed && h.near() && i < n { h.bar([x, y + 0.16, z], [x + step, y + high, z], t * 0.6, col); h.bar([x, y + high, z], [x + step, y + 0.16, z], t * 0.6, col); }
    }
}

/// Two walls of steel bars with the way between them, on piers of stone.
fn truss(h: &mut Hand, long: f32, high: f32) {
    let p = h.pal;
    let steel = [*p.iron.steelwork, *p.modern.copper, *p.roofs.sheet_iron, shade(*p.iron.steelwork, 0.8)][(long * 3.0) as usize % 4];
    let stone = *p.stone.works;
    let reach = 48.0;
    let spans = (long / reach).ceil().max(1.0) as usize;
    let each = long / spans as f32;
    deck(h, long, high, 0.5, steel, *p.ground.road_gravel);
    if !h.far() { let (n, step) = share(long, 3.0); for i in 0..n { h.block([-long * 0.5 + step * (i as f32 + 0.5), high - 0.9, 0.0], [0.24, DECK * 1.02, 0.4], shade(steel, 0.8)); } }
    let up = (each * 0.14).clamp(3.2, 7.5);
    for s in 0..spans {
        let x0 = -long * 0.5 + each * s as f32;
        let n = h.by((each / 5.0).round().max(4.0), (each / 6.0).round().max(4.0), 4.0) as usize;
        let n = n + n % 2;
        let step = each / n as f32;
        let t = h.by(0.32, 0.38, 0.6);
        for z in [-1.0f32, 1.0] {
            let zz = z * DECK * 0.52;
            let low = |i: usize| [x0 + step * i as f32, high - 0.2, zz];
            let top = |i: usize| [x0 + step * i as f32, high + up, zz];
            h.bar(low(0), low(n), t * 1.2, steel);
            h.bar(top(1), top(n - 1), t * 1.2, steel);
            h.bar(low(0), top(1), t * 1.2, steel);
            h.bar(top(n - 1), low(n), t * 1.2, steel);
            for i in 1..n {
                if !h.far() { h.bar(low(i), top(i), t * 0.7, steel); }
                // They lean toward the middle from both sides.
                if i < n / 2 { h.bar(top(i), low(i + 1), t * 0.62, steel); } else if i < n - 1 { h.bar(low(i), top(i + 1), t * 0.62, steel); }
            }
        }
        // Across the top, high enough for whatever goes through.
        if up > 4.4 && !h.far() {
            for i in 1..n { let x = x0 + step * i as f32; h.bar([x, high + up, -DECK * 0.52], [x, high + up, DECK * 0.52], t * 0.62, steel); if h.near() && i < n - 1 { h.bar([x, high + up, -DECK * 0.52], [x + step, high + up, DECK * 0.52], t * 0.4, steel); h.bar([x, high + up, DECK * 0.52], [x + step, high + up, -DECK * 0.52], t * 0.4, steel); } }
        }
        rail(h, 0.001, 0.0, 0.0, 0.001, 1.0, steel, false);
        if h.near() { for z in [-1.0f32, 1.0] { h.bar([x0, high + 1.05, z * (DECK * 0.5 - 0.1)], [x0 + each, high + 1.05, z * (DECK * 0.5 - 0.1)], 0.09, shade(steel, 1.15)); } }
    }
    for s in 0..=spans { masonry(h, -long * 0.5 + each * s as f32, high - 0.9, 2.4, stone); }
}

/// A pier of courses that grows toward its foot, with a cap where the girder rests.
fn masonry(h: &mut Hand, x: f32, high: f32, wide: f32, stone: Rgba) {
    if high < 0.3 { return; }
    let d = DECK * 0.56;
    let grow = 1.0 + 0.035 * high.min(20.0);
    let ring = |k: f32, y: f32| [[x - wide * 0.5 * k, y, d * k], [x + wide * 0.5 * k, y, d * k], [x + wide * 0.5 * k, y, -d * k], [x - wide * 0.5 * k, y, -d * k]];
    let (lo, hi) = (ring(grow, 0.0), ring(1.0, high));
    for (i, (n, k)) in [([0.0, 0.0, 1.0], 1.0), ([1.0, 0.0, 0.0], 0.92), ([0.0, 0.0, -1.0], 0.86), ([-1.0, 0.0, 0.0], 0.95)].into_iter().enumerate() {
        let j = (i + 1) % 4;
        let (a, b) = (shade(stone, k * 0.82), shade(stone, k));
        h.shaded([lo[i], lo[j], hi[j], hi[i]], [a, a, b, b], n);
    }
    h.block([x, high, 0.0], [wide + 0.5, d * 2.0 + 0.5, 0.4], shade(stone, 1.06));
    if h.near() { let mut y = 1.6; while y < high - 0.8 { let k = grow + (1.0 - grow) * y / high; h.block([x, y, 0.0], [wide * k + 0.06, d * 2.0 * k + 0.06, 0.07], shade(stone, 0.84)); y += 1.8; } }
}

/// Beams cast in one with their legs, thickest where they rest.
fn concrete(h: &mut Hand, long: f32, high: f32) {
    let p = h.pal;
    let conc = *p.modern.concrete;
    let reach = if high > 16.0 { 44.0 } else { 26.0 };
    let spans = (long / reach).ceil().max(1.0) as usize;
    let each = long / spans as f32;
    h.capped([0.0, high - 0.32, 0.0], [long, DECK, 0.32], conc, *p.ground.tarmac);
    let deep = (each * 0.055).clamp(0.7, 2.4);
    let n = h.by(8, 5, 2);
    let half = DECK * 0.3;
    for s in 0..spans {
        let x0 = -long * 0.5 + each * s as f32;
        let under = |t: f32| high - 0.32 - deep * (0.45 + 0.55 * (2.0 * t - 1.0).powi(2));
        for i in 0..n {
            let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let (a, b) = (x0 + each * t0, x0 + each * t1);
            for z in [-1.0f32, 1.0] { h.face(&[[a, under(t0), z * half], [b, under(t1), z * half], [b, high - 0.32, z * half * 1.25], [a, high - 0.32, z * half * 1.25]], shade(conc, if z > 0.0 { 0.9 } else { 0.8 }), [0.0, -0.2, z]); }
            h.face(&[[a, under(t0), -half], [b, under(t1), -half], [b, under(t1), half], [a, under(t0), half]], shade(conc, 0.62), [0.0, -1.0, 0.0]);
        }
    }
    for z in [-1.0f32, 1.0] {
        h.block([0.0, high, z * (DECK * 0.5 - 0.14)], [long, 0.28, 0.55], shade(conc, 1.06));
        if !h.far() { h.within([0.0, 0.0, 0.0], 0.0, |h| rail(h, long, high + 0.55, z * (DECK * 0.5 - 0.14), 0.5, 2.0, *p.modern.shed_roof, false)); }
    }
    if h.near() { let line = *p.ground.road_line; let (m, step) = share(long, 6.0); for i in 0..m { let x = -long * 0.5 + step * (i as f32 + 0.5); h.face(&[[x - 1.4, high + 0.015, 0.06], [x + 1.4, high + 0.015, 0.06], [x + 1.4, high + 0.015, -0.06], [x - 1.4, high + 0.015, -0.06]], line, [0.0, 1.0, 0.0]); } }
    let base = high - 0.32 - deep;
    for s in 0..=spans {
        let x = -long * 0.5 + each * s as f32;
        if base < 0.4 { continue; }
        // A leg like a wine glass: slim, and wide enough at its head to hold the beam.
        let (w, r) = (1.1 + 0.03 * high.min(40.0), DECK * 0.19);
        let ring = |a: f32, b: f32, y: f32| [[x - a * 0.5, y, b], [x + a * 0.5, y, b], [x + a * 0.5, y, -b], [x - a * 0.5, y, -b]];
        let head = (base * 0.3).min(2.2);
        for (lo, hi) in [(ring(w, r * 1.1, 0.0), ring(w * 0.9, r, base - head)), (ring(w * 0.9, r, base - head), ring(w, half * 1.02, base + deep * 0.4))] {
            for (i, (n, k)) in [([0.0, 0.0, 1.0], 1.0), ([1.0, 0.0, 0.0], 0.9), ([0.0, 0.0, -1.0], 0.84), ([-1.0, 0.0, 0.0], 0.94)].into_iter().enumerate() { let j = (i + 1) % 4; h.face(&[lo[i], lo[j], hi[j], hi[i]], shade(conc, k), n); }
        }
        if !h.far() { h.block([x, 0.0, 0.0], [w * 1.9, r * 3.4, 0.35], shade(conc, 0.88)); }
    }
}

/// Where no pier can stand: two towers and the deck hung from them.
fn cable(h: &mut Hand, long: f32, high: f32, stayed: bool) {
    let p = h.pal;
    let main = long * 0.56;
    let (white, conc, steel) = (*p.modern.cladding_white, *p.modern.concrete, *p.iron.steelwork);
    let line = if stayed { *p.modern.cladding_white } else { *p.modern.mullion };
    let paint = if stayed { white } else { [steel, *p.modern.copper, *p.walls.lighthouse_red][(long / 10.0) as usize % 3] };
    let up = if stayed { main * 0.24 } else { main * 0.13 + 3.0 };
    h.capped([0.0, high - 1.0, 0.0], [long, DECK, 1.0], shade(paint, 0.94), *p.ground.tarmac);
    let t = h.by(0.16, 0.26, 0.6);
    for z in [-1.0f32, 1.0] { h.within([0.0; 3], 0.0, |h| rail(h, long, high, z * (DECK * 0.5 - 0.1), 1.0, 3.0, paint, false)); }
    for s in [-1.0f32, 1.0] {
        let x = s * main * 0.5;
        let w = (main * 0.018).clamp(1.2, 4.5);
        if stayed {
            // An A as high as a church, its foot astride the deck.
            for z in [-1.0f32, 1.0] { h.tube([x, 0.0, z * DECK * 0.72], [x, high + up * 0.62, z * 0.35], w * 0.62, w * 0.45, 4, conc, None); }
            h.tube([x, high + up * 0.6, 0.0], [x, high + up, 0.0], w * 0.62, w * 0.36, h.by(8, 6, 4), conc, Some(conc));
            h.block([x, high - 2.2, 0.0], [w, DECK * 1.2, 1.2], conc);
            let n = h.by(12, 8, 5);
            for i in 1..=n {
                let k = i as f32 / n as f32;
                let y = high + up * (0.62 + 0.34 * k);
                for way in [-1.0f32, 1.0] {
                    let run = if way == s { long * 0.5 - main * 0.5 } else { main * 0.49 };
                    for z in [-1.0f32, 1.0] { h.bar([x, y, 0.0], [x + way * run * k, high + 0.1, z * DECK * 0.46], t, line); }
                }
            }
        } else {
            // Two legs braced above and below, on a foot of stone in the water.
            for z in [-1.0f32, 1.0] { h.block([x, 0.0, z * DECK * 0.56], [w, w * 0.8, high + up], paint); h.block([x, high + up, z * DECK * 0.56], [w * 1.3, w * 1.1, 0.5], shade(paint, 1.05)); }
            for y in [high * 0.5, high + up * 0.52, high + up * 0.94] { h.block([x, y, 0.0], [w * 0.8, DECK * 1.12, w * 0.7], paint); }
            h.block([x, 0.0, 0.0], [w * 2.2, DECK * 1.6, (high * 0.3).min(4.0)], *p.stone.works);
            if !h.far() { for y in [0.62f32, 0.75] { let (a, b) = (high + up * y, high + up * (y + 0.14)); h.bar([x, a, -DECK * 0.54], [x, b, DECK * 0.54], w * 0.3, paint); h.bar([x, b, -DECK * 0.54], [x, a, DECK * 0.54], w * 0.3, paint); } }
        }
        if stayed && !h.far() { h.block([x, 0.0, 0.0], [w * 2.6, DECK * 1.9, (high * 0.2).min(3.0)], shade(conc, 0.9)); }
    }
    if !stayed {
        let low = high + 1.6;
        let head = high + up;
        let sag = |x: f32| low + (head - low) * (2.0 * x / main).powi(2);
        let n = h.by(20, 12, 8);
        for z in [-1.0f32, 1.0] {
            let zz = z * DECK * 0.5;
            for i in 0..n { let (a, b) = (main * (i as f32 / n as f32 - 0.5), main * ((i + 1) as f32 / n as f32 - 0.5)); h.bar([a, sag(a), zz], [b, sag(b), zz], t * 2.0, line); }
            for s in [-1.0f32, 1.0] { h.bar([s * main * 0.5, head, zz], [s * long * 0.5, high + 0.3, zz], t * 2.0, line); }
            if h.far() { continue; }
            let (m, step) = share(main, h.by(6.0, 11.0, 20.0));
            for i in 1..m { let x = -main * 0.5 + step * i as f32; h.bar([x, high, zz], [x, sag(x), zz], t * 0.6, line); }
            let side = (long - main) * 0.5;
            let (m, step) = share(side, h.by(6.0, 11.0, 20.0));
            for s in [-1.0f32, 1.0] { for i in 1..m { let k = i as f32 * step / side; let x = s * (main * 0.5 + side * k); h.bar([x, high, zz], [x, head + (high + 0.3 - head) * k, zz], t * 0.6, line); } }
        }
    }
    // What holds it on the land.
    for s in [-1.0f32, 1.0] { h.block([s * (long * 0.5 - 2.5), 0.0, 0.0], [5.0, DECK * 1.3, high - 1.0], conc); }
}

fn pier(h: &mut Hand, high: f32, ink: Ink) {
    let p = h.pal;
    let stone = match ink { Ink::RedBrick | Ink::DarkBrick => *p.rail.viaduct_brick, Ink::PaleStone => *p.stone.limestone, Ink::Concrete => *p.modern.concrete, _ => *p.stone.works };
    masonry(h, 0.0, high - 0.4, 2.6, stone);
}

/// A chamber of stone with a pair of doors at each end that lean against the water, and the long
/// beams by which they are pushed. The higher water is at -x here, and the drawing turns it round.
fn lock(h: &mut Hand, rise: f32) {
    let p = h.pal;
    let (w, d) = (30.0f32, 9.0f32);
    let (stone, cope) = (*p.stone.works, *p.stone.limestone);
    let wood = *p.timber.headframe;
    let white = *p.walls.window_frame;
    let river = *p.water.river;
    let water: Rgba = [river[0], river[1], river[2], crate::old::colour::settles::ICE];
    let top = rise + 0.6;
    let inner = d * 0.5 - 1.5;
    for z in [-1.0f32, 1.0] {
        let zz = z * (inner + 0.75);
        h.capped([0.0, 0.0, zz], [w, 1.5, top], stone, cope);
        // A line of larger stones along the edge.
        h.block([0.0, top - 0.02, z * (inner + 0.36)], [w, 0.72, 0.1], shade(cope, 1.05));
        if h.near() { for y in [0.9f32, 1.8, 2.7, 3.6] { if y < top - 0.3 { h.face(&[[-w * 0.5, y, z * (inner - 0.02)], [w * 0.5, y, z * (inner - 0.02)], [w * 0.5, y + 0.07, z * (inner - 0.02)], [-w * 0.5, y + 0.07, z * (inner - 0.02)]], shade(stone, 0.8), [0.0, 0.0, -z]); } } }
        for x in [-11.0f32, -3.5, 4.0, 11.5] { if !h.far() { h.drum([x, top + 0.08, z * (inner + 1.05)], 0.16, 0.2, 0.5, h.by(8, 5, 4), *p.iron.plate, Some(shade(*p.iron.plate, 1.2))); } }
    }
    let mut level = |x0: f32, x1: f32, y: f32, h: &mut Hand| h.face(&[[x0, y, inner], [x1, y, inner], [x1, y, -inner], [x0, y, -inner]], water, [0.0, 1.0, 0.0]);
    let (upper, lower) = (-w * 0.31, w * 0.37);
    level(-w * 0.5, upper, rise, h);
    level(upper, lower, rise * 0.55, h);
    level(lower, w * 0.5, 0.25, h);
    for (x, foot) in [(upper, rise * 0.35), (lower, 0.0)] {
        for z in [-1.0f32, 1.0] {
            // Each door is hung at the wall and meets the other upstream.
            let (a, b) = ([x + 0.7, z * inner], [x - 0.75, 0.0]);
            let t = 0.16;
            let (y0, y1) = (foot, rise + 0.45);
            for m in [-1.0f32, 1.0] { h.face(&[[a[0] + m * t, y0, a[1]], [b[0] + m * t, y0, b[1]], [b[0] + m * t, y1, b[1]], [a[0] + m * t, y1, a[1]]], if m > 0.0 { wood } else { shade(wood, 0.85) }, [m, 0.0, 0.0]); }
            h.face(&[[a[0] - t, y1, a[1]], [a[0] + t, y1, a[1]], [b[0] + t, y1, b[1]], [b[0] - t, y1, b[1]]], shade(wood, 1.2), [0.0, 1.0, 0.0]);
            if h.far() { continue; }
            if h.near() { for k in [0.25f32, 0.6, 0.92] { let y = y0 + (y1 - y0) * k; h.bar([a[0] + t + 0.05, y, a[1]], [b[0] + t + 0.05, y, b[1]], 0.16, shade(wood, 1.15)); } }
            // The beam runs on over the wall and is painted at its end, to be seen at night.
            let way = [(a[0] - b[0]) / (a[1] - b[1]).abs(), z];
            let (y, from, to) = (y1 + 0.5, [b[0] + 0.1, 0.12 * z], [a[0] + way[0] * 3.6, a[1] + way[1] * 3.6]);
            let near_end = [a[0] + way[0] * 2.9, a[1] + way[1] * 2.9];
            h.bar([from[0], y, from[1]], [near_end[0], y, near_end[1]], h.by(0.3, 0.34, 0.4), wood);
            h.bar([near_end[0], y, near_end[1]], [to[0], y, to[1]], h.by(0.34, 0.38, 0.4), white);
            h.bar([a[0], y1 - 0.2, a[1]], [a[0], y, a[1]], 0.3, wood);
            // The rack that opens the sluice.
            h.bar([(a[0] + b[0]) * 0.5 + 0.2, y1, (a[1] + b[1]) * 0.5], [(a[0] + b[0]) * 0.5 + 0.2, y1 + 1.2, (a[1] + b[1]) * 0.5], h.by(0.1, 0.16, 0.2), *p.iron.plate);
        }
    }
    if h.far() { return; }
    // A plank to walk over, and steps down where the boatman climbs ashore.
    h.block([lower + 1.7, top - 0.02, 0.0], [0.7, d - 2.4, 0.12], *p.timber.planks);
    for i in 0..h.by(6, 3, 0) { let n = h.by(6, 3, 1) as f32; h.block([w * 0.5 - 1.4 + 0.3 * i as f32, 0.0, inner + 0.75], [0.34, 1.0, top * (1.0 - i as f32 / n) + 0.1], shade(cope, 0.96)); }
}
