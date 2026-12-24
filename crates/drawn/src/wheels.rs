//! What goes on a road or on the rails of a street, as far as the earlier version had not drawn it:
//! carts and coaches with their horses, vans, buses and trams of every age, aeroplanes, and the
//! machines of the harvest, which had been blocks on wheels.
//!
//! All are built with the nose to +x. The horses are the drawn ones.

use crate::afield;
use crate::folk;
use crate::hand::*;
use crate::living;
use crate::old::Rgba;
use crate::old::colour::{pick, shade};
use base::key_of;
use kit::{AnimalState, Detail, Load, Mesh, PersonState, Vehicle, VehicleWhat};
use std::f32::consts::{FRAC_PI_2, PI};

pub(crate) fn make(v: &Vehicle, turn: u8, detail: Detail) -> Option<Mesh> {
    use VehicleWhat::*;
    let mut h = Hand::new(turn, detail);
    // Horses are put to it afterwards: where each stands, before the middle and to the side.
    let mut team: Vec<[f32; 2]> = Vec::new();
    match v.what {
        PackHorse => { pack(&mut h, v); team.push([0.0, 0.0]); }
        Cart => { cart(&mut h, v); team.push([1.5, 0.0]); }
        Wagon => { wagon(&mut h, v); team.extend([[2.9, -0.5], [2.9, 0.5]]); }
        Coach => { coach(&mut h, v); team.extend([[2.7, -0.5], [2.7, 0.5]]); if turn % 2 == 0 { team.extend([[5.1, -0.5], [5.1, 0.5]]); } }
        Cab => { cab(&mut h, v); team.push([1.8, 0.0]); }
        Plough => { plough(&mut h, v); team.extend([[1.7, -0.45], [1.7, 0.45]]); }
        OxPlough => { plough(&mut h, v); afield::yokes(&mut h, v); team.extend([[1.7, -0.48], [1.7, 0.48], [4.5, -0.48], [4.5, 0.48]]); }
        Drill => { afield::drill(&mut h, v); team.push([2.0, 0.0]); }
        HarvestWagon => { wagon(&mut h, &Vehicle { load: Load::Empty, ..v.clone() }); if v.load != Load::Empty { afield::harvest_load(&mut h, v); } team.extend([[2.9, -0.5], [2.9, 0.5]]); }
        Thresher => afield::thresher(&mut h, v),
        Sprayer => afield::sprayer(&mut h, v),
        Tram if v.decade < 189 => { horse_tram(&mut h, v); team.push([4.9, 0.0]); }
        Tram => tram(&mut h, v.decade),
        Bus => bus(&mut h, v.decade),
        Van => van(&mut h, v.decade),
        Aeroplane => plane(&mut h, v.decade),
        PortableEngine => portable(&mut h, v),
        Reaper => { reaper(&mut h, v); team.extend([[2.5, -0.5], [2.5, 0.5]]); }
        Combine => combine(&mut h, v.decade),
        Tractor if v.decade >= 203 => driverless(&mut h),
        _ => return None,
    }
    let mut out = h.gone()?;
    for (n, [x, z]) in team.into_iter().enumerate() {
        let Some(horse) = living::beast(key_of(if v.what == OxPlough { "oxen" } else { "horses" }), false, AnimalState::Walking, (turn + n as u8) % 8, detail) else { continue };
        let first = out.points.len() as u32;
        // Its nose looks to -z in the kit.
        out.points.extend(horse.points.iter().map(|p| [p[0] + z, p[1], p[2] - x]));
        out.faces.extend(&horse.faces);
        out.dyes.extend(&horse.dyes);
        out.corners.extend(horse.corners.iter().map(|c| c + first));
    }
    // About its middle, because that is where it is put.
    crate::taken::to_the_middle(&mut out);
    Some(out)
}

fn driver(h: &mut Hand, at: P, decade: u8, n: u8) {
    if h.far() { return; }
    let dress = match decade { ..182 => 0, 182..192 => 1, 192..196 => 2, _ => 3 };
    // Sitting: the bench hides what is below his knees.
    h.within([at[0], at[1] - 0.62, at[2]], FRAC_PI_2, |h| folk::rider(h, dress, n));
}

// ---------------------------------------------------------------- drawn by horses

/// What lies on a cart: `x` from where to where, on a floor so high.
fn load(h: &mut Hand, load: Load, x0: f32, x1: f32, y: f32, wide: f32, high: f32) {
    let p = h.pal;
    let (mid, run) = ((x0 + x1) * 0.5, x1 - x0);
    match load {
        Load::Empty => {}
        Load::Coal | Load::Ore | Load::Stone => {
            let c = [*p.goods.coal, *p.ground.spoil_ironstone, *p.stone.limestone][match load { Load::Coal => 0, Load::Ore => 1, _ => 2 }];
            let ring = |k: f32, y: f32| [[mid - run * 0.5 * k, y, wide * 0.5 * k], [mid + run * 0.5 * k, y, wide * 0.5 * k], [mid + run * 0.5 * k, y, -wide * 0.5 * k], [mid - run * 0.5 * k, y, -wide * 0.5 * k]];
            let (lo, hi) = (ring(1.0, y + high * 0.4), ring(0.45, y + high));
            for (i, n) in [[0.0, 1.0, 1.0], [1.0, 1.0, 0.0], [0.0, 1.0, -1.0], [-1.0, 1.0, 0.0]].into_iter().enumerate() { let j = (i + 1) % 4; h.face(&[lo[i], lo[j], hi[j], hi[i]], shade(c, [1.0, 0.92, 0.85, 0.95][i]), n); }
            h.face(&hi, shade(c, 1.08), [0.0, 1.0, 0.0]);
        }
        Load::Timber => for (yy, z) in [(0.18f32, -0.3f32), (0.18, 0.0), (0.18, 0.3), (0.46, -0.15), (0.46, 0.15)] { h.tube([x0 - 0.5, y + yy, wide * z], [x1 + 0.3, y + yy, wide * z], 0.16, 0.15, h.by(7, 5, 4), *p.timber.logs, Some(*p.timber.planks)); },
        Load::Barrels | Load::Liquid => { let n = ((run / 0.75) as usize).max(1); for i in 0..n { let x = x0 + run * (i as f32 + 0.5) / n as f32; for z in [-0.25f32, 0.25] { h.turned([x, y, wide * z], &[[0.24, 0.0], [0.31, 0.38], [0.24, 0.78]], h.by(9, 6, 4), *p.timber.boards); h.disc([x, y + 0.79, wide * z], 0.24, h.by(9, 6, 4), [0.0, 1.0, 0.0], *p.timber.planks); } } }
        Load::Animals => { let n = ((run / 0.9) as usize).clamp(1, 4); for i in 0..n { let x = x0 + run * (i as f32 + 0.5) / n as f32; h.within([x, y, if i % 2 == 0 { wide * 0.18 } else { -wide * 0.18 }], 0.0, |h| { h.soft([0.0, 0.3, 0.0], [0.8, 0.4, 0.42], 0.14, *p.goods.cloth); h.soft([0.46, 0.5, 0.0], [0.24, 0.2, 0.24], 0.05, *p.smoke.soot); for (a, b) in [(-0.28f32, -0.13f32), (0.28, -0.13), (0.28, 0.13), (-0.28, 0.13)] { h.bar([a, 0.0, b], [a, 0.34, b], 0.08, *p.smoke.soot); } }); } }
        _ => {
            let c = match load { Load::Sacks => *p.goods.bales, Load::Crates | Load::Cars | Load::Containers => *p.timber.planks, _ => *p.timber.boards };
            let n = ((run / 0.62) as usize).max(1);
            for i in 0..n { let x = x0 + run * (i as f32 + 0.5) / n as f32; for (z, yy) in [(-0.26f32, 0.0f32), (0.26, 0.0), (0.0, 0.42)] { if yy > 0.0 && (i % 3 == 2 || high < 0.7) { continue; } h.soft([x, y + yy, wide * z], [run / n as f32 * 0.92, wide * 0.44, 0.42], if load == Load::Sacks { 0.16 } else { 0.03 }, shade(c, 0.94 + 0.04 * ((i + usize::from(yy > 0.0)) % 3) as f32)); } }
        }
    }
}

fn pack(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    h.block([-0.05, 1.42, 0.0], [0.8, 0.5, 0.1], *p.vehicles.liveries[2]);
    let c = match v.load { Load::Coal => *p.goods.coal, Load::Ore => *p.ground.spoil_ironstone, Load::Sacks => *p.goods.bales, Load::Empty => return, _ => *p.thatch.farmhouse };
    for z in [-1.0f32, 1.0] { h.soft([-0.05, 0.92, z * 0.46], [0.74, 0.36, 0.56], 0.14, c); if h.near() { h.bar([-0.05, 1.5, 0.0], [-0.05, 1.3, z * 0.64], 0.05, *p.rail.rope); } }
}

fn shafts(h: &mut Hand, x0: f32, x1: f32, y: f32, wide: f32) { for z in [-1.0f32, 1.0] { h.bar([x0, y, z * wide], [x1, y + 0.08, z * wide * 0.86], h.by(0.08, 0.12, 0.2), *h.pal.timber.planks); } }

/// Two high wheels and a box: for five thousand years nothing better was found.
fn cart(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let paint = [*p.vehicles.cart_wood, *p.vehicles.liveries[1], *p.timber.boards, *p.vehicles.engine_red][k % 4];
    let r = 0.68;
    for z in [-1.0f32, 1.0] { h.spoked([-1.2, r, z * 0.84], r, 0.09, 6, *p.vehicles.cart_wheels, [*p.vehicles.engine_red, *p.vehicles.cart_wheels, *p.vehicles.engine_brass, *p.vehicles.liveries[0]][k % 4]); }
    h.bar([-1.2, r, -0.84], [-1.2, r, 0.84], 0.1, *p.iron.plate);
    shafts(h, -0.2, 2.2, 0.98, 0.42);
    let (x0, x1) = (-2.35f32, 0.0f32);
    h.block([(x0 + x1) * 0.5, 0.86, 0.0], [x1 - x0, 1.44, 0.1], *p.timber.planks);
    let side = if v.load == Load::Timber { 0.16 } else { 0.46 };
    for z in [-1.0f32, 1.0] { h.sheet(&[[x0, 0.94, z * 0.7], [x1, 0.94, z * 0.7], [x1 + 0.06, 0.94 + side, z * 0.84], [x0 - 0.06, 0.94 + side, z * 0.84]], paint, [0.0, 0.0, z]); }
    for x in [x0, x1] { h.block([x, 0.94, 0.0], [0.07, 1.42, side], shade(paint, 0.92)); }
    load(h, v.load, x0 + 0.1, x1 - 0.1, 0.96, 1.34, 0.86);
    let dress = if v.decade < 182 { 0 } else { 1 };
    if h.near() { folk::figure(h, [1.5, 0.0, 0.95], FRAC_PI_2, dress, PersonState::Walking, (h.turn * 2) % 8); }
}

fn wagon(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let paint = [*p.vehicles.liveries[1], *p.vehicles.engine_red, *p.vehicles.liveries[0], *p.vehicles.cart_wood][k % 4];
    let red = [*p.vehicles.engine_red, *p.vehicles.engine_brass, *p.vehicles.engine_red, *p.vehicles.cart_wheels][k % 4];
    for (x, r) in [(0.7f32, 0.5f32), (-2.4, 0.72)] { for z in [-1.0f32, 1.0] { h.spoked([x, r, z * 0.92], r, 0.1, 6, *p.vehicles.cart_wheels, red); } h.bar([x, r, -0.92], [x, r, 0.92], 0.11, *p.iron.plate); }
    h.bar([0.9, 0.62, 0.0], [4.0, 0.92, 0.0], h.by(0.1, 0.14, 0.2), *p.timber.planks);
    let (x0, x1) = (-3.4f32, 1.2f32);
    h.block([(x0 + x1) * 0.5, 0.98, 0.0], [x1 - x0, 1.66, 0.12], *p.timber.planks);
    for z in [-1.0f32, 1.0] { h.sheet(&[[x0, 1.08, z * 0.82], [x1, 1.08, z * 0.82], [x1 + 0.2, 1.62, z * 1.0], [x0 - 0.2, 1.62, z * 1.0]], paint, [0.0, 0.0, z]); if h.near() { for i in 0..5 { let x = x0 + 0.4 + 0.95 * i as f32; h.bar([x, 1.08, z * 0.87], [x, 1.62, z * 1.05], 0.05, shade(paint, 1.3)); } } }
    for (x, s) in [(x0, -1.0f32), (x1, 1.0)] { h.sheet(&[[x, 1.08, -0.82], [x, 1.08, 0.82], [x + s * 0.2, 1.62, 1.0], [x + s * 0.2, 1.62, -1.0]], shade(paint, 0.92), [s, 0.0, 0.0]); }
    let covered = v.load != Load::Empty && h.turn % 2 == 1 && !matches!(v.load, Load::Timber | Load::Stone | Load::Coal | Load::Ore);
    if covered {
        // Canvas on hoops.
        let n = h.by(8, 5, 3);
        let at = |i: usize| { let a = PI * i as f32 / n as f32; [a.cos() * 0.98, 1.55 + a.sin() * 1.15] };
        let c = *p.vehicles.cart_canvas;
        for i in 0..n { let (a, b) = (at(i), at(i + 1)); h.sheet(&[[x0 - 0.3, a[1], a[0]], [x1 + 0.3, a[1], a[0]], [x1 + 0.3, b[1], b[0]], [x0 - 0.3, b[1], b[0]]], shade(c, if i % 2 == 0 { 1.0 } else { 0.97 }), [0.0, a[1] + b[1] - 3.0, a[0] + b[0]]); }
        if h.near() { for j in 0..4 { let x = x0 - 0.1 + 1.6 * j as f32; for i in 0..n { let (a, b) = (at(i), at(i + 1)); h.bar([x, a[1] + 0.02, a[0] * 1.02], [x, b[1] + 0.02, b[0] * 1.02], 0.05, shade(c, 0.86)); } } }
    } else { load(h, v.load, x0 + 0.1, x1 - 0.1, 1.1, 1.6, 0.95); }
    h.block([1.35, 1.5, 0.0], [0.4, 1.5, 0.1], *p.timber.boards);
    driver(h, [1.35, 1.6, 0.0], v.decade, (h.turn * 2) % 8);
}

/// The mail: four horses, six inside and eight on the roof.
fn coach(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let (body, trim) = ([*p.vehicles.carriage, *p.vehicles.liveries[1], *p.vehicles.liveries[0], *p.vehicles.engine_black][k % 4], *p.vehicles.engine_brass);
    let red = *p.vehicles.engine_red;
    for (x, r) in [(0.5f32, 0.5f32), (-1.9, 0.66)] { for z in [-1.0f32, 1.0] { h.spoked([x, r, z * 0.86], r, 0.09, 6, *p.vehicles.cart_wheels, red); } h.bar([x, r, -0.86], [x, r, 0.86], 0.1, red); }
    h.bar([-2.4, 0.72, 0.0], [1.0, 0.66, 0.0], 0.14, red);
    h.bar([0.7, 0.66, 0.0], [if h.turn % 2 == 0 { 6.0 } else { 3.6 }, 0.92, 0.0], h.by(0.09, 0.13, 0.2), *p.timber.planks);
    // Its body is cut like a boat.
    let line = [[-1.75f32, 0.95f32], [0.05, 0.95], [0.4, 1.35], [0.35, 2.3], [-2.05, 2.3], [-2.1, 1.35]];
    h.cut(&line, -0.74, 0.74, body, *p.vehicles.engine_black);
    for z in [-1.0f32, 1.0] {
        let zz = z * 0.765;
        for (a, b) in [(-1.86f32, -1.36f32), (-1.14, -0.56), (-0.34, 0.18)] { h.face(&[[a, 1.6, zz], [b, 1.6, zz], [b, 2.12, zz], [a, 2.12, zz]], *p.vehicles.window, [0.0, 0.0, z]); }
        if h.near() { h.face(&[[-1.16, 1.02, zz], [-1.12, 1.02, zz], [-1.12, 2.2, zz], [-1.16, 2.2, zz]], trim, [0.0, 0.0, z]); h.face(&[[-0.58, 1.02, zz], [-0.54, 1.02, zz], [-0.54, 2.2, zz], [-0.58, 2.2, zz]], trim, [0.0, 0.0, z]); h.disc([-0.85, 1.34, z * 0.77], 0.15, 8, [0.0, 0.0, z], trim); }
    }
    h.block([0.55, 1.4, 0.0], [0.5, 1.2, 0.5], body);
    h.block([-2.3, 1.2, 0.0], [0.55, 1.2, 0.8], *p.vehicles.engine_black);
    driver(h, [0.6, 1.98, 0.25], v.decade, 0);
    if h.far() { return; }
    for (i, x) in [-0.4f32, -1.1, -1.7].into_iter().enumerate() { h.soft([x, 2.34, if i % 2 == 0 { 0.26 } else { -0.24 }], [0.62, 0.5, 0.34], 0.08, [*p.vehicles.horse, *p.timber.door, *p.vehicles.tarpaulin][i]); }
    if h.near() { h.railing(&[[0.2, 2.32, -0.68], [-1.95, 2.32, -0.68], [-1.95, 2.32, 0.68], [0.2, 2.32, 0.68]], 0.2, 0.7, trim); driver(h, [-2.2, 2.3, 0.0], v.decade, 2); }
    for z in [-1.0f32, 1.0] { h.block([0.35, 1.7, z * 0.84], [0.14, 0.14, 0.24], *p.glass.lighthouse_lamp); }
}

/// Two wheels, two seats, and the driver behind and above.
fn cab(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let (body, line) = (*p.vehicles.engine_black, [*p.vehicles.engine_brass, *p.vehicles.engine_red, *p.vehicles.liveries[0]][k % 3]);
    let r = 0.72;
    for z in [-1.0f32, 1.0] { h.spoked([-0.7, r, z * 0.8], r, 0.08, 7, body, line); }
    h.bar([-0.7, r, -0.8], [-0.7, r, 0.8], 0.09, *p.iron.plate);
    shafts(h, 0.1, 2.5, 0.95, 0.42);
    let shape = [[-1.25f32, 0.75f32], [0.35, 0.62], [0.42, 1.0], [-0.1, 1.15], [0.0, 2.15], [-1.2, 2.15]];
    h.cut(&shape, -0.62, 0.62, body, body);
    for z in [-1.0f32, 1.0] { h.face(&[[-0.85, 1.4, z * 0.64], [-0.25, 1.4, z * 0.64], [-0.25, 1.95, z * 0.64], [-0.85, 1.95, z * 0.64]], *p.vehicles.window, [0.0, 0.0, z]); if h.near() { h.block([-0.02, 1.55, z * 0.7], [0.12, 0.12, 0.22], *p.glass.lighthouse_lamp); } }
    h.block([-1.35, 1.75, 0.0], [0.4, 0.6, 0.12], *p.timber.door);
    h.bar([-1.25, 0.9, 0.0], [-1.4, 1.8, 0.0], 0.07, *p.iron.plate);
    driver(h, [-1.35, 1.95, 0.0], v.decade, 0);
}

fn plough(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let wood = *p.vehicles.cart_wood;
    let iron = *p.iron.steelwork;
    let late = v.decade >= 185;
    let c = if late { *p.vehicles.engine_red } else { wood };
    h.bar([0.6, 0.52, 0.0], [-1.1, 0.42, 0.0], h.by(0.12, 0.16, 0.2), c);
    for z in [-0.26f32, 0.26] { h.bar([-1.0, 0.3, z * 0.2], [-2.35, 0.98, z], h.by(0.07, 0.11, 0.2), c); }
    h.bar([-1.75, 0.68, -0.18], [-1.75, 0.68, 0.18], 0.05, c);
    // Share, mouldboard and coulter.
    h.sheet(&[[-0.35, 0.02, 0.0], [-1.0, 0.02, 0.3], [-1.15, 0.42, 0.36], [-0.75, 0.42, 0.03]], iron, [0.3, 0.2, 1.0]);
    h.bar([-0.2, 0.5, 0.0], [-0.12, 0.02, 0.0], 0.06, iron);
    if !h.far() { h.wheel([0.35, 0.22, -0.2], 0.22, 0.06, iron, iron); h.bar([0.35, 0.22, -0.2], [0.35, 0.5, 0.0], 0.05, iron); for z in [-0.45f32, 0.45] { h.bar([0.6, 0.52, 0.0], [1.4, 0.8, z], 0.05, *p.rail.rope); } h.bar([0.62, 0.5, -0.5], [0.62, 0.5, 0.5], 0.07, wood); }
    // The slice he has turned.
    h.cut(&[[-3.2, 0.0], [-0.9, 0.0], [-1.0, 0.16], [-3.2, 0.16]], 0.34, 0.7, *p.ground.garden_bed, shade(*p.ground.garden_bed, 1.15));
    let dress = if v.decade < 182 { 0 } else if v.decade < 192 { 1 } else { 2 };
    folk::figure(h, [-2.65, 0.0, 0.0], FRAC_PI_2, dress, PersonState::Walking, (h.turn * 2) % 8);
}

// ---------------------------------------------------------------- trams

/// Windows in a row along both sides of a body, and what stands between them.
#[allow(clippy::too_many_arguments)]
fn side_windows(h: &mut Hand, at: P, size: [f32; 2], y: [f32; 2], many: usize, bar: f32) {
    let glass = *h.pal.vehicles.window;
    let long = size[0] - 0.5;
    for side in [FRONT, BACK] {
        if h.far() { h.plate(at, size, side, [-long * 0.5, long * 0.5], y, 0.04, glass); continue; }
        let step = long / many as f32;
        for i in 0..many { let m = -long * 0.5 + step * (i as f32 + 0.5); h.plate(at, size, side, [m - step * 0.5 + bar, m + step * 0.5 - bar], y, 0.03, glass); }
    }
}

fn horse_tram(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let hue = [*p.vehicles.liveries[2], *p.vehicles.liveries[0], *p.vehicles.liveries[1], *p.vehicles.liveries_late[2]][usize::from(h.turn) % 4];
    let pale = *p.vehicles.livery_pale;
    for x in [-1.1f32, 1.1] { for z in [-1.0f32, 1.0] { h.wheel([x, 0.38, z * 0.78], 0.38, 0.12, *p.iron.plate, *p.iron.steelwork); } }
    h.block([0.0, 0.62, 0.0], [6.6, 1.9, 0.14], *p.vehicles.engine_black);
    let at = [0.0, 0.76, 0.0];
    h.block(at, [4.4, 1.9, 0.85], hue);
    h.block([0.0, 1.61, 0.0], [4.4, 1.9, 1.15], pale);
    side_windows(h, at, [4.4, 1.9], [0.95, 1.85], 6, 0.07);
    for s in [-1.0f32, 1.0] { h.plate(at, [4.4, 1.9], if s > 0.0 { RIGHT } else { LEFT }, [-0.4, 0.4], [0.05, 1.8], 0.03, shade(*p.timber.door, 1.1)); h.sheet(&[[s * 3.25, 0.76, -0.9], [s * 3.25, 0.76, 0.9], [s * 3.25, 1.65, 0.9], [s * 3.25, 1.65, -0.9]], hue, [s, 0.0, 0.0]); for z in [-0.88f32, 0.88] { h.bar([s * 3.2, 0.76, z], [s * 3.2, 2.9, z], h.by(0.07, 0.12, 0.2), pale); } }
    h.block([0.0, 2.76, 0.0], [6.7, 2.05, 0.12], shade(pale, 0.95));
    if v.decade >= 187 && !h.far() {
        // A second class rides on the roof, back to back, for half the fare.
        h.railing(&[[-3.2, 2.88, -0.95], [3.2, 2.88, -0.95], [3.2, 2.88, 0.95], [-3.2, 2.88, 0.95], [-3.2, 2.88, -0.95]], 0.8, 0.9, *p.iron.plate);
        h.block([0.0, 2.88, 0.0], [5.4, 0.7, 0.42], *p.timber.planks);
        for z in [-1.0f32, 1.0] { h.plate([0.0, 2.92, 0.0], [6.4, 1.92], if z > 0.0 { FRONT } else { BACK }, [-2.6, 2.6], [0.0, 0.42], 0.03, [*p.roofs.awnings[0], *p.vehicles.liveries[1], *p.roofs.awnings[3]][usize::from(h.turn) % 3]); }
        if h.near() { for (i, x) in [-1.9f32, -0.8, 0.9, 2.0].into_iter().enumerate() { h.within([x, 2.72, if i % 2 == 0 { 0.36 } else { -0.36 }], if i % 2 == 0 { 0.0 } else { PI }, |h| folk::figure(h, [0.0; 3], 0.0, 1, PersonState::Carrying, [2, 5, 0, 3][i])); } }
    }
    driver(h, [2.85, 1.42, 0.2], v.decade, 0);
    h.bar([3.2, 0.7, 0.0], [4.2, 0.85, 0.0], 0.08, *p.timber.planks);
}

/// The arm to the wire.
fn arm(h: &mut Hand, x: f32, y: f32, old: bool) {
    let iron = *h.pal.iron.plate;
    let t = h.by(0.07, 0.12, 0.2);
    if old { h.block([x, y, 0.0], [0.7, 0.3, 0.16], iron); h.bar([x, y + 0.1, 0.0], [x - 3.2, y + 1.9, 0.0], t, iron); } else { for z in [-0.45f32, 0.45] { h.bars(&[[x - 0.6, y, z], [x + 0.6, y + 0.8, z], [x - 0.1, y + 1.55, z]], t, iron); } h.bar([x - 0.1, y + 1.58, -0.8], [x - 0.1, y + 1.58, 0.8], t * 1.2, iron); h.block([x - 0.3, y - 0.02, 0.0], [1.1, 1.2, 0.12], iron); }
}

fn tram(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let (iron, pale) = (*p.iron.plate, *p.vehicles.livery_pale);
    if decade < 193 {
        let hue = [*p.vehicles.liveries[2], *p.vehicles.liveries[0], *p.vehicles.liveries[1], *p.vehicles.carriage][k % 4];
        let double = k % 3 != 2;
        for x in [-1.3f32, 1.3] { for z in [-1.0f32, 1.0] { h.wheel([x, 0.4, z * 0.8], 0.4, 0.13, iron, *p.iron.steelwork); } }
        h.block([0.0, 0.5, 0.0], [5.0, 1.9, 0.26], *p.vehicles.engine_black);
        h.block([0.0, 0.76, 0.0], [9.4, 2.1, 0.14], *p.vehicles.engine_black);
        let at = [0.0, 0.9, 0.0];
        h.block(at, [6.0, 2.15, 0.85], hue);
        h.block([0.0, 1.75, 0.0], [6.0, 2.15, 1.2], pale);
        side_windows(h, at, [6.0, 2.15], [1.0, 1.9], if h.near() { 6 } else { 3 }, 0.08);
        if h.near() { for side in [FRONT, BACK] { h.plate(at, [6.0, 2.15], side, [-2.8, 2.8], [0.1, 0.16], 0.03, *p.vehicles.carriage_lining); h.plate(at, [6.0, 2.15], side, [-2.8, 2.8], [0.7, 0.76], 0.03, *p.vehicles.carriage_lining); } }
        for s in [-1.0f32, 1.0] {
            // The platforms are round in front, with a lamp.
            let n = h.by(6, 4, 2);
            for i in 0..n { let (a, b) = (-FRAC_PI_2 + PI * i as f32 / n as f32, -FRAC_PI_2 + PI * (i + 1) as f32 / n as f32); let q = |a: f32, y: f32| [s * (3.6 + a.cos() * 1.05), y, a.sin() * 1.05]; h.sheet(&[q(a, 0.9), q(b, 0.9), q(b, 1.95), q(a, 1.95)], hue, [s * ((a + b) * 0.5).cos(), 0.0, ((a + b) * 0.5).sin()]); if double || h.near() { h.bar(q(a, 1.9), q(a, 3.0), 0.07, pale); } }
            h.disc([s * 4.72, 1.45, 0.0], 0.15, h.by(8, 6, 4), [s, 0.0, 0.0], *p.glass.lighthouse_lamp);
        }
        h.block([0.0, 2.95, 0.0], [9.2, 2.2, 0.14], shade(pale, 0.94));
        if double {
            h.block([0.0, 3.09, 0.0], [8.6, 2.1, 0.66], hue);
            h.block([0.0, 3.75, 0.0], [8.6, 2.1, 0.96], pale);
            side_windows(h, [0.0, 3.09, 0.0], [8.6, 2.1], [0.78, 1.52], if h.near() { 8 } else { 4 }, 0.08);
            for side in [LEFT, RIGHT] { h.plate([0.0, 3.09, 0.0], [8.6, 2.1], side, [-0.85, 0.85], [0.78, 1.52], 0.03, *p.vehicles.window); }
            h.soft([0.0, 4.7, 0.0], [8.8, 2.2, 0.26], 0.2, shade(pale, 0.9));
            arm(h, 0.4, 4.96, true);
        } else {
            h.soft([0.0, 3.08, 0.0], [7.0, 1.4, 0.36], 0.12, pale);
            side_windows(h, [0.0, 3.08, 0.0], [7.0, 1.4], [0.06, 0.24], 7, 0.06);
            arm(h, 0.4, 3.42, true);
        }
        return;
    }
    // Later cars: long, and round at the ends; from the eighties in several jointed parts, low.
    let late = decade >= 197;
    let hue = pick(&p.vehicles.liveries_late, k as f32 / 8.0);
    let (parts, each, floor, tall) = if late { (if decade >= 200 { 5 } else { 3 }, 6.3f32, 0.3, 3.1) } else { (1, 14.0, 0.7, 2.5) };
    let whole = each * parts as f32;
    for i in 0..parts {
        let x = -whole * 0.5 + each * (i as f32 + 0.5);
        let long = each - if parts > 1 { 0.5 } else { 0.0 };
        let (w, y) = (2.5, floor);
        let ends = [i == 0, i + 1 == parts];
        let low = if late && decade >= 200 { pale } else { hue };
        let glass_low = if late { 0.95 } else { 1.0 };
        h.block([x, y, 0.0], [long - if ends[0] || ends[1] { 0.9 } else { 0.0 }, w, tall], low);
        // A nose at either end that leans back.
        for (s, on) in [(-1.0f32, ends[0]), (1.0, ends[1])] {
            if !on { continue; }
            let a = x + s * (long * 0.5 - 0.46);
            let (b, c) = (x + s * long * 0.5, x + s * (long * 0.5 - if late { 0.75 } else { 0.32 }));
            let (y0, y1, y2) = (y, y + tall * 0.38, y + tall);
            let half = w * 0.5;
            let nose = w * 0.42;
            for z in [-1.0f32, 1.0] { h.face(&[[a, y0, z * half], [b, y0, z * nose], [b, y1, z * nose], [c, y2, z * nose], [a, y2, z * half]], hue, [0.3 * s, 0.0, z]); }
            h.face(&[[b, y0, -nose], [b, y0, nose], [b, y1, nose], [b, y1, -nose]], hue, [s, 0.0, 0.0]);
            h.face(&[[b, y1, -nose], [b, y1, nose], [c, y2, nose], [c, y2, -nose]], *p.vehicles.window, [s, 0.4, 0.0]);
            h.face(&[[a, y2, -half], [a, y2, half], [c, y2, nose], [c, y2, -nose]], shade(pale, 0.9), [0.0, 1.0, 0.0]);
            if h.near() { for z in [-0.7f32, 0.7] { h.disc([b + s * 0.02, y0 + 0.5, z], 0.12, 6, [s, 0.0, 0.0], *p.glass.lighthouse_lamp); } }
        }
        let long_w = long - if ends[0] || ends[1] { 1.0 } else { 0.2 };
        side_windows(h, [x, y, 0.0], [long_w, w], [glass_low, tall - 0.55], h.by(if late { 3 } else { 8 }, if late { 2 } else { 4 }, 1), if late { 0.03 } else { 0.1 });
        for side in [FRONT, BACK] {
            // The stripe, and the doors.
            h.plate([x, y, 0.0], [long_w, w], side, [-long_w * 0.5, long_w * 0.5], if late { [0.25, 0.6] } else { [0.7, 0.9] }, 0.025, if late { hue } else { pale });
            if !h.far() && (i % 2 == 1 || parts == 1) { for m in if parts == 1 { vec![-3.6f32, 4.6] } else { vec![0.0f32] } { h.plate([x, y, 0.0], [long_w, w], side, [m - 0.65, m + 0.65], [0.05, tall - 0.5], 0.05, *p.modern.mullion); h.plate([x, y, 0.0], [long_w, w], side, [m - 0.55, m - 0.04], [0.3, tall - 0.6], 0.07, *p.vehicles.window); h.plate([x, y, 0.0], [long_w, w], side, [m + 0.04, m + 0.55], [0.3, tall - 0.6], 0.07, *p.vehicles.window); } }
        }
        h.block([x, y + tall, 0.0], [long * 0.86, w * 0.72, 0.2], shade(pale, 0.86));
        if i + 1 < parts { h.block([x + each * 0.5, y + 0.1, 0.0], [0.6, w * 0.88, tall - 0.1], *p.vehicles.tyres); }
        if i % 2 == 0 { for a in [-0.9f32, 0.9] { for z in [-1.0f32, 1.0] { h.wheel([x + a, 0.32, z * 0.95], 0.32, 0.14, iron, *p.iron.steelwork); } } }
    }
    arm(h, 0.0, floor + tall + 0.2, false);
}

// ---------------------------------------------------------------- buses, vans

fn wheels(h: &mut Hand, xs: &[f32], r: f32, half: f32) { for x in xs { for z in [-1.0f32, 1.0] { h.wheel([*x, r, z * half], r, r * 0.55, *h.pal.vehicles.tyres, *h.pal.vehicles.brightwork); } } }

fn bus(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let pale = *p.vehicles.livery_pale;
    match decade {
        ..193 => {
            // Solid tyres, a bonnet, and a stair outside up to the open deck.
            let hue = [*p.vehicles.liveries[2], *p.vehicles.liveries[1], *p.vehicles.liveries[0], *p.vehicles.liveries_late[0]][k % 4];
            wheels(h, &[2.1, -1.6], 0.46, 0.88);
            h.block([0.0, 0.62, 0.0], [6.6, 1.5, 0.18], *p.vehicles.engine_black);
            h.soft([2.75, 0.8, 0.0], [1.25, 1.0, 0.86], 0.12, hue);
            h.block([3.4, 0.86, 0.0], [0.08, 0.86, 0.74], *p.vehicles.engine_brass);
            for z in [-0.7f32, 0.7] { h.disc([3.3, 1.35, z], 0.15, h.by(8, 6, 4), [1.0, 0.0, 0.0], *p.glass.lighthouse_lamp); h.soft([2.1, 0.92, z * 1.24], [1.2, 0.36, 0.14], 0.08, *p.vehicles.engine_black); }
            let at = [-0.8, 0.8, 0.0];
            h.block(at, [4.4, 1.95, 0.85], hue);
            h.block([-0.8, 1.65, 0.0], [4.4, 1.95, 1.0], pale);
            side_windows(h, at, [4.4, 1.95], [0.95, 1.7], if h.near() { 5 } else { 3 }, 0.07);
            h.block([-0.7, 2.65, 0.0], [5.4, 2.05, 0.12], shade(pale, 0.92));
            h.block([1.7, 1.2, 0.0], [0.5, 1.5, 0.5], *p.vehicles.horse);
            driver(h, [1.7, 1.75, 0.35], decade, 0);
            for z in [-1.0f32, 1.0] { h.sheet(&[[-3.3, 2.77, z * 1.0], [1.9, 2.77, z * 1.0], [1.9, 3.5, z * 1.0], [-3.3, 3.5, z * 1.0]], hue, [0.0, 0.0, z]); h.sheet(&[[-3.0, 2.95, z * 1.05], [1.6, 2.95, z * 1.05], [1.6, 3.35, z * 1.05], [-3.0, 3.35, z * 1.05]], *p.roofs.awnings[k % 4], [0.0, 0.0, z]); }
            h.sheet(&[[1.9, 2.77, -1.0], [1.9, 2.77, 1.0], [1.9, 3.5, 1.0], [1.9, 3.5, -1.0]], hue, [1.0, 0.0, 0.0]);
            if !h.far() { for i in 0..5 { h.block([-2.7 + 0.95 * i as f32, 2.77, 0.0], [0.36, 1.7, 0.42], *p.timber.planks); } for i in 0..h.by(7, 4, 0) { let t = i as f32 / h.by(7.0, 4.0, 1.0); h.block([-3.4 - 0.1 * t, 0.9 + 1.85 * t, 0.8 - 1.5 * t], [0.55, 0.36, 0.07], *p.iron.plate); } }
            if h.near() { for (i, x) in [-1.6f32, 0.3].into_iter().enumerate() { h.within([x, 2.5, if i == 0 { 0.5 } else { -0.5 }], FRAC_PI_2, |h| folk::figure(h, [0.0; 3], 0.0, 2, PersonState::Waiting, [2, 3][i])); } }
        }
        193..196 => {
            // Two closed decks, with the driver by himself beside the engine.
            let hue = [*p.vehicles.liveries_late[0], *p.vehicles.liveries[0], *p.vehicles.liveries[1], *p.vehicles.liveries[2]][k % 4];
            wheels(h, &[2.8, -2.2], 0.5, 1.02);
            let at = [-0.7, 0.42, 0.0];
            h.block(at, [6.6, 2.4, 3.9], hue);
            h.soft([3.35, 0.55, -0.35], [1.6, 1.3, 1.15], 0.18, hue);
            h.block([4.16, 0.68, -0.35], [0.08, 0.7, 0.92], *p.vehicles.brightwork);
            h.block([3.2, 0.55, 0.78], [1.3, 0.85, 1.85], hue);
            h.plate([3.2, 0.55, 0.78], [1.3, 0.85], RIGHT, [-0.34, 0.34], [1.05, 1.7], 0.03, *p.vehicles.window);
            h.plate([3.2, 0.55, 0.78], [1.3, 0.85], FRONT, [-0.4, 0.45], [1.05, 1.7], 0.03, *p.vehicles.window);
            h.block([3.2, 2.35, 0.0], [1.5, 2.4, 1.97], hue);
            for (y0, y1) in [(0.95f32, 1.6f32), (2.65, 3.3)] { side_windows(h, at, [6.6, 2.4], [y0, y1], if h.near() { 6 } else { 3 }, 0.07); }
            side_windows(h, [3.2, 2.35, 0.0], [1.5, 2.4], [0.72, 1.37], 1, 0.05);
            h.plate([3.2, 2.35, 0.0], [1.5, 2.4], RIGHT, [-1.0, 1.0], [0.72, 1.37], 0.03, *p.vehicles.window);
            for side in [FRONT, BACK] { h.plate(at, [6.6, 2.4], side, [-3.3, 3.3], [1.86, 2.02], 0.04, pale); h.plate(at, [6.6, 2.4], side, [-1.8, 2.6], [2.1, 2.5], 0.05, *p.roofs.awnings[(k + 1) % 4]); h.plate(at, [6.6, 2.4], side, [-3.3, 3.3], [3.42, 3.56], 0.04, pale); }
            h.soft([0.0, 4.3, 0.0], [8.0, 2.4, 0.24], 0.2, shade(pale, 0.92));
            h.plate(at, [6.6, 2.4], FRONT, [-3.2, -2.2], [0.1, 1.75], 0.05, *p.smoke.soot);
            h.plate([3.2, 2.35, 0.0], [1.5, 2.4], RIGHT, [-0.55, 0.55], [0.22, 0.58], 0.04, *p.smoke.soot);
            if h.near() { for z in [-0.85f32, 0.4] { h.disc([4.2, 0.95, z], 0.13, 8, [1.0, 0.0, 0.0], *p.glass.lighthouse_lamp); } }
        }
        _ => {
            // One deck, a flat front; then lower and with more glass; at last without a driver.
            let hue = pick(&p.vehicles.liveries_late, k as f32 / 8.0);
            let current = decade >= 203;
            let (l, t) = if current { (9.0, 2.75) } else { (11.6, 2.9) };
            let y = if decade >= 199 { 0.32 } else { 0.5 };
            let low = if decade >= 199 { pale } else { hue };
            wheels(h, if current { &[3.1, -3.1] } else { &[3.5, -2.6] }, 0.48, 1.04);
            let at = [0.0, y, 0.0];
            h.soft(at, [l, 2.5, t], 0.22, low);
            side_windows(h, at, [l - 0.5, 2.5], [if decade >= 199 { 0.85 } else { 1.05 }, t - 0.6], h.by(if decade >= 199 { 5 } else { 8 }, 4, 1), if decade >= 199 { 0.03 } else { 0.08 });
            for side in [FRONT, BACK] { if decade >= 199 { h.plate(at, [l - 0.4, 2.5], side, [-l * 0.48, -l * 0.1], [0.1, 0.72], 0.03, hue); h.plate(at, [l - 0.4, 2.5], side, [-l * 0.1, l * 0.48], [0.1, 0.34], 0.03, hue); } else { h.plate(at, [l - 0.4, 2.5], side, [-l * 0.48, l * 0.48], [0.55, 0.8], 0.03, pale); } }
            h.plate(at, [l, 2.5], RIGHT, [-1.05, 1.05], [0.75, t - 0.5], 0.03, *p.vehicles.window);
            h.plate(at, [l, 2.5], LEFT, [-1.0, 1.0], [1.3, t - 0.5], 0.03, *p.vehicles.window);
            h.plate(at, [l, 2.5], RIGHT, [-0.8, 0.8], [t - 0.46, t - 0.24], 0.04, *p.glass.lighthouse_lamp);
            if !h.far() { for m in [l * 0.5 - 1.2, -0.6] { h.plate(at, [l, 2.5], FRONT, [m - 0.6, m + 0.6], [0.05, t - 0.5], 0.05, *p.modern.mullion); h.plate(at, [l, 2.5], FRONT, [m - 0.52, m - 0.03], [0.2, t - 0.6], 0.07, *p.vehicles.window); h.plate(at, [l, 2.5], FRONT, [m + 0.03, m + 0.52], [0.2, t - 0.6], 0.07, *p.vehicles.window); } for z in [-0.95f32, 0.95] { h.disc([l * 0.5 + 0.04, y + 0.42, z], 0.13, h.by(8, 6, 4), [1.0, 0.0, 0.0], *p.glass.lighthouse_lamp); } }
            if current { h.panels(-0.2, y + t + 0.02, 0.0, [l * 0.8, 1.9]); } else { h.block([-l * 0.2, y + t, 0.0], [2.6, 1.7, 0.24], shade(low, 0.92)); }
        }
    }
}

fn van(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let hue = [pick(&p.vehicles.lorries, k as f32 / 8.0), *p.walls.limewash, *p.vehicles.liveries_late[k % 4]][k % 3];
    let (glass, pale) = (*p.vehicles.window, *p.walls.window_frame);
    if decade < 194 {
        wheels(h, &[1.35, -1.2], 0.38, 0.74);
        h.soft([1.55, 0.5, 0.0], [1.25, 1.0, 0.72], 0.12, hue);
        h.block([2.2, 0.55, 0.0], [0.06, 0.7, 0.56], *p.vehicles.brightwork);
        h.soft([-0.6, 0.45, 0.0], [3.0, 1.62, 1.72], 0.14, hue);
        h.plate([-0.6, 0.45, 0.0], [3.0, 1.62], RIGHT, [-0.62, 0.62], [0.9, 1.45], 0.03, glass);
        for side in [FRONT, BACK] { let s = if side == FRONT { 1.0 } else { -1.0 }; h.plate([-0.6, 0.45, 0.0], [3.0, 1.62], side, [s * 0.75 - 0.35, s * 0.75 + 0.35], [0.9, 1.45], 0.03, glass); h.plate([-0.6, 0.45, 0.0], [3.0, 1.62], side, [-s * 0.55 - 0.75, -s * 0.55 + 0.75], [0.75, 1.3], 0.03, pale); }
        if !h.far() { for z in [-0.62f32, 0.62] { h.disc([2.1, 1.05, z], 0.13, h.by(8, 6, 4), [1.0, 0.0, 0.0], *p.glass.lighthouse_lamp); h.soft([1.35, 0.72, z * 1.2], [1.0, 0.3, 0.12], 0.06, *p.vehicles.engine_black); } }
        return;
    }
    let (l, t) = if decade < 198 { (4.4, 1.95) } else { (5.6, 2.35) };
    wheels(h, &[l * 0.31, -l * 0.3], 0.34, 0.86);
    // One box with a front that leans.
    let y = 0.32;
    let line = [[-l * 0.5, y], [l * 0.5, y], [l * 0.5, y + t * 0.34], [l * 0.41, y + t * 0.46], [l * 0.26, y + t * 0.96], [l * 0.2, y + t], [-l * 0.5, y + t]];
    h.cut(&line, -0.96, 0.96, hue, hue);
    h.face(&[[l * 0.408, y + t * 0.49, -0.84], [l * 0.408, y + t * 0.49, 0.84], [l * 0.274, y + t * 0.93, 0.78], [l * 0.274, y + t * 0.93, -0.78]].map(|q| [q[0] + 0.03, q[1], q[2]]), glass, [1.0, 0.4, 0.0]);
    for z in [-1.0f32, 1.0] {
        let zz = z * 0.985;
        h.face(&[[l * 0.12, y + t * 0.5, zz], [l * 0.37, y + t * 0.5, zz], [l * 0.25, y + t * 0.9, zz], [l * 0.12, y + t * 0.9, zz]], glass, [0.0, 0.0, z]);
        h.face(&[[-l * 0.44, y + t * 0.42, zz], [l * 0.02, y + t * 0.42, zz], [l * 0.02, y + t * 0.72, zz], [-l * 0.44, y + t * 0.72, zz]], if k % 3 == 1 { *p.vehicles.liveries_late[(k / 3) % 4] } else { pale }, [0.0, 0.0, z]);
        if !h.far() { h.disc([l * 0.5 + 0.02, y + t * 0.26, z * 0.72], 0.13, h.by(8, 6, 4), [1.0, 0.0, 0.0], *p.glass.lighthouse_lamp); }
    }
    if h.near() { h.plate([0.0, y, 0.0], [l, 1.92], LEFT, [-0.02, 0.02], [0.1, t - 0.1], 0.03, *p.smoke.soot); }
}

// ---------------------------------------------------------------- in the air

fn plane(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let hue = pick(&p.vehicles.liveries_late, k as f32 / 8.0);
    let (white, silver, glass) = (*p.walls.limewash, *p.vehicles.brightwork, *p.vehicles.window);
    // A body turned like a cigar: where along it, how thick, how high its middle.
    let trunk = |h: &mut Hand, l: f32, r: f32, y: f32, upsweep: f32, col: Rgba, low: Rgba| {
        let n = h.by(12, 8, 6);
        let shape: [[f32; 2]; 9] = [[0.5, 0.04], [0.485, 0.42], [0.45, 0.78], [0.4, 0.96], [0.34, 1.0], [-0.18, 1.0], [-0.3, 0.86], [-0.42, 0.46], [-0.5, 0.12]];
        let ribs: Vec<Vec<P>> = shape.iter().map(|[u, k]| (0..n).map(|i| { let a = std::f32::consts::TAU * i as f32 / n as f32; let lift = if *u < -0.18 { upsweep * ((-0.18 - u) / 0.32) } else if *u > 0.4 { -r * 0.12 * ((u - 0.4) / 0.1) } else { 0.0 }; [l * u, y + lift + a.sin() * r * k, a.cos() * r * k] }).collect()).collect();
        h.skin(&ribs, true, |_, j| if (n / 2..n).contains(&j) { low } else { col });
    };
    // A wing: from its root at the body to its tip, on both sides.
    let wing = |h: &mut Hand, root: [f32; 2], tip: [f32; 2], from: f32, half: f32, y: f32, lift: f32, thick: f32, col: Rgba| {
        for z in [-1.0f32, 1.0] {
            let rib = |x: [f32; 2], zz: f32, y: f32, t: f32| -> Vec<P> { let (a, b) = (x[0], x[1]); vec![[a, y, z * zz], [a - (a - b) * 0.3, y + t, z * zz], [b, y + t * 0.15, z * zz], [a - (a - b) * 0.35, y - t * 0.45, z * zz]] };
            let ribs = vec![rib(root, from, y, thick), rib(tip, half, y + lift, thick * 0.35)];
            h.skin(&ribs, true, |_, j| shade(col, if j < 2 { 1.0 } else { 0.8 }));
            h.face(&ribs[1], shade(col, 0.95), [0.0, 0.0, z]);
        }
    };
    if decade < 193 {
        // Two wings of cloth and wire, and the pilot's head in the wind.
        let cloth = [*p.vehicles.sail, *p.vehicles.tarpaulin, silver, *p.walls.rose][k % 4];
        trunk(h, 8.4, 0.62, 1.75, 0.15, hue, shade(hue, 0.9));
        for (y, half) in [(1.35f32, 5.6f32), (3.05, 6.1)] { wing(h, [1.9, 0.3], [1.75, 0.4], 0.0, half, y, 0.18, 0.13, cloth); }
        for z in [-1.0f32, 1.0] { for m in [0.9f32, 4.2] { for x in [1.7f32, 0.55] { h.bar([x, 1.4 + 0.03 * m, z * m], [x, 3.1 + 0.03 * m, z * m], h.by(0.07, 0.11, 0.2), *p.timber.planks); } } if h.near() { h.bar([1.1, 1.45, z * 0.95], [1.1, 3.2, z * 4.2], 0.03, *p.iron.plate); h.bar([1.1, 3.1, z * 0.95], [1.1, 1.5, z * 4.2], 0.03, *p.iron.plate); } h.wheel([1.5, 0.36, z * 0.85], 0.36, 0.12, *p.vehicles.tyres, silver); h.bar([1.5, 0.4, z * 0.85], [1.4, 1.3, z * 0.4], h.by(0.08, 0.12, 0.2), *p.timber.planks); h.bar([0.7, 1.3, z * 0.4], [1.5, 0.4, z * 0.85], h.by(0.08, 0.12, 0.2), *p.timber.planks); }
        wing(h, [-3.2, -4.0], [-3.4, -4.0], 0.0, 1.7, 1.95, 0.0, 0.08, cloth);
        h.sheet(&[[-3.2, 2.0, 0.0], [-4.2, 1.9, 0.0], [-4.35, 2.9, 0.0], [-3.8, 3.1, 0.0]], hue, [0.0, 0.0, 1.0]);
        h.disc([4.24, 1.68, 0.0], 0.55, h.by(10, 7, 5), [1.0, 0.0, 0.0], silver);
        h.bar([4.34, 0.5, 0.35], [4.34, 2.9, -0.35], h.by(0.14, 0.2, 0.24), *p.timber.boards);
        h.block([-0.3, 2.28, 0.0], [0.9, 0.5, 0.05], *p.smoke.soot);
        if !h.far() { h.dome([-0.35, 2.3, 0.0], 0.16, 0.3, 7, *p.timber.door); h.sheet(&[[0.15, 2.3, -0.22], [0.15, 2.3, 0.22], [0.05, 2.55, 0.2], [0.05, 2.55, -0.2]], *p.glass.roof_light, [1.0, 0.3, 0.0]); }
        return;
    }
    if decade < 196 {
        // Bright metal on three wheels, the third at its tail, with a motor on either side.
        trunk(h, 19.5, 1.25, 2.6, 0.7, silver, shade(silver, 0.92));
        wing(h, [3.6, -0.6], [1.2, -0.3], 1.0, 14.4, 2.0, 1.1, 0.5, silver);
        wing(h, [-7.4, -9.4], [-8.2, -9.4], 0.2, 4.0, 3.4, 0.0, 0.2, silver);
        h.cut(&[[-6.6, 3.7], [-9.6, 3.5], [-9.4, 6.0], [-8.4, 6.2]], -0.12, 0.12, silver, silver);
        h.cut(&[[-8.2, 4.7], [-9.5, 4.7], [-9.42, 5.7], [-8.5, 5.7]], -0.15, 0.15, hue, hue);
        for z in [-1.0f32, 1.0] {
            h.tube([4.6, 2.3, z * 3.9], [1.2, 2.25, z * 3.9], 0.72, 0.4, h.by(10, 7, 5), silver, Some(*p.smoke.soot));
            let a = h.luck(3) * PI;
            for q in 0..3 { let b = a + q as f32 * PI / 1.5; h.bar([4.75, 2.3, z * 3.9], [4.75, 2.3 + b.sin() * 1.75, z * 3.9 + b.cos() * 1.75], h.by(0.16, 0.22, 0.3), *p.smoke.soot); }
            h.dome([4.6, 2.3, z * 3.9], 0.2, 0.2, 5, hue);
            h.wheel([2.9, 0.55, z * 3.9], 0.55, 0.3, *p.vehicles.tyres, silver);
            h.bar([2.9, 0.6, z * 3.9], [2.7, 2.0, z * 3.9], h.by(0.14, 0.2, 0.3), *p.iron.plate);
            for i in 0..h.by(7, 4, 0) { let x = 5.0 - i as f32 * h.by(1.45, 2.5, 1.0); h.face(&[[x, 2.75, z * 1.27], [x + 0.7, 2.75, z * 1.27], [x + 0.7, 3.2, z * 1.17], [x, 3.2, z * 1.17]], glass, [0.0, 0.2, z]); }
            h.face(&[[7.2, 3.15, z * 1.17], [8.4, 3.0, z * 0.98], [8.1, 3.55, z * 0.7], [7.3, 3.65, z * 0.8]], glass, [0.3, 0.6, z]);
            h.face(&[[-6.5, 2.92, z * 1.0], [6.6, 2.62, z * 1.29], [6.6, 2.5, z * 1.29], [-6.5, 2.74, z * 1.0]], hue, [0.0, 0.0, z]);
        }
        h.wheel([-8.4, 0.9, 0.0], 0.26, 0.16, *p.vehicles.tyres, silver);
        h.bar([-8.4, 0.95, 0.0], [-8.2, 2.8, 0.0], h.by(0.12, 0.18, 0.2), *p.iron.plate);
        return;
    }
    let late = decade >= 203;
    // White, with its motors hung under wings that lean back; at last with great open fans.
    let (l, r, half) = (36.0, 1.95, if late { 20.0 } else { 17.4 });
    let y = 3.7;
    trunk(h, l, r, y, 1.3, white, if late { hue } else { shade(white, 0.92) });
    wing(h, [5.2, -2.4], [if late { -3.4 } else { -4.0 }, if late { -4.6 } else { -5.8 }], r * 0.7, half, 2.7, 1.7, 0.62, shade(white, 0.94));
    for z in [-1.0f32, 1.0] { let x = if late { -3.9 } else { -4.6 }; h.sheet(&[[x + 0.5, 4.3, z * half], [x - 1.0, 4.3, z * half], [x - 1.7, 6.0, z * (half + 0.4)], [x - 1.0, 6.0, z * (half + 0.4)]], hue, [0.0, 0.0, z]); }
    wing(h, [-13.6, -16.6], [-16.2, -17.6], 0.4, 6.4, 5.0, 0.5, 0.26, white);
    h.cut(&[[-11.4, 5.2], [-16.8, 5.6], [-18.2, 11.6], [-16.2, 11.6]], -0.18, 0.18, hue, hue);
    for z in [-1.0f32, 1.0] {
        let (ex, ey, ez) = (2.6, 1.75, z * 5.9);
        if late {
            h.tube([ex + 0.8, ey + 0.2, ez], [ex - 3.4, ey + 0.2, ez], 0.85, 0.4, h.by(12, 8, 6), white, Some(hue));
            for q in 0..h.by(8, 6, 4) { let b = q as f32 * PI * 2.0 / h.by(8.0, 6.0, 4.0); h.bar([ex + 0.9, ey + 0.2, ez], [ex + 0.6, ey + 0.2 + b.sin() * 2.0, ez + b.cos() * 2.0], h.by(0.26, 0.32, 0.4), *p.modern.mullion); }
        } else {
            let n = h.by(14, 9, 6);
            h.tube([ex + 1.6, ey, ez], [ex + 1.2, ey, ez], 0.98, 1.12, n, silver, None);
            h.tube([ex + 1.2, ey, ez], [ex - 1.6, ey, ez], 1.12, 0.72, n, white, Some(*p.smoke.soot));
            h.disc([ex + 1.45, ey, ez], 0.96, n, [1.0, 0.0, 0.0], *p.modern.mullion);
            h.tube([ex + 1.44, ey, ez], [ex + 1.75, ey, ez], 0.3, 0.02, h.by(8, 6, 4), silver, None);
        }
        h.bar([ex - 0.4, ey + 0.6, ez], [ex - 1.6, 3.0, ez], h.by(0.3, 0.36, 0.4), white);
        for a in [-0.55f32, 0.55] { h.wheel([-1.2 + a, 0.6, z * 3.0], 0.6, 0.5, *p.vehicles.tyres, silver); }
        h.bar([-1.2, 0.7, z * 3.0], [-1.0, 2.8, z * 2.8], h.by(0.3, 0.36, 0.4), silver);
        let n = h.by(24, 8, 1);
        let run = 23.0;
        for i in 0..n { let step = run / n as f32; let x = 12.2 - step * (i as f32 + 0.5); let w = if h.far() { step * 0.5 } else { (step * 0.28).min(0.9) }; h.face(&[[x - w, y + 0.42, z * (r * 0.985)], [x + w, y + 0.42, z * (r * 0.985)], [x + w, y + 0.86, z * (r * 0.915)], [x - w, y + 0.86, z * (r * 0.915)]], glass, [0.0, 0.2, z]); }
        h.face(&[[14.6, y + 0.5, z * 1.72], [16.3, y + 0.32, z * 1.32], [15.9, y + 0.92, z * 0.96], [14.8, y + 1.12, z * 1.3]], glass, [0.3, 0.6, z]);
        if !h.far() { h.face(&[[-10.6, y - 0.1, z * (r * 0.96)], [12.4, y - 0.28, z * (r * 1.0)], [12.4, y - 0.02, z * (r * 1.005)], [-10.6, y + 0.24, z * (r * 0.99)]], hue, [0.0, 0.0, z]); }
    }
    h.wheel([13.2, 0.45, 0.0], 0.45, 0.5, *p.vehicles.tyres, silver);
    h.bar([13.2, 0.5, 0.0], [13.0, 2.2, 0.0], h.by(0.24, 0.3, 0.4), silver);
}

/// The engine that horses draw from farm to farm: a boiler on four wheels with its cylinder on its
/// back, a wheel at its side for the belt, and a chimney that is folded down on the road.
fn portable(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let green = h.one(&[*p.vehicles.engine, *p.vehicles.engine_jacket, shade(*p.iron.plate, 1.2)], 1);
    let (black, brass, red) = (*p.vehicles.engine_black, *p.iron.glow, *p.walls.lighthouse_red);
    let round = h.by(12, 9, 6);
    let y = 1.35;
    h.tube([-0.9, y, 0.0], [1.15, y, 0.0], 0.46, 0.46, round, green, None);
    for x in [-0.55f32, 0.05, 0.62] { if !h.far() { h.tube([x - 0.04, y, 0.0], [x + 0.04, y, 0.0], 0.475, 0.475, round, shade(brass, 0.8), None); } }
    // Before it the box where the smoke gathers, behind it the one with the fire.
    h.tube([1.15, y, 0.0], [1.6, y, 0.0], 0.5, 0.5, round, black, Some(shade(black, 1.7)));
    h.capped([-1.2, 0.62, 0.0], [0.72, 1.0, 1.32], green, shade(green, 1.1));
    if !h.far() { h.block([-1.58, 0.86, 0.0], [0.06, 0.5, 0.42], black); }
    h.tube([1.38, y + 0.46, 0.0], [1.38, 3.5, 0.0], 0.15, 0.14, h.by(9, 7, 5), black, None);
    h.turned([1.38, 3.42, 0.0], &[[0.15, 0.0], [0.26, 0.26], [0.2, 0.34]], h.by(9, 7, 5), if v.decade < 188 { shade(brass, 0.85) } else { black });
    // The cylinder over the fire, its rod, the crank and the wheel that the belt goes round.
    h.block([-0.98, 1.92, 0.16], [0.62, 0.34, 0.34], shade(green, 0.8));
    h.bar([-0.7, 2.1, 0.16], [0.42, 2.06, 0.16], h.by(0.07, 0.1, 0.14), *p.iron.steelwork);
    h.tube([0.45, 2.06, -0.5], [0.45, 2.06, 0.74], 0.06, 0.06, h.by(7, 5, 4), *p.iron.steelwork, None);
    for z in [-0.26f32, 0.4] { h.block([0.45, y + 0.36, z], [0.16, 0.1, 0.36], black); }
    h.spoked([0.45, 2.06, 0.78], 0.6, 0.16, h.by(6, 5, 4), red, red);
    if !h.far() { h.spoked([0.45, 2.06, -0.5], 0.3, 0.1, 5, black, black); h.drum([-0.2, y + 0.44, 0.0], 0.1, 0.06, 0.34, 6, brass, Some(brass)); }
    // Wheels of iron, the hind ones larger, and the pole for the horses.
    for (x, r) in [(-1.05f32, 0.66f32), (1.2, 0.46)] {
        h.bar([x, r, -0.66], [x, r, 0.66], 0.1, black);
        for z in [-0.72f32, 0.72] { h.spoked([x, r, z], r, 0.14, h.by(8, 6, 4), red, red); }
    }
    h.block([1.2, 0.46, 0.0], [0.5, 0.8, 0.42], black);
    h.bar([1.4, 0.5, 0.0], [2.9, 0.34, 0.0], h.by(0.09, 0.12, 0.16), *p.timber.headframe);
}

// ---------------------------------------------------------------- on the farm

/// Boards that turn about a shaft and press the corn against the knives: the shaft lies along z.
fn reel(h: &mut Hand, at: P, r: f32, half: f32, boards: usize, wood: Rgba, iron: Rgba) {
    let [x, y, z] = at;
    h.bar([x, y, z - half], [x, y, z + half], h.by(0.07, 0.11, 0.2), iron);
    if h.far() { return; }
    for i in 0..boards {
        let a = PI * 2.0 * i as f32 / boards as f32 + 0.4;
        let (c, s) = (a.cos(), a.sin());
        for e in [-0.92f32, 0.92] { h.bar([x, y, z + half * e], [x + c * r, y + s * r, z + half * e], h.by(0.05, 0.08, 0.1), iron); }
        // Each stands across its own arms.
        let (u, v) = (r + 0.09, r - 0.09);
        h.sheet(&[[x + c * u, y + s * u, z - half], [x + c * u, y + s * u, z + half], [x + c * v, y + s * v, z + half], [x + c * v, y + s * v, z - half]], wood, [-s, c, 0.0]);
    }
}

/// Knives low at the side of two horses, a reel over them, and a man on an iron seat who rakes the
/// sheaves off. Later a cloth carries the corn up and a string is tied round it.
fn reaper(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let binds = v.decade >= 189;
    let (red, iron, wood) = (if h.turn % 2 == 0 { *p.vehicles.engine_red } else { *p.vehicles.engine }, *p.iron.plate, *p.timber.planks);
    let straw = *p.thatch.rick;
    // The pole between the horses, and the frame on its two iron wheels.
    h.bar([0.3, 0.72, 0.0], [3.5, 0.86, 0.0], h.by(0.09, 0.13, 0.2), *p.timber.headframe);
    h.bar([1.45, 0.76, -0.62], [1.45, 0.76, 0.62], h.by(0.07, 0.11, 0.2), *p.timber.headframe);
    h.soft([-0.1, 0.5, 0.0], [1.3, 0.62, 0.34], 0.08, red);
    for (z, r) in [(-0.46f32, 0.5f32), (0.46, 0.5)] { h.spoked([-0.05, r, z], r, 0.14, h.by(8, 6, 4), iron, iron); }
    h.bar([-0.35, 0.8, 0.0], [-0.85, 1.12, 0.0], h.by(0.06, 0.1, 0.2), iron);
    h.block([-0.88, 1.12, 0.0], [0.36, 0.42, 0.06], iron);
    driver(h, [-0.84, 1.2, 0.0], v.decade, 2);
    // The table with the knives before it, and at its far end a small wheel and the board that
    // parts what is cut from what stands.
    let (z0, z1) = (0.62f32, 2.5f32);
    let mid = (z0 + z1) * 0.5;
    h.block([-0.05, 0.16, mid], [1.15, z1 - z0, 0.09], wood);
    h.block([0.56, 0.14, mid], [0.12, z1 - z0, 0.07], iron);
    if h.near() { let n = 12; for i in 0..n { let z = z0 + (z1 - z0) * (i as f32 + 0.5) / n as f32; h.face(&[[0.6, 0.19, z - 0.05], [0.6, 0.19, z + 0.05], [0.84, 0.16, z]], shade(iron, 1.5), [0.0, 1.0, 0.0]); } }
    if !h.far() { h.wheel([-0.3, 0.24, z1 + 0.1], 0.24, 0.07, iron, iron); h.cut(&[[-0.6, 0.12], [1.0, 0.12], [0.2, 0.62], [-0.6, 0.5]], z1, z1 + 0.05, red, red); }
    reel(h, [0.5, 0.98, mid], 0.62, (z1 - z0) * 0.5 - 0.05, h.by(6, 5, 4), wood, red);
    if binds {
        // Up over the wheel on cloth, and down on the other side as a sheaf.
        h.sheet(&[[0.45, 0.32, z0 + 0.1], [-0.6, 0.32, z0 + 0.1], [-0.6, 1.24, -0.2], [0.45, 1.24, -0.2]], *p.vehicles.sail, [0.0, 1.0, 0.6]);
        h.sheet(&[[0.45, 1.24, -0.2], [-0.6, 1.24, -0.2], [-0.6, 0.62, -0.95], [0.45, 0.62, -0.95]], wood, [0.0, 1.0, -0.8]);
        if !h.far() { h.tube([0.5, 0.86, -0.85], [-0.62, 0.86, -0.85], 0.2, 0.24, h.by(8, 6, 4), straw, Some(shade(straw, 1.1))); }
    } else if !h.far() {
        h.soft([-0.1, 0.25, mid - 0.2], [0.9, 1.0, 0.2], 0.08, straw);
    }
}

/// The machine that cuts, threshes and cleans in one go: first with a man in the open on top of it,
/// then with a cabin of glass, and at last with nobody.
fn combine(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let (late, alone) = (decade >= 198, decade >= 203);
    let hue = [*p.modern.panels[0], *p.modern.panels[2], shade(*p.vehicles.engine, 1.25), *p.modern.panels[2]][k % 4];
    let (black, iron, glass, straw) = (*p.vehicles.engine_black, *p.iron.plate, *p.vehicles.window, *p.thatch.rick);
    let g = if late { 1.3f32 } else { 1.0 };
    let wide = 0.86 * g;
    // Seen from its side: a chest on wheels that ends in a hood from which the straw falls.
    let side = [[-2.75, 0.95], [-1.9, 0.78], [1.15, 0.78], [1.45, 1.3], [1.45, 2.1], [-1.6, 2.2], [-2.75, 1.8]].map(|q| [q[0] * g, q[1] * g]);
    h.cut(&side, -wide, wide, hue, shade(hue, 1.05));
    if !h.far() {
        for z in [-1.0f32, 1.0] {
            let zz = z * (wide + 0.02);
            h.face(&[[-1.6 * g, 0.92 * g, zz], [0.7 * g, 0.92 * g, zz], [0.7 * g, 1.42 * g, zz], [-1.6 * g, 1.42 * g, zz]], shade(hue, 0.82), [0.0, 0.0, z]);
            h.face(&[[-2.2 * g, 1.66 * g, zz], [1.2 * g, 1.6 * g, zz], [1.2 * g, 1.74 * g, zz], [-2.2 * g, 1.82 * g, zz]], *p.walls.window_frame, [0.0, 0.0, z]);
        }
        h.face(&[[-2.77 * g, 1.0 * g, -wide * 0.8], [-2.77 * g, 1.0 * g, wide * 0.8], [-2.77 * g, 1.62 * g, wide * 0.8], [-2.77 * g, 1.62 * g, -wide * 0.8]], straw, [-1.0, 0.0, 0.0]);
    }
    // The tank for the grain, wider at its mouth, and what is in it.
    let (t0, t1) = (2.12 * g, 2.62 * g);
    let ring = |a: f32, b: f32, w: f32, y: f32| [[a * g, y, w], [b * g, y, w], [b * g, y, -w], [a * g, y, -w]];
    let (lo, hi) = (ring(-1.0, 0.45, wide * 0.8, t0), ring(-1.2, 0.6, wide * 1.04, t1));
    for (i, n) in [[0.0, 0.3, 1.0], [1.0, 0.3, 0.0], [0.0, 0.3, -1.0], [-1.0, 0.3, 0.0]].into_iter().enumerate() { let j = (i + 1) % 4; h.face(&[lo[i], lo[j], hi[j], hi[i]], shade(hue, [0.96, 0.9, 0.84, 0.92][i]), n); }
    h.face(&hi.map(|q| [q[0], q[1] - 0.05, q[2]]), straw, [0.0, 1.0, 0.0]);
    // Behind it the engine with its pipe, and along one side the spout, folded back.
    h.soft([-1.75 * g, 2.12 * g, 0.0], [0.95 * g, wide * 1.5, 0.42 * g], 0.1, shade(hue, 0.7));
    if !h.far() { h.tube([-1.6 * g, 2.5 * g, wide * 0.5], [-1.6 * g, 3.0 * g, wide * 0.5], 0.07, 0.07, 6, black, Some(black)); }
    let spout = wide + 0.16;
    h.tube([0.5 * g, 2.3 * g, spout], [-2.5 * g, 2.5 * g, spout], 0.15 * g, 0.13 * g, h.by(8, 6, 4), shade(hue, 0.9), Some(black));
    h.tube([0.5 * g, 1.2 * g, spout - 0.05], [0.5 * g, 2.34 * g, spout], 0.17 * g, 0.17 * g, h.by(8, 6, 4), shade(hue, 0.9), None);
    // Great wheels before, small ones that steer behind.
    for z in [-1.0f32, 1.0] {
        h.wheel([0.85 * g, 0.74 * g, z * (wide + 0.12)], 0.74 * g, 0.46 * g, *p.vehicles.tyres, *p.walls.ochre);
        h.wheel([-1.75 * g, 0.42 * g, z * wide * 0.82], 0.42 * g, 0.28 * g, *p.vehicles.tyres, *p.walls.ochre);
    }
    // The throat, and the trough with its knives, its screw and its reel. A later one is wider.
    let half = if late { 2.75f32 } else { 1.75 };
    let nose = 2.35 * g;
    h.cut(&[[1.2 * g, 0.95 * g], [nose, 0.3], [nose, 0.86], [1.3 * g, 1.6 * g]], -wide * 0.55, wide * 0.55, black, shade(iron, 1.1));
    h.block([nose + 0.12, 0.2, 0.0], [0.1, half * 2.0, 0.78], hue);
    h.block([nose + 0.55, 0.16, 0.0], [0.95, half * 2.0, 0.09], iron);
    for z in [-1.0f32, 1.0] { h.cut(&[[nose + 0.05, 0.14], [nose + 1.5, 0.14], [nose + 0.95, 0.66], [nose + 0.05, 0.98]], z * half - 0.04, z * half + 0.04, hue, hue); }
    if !h.far() {
        h.tube([nose + 0.5, 0.45, -half + 0.1], [nose + 0.5, 0.45, half - 0.1], 0.17, 0.17, h.by(8, 6, 4), shade(iron, 1.6), None);
        for z in [-1.0f32, 1.0] { h.bar([nose + 0.1, 0.95, z * half * 0.96], [nose + 0.95, 1.12, z * half * 0.96], h.by(0.07, 0.11, 0.2), black); }
    }
    reel(h, [nose + 0.95, 1.1, 0.0], if late { 0.56 } else { 0.5 }, half - 0.14, h.by(6, 5, 4), if late { black } else { *p.timber.planks }, shade(iron, 1.3));
    let up = 2.1 * g;
    if alone {
        // Where the cabin was sits what it sees by.
        h.soft([1.15 * g, up, 0.0], [0.62, wide * 1.7, 0.2], 0.06, black);
        h.block([1.15 * g + 0.32, up + 0.05, 0.0], [0.04, wide * 1.4, 0.09], *p.glass.lighthouse_lamp);
        if !h.far() { h.bar([1.0 * g, up + 0.2, 0.0], [1.0 * g, up + 0.75, 0.0], 0.07, black); h.drum([1.0 * g, up + 0.75, 0.0], 0.13, 0.13, 0.12, 8, *p.walls.window_frame, Some(black)); }
    } else if late {
        h.soft([1.35 * g, up - 0.42, 0.0], [1.35, wide * 1.7, 1.75], 0.16, glass);
        h.soft([1.35 * g, up + 1.3, 0.0], [1.6, wide * 1.86, 0.2], 0.08, *p.walls.window_frame);
        if !h.far() { for z in [-0.5f32, 0.5] { h.block([1.35 * g + 0.82, up + 1.34, z], [0.05, 0.3, 0.12], *p.glass.lighthouse_lamp); } for (x, z) in [(-0.66f32, -1.0f32), (-0.66, 1.0), (0.66, -1.0), (0.66, 1.0)] { h.bar([1.35 * g + x, up - 0.4, z * wide * 0.85], [1.35 * g + x, up + 1.3, z * wide * 0.85], 0.07, black); } }
    } else {
        h.block([1.15, up, 0.0], [0.9, wide * 1.8, 0.08], iron);
        h.railing(&[[0.75, up + 0.08, -wide * 0.86], [1.56, up + 0.08, -wide * 0.86], [1.56, up + 0.08, wide * 0.86], [0.75, up + 0.08, wide * 0.86]], 0.85, 0.8, hue);
        h.block([0.86, up + 0.08, 0.0], [0.4, 0.42, 0.42], black);
        driver(h, [0.9, up + 0.56, 0.0], decade, 3);
        if !h.far() { h.bar([1.42, up + 0.1, 0.0], [1.3, up + 0.92, 0.0], 0.06, black); h.disc([1.27, up + 0.95, 0.0], 0.2, h.by(9, 7, 5), [-0.8, 0.6, 0.0], black); }
    }
}

/// Four wheels alike and no seat: a bonnet, a coupling at either end, and eyes on a post.
fn driverless(h: &mut Hand) {
    let p = h.pal;
    let hue = [*p.modern.panels[0], *p.walls.window_frame, *p.modern.panels[1], shade(*p.vehicles.engine, 1.25)][usize::from(h.turn) % 4];
    let (black, iron, lamp) = (*p.vehicles.engine_black, *p.iron.plate, *p.glass.lighthouse_lamp);
    h.block([0.0, 0.62, 0.0], [3.5, 0.62, 0.5], black);
    let side = [[-1.75, 1.02], [1.9, 1.02], [1.95, 1.4], [1.5, 1.78], [-1.3, 1.92], [-1.8, 1.6]];
    h.cut(&side, -0.56, 0.56, hue, shade(hue, 1.05));
    if !h.far() {
        for z in [-1.0f32, 1.0] { h.face(&[[-1.4, 1.34, z * 0.575], [1.55, 1.34, z * 0.575], [1.4, 1.52, z * 0.575], [-1.4, 1.58, z * 0.575]], black, [0.0, 0.0, z]); }
        for (x, s) in [(1.99f32, 1.0f32), (-1.83, -1.0)] { h.face(&[[x, 1.16, -0.46], [x, 1.16, 0.46], [x, 1.3, 0.46], [x, 1.3, -0.46]], lamp, [s, 0.0, 0.0]); }
        h.bar([0.2, 1.8, 0.0], [0.2, 2.5, 0.0], h.by(0.07, 0.1, 0.14), black);
        h.drum([0.2, 2.5, 0.0], 0.16, 0.16, 0.16, h.by(9, 7, 5), *p.walls.window_frame, Some(black));
        // Three arms behind for whatever it draws.
        for z in [-0.4f32, 0.0, 0.4] { h.bar([-1.6, 0.7, z * 0.6], [-2.35, if z == 0.0 { 1.05 } else { 0.5 }, z], h.by(0.07, 0.11, 0.2), iron); }
    }
    for x in [-1.12f32, 1.12] {
        h.bar([x, 0.8, -0.9], [x, 0.8, 0.9], h.by(0.16, 0.2, 0.3), iron);
        for z in [-1.0f32, 1.0] { h.wheel([x, 0.8, z * 0.98], 0.8, 0.52, *p.vehicles.tyres, hue); if !h.far() { h.soft([x, 1.62, z * 0.98], [1.0, 0.56, 0.08], 0.04, hue); } }
    }
}
