//! Where one gets in and out, and what stands beside a way: stations from a halt to a great
//! terminus, signals and their box, gates over the rails, cranes on a quay, pylons, lamps, the toll
//! house, the petrol station, the stall on the market.
//!
//! The rails lie before the front of a station.

use crate::hand::*;
use crate::houses;
use crate::old::Rgba;
use crate::old::colour::{pick, shade};
use crate::old::kit::End;
use kit::{Detail, House, Ink, Mesh, State, Style, WayPart};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub(crate) fn make(w: &WayPart, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    match w {
        WayPart::Station { size: 1, decade } if *decade < 195 => village_station(&mut h),
        WayPart::Station { size: 0, decade } => halt(&mut h, *decade),
        WayPart::Station { size: 1, .. } => stop(&mut h),
        WayPart::Station { size: 2, decade } if *decade < 195 => town_station(&mut h),
        WayPart::Station { size: 2, .. } => late_station(&mut h),
        WayPart::Station { size, decade } if *decade < 196 => great_station(&mut h, *size),
        WayPart::Station { size, .. } => white_station(&mut h, *size),
        WayPart::LockCottage => return cottage(turn, detail),
        WayPart::TollHouse => toll_house(&mut h),
        WayPart::SignalBox => signal_box(&mut h),
        WayPart::Signal { decade } => signal(&mut h, *decade),
        WayPart::Crossing { decade } => crossing(&mut h, *decade),
        WayPart::HarbourCrane { decade } => match decade { ..185 => hand_crane(&mut h), 185..197 => steam_crane(&mut h, *decade), _ => box_crane(&mut h) },
        WayPart::Pylon { decade } => pylon(&mut h, *decade),
        WayPart::Substation => substation(&mut h),
        WayPart::Lamp { kind } => lamp(&mut h, *kind),
        WayPart::PetrolStation { decade } => petrol(&mut h, *decade),
        WayPart::MarketStall => stall(&mut h),
        WayPart::StallPacked => packed(&mut h),
        _ => return None,
    }
    h.done()
}

// ---------------------------------------------------------------- stations

fn platform(h: &mut Hand, x: f32, z: f32, long: f32, deep: f32, col: Rgba) {
    let edge = *h.pal.ground.road_line;
    h.capped([x, 0.0, z], [long, deep, 0.9], shade(col, 0.86), col);
    if !h.far() { h.face(&[[x - long * 0.5, 0.92, z + deep * 0.5 - 0.35], [x + long * 0.5, 0.92, z + deep * 0.5 - 0.35], [x + long * 0.5, 0.92, z + deep * 0.5 - 0.6], [x - long * 0.5, 0.92, z + deep * 0.5 - 0.6]], edge, [0.0, 1.0, 0.0]); }
}

/// The name of the place, for whoever sleeps in the train.
fn name_board(h: &mut Hand, [x, y, z]: P, late: bool) {
    if h.far() { return; }
    let (post, board) = if late { (*h.pal.modern.mullion, *h.pal.vehicles.driverless) } else { (*h.pal.timber.headframe, *h.pal.walls.window_frame) };
    for a in [-0.9f32, 0.9] { h.bar([x + a, y, z], [x + a, y + 2.2, z], h.by(0.1, 0.15, 0.2), post); }
    h.block([x, y + 1.5, z], [2.3, 0.1, 0.6], board);
    if h.near() { h.face(&[[x - 0.9, y + 1.68, z + 0.06], [x + 0.9, y + 1.68, z + 0.06], [x + 0.9, y + 1.92, z + 0.06], [x - 0.9, y + 1.92, z + 0.06]], if late { *h.pal.walls.window_frame } else { *h.pal.smoke.soot }, [0.0, 0.0, 1.0]); }
}

fn bench(h: &mut Hand, [x, y, z]: P) {
    let wood = *h.pal.timber.boards;
    h.block([x, y + 0.42, z], [1.8, 0.45, 0.08], wood);
    h.block([x, y + 0.62, z - 0.24], [1.8, 0.07, 0.42], wood);
    for a in [-0.75f32, 0.75] { h.block([x + a, y, z], [0.09, 0.42, 0.42], *h.pal.iron.plate); }
}

/// A platform of sleepers and somewhere to stand out of the rain.
fn halt(h: &mut Hand, decade: u8) {
    let p = h.pal;
    if decade >= 195 {
        platform(h, 0.0, 1.0, 14.0, 3.6, *p.modern.concrete);
        let glass = *p.modern.sky_glass;
        let at = [-2.0, 0.9, 0.2];
        for (a, b) in [([-1.9f32, -0.7f32], [1.9f32, -0.7f32]), ([-1.9, -0.7], [-1.9, 0.6]), ([1.9, -0.7], [1.9, 0.6])] { h.sheet(&[[at[0] + a[0], at[1] + 0.2, at[2] + a[1]], [at[0] + b[0], at[1] + 0.2, at[2] + b[1]], [at[0] + b[0], at[1] + 2.1, at[2] + b[1]], [at[0] + a[0], at[1] + 2.1, at[2] + a[1]]], glass, [0.0, 0.0, 1.0]); }
        h.block([at[0], at[1] + 2.15, at[2] + 0.1], [4.4, 1.9, 0.14], *p.modern.cladding_white);
        for x in [-1.9f32, 1.9] { h.bar([at[0] + x, at[1], at[2] - 0.7], [at[0] + x, at[1] + 2.2, at[2] - 0.7], h.by(0.1, 0.16, 0.2), *p.modern.mullion); }
        if h.near() { bench(h, [at[0], at[1], at[2] - 0.3]); }
        name_board(h, [3.6, 0.9, 0.2], true);
        h.bar([5.6, 0.9, 0.0], [5.6, 5.4, 0.0], h.by(0.12, 0.18, 0.24), *p.modern.mullion);
        h.block([5.6, 5.3, 0.4], [0.3, 1.1, 0.12], *p.modern.cladding_white);
        return;
    }
    let wood = *p.timber.planks;
    platform(h, 0.0, 1.0, 12.0, 3.2, wood);
    if h.near() { for i in 0..11 { let x = -5.5 + 1.0 * i as f32 + 0.5; h.face(&[[x - 0.03, 0.915, 2.0], [x + 0.03, 0.915, 2.0], [x + 0.03, 0.915, -0.6], [x - 0.03, 0.915, -0.6]], shade(wood, 0.66), [0.0, 1.0, 0.0]); } }
    let boards = *p.timber.boards;
    let front = [hole(FRONT, 0.3, 0.0, 2.6, 1.9, mouth(shade(*p.smoke.soot, 1.6), false))];
    h.body(&Body { foot: false, ..Body::new([-1.8, 0.9, 0.0], [4.6, 1.7, 2.3], boards, wood, *p.walls.window_frame).top(Top::Pitched(0.9, GABLES), *p.slate.works).holes(&front) });
    name_board(h, [3.2, 0.9, -0.1], false);
    h.within([5.2, 0.9, -0.1], 0.0, |h| lamp_post(h, 2.6, 1));
    for i in 0..h.by(3, 2, 0) { h.block([6.3 + 0.3 * i as f32, 0.0, 1.0], [0.34, 1.4, 0.68 - 0.24 * i as f32], wood); }
}

/// The stop of the years of the motor car: a glass room, a flat roof on a few posts, a clock.
fn stop(h: &mut Hand) {
    let p = h.pal;
    let (white, brick, glass) = (*p.modern.cladding_white, *p.brick.pale, *p.modern.curtain_glass);
    h.body(&Body::new([-5.0, 0.0, -3.4], [12.0, 5.4, 3.7], brick, white, white).top(Top::Flat(0.3), *p.modern.gravel).rows(&[Row { y: 0.5, w: 2.2, h: 2.5, every: 2.5, kind: glazed(glass, 2, 2) }]).holes(&[hole(FRONT, 1.2, 0.0, 2.4, 2.6, glazed(glass, 2, 1)), hole(BACK, -1.2, 0.0, 2.4, 2.6, glazed(glass, 2, 1))]));
    h.block([4.2, 0.0, -4.6], [1.6, 1.6, 9.4], brick);
    h.clock([4.2, 8.2, -4.6], 0.8, 0.62);
    platform(h, 0.0, 2.4, 30.0, 4.6, *p.modern.concrete);
    canopy(h, 0.0, 2.0, 20.0, 4.2, white, *p.modern.mullion, false);
    name_board(h, [11.8, 0.9, 1.2], true);
    if h.near() { for x in [-6.0f32, 0.5, 6.5] { bench(h, [x, 0.9, 1.2]); } }
}

/// A roof along a platform on one row of posts. An old one is of iron and has teeth of board along
/// its edge; a late one is as thin as it can be.
#[allow(clippy::too_many_arguments)]
fn canopy(h: &mut Hand, x: f32, z: f32, long: f32, deep: f32, roof: Rgba, post: Rgba, old: bool) {
    let y = 4.3;
    if old {
        let (a, b) = (z - deep * 0.5, z + deep * 0.5);
        for (z0, z1, y0, y1) in [(a, z, y + 0.25, y + 0.95), (z, b, y + 0.95, y + 0.25)] { h.face(&[[x - long * 0.5, y0, z0], [x + long * 0.5, y0, z0], [x + long * 0.5, y1, z1], [x - long * 0.5, y1, z1]], roof, [0.0, 1.0, if z1 > z { 0.6 } else { -0.6 }]); }
        if h.far() { return; }
        // A strip of glass along the ridge, and the valance.
        h.block([x, y + 0.8, z], [long * 0.96, deep * 0.16, 0.36], *h.pal.glass.roof_light);
        for zz in [a, b] { h.block([x, y - 0.12, zz], [long, 0.08, 0.42], *h.pal.walls.window_frame); }
        if h.near() { let (n, step) = share(long, 0.7); for i in 0..n { let q = x - long * 0.5 + step * (i as f32 + 0.5); for (zz, s) in [(b + 0.045, 1.0f32), (a - 0.045, -1.0)] { h.face(&[[q - step * 0.5, y - 0.12, zz], [q + step * 0.5, y - 0.12, zz], [q, y - 0.42, zz]], *h.pal.walls.window_frame, [0.0, 0.0, s]); } } }
        for s in [-1.0f32, 1.0] { h.face(&[[x + s * long * 0.5, y - 0.1, a], [x + s * long * 0.5, y - 0.1, b], [x + s * long * 0.5, y + 0.25, b], [x + s * long * 0.5, y + 0.95, z], [x + s * long * 0.5, y + 0.25, a]], *h.pal.walls.window_frame, [s, 0.0, 0.0]); }
    } else {
        // Two leaves that rise from the posts, and shed their rain between them.
        for s in [-1.0f32, 1.0] { h.sheet(&[[x - long * 0.5, y - 0.1, z], [x + long * 0.5, y - 0.1, z], [x + long * 0.5, y + 0.5, z + s * deep * 0.5], [x - long * 0.5, y + 0.5, z + s * deep * 0.5]], roof, [0.0, 1.0, -s * 0.3]); h.block([x, y + 0.42, z + s * deep * 0.5], [long, 0.1, 0.2], shade(roof, 0.92)); }
        if h.far() { return; }
    }
    let (n, step) = share(long - 1.0, if old { 4.6 } else { 7.0 });
    for i in 0..=n {
        let q = x - (long - 1.0) * 0.5 + step * i as f32;
        if old {
            h.drum([q, 0.9, z], 0.15, 0.11, y - 0.8, h.by(8, 6, 4), post, None);
            if h.near() { h.drum([q, 0.9, z], 0.24, 0.2, 0.7, 8, post, None); for s in [-1.0f32, 1.0] { h.bar([q, y - 1.0, z], [q, y + 0.15, z + s * deep * 0.34], 0.1, post); h.bar([q, y - 1.0, z], [q + s * 0.9, y + 0.1, z], 0.08, post); } }
        } else { h.block([q, 0.9, z], [0.24, 0.34, y - 1.0], post); }
    }
}

/// Two floors in the middle, a wing for those with a first-class ticket and one for the rest, and
/// iron and glass along the platform.
fn town_station(h: &mut Hand) {
    let p = h.pal;
    let brick = h.one(&[*p.brick.red, *p.walls.station, *p.brick.terrace_orange, *p.stone.works], 1);
    let trim = *p.stone.sill;
    let white = *p.walls.window_frame;
    let roof = h.one(&[*p.slate.house, *p.roofs.tile_dark], 2);
    let long = 46.0;
    let arch = paned(2, 5, true);
    for s in [-1.0f32, 1.0] {
        h.body(&Body::new([s * 14.5, 0.0, -4.0], [17.0, 7.0, 4.6], brick, trim, white).top(Top::Pitched(2.6, if s > 0.0 { [End::Hip, End::Party] } else { [End::Party, End::Hip] }), roof).rows(&[Row { y: 1.0, w: 1.2, h: 2.6, every: 2.6, kind: arch }]).holes(&[hole(FRONT, -s * 4.4, 0.0, 1.5, 2.9, leaves(h.paint(), true)), hole(BACK, s * 4.4, 0.0, 1.5, 2.9, leaves(h.paint(), true))]));
        h.course([s * 14.5, 0.0, -4.0], [17.0, 7.0], 4.2, 0.3, 0.16, trim);
        h.stack(s * 15.0, -4.0, 6.2, 8.8, [1.6, 0.8], 3);
    }
    let mid = [0.0, 0.0, -4.2];
    let rows = [Row { y: 5.2, w: 1.2, h: 2.1, every: 2.6, kind: arch }];
    let doors: Vec<Hole> = [FRONT, BACK].into_iter().flat_map(|side| [-3.2f32, 0.0, 3.2].map(|x| hole(side, x, 0.0, 1.8, 3.4, leaves(*p.timber.door, true)))).collect();
    h.body(&Body::new(mid, [12.4, 9.0, 8.4], brick, trim, white).top(Top::Pitched(3.2, HIPS), roof).rows(&rows).holes(&doors));
    h.course(mid, [12.4, 9.0], 4.3, 0.34, 0.16, trim);
    h.course(mid, [12.4, 9.0], 8.0, 0.4, 0.24, trim);
    // The clock looks at the town and at the train.
    h.block([0.0, 9.6, -4.2], [2.7, 2.7, 3.4], brick);
    h.clock([0.0, 11.9, -4.2], 1.35, 0.86);
    h.cap([0.0, 0.0, -4.2], [2.7, 2.7], 12.95, 0.3, 0.2, trim);
    h.drum([0.0, 13.25, -4.2], 2.0, 0.0, 2.8, 4, roof, None);
    platform(h, 0.0, 2.8, long + 10.0, 5.6, *p.ground.shop_pavement);
    canopy(h, 0.0, 2.6, long, 5.4, *p.roofs.station_canopy, [*p.vehicles.engine, *p.roofs.sheet_iron, *p.iron.plate][usize::from(h.turn) % 3], true);
    name_board(h, [long * 0.5 + 2.6, 0.9, 1.6], false);
    name_board(h, [-long * 0.5 - 2.6, 0.9, 1.6], false);
    if h.near() { for x in [-18.0f32, -9.0, 9.0, 18.0] { bench(h, [x, 0.9, 0.7]); } luggage(h, [5.6, 0.9, 1.6]); }
}

/// A house for the master and a room to wait in, under one long roof, with a canopy between two
/// gables.
fn village_station(h: &mut Hand) {
    let p = h.pal;
    let brick = h.one(&[*p.brick.red, *p.walls.station, *p.stone.works, *p.brick.terrace_orange], 1);
    let (trim, white) = (*p.stone.sill, *p.walls.window_frame);
    let roof = h.one(&[*p.slate.house, *p.roofs.tile_dark, *p.slate.house], 2);
    let green = [*p.vehicles.engine, *p.roofs.sheet_iron, *p.vehicles.liveries[1]][usize::from(h.turn) % 3];
    let rows = [Row { y: 0.9, w: 1.0, h: 1.6, every: 2.4, kind: SASH }, Row { y: 4.0, w: 1.0, h: 1.4, every: 2.4, kind: SASH }];
    h.body(&Body::new([-8.0, 0.0, -3.6], [7.0, 8.0, 5.9], brick, trim, white).top(Top::Across(3.0, GABLES), roof).rows(&rows).holes(&[hole(BACK, 0.0, 0.0, 1.0, 2.2, hooded(h.paint()))]));
    h.stack(-8.0, -5.6, 8.0, 10.4, [1.4, 0.7], 3);
    let arch = [Row { y: 1.1, w: 1.0, h: 1.9, every: 2.3, kind: paned(2, 4, true) }];
    h.body(&Body::new([1.2, 0.0, -4.0], [11.4, 6.2, 3.7], brick, trim, white).top(Top::Pitched(2.4, [End::Party, End::Party]), roof).rows(&arch).holes(&[hole(FRONT, 0.0, 0.0, 1.6, 2.6, leaves(green, true)), hole(BACK, 0.0, 0.0, 1.6, 2.6, leaves(green, true))]).show([true, false, true, false]));
    h.body(&Body::new([9.4, 0.0, -3.8], [5.0, 7.2, 3.9], brick, trim, white).top(Top::Across(2.6, GABLES), roof).rows(&arch));
    h.stack(2.4, -4.0, 5.6, 8.0, [1.2, 0.7], 2);
    platform(h, 0.0, 2.6, 34.0, 4.6, *p.ground.shop_pavement);
    canopy(h, 1.2, 1.3, 11.0, 4.0, *p.roofs.station_canopy, green, true);
    name_board(h, [14.4, 0.9, 1.0], false);
    h.within([-13.0, 0.9, 1.0], 0.0, |h| lamp_post(h, 2.9, 1));
    h.within([12.2, 0.9, 1.4], 0.0, |h| lamp_post(h, 2.9, 1));
    if h.near() { bench(h, [-7.6, 0.9, 0.9]); bench(h, [9.4, 0.9, 0.7]); luggage(h, [-3.4, 0.9, 1.6]); }
}

/// Trunks on a hand cart.
fn luggage(h: &mut Hand, at: P) {
    let p = h.pal;
    h.within(at, 0.2, |h| {
        h.block([0.0, 0.42, 0.0], [1.9, 0.9, 0.1], *p.timber.boards);
        for x in [-0.6f32, 0.6] { for z in [-0.5f32, 0.5] { h.wheel([x, 0.24, z], 0.24, 0.07, *p.iron.plate, *p.iron.plate); } }
        h.soft([-0.4, 0.52, 0.0], [0.9, 0.6, 0.5], 0.08, *p.vehicles.horse);
        h.soft([0.45, 0.52, 0.05], [0.6, 0.7, 0.4], 0.06, *p.timber.door);
        h.soft([-0.3, 1.02, 0.0], [0.7, 0.45, 0.3], 0.06, *p.vehicles.carriage);
        h.bar([-0.95, 0.45, 0.0], [-1.5, 1.05, 0.0], 0.06, *p.iron.plate);
    });
}

/// After the second war: a high hall of glass with offices beside it, and a thin tower.
fn late_station(h: &mut Hand) {
    let p = h.pal;
    let (white, glass, brick) = (*p.modern.portland, *p.modern.curtain_glass, *p.brick.pale);
    let dark = *p.modern.mullion;
    h.body(&Body::new([-6.0, 0.0, -5.0], [20.0, 10.0, 9.6], white, white, dark).top(Top::Flat(0.5), *p.modern.gravel).rows(&[Row { y: 0.4, w: 2.2, h: 8.4, every: 2.4, kind: glazed(*p.modern.tower_glass, 1, 5) }]));
    h.block([-6.0, 9.6, -5.0], [23.0, 13.0, 0.45], white);
    let rows = [Row { y: 0.9, w: 2.4, h: 1.9, every: 2.7, kind: glazed(glass, 2, 1) }, Row { y: 4.3, w: 2.4, h: 1.9, every: 2.7, kind: glazed(glass, 2, 1) }];
    h.body(&Body::new([15.0, 0.0, -5.0], [22.0, 8.0, 7.0], brick, white, dark).top(Top::Flat(0.5), *p.modern.gravel).rows(&rows));
    h.body(&Body::new([-19.0, 0.0, -5.0], [6.0, 8.0, 4.0], brick, white, dark).top(Top::Flat(0.4), *p.modern.gravel).rows(&rows[..1]));
    h.block([5.2, 0.0, -9.0], [2.4, 2.4, 17.0], brick);
    h.clock([5.2, 15.2, -9.0], 1.2, 1.0);
    platform(h, 0.0, 3.4, 60.0, 5.4, *p.modern.concrete);
    canopy(h, 0.0, 3.2, 48.0, 5.2, white, dark, false);
    name_board(h, [-27.0, 0.9, 2.4], true);
    name_board(h, [27.0, 0.9, 2.4], true);
    if h.near() { for x in [-20.0f32, -8.0, 8.0, 20.0] { bench(h, [x, 0.9, 1.4]); } }
}

/// The rails that run under a roof. The scene's own lie before the station.
fn track(h: &mut Hand, x0: f32, x1: f32, z: f32) {
    let p = h.pal;
    let long = x1 - x0;
    h.block([(x0 + x1) * 0.5, 0.0, z], [long, 3.6, 0.18], *p.rail.ballast);
    if h.far() { return; }
    if h.near() { let (n, step) = share(long, 1.3); for i in 0..n { h.block([x0 + step * (i as f32 + 0.5), 0.16, z], [0.3, 2.6, 0.1], *p.timber.headframe); } }
    for s in [-0.72f32, 0.72] { h.block([(x0 + x1) * 0.5, 0.24, z + s], [long, h.by(0.12, 0.18, 0.2), 0.14], *p.rail.rails); }
}

/// An arch of iron ribs with glass between them over the rails, `r` from its middle to its foot.
/// It runs along x and stands on a row of columns at either side.
#[allow(clippy::too_many_arguments)]
fn vault(h: &mut Hand, x: f32, z: f32, long: f32, r: f32, foot: f32, flat: f32, glass: Rgba, iron: Rgba) {
    let n = h.by(12, 9, 6);
    let at = |i: f32, k: f32| { let a = PI * i / n as f32; [z + a.cos() * r * k, foot + a.sin() * r * flat * k] };
    for i in 0..n {
        let (a, b) = (at(i as f32, 1.0), at(i as f32 + 1.0, 1.0));
        // Solid at the foot and at the crown, where the smoke comes out; glass between.
        let m = (i as f32 + 0.5) / n as f32;
        let solid = !(0.16..=0.84).contains(&m) || (0.45..0.55).contains(&m);
        let c = if solid { shade(iron, 1.5) } else { glass };
        h.sheet(&[[x - long * 0.5, a[1], a[0]], [x + long * 0.5, a[1], a[0]], [x + long * 0.5, b[1], b[0]], [x - long * 0.5, b[1], b[0]]], c, [0.0, (a[1] + b[1]) * 0.5 - foot + 0.1, (a[0] + b[0]) * 0.5 - z]);
    }
    let (m, step) = share(long, h.by(6.0, 11.0, 24.0));
    for j in 0..=m {
        let q = x - long * 0.5 + step * j as f32;
        for i in 0..n { let (a, b) = (at(i as f32, 1.012), at(i as f32 + 1.0, 1.012)); h.bar([q, a[1], a[0]], [q, b[1], b[0]], h.by(0.34, 0.42, 0.6), iron); }
        if !h.far() { for s in [-1.0f32, 1.0] { h.drum([q, 0.0, z + s * r], 0.26, 0.2, foot, h.by(8, 6, 4), iron, None); } }
    }
    // The end is glazed down to where the engines come in.
    for s in [-1.0f32, 1.0] {
        let q = x + s * long * 0.5;
        let low = foot + r * flat * 0.34;
        let ring: Vec<P> = (0..=n).map(|i| at(i as f32, 1.0)).filter(|p| p[1] >= low - 0.01).map(|p| [q, p[1], p[0]]).collect();
        if ring.len() < 3 { continue; }
        let (first, last) = (ring[0], ring[ring.len() - 1]);
        let mut fan = vec![[q, low, first[2]]];
        fan.extend(&ring);
        fan.push([q, low, last[2]]);
        h.sheet(&fan, glass, [s, 0.0, 0.0]);
        if h.near() { for k in 1..8 { let zz = first[2] + (last[2] - first[2]) * k as f32 / 8.0; let t = ((zz - z) / r).clamp(-1.0, 1.0); h.bar([q + s * 0.05, low, zz], [q + s * 0.05, foot + (1.0 - t * t).sqrt() * r * flat, zz], 0.13, iron); } }
        h.bar([q, low, first[2]], [q, low, last[2]], h.by(0.3, 0.4, 0.5), iron);
    }
}

/// A palace to buy a ticket in, and behind it halls of glass as wide as six trains.
fn great_station(h: &mut Hand, size: u8) {
    let p = h.pal;
    let halls = if size >= 4 { 3 } else { 1 };
    let long = if size >= 4 { 110.0 } else { 84.0 };
    let stone = h.one(&[*p.stone.church, *p.brick.red, *p.stone.limestone, *p.brick.terrace_orange], 1);
    let trim = *p.stone.limestone;
    let white = *p.walls.window_frame;
    let (iron, glass) = ([*p.vehicles.engine, *p.vehicles.engine_jacket, *p.roofs.sheet_iron][usize::from(h.turn) % 3], *p.glass.roof_light);
    let r = 12.0;
    let back = -14.0;
    for k in 0..halls {
        let z = r + 2.0 * r * k as f32;
        vault(h, 0.0, z, long, r, 5.2, 1.0, glass, iron);
        for t in [-7.6f32, 0.6] { track(h, -long * 0.5 - 2.0, long * 0.5 + 2.0, z + t + 1.6); }
        platform(h, 0.0, z - 2.0, long + 6.0, 4.0, *p.ground.shop_pavement);
        if k == 0 { platform(h, 0.0, z - 10.6, long, 3.6, *p.ground.shop_pavement); }
        platform(h, 0.0, z + 7.4, long + 6.0, 6.0, *p.ground.shop_pavement);
        if h.near() { for i in 0..6 { bench(h, [-30.0 + 12.0 * i as f32, 0.9, z - 2.0]); } }
    }
    // The house in front of the town: its back is to the rails.
    let t = 13.4;
    let rows = [Row { y: 1.0, w: 1.7, h: 3.4, every: 3.3, kind: paned(3, 5, true) }, Row { y: 5.9, w: 1.5, h: 2.6, every: 3.3, kind: paned(2, 4, true) }, Row { y: 9.7, w: 1.4, h: 2.1, every: 3.3, kind: SASH }];
    let house = [0.0, 0.0, back + 6.0];
    let wide = long * 0.92;
    h.body(&Body::new(house, [wide, 11.6, t], stone, trim, white).top(Top::Pitched(4.2, HIPS), *p.slate.town).rows(&rows));
    h.course(house, [wide, 11.6], 5.1, 0.42, 0.2, trim);
    h.course(house, [wide, 11.6], t - 0.4, 0.56, 0.36, trim);
    // One arch as large as the train shed's, so that nobody has to ask where to go in.
    let mid = [0.0, 0.0, back + 5.0];
    let gate = [hole(BACK, 0.0, 0.0, 9.0, 14.0, paned(8, 10, true))];
    h.body(&Body::new(mid, [15.0, 15.6, t + 4.6], stone, trim, white).top(Top::Across(4.6, GABLES), *p.slate.town).holes(&gate));
    h.course(mid, [15.0, 15.6], t + 4.1, 0.6, 0.4, trim);
    if !h.far() { for x in [-5.6f32, 5.6] { h.block([x, 0.0, back - 3.0], [1.3, 0.8, t + 4.2], trim); } for i in -1..=1 { h.block([3.0 * i as f32, 0.0, back - 2.9], [1.8, 0.4, 3.0], *p.timber.door); } h.block([0.0, 3.6, back - 4.2], [13.0, 3.6, 0.3], iron); }
    h.clock([0.0, t + 6.6, back + 5.0], 7.9, 1.3);
    // And a tower to set one's watch by.
    let (tx, tz, side, high) = (wide * 0.5 - 5.4, back + 5.4, 6.6, if size >= 4 { 40.0 } else { 31.0 });
    let slits: Vec<Hole> = (0..4).map(|s| hole(s, 0.0, t + 2.4, 1.5, high * 0.24, paned(2, 7, true))).collect();
    h.body(&Body::new([tx, 0.0, tz], [side, side + 6.0, high], stone, trim, white).rows(&rows).holes(&slits));
    h.cap([tx, 0.0, tz], [side, side + 6.0], high - 0.2, 0.7, 0.4, trim);
    h.block([tx, high + 0.5, tz], [side * 0.92, side * 0.92, 5.6], stone);
    h.clock([tx, high + 3.4, tz], side * 0.46, side * 0.33);
    h.cap([tx, 0.0, tz], [side * 0.92, side * 0.92], high + 6.0, 0.5, 0.4, trim);
    h.drum([tx, high + 6.5, tz], side * 0.72, 0.0, side * 1.15, 4, *p.slate.town, None);
    h.flag([tx, high + 6.5 + side, tz], 5.0, *p.roofs.awnings[0]);
    for x in [-0.36f32, -0.18, 0.18] { h.stack(wide * x, back + 6.0, t + 2.0, t + 6.4, [2.0, 1.0], 4); }
}

/// Bones of white steel with glass in the gaps, over everything: rails, shops, those who wait.
fn white_station(h: &mut Hand, size: u8) {
    let p = h.pal;
    let (white, glass) = (*p.modern.cladding_white, *p.modern.sky_glass);
    let long = if size >= 4 { 120.0 } else { 92.0 };
    let deep = if size >= 4 { 58.0 } else { 34.0 };
    let z = deep * 0.5 - 6.0;
    let tracks = if size >= 4 { 3 } else { 2 };
    for k in 0..tracks {
        let zz = z - deep * 0.5 + 9.0 + 14.0 * k as f32;
        platform(h, 0.0, zz, long + 8.0, 5.6, *p.modern.concrete);
        for s in [4.8f32, 8.9] { track(h, -long * 0.5 - 4.0, long * 0.5 + 4.0, zz + s); }
        if h.near() { for i in 0..5 { bench(h, [-32.0 + 16.0 * i as f32, 0.9, zz]); } }
    }
    // The shell: highest in the middle of its length, low at its ends.
    let ribs = h.by(24, 14, 8);
    let n = h.by(10, 7, 5);
    let point = |i: usize, j: usize| -> P {
        let u = i as f32 / ribs as f32 * 2.0 - 1.0;
        let a = PI * j as f32 / n as f32;
        let up = (0.42 + 0.58 * (1.0 - u * u)) * deep * 0.36;
        [u * long * 0.5, 0.6 + a.sin().max(0.0).powf(0.8) * up, z + a.cos() * deep * 0.5 * (0.93 + 0.07 * (1.0 - u * u))]
    };
    for i in 0..ribs {
        for j in 0..n {
            let q = [point(i, j), point(i + 1, j), point(i + 1, j + 1), point(i, j + 1)];
            let c = if i % 2 == 0 || !(1..n - 1).contains(&j) { white } else { glass };
            // Open near the ground, so that one walks in anywhere.
            if j == 0 || j == n - 1 { continue; }
            h.sheet(&q, c, [0.0, 1.0, ((j as f32 + 0.5) / n as f32 - 0.5) * -2.0]);
        }
    }
    let t = h.by(0.4, 0.5, 0.8);
    for i in 0..=ribs { if i % 2 == 1 && h.far() { continue; } for j in 0..n { h.bar(point(i, j), point(i, j + 1), t, white); } }
    // Under it, shops in a low house of glass, and a mast with the clock.
    let back = z - deep * 0.5 - 3.0;
    h.body(&Body::new([0.0, 0.0, back], [long * 0.55, 6.0, 5.0], white, white, white).top(Top::Flat(0.4), *p.modern.green_roof).rows(&[Row { y: 0.3, w: 3.0, h: 3.8, every: 3.2, kind: glazed(glass, 2, 2) }]));
    let c = h.bright();
    if !h.far() { h.painted([0.0, 0.0, back], [long * 0.55, 6.0], BACK, [4.2, 4.8], 6.4, 5.0, &c); }
    h.block([long * 0.36, 0.0, back - 1.0], [1.4, 1.4, 16.0], white);
    h.clock([long * 0.36, 14.2, back - 1.0], 0.9, 1.3);
}

// ---------------------------------------------------------------- beside the way

/// The keeper lives in a cottage like any other, with a view of his gates.
fn cottage(turn: u8, detail: Detail) -> Option<Mesh> {
    let (wall, roof, style) = [(Ink::Limewash, Ink::Slate, Style::Cottage), (Ink::RedBrick, Ink::Slate, Style::Cottage), (Ink::Limewash, Ink::RedTile, Style::Cottage), (Ink::GreyStone, Ink::Slate, Style::Cottage)][usize::from(turn) % 4];
    let mut m = houses::make(&House { style, decade: 181, wide: 74, deep: 58, storeys: 1, wall, roof, joined: [false; 2], shop: false, state: State::InUse }, turn, detail)?;
    crate::taken::to_the_middle(&mut m);
    Some(m)
}

/// Eight sides, so that he sees who comes from both ways, and the board with what each pays.
fn toll_house(h: &mut Hand) {
    let p = h.pal;
    let wall = h.one(&[*p.walls.limewash, *p.stone.works, *p.stone.limestone, *p.walls.cream], 1);
    let white = *p.walls.window_frame;
    let (r, t) = (2.9, 3.1);
    let slate = *p.slate.house;
    h.drum([0.0, 0.0, 0.6], r, r, t, 8, wall, None);
    h.drum([0.0, t - 0.04, 0.6], r + 0.5, 0.25, 2.0, 8, slate, Some(slate));
    h.body(&Body::new([0.0, 0.0, -2.6], [5.0, 3.6, t], wall, *p.stone.sill, white).top(Top::Across(1.6, [End::Party, End::Hip]), slate).rows(&[Row { y: 0.9, w: 0.9, h: 1.2, every: 2.2, kind: SASH }]));
    h.stack(0.0, -1.2, t + 0.9, t + 3.6, [0.9, 0.9], 2);
    if h.far() { return; }
    let flat = r * (PI / 8.0).cos();
    for (k, i) in [1usize, 2, 3].into_iter().enumerate() {
        let a = TAU * (i as f32) / 8.0;
        let (c, q) = (a.cos(), a.sin());
        let pane = |half: f32, y0: f32, y1: f32, out: f32, col: Rgba, h: &mut Hand| { let f = flat + out; h.face(&[[c * f - q * half, y0, 0.6 + q * f + c * half], [c * f + q * half, y0, 0.6 + q * f - c * half], [c * f + q * half, y1, 0.6 + q * f - c * half], [c * f - q * half, y1, 0.6 + q * f + c * half]], col, [c, 0.0, q]); };
        if k == 1 { pane(0.52, 0.0, 2.1, 0.04, h.paint(), h); if h.near() { pane(0.72, 2.25, 2.95, 0.05, white, h); pane(0.6, 2.35, 2.45, 0.08, *p.smoke.soot, h); pane(0.6, 2.6, 2.7, 0.08, *p.smoke.soot, h); } } else { pane(0.52, 0.9, 2.2, 0.04, white, h); pane(0.42, 1.0, 2.1, 0.07, *p.glass.window, h); }
    }
    // The bar itself, half up.
    h.bar([-r - 0.6, 0.0, 2.8], [-r - 0.6, 1.3, 2.8], h.by(0.22, 0.26, 0.3), white);
    h.bar([-r - 0.6, 1.1, 2.8], [-r - 0.6, 3.6, 5.6], h.by(0.12, 0.18, 0.2), white);
}

/// He has to see the line both ways, so he works upstairs behind glass.
fn signal_box(h: &mut Hand) {
    let p = h.pal;
    let brick = h.one(&[*p.brick.red, *p.stone.works, *p.brick.terrace_orange], 1);
    let (white, slate) = (*p.walls.window_frame, *p.slate.house);
    let paint = h.one(&[*p.walls.cream, *p.vehicles.engine, *p.vehicles.livery_pale], 2);
    let [w, d] = [6.0, 3.8];
    h.body(&Body::new([0.0; 3], [w, d, 2.9], brick, *p.stone.sill, white).rows(&[Row { y: 0.9, w: 0.8, h: 1.1, every: 2.0, kind: paned(2, 2, true) }]).lit([true, false, true, false]));
    let glass = *p.glass.window;
    h.body(&Body { foot: false, ..Body::new([0.0, 2.9, 0.0], [w + 0.3, d + 0.3, 2.7], paint, white, white).top(Top::Pitched(1.5, HIPS), slate).rows(&[Row { y: 0.95, w: 1.3, h: 1.35, every: 1.42, kind: glazed(glass, 2, 2) }]) });
    if h.far() { return; }
    h.stack(1.9, -0.8, 6.0, 7.7, [0.6, 0.6], 1);
    // The stair on the outside.
    let wood = *p.timber.planks;
    let n = h.by(9, 5, 0);
    for i in 0..n { let k = i as f32 / n as f32; h.block([-w * 0.5 - 0.7, 2.8 * k, 1.9 - 2.9 * k], [0.9, 0.36, 0.12], wood); }
    for s in [-1.1f32, -0.3] { h.bar([-w * 0.5 + s, 0.0, 2.1], [-w * 0.5 + s, 2.9, -0.9], h.by(0.1, 0.15, 0.2), white); h.bar([-w * 0.5 + s, 0.9, 2.1], [-w * 0.5 + s, 3.8, -0.9], h.by(0.07, 0.11, 0.2), white); }
    h.block([-w * 0.5 - 0.7, 2.78, -1.2], [1.2, 1.0, 0.12], wood);
    h.block([0.0, 3.05, d * 0.5 + 0.22], [2.4, 0.08, 0.5], white);
    if h.near() { h.block([0.0, 3.2, d * 0.5 + 0.27], [2.0, 0.04, 0.2], *p.smoke.soot); }
}

/// An arm on a post, up or down; later three lamps.
fn signal(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let (white, red) = (*p.walls.window_frame, *p.walls.lighthouse_red);
    if decade >= 196 {
        let dark = *p.modern.mullion;
        h.bar([0.0; 3], [0.0, 5.4, 0.0], h.by(0.16, 0.22, 0.3), *p.modern.shed_roof);
        h.soft([0.0, 3.9, 0.12], [0.75, 0.24, 1.9], 0.1, dark);
        if !h.far() {
            let on = usize::from(h.turn) % 3;
            for (i, c) in [*p.vehicles.liveries_late[3], *p.vehicles.warning, red].into_iter().enumerate() { h.disc([0.0, 4.25 + 0.55 * i as f32, 0.27], 0.2, h.by(10, 6, 4), [0.0, 0.0, 1.0], if i == on { shade(c, 1.35) } else { shade(c, 0.3) }); }
            h.bars(&[[-0.3, 0.0, -0.25], [-0.3, 3.8, -0.25]], h.by(0.05, 0.09, 0.2), *p.modern.shed_roof);
            h.bars(&[[0.3, 0.0, -0.25], [0.3, 3.8, -0.25]], h.by(0.05, 0.09, 0.2), *p.modern.shed_roof);
            if h.near() { for i in 0..9 { h.bar([-0.3, 0.4 + 0.4 * i as f32, -0.25], [0.3, 0.4 + 0.4 * i as f32, -0.25], 0.04, *p.modern.shed_roof); } }
        }
        return;
    }
    let t = 7.0;
    h.block([0.0; 3], [0.34, 0.34, t], white);
    h.drum([0.0, t, 0.0], 0.3, 0.0, 0.7, 4, red, None);
    let up = if h.turn % 2 == 0 { 0.0f32 } else { 0.85 };
    let (y, long) = (t - 0.8, 1.75);
    let (c, s) = (up.cos(), up.sin());
    let arm = |a: f32, b: f32| [0.1 + a * c - b * s, y + a * s + b * c, 0.26];
    h.sheet(&[arm(-0.2, -0.17), arm(long, -0.17), arm(long, 0.17), arm(-0.2, 0.17)], red, [0.0, 0.0, 1.0]);
    if h.far() { return; }
    let stripe = |a: f32, b: f32| { let q = arm(a, b); [q[0], q[1], 0.29] };
    h.face(&[stripe(long - 0.55, -0.17), stripe(long - 0.32, -0.17), stripe(long - 0.32, 0.17), stripe(long - 0.55, 0.17)], white, [0.0, 0.0, 1.0]);
    h.block([-0.3, y - 0.25, 0.2], [0.26, 0.22, 0.42], *p.iron.plate);
    if h.near() { h.disc([-0.3, y - 0.02, 0.33], 0.1, 6, [0.0, 0.0, 1.0], *p.glass.lighthouse_lamp); for x in [-0.22f32, 0.22] { h.bar([x, 0.0, -0.5], [x, y - 0.4, -0.3], 0.05, *p.iron.plate); } for i in 0..12 { let v = 0.5 + 0.45 * i as f32; h.bar([-0.22, v, -0.47], [0.22, v, -0.47], 0.04, *p.iron.plate); } }
}

/// Gates that shut the road when a train comes; later a barrier with lamps.
fn crossing(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let (white, red) = (*p.walls.window_frame, *p.walls.lighthouse_red);
    let (w, d) = (9.0f32, 5.6f32);
    // Boards between the rails and beside them, level for wheels.
    for (z, wide) in [(0.0f32, 1.2f32), (-1.35, 0.8), (1.35, 0.8)] { h.block([0.0, 0.0, z], [w * 0.62, wide, 0.14], shade(*p.timber.logs, 0.9)); }
    for s in [-1.0f32, 1.0] {
        h.within([s * w * 0.5, 0.0, s * d * 0.5], if s > 0.0 { PI } else { 0.0 }, |h| {
            if decade >= 196 {
                h.block([0.0; 3], [0.6, 0.5, 1.1], *p.vehicles.warning);
                let n = h.by(8, 5, 2);
                for i in 0..n { let (a, b) = (0.2 + (w * 0.62) * i as f32 / n as f32, 0.2 + (w * 0.62) * (i + 1) as f32 / n as f32); h.bar([a, 0.95 + a * 0.02, 0.1], [b, 0.95 + b * 0.02, 0.1], h.by(0.13, 0.18, 0.24), if i % 2 == 0 { red } else { white }); }
                h.bar([-0.7, 0.0, 0.4], [-0.7, 3.0, 0.4], h.by(0.12, 0.17, 0.2), white);
                if !h.far() { h.block([-0.7, 2.0, 0.5], [0.95, 0.12, 0.42], *p.smoke.soot); for a in [-0.25f32, 0.25] { h.disc([-0.7 + a, 2.2, 0.58], 0.15, 6, [0.0, 0.0, 1.0], red); } for k in [-1.0f32, 1.0] { h.bar([-1.2, 2.85 - k * 0.32, 0.5], [-0.2, 2.85 + k * 0.32, 0.5], h.by(0.14, 0.18, 0.2), white); } }
                return;
            }
            let (long, t) = (w * 0.72, 1.35);
            h.block([0.0; 3], [0.32, 0.32, 1.9], white);
            h.drum([0.0, 1.9, 0.0], 0.26, 0.0, 0.3, 4, white, None);
            let k = h.by(0.1, 0.15, 0.24);
            for y in [0.25f32, t * 0.6, t] { h.bar([0.0, y, 0.0], [long, y, 0.0], k, white); }
            if h.far() { return; }
            for i in 1..=4 { let x = long * i as f32 / 4.0; h.bar([x, 0.25, 0.0], [x, t, 0.0], k, white); }
            h.bar([0.0, t + 0.45, 0.0], [long, 0.25, 0.0], k * 0.7, white);
            h.disc([long * 0.5, t * 0.62, 0.1], 0.42, h.by(12, 8, 6), [0.0, 0.0, 1.0], red);
            h.disc([long * 0.5, t * 0.62, -0.1], 0.42, h.by(12, 8, 6), [0.0, 0.0, -1.0], red);
            h.block([long * 0.5, t, 0.0], [0.24, 0.2, 0.34], *p.iron.plate);
        });
    }
}

// ---------------------------------------------------------------- cranes on a quay

/// A post, a jib and a wheel to walk in: two men lift a barrel with it.
fn hand_crane(h: &mut Hand) {
    let p = h.pal;
    let (wood, plank) = (*p.timber.headframe, *p.timber.boards);
    h.block([0.0; 3], [2.6, 2.6, 0.5], *p.stone.works);
    h.tube([0.0, 0.5, 0.0], [0.0, 5.4, 0.0], 0.28, 0.22, h.by(8, 6, 4), wood, Some(wood));
    let tip = [0.0, 7.2, 4.6];
    let t = h.by(0.26, 0.3, 0.4);
    h.bar([0.0, 1.4, 0.2], tip, t, wood);
    h.bar([0.0, 5.2, 0.0], tip, t * 0.6, wood);
    h.bar([0.0, 4.4, 0.0], [0.0, 4.4, -1.7], t * 0.8, wood);
    // The wheel.
    h.within([0.0, 0.0, -1.5], FRAC_PI_2, |h| h.spoked([0.0, 2.2, 0.0], 1.6, 0.9, 4, plank, wood));
    if h.far() { return; }
    for s in [-1.0f32, 1.0] { h.bar([s * 0.65, 0.4, -2.4], [s * 0.65, 2.3, -1.5], t * 0.7, wood); h.bar([s * 0.65, 0.4, -0.7], [s * 0.65, 2.3, -1.5], t * 0.7, wood); }
    let rope = *p.rail.rope;
    h.bar(tip, [0.0, 2.6, 4.6], h.by(0.06, 0.1, 0.2), rope);
    h.drum([0.0, 1.5, 4.6], 0.42, 0.42, 1.0, h.by(9, 6, 4), plank, Some(shade(plank, 1.15)));
}

/// A portal on rails, a cabin that turns on it, and a long jib of lattice.
fn steam_crane(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let steel = [*p.iron.steelwork, *p.vehicles.engine_jacket, *p.iron.plate, *p.vehicles.engine][usize::from(h.turn) % 4];
    let (w, d, y) = (5.6, 5.6, 6.0);
    let t = h.by(0.4, 0.46, 0.6);
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] { h.bar([x * w * 0.5, 0.0, z * d * 0.5], [x * w * 0.36, y, z * d * 0.36], t, steel); if !h.far() { h.block([x * w * 0.5, 0.0, z * d * 0.5], [0.5, 1.2, 0.5], *p.iron.plate); } }
        if !h.far() { h.bar([x * w * 0.46, y * 0.4, -d * 0.45], [x * w * 0.46, y * 0.4, d * 0.45], t * 0.7, steel); h.bar([x * w * 0.46, y * 0.4, -d * 0.45], [x * w * 0.36, y, d * 0.36], t * 0.6, steel); }
    }
    h.block([0.0, y, 0.0], [w * 0.84, d * 0.84, 0.5], steel);
    let swing = (f32::from(h.turn) / 8.0 - 0.45) * 1.6;
    let electric = decade >= 192;
    h.within([0.0, y + 0.5, 0.0], swing, |h| {
        let cab = if electric { *p.modern.portland } else { *p.timber.boards };
        h.drum([0.0; 3], 1.7, 1.7, 0.35, h.by(12, 8, 6), *p.iron.plate, Some(*p.iron.plate));
        h.body(&Body { foot: false, ..Body::new([0.0, 0.35, -0.9], [2.8, 4.0, 2.7], cab, cab, *p.walls.window_frame).top(Top::Across(0.7, GABLES), *p.slate.works).rows(&[Row { y: 1.1, w: 0.9, h: 1.0, every: 1.3, kind: glazed(*p.glass.window, 1, 1) }]) });
        if !electric { h.drum([0.7, 2.8, -1.7], 0.32, 0.28, 2.0, h.by(8, 6, 4), *p.iron.plate, Some(*p.smoke.soot)); }
        h.block([0.0, 0.5, -3.3], [2.4, 1.0, 1.4], *p.iron.plate);
        let tip = [0.0, 13.6, 9.6];
        h.girder([0.0, 0.8, 1.0], tip, 0.9, 1.1, 9, h.by(0.18, 0.24, 0.4), steel);
        h.bar([0.0, 3.6, -1.6], tip, h.by(0.1, 0.16, 0.24), *p.iron.plate);
        h.bar([0.0, 3.0, -2.4], [0.0, 4.4, -1.6], 0.2, steel);
        h.bar(tip, [0.0, 0.6, 9.6], h.by(0.07, 0.12, 0.2), *p.iron.plate);
        if !h.far() { h.soft([0.0, -0.6, 9.6], [1.7, 1.2, 1.0], 0.1, *p.timber.planks); h.bar([-0.7, 0.4, 9.6], [0.0, 1.1, 9.6], 0.06, *p.rail.rope); h.bar([0.7, 0.4, 9.6], [0.0, 1.1, 9.6], 0.06, *p.rail.rope); }
    });
}

/// As tall as a church and as wide as six lorries, with an arm over the whole ship.
fn box_crane(h: &mut Hand) {
    let p = h.pal;
    let paint = [*p.vehicles.driverless, *p.vehicles.liveries_late[0], *p.vehicles.liveries_late[1], *p.modern.cladding_white][usize::from(h.turn) % 4];
    let (w, d, y) = (16.0, 18.0, 30.0);
    let t = h.by(1.2, 1.3, 1.5);
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] { h.bar([x * w * 0.5, 1.4, z * d * 0.5], [x * w * 0.5, y, z * d * 0.5], t, paint); h.block([x * w * 0.5, 0.0, z * d * 0.5], [5.0, 1.0, 1.5], *p.iron.plate); }
        h.bar([x * w * 0.5, 13.0, -d * 0.5], [x * w * 0.5, 13.0, d * 0.5], t, paint);
        h.bar([x * w * 0.5, y, -d * 0.5], [x * w * 0.5, y, d * 0.5], t, paint);
        if !h.far() { h.bar([x * w * 0.5, 13.0, -d * 0.5], [x * w * 0.5, y, d * 0.5], t * 0.55, paint); }
    }
    for z in [-1.0f32, 1.0] { h.bar([-w * 0.5, 13.0, z * d * 0.5], [w * 0.5, 13.0, z * d * 0.5], t, paint); h.bar([-w * 0.5, y, z * d * 0.5], [w * 0.5, y, z * d * 0.5], t, paint); }
    // The arm: two beams from far behind to far over the water.
    let (z0, z1) = (-d * 0.5 - 13.0, d * 0.5 + 34.0);
    for x in [-2.6f32, 2.6] { h.bar([x, y + 1.4, z0], [x, y + 1.4, z1], t * 1.15, paint); }
    if !h.far() { let (n, step) = share(z1 - z0, h.by(5.0, 9.0, 20.0)); for i in 0..=n { let z = z0 + step * i as f32; h.bar([-2.6, y + 1.4, z], [2.6, y + 1.4, z], t * 0.5, paint); } }
    let top = [0.0, y + 17.0, d * 0.5 - 2.0];
    for x in [-1.0f32, 1.0] { h.bar([x * w * 0.42, y, d * 0.5], [x * 1.2, top[1], top[2]], t * 0.8, paint); h.bar([x * w * 0.42, y, -d * 0.5], [x * 1.2, top[1], top[2]], t * 0.55, paint); }
    for z in [z1 - 3.0, d * 0.5 + 15.0, z0 + 3.0] { h.bar(top, [0.0, y + 2.0, z], h.by(0.26, 0.36, 0.5), paint); }
    h.block([0.0, y + 1.9, z0 + 6.5], [6.4, 9.0, 3.6], *p.modern.cladding_white);
    // The cabin rides out with the box it holds.
    let z = d * 0.5 + 6.0 + 22.0 * h.luck(4);
    h.block([0.0, y - 0.2, z], [4.4, 4.0, 1.0], *p.vehicles.warning);
    h.block([2.6, y - 3.0, z], [2.0, 2.2, 2.2], *p.modern.tower_glass);
    let low = 9.0 + 12.0 * h.luck(5);
    if !h.far() { for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { h.bar([a * 1.4, y, z + b * 1.0], [a * 2.8, low + 3.2, z + b * 1.0], h.by(0.09, 0.15, 0.2), *p.iron.plate); } }
    h.block([0.0, low + 2.7, z], [12.2, 2.5, 0.5], *p.vehicles.warning);
    let hue = pick(&p.vehicles.containers, h.luck(6));
    steel_box(h, [0.0, low, z], 12.2, hue);
}

/// One of the boxes that ships carry, its walls folded.
pub(crate) fn steel_box(h: &mut Hand, [x, y, z]: P, long: f32, col: Rgba) {
    h.block([x, y, z], [long, 2.44, 2.6], col);
    if h.far() { return; }
    let (n, step) = share(long, h.by(1.2, 3.0, 6.0));
    for s in [-1.0f32, 1.0] {
        for i in 0..n { let q = x - long * 0.5 + step * (i as f32 + 0.5); h.face(&[[q - step * 0.22, y + 0.2, z + s * 1.25], [q + step * 0.22, y + 0.2, z + s * 1.25], [q + step * 0.22, y + 2.4, z + s * 1.25], [q - step * 0.22, y + 2.4, z + s * 1.25]], shade(col, if s > 0.0 { 0.84 } else { 0.72 }), [0.0, 0.0, s]); }
        if h.near() { for a in [-0.5f32, 0.5] { h.face(&[[x + s * (long * 0.5 + 0.03), y + 0.2, z + a - 0.42], [x + s * (long * 0.5 + 0.03), y + 0.2, z + a + 0.42], [x + s * (long * 0.5 + 0.03), y + 2.4, z + a + 0.42], [x + s * (long * 0.5 + 0.03), y + 2.4, z + a - 0.42]], shade(col, 1.15), [s, 0.0, 0.0]); } }
    }
}

// ---------------------------------------------------------------- wires and lamps

/// Poles joined at the head while the current was young, then towers of lattice.
fn pylon(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let china = *p.brick.dark;
    if decade < 192 {
        let wood = *p.vehicles.boat_mast;
        let t = 14.0;
        for x in [-1.6f32, 1.6] { h.tube([x, 0.0, 0.0], [x, t, 0.0], h.by(0.17, 0.2, 0.3), 0.13, h.by(7, 5, 4), wood, None); }
        h.bar([-3.4, t - 0.7, 0.0], [3.4, t - 0.7, 0.0], h.by(0.2, 0.26, 0.36), wood);
        if !h.far() { h.bar([-1.6, t - 4.4, 0.0], [1.6, t - 1.2, 0.0], h.by(0.12, 0.18, 0.2), wood); h.bar([1.6, t - 4.4, 0.0], [-1.6, t - 1.2, 0.0], h.by(0.12, 0.18, 0.2), wood); for x in [-3.0f32, 0.0, 3.0] { h.drum([x, t - 1.4, 0.0], 0.14, 0.2, 0.6, h.by(7, 5, 4), china, None); } }
        return;
    }
    let steel = *p.iron.steelwork;
    let t = if decade >= 195 { 40.0 } else { 27.0 };
    let (waist, foot) = (t * 0.64, t * 0.2);
    let thick = h.by(0.26, 0.36, 0.7);
    h.lattice([0.0; 3], [foot, 1.9], waist, 6, thick, steel);
    h.lattice([0.0, waist, 0.0], [1.9, 0.9], t - waist, 4, thick * 0.8, steel);
    for (k, reach) in [(0.68f32, 0.17f32), (0.8, 0.205), (0.92, 0.15)] {
        let (y, r) = (t * k, t * reach);
        for s in [-1.0f32, 1.0] {
            for z in [-0.6f32, 0.6] { h.bar([s * 0.7, y, z], [s * r, y + 0.15, 0.0], thick * 0.6, steel); }
            h.bar([s * 0.6, y + t * 0.045, 0.0], [s * r, y + 0.15, 0.0], thick * 0.6, steel);
            if !h.far() { let n = h.by(5, 2, 0); for i in 0..n { h.drum([s * r, y - 0.35 - 1.9 * (i as f32 + 1.0) / n as f32, 0.0], h.by(0.2, 0.26, 0.3), h.by(0.12, 0.2, 0.3), 1.9 / n as f32 * 0.7, h.by(7, 5, 4), china, None); } }
        }
    }
}

/// Transformers behind a fence, frames with wires, and a hut.
fn substation(h: &mut Hand) {
    let p = h.pal;
    let (w, d) = (24.0f32, 18.0f32);
    let (steel, plate, china) = (*p.modern.shed_roof, *p.iron.steelwork, *p.brick.dark);
    h.railing(&[[-w * 0.5, 0.0, d * 0.5], [w * 0.5, 0.0, d * 0.5], [w * 0.5, 0.0, -d * 0.5], [-w * 0.5, 0.0, -d * 0.5], [-w * 0.5, 0.0, d * 0.5]], 2.2, 2.0, plate);
    h.capped([0.0, 0.0, 0.0], [w * 0.96, d * 0.94, 0.12], *p.modern.concrete, *p.ground.washed_gravel);
    for x in [-7.0f32, 0.0] {
        h.soft([x, 0.3, 3.4], [3.4, 2.3, 2.8], 0.2, plate);
        for s in [-1.0f32, 1.0] { for k in 0..h.by(5, 2, 1) { let n = h.by(5, 2, 1) as f32; h.block([x + s * 2.1, 0.5, 3.4 - 0.9 + 1.8 * (k as f32 + 0.5) / n], [0.8, h.by(0.14, 0.5, 1.6), 2.2], shade(plate, 0.86)); } }
        h.tube([x - 1.2, 3.7, 2.7], [x + 1.2, 3.7, 2.7], 0.36, 0.36, h.by(9, 6, 4), plate, Some(plate));
        for (i, a) in [-0.9f32, 0.0, 0.9].into_iter().enumerate() { let lean = (i as f32 - 1.0) * 0.4; h.tube([x + a, 3.0, 3.6], [x + a + lean, 5.0, 3.9], 0.2, 0.1, h.by(7, 5, 4), china, None); }
    }
    let t = h.by(0.24, 0.3, 0.5);
    for z in [-1.6f32, -6.0] {
        for x in [-10.0f32, -3.5, 3.0] { h.lattice([x, 0.0, z], [0.9, 0.7], 7.4, 4, t * 0.5, steel); }
        h.girder([-10.4, 7.4, z], [3.4, 7.4, z], 0.6, 0.6, 9, t * 0.5, steel);
        if !h.far() { for i in 0..6 { let x = -9.0 + 2.2 * i as f32; h.drum([x, 6.1, z], 0.1, 0.22, 1.2, h.by(7, 5, 4), china, None); } }
    }
    if h.near() { for i in 0..6 { let x = -9.0 + 2.2 * i as f32; h.bar([x, 6.1, -6.0], [x, 6.1, -1.6], 0.05, *p.iron.plate); } }
    for i in 0..5 { let x = -9.0 + 2.6 * i as f32; h.drum([x, 0.1, -3.9], 0.24, 0.16, 2.6, h.by(7, 5, 4), china, Some(steel)); }
    h.body(&Body::new([8.0, 0.0, -2.0], [5.6, 8.4, 3.2], *p.brick.pale, *p.modern.concrete, *p.modern.mullion).top(Top::Flat(0.3), *p.modern.felt).rows(&[Row { y: 1.2, w: 1.0, h: 1.1, every: 2.6, kind: glazed(*p.glass.window, 2, 1) }]).holes(&[hole(FRONT, 0.0, 0.0, 1.6, 2.3, leaves(plate, false))]));
    if !h.far() { let z = d * 0.5 + 0.1; h.face(&[[-1.2, 1.1, z], [-0.2, 1.1, z], [-0.7, 1.95, z]], *p.vehicles.warning, [0.0, 0.0, 1.0]); }
}

fn lamp(h: &mut Hand, kind: u8) { match kind { 0 => lamp_post(h, 2.9, 0), 1 => lamp_post(h, 3.7, 1), _ => late_lamp(h) } }

/// A post of wood with oil in its lantern, then one of cast iron with gas.
fn lamp_post(h: &mut Hand, high: f32, kind: u8) {
    let p = h.pal;
    let (post, flame) = (if kind == 0 { *p.timber.headframe } else { *p.vehicles.engine }, *p.glass.lighthouse_lamp);
    let n = h.by(8, 6, 4);
    if kind == 0 { h.block([0.0; 3], [0.2, 0.2, high], post); h.bar([0.0, high - 0.5, 0.0], [0.6, high, 0.0], h.by(0.09, 0.13, 0.2), post); } else {
        h.turned([0.0; 3], &[[0.26, 0.0], [0.26, 0.3], [0.17, 0.42], [0.15, 1.0], [0.1, 1.12], [0.075, high]], n, post);
        if h.near() { h.bar([-0.45, high - 0.4, 0.0], [0.45, high - 0.4, 0.0], 0.05, post); }
    }
    let x = if kind == 0 { 0.6 } else { 0.0 };
    let y = if kind == 0 { high - 0.5 } else { high };
    h.drum([x, y, 0.0], 0.16, 0.3, 0.56, 4, flame, None);
    h.drum([x, y + 0.56, 0.0], 0.36, 0.06, 0.26, 4, *p.iron.plate, Some(*p.iron.plate));
    if !h.far() { h.drum([x, y - 0.07, 0.0], 0.13, 0.17, 0.08, 4, *p.iron.plate, None); if h.near() { h.drum([x, y + 0.8, 0.0], 0.08, 0.05, 0.14, 5, *p.iron.plate, None); } }
}

/// An arm over the road.
fn late_lamp(h: &mut Hand) {
    let p = h.pal;
    let steel = *p.modern.shed_roof;
    let t = 7.4;
    h.drum([0.0; 3], 0.17, 0.14, 1.0, h.by(8, 6, 4), steel, None);
    h.tube([0.0, 1.0, 0.0], [0.0, t, 0.0], 0.11, 0.07, h.by(7, 5, 4), steel, None);
    h.bars(&[[0.0, t - 0.1, 0.0], [0.0, t + 0.45, 0.6], [0.0, t + 0.62, 1.7]], h.by(0.1, 0.15, 0.24), steel);
    h.soft([0.0, t + 0.55, 2.0], [0.34, 0.95, 0.16], 0.06, steel);
    h.face(&[[-0.13, t + 0.53, 2.4], [0.13, t + 0.53, 2.4], [0.13, t + 0.53, 1.6], [-0.13, t + 0.53, 1.6]], *p.glass.lighthouse_lamp, [0.0, -1.0, 0.0]);
}

// ---------------------------------------------------------------- along the road

/// Pumps before a shed, then under a round roof, then under a great flat one, and at last posts
/// that give current.
fn petrol(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let hue = [*p.vehicles.liveries_late[0], *p.vehicles.liveries_late[1], *p.vehicles.liveries_late[2], *p.vehicles.liveries_late[3]][usize::from(h.turn) % 4];
    let white = *p.walls.limewash;
    let pump = |h: &mut Hand, at: P, tall: f32, globe: bool| {
        h.block([at[0], at[1], at[2]], [0.62, 0.46, tall], hue);
        if !h.far() { h.plate(at, [0.62, 0.46], FRONT, [-0.22, 0.22], [tall * 0.6, tall * 0.88], 0.03, white); if globe { h.dome([at[0], at[1] + tall, at[2]], 0.24, 0.34, h.by(8, 6, 4), *p.glass.lighthouse_lamp); } }
        if h.near() { h.bars(&[[at[0] + 0.34, at[1] + tall * 0.7, at[2]], [at[0] + 0.62, at[1] + tall * 0.4, at[2] + 0.1], [at[0] + 0.4, at[1] + 0.3, at[2] + 0.2]], 0.05, *p.vehicles.tyres); }
    };
    match decade {
        ..194 => {
            let brick = h.one(&[*p.brick.terrace_orange, white, *p.brick.red], 1);
            h.body(&Body::new([0.0, 0.0, -3.4], [13.0, 7.0, 3.4], brick, white, white).top(Top::Pitched(2.6, HIPS), *p.roofs.tile_orange).rows(&[Row { y: 0.9, w: 1.3, h: 1.3, every: 2.8, kind: CASEMENT }]).holes(&[hole(FRONT, -3.4, 0.0, 3.4, 2.7, leaves(h.paint(), false)), hole(FRONT, 1.4, 0.0, 0.95, 2.1, fanlight(h.paint()))]));
            h.block([1.2, 0.0, 3.6], [7.0, 1.5, 0.16], *p.modern.concrete);
            for x in [-1.2f32, 1.2, 3.6] { pump(h, [x, 0.16, 3.6], 2.0, true); }
            h.bar([7.4, 0.0, 3.8], [7.4, 4.6, 3.8], h.by(0.12, 0.18, 0.24), white);
            h.disc([7.4, 4.4, 3.9], 0.8, h.by(12, 8, 6), [0.0, 0.0, 1.0], hue);
            h.disc([7.4, 4.4, 3.7], 0.8, h.by(12, 8, 6), [0.0, 0.0, -1.0], hue);
        }
        194..197 => {
            h.body(&Body::new([0.0, 0.0, -4.0], [15.0, 6.0, 3.6], white, white, *p.modern.mullion).top(Top::Flat(0.5), *p.modern.felt).rows(&[Row { y: 0.6, w: 2.6, h: 2.2, every: 2.9, kind: glazed(*p.modern.curtain_glass, 2, 1) }]));
            h.plate([0.0, 0.0, -4.0], [15.0, 6.0], FRONT, [-7.5, 7.5], [3.0, 3.5], 0.07, hue);
            for x in [-3.6f32, 3.6] {
                h.drum([x, 0.0, 2.8], 0.3, 0.26, 4.4, h.by(10, 7, 5), white, None);
                h.turned([x, 4.3, 2.8], &[[0.3, 0.0], [2.8, 0.3], [2.95, 0.42], [2.9, 0.66], [0.0, 0.72]], h.by(16, 10, 7), white);
                h.block([x, 0.0, 2.8], [3.4, 1.3, 0.16], *p.modern.concrete);
                for a in [-1.0f32, 1.0] { pump(h, [x + a, 0.16, 2.8], 1.7, false); }
            }
            h.block([8.2, 0.0, 3.4], [0.4, 0.5, 6.0], white);
            h.block([8.2, 4.4, 3.4], [2.6, 0.6, 1.8], hue);
        }
        _ => {
            let current = decade >= 203;
            h.body(&Body::new([0.0, 0.0, -5.4], [16.0, 6.4, 4.0], *p.modern.cladding_white, white, *p.modern.mullion).top(Top::Flat(0.5), if current { *p.modern.green_roof } else { *p.modern.felt }).rows(&[Row { y: 0.3, w: 2.5, h: 2.6, every: 2.7, kind: glazed(*p.modern.tower_glass, 1, 1) }]));
            h.plate([0.0, 0.0, -5.4], [16.0, 6.4], FRONT, [-8.0, 8.0], [3.2, 3.9], 0.07, hue);
            let (w, d) = (17.0, 9.0);
            h.block([0.0, 5.2, 3.0], [w, d, 0.9], white);
            for side in 0..4 { let l = if side % 2 == 0 { w } else { d }; h.plate([0.0, 5.2, 3.0], [w, d], side, [-l * 0.5, l * 0.5], [0.2, 0.7], 0.06, hue); }
            if current { h.panels(0.0, 6.15, 3.0, [w * 0.92, d * 0.9]); }
            for x in [-5.0f32, 0.0, 5.0] {
                h.block([x, 0.0, 3.0], [1.1, 5.4, 0.16], *p.modern.concrete);
                h.block([x, 0.16, 3.0], [0.4, 0.4, 5.1], *p.modern.shed_roof);
                for z in [1.2f32, 4.8] { h.within([x, 0.16, z], FRAC_PI_2, |h| if current { h.soft([0.0; 3], [0.5, 0.34, 1.9], 0.12, white); if !h.far() { h.plate([0.0; 3], [0.5, 0.34], FRONT, [-0.14, 0.14], [1.2, 1.6], 0.03, *p.modern.sky_glass); } } else { pump(h, [0.0; 3], 1.8, false) }); }
            }
            let c = h.motor(31);
            if !h.far() { h.car([2.5, 0.0, 3.4], FRAC_PI_2, c); }
            h.block([10.0, 0.0, 5.0], [1.7, 0.5, 6.4], *p.modern.cladding_white);
            h.plate([10.0, 0.0, 5.0], [1.7, 0.5], FRONT, [-0.85, 0.85], [4.6, 6.4], 0.05, hue);
            h.plate([10.0, 0.0, 5.0], [1.7, 0.5], BACK, [-0.85, 0.85], [4.6, 6.4], 0.05, hue);
        }
    }
}

/// Cloth over a table: what is on it is the only way to know one from the next.
/// Trestles, boards and poles laid on one another, with the cloth rolled up on top, and a basket that somebody forgot.
fn packed(h: &mut Hand) {
    let p = h.pal;
    let (w, d) = (3.0f32, 2.1f32);
    let wood = *p.timber.planks;
    let k = usize::from(h.turn);
    let cloth = *p.roofs.awnings[k % 4];
    for x in [-0.3f32, 0.3] { h.block([x * w, 0.0, 0.0], [0.16, d * 0.34, 0.16], shade(wood, 0.85)); }
    for i in 0..h.by(3, 2, 1) { h.block([0.03 * i as f32, 0.16 + 0.07 * i as f32, 0.0], [w * (0.92 - 0.05 * i as f32), d * 0.3, 0.07], shade(wood, 1.0 + 0.05 * i as f32)); }
    let top = 0.16 + 0.07 * h.by(3, 2, 1) as f32;
    for (i, z) in [-0.14f32, 0.12].into_iter().enumerate() { h.tube([-w * 0.4, top + 0.13, z], [w * 0.4, top + 0.13, z], 0.13, 0.13, h.by(8, 6, 4), if i == 0 { cloth } else { shade(cloth, 0.9) }, Some(shade(cloth, 1.15))); }
    if h.near() && k % 3 == 0 { h.drum([w * 0.56, 0.0, 0.3], 0.26, 0.3, 0.34, 8, *p.thatch.farmhouse, None); }
}

fn stall(h: &mut Hand) {
    let p = h.pal;
    let (w, d) = (3.0f32, 2.1f32);
    let wood = *p.timber.planks;
    let k = usize::from(h.turn);
    let cloth = *p.roofs.awnings[k % 4];
    let white = *p.walls.window_frame;
    let t = h.by(0.09, 0.13, 0.2);
    for x in [-0.46f32, 0.46] { h.bar([x * w, 0.0, 0.42 * d], [x * w, 2.05, 0.42 * d], t, wood); h.bar([x * w, 0.0, -0.42 * d], [x * w, 2.5, -0.42 * d], t, wood); }
    // Stripes in the cloth.
    let n = h.by(7, 5, 1);
    for i in 0..n {
        let (a, b) = (-w * 0.54 + w * 1.08 * i as f32 / n as f32, -w * 0.54 + w * 1.08 * (i + 1) as f32 / n as f32);
        let c = if i % 2 == 0 || k % 3 == 2 { cloth } else { white };
        h.sheet(&[[a, 2.02, 0.62 * d], [b, 2.02, 0.62 * d], [b, 2.72, 0.0], [a, 2.72, 0.0]], c, [0.0, 1.0, 0.5]);
        h.sheet(&[[a, 2.72, 0.0], [b, 2.72, 0.0], [b, 2.42, -0.55 * d], [a, 2.42, -0.55 * d]], c, [0.0, 1.0, -0.3]);
        if h.near() { h.sheet(&[[a, 1.82, 0.63 * d], [b, 1.82, 0.63 * d], [b, 2.03, 0.62 * d], [a, 2.03, 0.62 * d]], c, [0.0, 0.0, 1.0]); }
    }
    h.block([0.0, 0.62, 0.12 * d], [w * 0.92, d * 0.56, 0.14], wood);
    h.face(&[[-w * 0.46, 0.05, 0.4 * d], [w * 0.46, 0.05, 0.4 * d], [w * 0.46, 0.64, 0.4 * d], [-w * 0.46, 0.64, 0.4 * d]], shade(cloth, 0.8), [0.0, 0.0, 1.0]);
    if h.far() { return; }
    let (green, gold, red, brown, pale) = (*p.foliage.vegetables, *p.thatch.farmhouse, *p.walls.lighthouse_red, *p.timber.logs, *p.goods.cloth);
    match k % 4 {
        // Fruit and greens in boxes, bread, cloth in bolts, pots.
        0 => for i in 0..4 { let x = w * (-0.33 + 0.22 * i as f32); h.block([x, 0.76, 0.12 * d], [w * 0.19, d * 0.4, 0.16], brown); let c = [green, red, *p.roofs.tile_orange, gold][i]; let m = h.by(3, 1, 0); for a in 0..m { for b in 0..m { let s = 1.0 / m as f32; h.dome([x + w * 0.17 * ((a as f32 + 0.5) * s - 0.5), 0.9, 0.12 * d + d * 0.34 * ((b as f32 + 0.5) * s - 0.5)], 0.23 * s + 0.03, 0.16, h.by(6, 5, 4), c); } } },
        1 => for i in 0..h.by(5, 4, 0) { let x = w * (-0.36 + 0.18 * i as f32); for (j, z) in [-0.05f32, 0.3].into_iter().enumerate() { h.soft([x, 0.76, z * d], [0.34, 0.5, 0.2], 0.09, if (i + j) % 2 == 0 { gold } else { shade(*p.timber.boards, 1.1) }); } },
        2 => for i in 0..5 { let x = w * (-0.36 + 0.18 * i as f32); let c = [pale, *p.vehicles.liveries[1], *p.vehicles.liveries[2], gold, *p.vehicles.liveries[0]][i]; h.tube([x, 0.9, -0.12 * d], [x, 0.9, 0.36 * d], 0.14, 0.14, h.by(8, 6, 4), c, Some(shade(c, 1.2))); if i % 2 == 0 { h.tube([x + 0.18, 1.12, -0.1 * d], [x + 0.18, 1.12, 0.34 * d], 0.13, 0.13, h.by(8, 6, 4), shade(c, 0.86), Some(c)); } },
        _ => for i in 0..5 { let x = w * (-0.36 + 0.18 * i as f32); let c = [*p.roofs.chimney_pot, *p.walls.rose, *p.stone.shed, *p.roofs.chimney_pot, *p.modern.cladding_blue][i]; h.turned([x, 0.76, 0.1 * d], &[[0.1, 0.0], [0.17, 0.14], [0.13, 0.3], [0.08, 0.36], [0.11, 0.42]], h.by(8, 6, 4), c); },
    }
    if h.near() { h.block([w * 0.62, 0.0, 0.2], [0.6, 0.5, 0.4], brown); h.drum([-w * 0.62, 0.0, 0.3], 0.28, 0.3, 0.42, 8, *p.thatch.farmhouse, Some(green)); }
}
