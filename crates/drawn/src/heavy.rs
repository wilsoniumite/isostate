//! What stands in the yard of a works and is no plain building, as far as the earlier version had
//! not drawn it or had drawn it as a drum: mills that are turned by wind and water, gasholders,
//! kilns, ovens, columns, cooling towers, reactors, turbines, slips with a ship on them.
//!
//! Each is as wide, as deep and as tall as it is told, and each has the one part by which its trade
//! is known from the usual height: the sails, the frame round the bell, the electrodes, the ribs.

use crate::hand::*;
use crate::old::Rgba;
use crate::old::colour::{pick, shade};
use crate::stops::steel_box;
use kit::{Detail, Ink, PlantPart, PlantWhat, State};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// One part, its measure and how it is doing.
struct Told { w: f32, d: f32, t: f32, year: i32, wall: Ink, works: bool, whole: bool }

pub(crate) fn make(p: &PlantPart, [w, d, t]: P, turn: u8, detail: Detail) -> Option<Hand> {
    use PlantWhat::*;
    let mut h = Hand::new(turn, detail);
    let o = Told { w, d, t, year: i32::from(p.decade) * 10 + 5, wall: p.wall, works: p.state == State::InUse, whole: !matches!(p.state, State::Broken | State::Roofless) };
    let b = &mut h;
    match p.what {
        Windmill => windmill(b, &o),
        Watermill => watermill(b, &o),
        WaterWheel => wheel_alone(b, &o),
        Gasholder => gasholder(b, &o),
        Reactor => reactor(b, &o),
        Turbine => turbine(b, &o),
        PanelRow => panel_row(b, &o),
        Dam => dam(b, &o),
        Glasshouse => glasshouse(b, &o),
        Boxes => boxes(b, &o),
        Slipway => slipway(b, &o),
        ArcFurnace => arc_furnace(b, &o),
        Converter => converter(b, &o),
        Flare => flare(b, &o),
        Pond => pond(b, &o),
        Gantry => gantry(b, &o),
        LongKiln if d < 7.5 => turning_kiln(b, &o),
        CokeOvens => coke_ovens(b, &o),
        Column => column(b, &o),
        CoolingTower if t >= 16.0 => cooling_tower(b, &o),
        CleanHall => clean_hall(b, &o),
        Vat if w > 6.0 && t < 2.2 => stone_bed(b, &o),
        Vat => vat(b, &o),
        PipeBridge => pipes(b, &o),
        Stacks => stacks(b, &o),
        _ => return None,
    }
    Some(h)
}

fn brick(h: &Hand, ink: Ink) -> Rgba {
    let p = h.pal;
    match ink { Ink::GreyStone => *p.stone.works, Ink::PaleStone => *p.stone.limestone, Ink::Limewash | Ink::Plaster => *p.walls.limewash, Ink::DarkBrick => *p.brick.dark, Ink::YellowBrick => *p.walls.ochre, Ink::Timber | Ink::DarkTimber => *p.timber.boards, Ink::Concrete => *p.modern.concrete, _ => *p.brick.red }
}
fn spin(a: f32, r: f32) -> [f32; 2] { [a.cos() * r, a.sin() * r] }
fn water(h: &Hand) -> Rgba { let c = *h.pal.water.river; [c[0], c[1], c[2], crate::old::colour::settles::ICE] }

// ---------------------------------------------------------------- wind and water

/// Four arms of lattice with cloth on them, turning about a place that looks to the front.
fn sails(h: &mut Hand, hub: P, r: f32, cloth: bool, broken: bool) {
    let (wood, pale) = (*h.pal.timber.headframe, *h.pal.vehicles.sail);
    let lean = 0.35 + f32::from(h.turn) * 0.19;
    for i in 0..4 {
        if broken && i % 2 == 1 { continue; }
        let a = lean + i as f32 * FRAC_PI_2;
        let (c, s) = (a.cos(), a.sin());
        let at = |along: f32, side: f32, out: f32| [hub[0] + c * along - s * side, hub[1] + s * along + c * side, hub[2] + out];
        let long = if broken { r * 0.6 } else { r };
        h.bar(at(0.0, 0.0, 0.0), at(long, 0.0, 0.0), h.by(0.2, 0.26, 0.4), wood);
        let (from, wide) = (r * 0.2, r * 0.2);
        let n = h.by(7, 4, 0);
        for k in 0..=n { let u = from + (long - from) * k as f32 / n.max(1) as f32; if n > 0 { h.bar(at(u, 0.0, 0.0), at(u, wide, 0.12), h.by(0.07, 0.12, 0.2), wood); } }
        if n > 0 { h.bar(at(from, wide, 0.12), at(long, wide, 0.12), h.by(0.08, 0.13, 0.2), wood); h.bar(at(from, wide * 0.5, 0.06), at(long, wide * 0.5, 0.06), h.by(0.06, 0.1, 0.2), wood); }
        if cloth && !broken { h.sheet(&[at(from, 0.06, 0.06), at(long * 0.985, 0.06, 0.06), at(long * 0.985, wide * 0.96, 0.18), at(from, wide * 0.96, 0.18)], pale, [0.0, 0.0, 1.0]); }
    }
    h.tube([hub[0], hub[1], hub[2] - 0.7], [hub[0], hub[1], hub[2] + 0.3], 0.28, 0.24, h.by(8, 6, 4), *h.pal.iron.plate, Some(*h.pal.iron.plate));
}

/// Of boards on a post that the miller turned with his back, or a tower of stone or brick whose
/// cap alone goes round.
fn windmill(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let r = o.w.min(o.d) * 0.5;
    let white = *p.walls.window_frame;
    let dark = *p.timber.barn_tarred;
    let post = matches!(o.wall, Ink::Timber | Ink::DarkTimber) || (o.year < 1800 && h.turn % 3 == 0);
    if post {
        let y = o.t * 0.36;
        let (w, d, high) = (r * 1.15, r * 1.5, o.t * 0.56);
        let boards = h.one(&[white, dark, *p.timber.boards], 2);
        // Four legs, a round house of brick about them.
        h.drum([0.0; 3], r * 0.86, r * 0.82, y * 0.62, h.by(12, 8, 6), brick(h, Ink::RedBrick), None);
        h.drum([0.0, y * 0.62, 0.0], r * 0.98, 0.3, y * 0.4, h.by(12, 8, 6), *p.slate.works, None);
        h.tube([0.0, y * 0.6, 0.0], [0.0, y + 0.6, 0.0], 0.4, 0.4, h.by(8, 6, 4), *p.timber.headframe, None);
        let holes = [hole(BACK, 0.0, 0.1, 0.95, 1.9, door(dark)), hole(RIGHT, 0.0, high * 0.5, 0.6, 0.7, SASH), hole(LEFT, 0.0, high * 0.5, 0.6, 0.7, SASH)];
        h.body(&Body { foot: false, ..Body::new([0.0, y, 0.0], [w, d, high], boards, boards, white).top(Top::Across(w * 0.62, GABLES), if boards == dark { *p.slate.works } else { dark }).holes(&holes) });
        if h.near() { for k in 1..7 { let yy = y + high * k as f32 / 7.0; for side in 0..4 { h.plate([0.0, yy, 0.0], [w, d], side, [-if side % 2 == 0 { w } else { d } * 0.5, if side % 2 == 0 { w } else { d } * 0.5], [0.0, 0.05], 0.02, shade(boards, 0.78)); } } }
        sails(h, [0.0, y + high * 0.86, d * 0.5 + 0.7], o.t * 0.62, o.works, !o.whole);
        // The ladder, and the pole by which it is turned.
        let foot = -d * 0.5 - (y * 0.6).min(1.9);
        for x in [-0.45f32, 0.45] { h.bar([x, 0.0, foot], [x, y, -d * 0.5], h.by(0.12, 0.18, 0.24), *p.timber.headframe); }
        for k in 0..h.by(8, 4, 0) { let u = (k as f32 + 0.5) / h.by(8.0, 4.0, 1.0); h.block([0.0, y * u, foot + (-d * 0.5 - foot) * u], [0.95, 0.3, 0.07], *p.timber.planks); }
        h.bar([0.0, y + 0.3, -d * 0.5], [0.0, 0.5, foot - 0.5], h.by(0.16, 0.22, 0.3), *p.timber.headframe);
        return;
    }
    let wall = match o.wall { Ink::RedBrick => h.one(&[*p.brick.red, shade(*p.vehicles.engine_black, 1.8), white], 3), ink => brick(h, ink) };
    let n = h.by(12, 9, 6);
    let top = r * 0.6;
    h.turned([0.0; 3], &[[r, 0.0], [r * 0.985, 0.4], [top, o.t]], n, wall);
    let at = |a: f32, y: f32, out: f32| { let k = r + (top - r) * (y / o.t); let q = spin(a, k * (PI / n as f32).cos() + out); [q[0], y, q[1]] };
    if !h.far() {
        // A window to each floor, now on this side and now on that.
        let floors = ((o.t - 2.0) / 2.8) as usize;
        for f in 0..floors { for s in [0.0f32, PI] { let i = ((f * 2 + 1) % 3) as f32 - 1.0; let a = TAU * (n as f32 * 0.25 + i).round() / n as f32 + s; let y = 1.4 + 2.8 * f as f32; if f == 0 && i == 0.0 { continue; } let (c, z) = (a.cos(), a.sin()); let m = at(a, y, 0.05); let m2 = at(a, y + 1.0, 0.05); h.face(&[[m[0] - z * 0.34, m[1], m[2] + c * 0.34], [m[0] + z * 0.34, m[1], m[2] - c * 0.34], [m2[0] + z * 0.34, m2[1], m2[2] - c * 0.34], [m2[0] - z * 0.34, m2[1], m2[2] + c * 0.34]], *p.glass.window, [c, 0.1, z]); } }
        let a = FRAC_PI_2;
        let (m, m2) = (at(a, 0.0, 0.06), at(a, 2.1, 0.06));
        h.face(&[[m[0] - 0.55, 0.0, m[2]], [m[0] + 0.55, 0.0, m[2]], [m2[0] + 0.55, 2.1, m2[2]], [m2[0] - 0.55, 2.1, m2[2]]], h.paint(), [0.0, 0.0, 1.0]);
    }
    if o.t > 14.0 && !h.far() {
        // From the stage one reaches the sails.
        let (y, k) = (o.t * 0.36, r + (r * 0.24).min(1.6));
        h.turned([0.0, y, 0.0], &[[r * 0.8, -0.16], [k, -0.16], [k, 0.0], [r * 0.8, 0.0]], n, *p.timber.planks);
        let ring: Vec<P> = (0..=n).map(|i| { let q = spin(TAU * (i as f32 + 0.5) / n as f32, k); [q[0], y, q[1]] }).collect();
        h.railing(&ring, 0.95, 1.4, white);
        for i in 0..n { let a = TAU * (i as f32 + 0.5) / n as f32; let (q, z) = (spin(a, k * 0.94), at(a, y - 1.5, 0.0)); h.bar([q[0], y - 0.1, q[1]], z, h.by(0.1, 0.16, 0.2), *p.timber.headframe); }
    }
    // The cap like a boat turned over, with the small wheel behind that keeps it to the wind.
    let cap = h.one(&[white, *p.timber.waterwheel, *p.modern.copper], 5);
    h.turned([0.0, o.t, 0.0], &[[top * 1.14, 0.0], [top * 1.14, 0.35], [top * 0.98, 1.1], [top * 0.55, 1.9], [0.0, 2.3]], n, cap);
    let hub = [0.0, o.t + 0.95, top + 1.0];
    h.bar([0.0, o.t + 0.8, 0.0], hub, h.by(0.34, 0.4, 0.5), *p.timber.headframe);
    sails(h, hub, o.t * 0.66, o.works, !o.whole);
    if o.year >= 1770 && o.whole && !h.far() {
        let c = [0.0, o.t + 1.9, -top - 1.6];
        for x in [-0.5f32, 0.5] { h.bar([x, o.t + 0.4, -top * 0.8], [x * 0.5, c[1], c[2]], h.by(0.1, 0.16, 0.2), white); }
        let m = h.by(8, 6, 4);
        for i in 0..m { let a = TAU * i as f32 / m as f32; h.sheet(&[c, [c[0] + 0.1, c[1] + a.sin() * 1.3, c[2] + a.cos() * 1.3], [c[0] - 0.14, c[1] + (a + 0.42).sin() * 1.3, c[2] + (a + 0.42).cos() * 1.3]], white, [1.0, 0.0, 0.0]); }
    }
}

/// A wheel in the water with its axle along x: two rims, the boards between them, the arms.
fn wheel(h: &mut Hand, [x, y, z]: P, r: f32, wide: f32, iron: bool) {
    let p = h.pal;
    let (rim, board) = if iron { (shade(*p.vehicles.engine_red, 0.9), *p.iron.plate) } else { (*p.timber.waterwheel, shade(*p.timber.boards, 0.86)) };
    let n = h.by(20, 14, 8);
    let deep = (r * 0.17).max(0.3);
    let at = |a: f32, k: f32, s: f32| [x + s * wide * 0.5, y + a.sin() * k, z + a.cos() * k];
    for i in 0..n {
        let (a, b) = (TAU * i as f32 / n as f32, TAU * (i + 1) as f32 / n as f32);
        for s in [-1.0f32, 1.0] { h.sheet(&[at(a, r, s), at(b, r, s), at(b, r - deep, s), at(a, r - deep, s)], rim, [s, 0.0, 0.0]); }
        // Each board makes a bucket with the one behind it.
        h.sheet(&[at(a, r * 1.01, -0.98), at(a, r * 1.01, 0.98), at(a - 0.12, r - deep, 0.98), at(a - 0.12, r - deep, -0.98)], board, [0.0, a.cos(), -a.sin()]);
        let m = (a + b) * 0.5;
        h.face(&[at(a, r - deep, -0.98), at(a, r - deep, 0.98), at(b, r - deep, 0.98), at(b, r - deep, -0.98)], shade(board, 0.8), [0.0, m.sin(), m.cos()]);
    }
    let arms = h.by(4, 4, 2);
    for i in 0..arms { let a = PI * i as f32 / arms as f32 + 0.2; for s in [-1.0f32, 1.0] { h.bar(at(a, r - deep * 0.5, s * 0.92), at(a + PI, r - deep * 0.5, s * 0.92), h.by(0.16, 0.22, 0.34), rim); } }
    h.tube([x - wide * 0.5 - 0.5, y, z], [x + wide * 0.5 + 0.5, y, z], (r * 0.09).max(0.14), (r * 0.09).max(0.14), h.by(8, 6, 4), *p.iron.plate, Some(*p.iron.plate));
}

/// The water that goes down with the boards on the side toward the front.
fn falls(h: &mut Hand, [x, y, z]: P, r: f32, wide: f32) {
    let c = shade(*h.pal.smoke.steam, 0.96);
    let at = |a: f32| [y + a.sin() * r * 1.05, z + a.cos() * r * 1.05];
    for i in 0..4 { let (a, b) = (at(1.3 - 0.36 * i as f32), at(1.3 - 0.36 * (i as f32 + 0.9))); h.face(&[[x - wide * 0.5, a[0], a[1]], [x + wide * 0.5, a[0], a[1]], [x + wide * 0.44, b[0], b[1]], [x - wide * 0.44, b[0], b[1]]], shade(c, 1.0 - 0.05 * i as f32), [0.0, 0.6, 1.0]); }
}

fn wheel_alone(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let r = (o.d * 0.5).min(o.t * 0.5);
    let stone = *p.stone.works;
    wheel(h, [0.0, r, 0.0], r, o.w * 0.72, o.year >= 1830);
    for s in [-1.0f32, 1.0] { h.block([s * (o.w * 0.36 + 0.42), 0.0, 0.0], [0.55, r * 0.7, r + 0.1], stone); }
    if h.far() { return; }
    // Water comes to it over the top in a trough of planks.
    let (y, z) = (r * 2.0 + 0.12, r * 0.25);
    let wood = *p.timber.planks;
    h.block([0.0, y, z - r * 0.9], [o.w * 0.7, r * 1.9, 0.1], wood);
    for s in [-1.0f32, 1.0] { h.block([s * o.w * 0.35, y + 0.1, z - r * 0.9], [0.09, r * 1.9, 0.42], wood); h.bar([s * o.w * 0.33, 0.0, z - r * 1.7], [s * o.w * 0.33, y, z - r * 1.7], h.by(0.18, 0.24, 0.3), *p.timber.headframe); }
    let c = water(h);
    h.face(&[[-o.w * 0.33, y + 0.36, z], [o.w * 0.33, y + 0.36, z], [o.w * 0.33, y + 0.36, z - r * 1.85], [-o.w * 0.33, y + 0.36, z - r * 1.85]], c, [0.0, 1.0, 0.0]);
    if o.works { falls(h, [0.0, r, 0.0], r, o.w * 0.6); }
}

/// A house of three floors with the wheel at its side and a hoist under its own small roof.
fn watermill(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let wall = brick(h, o.wall);
    let trim = *p.stone.sill;
    let white = *p.walls.window_frame;
    let r = (o.t * 0.36).clamp(1.6, 3.4);
    let wide = (r * 0.42).clamp(0.8, 1.5);
    let run = wide + 1.5;
    let (w, x) = (o.w - run, run * 0.5);
    let floors = (o.t / 2.8).round().max(1.0) as usize;
    let rows: Vec<Row> = (0..floors).map(|i| Row { y: 2.8 * i as f32 + 0.95, w: 0.9, h: 1.15, every: 2.4, kind: paned(2, 2, false) }).collect();
    let doors = [hole(FRONT, w * 0.14, 0.0, 1.5, 2.4, leaves(h.paint(), true))];
    let roof = if o.year < 1800 { *p.roofs.stone_slate } else { h.one(&[*p.slate.house, *p.roofs.tile_dark, *p.roofs.tile_orange], 4) };
    h.body(&Body::new([x, 0.0, 0.0], [w, o.d, o.t], wall, trim, white).top(Top::Pitched(o.d * 0.42, GABLES), roof).rows(&rows).holes(&doors));
    // The lucam: sacks go up through trapdoors from floor to floor.
    let y = o.t - 0.6;
    h.body(&Body { foot: false, ..Body::new([x + w * 0.14, y, o.d * 0.5 + 0.5], [2.0, 1.8, 2.3], *p.timber.boards, white, white).top(Top::Across(1.1, [crate::old::kit::End::Gable, crate::old::kit::End::Party]), roof).holes(&[hole(FRONT, 0.0, 0.2, 1.0, 1.6, mouth(*p.smoke.soot, false))]) });
    if !h.far() { h.bar([x + w * 0.14, y + 2.5, o.d * 0.5 + 1.2], [x + w * 0.14, y + 2.5, o.d * 0.5 + 2.2], 0.16, *p.timber.headframe); h.bar([x + w * 0.14, y + 2.5, o.d * 0.5 + 2.1], [x + w * 0.14, 2.9, o.d * 0.5 + 2.1], h.by(0.05, 0.09, 0.2), *p.rail.rope); h.soft([x + w * 0.14, 2.2, o.d * 0.5 + 2.1], [0.5, 0.4, 0.75], 0.14, *p.goods.bales); h.stack(x + w * 0.34, -o.d * 0.2, o.t + 0.8, o.t + o.d * 0.42 + 1.5, [0.9, 0.8], 2); }
    let wx = x - w * 0.5 - wide * 0.5 - 0.35;
    wheel(h, [wx, r * 0.9, 0.0], r, wide, o.year >= 1840);
    let stone = shade(wall, 0.9);
    // The race it hangs in, and the pond's water that is led to it.
    h.block([wx - wide * 0.5 - 0.65, 0.0, 0.0], [0.6, o.d + 1.4, r * 0.95], stone);
    let c = water(h);
    let end = o.d * 0.5 + 0.9;
    h.face(&[[wx - wide * 0.5 - 0.35, 0.12, end], [wx + wide * 0.5 + 0.35, 0.12, end], [wx + wide * 0.5 + 0.35, 0.12, -end], [wx - wide * 0.5 - 0.35, 0.12, -end]], c, [0.0, 1.0, 0.0]);
    let top = r * 1.9 + 0.2;
    let (z0, z1) = (-o.d * 0.5 - 1.6, r * 0.2);
    h.block([wx, top, (z0 + z1) * 0.5], [wide + 0.2, z1 - z0, 0.12], *p.timber.planks);
    if !h.far() {
        for s in [-1.0f32, 1.0] { h.block([wx + s * (wide * 0.5 + 0.06), top + 0.1, (z0 + z1) * 0.5], [0.1, z1 - z0, 0.42], *p.timber.planks); }
        h.face(&[[wx - wide * 0.5, top + 0.38, z1], [wx + wide * 0.5, top + 0.38, z1], [wx + wide * 0.5, top + 0.38, z0], [wx - wide * 0.5, top + 0.38, z0]], c, [0.0, 1.0, 0.0]);
        for z in [z0 + 0.3, -r * 1.15] { for s in [-1.0f32, 1.0] { h.bar([wx + s * wide * 0.5, 0.0, z], [wx + s * wide * 0.5, top, z], h.by(0.18, 0.24, 0.3), *p.timber.headframe); } }
        if o.works { falls(h, [wx, r * 0.9, 0.0], r, wide * 0.86); }
    }
}

// ---------------------------------------------------------------- gas, atoms, wind

/// A bell that floats on water and rises in its frame as it fills. A later one is a tower with a
/// piston in it, banded in two colours.
fn gasholder(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let r = o.w.min(o.d) * 0.5;
    let hue = [*p.modern.cladding_blue, *p.vehicles.engine_jacket, *p.modern.copper, *p.roofs.sheet_iron, *p.iron.steelwork][usize::from(h.turn) % 5];
    let hue = if o.works { hue } else { shade(*p.vehicles.wagon_steel, 0.9) };
    let full = if o.works { 0.42 + 0.5 * h.luck(4) } else { 0.12 };
    let n = h.by(20, 14, 8);
    if o.year >= 1925 {
        h.turned([0.0; 3], &[[r * 0.96, 0.0], [r * 0.96, o.t * 0.94], [r * 0.99, o.t * 0.94], [r * 0.99, o.t * 0.97]], n, hue);
        h.dome([0.0, o.t * 0.97, 0.0], r * 0.97, r * 0.16, n, shade(hue, 1.12));
        for (k, c) in [(0.18f32, *p.walls.window_frame), (0.5, *p.walls.window_frame), (0.82, *p.walls.lighthouse_red)] { h.turned([0.0; 3], &[[r * 0.972, o.t * k], [r * 0.972, o.t * (k + 0.09)]], n, c); }
        if h.far() { return; }
        for i in 0..n { let a = TAU * (i as f32 + 0.5) / n as f32; let q = spin(a, r * 0.98); h.bar([q[0], 0.0, q[1]], [q[0], o.t * 0.95, q[1]], h.by(0.3, 0.4, 0.5), shade(hue, 0.84)); }
        for k in [0.32f32, 0.64, 0.95] { let ring: Vec<P> = (0..=n).map(|i| { let q = spin(TAU * (i as f32 + 0.5) / n as f32, r * 1.05); [q[0], o.t * k, q[1]] }).collect(); h.turned([0.0, o.t * k - 0.2, 0.0], &[[r * 0.97, 0.0], [r * 1.05, 0.0], [r * 1.05, 0.2]], n, shade(hue, 0.8)); h.railing(&ring, 1.0, 2.6, shade(hue, 0.7)); }
        h.drum([0.0, o.t * 0.97 + r * 0.14, 0.0], r * 0.13, r * 0.13, 1.8, 8, hue, Some(shade(hue, 0.8)));
        return;
    }
    // The tank, half sunk, and the lifts of the bell, each inside the last.
    h.turned([0.0; 3], &[[r * 0.94, 0.0], [r * 0.94, o.t * 0.12], [r * 0.9, o.t * 0.12]], n, *p.stone.works);
    let lifts = if full > 0.6 { 3 } else if full > 0.35 { 2 } else { 1 };
    let (y0, y1) = (o.t * 0.1, o.t * (0.12 + 0.82 * full));
    let mut y = y0;
    for i in 0..lifts {
        let k = r * (0.885 - 0.03 * i as f32);
        let next = y0 + (y1 - y0) * (i as f32 + 1.0) / lifts as f32;
        h.turned([0.0; 3], &[[k, y], [k, next]], n, shade(hue, if i % 2 == 0 { 1.0 } else { 0.94 }));
        h.turned([0.0; 3], &[[k + 0.12, next - 0.5], [k + 0.12, next]], n, shade(hue, 0.7));
        if i + 1 < lifts { h.turned([0.0; 3], &[[k + 0.12, next], [k - 0.6, next]], n, shade(hue, 0.7)); }
        y = next;
    }
    h.dome([0.0, y1, 0.0], r * (0.885 - 0.03 * (lifts - 1) as f32), r * 0.13, n, shade(hue, 1.1));
    // The frame, by which one knows from afar where the gasworks is.
    let posts = h.by(14, 10, 8);
    let iron = if o.year < 1880 { shade(*p.vehicles.engine, 0.8) } else { *p.iron.steelwork };
    let at = |i: usize, y: f32| { let q = spin(TAU * i as f32 / posts as f32, r * 0.975); [q[0], y, q[1]] };
    let t = h.by(0.34, 0.42, 0.6);
    let rings: &[f32] = if h.far() { &[1.0] } else if o.t > 14.0 { &[0.36, 0.68, 1.0] } else { &[0.52, 1.0] };
    for i in 0..posts {
        if o.year < 1880 && h.near() { let q = at(i, 0.0); h.turned([q[0], 0.0, q[2]], &[[0.5, 0.0], [0.5, 0.5], [0.3, 0.7], [0.24, o.t - 0.6], [0.45, o.t - 0.3], [0.45, o.t]], 7, iron); } else { h.bar(at(i, 0.0), at(i, o.t), t, iron); }
        let mut below = o.t * 0.12;
        for k in rings {
            let y = o.t * k - 0.2;
            h.bar(at(i, y), at(i + 1, y), t * 0.8, iron);
            if h.near() { h.bar(at(i, y - 0.7), at(i + 1, y - 0.7), t * 0.4, iron); for m in 0..4 { let mix = |f: f32, y: f32| { let (a, b) = (at(i, y), at(i + 1, y)); [a[0] + (b[0] - a[0]) * f, y, a[2] + (b[2] - a[2]) * f] }; h.bar(mix(m as f32 / 4.0, y - 0.7), mix((m as f32 + 1.0) / 4.0, y), t * 0.28, iron); } }
            if !h.far() && o.year >= 1880 { h.bar(at(i, below), at(i + 1, y), t * 0.3, iron); h.bar(at(i + 1, below), at(i, y), t * 0.3, iron); }
            below = y;
        }
    }
}

/// A dome of concrete with everything it needs built close about it.
fn reactor(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let (conc, white, glass) = (*p.modern.concrete, *p.modern.cladding_white, *p.modern.curtain_glass);
    let r = o.w.min(o.d) * 0.33;
    let n = h.by(22, 14, 9);
    let (x, z) = (-o.w * 0.5 + r * 1.06, -o.d * 0.5 + r * 1.06);
    let wall = o.t * 0.66;
    let c = if o.year >= 2015 { white } else { conc };
    h.turned([x, 0.0, z], &[[r, 0.0], [r, wall - 1.4], [r * 1.035, wall - 1.4], [r * 1.035, wall]], n, c);
    h.dome([x, wall, z], r, o.t * 0.34, n, shade(c, 1.05));
    if !h.far() {
        // The ribs that hold it in, and the ring from which it is painted.
        for i in 0..h.by(6, 4, 0) { let a = TAU * (i as f32 + 0.3) / h.by(6.0, 4.0, 1.0); let q = spin(a, r * 1.02); h.within([x + q[0], 0.0, z + q[1]], -a, |h| h.block([0.0; 3], [r * 0.09, r * 0.2, wall - 1.4], shade(c, 1.06))); }
        let ring: Vec<P> = (0..=n).map(|i| { let q = spin(TAU * (i as f32 + 0.5) / n as f32, r * 1.03); [x + q[0], wall, z + q[1]] }).collect();
        h.railing(&ring, 1.1, 3.0, *p.modern.mullion);
    }
    let rows = [Row { y: 1.6, w: 1.4, h: 1.3, every: 5.0, kind: glazed(glass, 2, 1) }];
    let hue = [*p.modern.cladding_blue, *p.modern.cladding_green, *p.modern.stone_panel, *p.modern.cladding_blue][usize::from(h.turn) % 4];
    h.body(&Body::new([o.w * 0.5 - o.w * 0.17, 0.0, -o.d * 0.08], [o.w * 0.34, o.d * 0.84, o.t * 0.5], hue, conc, *p.modern.mullion).top(Top::Flat(0.8), *p.modern.felt).rows(&rows));
    h.plate([o.w * 0.33, 0.0, -o.d * 0.08], [o.w * 0.34, o.d * 0.84], RIGHT, [-o.d * 0.42, o.d * 0.42], [o.t * 0.42, o.t * 0.46], 0.08, white);
    h.plate([o.w * 0.33, 0.0, -o.d * 0.08], [o.w * 0.34, o.d * 0.84], FRONT, [-o.w * 0.17, o.w * 0.17], [o.t * 0.42, o.t * 0.46], 0.08, white);
    h.body(&Body::new([-o.w * 0.1, 0.0, o.d * 0.5 - o.d * 0.14], [o.w * 0.78, o.d * 0.28, o.t * 0.26], conc, white, *p.modern.mullion).top(Top::Flat(0.8), *p.modern.felt).rows(&[Row { y: 1.2, w: 3.0, h: 1.5, every: 4.2, kind: glazed(glass, 2, 1) }, Row { y: 5.4, w: 3.0, h: 1.5, every: 4.2, kind: glazed(glass, 2, 1) }]));
    // A slim stack with red rings that pilots know.
    let (sx, sz, high) = (o.w * 0.12, -o.d * 0.36, o.t * 1.3);
    h.tube([sx, 0.0, sz], [sx, high, sz], 0.9, 0.7, h.by(10, 7, 5), white, Some(*p.smoke.soot));
    for k in [0.72f32, 0.86, 0.97] { h.tube([sx, high * k, sz], [sx, high * (k + 0.03), sz], 0.86, 0.84, h.by(10, 7, 5), *p.walls.lighthouse_red, None); }
    h.plant(-o.w * 0.1, o.t * 0.26, o.d * 0.36, [o.w * 0.6, o.d * 0.2], 4, *p.modern.shed_roof);
    if !h.far() { for i in 0..3 { let q = [o.w * 0.5 - 2.6 - 5.2 * i as f32, 0.0, o.d * 0.5 + 0.4]; h.drum(q, 1.9, 1.9, 4.4, h.by(12, 8, 6), white, None); h.dome([q[0], 4.4, q[2]], 1.9, 0.7, h.by(12, 8, 6), white); } }
}

/// Three long wings on a white mast. A mill of the nineties has red tips and a foot of lattice now
/// and then; the late ones are half as high again.
fn turbine(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let white = *p.modern.cladding_white;
    let hub = o.t * 0.67;
    let r = o.t * 0.32;
    let foot = (o.t * 0.022).clamp(0.9, 3.0);
    h.turned([0.0; 3], &[[foot * 1.5, 0.0], [foot * 1.5, 0.4], [foot, 0.4], [foot * 0.55, hub - foot * 0.6]], h.by(14, 9, 6), white);
    // The house at its head: long and round-edged.
    let (l, k) = (o.t * 0.085, o.t * 0.036);
    h.within([0.0, hub - k * 0.5, 0.0], FRAC_PI_2, |h| h.soft([l * 0.12, 0.0, 0.0], [l, k, k], k * 0.3, white));
    let front = l * 0.5;
    h.within([0.0, hub, front - l * 0.12], 0.0, |h| { let (n, q) = (h.by(10, 7, 5), k * 0.42); h.tube([0.0, 0.0, 0.0], [0.0, 0.0, q * 1.2], q, q * 0.86, n, white, None); h.tube([0.0, 0.0, q * 1.2], [0.0, 0.0, q * 2.3], q * 0.86, 0.02, n, white, None); });
    let lean = f32::from(h.turn) * 0.26 + 0.2;
    let z = front + k * 0.1;
    let red = *p.walls.lighthouse_red;
    for i in 0..3 {
        if !o.whole && i == 1 { continue; }
        let a = lean + TAU * i as f32 / 3.0;
        let (c, s) = (a.cos(), a.sin());
        // Broad near the hub and a point at the end, twisted a little.
        let at = |along: f32, side: f32, out: f32| [c * along - s * side, hub + s * along + c * side, z + out];
        let shape: [(f32, f32, f32); 5] = [(0.04, 0.018, 0.018), (0.2, 0.07, 0.03), (0.5, 0.045, 0.014), (0.86, 0.022, 0.004), (1.0, 0.004, 0.0)];
        for (j, q) in shape.windows(2).enumerate() {
            let ((u0, w0, t0), (u1, w1, t1)) = (q[0], q[1]);
            let col = if j == 3 && o.year < 2010 { red } else { white };
            let p4 = [at(r * u0, r * w0 * 0.72, r * t0), at(r * u0, -r * w0 * 0.28, 0.0), at(r * u1, -r * w1 * 0.28, 0.0), at(r * u1, r * w1 * 0.72, r * t1)];
            h.sheet(&p4, col, [0.0, 0.0, 1.0]);
        }
    }
    if !h.far() { h.block([0.0, 0.0, foot * 1.6], [1.2, 0.5, 2.3], *p.modern.mullion); }
}

/// Panels that lean toward the front in one long row: dark blue, so that a field of them is known from
/// afar, each in its frame and with the lines between its cells.
fn panel_row(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let (blue, frame, post) = (*p.modern.solar_panel, *p.modern.cladding_white, *p.iron.steelwork);
    let n = ((o.w / 2.2).round() as usize).max(1);
    let step = o.w / n as f32;
    let (z0, z1) = (o.d * 0.42, -o.d * 0.42);
    let (y0, y1) = (o.t * 0.3, o.t * 0.3 + (z0 - z1) * 0.5);
    let toward = [0.0, 1.0, 0.5];
    let on = |x: f32, v: f32, out: f32| [x, y0 + (y1 - y0) * v + out, z0 + (z1 - z0) * v];
    for i in 0..n {
        let (a, b) = (-o.w * 0.5 + step * (i as f32 + 0.03), -o.w * 0.5 + step * (i as f32 + 0.97));
        if !o.whole && h.luck(60 + i as i32) < 0.35 { continue; }
        // The back is pale, and is what one sees from behind.
        h.face(&[on(a, 0.0, -0.08), on(b, 0.0, -0.08), on(b, 1.0, -0.08), on(a, 1.0, -0.08)], shade(frame, 0.72), [0.0, -1.0, -0.5]);
        if h.far() { h.face(&[on(a, 0.0, 0.0), on(b, 0.0, 0.0), on(b, 1.0, 0.0), on(a, 1.0, 0.0)], blue, toward); continue; }
        h.face(&[on(a, 0.0, 0.0), on(b, 0.0, 0.0), on(b, 1.0, 0.0), on(a, 1.0, 0.0)], frame, toward);
        // Two rows of glass, and the sky a little lighter in the upper one.
        let (e, cells) = (step * 0.035, h.by(3, 1, 1));
        for (v0, v1, k) in [(0.02f32, 0.485f32, 0.92f32), (0.515, 0.98, 1.12)] {
            for c in 0..cells {
                let (u0, u1) = (a + e + (b - a - 2.0 * e) * (c as f32 + 0.02) / cells as f32, a + e + (b - a - 2.0 * e) * (c as f32 + 0.98) / cells as f32);
                h.face(&[on(u0, v0, 0.02), on(u1, v0, 0.02), on(u1, v1, 0.02), on(u0, v1, 0.02)], shade(blue, k * (0.96 + 0.08 * h.luck(i as i32 * 3 + c as i32))), toward);
            }
        }
        if i % 2 == 0 { for v in [0.2f32, 0.8] { let q = on((a + b) * 0.5, v, -0.1); h.bar([q[0], 0.0, q[2]], q, h.by(0.1, 0.14, 0.2), post); } }
    }
}

fn dam(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let conc = if matches!(o.wall, Ink::GreyStone | Ink::PaleStone) { *p.stone.works } else { *p.modern.concrete };
    let (x, z) = (o.w * 0.5, o.d * 0.5);
    let crest = (o.d * 0.24).max(2.5);
    // Upright toward the water, a long slope down to the valley.
    let bays = h.by((o.w / 12.0).ceil(), (o.w / 18.0).ceil(), 1.0).max(1.0) as usize;
    let step = o.w / bays as f32;
    let spill = [bays as i32 / 2 - 1, bays as i32 / 2 + 1];
    for i in 0..bays {
        let (a, b) = (-x + step * i as f32, -x + step * (i + 1) as f32);
        let flows = (spill[0]..=spill[1]).contains(&(i as i32)) && bays > 3;
        let top = if flows { o.t * 0.9 } else { o.t };
        h.face(&[[a, 0.0, z], [b, 0.0, z], [b, top, -z + crest], [a, top, -z + crest]], if flows { if o.works { shade(*p.smoke.steam, 0.92) } else { shade(conc, 0.9) } } else { shade(conc, if i % 2 == 0 { 1.0 } else { 0.96 }) }, [0.0, o.d, o.t]);
        h.face(&[[a, 0.0, -z], [b, 0.0, -z], [b, top, -z], [a, top, -z]], shade(conc, 0.86), [0.0, 0.0, -1.0]);
        h.face(&[[a, top, -z], [b, top, -z], [b, top, -z + crest], [a, top, -z + crest]], if flows { water(h) } else { *p.ground.tarmac_worn }, [0.0, 1.0, 0.0]);
        if !h.far() && i > 0 { let k = |y: f32| z + (crest - 2.0 * z) * y / o.t + 0.5; h.face(&[[a - 0.5, 0.0, k(0.0)], [a + 0.5, 0.0, k(0.0)], [a + 0.5, o.t, k(o.t)], [a - 0.5, o.t, k(o.t)]], shade(conc, 1.1), [0.0, o.d, o.t]); if flows { h.block([a, 0.0, -z + crest * 0.5], [1.4, crest, o.t + 2.6], shade(conc, 1.05)); } }
    }
    for s in [-1.0f32, 1.0] { h.face(&[[s * x, 0.0, -z], [s * x, 0.0, z], [s * x, o.t, -z + crest], [s * x, o.t, -z]], shade(conc, 0.92), [s, 0.0, 0.0]); }
    h.block([0.0, o.t + if bays > 3 { 0.6 } else { 0.0 }, -z + crest * 0.5], [o.w, crest * 0.7, 0.4], shade(conc, 1.08));
    for zz in [-z + crest * 0.18, -z + crest * 0.82] { h.railing(&[[-x, o.t + 0.9, zz], [x, o.t + 0.9, zz]], 1.0, 4.0, *p.modern.mullion); }
    if !h.far() { h.block([-x + step * 0.8, o.t, -z - 0.3], [4.0, 4.0, 5.0], conc); h.drum([-x + step * 0.8, o.t + 5.0, -z - 0.3], 3.2, 0.0, 2.0, 4, *p.modern.copper, None); }
}

// ---------------------------------------------------------------- glass and boxes

fn glasshouse(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let (white, glass) = (*p.walls.window_frame, *p.glass.roof_light);
    let wall = (o.t * 0.24).min(0.8);
    let rise = (o.d * 0.3).max(0.6);
    h.block([0.0; 3], [o.w, o.d, wall], *p.brick.red);
    if !o.whole { let (n, step) = share(o.w, 2.4); for i in 0..=n { let x = -o.w * 0.5 + step * i as f32; for s in [-1.0f32, 1.0] { h.bars(&[[x, wall, s * o.d * 0.49], [x, o.t, s * o.d * 0.49], [x, o.t + rise, 0.0]], h.by(0.07, 0.12, 0.2), white); } } return; }
    // What grows in it is seen through the panes.
    let green = [*p.foliage.vegetables, *p.foliage.hedge, *p.walls.lighthouse_red, *p.foliage.vegetables][usize::from(h.turn) % 4];
    let inner = [green[0], green[1], green[2], 1.0];
    for s in [-1.0f32, 1.0] {
        h.face(&[[-o.w * 0.5, wall, s * o.d * 0.5], [o.w * 0.5, wall, s * o.d * 0.5], [o.w * 0.5, o.t, s * o.d * 0.5], [-o.w * 0.5, o.t, s * o.d * 0.5]], glass, [0.0, 0.0, s]);
        h.face(&[[-o.w * 0.5, o.t, s * o.d * 0.5], [o.w * 0.5, o.t, s * o.d * 0.5], [o.w * 0.5, o.t + rise, 0.0], [-o.w * 0.5, o.t + rise, 0.0]], shade(glass, if s > 0.0 { 1.04 } else { 0.94 }), [0.0, o.d, s * rise]);
        h.face(&[[s * o.w * 0.5, wall, -o.d * 0.5], [s * o.w * 0.5, wall, o.d * 0.5], [s * o.w * 0.5, o.t, o.d * 0.5], [s * o.w * 0.5, o.t + rise, 0.0], [s * o.w * 0.5, o.t, -o.d * 0.5]], glass, [s, 0.0, 0.0]);
        // A strip of leaves behind the lower panes.
        if !h.far() { h.face(&[[-o.w * 0.48, wall + 0.02, s * (o.d * 0.5 + 0.02)], [o.w * 0.48, wall + 0.02, s * (o.d * 0.5 + 0.02)], [o.w * 0.48, wall + (o.t - wall) * 0.45, s * (o.d * 0.5 + 0.02)], [-o.w * 0.48, wall + (o.t - wall) * 0.45, s * (o.d * 0.5 + 0.02)]], [inner[0] * 0.6 + glass[0] * 0.4, inner[1] * 0.6 + glass[1] * 0.4, inner[2] * 0.6 + glass[2] * 0.4, glass[3]], [0.0, 0.0, s]); }
    }
    if h.far() { return; }
    let (n, step) = share(o.w, h.by(1.6, 2.8, 6.0));
    let t = h.by(0.08, 0.14, 0.2);
    for i in 0..=n {
        let x = -o.w * 0.5 + step * i as f32;
        for s in [-1.0f32, 1.0] { h.bars(&[[x, wall, s * (o.d * 0.5 + 0.03)], [x, o.t, s * (o.d * 0.5 + 0.03)], [x, o.t + rise + 0.03, 0.0]], t, white); }
        // Every other bay has a light that stands open in summer.
        if h.near() && i < n && (i + usize::from(h.turn)) % 2 == 0 { let (a, b) = (x + 0.1, x + step - 0.1); h.sheet(&[[a, o.t + rise + 0.06, 0.05], [b, o.t + rise + 0.06, 0.05], [b, o.t + rise * 0.78 + 0.22, o.d * 0.16], [a, o.t + rise * 0.78 + 0.22, o.d * 0.16]], glass, [0.0, 1.0, 0.4]); }
    }
    for (y, z) in [(o.t, o.d * 0.5 + 0.03), (o.t, -o.d * 0.5 - 0.03), (o.t + rise + 0.04, 0.0)] { h.bar([-o.w * 0.5, y, z], [o.w * 0.5, y, z], t * 1.3, white); }
    let door = [1.0f32, -1.0][usize::from(h.turn) % 2];
    h.face(&[[door * (o.w * 0.5 + 0.05), 0.05, -0.45], [door * (o.w * 0.5 + 0.05), 0.05, 0.45], [door * (o.w * 0.5 + 0.05), 2.0f32.min(o.t), 0.45], [door * (o.w * 0.5 + 0.05), 2.0f32.min(o.t), -0.45]], h.paint(), [door, 0.0, 0.0]);
}

/// Boxes of one size, side by side and one on another, each line in its own colour.
fn boxes(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let (across, high, along) = ((o.d / 2.44).round().max(1.0), (o.t / 2.6).round().max(1.0), (o.w / 12.2).round().max(1.0));
    let cols = &p.vehicles.containers;
    let mine = match o.wall { Ink::Paint1 => 1usize, Ink::Paint2 => 0, Ink::Paint3 => 4, Ink::Tin => 3, _ => 2 };
    for a in 0..along as usize {
        for i in 0..across as usize {
            let n = (a * 50 + i * 7) as i32;
            // Not every pile is as high as the next.
            let up = (high as usize - usize::from(h.luck(n) < 0.3 && high > 1.0)).max(1);
            for j in 0..up {
                let c = if h.luck(100 + n + j as i32) < 0.5 { *cols[mine] } else { pick(cols, h.luck(300 + n + j as i32)) };
                let at = [-o.w * 0.5 + o.w / along * (a as f32 + 0.5), o.t / high * j as f32, -o.d * 0.5 + o.d / across * (i as f32 + 0.5)];
                if h.far() { h.block(at, [o.w / along * 0.97, o.d / across * 0.97, o.t / high * 0.98], c); } else { steel_box(h, at, o.w / along * 0.97, c); }
            }
        }
    }
}

// ---------------------------------------------------------------- a ship on her slip

/// She grows from her keel: ribs like a fish's first, then her skin. The water is before the front.
fn slipway(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let old = o.year < 1870;
    let (x, z) = (o.w * 0.5, o.d * 0.5);
    let lift = |zz: f32| 0.35 + (0.5 - zz / o.d) * o.d * 0.035;
    let stone = if old { *p.stone.works } else { *p.modern.concrete };
    h.face(&[[-x, lift(z), z], [x, lift(z), z], [x, lift(-z), -z], [-x, lift(-z), -z]], stone, [0.0, 1.0, 0.0]);
    for s in [-1.0f32, 1.0] { h.face(&[[s * x, 0.0, z], [s * x, lift(z), z], [s * x, lift(-z), -z], [s * x, 0.0, -z]], shade(stone, 0.84), [s, 0.0, 0.0]); h.face(&[[-x, 0.0, s * z], [x, 0.0, s * z], [x, lift(s * z), s * z], [-x, lift(s * z), s * z]], shade(stone, 0.9), [0.0, 0.0, s]); }
    let wood = *p.timber.headframe;
    for s in [-1.0f32, 1.0] { h.sheet(&[[s * o.w * 0.12, lift(z) + 0.2, z], [s * o.w * 0.17, lift(z) + 0.2, z], [s * o.w * 0.17, lift(-z) + 0.2, -z], [s * o.w * 0.12, lift(-z) + 0.2, -z]], *p.timber.planks, [0.0, 1.0, 0.0]); }
    if o.works {
        // Her stern looks to the water. How far she has come is her own matter.
        let (l, b, t) = (o.d * 0.86, o.w * 0.62, o.t * 0.78);
        let grown = 0.2 + 0.62 * h.luck(3);
        let n = h.by(16, 10, 7);
        let (skin, rib) = if old { (*p.timber.planks, *p.timber.boards) } else { (shade(*p.vehicles.wagon_steel, 1.1), shade(*p.vehicles.wagon_steel, 1.35)) };
        let frame = |u: f32| -> Vec<P> {
            let w = b * 0.5 * if u < 0.2 { 0.62 + 0.38 * (u / 0.2) } else if u > 0.62 { 1.0 - ((u - 0.62) / 0.38).powf(1.8) } else { 1.0 };
            let zz = l * (0.5 - u);
            let base = lift(zz) + 1.0;
            vec![[-w, base + t, zz], [-w * 0.94, base + t * 0.38, zz], [-w * 0.5, base + t * 0.06, zz], [0.0, base, zz], [w * 0.5, base + t * 0.06, zz], [w * 0.94, base + t * 0.38, zz], [w, base + t, zz]]
        };
        let ribs: Vec<Vec<P>> = (0..=n).map(|i| frame(i as f32 / n as f32)).collect();
        // Skin from the keel up as far as she is, further along amidships.
        let done = |i: usize, j: usize| { let mid = 1.0 - ((i as f32 + 0.5) / n as f32 - 0.45).abs() * 1.3; let low = [0.55f32, 0.25, 0.0, 0.0, 0.25, 0.55][j.min(5)]; low < grown * mid.max(0.2) * 1.15 };
        for i in 0..n { for j in 0..6 { if done(i, j) { let q = [ribs[i][j], ribs[i + 1][j], ribs[i + 1][j + 1], ribs[i][j + 1]]; let out = (j as f32 - 2.5) * 0.5; h.sheet(&q, shade(skin, 0.96 + 0.04 * ((i + j) % 2) as f32), [out, -0.4, 0.0]); } } }
        for r in &ribs { h.bars(r, h.by(0.24, 0.32, 0.5), rib); }
        for j in [0usize, 6] { let line: Vec<P> = ribs.iter().map(|r| r[j]).collect(); h.bars(&line, h.by(0.18, 0.26, 0.4), rib); }
        h.bar([0.0, lift(l * 0.5) + 0.8, l * 0.5], [0.0, lift(-l * 0.5) + 0.8, -l * 0.5], h.by(0.5, 0.56, 0.6), rib);
        for i in 0..h.by(9, 5, 0) { let zz = l * (0.46 - 0.92 * i as f32 / h.by(8.0, 4.0, 1.0)); h.block([0.0, lift(zz), zz], [1.4, 0.9, 0.95], wood); }
    }
    // Uprights on both sides carry the planks the riveters stand on.
    let pole = if old { *p.timber.scaffold_pole } else { *p.iron.steelwork };
    let (n, step) = share(o.d * 0.9, h.by(7.0, 11.0, 24.0));
    for s in [-1.0f32, 1.0] {
        for i in 0..=n { let zz = -o.d * 0.45 + step * i as f32; h.bar([s * x * 0.86, 0.0, zz], [s * x * 0.86, o.t * 1.15, zz], h.by(0.24, 0.32, 0.5), pole); if !h.far() && i < n { h.bar([s * x * 0.86, 0.4, zz], [s * x * 0.86, o.t * 0.5, zz + step], h.by(0.1, 0.16, 0.2), pole); } }
        for k in [0.5f32, 0.9] { h.block([s * x * 0.8, o.t * k, 0.0], [o.w * 0.08, o.d * 0.9, 0.12], *p.timber.scaffold_board); }
    }
}

// ---------------------------------------------------------------- fire

/// A pot with a lid through which three black rods go down into the light.
fn arc_furnace(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let r = o.w.min(o.d) * 0.36;
    let (iron, steel, yellow) = (*p.iron.plate, *p.iron.steelwork, *p.vehicles.warning);
    let n = h.by(16, 11, 7);
    let deck = o.t * 0.24;
    h.block([0.0; 3], [o.w * 0.94, o.d * 0.94, 0.3], *p.modern.concrete);
    for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { h.block([a * r * 0.8, 0.3, b * r * 0.8], [r * 0.4, r * 0.4, deck * 0.8], shade(steel, 0.8)); }
    h.turned([0.0, deck * 0.6, 0.0], &[[r * 0.5, 0.0], [r * 0.94, o.t * 0.08], [r, o.t * 0.14], [r, o.t * 0.36], [r * 1.05, o.t * 0.36], [r * 1.05, o.t * 0.4]], n, iron);
    let lid = deck * 0.6 + o.t * 0.4;
    h.turned([0.0, lid, 0.0], &[[r * 1.0, 0.0], [r * 0.86, o.t * 0.07], [r * 0.4, o.t * 0.11], [0.0, o.t * 0.12]], n, steel);
    if !h.far() { h.turned([0.0, deck * 0.6, 0.0], &[[r * 1.03, o.t * 0.2], [r * 1.03, o.t * 0.23]], n, shade(iron, 1.5)); }
    let post = [-r * 1.18, 0.0, -r * 0.7];
    h.block([post[0], 0.3, post[2]], [r * 0.3, r * 0.6, o.t * 0.92], yellow);
    for (i, a) in [0.5f32, 2.6, 4.7].into_iter().enumerate() {
        let q = spin(a, r * 0.24);
        let y = lid + o.t * 0.36 + 0.4 * i as f32;
        h.tube([q[0], lid + o.t * 0.08, q[1]], [q[0], y + 0.8, q[1]], r * 0.085, r * 0.085, h.by(9, 6, 4), shade(*p.goods.coal, 1.1), Some(*p.goods.coal));
        h.bar([q[0], y, q[1]], [post[0], y, post[2] + (i as f32 - 1.0) * r * 0.16], h.by(0.26, 0.32, 0.4), *p.modern.cladding_blue);
        if o.works && !h.far() { h.tube([q[0], lid + o.t * 0.085, q[1]], [q[0], lid + o.t * 0.12, q[1]], r * 0.12, r * 0.1, h.by(9, 6, 4), shade(*p.iron.glow, 1.4), None); }
    }
    let fire = if o.works { shade(*p.iron.glow, 1.5) } else { *p.smoke.soot };
    // The door and the spout below it.
    let y = deck * 0.6 + o.t * 0.19;
    h.block([0.0, y - 0.15, r * 1.02], [r * 0.7, 0.3, o.t * 0.17], shade(steel, 0.7));
    h.face(&[[-r * 0.26, y, r * 1.02 + 0.17], [r * 0.26, y, r * 1.02 + 0.17], [r * 0.26, y + o.t * 0.11, r * 1.02 + 0.17], [-r * 0.26, y + o.t * 0.11, r * 1.02 + 0.17]], fire, [0.0, 0.0, 1.0]);
    // The elbow that takes the smoke to the filters.
    let e = [r * 0.5, lid + o.t * 0.07, -r * 0.35];
    let t = r * 0.18;
    h.tube(e, [e[0] + r * 0.2, lid + o.t * 0.3, e[2] - r * 0.2], t, t, h.by(10, 7, 5), shade(steel, 1.15), None);
    h.tube([e[0] + r * 0.2, lid + o.t * 0.3, e[2] - r * 0.2], [o.w * 0.46, lid + o.t * 0.34, -o.d * 0.4], t, t, h.by(10, 7, 5), shade(steel, 1.15), Some(steel));
    if !h.far() { h.block([o.w * 0.44, 0.3, -o.d * 0.38], [0.5, 0.5, lid + o.t * 0.26], shade(steel, 0.86)); h.turned([o.w * 0.3, 0.3, o.d * 0.34], &[[r * 0.24, 0.0], [r * 0.32, o.t * 0.18], [r * 0.34, o.t * 0.18]], h.by(10, 7, 5), iron); if o.works { h.disc([o.w * 0.3, 0.3 + o.t * 0.16, o.d * 0.34], r * 0.3, h.by(10, 7, 5), [0.0, 1.0, 0.0], fire); } }
}

/// A pear of iron in its trunnions, tipped back while it blows, and the flame that lit whole towns.
fn converter(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let r = (o.w * 0.27).min(o.d * 0.29).min(o.t * 0.24);
    let (iron, steel) = (*p.iron.converter, *p.iron.steelwork);
    let y = o.t * 0.42;
    let n = h.by(14, 10, 7);
    for s in [-1.0f32, 1.0] {
        // An A of girders on each side holds the axle.
        for z in [-1.0f32, 1.0] { h.bar([s * r * 1.62, 0.0, z * r * 1.1], [s * r * 1.45, y, z * r * 0.12], h.by(0.34, 0.4, 0.5), steel); }
        h.bar([s * r * 1.6, y * 0.45, -r * 0.62], [s * r * 1.6, y * 0.45, r * 0.62], h.by(0.24, 0.3, 0.4), steel);
        h.tube([s * r * 0.9, y, 0.0], [s * r * 1.8, y, 0.0], r * 0.17, r * 0.17, h.by(9, 6, 4), steel, Some(steel));
        h.block([s * r * 1.6, 0.0, 0.0], [r * 0.7, r * 2.8, 0.35], *p.modern.concrete);
    }
    if !h.far() { let m = h.by(12, 8, 6); for i in 0..m { let (a, b) = (TAU * i as f32 / m as f32, TAU * (i + 1) as f32 / m as f32); h.bar([r * 1.86, y + a.sin() * r * 0.42, a.cos() * r * 0.42], [r * 1.86, y + b.sin() * r * 0.42, b.cos() * r * 0.42], 0.16, iron); } }
    // The pear, leaning: its rings are set out along its own axis.
    let lean = if o.works { 0.34f32 } else { 1.05 };
    let axis = |v: f32, q: [f32; 2]| [q[0], y + v * lean.cos() - q[1] * lean.sin(), v * lean.sin() + q[1] * lean.cos()];
    let shape = [[r * 0.5, -r * 1.25], [r * 0.88, -r * 1.05], [r, -r * 0.5], [r, r * 0.55], [r * 0.82, r * 1.0], [r * 0.46, r * 1.55], [r * 0.4, r * 1.62]];
    let ribs: Vec<Vec<P>> = shape.iter().map(|[k, v]| (0..n).map(|i| axis(*v, spin(TAU * i as f32 / n as f32, *k))).collect()).collect();
    h.skin(&ribs, true, |i, _| if i == 2 && r > 0.0 { shade(iron, 1.12) } else { iron });
    h.face(&ribs[0], shade(iron, 0.8), axis(-1.0, [0.0, 0.0]).map(|v| v - y).map(|v| v));
    let fire = if o.works { shade(*p.iron.glow, 1.5) } else { *p.smoke.soot };
    let mouth: Vec<P> = (0..n).map(|i| axis(r * 1.6, spin(TAU * i as f32 / n as f32, r * 0.4))).collect();
    h.face(&mouth, fire, [0.0, lean.cos(), lean.sin()]);
    // The belt it hangs in.
    let belt = |v: f32| -> Vec<P> { (0..n).map(|i| axis(v, spin(TAU * i as f32 / n as f32, r * 1.05))).collect() };
    h.skin(&[belt(-r * 0.16), belt(r * 0.16)], true, |_, _| shade(steel, 0.8));
    if o.works {
        for (k, a, c) in [(1.0f32, 0.0f32, 1.4f32), (0.66, 0.22, 1.7), (0.6, -0.2, 1.2)] { let from = axis(r * 1.6, [a * r, 0.0]); let to = axis(r * (1.6 + 1.1 * k), [a * r * 1.6, 0.0]); h.tube(from, [to[0], to[1] + r * 0.2, to[2]], r * 0.34 * k, 0.02, h.by(7, 5, 4), shade(*p.iron.glow, c), None); }
    }
    // The hood that catches it, on a frame behind.
    let top = o.t;
    h.turned([0.0, top - r * 0.9, r * 0.66], &[[r * 1.05, 0.0], [r * 0.6, r * 0.6], [r * 0.5, r * 0.9]], n, shade(iron, 0.85));
    for s in [-1.0f32, 1.0] { h.bar([s * r * 1.5, 0.0, -r * 1.6], [s * r * 0.95, top - r * 0.7, r * 0.4], h.by(0.24, 0.3, 0.4), steel); }
}

fn flare(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let steel = *p.iron.steelwork;
    let r = o.w.min(o.d) * 0.5;
    h.lattice([0.0; 3], [r * 2.0, r * 0.7], o.t * 0.93, 9, h.by(0.16, 0.24, 0.5), steel);
    h.tube([0.0; 3], [0.0, o.t * 0.95, 0.0], 0.3, 0.24, h.by(8, 6, 4), shade(steel, 1.2), None);
    h.tube([0.0, o.t * 0.95, 0.0], [0.0, o.t, 0.0], 0.42, 0.5, h.by(8, 6, 4), *p.smoke.soot, Some(*p.smoke.soot));
    for k in [0.72f32, 0.9] { if !h.far() { h.block([0.0, o.t * k, 0.0], [r * 1.5, r * 1.5, 0.14], shade(steel, 0.8)); } }
    if !o.works { return; }
    let g = *p.iron.glow;
    let lean = 0.5 + 0.12 * f32::from(h.turn);
    for (k, w, c, s) in [(1.0f32, 1.0f32, 1.25f32, 0.0f32), (0.7, 0.72, 1.7, 0.25), (0.56, 0.6, 1.0, -0.3)] {
        let high = o.t * 0.13 * k;
        h.tube([s, o.t - 0.1, 0.0], [s * 1.6 + lean * 0.6, o.t + high * 0.42, 0.1], 0.42 * w, 0.8 * w, h.by(7, 5, 4), shade(g, c), None);
        h.tube([s * 1.6 + lean * 0.6, o.t + high * 0.42, 0.1], [s + lean * 2.0, o.t + high, 0.2], 0.8 * w, 0.02, h.by(7, 5, 4), shade(g, c), None);
    }
}

/// A steel tube as long as a street that turns once a minute, a little higher at one end. The fire
/// is at the lower end.
fn turning_kiln(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let r = (o.d * 0.36).min(o.t * 0.25);
    let (steel, conc) = (shade(*p.vehicles.wagon_steel, 1.05), *p.modern.concrete);
    let (x0, x1) = (-o.w * 0.5 + o.w * 0.09, o.w * 0.5 - o.w * 0.07);
    let at = |u: f32| [x0 + (x1 - x0) * u, o.t * 0.66 - o.t * 0.16 * u, 0.0];
    let n = h.by(16, 11, 7);
    h.tube(at(0.0), at(1.0), r, r, n, steel, None);
    let piers = ((o.w / 12.0).round() as usize).clamp(2, 5);
    for i in 0..piers {
        let u = 0.1 + 0.8 * i as f32 / (piers - 1).max(1) as f32;
        let c = at(u);
        h.block([c[0], 0.0, 0.0], [o.w * 0.045 + 0.6, o.d * 0.86, (c[1] - r * 1.2).max(0.4)], conc);
        let half = 0.22 + o.w * 0.004;
        h.tube([c[0] - half, c[1], 0.0], [c[0] + half, c[1], 0.0], r * 1.18, r * 1.18, n, shade(steel, 0.66), Some(shade(steel, 0.66)));
        if !h.far() { for z in [-1.0f32, 1.0] { h.tube([c[0] - half, c[1] - r * 1.16, z * r * 0.66], [c[0] + half, c[1] - r * 1.16, z * r * 0.66], r * 0.24, r * 0.24, h.by(8, 6, 4), *p.iron.plate, Some(*p.iron.plate)); } }
    }
    // The great gear in the middle.
    if !h.far() { let c = at(0.5 + 0.4 / piers as f32); h.tube([c[0] - 0.18, c[1], 0.0], [c[0] + 0.18, c[1], 0.0], r * 1.34, r * 1.34, h.by(24, 14, 8), *p.iron.plate, Some(*p.iron.plate)); h.block([c[0], 0.0, o.d * 0.42], [1.6, 1.1, 1.5], *p.modern.cladding_blue); }
    let lo = at(1.0);
    h.block([o.w * 0.5 - o.w * 0.045, 0.0, 0.0], [o.w * 0.09, o.d * 0.94, lo[1] + r * 1.4], shade(*p.iron.steelwork, 1.0));
    if o.works { h.plate([o.w * 0.5 - o.w * 0.045, 0.0, 0.0], [o.w * 0.09, o.d * 0.94], RIGHT, [-r * 0.5, r * 0.5], [lo[1] - r * 0.5, lo[1] + r * 0.4], 0.05, shade(*p.iron.glow, 1.4)); }
    // What goes in comes down through a tower at the upper end.
    let wide = o.w * 0.09;
    h.block([-o.w * 0.5 + wide * 0.5, 0.0, 0.0], [wide, o.d * 0.96, o.t * 0.86], conc);
    h.block([-o.w * 0.5 + wide * 0.5, o.t * 0.86, 0.0], [wide * 0.7, o.d * 0.6, o.t * 0.14], *p.iron.steelwork);
    if !h.far() { h.plate([-o.w * 0.5 + wide * 0.5, 0.0, 0.0], [wide, o.d * 0.96], LEFT, [-o.d * 0.2, o.d * 0.2], [o.t * 0.3, o.t * 0.44], 0.05, *p.modern.curtain_glass); }
}

/// A battery of narrow ovens, a door to each, with the car that fills them on top, and the pusher
/// and the guide before them. One is always being emptied.
fn coke_ovens(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let late = o.year >= 1910;
    let wall = if late { shade(*p.brick.dark, 0.9) } else { *p.brick.dark };
    let (d, t) = (o.d * 0.56, o.t * 0.7);
    let long = o.w * 0.9;
    let z = -o.d * 0.08;
    h.capped([0.0, 0.0, z], [long, d, t], wall, shade(*p.roofs.coke_ovens, 0.94));
    for s in [-1.0f32, 1.0] { h.block([s * (long * 0.5 + o.w * 0.02), 0.0, z], [o.w * 0.045, d * 1.06, t + 0.5], shade(*p.brick.red, 0.9)); }
    let many = h.by((long / 1.5) as usize, (long / 2.6) as usize, 5).max(3);
    let step = long * 0.98 / many as f32;
    let hot = usize::from(h.turn) * 3 % many;
    let fire = if o.works { shade(*p.iron.glow, 1.5) } else { *p.smoke.soot };
    for i in 0..many {
        let x = -long * 0.49 + step * (i as f32 + 0.5);
        for (side, s) in [(FRONT, 1.0f32), (BACK, -1.0)] {
            let c = if i == hot && s > 0.0 { fire } else { shade(*p.iron.plate, if i % 2 == 0 { 0.9 } else { 1.05 }) };
            h.plate([0.0, 0.0, z], [long, d], side, [s * x - step * 0.3, s * x + step * 0.3], [0.5, t - 0.6], 0.06, c);
            if !h.far() { h.block([x + step * 0.5, 0.0, z + s * (d * 0.5 + 0.12)], [0.26, 0.24, t + 0.25], shade(*p.iron.plate, 1.25)); }
        }
        if !h.far() { h.tube([x, t, z - d * 0.4], [x, t + o.t * 0.16, z - d * 0.4], 0.17, 0.17, h.by(7, 5, 4), *p.iron.plate, None); if h.near() { for q in [-0.12f32, 0.12] { h.disc([x, t + 0.03, z + d * q], 0.24, 7, [0.0, 1.0, 0.0], *p.iron.plate); } } }
    }
    // The main that takes the gas away, and the car on its rails.
    h.tube([-long * 0.5, t + o.t * 0.17, z - d * 0.4], [long * 0.5, t + o.t * 0.17, z - d * 0.4], 0.42, 0.42, h.by(9, 6, 4), shade(*p.iron.steelwork, 0.9), Some(*p.iron.steelwork));
    let cx = -long * 0.49 + step * (hot as f32 + 0.5);
    let car = cx.clamp(-long * 0.4, long * 0.4);
    h.block([car, t + 0.35, z + d * 0.05], [3.0, d * 0.62, 1.4], *p.vehicles.engine_jacket);
    if !h.far() { h.block([car, t + 1.75, z + d * 0.05], [2.2, d * 0.4, 0.5], *p.goods.coal); h.block([car + 1.2, t + 1.75, z + d * 0.26], [0.9, 0.9, 1.2], *p.modern.cladding_white); }
    // Before the glowing door the guide, and below it the wagon with the coke.
    let y = o.t * 0.28;
    h.block([0.0, 0.0, z + d * 0.5 + 0.9], [long, 1.4, 0.5], *p.modern.concrete);
    h.block([car, 0.5, z + d * 0.5 + 1.3], [2.0, 1.2, t * 0.96], shade(*p.iron.steelwork, 0.8));
    let wagon = (car - 2.8).max(2.7 - o.w * 0.5).min(o.w * 0.5);
    h.block([wagon, 0.4, z + d * 0.5 + o.d * 0.2], [5.4, 1.9, y], shade(*p.vehicles.wagon_steel, 0.8));
    h.block([wagon, 0.4 + y, z + d * 0.5 + o.d * 0.2], [4.8, 1.4, 0.35], if o.works { shade(*p.iron.glow, 0.95) } else { *p.goods.coal });
    if h.far() { return; }
    h.block([long * 0.3, 0.0, z - d * 0.5 - o.d * 0.07], [4.6, o.d * 0.12, t * 0.9], *p.vehicles.engine_jacket);
    for zz in [z + d * 0.5 + o.d * 0.13, z + d * 0.5 + o.d * 0.27] { h.block([0.0, 0.0, zz], [o.w * 0.96, 0.14, 0.16], *p.rail.rails); }
}

// ---------------------------------------------------------------- vessels

/// A tower with a landing to every few trays, a ladder behind bars, and pipes that go in and out
/// at every height.
fn column(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let r = o.w.min(o.d) * 0.27;
    let c = h.one(&[*p.vehicles.tank, *p.iron.oil_tank, *p.modern.cladding_white], 2);
    let c = if o.works { c } else { shade(*p.vehicles.wagon_steel, 1.1) };
    let steel = *p.iron.steelwork;
    let n = h.by(14, 10, 6);
    h.turned([0.0; 3], &[[r * 1.24, 0.0], [r * 1.1, o.t * 0.06], [r * 1.1, o.t * 0.44], [r * 0.86, o.t * 0.5], [r * 0.86, o.t * 0.94], [r * 0.6, o.t * 0.975], [0.0, o.t * 0.99]], n, c);
    if h.far() { return; }
    let floors = h.by(((o.t / 5.5) as usize).clamp(2, 7), ((o.t / 8.0) as usize).clamp(2, 4), 0);
    for i in 1..=floors {
        let y = o.t * (0.9 * i as f32 / floors as f32);
        let k = if y < o.t * 0.47 { r * 1.1 } else { r * 0.86 };
        // Each goes half round, now on this side and now on that.
        let from = if i % 2 == 0 { 0.3f32 } else { 3.0 };
        let m = h.by(6, 4, 3);
        let ring = |j: usize, q: f32, y: f32| { let s = spin(from + 3.6 * j as f32 / m as f32, q); [s[0], y, s[1]] };
        for j in 0..m { h.sheet(&[ring(j, k, y), ring(j + 1, k, y), ring(j + 1, k + 1.0, y), ring(j, k + 1.0, y)], shade(steel, 0.85), [0.0, 1.0, 0.0]); }
        let edge: Vec<P> = (0..=m).map(|j| ring(j, k + 0.98, y)).collect();
        h.railing(&edge, 1.0, 1.3, *p.vehicles.warning);
    }
    let q = spin(2.2, r * 1.1 + 0.4);
    h.bar([q[0], 0.0, q[1]], [q[0], o.t * 0.92, q[1]], h.by(0.3, 0.36, 0.4), shade(steel, 0.75));
    for (a, k0, k1, w) in [(5.4f32, 0.02f32, 0.97f32, 0.2f32), (4.6, 0.02, 0.62, 0.15), (0.9, 0.02, 0.36, 0.15)] {
        let s = spin(a, r * 1.1 + 0.42);
        let e = spin(a, r * 0.6);
        h.tube([s[0], o.t * k0, s[1]], [s[0], o.t * k1, s[1]], w, w, h.by(8, 6, 4), shade(c, 0.86), None);
        h.tube([s[0], o.t * k1, s[1]], [e[0], o.t * k1 + if k1 > 0.9 { o.t * 0.015 } else { 0.0 }, e[1]], w, w, h.by(8, 6, 4), shade(c, 0.86), None);
    }
    h.block([o.w * 0.3, 0.0, -o.d * 0.3], [o.w * 0.3, o.d * 0.3, 1.8], shade(c, 0.9));
}

/// Open to the sky above, on crossed legs below, and thinner at the waist.
fn cooling_tower(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let r = o.w.min(o.d) * 0.5;
    let conc = *p.modern.concrete;
    let n = h.by(28, 18, 10);
    let y0 = o.t * 0.075;
    let steps = h.by(9, 6, 4);
    // A curve that is a straight line turned about an axis it never meets.
    let k = |v: f32| { let u = (v - 0.74) / 0.74; 0.56 * (1.0 + 2.0 * u * u * if u < 0.0 { 1.0 } else { 0.55 }).sqrt() };
    let base = k(0.0);
    let shape: Vec<[f32; 2]> = (0..=steps).map(|i| { let v = i as f32 / steps as f32; [r * 0.97 * k(v) / base, y0 + (o.t - y0) * v] }).collect();
    h.turned([0.0; 3], &shape, n, conc);
    let rim = shape[steps][0];
    // Its lip, and the inside of the far wall, which one sees from above.
    h.turned([0.0, o.t, 0.0], &[[rim, -0.05], [rim * 1.03, 0.0], [rim * 1.03, o.t * 0.018], [rim * 0.95, o.t * 0.018]], n, shade(conc, 1.08));
    let low = if h.far() { o.t * 0.86 } else { o.t * 0.62 };
    for i in 0..n {
        let (a, b) = (TAU * i as f32 / n as f32, TAU * (i + 1) as f32 / n as f32);
        let m = (a + b) * 0.5;
        let q = |a: f32, k: f32, y: f32| { let s = spin(a, k); [s[0], y, s[1]] };
        let (hi, lo) = (shade(conc, 0.62), shade(conc, 0.34));
        h.shaded([q(a, rim * 0.95, o.t * 1.018), q(b, rim * 0.95, o.t * 1.018), q(b, rim * 0.86, low), q(a, rim * 0.86, low)], [hi, hi, lo, lo], [-m.cos(), 0.2, -m.sin()]);
    }
    h.disc([0.0, low, 0.0], rim * 0.87, n, [0.0, 1.0, 0.0], if o.works { shade(*p.smoke.steam, 0.9) } else { shade(conc, 0.3) });
    if h.far() { return; }
    for i in 0..n { let (a, b) = (TAU * i as f32 / n as f32, TAU * (i as f32 + 0.5) / n as f32); let c = TAU * (i as f32 - 0.5) / n as f32; let top = spin(a, r * 0.95); for e in [b, c] { let f = spin(e, r * 0.99); h.bar([f[0], 0.0, f[1]], [top[0], y0 + 0.2, top[1]], h.by(0.5, 0.6, 0.8), shade(conc, 1.05)); } }
    h.turned([0.0; 3], &[[r * 0.86, 0.0], [r * 0.86, y0]], n, shade(*p.modern.mullion, 0.7));
    h.turned([0.0; 3], &[[r * 1.02, 0.0], [r * 1.02, 0.7], [r * 0.98, 0.7]], n, shade(conc, 0.9));
    // Broad pale bands where it was poured.
    if h.near() { for i in 1..steps { let q = shape[i]; h.turned([0.0; 3], &[[q[0] + 0.05, q[1] - 0.18], [q[0] + 0.05, q[1] + 0.18]], n, shade(conc, 0.9)); } }
}

/// White and shut to the dust of the world. What it breathes takes up more room than those who
/// work in it: a floor of ducts on the roof, a bridge of pipes, and a glass end for the visitors.
fn clean_hall(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let (white, glass, dark) = (*p.modern.cladding_white, *p.modern.tower_glass, *p.modern.mullion);
    let hue = h.bright()[[1usize, 0, 2, 1][usize::from(h.turn) % 4]];
    let hue = if h.turn % 3 == 0 { *p.modern.cladding_blue } else { hue };
    let front = (o.d * 0.16).clamp(3.0, 12.0);
    let (d, z) = (o.d - front, -front * 0.5);
    let at = [0.0, 0.0, z];
    h.body(&Body::new(at, [o.w, d, o.t], white, white, dark).top(Top::Flat(0.6), *p.modern.shed_roof));
    // Its skin is of upright panels, and every eighth is coloured.
    for side in 0..4 {
        let l = if side % 2 == 0 { o.w } else { d };
        let (n, step) = share(l, h.by(3.0, 6.0, 20.0));
        if !h.far() { for i in 1..n { let m = -l * 0.5 + step * i as f32; h.plate(at, [o.w, d], side, [m - 0.07, m + 0.07], [0.3, o.t], 0.05, shade(white, 0.8)); } for i in 0..n { if (i * 5 + side * 3 + usize::from(h.turn)) % 8 == 0 { let m = -l * 0.5 + step * (i as f32 + 0.5); h.plate(at, [o.w, d], side, [m - step * 0.46, m + step * 0.46], [0.3, o.t - 0.2], 0.04, hue); } } }
        h.plate(at, [o.w, d], side, [-l * 0.5, l * 0.5], [0.0, 0.3], 0.06, dark);
        h.plate(at, [o.w, d], side, [-l * 0.5, l * 0.5], [o.t - 0.9, o.t - 0.3], 0.07, hue);
    }
    // Offices of glass along part of the front.
    let ow = (o.w * 0.46).max(8.0).min(o.w);
    let ox = -o.w * 0.5 + ow * 0.5 + if h.turn % 2 == 0 { 0.0 } else { o.w - ow };
    let floors = ((o.t * 0.86) / 3.6).floor().clamp(1.0, 4.0) as usize;
    let rows: Vec<Row> = (0..floors).map(|i| Row { y: 3.6 * i as f32 + 0.5, w: 2.9, h: 2.6, every: 3.0, kind: glazed(glass, 2, 1) }).collect();
    h.body(&Body::new([ox, 0.0, o.d * 0.5 - front * 0.5], [ow, front, 3.6 * floors as f32 + 0.4], white, white, dark).top(Top::Flat(0.5), *p.modern.green_roof).rows(&rows));
    h.block([ox, 3.0, o.d * 0.5 + 0.4], [6.0, 2.2, 0.25], hue);
    // On the roof a second storey of fans and ducts.
    if h.far() { h.block([0.0, o.t, z], [o.w * 0.7, d * 0.4, 2.6], shade(white, 0.9)); return; }
    let lines = ((d / 14.0) as usize).clamp(1, 4);
    for k in 0..lines {
        let zz = z + d * ((k as f32 + 0.5) / lines as f32 - 0.5);
        let (n, step) = share(o.w * 0.84, h.by(8.0, 13.0, 30.0));
        h.tube([-o.w * 0.42, o.t + 1.3, zz + 2.2], [o.w * 0.42, o.t + 1.3, zz + 2.2], 0.7, 0.7, h.by(10, 7, 5), *p.vehicles.tank, Some(*p.vehicles.tank));
        for i in 0..n { let x = -o.w * 0.42 + step * (i as f32 + 0.5); h.soft([x, o.t + 0.2, zz - 0.6], [step * 0.66, 3.4, 2.3], 0.16, shade(white, 0.94)); if h.near() { for q in [-0.2f32, 0.2] { h.disc([x + step * q, o.t + 2.53, zz - 0.6], step * 0.13, 9, [0.0, 1.0, 0.0], dark); } } h.block([x, o.t + 0.9, zz + 1.4], [0.8, 1.0, 0.7], *p.vehicles.tank); }
    }
    for i in 0..3 { let x = o.w * (0.3 - 0.05 * i as f32); h.tube([x, o.t, z - d * 0.4], [x, o.t + 5.5, z - d * 0.4], 0.5, 0.4, h.by(9, 6, 4), *p.vehicles.tank, Some(*p.smoke.soot)); }
    // Gas comes in clean bottles as tall as a house.
    let bx = if h.turn % 2 == 0 { o.w * 0.5 - 3.0 } else { -o.w * 0.5 + 3.0 };
    for i in 0..3 { let x = bx - bx.signum() * 3.6 * i as f32; if (x - ox).abs() < ow * 0.5 + 2.0 { continue; } h.tube([x, 0.6, o.d * 0.5 - front * 0.45], [x, (o.t * 0.8).min(9.0), o.d * 0.5 - front * 0.45], 1.2, 1.2, h.by(12, 8, 6), white, None); h.dome([x, (o.t * 0.8).min(9.0), o.d * 0.5 - front * 0.45], 1.2, 0.7, h.by(12, 8, 6), white); h.block([x, 0.0, o.d * 0.5 - front * 0.45], [2.6, 2.6, 0.7], *p.modern.concrete); }
}

/// Staves and hoops, and what stews in it. Later of steel, with a motor to stir it.
fn vat(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let r = o.w.min(o.d) * 0.48;
    let n = h.by(14, 10, 6);
    let t = o.t * 0.94;
    let brew = [*p.timber.waterwheel, *p.vehicles.liveries_late[1], *p.vehicles.engine_red, *p.walls.ochre, *p.vehicles.liveries_late[3], *p.goods.cloth, *p.timber.door, *p.vehicles.carriage][usize::from(h.turn)];
    let brew = [brew[0], brew[1], brew[2], crate::old::colour::settles::ICE];
    if o.year < 1900 {
        let c = h.one(&[*p.timber.boards, *p.timber.planks, *p.timber.logs], 1);
        h.turned([0.0; 3], &[[r, 0.0], [r * 0.93, t], [r * 0.87, t], [r * 0.87, t - 0.3]], n, c);
        h.disc([0.0, t - 0.28, 0.0], r * 0.88, n, [0.0, 1.0, 0.0], if o.works { brew } else { *p.smoke.soot });
        if h.far() { return; }
        let hoops: &[f32] = if t > 2.0 { &[0.14, 0.42, 0.72, 0.93] } else { &[0.25, 0.8] };
        for k in hoops { let q = r * (1.0 - 0.07 * k) + 0.05; h.turned([0.0; 3], &[[q, t * k - 0.07], [q, t * k + 0.07]], n, *p.iron.plate); }
        if h.near() { for i in 0..n { let a = TAU * (i as f32 + 0.5) / n as f32; let (f, g) = (spin(a, r * 1.005), spin(a, r * 0.935)); h.bar([f[0], 0.0, f[1]], [g[0], t, g[1]], 0.05, shade(c, 0.7)); } }
        // A pole to stir it with, and a step to reach it from.
        if t > 1.6 { h.block([r * 0.5, 0.0, r * 0.98], [1.3, 0.6, t * 0.5], *p.timber.planks); }
        h.bar([-r * 0.2, t - 0.6, 0.0], [r * 0.6, t + 1.2, r * 0.6], h.by(0.07, 0.12, 0.2), *p.timber.planks);
        return;
    }
    let c = if o.works { *p.vehicles.tank } else { shade(*p.vehicles.wagon_steel, 1.1) };
    h.turned([0.0; 3], &[[r, 0.0], [r, t], [r * 0.94, t], [r * 0.94, t - 0.4]], n, c);
    h.disc([0.0, t - 0.38, 0.0], r * 0.95, n, [0.0, 1.0, 0.0], if o.works { brew } else { *p.smoke.soot });
    if h.far() { return; }
    h.block([0.0, t + 0.02, 0.0], [r * 2.02, 0.7, 0.18], *p.iron.steelwork);
    h.block([0.0, t + 0.2, 0.0], [0.7, 0.7, 0.9], *p.modern.cladding_blue);
    h.railing(&[[-r, t + 0.2, 0.34], [r, t + 0.2, 0.34]], 0.9, 1.0, *p.vehicles.warning);
    for k in [0.3f32, 0.66] { h.turned([0.0; 3], &[[r + 0.05, t * k - 0.06], [r + 0.05, t * k + 0.06]], n, shade(c, 0.8)); }
    let s = spin(2.4, r + 0.25);
    h.bar([s[0], 0.0, s[1]], [s[0], t + 0.6, s[1]], h.by(0.3, 0.34, 0.4), *p.iron.steelwork);
}

/// A round bed of clinker with four arms that go about over it and let foul water fall.
fn stone_bed(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let r = o.w.min(o.d) * 0.48;
    let n = h.by(20, 13, 8);
    let wall = if o.year < 1925 { *p.brick.dark } else { *p.modern.concrete };
    h.turned([0.0; 3], &[[r, 0.0], [r, o.t], [r * 0.95, o.t], [r * 0.95, o.t - 0.25]], n, wall);
    h.disc([0.0, o.t - 0.24, 0.0], r * 0.955, n, [0.0, 1.0, 0.0], *p.ground.slag);
    h.drum([0.0, o.t - 0.3, 0.0], 0.42, 0.3, 1.2, h.by(9, 6, 4), *p.iron.plate, Some(*p.iron.plate));
    let a0 = f32::from(h.turn) * 0.2;
    for i in 0..4 { let q = spin(a0 + FRAC_PI_2 * i as f32, r * 0.9); let y = o.t + 0.15; h.tube([0.0, y, 0.0], [q[0], y, q[1]], h.by(0.1, 0.16, 0.24), h.by(0.08, 0.14, 0.24), h.by(7, 5, 4), *p.iron.steelwork, None); if !h.far() { h.bar([0.0, o.t + 0.95, 0.0], [q[0] * 0.6, y, q[1] * 0.6], h.by(0.04, 0.08, 0.2), *p.iron.plate); } }
}

/// Water that rests: a bank of earth round it, or a wall of stone, with a sluice and a plank.
fn pond(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let (x, z) = (o.w * 0.5, o.d * 0.5);
    let river = water(h);
    let stone = !matches!(o.wall, Ink::Mud | Ink::Concrete) || o.d < 4.0;
    // Where it carries a canal over a valley it is a trough and nothing else.
    let (rim, bank) = if stone { ((o.d * 0.09).clamp(0.3, 0.7), *p.stone.works) } else if o.wall == Ink::Concrete { (0.5, *p.modern.concrete) } else { ((o.d * 0.16).clamp(0.6, 2.4), *p.ground.furnace_bank) };
    let foot = if stone { 0.0 } else { rim * 0.7 };
    let ring = |a: f32, y: f32| [[-x + a, y, z - a], [x - a, y, z - a], [x - a, y, -z + a], [-x + a, y, -z + a]];
    let (out, top, inner, low) = (ring(0.0, 0.0), ring(foot, o.t), ring(foot + rim * 0.5, o.t), ring(foot + rim * 0.7, o.t * 0.66));
    for (i, n) in [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [-1.0, 0.0, 0.0]].into_iter().enumerate() {
        let j = (i + 1) % 4;
        let k = [1.0, 0.93, 0.86, 0.95][i];
        h.face(&[out[i], out[j], top[j], top[i]], shade(bank, k), [n[0], 0.3, n[2]]);
        h.face(&[top[i], top[j], inner[j], inner[i]], shade(bank, 1.08), [0.0, 1.0, 0.0]);
        h.face(&[inner[i], inner[j], low[j], low[i]], shade(bank, 0.75), [-n[0], 0.4, -n[2]]);
    }
    h.face(&ring(foot + rim * 0.68, o.t * 0.68), river, [0.0, 1.0, 0.0]);
    if h.far() || o.d < 4.0 { return; }
    h.block([x * 0.4, o.t * 0.5, z - foot - rim * 0.4 - 1.0], [0.9, 2.6, 0.12], *p.timber.planks);
    h.bars(&[[x * 0.4 - 0.4, o.t, z - foot - rim * 0.3], [x * 0.4 - 0.4, o.t + 1.3, z - foot - rim * 0.3], [x * 0.4 + 0.4, o.t + 1.3, z - foot - rim * 0.3], [x * 0.4 + 0.4, o.t, z - foot - rim * 0.3]], h.by(0.12, 0.18, 0.2), *p.timber.headframe);
    if h.near() { for i in 0..5 { let u = h.luck(10 + i); let s = if i % 2 == 0 { 1.0 } else { -1.0 }; h.turned([-x * 0.8 + x * 1.6 * u, o.t * 0.66, s * (z - foot - rim * 0.9)], &[[0.2, 0.0], [0.05, 0.7], [0.0, 0.75]], 5, [p.flora.reed[0], p.flora.reed[1], p.flora.reed[2], crate::old::colour::settles::FROST]); } }
}

/// Pipes on a row of portals: steam, gas, acid, each with its colour, and a loop where they grow in
/// the heat.
fn pipes(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let steel = *p.iron.steelwork;
    let (n, step) = share(o.w, h.by(6.0, 8.0, 12.0));
    let half = o.d * 0.42;
    let decks: &[f32] = if o.t > 5.0 { &[0.68, 0.94] } else { &[0.9] };
    for i in 0..=n {
        let x = -o.w * 0.5 * 0.985 + step * 0.985 * i as f32;
        for z in [-1.0f32, 1.0] { h.bar([x, 0.0, z * half], [x, o.t * 0.97, z * half], h.by(0.24, 0.3, 0.45), steel); if h.near() { h.block([x, 0.0, z * half], [0.6, 0.6, 0.3], *p.modern.concrete); } }
        for k in decks { h.bar([x, o.t * k - 0.3, -half * 1.1], [x, o.t * k - 0.3, half * 1.1], h.by(0.22, 0.28, 0.4), steel); }
        if h.near() && i < n && i % 2 == 0 { h.bar([x, 0.3, half], [x + step, o.t * decks[0] - 0.3, half], 0.12, steel); }
    }
    let cols = [*p.vehicles.tank, *p.vehicles.warning, *p.vehicles.liveries_late[1], shade(*p.vehicles.wagon_steel, 1.2), *p.vehicles.liveries_late[3], *p.vehicles.tank];
    let many = if h.far() { 2 } else { 3 };
    for (d, k) in decks.iter().enumerate() {
        for i in 0..many {
            let z = half * 1.6 * ((i as f32 + 0.5) / many as f32 - 0.5);
            let r = (o.d * [0.09, 0.055, 0.07][(i + d) % 3]).clamp(0.1, 0.42);
            let y = o.t * k - 0.18 + r;
            let c = cols[(i + d * 3 + usize::from(h.turn)) % 6];
            let loops = i == 0 && o.w > 14.0 && !h.far();
            if loops {
                let (a, b, up) = (-1.3f32, 1.3f32, 1.5f32);
                for (m, q) in [([-o.w * 0.5, y, z], [a, y, z]), ([a, y, z], [a, y + up, z]), ([a, y + up, z], [b, y + up, z]), ([b, y + up, z], [b, y, z]), ([b, y, z], [o.w * 0.5, y, z])] { h.tube(m, q, r, r, h.by(9, 6, 4), c, Some(shade(c, 0.8))); }
            } else { h.tube([-o.w * 0.5, y, z], [o.w * 0.5, y, z], r, r, h.by(9, 6, 4), c, Some(shade(c, 0.8))); }
        }
    }
}

// ---------------------------------------------------------------- the yard

/// A bridge on wheels over the stockyard, with a hook that goes to and fro on it.
fn gantry(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let c = [*p.vehicles.warning, *p.vehicles.digger, *p.iron.steelwork, *p.vehicles.driverless][usize::from(h.turn) % 4];
    let (x, z) = (o.w * 0.5, o.d * 0.42);
    let y = o.t * 0.84;
    let t = h.by(0.4, 0.46, 0.7);
    // The girder goes on a little past its legs, to reach what stands beside the track.
    let over = x + (x * 0.16).min(2.4);
    for s in [-1.0f32, 1.0] {
        for q in [-1.0f32, 1.0] { h.bar([s * x * 0.94, 0.5, q * z], [s * x * 0.8, y, q * z * 0.42], t, c); if !h.far() { h.block([s * x * 0.94, 0.0, q * z], [0.7, 1.8, 0.65], *p.iron.plate); } }
        h.bar([s * x * 0.93, 0.7, -z], [s * x * 0.93, 0.7, z], t, c);
        if !h.far() { h.bar([s * x * 0.87, y * 0.5, -z * 0.7], [s * x * 0.87, y * 0.5, z * 0.7], t * 0.7, c); h.block([s * x * 0.94, 0.0, 0.0], [0.2, o.d + 2.0, 0.14], *p.rail.rails); }
    }
    for q in [-1.0f32, 1.0] { h.girder([-over, y, q * z * 0.4], [over, y, q * z * 0.4], o.t * 0.11, 0.9, ((o.w / 2.4) as usize).max(4), h.by(0.2, 0.28, 0.45), c); }
    let tx = x * (0.15 * f32::from(h.turn) - 0.5);
    h.block([tx, y + o.t * 0.06, 0.0], [2.4, z * 1.2, 1.3], shade(c, 0.8));
    h.block([x * 0.62, y - 2.2, z * 0.4], [1.7, 1.6, 1.9], *p.modern.cladding_white);
    if h.far() { return; }
    h.plate([x * 0.62, y - 2.2, z * 0.4], [1.7, 1.6], FRONT, [-0.7, 0.7], [0.7, 1.6], 0.04, *p.vehicles.window);
    let low = o.t * 0.36;
    for a in [-0.3f32, 0.3] { h.bar([tx + a, y, 0.0], [tx + a * 0.5, low + 1.0, 0.0], h.by(0.06, 0.1, 0.2), *p.iron.plate); }
    h.block([tx, low + 0.7, 0.0], [0.7, 0.5, 0.6], *p.iron.plate);
    if o.works { match h.turn % 3 { 0 => for (yy, a) in [(0.0f32, -0.5f32), (0.0, 0.5), (0.5, 0.0)] { h.tube([tx - 2.4, low - 0.2 + yy, a], [tx + 2.4, low - 0.2 + yy, a], 0.27, 0.25, h.by(8, 6, 4), *p.timber.logs, Some(*p.timber.planks)); }, 1 => for i in 0..3 { h.block([tx, low - 0.1 + 0.28 * i as f32, 0.0], [5.0, 1.1, 0.24], *p.iron.plate); }, _ => h.block([tx, low - 1.2, 0.0], [2.4, 1.8, 1.7], *p.modern.concrete) } }
}

/// Goods in the open, each stacked as such things are.
fn stacks(h: &mut Hand, o: &Told) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let fits = |room: f32, unit: f32| ((room / unit).floor().max(1.0) as usize, room / (room / unit).floor().max(1.0));
    match o.wall {
        // Planks laid crosswise, so that the wind can dry them, under a lid of boards.
        Ink::Timber | Ink::DarkTimber => {
            let logs = o.wall == Ink::DarkTimber || k % 4 == 3;
            if logs {
                let r = 0.26;
                let (n, step) = fits(o.d * 0.94, r * 2.05);
                let rows = ((o.t / (r * 1.75)) as usize).clamp(1, 6);
                let (piles, each) = fits(o.w, 5.4);
                for m in 0..piles { let x = -o.w * 0.5 + each * (m as f32 + 0.5); for row in 0..rows.min(n) { for i in 0..(n - row).min(h.by(20, 9, 4)) { let z = -o.d * 0.47 + step * (i as f32 + 0.5 + 0.5 * row as f32); let l = each * (0.42 + 0.05 * h.luck((row * 20 + i) as i32)); h.tube([x - l, r + row as f32 * r * 1.75, z], [x + l, r + row as f32 * r * 1.75, z], r, r * 0.93, h.by(7, 5, 4), shade(*p.timber.logs, 0.94 + 0.12 * h.luck((row * 9 + i) as i32 + 50)), Some(*p.timber.planks)); } } }
                return;
            }
            let (nx, w) = fits(o.w, 4.2);
            let (nz, d) = fits(o.d, 2.2);
            for a in 0..nx { for b in 0..nz {
                let (x, z) = (-o.w * 0.5 + w * (a as f32 + 0.5), -o.d * 0.5 + d * (b as f32 + 0.5));
                let high = o.t * (0.6 + 0.4 * h.luck((a * 8 + b) as i32));
                let layers = h.by(((high / 0.24) as usize).clamp(2, 8), 3, 1);
                let each = high / layers as f32;
                let c = shade(*p.timber.planks, 0.94 + 0.1 * h.luck((a * 8 + b) as i32 + 30));
                for l in 0..layers { h.block([x, each * l as f32, z], [w * 0.86, d * 0.78, each * 0.72], if l % 2 == 0 { c } else { shade(c, 0.95) }); if h.near() { for q in [-0.34f32, 0.0, 0.34] { h.block([x + w * q, each * (l as f32 + 0.72), z], [0.1, d * 0.8, each * 0.28], *p.timber.boards); } } }
            } }
        }
        // Rails, pigs and plates.
        Ink::Iron | Ink::Steel | Ink::Tin | Ink::Rust => {
            let c = if o.wall == Ink::Rust { *p.vehicles.wagon_steel } else { *p.iron.plate };
            let (nx, w) = fits(o.w, 3.4);
            let (nz, d) = fits(o.d, 2.4);
            for a in 0..nx { for b in 0..nz {
                let n = (a * 8 + b) as i32;
                let (x, z) = (-o.w * 0.5 + w * (a as f32 + 0.5), -o.d * 0.5 + d * (b as f32 + 0.5));
                let high = o.t * (0.5 + 0.4 * h.luck(n));
                match (n as usize + k) % 3 {
                    0 => { let r = (d * 0.2).min(high * 0.55); let m = h.by(3, 2, 1); for i in 0..m { let q = x + w * 0.8 * ((i as f32 + 0.5) / m as f32 - 0.5); h.tube([q - w * 0.36 / m as f32, r, z], [q + w * 0.36 / m as f32, r, z], r, r, h.by(12, 8, 6), shade(c, 1.4), Some(shade(c, 1.1))); } }
                    1 => { let l = h.by(4, 2, 1); for i in 0..l { h.block([x, high / l as f32 * i as f32, z], if i % 2 == 0 { [w * 0.86, d * 0.6, high / l as f32 * 0.86] } else { [w * 0.6, d * 0.8, high / l as f32 * 0.86] }, shade(c, 1.0 + 0.12 * (i % 2) as f32)); } }
                    _ => { let m = h.by(6, 3, 1); for i in 0..m { for j in 0..m - i.min(m - 1) { h.block([x, 0.2 * i as f32 * h.by(1.0, 2.0, 4.0), z + d * 0.8 * ((j as f32 + 0.5 + 0.5 * i as f32) / m as f32 - 0.5)], [w * 0.92, d * 0.66 / m as f32, 0.16 * h.by(1.0, 2.0, 4.0)], shade(c, 1.15)); } } }
                }
            } }
        }
        Ink::RedBrick | Ink::DarkBrick | Ink::YellowBrick | Ink::Concrete | Ink::GreyStone | Ink::PaleStone => {
            let c = match o.wall { Ink::RedBrick => *p.goods.bricks, ink => brick(h, ink) };
            let (nx, w) = fits(o.w, 1.9);
            let (nz, d) = fits(o.d, 1.6);
            for a in 0..nx { for b in 0..nz {
                let n = (a * 8 + b) as i32;
                if h.luck(n) < 0.14 { continue; }
                let high = o.t * if h.luck(n + 40) < 0.3 { 0.55 } else { 0.9 };
                let (x, z) = (-o.w * 0.5 + w * (a as f32 + 0.5), -o.d * 0.5 + d * (b as f32 + 0.5));
                let c = shade(c, 0.92 + 0.14 * h.luck(n + 80));
                h.block([x, 0.0, z], [w * 0.8, d * 0.78, high], c);
                if h.near() { let l = (high / 0.3) as usize; for i in 1..l { h.block([x, high * i as f32 / l as f32 - 0.02, z], [w * 0.8 + 0.04, d * 0.78 + 0.04, 0.04], shade(c, 0.72)); } }
            } }
        }
        // Crates of boards on edge, now one and now two on each other.
        Ink::Paint2 => {
            let (nx, w) = fits(o.w, 1.25);
            let (nz, d) = fits(o.d, 1.15);
            for a in 0..nx.min(h.by(20, 10, 4)) { for b in 0..nz.min(h.by(12, 6, 3)) {
                let n = (a * 20 + b) as i32;
                if h.luck(n) < 0.1 { continue; }
                let (x, z) = (-o.w * 0.5 + w * (a as f32 + 0.5), -o.d * 0.5 + d * (b as f32 + 0.5));
                let up = if h.luck(n + 9) < 0.35 { 1 } else { (o.t / 0.9).round().clamp(1.0, 3.0) as usize };
                for i in 0..up {
                    // Of wood, until crates are pressed out of something with a colour.
                    let c = shade(if o.year < 1960 || h.luck(n * 3 + i as i32) < 0.8 { *p.timber.planks } else { *p.vehicles.liveries_late[1] }, 0.9 + 0.16 * h.luck(n + 77 + i as i32));
                    let (at, s) = ([x + 0.08 * (h.luck(n + 5) - 0.5), 0.9 * i as f32, z], [w * 0.84, d * 0.84, 0.86]);
                    h.block(at, s, c);
                    if h.near() { for e in [-1.0f32, 1.0] { h.block([at[0] + e * s[0] * 0.42, at[1] - 0.004, at[2]], [s[0] * 0.13, s[1] + 0.05, s[2] + 0.02], shade(c, 0.8)); } h.block([at[0], at[1] + 0.36, at[2]], [s[0] + 0.05, s[1] + 0.05, 0.13], shade(c, 0.8)); }
                }
            } }
        }
        // Bales and sacks under a cloth, and barrels for the rest.
        Ink::Limewash | Ink::Plaster | Ink::Straw => {
            let (nx, w) = fits(o.w, 1.7);
            let (nz, d) = fits(o.d, 1.3);
            let up = ((o.t / 0.8).round() as usize).clamp(1, 3);
            for a in 0..nx { for b in 0..nz { let n = (a * 8 + b) as i32; let high = if h.luck(n) < 0.35 { up.max(2) - 1 } else { up }; let (x, z) = (-o.w * 0.5 + w * (a as f32 + 0.5), -o.d * 0.5 + d * (b as f32 + 0.5)); for i in 0..high { h.soft([x, 0.78 * i as f32, z], [w * 0.9, d * 0.88, 0.76], 0.12, shade(*p.goods.bales, 0.94 + 0.08 * h.luck(n * 3 + i as i32))); if h.near() { for q in [-0.25f32, 0.25] { h.block([x + w * q, 0.78 * i as f32 - 0.005, z], [0.06, d * 0.9, 0.775], *p.timber.logs); } } } } }
        }
        _ => {
            let r = 0.32;
            let (nx, w) = fits(o.w, 0.86);
            let (nz, d) = fits(o.d, 0.86);
            let up = if o.t > 1.5 { 2 } else { 1 };
            // A cooper's barrel is of wood. The painted drum of steel came with the oil.
            let c = if o.year < 1910 { h.one(&[*p.timber.boards, shade(*p.timber.boards, 0.88), shade(*p.timber.boards, 1.1)], 1) } else { h.one(&[*p.vehicles.liveries_late[1], *p.vehicles.liveries_late[0], *p.vehicles.engine], 1) };
            for a in 0..nx.min(h.by(24, 12, 5)) { for b in 0..nz.min(h.by(12, 8, 3)) { let n = (a * 20 + b) as i32; if h.luck(n) < 0.08 { continue; } let (x, z) = (-o.w * 0.5 + w * (a as f32 + 0.5), -o.d * 0.5 + d * (b as f32 + 0.5)); let high = if h.luck(n + 9) < 0.4 { 1 } else { up }; for i in 0..high { let y = 0.94 * i as f32; let s = h.by(9, 6, 4); h.turned([x, y, z], &[[r * 0.84, 0.0], [r * 1.04, 0.44], [r * 0.84, 0.9]], s, shade(c, 0.92 + 0.14 * h.luck(n + 77))); h.disc([x, y + 0.905, z], r * 0.84, s, [0.0, 1.0, 0.0], shade(c, 1.2)); if h.near() { for q in [0.2f32, 0.68] { h.turned([x, y, z], &[[r * 0.99, q], [r * 0.99, q + 0.06]], s, *p.iron.plate); } } } } }
        }
    }
}
