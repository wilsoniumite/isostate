//! What a way has over it, beside it and behind it: the wires of an electric line, coal drops, the
//! boards that say where a road goes, and the white water behind a ship.

use crate::hand::*;
use crate::old::Rgba;
use crate::old::colour::shade;
use kit::{Detail, Ink, Mesh, OVERHEAD_M, WayPart};
use std::f32::consts::FRAC_PI_2;

pub(crate) fn make(w: &WayPart, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    let m = |v: u16, usual: f32| if v > 0 { f32::from(v) / 10.0 } else { usual };
    match w {
        // These two are built with their nose to +x, like whatever goes.
        WayPart::Overhead { half, reach, tracks, decade } => { overhead(&mut h, m(*half, 2.5), m(*reach, 3.0), usize::from((*tracks).max(1)), *decade); return h.gone(); }
        WayPart::Wake { long, wide, out } => { wake(&mut h, m(*long, 20.0), m(*wide, 5.0), m(*out, 16.0)); return h.gone(); }
        WayPart::CoalDrops { bays, ink } => coal_drops(&mut h, usize::from((*bays).max(1)), *ink),
        WayPart::RoadSign { wide } => road_sign(&mut h, m(*wide, 3.0)),
        WayPart::SignGantry { wide } => sign_gantry(&mut h, m(*wide, 14.0)),
        _ => return None,
    }
    h.done()
}

// ---------------------------------------------------------------- wires

/// Masts at the end one comes from, and from them to the next masts what carries the current: a rope
/// that sags, and hung from it the wire on which the engine slides its bow. The older masts are laced
/// of iron, the later are plain posts; over many tracks one beam reaches from side to side. A tram
/// has the wire alone, from an arm over the street.
fn overhead(h: &mut Hand, half: f32, reach: f32, tracks: usize, decade: u8) {
    const WIRE_M: f32 = 5.5;
    let p = h.pal;
    let tram = half < 1.8;
    let old = decade < 194;
    let (steel, dark, china) = (if old { *p.iron.steelwork } else { *p.modern.shed_roof }, *p.iron.plate, *p.brick.dark);
    let (x0, x1) = (-OVERHEAD_M * 0.5, OVERHEAD_M * 0.5);
    let middle = |n: usize| if tracks < 2 { 0.0 } else { half * ((n as f32 + 0.5) / tracks as f32 * 2.0 - 1.0) * 0.82 };
    let high = if tram { 6.6 } else { 8.2 };
    let mast = |h: &mut Hand, z: f32| {
        if tram { h.tube([x0, 0.0, z], [x0, high, z], h.by(0.13, 0.16, 0.24), 0.09, h.by(7, 5, 4), dark, Some(dark)); if h.near() { h.drum([x0, 0.0, z], 0.22, 0.2, 0.9, 7, dark, Some(dark)); } }
        else if old && !h.far() { h.lattice([x0, 0.0, z], [0.62, 0.42], high, 7, h.by(0.1, 0.15, 0.2), steel); }
        else { h.block([x0, 0.0, z], [h.by(0.26, 0.3, 0.4), h.by(0.26, 0.3, 0.4), high], steel); }
        if h.near() { h.block([x0, 0.0, z], [0.9, 0.9, 0.35], *p.modern.concrete); }
    };
    // What holds the wires over one track at a mast: the rope above, the wire below, and what keeps the
    // current out of the iron.
    let t = h.by(0.09, 0.13, 0.22);
    if tracks > 2 {
        for s in [-1.0f32, 1.0] { mast(h, s * reach); }
        if h.far() { h.bar([x0, high - 0.4, -reach], [x0, high - 0.4, reach], 0.4, steel); } else { h.girder([x0, high - 0.75, -reach], [x0, high - 0.75, reach], 0.75, 0.5, (reach * 1.4) as usize, t, steel); }
        for n in 0..tracks {
            let z = middle(n);
            if !h.far() { h.bar([x0, high - 0.75, z], [x0, WIRE_M + 0.1, z], t, steel); h.drum([x0, 6.75, z], 0.13, 0.13, 0.4, h.by(7, 5, 4), china, None); }
        }
    } else {
        for n in 0..tracks {
            let z = middle(n);
            let s = if tracks < 2 { if h.turn % 2 == 0 { 1.0 } else { -1.0 } } else if z < 0.0 { -1.0f32 } else { 1.0 };
            mast(h, s * reach);
            if tram {
                h.bar([x0, high - 0.5, s * reach], [x0, WIRE_M + 0.35, z], h.by(0.08, 0.12, 0.2), dark);
                if !h.far() { h.bar([x0, high - 0.05, s * reach], [x0, WIRE_M + 0.55, z + s * (reach - z.abs()) * 0.4], h.by(0.05, 0.09, 0.2), dark); h.drum([x0, WIRE_M, z], 0.07, 0.07, 0.36, h.by(6, 4, 4), china, None); }
                continue;
            }
            // An arm that is held from above, and a lower one that keeps the wire over its track.
            h.bar([x0, high - 1.5, s * reach], [x0, 6.95, z], t, steel);
            if h.far() { continue; }
            h.bar([x0, high - 0.1, s * reach], [x0, 6.95, z], t * 0.8, steel);
            h.bar([x0, WIRE_M + 0.45, s * reach], [x0, WIRE_M + 0.12, z - s * 0.3], t * 0.8, steel);
            for (y, a) in [(high - 1.5, 0.45f32), (WIRE_M + 0.45, 0.45)] { let (from, to) = ([x0, y, s * (reach - a)], [x0, y, s * (reach - a - 0.5)]); h.tube(from, to, 0.13, 0.13, h.by(7, 5, 4), china, None); }
        }
    }
    if h.far() { return; }
    let wire = h.by(0.05, 0.085, 0.2);
    let steps = h.by(8, 5, 2);
    let rope = |k: usize| { let u = k as f32 / steps as f32; let sag = 4.0 * u * (1.0 - u); [x0 + (x1 - x0) * u, 6.95 - 1.05 * sag] };
    for n in 0..tracks {
        let z = middle(n);
        h.bar([x0, WIRE_M, z], [x1, WIRE_M, z], wire, dark);
        if tram { continue; }
        for k in 0..steps {
            let (a, b) = (rope(k), rope(k + 1));
            h.bar([a[0], a[1], z], [b[0], b[1], z], wire, dark);
            if h.near() && k > 0 { h.bar([a[0], a[1], z], [a[0], WIRE_M, z], wire * 0.7, dark); }
        }
    }
}

// ---------------------------------------------------------------- coal

/// A line on piers from which the wagons let their load fall. In the bays below it lies in heaps, and
/// carts back up to them.
fn coal_drops(h: &mut Hand, bays: usize, ink: Ink) {
    // As the kit measures them.
    const BAY: f32 = 4.4;
    const HIGH: f32 = 4.2;
    const DEEP: f32 = 5.2;
    const SLOPE: f32 = 16.0;
    let p = h.pal;
    let wall = match ink { Ink::RedBrick => *p.brick.shed, Ink::YellowBrick => *p.brick.terrace_brown, Ink::DarkBrick => *p.brick.dark, Ink::PaleStone => *p.stone.limestone, _ => *p.stone.works };
    let (cope, wood, coal, rail) = (shade(wall, 1.1), *p.timber.planks, *p.goods.coal, *p.rail.rails);
    let long = BAY * bays as f32 + SLOPE;
    let (from, to) = (-long * 0.5 + SLOPE, long * 0.5);
    let deck = HIGH - 0.45;
    // The slope: earth between two walls.
    let (z0, z1) = (-DEEP * 0.4, DEEP * 0.4);
    for (z, s) in [(z1, 1.0f32), (z0, -1.0)] { h.shaded([[-long * 0.5, 0.0, z], [from, 0.0, z], [from, deck, z], [-long * 0.5, 0.1, z]], [shade(wall, 0.84), shade(wall, 0.84), wall, wall], [0.0, 0.0, s]); }
    h.face(&[[-long * 0.5, 0.1, z1], [from, deck, z1], [from, deck, z0], [-long * 0.5, 0.1, z0]], *p.rail.ballast, [-0.2, 1.0, 0.0]);
    if !h.far() {
        for z in [z0, z1] { h.bar([-long * 0.5 + 0.4, 0.14, z], [from, deck + 0.06, z], h.by(0.3, 0.36, 0.4), cope); }
        // Rails climb it and go on over the bays.
        for s in [-0.72f32, 0.72] { h.bar([-long * 0.5, 0.24, s], [from, deck + 0.3, s], h.by(0.12, 0.18, 0.2), rail); }
        if h.near() { let n = 12; for i in 0..n { let u = (i as f32 + 0.5) / n as f32; h.block([-long * 0.5 + SLOPE * u, 0.1 + (deck - 0.1) * u - 0.04, 0.0], [0.3, 2.6, 0.18], *p.timber.headframe); } }
    }
    // Piers and the wall behind.
    for i in 0..=bays {
        let x = (from + BAY * i as f32).clamp(from + 0.35, to - 0.35);
        h.block([x, 0.0, 0.0], [0.7, DEEP, deck - 0.35], wall);
        if !h.far() { h.block([x, 0.0, DEEP * 0.5 + 0.12], [0.94, 0.26, deck - 0.9], shade(wall, 0.96)); h.block([x, deck - 0.6, 0.0], [0.96, DEEP + 0.3, 0.25], cope); }
    }
    h.block([(from + to) * 0.5, 0.0, -DEEP * 0.5 + 0.25], [to - from, 0.5, deck - 0.35], shade(wall, 0.9));
    // Two great beams under the rails with a gap between them for the coal to fall through, and a walk
    // on either side for the man who knocks the bolts out.
    for s in [-1.0f32, 1.0] {
        h.block([(from + to) * 0.5, deck - 0.35, s * 0.95], [to - from, 0.55, 0.45], *p.timber.headframe);
        h.block([(from + to) * 0.5, deck, s * 1.95], [to - from, 1.3, 0.12], wood);
        if !h.far() { h.block([(from + to) * 0.5, deck + 0.1, s * 0.72], [to - from, h.by(0.12, 0.18, 0.2), 0.2], rail); }
    }
    h.railing(&[[from, deck + 0.1, DEEP * 0.5], [to, deck + 0.1, DEEP * 0.5]], 1.1, 2.2, *p.iron.plate);
    if h.near() { for i in 0..bays { for k in 0..5 { h.block([from + BAY * (i as f32 + (k as f32 + 0.5) / 5.0), deck + 0.02, 0.0], [0.22, 1.7, 0.1], *p.timber.headframe); } } }
    // A stop at the end, so that no wagon goes over it.
    h.block([to - 0.3, deck, 0.0], [0.5, 2.6, 1.1], *p.rail.buffer);
    // Wagons over some of the bays, with their loads still in them.
    let wagons = 1 + (h.luck(30) * (bays as f32 * 0.6)) as usize;
    let first = (h.luck(31) * (bays - wagons.min(bays)) as f32) as usize;
    for i in first..(first + wagons).min(bays) {
        let x = from + BAY * (i as f32 + 0.5);
        let (paint, y) = (*p.vehicles.coal_wagon, deck + 0.95);
        h.block([x, y, 0.0], [3.9, 2.2, 0.18], *p.iron.plate);
        for (z, n) in [(1.1f32, 1.0f32), (-1.1, -1.0)] { h.block([x, y + 0.18, z - n * 0.05], [3.8, 0.1, 1.15], paint); if h.near() { for q in [-1.2f32, 0.0, 1.2] { h.block([x + q, y + 0.18, z + n * 0.03], [0.12, 0.08, 1.15], shade(paint, 0.7)); } } }
        for n in [-1.0f32, 1.0] { h.block([x + n * 1.85, y + 0.18, 0.0], [0.1, 2.1, 1.15], shade(paint, 0.94)); }
        h.capped([x, y + 0.18, 0.0], [3.6, 2.0, 1.0], coal, shade(coal, 1.25));
        if !h.far() { for a in [-1.1f32, 1.1] { for z in [-0.78f32, 0.78] { h.wheel([x + a, deck + 0.72, z], 0.46, 0.14, *p.iron.plate, *p.iron.plate); } } }
    }
    for i in 0..bays {
        let x = from + BAY * (i as f32 + 0.5);
        // One bay for each merchant, and no two are equally full.
        let full = 0.35 + 0.65 * h.luck(40 + i as i32);
        let (r, y) = (BAY * 0.42 * (0.7 + 0.3 * full), 0.6 + 1.9 * full);
        let n = h.by(9, 7, 5);
        h.turned([x, 0.0, 0.1], &[[r * 1.08, 0.0], [r * 0.7, y * 0.52], [r * 0.24, y * 0.93], [0.0, y]], n, coal);
        // It runs out before the piers.
        h.turned([x + 0.3 * (h.luck(60 + i as i32) - 0.5), 0.0, DEEP * 0.5 - 0.1], &[[r * 0.86, 0.0], [r * 0.4, y * 0.3], [0.0, y * 0.42]], n, shade(coal, 1.12));
        if h.near() { let at = [x - 1.4, 0.0, DEEP * 0.5 + 1.5]; for k in 0..3 { let q = [at[0] + 0.62 * k as f32, 0.0, at[2] + 0.3 * h.luck(80 + (i * 3 + k) as i32)]; h.turned(q, &[[0.24, 0.0], [0.3, 0.4], [0.2, 0.75], [0.0, 0.82]], 6, *p.goods.bales); } }
    }
}

// ---------------------------------------------------------------- boards

/// White letters on blue. Close to one sees that there are lines of them, and arrows, and no more.
fn board(h: &mut Hand, x: f32, y: f32, z: f32, wide: f32, high: f32, seed: i32) {
    let p = h.pal;
    let (blue, white) = (*p.vehicles.containers[1], *p.walls.window_frame);
    h.block([x, y, z - 0.06], [wide, 0.12, high], blue);
    if h.far() { return; }
    let e = h.by(0.09, 0.14, 0.2);
    let strip = |h: &mut Hand, u0: f32, u1: f32, v0: f32, v1: f32| h.face(&[[x + u0, y + v0, z + 0.03], [x + u1, y + v0, z + 0.03], [x + u1, y + v1, z + 0.03], [x + u0, y + v1, z + 0.03]], white, [0.0, 0.0, 1.0]);
    let (w, i) = (wide * 0.5, 0.1);
    for (u0, u1, v0, v1) in [(-w + i, w - i, i, i + e), (-w + i, w - i, high - i - e, high - i), (-w + i, -w + i + e, i, high - i), (w - i - e, w - i, i, high - i)] { strip(h, u0, u1, v0, v1); }
    let lines = ((high - 0.7) / 0.62).floor().max(1.0) as usize;
    for k in 0..lines {
        let v = high - 0.42 - (k as f32 + 0.5) * (high - 0.7) / lines as f32;
        let long = (wide - 1.5) * (0.5 + 0.5 * h.luck(seed + k as i32));
        strip(h, -w + 0.4, -w + 0.4 + long, v - 0.13, v + 0.13);
        if h.near() { let u = w - 0.55; h.face(&[[x + u - 0.2, y + v - 0.16, z + 0.03], [x + u + 0.2, y + v, z + 0.03], [x + u - 0.2, y + v + 0.16, z + 0.03]], white, [0.0, 0.0, 1.0]); }
    }
    h.block([x, y - 0.02, z - 0.16], [wide * 0.9, 0.08, h.by(0.1, 0.14, 0.2)], *p.modern.mullion);
}

fn road_sign(h: &mut Hand, wide: f32) {
    let steel = *h.pal.modern.shed_roof;
    let high = (wide * 0.62).clamp(1.5, 3.4);
    for s in [-0.34f32, 0.34] { h.tube([wide * s, 0.0, -0.2], [wide * s, 1.7 + high, -0.2], h.by(0.09, 0.13, 0.2), h.by(0.09, 0.13, 0.2), h.by(7, 5, 4), steel, None); }
    board(h, 0.0, 1.8, 0.0, wide, high, 11);
}

/// A beam over the whole road, with a board for each way one can take.
fn sign_gantry(h: &mut Hand, wide: f32) {
    let steel = *h.pal.modern.shed_roof;
    let high = 6.4;
    for s in [-0.5f32, 0.5] { h.block([wide * s, 0.0, -0.5], [h.by(0.4, 0.45, 0.5), h.by(0.4, 0.45, 0.5), high + 0.9], steel); if !h.far() { h.block([wide * s, 0.0, -0.5], [1.3, 1.3, 0.5], *h.pal.modern.concrete); } }
    if h.far() { h.block([0.0, high, -0.5], [wide, 0.6, 0.8], steel); } else { h.girder([-wide * 0.5, high, -0.5], [wide * 0.5, high, -0.5], 0.9, 0.7, (wide / 1.6) as usize, h.by(0.12, 0.17, 0.24), steel); }
    let each = (wide * 0.36).min(6.0);
    for (k, u) in [-0.25f32, 0.25].into_iter().enumerate() { board(h, wide * u, high - 0.9, 0.05, each, 2.9, 20 + 7 * k as i32); }
}

// ---------------------------------------------------------------- white water

/// Two waves that part from her bow and go out behind her, churned water at her stern, and between
/// them the low crests that follow every ship. Each ends in a point, so that nothing breaks off.
fn wake(h: &mut Hand, long: f32, wide: f32, out: f32) {
    let steam = *h.pal.smoke.steam;
    let foam = [steam[0], steam[1], steam[2], 1.0];
    let pale = shade(foam, 0.93);
    let y = 0.16;
    let up = [0.0, 1.0, 0.0];
    // A stripe through places, so wide at each. Where it bends both its parts end on one line across it.
    let stripe = |h: &mut Hand, line: &[([f32; 2], f32)], col: Rgba| {
        let way = |i: usize| { let (a, b) = (line[i.saturating_sub(1)].0, line[(i + 1).min(line.len() - 1)].0); let d = [b[0] - a[0], b[1] - a[1]]; let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-4); [d[0] / l, d[1] / l] };
        let edge = |i: usize, s: f32| { let (q, n) = (line[i], way(i)); [q.0[0] - n[1] * s * q.1 * 0.5, y, q.0[1] + n[0] * s * q.1 * 0.5] };
        for i in 0..line.len() - 1 {
            match (line[i].1 > 0.02, line[i + 1].1 > 0.02) {
                (true, true) => h.face(&[edge(i, 1.0), edge(i + 1, 1.0), edge(i + 1, -1.0), edge(i, -1.0)], col, up),
                (true, false) => h.face(&[edge(i, 1.0), edge(i + 1, 0.0), edge(i, -1.0)], col, up),
                (false, true) => h.face(&[edge(i, 0.0), edge(i + 1, 1.0), edge(i + 1, -1.0)], col, up),
                _ => {}
            }
        }
    };
    let steps = h.by(14, 9, 4);
    let far = 2.2 * long;
    for s in [-1.0f32, 1.0] {
        // From beside her bow out to `out`, by a bend that is steep at first.
        let spot = |t: f32| [long * 0.86 - (long * 0.86 + far) * t, s * (wide * 0.42 + (out - wide * 0.42) * t.powf(0.86))];
        let thick = |t: f32| (wide * 0.24 * (t * 7.0).min(1.0) * (1.0 - t).powf(0.7)).max(0.0);
        let line: Vec<([f32; 2], f32)> = (0..=steps).map(|k| { let t = k as f32 / steps as f32; (spot(t), thick(t) * if k % 2 == 1 { 1.18 } else { 0.86 }) }).collect();
        stripe(h, &line, foam);
        // The second wave within the first.
        if !h.far() {
            let line: Vec<([f32; 2], f32)> = (0..=steps / 2).map(|k| { let t = k as f32 / (steps / 2) as f32; let [x, z] = spot(0.16 + 0.5 * t); ([x - long * 0.16, z * 0.62], wide * 0.13 * (std::f32::consts::PI * t).sin()) }).collect();
            stripe(h, &line, pale);
        }
    }
    // What the wheel or the screw throws up.
    let n = h.by(9, 6, 3);
    let churn: Vec<([f32; 2], f32)> = (0..=n).map(|k| { let t = k as f32 / n as f32; ([long * (0.04 - 1.5 * t), wide * 0.05 * if k % 2 == 0 { 1.0 } else { -1.0 }], wide * (0.62 - 0.1 * (k % 2) as f32) * (1.0 - t).powf(0.8)) }).collect();
    stripe(h, &churn, foam);
    if h.far() { return; }
    for (k, back) in [0.7f32, 1.15, 1.65].into_iter().enumerate() {
        let reach = out * (0.86 + back) / 3.06 * 0.5;
        let n = h.by(8, 5, 2);
        let line: Vec<([f32; 2], f32)> = (0..=n).map(|i| { let a = (i as f32 / n as f32 - 0.5) * 2.0; ([-long * back - long * 0.12 * (1.0 - a * a), a * reach], wide * (0.1 - 0.02 * k as f32) * (a * FRAC_PI_2).cos()) }).collect();
        stripe(h, &line, pale);
    }
}
