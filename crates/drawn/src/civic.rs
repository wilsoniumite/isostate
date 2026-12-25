//! What a town builds for all and the earlier version never drew: schools, hospitals, town halls,
//! courts, libraries, homes for the old, the workhouse, the university of later years, the great
//! shops and the decks for cars.
//!
//! Each says what it is by one thing that no neighbour has: a school its bell or its bright panels,
//! a hospital its long wards, a town hall its clock, a court its scales, a library its dome. And
//! each says its age as a street does, by its stuff and its windows.

use crate::hand::*;
use crate::old::Rgba;
use crate::old::colour::shade;
use crate::old::kit::End;
use crate::taken::marks;
use kit::{Detail, Mesh, Public};

pub(crate) fn make(p: &Public, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    match p {
        Public::School { size, decade } => school(&mut h, *size, *decade),
        Public::Hospital { size, decade } => hospital(&mut h, *size, *decade),
        Public::TownHall { size, decade } => town_hall(&mut h, *size, *decade),
        Public::Court { decade } => court(&mut h, *decade),
        Public::Library { decade } => library(&mut h, *decade),
        Public::CareHome { decade } => care_home(&mut h, *decade),
        Public::Workhouse => workhouse(&mut h),
        Public::University { decade } => university(&mut h, *decade),
        Public::DepartmentStore { decade } => great_shop(&mut h, *decade),
        Public::CarPark => decks(&mut h),
        Public::Bandstand => bandstand(&mut h),
        Public::Fountain => fountain(&mut h),
        Public::Grave => grave(&mut h),
        Public::Cross => cross(&mut h),
        Public::Goal { net } => goal(&mut h, *net),
        Public::Pavilion => pavilion(&mut h),
        _ => return None,
    }
    h.done()
}

/// The stuffs a public building is built of, by its years and its own luck.
struct Stuff { wall: Rgba, trim: Rgba, frame: Rgba, roof: Rgba, slate: Rgba, copper: Rgba, felt: Rgba, glass: Rgba }

fn stuff(h: &Hand, decade: u8, stone: f32) -> Stuff {
    let p = h.pal;
    let old = decade < 195;
    let brick = h.one(&[*p.brick.red, *p.brick.terrace_orange, *p.brick.red, shade(*p.brick.red, 0.93)], 1);
    let pale = h.one(&[*p.stone.church, *p.stone.limestone, *p.modern.portland], 2);
    let wall = if h.luck(3) < stone { pale } else { brick };
    Stuff {
        wall,
        trim: if old { shade(pale, 1.03) } else { *p.modern.concrete },
        frame: if old { *p.walls.window_frame } else { *p.modern.mullion },
        roof: if h.luck(4) < 0.6 || stone > 0.6 { *p.slate.house } else { *p.roofs.tile_dark },
        slate: *p.slate.town,
        copper: *p.modern.copper,
        felt: *p.modern.felt,
        glass: *p.modern.curtain_glass,
    }
}

// ---------------------------------------------------------------- schools

fn school(h: &mut Hand, size: u8, decade: u8) {
    match decade {
        ..184 => village_school(h, decade),
        184..192 if size == 0 => village_school(h, decade),
        184..192 => board_school(h, size),
        192..195 => light_school(h, size),
        195..199 => glass_school(h, size),
        _ => sail_school(h, size),
    }
}

/// One tall room under a steep roof with a bell at its end, and the teacher's house beside it.
fn village_school(h: &mut Hand, decade: u8) {
    let s = stuff(h, decade, if decade < 184 { 0.7 } else { 0.35 });
    let tall = paned(2, 5, decade < 186);
    let at = [-2.6, 0.0, 0.0];
    let room = [12.4, 7.0, 3.9];
    let rows = [Row { y: 1.1, w: 1.35, h: 2.3, every: 2.7, kind: tall }];
    let ends = [hole(RIGHT, 0.0, 1.3, 1.0, 2.2, tall), hole(LEFT, -1.5, 1.1, 1.0, 2.4, tall), hole(LEFT, 0.0, 1.1, 1.0, 3.0, tall), hole(LEFT, 1.5, 1.1, 1.0, 2.4, tall)];
    h.body(&Body::new(at, room, s.wall, s.trim, s.frame).top(Top::Pitched(4.6, GABLES), s.roof).rows(&rows).holes(&ends).lit([true, false, true, false]));
    // The porch, with a small roof of its own.
    let door = [hole(FRONT, 0.0, 0.0, 1.3, 2.2, leaves(h.paint(), true))];
    h.body(&Body::new([-5.6, 0.0, 4.3], [2.8, 2.2, 2.5], s.wall, s.trim, s.frame).top(Top::Across(1.7, [End::Gable, End::Party]), s.roof).holes(&door));
    // The bell hangs in the open over the end wall.
    let (x, y) = (-8.4, 8.0);
    if !h.far() {
        for z in [-0.55f32, 0.55] { h.block([x, y, z], [0.5, 0.35, 1.5], s.trim); }
        h.drum([x, y + 0.45, 0.0], 0.34, 0.16, 0.6, h.by(8, 6, 4), *h.pal.vehicles.engine_brass, None);
        h.pediment(x, 1.0, y + 1.5, 0.7, -0.85, 0.85, s.trim, s.roof);
    } else { h.block([x, y, 0.0], [0.6, 1.4, 2.0], s.trim); }
    // Where the teacher lives.
    let small = [Row { y: 0.8, w: 0.95, h: 1.2, every: 2.4, kind: SASH }, Row { y: 3.4, w: 0.95, h: 1.1, every: 2.4, kind: SASH }];
    let own = [hole(FRONT, -1.2, 0.0, 0.95, 2.1, hooded(h.paint()))];
    h.body(&Body::new([6.9, 0.0, 0.4], [6.0, 6.2, 5.2], s.wall, s.trim, s.frame).top(Top::Pitched(2.7, [End::Gable, End::Party]), s.roof).rows(&small).holes(&own).show([true, true, true, false]));
    h.stack(9.3, 0.4, 6.6, 9.2, [1.0, 0.7], 2);
}

/// Three floors of great windows for a whole quarter's children, gables at its ends, one door for
/// girls and one for boys, and the bell in a turret over the middle.
fn board_school(h: &mut Hand, size: u8) {
    let s = stuff(h, 188, 0.0);
    let floors = if size >= 2 { 3 } else { 2 };
    let (tall, high) = (3.9, 3.9 * floors as f32);
    let long = if size >= 2 { 26.0 } else { 16.0 };
    let rows: Vec<Row> = (0..floors).map(|i| Row { y: i as f32 * tall + 0.95, w: 1.5, h: 2.35, every: 2.15, kind: paned(2, 4, i + 1 == floors) }).collect();
    h.body(&Body::new([0.0, 0.0, -1.0], [long, 10.0, high], s.wall, s.trim, s.frame).top(Top::Pitched(4.2, GABLES), s.roof).rows(&rows).show([true, false, true, false]));
    for i in 1..floors { h.course([0.0, 0.0, -1.0], [long, 10.0], i as f32 * tall - 0.1, 0.24, 0.12, s.trim); }
    for (x, way) in [(-1.0f32, 0), (1.0, 1)] {
        let at = [x * (long * 0.5 + 3.6), 0.0, 0.0];
        let gable = [hole(FRONT, 0.0, high + 0.6, 1.1, 1.9, paned(2, 3, true)), hole(FRONT, if way == 0 { -2.4 } else { 2.4 }, 0.0, 1.5, 2.7, leaves(h.paint(), true))];
        h.body(&Body::new(at, [7.4, 14.0, high], s.wall, s.trim, s.frame).top(Top::Across(4.4, GABLES), s.roof).rows(&rows).holes(&gable));
        for i in 1..=floors { h.course(at, [7.4, 14.0], i as f32 * tall - 0.12, 0.26, 0.13, s.trim); }
        // Its word over the door: girls, boys.
        if h.near() { h.plate(at, [7.4, 14.0], FRONT, if way == 0 { [-3.3, -1.5] } else { [1.5, 3.3] }, [2.85, 3.3], 0.1, s.trim); }
    }
    let y = high + 3.6;
    h.block([0.0, y - 0.9, -1.0], [2.4, 2.4, 1.7], s.wall);
    h.lantern([0.0, y + 0.7, -1.0], 1.25, 4.6, h.by(8, 6, 4), *h.pal.walls.window_frame, s.copper, true);
    for x in [-long * 0.32, long * 0.32] { h.stack(x, -3.6, high + 0.8, high + 5.4, [1.7, 0.8], 3); }
}

/// Between the wars air and light were thought to do as much for a child as lessons: one long low
/// range, all windows, under red tiles or a flat roof, with its clock over the door.
fn light_school(h: &mut Hand, size: u8) {
    let s = stuff(h, 193, 0.0);
    let p = h.pal;
    let long = [26.0, 36.0, 48.0][usize::from(size.min(2))];
    let flat = h.turn % 2 == 1;
    let wall = if flat { *p.modern.render } else { *p.brick.terrace_orange };
    let glass = *p.glass.window;
    let rows = [Row { y: 0.9, w: 2.5, h: 1.9, every: 2.9, kind: glazed(glass, 3, 2) }, Row { y: 4.4, w: 2.5, h: 1.9, every: 2.9, kind: glazed(glass, 3, 2) }];
    let white = *p.walls.window_frame;
    for x in [-1.0f32, 1.0] {
        let part = (long - 7.0) * 0.5;
        let at = [x * (part * 0.5 + 3.5), 0.0, 0.0];
        let top = if flat { Top::Flat(0.5) } else { Top::Pitched(3.0, if x < 0.0 { [End::Party, End::Hip] } else { [End::Hip, End::Party] }) };
        h.body(&Body::new(at, [part, 8.4, 7.0], wall, white, white).top(top, if flat { s.felt } else { *p.roofs.tile_orange }).rows(&rows).show([true, x > 0.0, true, x < 0.0]));
        // Behind each end a wing of one floor.
        let back = [Row { y: 0.9, w: 2.5, h: 1.9, every: 2.9, kind: glazed(glass, 3, 2) }];
        h.body(&Body::new([x * (long * 0.5 - 4.2), 0.0, -9.6], [7.6, 11.0, 3.7], wall, white, white).top(if flat { Top::Flat(0.4) } else { Top::Across(2.4, [End::Party, End::Hip]) }, if flat { s.felt } else { *p.roofs.tile_orange }).rows(&back));
    }
    // The way in, higher than the rest.
    let mid = [hole(FRONT, 0.0, 0.0, 2.6, 2.9, leaves(h.paint(), false)), hole(FRONT, 0.0, 3.6, 1.4, 4.0, glazed(glass, 2, 5)), hole(BACK, 0.0, 3.6, 1.4, 4.0, glazed(glass, 2, 5))];
    let brick = if flat { *p.brick.red } else { shade(wall, 0.94) };
    h.body(&Body::new([0.0, 0.0, 0.3], [7.0, 9.6, 9.6], brick, white, white).top(Top::Flat(0.6), s.felt).holes(&mid));
    h.block([0.0, 3.05, 5.7], [4.4, 1.4, 0.25], white);
    h.clock([0.0, 8.6, 0.3], 4.8, 0.62);
    h.flag([2.8, 10.0, 0.3], 5.0, *p.roofs.awnings[0]);
}

/// Glass and bright panels hung on a thin frame, a hall of brick, and the boiler's chimney.
fn glass_school(h: &mut Hand, size: u8) {
    let s = stuff(h, 196, 0.0);
    let p = h.pal;
    let long = [28.0, 40.0, 52.0][usize::from(size.min(2))];
    let white = *p.modern.cladding_white;
    let at = [4.5, 0.0, -1.5];
    let block = [long - 9.0, 8.6, 6.9];
    let rows = [Row { y: 1.15, w: 2.3, h: 1.85, every: 2.4, kind: glazed(s.glass, 2, 1) }, Row { y: 4.55, w: 2.3, h: 1.85, every: 2.4, kind: glazed(s.glass, 2, 1) }];
    h.body(&Body::new(at, block, white, shade(white, 0.95), white).top(Top::Flat(0.35), *p.modern.gravel).rows(&rows).lit([true, false, true, false]));
    let bright = h.bright();
    let two = [bright[usize::from(h.turn) % 4], white, bright[usize::from(h.turn / 2 + 1) % 4]];
    for side in [FRONT, BACK] { for y in [[0.2, 1.05], [3.55, 4.45]] { h.painted(at, [block[0], block[1]], side, y, 2.4, 2.25, &two); } }
    // Its blind ends are brick.
    for side in [LEFT, RIGHT] { h.plate(at, [block[0], block[1]], side, [-4.3, 4.3], [0.0, 6.9], 0.06, *p.brick.pale); }
    // The hall, where all of them eat and sing.
    let hall = [-long * 0.5 + 4.5, 0.0, 2.5];
    let high = [Row { y: 4.6, w: 1.5, h: 1.7, every: 1.9, kind: glazed(s.glass, 1, 1) }];
    h.body(&Body::new(hall, [12.0, 13.5, 7.2], *p.brick.pale, white, white).top(Top::Flat(0.4), *p.modern.gravel).rows(&high).holes(&[hole(FRONT, 2.0, 0.0, 3.4, 2.8, glazed(s.glass, 3, 1))]));
    h.block([hall[0] + 2.0, 2.95, 10.6], [6.4, 3.0, 0.22], white);
    if !h.far() { for x in [-0.6f32, 4.6] { h.bar([hall[0] + x, 0.0, 11.8], [hall[0] + x, 2.95, 11.8], h.by(0.1, 0.16, 0.2), *p.modern.mullion); } }
    h.block([hall[0] + 7.0, 0.0, -3.4], [1.3, 1.3, 14.0], *p.brick.pale);
    h.plant(at[0], 7.0, at[2], [block[0] * 0.8, 4.0], 3, *p.modern.shed_roof);
    climbing_frame(h, [long * 0.5 - 6.0, 0.0, 9.0]);
}

/// A roof like a sail over timber and coloured glass, with the sun's own power on it.
fn sail_school(h: &mut Hand, size: u8) {
    let p = h.pal;
    let long = [28.0, 42.0, 56.0][usize::from(size.min(2))];
    let (timber, white) = (*p.modern.cladding_timber, *p.modern.cladding_white);
    let glass = *p.modern.sky_glass;
    let at = [0.0, 0.0, -1.0];
    let rows = [Row { y: 0.8, w: 1.2, h: 2.2, every: 2.6, kind: glazed(glass, 1, 2) }, Row { y: 4.4, w: 1.2, h: 2.2, every: 2.6, kind: glazed(glass, 1, 2) }];
    let way = [hole(FRONT, 0.0, 0.1, 8.4, 6.6, glazed(glass, 6, 3))];
    h.body(&Body::new(at, [long, 13.0, 7.4], timber, white, white).top(Top::Open, white).rows(&rows).holes(&way));
    let bright = h.bright();
    for side in [FRONT, BACK] { for y in [[0.8, 3.0], [4.4, 6.6]] {
        if side == FRONT { for x in [-1.0f32, 1.0] { let half = long * 0.5 - 4.6; h.within([x * (half * 0.5 + 4.6), 0.0, at[2]], 0.0, |h| h.painted([0.0, 0.0, 0.0], [half, 13.0], FRONT, y, 2.6, 0.42, &bright)); } } else { h.painted(at, [long, 13.0], side, y, 2.6, 0.42, &bright); }
    } }
    // One sheet that rises toward the front and hangs far over it.
    let (z0, z1) = (-8.6, 9.0);
    let (y0, y1) = (7.4, 10.4);
    let l = long * 0.5 + 1.2;
    let roof = *p.modern.shed_roof;
    h.face(&[[-l, y0 + 0.35, z0], [l, y0 + 0.35, z0], [l, y1 + 0.35, z1], [-l, y1 + 0.35, z1]], roof, [0.0, 1.0, 0.0]);
    h.face(&[[-l, y0, z0], [l, y0, z0], [l, y1, z1], [-l, y1, z1]], shade(timber, 0.8), [0.0, -1.0, 0.0]);
    h.face(&[[-l, y1, z1], [l, y1, z1], [l, y1 + 0.35, z1], [-l, y1 + 0.35, z1]], white, [0.0, 0.0, 1.0]);
    h.face(&[[-l, y0, z0], [l, y0, z0], [l, y0 + 0.35, z0], [-l, y0 + 0.35, z0]], white, [0.0, 0.0, -1.0]);
    for x in [-1.0f32, 1.0] { h.face(&[[x * l, y0, z0], [x * l, y1, z1], [x * l, y1 + 0.35, z1], [x * l, y0 + 0.35, z0]], white, [x, 0.0, 0.0]); }
    // Between wall and sail there is glass all round.
    let slope = |z: f32| y0 + (y1 - y0) * (z - z0) / (z1 - z0);
    h.face(&[[-long * 0.5, 7.4, 5.5], [long * 0.5, 7.4, 5.5], [long * 0.5, slope(5.5), 5.5], [-long * 0.5, slope(5.5), 5.5]], glass, [0.0, 0.0, 1.0]);
    for x in [-1.0f32, 1.0] { h.face(&[[x * long * 0.5, 7.4, -7.5], [x * long * 0.5, 7.4, 5.5], [x * long * 0.5, slope(5.5), 5.5], [x * long * 0.5, slope(-7.5), -7.5]], glass, [x, 0.0, 0.0]); }
    if !h.far() {
        let (n, step) = share(long, 7.0);
        for i in 0..=n { let x = -long * 0.5 + step * i as f32; h.bar([x, 0.0, 8.2], [x, slope(8.2), 8.2], h.by(0.18, 0.24, 0.3), white); }
        // The sun lies on the back of the sail.
        for i in 0..h.by(4, 3, 0) { let z = -7.6 + 2.6 * i as f32; h.face(&[[-l * 0.8, slope(z) + 0.5, z], [l * 0.8, slope(z) + 0.5, z], [l * 0.8, slope(z + 1.7) + 0.5, z + 1.7], [-l * 0.8, slope(z + 1.7) + 0.5, z + 1.7]], *p.modern.solar_panel, [0.0, 1.0, 0.0]); }
    }
    climbing_frame(h, [long * 0.36, 0.0, 12.5]);
}

/// What says school before anything else: something to climb about on.
fn climbing_frame(h: &mut Hand, at: P) {
    if h.far() { return; }
    let c = h.bright();
    let t = h.by(0.09, 0.15, 0.2);
    let [x, y, z] = at;
    let (w, d, high) = (3.2, 2.0, 2.2);
    for (i, a) in [-0.5f32, 0.0, 0.5].into_iter().enumerate() { h.bars(&[[x + a * w, y, z - d * 0.5], [x + a * w, y + high, z - d * 0.3], [x + a * w, y + high, z + d * 0.3], [x + a * w, y, z + d * 0.5]], t, c[i]); }
    for k in 0..h.by(4, 2, 0) { let v = high * (k as f32 + 1.0) / h.by(4.0, 2.0, 1.0); for s in [-1.0f32, 1.0] { let zz = s * d * (0.5 - 0.2 * v / high); h.bar([x - w * 0.5, y + v, z + zz], [x + w * 0.5, y + v, z + zz], t, c[3]); } }
    // And something to slide down.
    h.sheet(&[[x + w * 0.5, y + high * 0.8, z - 0.35], [x + w * 0.5, y + high * 0.8, z + 0.35], [x + w * 0.5 + 2.6, y + 0.15, z + 0.35], [x + w * 0.5 + 2.6, y + 0.15, z - 0.35]], c[1], [0.4, 1.0, 0.0]);
}

// ---------------------------------------------------------------- hospitals

fn hospital(h: &mut Hand, size: u8, decade: u8) {
    match decade {
        ..184 => infirmary(h),
        184..193 => pavilions(h, size),
        193..196 => sun_decks(h, size),
        196..200 => ward_tower(h, size),
        _ => glass_wards(h, size),
    }
}

/// A gift of the county's gentlemen: a plain house, only larger, with a pediment and a cupola.
fn infirmary(h: &mut Hand) {
    let s = stuff(h, 178, 0.25);
    let rows: Vec<Row> = (0..3).map(|i| Row { y: 3.3 * i as f32 + 0.9, w: 1.05, h: 1.75, every: 2.7, kind: SASH }).collect();
    let at = [0.0; 3];
    h.body(&Body::new(at, [27.0, 10.5, 9.9], s.wall, s.trim, s.frame).top(Top::Pitched(3.4, HIPS), s.slate).rows(&rows));
    h.course(at, [27.0, 10.5], 3.2, 0.24, 0.12, s.trim);
    let door = [hole(FRONT, 0.0, 0.3, 1.5, 2.7, fanlight(h.paint()))];
    h.body(&Body::new([0.0, 0.0, 0.7], [9.0, 11.2, 9.9], s.wall, s.trim, s.frame).top(Top::Open, s.slate).rows(&rows).holes(&door).lit([true, false, false, false]).show([true, true, false, true]));
    h.cap([0.0, 0.0, 0.7], [9.0, 11.2], 9.5, 0.4, 0.2, s.trim);
    h.pediment(0.0, 9.2, 9.9, 2.5, -1.0, 6.35, s.wall, s.slate);
    medallion(h, [0.0, 10.75, 6.5], 0.62);
    h.block([0.0, 0.0, 6.9], [2.6, 1.3, 0.3], s.trim);
    h.lantern([0.0, 12.9, 0.0], 1.15, 4.4, h.by(8, 6, 4), *h.pal.walls.window_frame, s.copper, true);
    for x in [-9.5f32, 9.5] { h.stack(x, 0.0, 11.6, 15.0, [2.0, 0.9], 4); }
}

/// The sign over the door of whatever heals: a pale cross on green.
fn medallion(h: &mut Hand, at: P, r: f32) {
    if h.far() { return; }
    let (white, green) = (*h.pal.walls.window_frame, *h.pal.vehicles.liveries_late[3]);
    let [x, y, z] = at;
    h.disc([x, y, z], r, h.by(12, 8, 6), [0.0, 0.0, 1.0], green);
    let (a, b) = (r * 0.2, r * 0.68);
    for (w, t) in [(a, b), (b, a)] { h.face(&[[x - w, y - t, z + 0.05], [x + w, y - t, z + 0.05], [x + w, y + t, z + 0.05], [x - w, y + t, z + 0.05]], white, [0.0, 0.0, 1.0]); }
}
/// And later: a white H on blue, on a board that is seen from the road.
fn board(h: &mut Hand, at: P, size: f32) {
    if h.far() { return; }
    let (white, blue) = (*h.pal.walls.window_frame, *h.pal.vehicles.driverless);
    let [x, y, z] = at;
    let s = size * 0.5;
    h.block([x, y - s, z - 0.12], [size, 0.2, size], blue);
    let (a, b) = (s * 0.18, s * 0.66);
    let mut bar = |x0: f32, x1: f32, y0: f32, y1: f32| h.face(&[[x + x0, y + y0, z + 0.06], [x + x1, y + y0, z + 0.06], [x + x1, y + y1, z + 0.06], [x + x0, y + y1, z + 0.06]], white, [0.0, 0.0, 1.0]);
    bar(-b, -b + 2.0 * a, -b, b);
    bar(b - 2.0 * a, b, -b, b);
    bar(-b, b, -a, a);
}

/// Wards side by side with air between them, as the war in the Crimea had taught: long rooms
/// with a window to each bed and two turrets at the end, joined by one passage.
fn pavilions(h: &mut Hand, size: u8) {
    let s = stuff(h, 188, 0.0);
    let floors = [2, 3, 3][usize::from(size.min(2))];
    let each = 3.7;
    let high = each * floors as f32;
    let wards: &[f32] = match size { 0 => &[-1.0, 1.0], 1 => &[-1.0, 1.0], _ => &[-2.0, -1.0, 1.0, 2.0] };
    let apart = 16.0;
    let rows: Vec<Row> = (0..floors).map(|i| Row { y: each * i as f32 + 0.8, w: 0.95, h: 2.3, every: 2.3, kind: SASH }).collect();
    for w in wards {
        let x = w * apart - w.signum() * 2.0;
        let at = [x, 0.0, 2.0];
        let end = [hole(FRONT, 0.0, 0.8, 1.6, high - 2.0, paned(3, 9, true))];
        h.body(&Body::new(at, [7.6, 24.0, high], s.wall, s.trim, s.frame).top(Top::Across(3.0, GABLES), s.roof).rows(&rows).holes(&end).lit([false, true, true, true]));
        for i in 1..floors { h.course(at, [7.6, 24.0], each * i as f32 - 0.1, 0.24, 0.12, s.trim); }
        for t in [-1.0f32, 1.0] {
            let slit: Vec<Row> = (0..floors).map(|i| Row { y: each * i as f32 + 1.4, w: 0.6, h: 1.4, every: 2.2, kind: SASH }).collect();
            h.body(&Body::new([x + t * 4.2, 0.0, 13.0], [3.0, 3.0, high + 1.6], s.wall, s.trim, s.frame).top(Top::Open, s.roof).rows(&slit));
            h.cap([x + t * 4.2, 0.0, 13.0], [3.0, 3.0], high + 1.4, 0.34, 0.2, s.trim);
            h.drum([x + t * 4.2, high + 1.74, 13.0], 2.3, 0.0, 2.8, 4, s.slate, None);
        }
        for z in [-5.0f32, 5.0] { h.stack(x, 2.0 + z, high + 2.4, high + 4.8, [0.9, 1.5], 2); }
    }
    // The passage that joins them.
    let far = wards.last().map_or(apart, |w| w * apart);
    let low = [Row { y: 0.9, w: 1.3, h: 1.7, every: 2.2, kind: paned(2, 3, true) }];
    h.body(&Body::new([0.0, 0.0, -8.0], [far * 2.0 - 4.0, 3.6, 3.4], s.wall, s.trim, s.frame).top(Top::Pitched(1.3, GABLES), s.roof).rows(&low));
    // In the middle those who run it, with the clock.
    let mid: Vec<Row> = (0..floors).map(|i| Row { y: each * i as f32 + 0.9, w: 1.15, h: 1.9, every: 2.4, kind: SASH }).collect();
    let door = [hole(FRONT, 0.0, 0.2, 1.9, 3.0, leaves(h.paint(), true))];
    let at = [0.0, 0.0, 6.0];
    h.body(&Body::new(at, [12.0, 11.0, high], s.wall, s.trim, s.frame).top(Top::Pitched(3.6, HIPS), s.roof).rows(&mid).holes(&door));
    h.course(at, [12.0, 11.0], high - 0.35, 0.4, 0.22, s.trim);
    h.body(&Body::new([0.0, 0.0, 8.4], [4.6, 7.4, high + 4.6], s.wall, s.trim, s.frame).top(Top::Open, s.roof).rows(&mid).holes(&door).lit([true, false, false, false]));
    h.cap([0.0, 0.0, 8.4], [4.6, 7.4], high + 4.3, 0.44, 0.26, s.trim);
    h.drum([0.0, high + 4.74, 8.4], 4.3, 0.9, 3.4, 4, s.slate, Some(s.slate));
    h.lantern([0.0, high + 8.1, 8.4], 0.8, 3.0, h.by(6, 6, 4), *h.pal.walls.window_frame, s.copper, true);
    medallion(h, [0.0, high + 2.6, 12.2], 0.8);
    if !h.far() { h.block([0.0, 3.5, 13.2], [3.6, 2.2, 0.24], s.trim); for x in [-1.6f32, 1.6] { h.drum([x, 0.0, 14.0], 0.16, 0.14, 3.5, 6, s.trim, None); } }
}
/// White as a ship, with a deck to every floor where beds are rolled into the sun.
fn sun_decks(h: &mut Hand, size: u8) {
    let p = h.pal;
    let long = [30.0, 42.0, 54.0][usize::from(size.min(2))];
    let floors = [3, 5, 6][usize::from(size.min(2))];
    let (each, white) = (3.4, *p.walls.limewash);
    let high = each * floors as f32;
    let glass = *p.glass.window;
    let frame = *p.modern.mullion;
    let rows: Vec<Row> = (0..floors).map(|i| Row { y: each * i as f32 + 0.9, w: 1.9, h: 1.7, every: 2.7, kind: glazed(glass, 2, 1) }).collect();
    let at = [0.0, 0.0, -2.0];
    h.body(&Body::new(at, [long, 8.6, high], white, shade(white, 0.96), frame).top(Top::Flat(0.5), *p.modern.felt).rows(&rows).lit([true, true, true, true]));
    // The decks go round at one end in a half circle.
    let x0 = long * 0.5 - 14.0;
    let r = 3.4;
    let n = h.by(8, 5, 3);
    let deck = |y: f32, _h: &Hand| -> Vec<[f32; 2]> {
        let _ = y;
        let mut line = vec![[x0, 2.3], [x0, 2.3 + 2.0 * r * 0.5]];
        line.extend((0..=n).map(|i| { let a = std::f32::consts::FRAC_PI_2 * (1.0 - i as f32 / n as f32); [long * 0.5 + a.cos() * (r + 1.2), 2.3 + a.sin() * r] }));
        line.push([long * 0.5, 2.3]);
        line
    };
    for i in 0..floors {
        let y = each * i as f32;
        let line = deck(y, h);
        if i > 0 { h.plan(&line, y - 0.12, y + 0.12, white, shade(white, 0.95)); }
        let rail: Vec<P> = line[1..line.len() - 1].iter().map(|q| [q[0], y + 0.12, q[1]]).collect();
        if i > 0 && !h.far() {
            for w in rail.windows(2) { h.sheet(&[w[0], w[1], [w[1][0], w[1][1] + 0.85, w[1][2]], [w[0][0], w[0][1] + 0.85, w[0][2]]], white, [0.3, 0.0, 1.0]); }
            for q in [&rail[0], &rail[rail.len() / 2]] { h.bar([q[0], 0.0, q[2] - 0.2], [q[0], high, q[2] - 0.2], h.by(0.16, 0.22, 0.3), white); }
        }
    }
    let line = deck(0.0, h);
    h.plan(&line, high - 0.1, high + 0.2, white, shade(white, 0.96));
    // The stair goes up in glass, and the way in lies under a round roof.
    let sx = -long * 0.5 + 8.0;
    h.body(&Body::new([sx, 0.0, 2.6], [4.4, 3.0, high + 3.2], white, white, frame).top(Top::Flat(0.4), *p.modern.felt).holes(&[hole(FRONT, 0.0, 3.8, 2.4, high - 2.4, glazed(*p.modern.sky_glass, 2, (floors * 2) as u8)), hole(FRONT, 0.0, 0.0, 2.4, 2.6, glazed(glass, 2, 1))]).show([true, true, false, true]));
    h.drum([sx, 2.95, 6.2], 3.2, 3.2, 0.26, h.by(14, 9, 6), white, Some(shade(white, 0.96)));
    if !h.far() { for a in [-1.6f32, 1.6] { h.drum([sx + a, 0.0, 7.6], 0.13, 0.13, 2.95, 6, frame, None); } }
    board(h, [sx, high + 1.6, 4.3], 1.7);
    h.block([-long * 0.5 + 2.2, high, -4.0], [2.2, 2.2, 6.0], *p.brick.pale);
    h.plant(2.0, high, -3.0, [long * 0.5, 3.0], 3, *p.modern.shed_roof);
}

/// All beds one over another in a slab, and below it in two wide floors whatever needs a machine.
fn ward_tower(h: &mut Hand, size: u8) {
    let p = h.pal;
    let k = usize::from(size.min(2));
    let (long, floors) = ([34.0, 44.0, 58.0][k], [6, 9, 13][k]);
    let each = 3.4;
    let conc = h.one(&[*p.modern.concrete, *p.modern.spandrel, *p.modern.cladding_white], 5);
    let glass = *p.modern.curtain_glass;
    let frame = *p.modern.mullion;
    let podium = [long + 12.0, 26.0, 7.4];
    let low = [Row { y: 0.8, w: 3.4, h: 2.0, every: 3.6, kind: glazed(glass, 3, 1) }, Row { y: 4.5, w: 3.4, h: 1.7, every: 3.6, kind: glazed(glass, 3, 1) }];
    let way = [hole(FRONT, -8.0, 0.0, 9.0, 3.0, glazed(*p.modern.tower_glass, 5, 1))];
    h.body(&Body::new([0.0; 3], podium, shade(conc, 0.94), conc, frame).top(Top::Flat(0.6), *p.modern.gravel).rows(&low).holes(&way));
    let at = [3.0, 7.4, -3.0];
    let rows: Vec<Row> = (0..floors).map(|i| Row { y: each * i as f32 + 1.2, w: 3.1, h: 1.6, every: 3.4, kind: glazed(glass, 2, 1) }).collect();
    let slab = [long, 13.0, each * floors as f32 + 0.6];
    h.body(&Body { foot: false, ..Body::new(at, slab, conc, conc, frame).top(Top::Flat(0.7), *p.modern.felt).rows(&rows).lit([true, false, true, false]) });
    if !h.far() { for i in 0..=floors { for side in [FRONT, BACK] { h.plate(at, [slab[0], slab[1]], side, [-slab[0] * 0.5, slab[0] * 0.5], [each * i as f32 + 0.1, each * i as f32 + 0.32], 0.1, shade(conc, 1.08)); } } }
    // Its stairs and lifts stand at the end, higher than all the rest.
    let core = [at[0] - long * 0.5 - 2.6, 0.0, -3.0];
    h.body(&Body::new(core, [6.0, 9.0, 7.4 + slab[2] + 4.0], shade(conc, 0.86), conc, frame).top(Top::Flat(0.5), *p.modern.felt).holes(&[hole(FRONT, 0.0, 9.0, 1.0, slab[2] - 2.0, glazed(glass, 1, floors as u8))]));
    board(h, [core[0], 7.4 + slab[2] + 1.8, core[2] + 4.65], 2.8);
    h.plant(at[0] + 4.0, 7.4 + slab[2] + 0.1, at[2], [long * 0.6, 7.0], 5, *p.modern.shed_roof);
    // Where the ambulances stand.
    h.block([-8.0, 3.2, 15.4], [15.0, 5.0, 0.4], *p.modern.cladding_white);
    if !h.far() { for x in [-14.6f32, -1.4] { h.bar([x, 0.0, 17.4], [x, 3.2, 17.4], h.by(0.2, 0.26, 0.3), frame); } ambulance(h, [-6.0, 0.0, 15.6]); }
    h.block([long * 0.5 + 3.0, 7.4, -9.0], [2.4, 2.4, 22.0], *p.brick.pale);
}

fn ambulance(h: &mut Hand, at: P) {
    let p = h.pal;
    let white = *p.walls.limewash;
    h.within(at, 0.0, |h| {
        h.soft([-0.6, 0.35, 0.0], [4.2, 2.0, 2.1], 0.2, white);
        h.soft([2.1, 0.35, 0.0], [1.5, 1.9, 1.2], 0.25, white);
        h.block([1.6, 1.4, 0.0], [0.7, 1.8, 0.8], *p.vehicles.window);
        for s in [-1.0f32, 1.0] { h.face(&[[-2.6, 1.1, s * 1.02], [1.4, 1.1, s * 1.02], [1.4, 1.45, s * 1.02], [-2.6, 1.45, s * 1.02]], *p.vehicles.liveries_late[3], [0.0, 0.0, s]); }
        h.block([-0.2, 2.45, 0.0], [0.5, 1.4, 0.16], *p.vehicles.driverless);
        for x in [-1.8f32, 1.9] { for s in [-1.0f32, 1.0] { h.wheel([x, 0.36, s * 0.88], 0.36, 0.24, *p.vehicles.tyres, *p.vehicles.brightwork); } }
    });
}

/// Wards in glass with coloured fins round a hall full of light, and a place for a helicopter on
/// the roof.
fn glass_wards(h: &mut Hand, size: u8) {
    let p = h.pal;
    let k = usize::from(size.min(2));
    let (long, floors) = ([18.0, 24.0, 30.0][k], [3, 5, 7][k]);
    let each = 3.8;
    let high = each * floors as f32;
    let (white, glass) = (*p.modern.cladding_white, *p.modern.tower_glass);
    let bright = h.bright();
    let two = [bright[1], shade(bright[1], 1.25), white, bright[usize::from(h.turn) % 4]];
    let rows: Vec<Row> = (0..floors).map(|i| Row { y: each * i as f32 + 0.8, w: 2.8, h: 2.3, every: 3.0, kind: glazed(glass, 2, 1) }).collect();
    for x in [-1.0f32, 1.0] {
        let at = [x * (long * 0.5 + 5.5), 0.0, if x > 0.0 { -1.5 } else { 1.0 }];
        let tall = if x > 0.0 { high } else { high - each };
        let own = &rows[..rows.len() - usize::from(x < 0.0)];
        h.body(&Body::new(at, [long, 16.0, tall], white, white, white).top(Top::Flat(0.6), if x < 0.0 { *p.modern.green_roof } else { *p.modern.felt }).rows(own));
        for i in 0..own.len() { for side in 0..4 { h.painted(at, [long, 16.0], side, [each * i as f32 + 0.8, each * i as f32 + 3.1], 3.0, 0.5, &two); } }
        if x > 0.0 {
            // The deck stands on legs over the roof.
            let y = tall + 2.2;
            h.drum([at[0], y, at[2]], 7.0, 7.0, 0.35, h.by(16, 10, 8), shade(white, 0.9), Some(*p.modern.concrete));
            if !h.far() {
                for (a, b) in [(-4.0f32, -4.0f32), (4.0, -4.0), (4.0, 4.0), (-4.0, 4.0)] { h.bar([at[0] + a, tall, at[2] + b], [at[0] + a, y, at[2] + b], h.by(0.24, 0.3, 0.3), *p.modern.mullion); }
                let line = *p.ground.road_line;
                for (cx, cz, w, d) in [(-1.6f32, 0.0f32, 0.6f32, 4.4f32), (1.6, 0.0, 0.6, 4.4), (0.0, 0.0, 3.2, 0.6)] { h.face(&[[at[0] + cx - w * 0.5, y + 0.4, at[2] + cz + d * 0.5], [at[0] + cx + w * 0.5, y + 0.4, at[2] + cz + d * 0.5], [at[0] + cx + w * 0.5, y + 0.4, at[2] + cz - d * 0.5], [at[0] + cx - w * 0.5, y + 0.4, at[2] + cz - d * 0.5]], line, [0.0, 1.0, 0.0]); }
            }
        } else { h.panels(at[0], tall + 0.1, at[2] - 3.0, [long * 0.8, 6.0]); }
    }
    // The hall between them, under a roof of glass.
    let mid = [hole(FRONT, 0.0, 0.0, 10.0, high - each - 0.8, glazed(*p.modern.sky_glass, 5, floors as u8))];
    h.body(&Body::new([0.0, 0.0, 1.5], [11.2, 14.0, high - each], white, white, white).top(Top::Across(2.4, GABLES), *p.glass.roof_light).holes(&mid).show([true, false, true, false]));
    h.block([0.0, 3.4, 10.6], [14.0, 4.6, 0.35], white);
    if !h.far() { for x in [-6.0f32, 6.0] { h.bar([x, 0.0, 12.4], [x, 3.4, 12.4], h.by(0.2, 0.26, 0.3), *p.modern.mullion); } }
    board(h, [0.0, 4.9, 12.6], 1.9);
}

// ---------------------------------------------------------------- town halls

fn town_hall(h: &mut Hand, size: u8, decade: u8) {
    match (decade, size) {
        (..193, 0) => over_the_market(h, decade),
        (..193, 1) => with_columns(h, decade),
        (..193, _) => great_hall(h),
        (193..196, _) => plain_tower(h, size),
        (196..200, _) => slab_and_drum(h, size),
        _ => glass_hall(h, size),
    }
}

/// The hall of a small town: open arches where the market is held, one fine room over them, and a
/// white cupola with the only clock for miles.
fn over_the_market(h: &mut Hand, decade: u8) {
    let s = stuff(h, decade, 0.45);
    let dark = *h.pal.smoke.soot;
    let [w, d, t] = [13.4, 8.8, 7.8];
    let arches: Vec<Hole> = (0..5).flat_map(|i| [FRONT, BACK].map(|side| hole(side, (i as f32 - 2.0) * 2.5, 0.0, 1.75, 2.9, mouth(shade(dark, 1.4), true)))).chain([RIGHT, LEFT].into_iter().flat_map(|side| [-2.5f32, 0.0, 2.5].map(|x| hole(side, x, 0.0, 1.75, 2.9, mouth(shade(dark, 1.4), true))))).collect();
    let rows = [Row { y: 4.3, w: 1.2, h: 2.5, every: 2.5, kind: if decade < 185 { SASH } else { paned(2, 4, true) } }];
    h.body(&Body::new([0.0; 3], [w, d, t], s.wall, s.trim, s.frame).top(Top::Pitched(3.1, HIPS), s.slate).rows(&rows).holes(&arches));
    h.course([0.0; 3], [w, d], 3.4, 0.34, 0.16, s.trim);
    h.course([0.0; 3], [w, d], t - 0.36, 0.42, 0.24, s.trim);
    // The town's arms over the middle.
    if h.near() { h.plate([0.0; 3], [w, d], FRONT, [-0.7, 0.7], [3.65, 4.2], 0.12, *h.pal.vehicles.engine_brass); }
    let white = *h.pal.walls.window_frame;
    let y = t + 2.3;
    h.block([0.0, y, 0.0], [2.5, 2.5, 2.2], white);
    h.clock([0.0, y + 1.25, 0.0], 1.25, 0.72);
    h.cap([0.0, 0.0, 0.0], [2.5, 2.5], y + 2.1, 0.2, 0.14, white);
    h.lantern([0.0, y + 2.3, 0.0], 0.98, 3.6, h.by(8, 6, 4), white, s.copper, true);
}

/// A temple with offices: columns, a gable, and a tower with a clock behind it.
fn with_columns(h: &mut Hand, decade: u8) {
    let s = stuff(h, decade, 0.85);
    let [w, d, t] = [27.0, 15.0, 11.6];
    let at = [0.0, 0.0, -1.0];
    let rows = [Row { y: 0.9, w: 1.2, h: 1.7, every: 2.8, kind: SASH }, Row { y: 4.5, w: 1.3, h: 3.0, every: 2.8, kind: paned(2, 4, true) }, Row { y: 8.6, w: 1.2, h: 1.6, every: 2.8, kind: SASH }];
    let door = [hole(FRONT, 0.0, 0.4, 2.0, 3.6, leaves(h.paint(), true))];
    h.body(&Body::new(at, [w, d, t], s.wall, s.trim, s.frame).top(Top::Flat(1.0), s.slate).rows(&rows).holes(&door));
    h.course(at, [w, d], 3.7, 0.36, 0.18, s.trim);
    h.course(at, [w, d], t - 0.1, 0.55, 0.38, s.trim);
    h.body(&Body { foot: false, ..Body::new([0.0, t + 0.1, -1.0], [w - 2.6, d - 2.6, 0.6], s.wall, s.trim, s.frame).top(Top::Pitched(2.6, HIPS), s.slate) });
    h.portico(0.0, 6.5, 10.4, 2.7, 10.0, 6, 2.6, s.trim, s.slate);
    for x in [-0.5f32, 0.5] { for z in [-0.5f32, 0.5] { h.block([x * (w - 1.4), 0.0, -1.0 + z * (d - 1.4)], [1.7, 1.7, t + 1.1], shade(s.wall, 1.02)); } }
    tower(h, [0.0, t - 2.0, -2.4], 5.2, 12.0, &s, false);
}

/// A square tower on a roof: a plain stage, a stage for the bells, clocks, and a dome or a spire.
fn tower(h: &mut Hand, [x, y, z]: P, wide: f32, high: f32, s: &Stuff, spire: bool) {
    h.block([x, y, z], [wide, wide, high * 0.55], s.wall);
    h.cap([x, 0.0, z], [wide, wide], y + high * 0.55, 0.4, 0.24, s.trim);
    let inner = wide * 0.9;
    let bell = [hole(FRONT, 0.0, high * 0.06, inner * 0.42, high * 0.24, crate::old::kit::Open::Louvre), hole(RIGHT, 0.0, high * 0.06, inner * 0.42, high * 0.24, crate::old::kit::Open::Louvre), hole(BACK, 0.0, high * 0.06, inner * 0.42, high * 0.24, crate::old::kit::Open::Louvre), hole(LEFT, 0.0, high * 0.06, inner * 0.42, high * 0.24, crate::old::kit::Open::Louvre)];
    h.body(&Body { foot: false, ..Body::new([x, y + high * 0.55 + 0.4, z], [inner, inner, high * 0.36], s.wall, s.trim, s.frame).holes(&bell) });
    let top = y + high * 0.91 + 0.4;
    h.cap([x, 0.0, z], [inner, inner], top, 0.4, 0.28, s.trim);
    h.clock([x, y + high * 0.41, z], wide * 0.5, wide * 0.27);
    if spire {
        h.drum([x, top + 0.4, z], inner * 0.72, 0.0, high * 0.72, h.by(8, 8, 4), s.copper, None);
        if !h.far() { for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { h.drum([x + a * inner * 0.46, top + 0.4, z + b * inner * 0.46], 0.42, 0.0, 2.6, 4, s.trim, None); } }
        h.flag([x, top + high * 0.68, z], 3.6, *h.pal.vehicles.engine_brass);
    } else {
        h.drum([x, top + 0.4, z], inner * 0.5, inner * 0.5, high * 0.1, h.by(10, 8, 6), s.trim, None);
        h.dome([x, top + 0.4 + high * 0.1, z], inner * 0.52, inner * 0.5, h.by(10, 8, 6), s.copper);
        h.lantern([x, top + 0.2 + high * 0.1 + inner * 0.46, z], inner * 0.15, 2.4, 6, s.trim, s.copper, true);
    }
}

/// What a city builds when its mills pay: corner pavilions under steep roofs, an arcade, and one
/// tower that is seen from every street.
fn great_hall(h: &mut Hand) {
    let s = stuff(h, 188, 0.8);
    let (w, d, t) = (50.0, 24.0, 15.6);
    let at = [0.0, 0.0, -2.0];
    let rows = [Row { y: 0.8, w: 1.5, h: 2.8, every: 3.1, kind: paned(2, 4, true) }, Row { y: 5.6, w: 1.5, h: 3.4, every: 3.1, kind: paned(2, 5, true) }, Row { y: 11.0, w: 1.3, h: 2.3, every: 3.1, kind: SASH }];
    h.body(&Body::new(at, [w, d, t], s.wall, s.trim, s.frame).top(Top::Flat(0.9), s.felt).rows(&rows));
    h.course(at, [w, d], 4.7, 0.44, 0.2, s.trim);
    h.course(at, [w, d], 10.2, 0.34, 0.16, s.trim);
    h.course(at, [w, d], t - 0.2, 0.6, 0.4, s.trim);
    // Steep roofs on what stands forward at the corners, with an iron crest.
    for x in [-1.0f32, 1.0] {
        for (z, deep) in [(8.4f32, 6.0f32), (-12.4, 6.0)] {
            let c = [x * (w * 0.5 - 3.9), 0.0, z];
            h.body(&Body::new(c, [9.0, deep, t + 1.0], s.wall, s.trim, s.frame).top(Top::Open, s.slate).rows(&rows));
            h.cap(c, [9.0, deep], t + 0.8, 0.6, 0.36, s.trim);
            let y = t + 1.4;
            let (a, b, r) = ([4.7, deep * 0.5 + 0.2], [2.6, deep * 0.5 - 1.6], 6.2);
            steep(h, [c[0], y, z], a, b, r, s.slate);
        }
    }
    steep(h, [0.0, t + 0.6, -2.0], [w * 0.5 - 9.4, d * 0.5 - 1.6], [w * 0.5 - 11.0, d * 0.5 - 5.4], 4.4, s.slate);
    // The middle, with its steps and its arches.
    let doors: Vec<Hole> = [-3.4f32, 0.0, 3.4].into_iter().map(|x| hole(FRONT, x, 0.5, 2.1, 3.9, leaves(h.paint(), true))).chain([-3.4f32, 0.0, 3.4].into_iter().map(|x| hole(FRONT, x, 5.9, 1.9, 4.2, paned(2, 6, true)))).collect();
    let c = [0.0, 0.0, 9.0];
    h.body(&Body::new(c, [13.0, 6.0, t + 0.6], s.wall, s.trim, s.frame).top(Top::Open, s.slate).holes(&doors).show([true, true, false, true]));
    h.cap(c, [13.0, 6.0], t + 0.4, 0.6, 0.36, s.trim);
    h.pediment(0.0, 13.4, t + 1.0, 3.4, 4.0, 12.2, s.wall, s.slate);
    for i in 0..h.by(4, 2, 1) { let k = i as f32; h.block([0.0, 0.0, 12.9 - 0.45 * k], [12.0 - 0.8 * k, 2.6, 0.16 * (k + 1.0)], shade(s.trim, 0.94 + 0.02 * k)); }
    tower(h, [0.0, t - 1.0, -0.5], 8.4, 26.0, &s, true);
    for x in [-1.0f32, 1.0] { h.flag([x * (w * 0.5 - 3.9), t + 7.6, 8.4], 5.0, *h.pal.roofs.awnings[0]); }
    for x in [-13.0f32, 13.0] { h.stack(x, -6.0, t + 3.0, t + 8.0, [1.0, 2.6], 4); }
}

/// A roof as steep as the French had it: four slopes to a flat with a crest.
fn steep(h: &mut Hand, [x, y, z]: P, a: [f32; 2], b: [f32; 2], rise: f32, col: Rgba) {
    let ring = |r: [f32; 2], y: f32| [[x - r[0], y, z + r[1]], [x + r[0], y, z + r[1]], [x + r[0], y, z - r[1]], [x - r[0], y, z - r[1]]];
    let (lo, hi) = (ring(a, y), ring([b[0].max(0.4), b[1].max(0.3)], y + rise));
    for (i, (n, k)) in [([0.0, 0.5, 1.0], 1.0), ([1.0, 0.5, 0.0], 0.92), ([0.0, 0.5, -1.0], 0.84), ([-1.0, 0.5, 0.0], 0.95)].into_iter().enumerate() {
        let j = (i + 1) % 4;
        h.face(&[lo[i], lo[j], hi[j], hi[i]], shade(col, k), n);
    }
    h.face(&hi, shade(col, 0.9), [0.0, 1.0, 0.0]);
    let up = |p: P| [p[0], p[1] + 0.02, p[2]];
    h.railing(&[up(hi[0]), up(hi[1]), up(hi[2]), up(hi[3]), up(hi[0])], 0.7, 0.9, *h.pal.iron.plate);
}

/// Between the wars and after: brick laid like cloth, a copper roof, and a tower without any
/// ornament but its clock.
fn plain_tower(h: &mut Hand, size: u8) {
    let p = h.pal;
    let s = stuff(h, 193, 0.2);
    let k = usize::from(size.min(2));
    let (w, d, t, high) = ([20.0, 34.0, 46.0][k], [10.0, 14.0, 16.0][k], [7.4, 11.2, 14.8][k], [21.0, 34.0, 46.0][k]);
    let brick = h.one(&[*p.brick.terrace_orange, *p.brick.pale, *p.brick.red], 6);
    let white = *p.modern.portland;
    let glass = *p.glass.window;
    let floors = (t / 3.7) as usize;
    let rows: Vec<Row> = (0..floors).map(|i| Row { y: 3.7 * i as f32 + 0.9, w: 1.4, h: if i == 1 { 2.4 } else { 1.9 }, every: 2.6, kind: glazed(glass, 2, 3) }).collect();
    h.body(&Body::new([0.0; 3], [w, d, t], brick, white, white).top(Top::Pitched(2.6, HIPS), s.copper).rows(&rows));
    h.course([0.0; 3], [w, d], t - 0.3, 0.4, 0.3, white);
    // Piers before the doors, as high as two floors.
    let pw = w * 0.34;
    let n = h.by(6, 6, 4);
    for i in 0..n { let x = -w * 0.1 + pw * (i as f32 / (n - 1) as f32 - 0.5); h.block([x, 0.3, d * 0.5 + 1.5], [0.7, 0.7, 6.4], white); }
    h.block([-w * 0.1, 6.7, d * 0.5 + 1.0], [pw + 1.4, 2.6, 0.8], white);
    h.block([-w * 0.1, 0.0, d * 0.5 + 1.3], [pw + 2.0, 3.4, 0.3], shade(white, 0.95));
    let side = w * 0.12 + 1.6;
    let at = [w * 0.5 - side * 0.5 - 1.0, 0.0, d * 0.5 - side * 0.5 + 0.8];
    let slits = [hole(FRONT, 0.0, high * 0.2, 0.7, high * 0.45, glazed(glass, 1, 8)), hole(RIGHT, 0.0, high * 0.2, 0.7, high * 0.45, glazed(glass, 1, 8))];
    h.body(&Body::new(at, [side, side, high], brick, white, white).holes(&slits));
    h.cap(at, [side, side], high - 0.1, 0.5, 0.25, white);
    h.clock([at[0], high - side * 0.55, at[2]], side * 0.5, side * 0.34);
    h.body(&Body { foot: false, ..Body::new([at[0], high + 0.4, at[2]], [side * 0.7, side * 0.7, 2.6], white, white, white).rows(&[Row { y: 0.2, w: 0.5, h: 2.1, every: 0.95, kind: mouth(*p.smoke.soot, false) }]) });
    h.drum([at[0], high + 3.0, at[2]], side * 0.62, 0.0, side * 0.55, 4, s.copper, None);
    h.flag([at[0], high + 3.0 + side * 0.5, at[2]], 3.4, *p.roofs.awnings[3]);
}

/// The council sits in a drum of its own, and its clerks in a slab behind.
fn slab_and_drum(h: &mut Hand, size: u8) {
    let p = h.pal;
    let k = usize::from(size.min(2));
    let (w, floors) = ([24.0, 38.0, 50.0][k], [3, 6, 11][k]);
    let (conc, glass) = (*p.modern.concrete, *p.modern.curtain_glass);
    let each = 3.5;
    let t = each * floors as f32 + 3.6;
    let at = [0.0, 0.0, -6.0];
    let rows: Vec<Row> = (0..floors).map(|i| Row { y: each * i as f32 + 1.0, w: 2.7, h: 1.9, every: 2.9, kind: glazed(glass, 2, 1) }).collect();
    h.body(&Body { foot: false, ..Body::new([at[0], 3.6, at[2]], [w, 11.0, t - 3.6], conc, conc, *p.modern.mullion).top(Top::Flat(0.6), *p.modern.felt).rows(&rows).lit([true, false, true, false]) });
    for x in [-1.0f32, 1.0] { h.within([x * (w * 0.5 + 0.03), 0.0, at[2]], x * std::f32::consts::FRAC_PI_2, |h| h.body(&Body { foot: false, ..Body::new([0.0, 3.6, -0.5], [1.6, 1.0, t - 3.6], conc, conc, *p.modern.mullion).holes(&[hole(FRONT, 0.0, 1.0, 1.0, t - 5.6, glazed(glass, 1, (floors * 2) as u8))]).show([true, false, false, false]) })); }
    let (n, step) = share(w - 0.6, 2.9);
    if !h.far() { for i in 0..=n { for side in [FRONT, BACK] { let m = -(w - 0.6) * 0.5 + step * i as f32; h.plate(at, [w, 11.0], side, [m - 0.2, m + 0.2], [3.6, t], 0.32, shade(conc, 1.1)); } } }
    // It stands on piers over an open floor of glass.
    h.body(&Body::new([0.0, 0.0, -6.0], [w - 5.0, 8.0, 3.6], *p.modern.mullion, conc, *p.modern.mullion).rows(&[Row { y: 0.2, w: 2.8, h: 3.0, every: 3.0, kind: glazed(glass, 2, 1) }]));
    let (n, step) = share(w - 2.0, 6.0);
    for i in 0..=n { for z in [-10.9f32, -1.1] { h.block([-(w - 2.0) * 0.5 + step * i as f32, 0.0, z], [0.7, 1.0, 3.6], shade(conc, 1.02)); } }
    // The drum.
    let (r, x) = ([6.0, 8.0, 10.0][k], -w * 0.5 + [7.0, 10.0, 13.0][k]);
    let sides = h.by(18, 12, 8);
    h.drum([x, 0.0, 6.2], r * 0.82, r * 0.82, 3.2, sides, glass, None);
    h.turned([x, 3.0, 6.2], &[[r * 0.86, 0.0], [r, 0.5], [r, 4.4], [r * 1.05, 4.6], [r * 1.05, 5.1]], sides, conc);
    h.dome([x, 8.1, 6.2], r * 1.05, r * 0.24, sides, *p.modern.copper);
    if !h.far() { for i in 0..sides { let a = std::f32::consts::TAU * i as f32 / sides as f32; h.bar([x + a.cos() * r * 1.01, 3.2, 6.2 + a.sin() * r * 1.01], [x + a.cos() * r * 1.01, 7.6, 6.2 + a.sin() * r * 1.01], h.by(0.3, 0.36, 0.4), shade(conc, 1.1)); } }
    h.flag([x, 8.1 + r * 0.24, 6.2], 6.0, *p.roofs.awnings[0]);
    // A clock all the same, on a stair of its own.
    let c = [w * 0.5 + 1.6, 0.0, -6.0];
    h.block(c, [3.4, 7.0, t + 4.0], shade(conc, 0.84));
    h.clock([c[0], t + 1.6, c[2] + 1.8], 1.72, 1.15);
}

/// Everybody may look in: glass between white fins under one wide roof, and the council in an egg
/// of timber that stands in the light.
fn glass_hall(h: &mut Hand, size: u8) {
    let p = h.pal;
    let k = usize::from(size.min(2));
    let (w, d, t) = ([22.0, 36.0, 48.0][k], [12.0, 17.0, 22.0][k], [8.0, 12.0, 20.0][k]);
    let (white, glass, timber) = (*p.modern.cladding_white, *p.modern.sky_glass, *p.modern.cladding_timber);
    let floors = (t / 4.0) as u8;
    let rows = [Row { y: 0.2, w: 1.75, h: t - 0.6, every: 1.9, kind: glazed(glass, 1, floors) }];
    h.body(&Body::new([0.0; 3], [w, d, t], white, white, white).top(Top::Open, white).rows(&rows));
    let (n, step) = share(w - 0.6, 1.9);
    if !h.far() { for i in 0..=n { let x = -(w - 0.6) * 0.5 + step * i as f32; for s in [-1.0f32, 1.0] { h.block([x, 0.0, s * (d * 0.5 + 0.35)], [0.14, 0.7, t], white); } } }
    h.block([0.0, t, 1.2], [w + 4.0, d + 6.0, 0.55], white);
    h.capped([0.0, t + 0.55, 0.0], [w - 3.0, d - 3.0, 0.25], white, *p.modern.green_roof);
    h.panels(w * 0.2, t + 0.85, 0.0, [w * 0.45, d * 0.6]);
    let (n, step) = share(w + 2.0, 6.0);
    if !h.far() { for i in 0..=n { let x = -(w + 2.0) * 0.5 + step * i as f32; h.drum([x, 0.0, d * 0.5 + 3.6], 0.2, 0.2, t, 6, white, None); } }
    // The egg comes out of the glass at one corner and through the roof.
    let r = [3.6, 5.2, 7.0][k];
    let (x, z) = (-w * 0.5 + r * 1.2, d * 0.5 - r * 0.35);
    let sides = h.by(16, 11, 8);
    h.turned([x, 0.0, z], &[[r * 0.6, 0.0], [r * 0.95, t * 0.3], [r, t * 0.55], [r * 0.9, t * 0.85], [r * 0.62, t * 1.1], [r * 0.2, t * 1.24], [0.0, t * 1.26]], sides, timber);
    if h.near() { for f in [0.3f32, 0.55, 0.85] { let q = if f < 0.4 { 0.95 } else if f < 0.7 { 1.0 } else { 0.9 }; h.turned([x, t * f, z], &[[r * q + 0.06, -0.1], [r * q + 0.06, 0.1]], sides, shade(timber, 0.8)); } }
    h.flag([w * 0.5 + 0.6, 0.0, d * 0.5 + 2.0], 10.0, *p.roofs.awnings[3]);
}

// ---------------------------------------------------------------- courts and libraries

/// The law is meant to be looked up at: steps, columns and hardly a window. Over the gable hang
/// the scales.
fn court(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let gold = *p.vehicles.engine_brass;
    if decade >= 195 {
        let (conc, glass) = (*p.modern.portland, *p.modern.curtain_glass);
        let rows = [Row { y: 1.0, w: 0.8, h: 8.2, every: 2.4, kind: glazed(glass, 1, 4) }];
        let way = [hole(FRONT, 0.0, 0.0, 7.0, 8.6, glazed(*p.modern.tower_glass, 4, 3))];
        h.body(&Body::new([0.0, 0.0, -1.0], [28.0, 17.0, 10.6], conc, conc, *p.modern.mullion).top(Top::Flat(0.8), *p.modern.felt).rows(&rows).holes(&way));
        h.block([0.0, 9.2, 8.6], [11.0, 5.0, 1.6], conc);
        for x in [-4.8f32, 4.8] { h.block([x, 0.0, 10.4], [1.0, 1.0, 9.2], conc); }
        for i in 0..h.by(3, 1, 1) { h.block([0.0, 0.0, 12.0 - 0.6 * i as f32], [13.0, 3.0, 0.2 * (i + 1) as f32], shade(conc, 0.96)); }
        scales(h, [0.0, 10.9, 10.8], 3.0, gold);
        h.plant(0.0, 10.8, -4.0, [20.0, 6.0], 4, *p.modern.shed_roof);
        return;
    }
    let s = stuff(h, decade, 1.0);
    let [w, d, t] = [24.0, 15.0, 9.6];
    let at = [0.0, 1.2, -2.0];
    let rows = [Row { y: 1.6, w: 1.2, h: 3.4, every: 4.0, kind: paned(2, 5, false) }];
    let door = [hole(FRONT, 0.0, 0.0, 2.2, 4.4, leaves(h.paint(), false))];
    h.block([0.0, 0.0, -2.0], [w + 1.6, d + 1.6, 1.2], shade(s.wall, 0.86));
    h.body(&Body { foot: false, ..Body::new(at, [w, d, t], s.wall, s.trim, s.frame).top(Top::Flat(0.9), s.felt).rows(&rows).holes(&door) });
    h.course(at, [w, d], t - 0.2, 0.7, 0.42, s.trim);
    // Cells below, with bars.
    if h.near() { for i in 0..5 { let x = 4.6 + 1.7 * i as f32; for m in [-1.0f32, 1.0] { h.plate([0.0, 0.0, -2.0], [w + 1.6, d + 1.6], FRONT, [m * x - 0.45, m * x + 0.45], [0.3, 0.85], 0.05, *p.smoke.soot); } } }
    h.within([0.0, 1.2, 0.0], 0.0, |h| h.portico(0.0, 5.5, 12.0, 3.2, 9.2, 6, 2.9, s.trim, s.slate));
    for i in 0..h.by(4, 2, 1) { let k = i as f32; h.block([0.0, 0.0, 10.6 - 0.5 * k], [13.4 - 0.2 * k, 3.0, 0.3 * (k + 1.0)], shade(s.trim, 0.93 + 0.02 * k)); }
    scales(h, [0.0, 13.3, 8.6], 2.6, gold);
}

/// Two pans on a beam.
fn scales(h: &mut Hand, [x, y, z]: P, high: f32, col: Rgba) {
    if h.far() { return; }
    let t = h.by(0.12, 0.2, 0.3);
    let w = high * 0.62;
    h.bar([x, y, z], [x, y + high, z], t * 1.3, col);
    h.block([x, y, z], [high * 0.42, 0.4, 0.2], col);
    h.bar([x - w, y + high * 0.92, z], [x + w, y + high * 0.92, z], t, col);
    for s in [-1.0f32, 1.0] {
        let (px, py) = (x + s * w, y + high * 0.36);
        for a in [-1.0f32, 1.0] { h.bar([px, y + high * 0.92, z], [px + a * high * 0.22, py, z], t * 0.6, col); }
        h.turned([px, py - high * 0.12, z], &[[0.0, 0.0], [high * 0.2, 0.05], [high * 0.26, high * 0.13]], h.by(8, 6, 4), col);
    }
}

/// A round room for reading under a dome, and in later years a wall of books behind glass.
fn library(h: &mut Hand, decade: u8) {
    let p = h.pal;
    if decade >= 195 {
        let (white, glass) = (*p.modern.cladding_white, *p.modern.sky_glass);
        let late = decade >= 200;
        let wall = if late { *p.modern.cladding_timber } else { *p.brick.pale };
        let [w, d, t] = [22.0, 14.0, 8.4];
        let way = [hole(FRONT, 6.4, 0.0, 5.0, 3.2, glazed(glass, 3, 1))];
        h.body(&Body::new([0.0; 3], [w, d, t], wall, white, *p.modern.mullion).top(Top::Flat(0.5), if late { *p.modern.green_roof } else { *p.modern.felt }).rows(&[Row { y: 4.6, w: 2.4, h: 2.6, every: 3.2, kind: glazed(glass, 2, 2) }]).holes(&way).lit([false, true, true, true]));
        // The front is one shelf: coloured backs of books from the ground to the roof.
        let b = h.bright();
        let books = [b[0], b[3], b[1], *p.modern.terracotta, b[2], shade(b[1], 0.7), white];
        let n = h.by(26, 16, 0);
        for i in 0..n {
            let x0 = -w * 0.5 + 0.5 + (w - 1.0) * i as f32 / n as f32;
            let wide = (w - 1.0) / n as f32 * 0.86;
            for (y0, y1, k) in [(0.4f32, 3.6f32, 0), (4.4, 7.8, 3)] {
                if y0 < 1.0 && x0 + wide > 3.4 && x0 < 9.4 { continue; }
                let tall = (y1 - y0) * (0.74 + 0.26 * h.luck(300 + (i * 2 + k) as i32));
                h.plate([0.0; 3], [w, d], FRONT, [x0, x0 + wide], [y0, y0 + tall], 0.16, books[(i * 5 + k) % books.len()]);
            }
        }
        for y in [0.1f32, 3.9] { h.plate([0.0; 3], [w, d], FRONT, [-w * 0.5, w * 0.5], [y, y + 0.35], 0.22, white); }
        h.block([6.4, 3.3, d * 0.5 + 1.5], [6.4, 3.0, 0.3], white);
        return;
    }
    let s = stuff(h, decade, 0.6);
    let [w, d, t] = [23.0, 12.0, 6.4];
    let rows = [Row { y: 1.3, w: 1.6, h: 3.6, every: 3.2, kind: paned(3, 6, true) }];
    h.body(&Body::new([0.0, 0.0, -1.0], [w, d, t], s.wall, s.trim, s.frame).top(Top::Pitched(2.4, HIPS), s.slate).rows(&rows));
    h.course([0.0, 0.0, -1.0], [w, d], t - 0.4, 0.46, 0.28, s.trim);
    let door = [hole(FRONT, 0.0, 0.4, 2.0, 3.6, leaves(h.paint(), true))];
    h.body(&Body::new([0.0, 0.0, 0.2], [8.4, 13.0, t + 1.2], s.wall, s.trim, s.frame).top(Top::Flat(0.5), s.felt).holes(&door));
    h.course([0.0, 0.0, 0.2], [8.4, 13.0], t + 0.9, 0.5, 0.3, s.trim);
    h.portico(0.0, 6.7, 5.4, 1.6, 6.2, 4, 0.0, s.trim, s.slate);
    // The dome, with a ring of windows under it.
    let y = t + 1.7;
    let sides = h.by(14, 10, 8);
    h.drum([0.0, y, 0.0], 3.9, 3.9, 2.0, sides, s.trim, None);
    if !h.far() { for i in 0..sides { let a = std::f32::consts::TAU * i as f32 / sides as f32; let (c, q) = (a.cos(), a.sin()); let r = 3.9 * (std::f32::consts::PI / sides as f32).cos() + 0.05; h.face(&[[c * r - q * 0.4, y + 0.4, q * r + c * 0.4], [c * r + q * 0.4, y + 0.4, q * r - c * 0.4], [c * r + q * 0.4, y + 1.6, q * r - c * 0.4], [c * r - q * 0.4, y + 1.6, q * r + c * 0.4]], *p.glass.window, [c, 0.0, q]); } }
    h.turned([0.0, y + 2.0, 0.0], &[[4.25, 0.0], [4.25, 0.3]], sides, s.trim);
    h.dome([0.0, y + 2.3, 0.0], 4.0, 3.0, sides, s.copper);
    h.lantern([0.0, y + 5.1, 0.0], 0.6, 2.2, 6, s.trim, s.copper, true);
    // An open book over the door.
    if !h.far() { let (white, z) = (*p.walls.window_frame, 8.7); for m in [-1.0f32, 1.0] { h.sheet(&[[0.0, 6.5, z - 0.3], [m * 1.3, 6.9, z], [m * 1.3, 7.9, z - 0.3], [0.0, 7.5, z - 0.6]], white, [0.0, 0.4, 1.0]); } }
}

// ---------------------------------------------------------------- homes for those who cannot keep one

/// A house for forty old people: low, many windows, a balcony or a bay to each room, and a glass
/// room to sit in.
fn care_home(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let late = decade >= 199;
    let (wall, two) = if late { (h.one(&[*p.brick.pale, *p.brick.terrace_orange], 7), *p.modern.render) } else { (h.one(&[*p.brick.red, *p.brick.terrace_orange], 7), *p.walls.cream) };
    let white = *p.walls.window_frame;
    let roof = h.one(&[*p.roofs.tile_red, *p.roofs.tile_orange, *p.slate.house], 8);
    let floors = if late { 3 } else { 2 };
    let t = 2.9 * floors as f32;
    let rows: Vec<Row> = (0..floors).map(|i| Row { y: 2.9 * i as f32 + 0.8, w: 1.3, h: 1.4, every: 2.9, kind: CASEMENT }).collect();
    let top = Top::Pitched(3.2, HIPS);
    h.body(&Body::new([0.0, 0.0, -4.0], [36.0, 8.4, t], wall, white, white).top(top, roof).rows(&rows));
    for x in [-1.0f32, 1.0] {
        h.body(&Body::new([x * 14.2, 0.0, 3.0], [8.4, 14.0, t], wall, white, white).top(Top::Across(3.2, [End::Hip, End::Party]), roof).rows(&rows));
        // Bays under small gables, washed in another colour.
        for z in [0.0f32, 5.4] {
            h.within([x * 9.4, 0.0, z + 0.9], -x * std::f32::consts::FRAC_PI_2, |h| {
                h.body(&Body::new([0.0; 3], [3.2, 1.6, t + 0.3], two, white, white).top(Top::Across(1.7, [End::Gable, End::Party]), roof).rows(&(0..floors).map(|i| Row { y: 2.9 * i as f32 + 0.7, w: 1.9, h: 1.6, every: 3.0, kind: CASEMENT }).collect::<Vec<_>>()));
            });
        }
        for f in 1..floors {
            let y = 2.9 * f as f32;
            h.block([x * 14.2, y - 0.1, 10.8], [5.0, 1.6, 0.2], white);
            h.railing(&[[x * 14.2 - 2.4, y + 0.1, 10.0], [x * 14.2 - 2.4, y + 0.1, 11.5], [x * 14.2 + 2.4, y + 0.1, 11.5], [x * 14.2 + 2.4, y + 0.1, 10.0]], 0.95, 0.5, *p.modern.mullion);
        }
    }
    // The way in is level, under a roof one can be driven beneath, and beside it they sit in the sun.
    let door = [hole(FRONT, 0.0, 0.0, 2.6, 2.4, glazed(*p.glass.window, 2, 1))];
    h.body(&Body::new([0.0, 0.0, 0.6], [6.4, 3.4, t + 0.6], two, white, white).top(Top::Across(2.2, [End::Gable, End::Party]), roof).holes(&door).rows(&rows[1..]).lit([true, false, false, false]));
    h.block([0.0, 2.8, 4.2], [6.0, 4.2, 0.3], white);
    if !h.far() { for x in [-2.7f32, 2.7] { h.block([x, 0.0, 6.0], [0.3, 0.3, 2.8], white); } }
    let glass = *p.glass.roof_light;
    let sun = [-6.6, 0.0, 1.8];
    h.body(&Body::new(sun, [5.4, 3.2, 2.5], white, white, white).top(Top::Pitched(1.1, HIPS), glass).rows(&[Row { y: 0.5, w: 1.0, h: 1.8, every: 1.15, kind: glazed(glass, 1, 1) }]));
    if h.near() { for x in [4.6f32, 7.2] { bench(h, [x, 0.0, 3.4]); } }
    for x in [-12.0f32, 6.0] { if !late { h.stack(x, -4.0, t + 1.6, t + 4.4, [1.4, 0.7], 3); } }
}

fn bench(h: &mut Hand, [x, y, z]: P) {
    let wood = *h.pal.timber.boards;
    h.block([x, y + 0.42, z], [1.7, 0.45, 0.07], wood);
    h.block([x, y + 0.6, z - 0.24], [1.7, 0.06, 0.4], wood);
    for a in [-0.7f32, 0.7] { h.block([x + a, y, z], [0.08, 0.42, 0.42], *h.pal.iron.plate); }
}

/// As the law of 1834 had them: a cross of plain wings about a tower from which the master sees
/// all four yards, and a wall round it.
fn workhouse(h: &mut Hand) {
    let p = h.pal;
    let s = stuff(h, 183, 0.35);
    let wall = shade(s.wall, 0.9);
    let t = 8.7;
    let rows: Vec<Row> = (0..3).map(|i| Row { y: 2.9 * i as f32 + 1.0, w: 0.85, h: 1.25, every: 2.6, kind: SASH }).collect();
    let l = 17.0;
    for x in [-1.0f32, 1.0] { h.body(&Body::new([x * (l * 0.5 + 3.0), 0.0, 0.0], [l, 7.0, t], wall, s.trim, s.frame).top(Top::Pitched(2.7, if x > 0.0 { [End::Gable, End::Party] } else { [End::Party, End::Gable] }), s.slate).rows(&rows)); }
    for z in [-1.0f32, 1.0] { h.body(&Body::new([0.0, 0.0, z * (l * 0.5 + 1.0)], [7.0, l - 4.0, t], wall, s.trim, s.frame).top(Top::Across(2.7, if z > 0.0 { [End::Gable, End::Party] } else { [End::Party, End::Gable] }), s.slate).rows(&rows)); }
    // Eight sides, with a window to every yard.
    h.drum([0.0; 3], 5.4, 5.4, t + 3.0, 8, wall, None);
    h.drum([0.0, t + 3.0, 0.0], 5.9, 0.7, 2.9, 8, s.slate, Some(s.slate));
    if !h.far() { for i in 0..8 { let a = std::f32::consts::TAU * i as f32 / 8.0; let (c, q) = (a.cos(), a.sin()); let r = 5.4 * (std::f32::consts::PI / 8.0).cos() + 0.06; h.face(&[[c * r - q * 0.55, t + 0.9, q * r + c * 0.55], [c * r + q * 0.55, t + 0.9, q * r - c * 0.55], [c * r + q * 0.55, t + 2.4, q * r - c * 0.55], [c * r - q * 0.55, t + 2.4, q * r + c * 0.55]], *p.glass.window, [c, 0.0, q]); } }
    h.lantern([0.0, t + 5.8, 0.0], 0.8, 2.8, h.by(8, 6, 4), *p.walls.window_frame, s.slate, true);
    for (x, z) in [(-12.0f32, 0.0f32), (12.0, 0.0), (0.0, -9.0)] { h.stack(x, z, t + 1.2, t + 4.8, [1.2, 1.6], 4); }
    // The front, where one asks to be let in, and the wall of the yards.
    let (w, d) = (44.0, 38.0);
    let gate = [hole(FRONT, 0.0, 0.0, 2.6, 3.0, leaves(*p.timber.door, true))];
    let low = [Row { y: 1.0, w: 0.9, h: 1.3, every: 2.6, kind: SASH }];
    h.body(&Body::new([0.0, 0.0, d * 0.5 - 2.2], [21.0, 4.6, 3.6], wall, s.trim, s.frame).top(Top::Pitched(1.9, HIPS), s.slate).rows(&low).holes(&gate));
    h.pediment(0.0, 4.6, 3.5, 1.5, d * 0.5 - 2.4, d * 0.5 + 0.25, wall, s.slate);
    let (high, thick) = (2.5, 0.4);
    let yard = shade(wall, 0.96);
    for x in [-1.0f32, 1.0] { h.block([x * (w * 0.5 + 10.5) * 0.5, 0.0, d * 0.5 - 0.6], [w * 0.5 - 10.5, thick, high], yard); h.block([x * w * 0.5, 0.0, -0.3], [thick, d - 0.6, high], yard); }
    h.block([0.0, 0.0, -d * 0.5], [w, thick, high], yard);
}

// ---------------------------------------------------------------- the university

fn university(h: &mut Hand, decade: u8) {
    match decade { ..184 => old_court(h), 184..195 => brick_college(h), 195..199 => plate_glass(h), _ => round_the_lawn(h) }
}

/// A range of rooms along a side of a court.
fn range(h: &mut Hand, at: P, size: P, across: bool, s: &Stuff, rows: &[Row], holes: &[Hole], ends: [End; 2]) {
    let top = if across { Top::Across(3.0, ends) } else { Top::Pitched(3.0, ends) };
    h.body(&Body::new(at, size, s.wall, s.trim, s.frame).top(top, s.roof).rows(rows).holes(holes));
}

/// One great court of stone behind a gate tower, a chapel along one side of it and a library with a
/// dome in the middle of the back.
fn old_court(h: &mut Hand) {
    let mut s = stuff(h, 178, 1.0);
    s.roof = *h.pal.roofs.stone_slate;
    let (w, d, t) = (52.0, 42.0, 8.4);
    let rows = [Row { y: 0.9, w: 0.95, h: 1.6, every: 2.6, kind: paned(2, 3, true) }, Row { y: 3.7, w: 0.95, h: 1.6, every: 2.6, kind: paned(2, 3, true) }, Row { y: 6.3, w: 0.95, h: 1.4, every: 2.6, kind: paned(2, 3, true) }];
    lawn(h, [0.0, 0.0, 0.0], [w - 16.0, d - 16.0]);
    range(h, [0.0, 0.0, d * 0.5 - 4.0], [w, 8.0, t], false, &s, &rows, &[], HIPS);
    range(h, [-w * 0.5 + 4.0, 0.0, -4.0], [8.0, d - 8.0, t], true, &s, &rows, &[], [End::Party, End::Hip]);
    range(h, [0.0, 0.0, -d * 0.5 + 4.0], [w - 16.0, 8.0, t], false, &s, &rows, &[], [End::Party, End::Party]);
    // The chapel: windows as high as the wall, buttresses between them.
    let c = [w * 0.5 - 4.6, 0.0, -3.0];
    let long = [Row { y: 2.0, w: 1.9, h: 6.8, every: 4.0, kind: paned(3, 7, true) }];
    h.body(&Body::new(c, [9.6, d - 10.0, 10.8], s.wall, s.trim, s.frame).top(Top::Across(5.0, GABLES), *h.pal.roofs.church_lead).rows(&long).holes(&[hole(BACK, 0.0, 2.0, 4.4, 8.0, paned(5, 8, true))]));
    if !h.far() { let (n, step) = share(d - 10.6, 4.0); for i in 0..=n { let z = c[2] - (d - 10.6) * 0.5 + step * i as f32; for m in [-1.0f32, 1.0] { h.block([c[0] + m * 5.2, 0.0, z], [1.0, 0.7, 9.4], s.trim); h.drum([c[0] + m * 5.0, 9.4, z], 0.5, 0.0, 2.6, 4, s.trim, None); } } }
    gate_tower(h, [0.0, 0.0, d * 0.5 - 3.6], 7.6, t + 8.0, &s);
    // The dome.
    let (y, z) = (t + 0.4, -d * 0.5 + 5.0);
    let sides = h.by(16, 11, 8);
    h.block([0.0, 0.0, z], [13.0, 11.0, t + 0.6], s.wall);
    h.drum([0.0, y, z], 5.6, 5.6, 3.8, sides, s.trim, None);
    h.turned([0.0, y + 3.8, z], &[[6.0, 0.0], [6.0, 0.4]], sides, s.trim);
    h.dome([0.0, y + 4.2, z], 5.6, 5.0, sides, *h.pal.roofs.church_lead);
    h.lantern([0.0, y + 9.0, z], 0.9, 3.0, h.by(8, 6, 4), s.trim, *h.pal.roofs.church_lead, true);
}

/// A tower with four turrets over the way in.
fn gate_tower(h: &mut Hand, at: P, wide: f32, high: f32, s: &Stuff) {
    let way = [hole(FRONT, 0.0, 0.0, 3.0, 4.2, leaves(*h.pal.timber.door, true)), hole(FRONT, 0.0, 5.4, 2.6, 4.2, paned(3, 5, true)), hole(BACK, 0.0, 5.4, 2.6, 4.2, paned(3, 5, true)), hole(FRONT, 0.0, 11.4, 1.6, 2.6, paned(2, 3, true))];
    h.body(&Body::new(at, [wide, wide, high], s.wall, s.trim, s.frame).top(Top::Flat(0.9), s.felt).holes(&way));
    h.course(at, [wide, wide], high - 0.5, 0.5, 0.25, s.trim);
    for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (x, z) = (at[0] + a * wide * 0.5, at[2] + b * wide * 0.5);
        h.drum([x, 0.0, z], 0.95, 0.95, high + 2.0, h.by(8, 6, 4), s.wall, None);
        h.dome([x, high + 2.0, z], 1.05, 1.6, h.by(8, 6, 4), s.copper);
    }
}

fn lawn(h: &mut Hand, [x, _, z]: P, [w, d]: [f32; 2]) {
    let (grass, path) = (*h.pal.ground.churchyard_grass, *h.pal.ground.garden_path);
    let mut flat = |x0: f32, x1: f32, z0: f32, z1: f32, y: f32, c: Rgba| h.face(&[[x + x0, y, z + z1], [x + x1, y, z + z1], [x + x1, y, z + z0], [x + x0, y, z + z0]], c, [0.0, 1.0, 0.0]);
    flat(-w * 0.5, w * 0.5, -d * 0.5, d * 0.5, 0.14, path);
    let g = 1.0;
    for a in [-1.0f32, 1.0] { for b in [-1.0f32, 1.0] { let (x0, x1) = (a * g, a * (w * 0.5 - 1.2)); let (z0, z1) = (b * g, b * (d * 0.5 - 1.2)); flat(x0.min(x1), x0.max(x1), z0.min(z1), z0.max(z1), 0.22, grass); } }
}

/// The new universities of the great towns: hard red brick, a hall like a church, and a tower.
fn brick_college(h: &mut Hand) {
    let mut s = stuff(h, 189, 0.0);
    (s.wall, s.roof) = (shade(*h.pal.brick.red, 1.04), *h.pal.slate.house);
    let t = 11.2;
    let rows = [Row { y: 0.9, w: 1.3, h: 2.1, every: 2.7, kind: paned(2, 3, false) }, Row { y: 4.6, w: 1.3, h: 2.1, every: 2.7, kind: paned(2, 3, false) }, Row { y: 8.2, w: 1.3, h: 2.0, every: 2.7, kind: paned(2, 3, true) }];
    for x in [-1.0f32, 1.0] {
        let at = [x * 17.0, 0.0, 6.0];
        range(h, at, [22.0, 10.0, t], false, &s, &rows, &[], if x > 0.0 { [End::Gable, End::Party] } else { [End::Party, End::Gable] });
        for y in [3.7f32, 7.4] { h.course(at, [22.0, 10.0], y, 0.3, 0.13, s.trim); }
        let wing = [x * 24.6, 0.0, -7.0];
        range(h, wing, [10.0, 26.0, t], true, &s, &rows, &[hole(FRONT, 0.0, t + 0.6, 1.4, 1.8, paned(2, 3, true))], GABLES);
        for y in [3.7f32, 7.4] { h.course(wing, [10.0, 26.0], y, 0.3, 0.13, s.trim); }
        for z in [-14.0f32, 0.0] { h.stack(x * 24.6, z, t + 2.0, t + 5.4, [1.0, 1.8], 4); }
    }
    // The hall, between two stair turrets.
    let hall = [0.0, 0.0, -1.0];
    let way = [hole(FRONT, 0.0, 0.3, 2.8, 4.0, leaves(*h.pal.timber.door, true)), hole(FRONT, 0.0, 5.6, 5.6, 8.0, paned(6, 9, true)), hole(BACK, 0.0, 4.6, 5.6, 9.0, paned(6, 9, true))];
    h.body(&Body::new(hall, [12.0, 28.0, 14.0], s.wall, s.trim, s.frame).top(Top::Across(6.0, GABLES), s.roof).rows(&[Row { y: 7.2, w: 1.7, h: 5.2, every: 3.8, kind: paned(3, 6, true) }]).holes(&way).lit([false, true, false, true]));
    for x in [-6.4f32, 6.4] { h.drum([x, 0.0, 12.6], 1.5, 1.5, 17.0, 8, s.wall, None); h.turned([x, 17.0, 12.6], &[[1.8, 0.0], [1.8, 0.4]], 8, s.trim); h.dome([x, 17.4, 12.6], 1.6, 2.4, 8, s.copper); }
    // And the tower by itself, so high because the founder's name is on it.
    let (tx, tz, high) = (13.0, -9.0, 40.0);
    let slit: Vec<Hole> = (0..4).flat_map(|side| [0.12f32, 0.38].map(|y| hole(side, 0.0, high * y, 0.8, high * 0.2, paned(1, 8, true)))).collect();
    h.body(&Body::new([tx, 0.0, tz], [5.6, 5.6, high], s.wall, s.trim, s.frame).holes(&slit));
    if !h.far() { for a in [-1.0f32, 1.0] { for b in [-1.0f32, 1.0] { h.block([tx + a * 2.7, 0.0, tz + b * 2.7], [0.8, 0.8, high], shade(s.wall, 1.05)); } } }
    h.course([tx, 0.0, tz], [5.6, 5.6], high * 0.72, 0.5, 0.4, s.trim);
    h.clock([tx, high * 0.86, tz], 2.8, 1.7);
    h.cap([tx, 0.0, tz], [5.6, 5.6], high, 0.7, 0.6, s.trim);
    h.drum([tx, high + 0.7, tz], 3.6, 0.0, 8.4, 4, s.slate, None);
}

/// Glass, bare concrete and brick on a field outside the town: a tower for the arts, a wedge to
/// lecture in, and a bridge to walk dry from one to the other.
fn plate_glass(h: &mut Hand) {
    let p = h.pal;
    let (conc, glass) = (*p.modern.concrete, *p.modern.curtain_glass);
    let brick = *p.brick.pale;
    let long: Vec<Row> = (0..4).map(|i| Row { y: 3.4 * i as f32 + 1.0, w: 2.5, h: 1.8, every: 2.7, kind: glazed(glass, 2, 1) }).collect();
    h.body(&Body::new([-14.0, 0.0, -14.0], [42.0, 11.0, 14.0], conc, conc, *p.modern.mullion).top(Top::Flat(0.6), *p.modern.gravel).rows(&long).lit([true, false, true, false]));
    if !h.far() { for i in 0..=4 { for side in [FRONT, BACK] { h.plate([-14.0, 0.0, -14.0], [42.0, 11.0], side, [-21.0, 21.0], [3.4 * i as f32 + 0.1, 3.4 * i as f32 + 0.5], 0.24, shade(conc, 1.1)); } } }
    // The tower.
    let floors = 13;
    let rows: Vec<Row> = (0..floors).map(|i| Row { y: 3.3 * i as f32 + 4.6, w: 2.9, h: 2.2, every: 3.0, kind: glazed(*p.modern.tower_glass, 2, 1) }).collect();
    let high = 3.3 * floors as f32 + 5.0;
    h.body(&Body::new([20.0, 0.0, -10.0], [16.0, 16.0, high], *p.modern.mullion, conc, *p.modern.mullion).top(Top::Flat(0.8), *p.modern.felt).rows(&rows));
    for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { h.block([20.0 + a * 7.8, 0.0, -10.0 + b * 7.8], [1.6, 1.6, high + 1.0], conc); }
    h.block([20.0, high, -10.0], [7.0, 7.0, 3.4], conc);
    // The theatre: its floor rises toward the back, and the roof shows it.
    let line = [[-13.0f32, 0.0f32], [0.0, 0.0], [0.0, 4.2], [-1.0, 4.6], [-13.0, 9.4]];
    h.within([-10.0, 0.0, 9.0], 0.0, |h| {
        h.cut(&line, -7.0, 7.0, brick, *p.modern.felt);
        if !h.far() { for z in [-7.05f32, 7.05] { for i in 0..5 { let x = -11.8 + 2.3 * i as f32; h.face(&[[x, 0.4, z], [x + 0.35, 0.4, z], [x + 0.35, 7.8 - 0.85 * i as f32, z], [x, 8.2 - 0.85 * i as f32, z]], shade(brick, 0.76), [0.0, 0.0, z]); } } }
        h.face(&[[0.06, 0.2, -4.6], [0.06, 0.2, 4.6], [0.06, 3.0, 4.6], [0.06, 3.0, -4.6]], glass, [1.0, 0.0, 0.0]);
    });
    // The bridge from one door to another.
    h.block([4.0, 4.0, -5.0], [4.0, 30.0, 0.4], conc);
    h.railing(&[[2.2, 4.4, -19.0], [2.2, 4.4, 9.8]], 1.0, 1.6, *p.modern.mullion);
    h.railing(&[[5.8, 4.4, -19.0], [5.8, 4.4, 9.8]], 1.0, 1.6, *p.modern.mullion);
    for z in [-2.0f32, 7.0] { h.block([4.0, 0.0, z], [1.2, 0.9, 4.0], conc); }
    // The library, deep frames round small windows.
    let lib = [19.0, 0.0, 9.0];
    h.body(&Body::new(lib, [22.0, 14.0, 10.4], brick, conc, *p.modern.mullion).top(Top::Flat(0.9), *p.modern.gravel).rows(&[Row { y: 1.0, w: 2.4, h: 2.4, every: 3.4, kind: glazed(glass, 1, 1) }]));
    for f in 0..2 { for side in 0..4 { let l = if side % 2 == 0 { 22.0 } else { 14.0 }; h.painted(lib, [22.0, 14.0], side, [4.4 + 3.0 * f as f32, 6.6 + 3.0 * f as f32], 1.7, 1.1, &[conc, shade(conc, 1.12)]); let _ = l; } }
}

/// Houses of glass and terracotta round a lawn, and a drum where all the ways meet.
fn round_the_lawn(h: &mut Hand) {
    let p = h.pal;
    let (white, clay, timber) = (*p.modern.cladding_white, *p.modern.terracotta, *p.modern.cladding_timber);
    let glass = [*p.modern.sky_glass, *p.modern.green_glass, *p.modern.tower_glass];
    lawn(h, [0.0, 0.0, 6.0], [26.0, 24.0]);
    let blocks: [(P, P, Rgba, Rgba); 4] = [([-22.0, 0.0, 2.0], [13.0, 34.0, 15.6], clay, glass[0]), ([22.0, 0.0, 2.0], [13.0, 34.0, 11.7], timber, glass[1]), ([-6.0, 0.0, -14.0], [18.0, 13.0, 19.5], white, glass[2]), ([12.0, 0.0, -14.0], [12.0, 11.0, 27.3], clay, glass[0])];
    for (n, (at, size, wall, glass)) in blocks.into_iter().enumerate() {
        let floors = (size[2] / 3.9).round() as usize;
        let rows: Vec<Row> = (0..floors).map(|i| Row { y: 3.9 * i as f32 + 0.7, w: 2.0, h: 2.7, every: 2.4, kind: glazed(glass, 1, 1) }).collect();
        h.body(&Body::new(at, size, wall, white, white).top(Top::Flat(0.6), if n % 2 == 0 { *p.modern.green_roof } else { *p.modern.felt }).rows(&rows));
        // Upright fins keep the low sun out.
        for i in 0..floors { for side in 0..4 { h.painted(at, [size[0], size[1]], side, [3.9 * i as f32 + 0.6, 3.9 * i as f32 + 3.5], 1.2, 0.2, &[shade(wall, 1.12), white]); } }
        if n % 2 == 1 { h.panels(at[0], size[2] + 0.1, at[2], [size[0] * 0.7, size[1] * 0.7]); }
    }
    let sides = h.by(18, 12, 8);
    let c = [0.0, 0.0, 19.0];
    h.drum(c, 6.6, 6.6, 9.0, sides, glass[0], None);
    if !h.far() { for i in 0..sides { let a = std::f32::consts::TAU * i as f32 / sides as f32; h.bar([a.cos() * 6.8, 0.0, 19.0 + a.sin() * 6.8], [a.cos() * 7.6, 9.0, 19.0 + a.sin() * 7.6], h.by(0.3, 0.4, 0.4), timber); } }
    h.drum([0.0, 9.0, 19.0], 8.2, 8.2, 0.6, sides, white, Some(shade(white, 0.96)));
    h.dome([0.0, 9.6, 19.0], 3.4, 1.4, sides, *p.glass.roof_light);
}

// ---------------------------------------------------------------- the great shops

/// Everything under one roof. By its years a palace of iron and plate glass, a temple, a liner, or a
/// box that keeps the day out.
fn great_shop(h: &mut Hand, decade: u8) {
    match decade { ..193 => palace(h, decade), 193..196 => liner(h), _ => sealed_box(h, decade) }
}

/// Glass along the street with cloth over it to keep the sun off the hats.
fn shop_windows(h: &mut Hand, at: P, [w, d]: [f32; 2], sides: &[usize], frame: Rgba, cloth: Option<Rgba>) {
    let glass = *h.pal.glass.window;
    for side in sides {
        let long = if side % 2 == 0 { w } else { d } - 1.6;
        let (n, step) = share(long, 4.0);
        for i in 0..n {
            let m = -long * 0.5 + step * (i as f32 + 0.5);
            let half = step * 0.5 - 0.25;
            h.plate(at, [w, d], *side, [m - half - 0.1, m + half + 0.1], [0.25, 3.5], 0.06, frame);
            h.plate(at, [w, d], *side, [m - half, m + half], [0.65, 3.35], 0.12, glass);
            if h.near() {
                // What is new this week, on its stand.
                for k in [-0.3f32, 0.3] { let c = h.bright()[(i + *side + usize::from(k > 0.0)) % 4]; h.plate(at, [w, d], *side, [m + k * step - 0.28, m + k * step + 0.28], [0.8, 2.0], 0.15, shade(c, 0.9)); }
            }
            let Some(cloth) = cloth.filter(|_| !h.far()) else { continue };
            let yaw = [0.0, std::f32::consts::FRAC_PI_2, std::f32::consts::PI, -std::f32::consts::FRAC_PI_2][*side];
            let (x, z, out) = match side { 0 => (at[0] + m, at[2] + d * 0.5, 1.4), 1 => (at[0] + w * 0.5, at[2] - m, 1.4), 2 => (at[0] - m, at[2] - d * 0.5, 1.4), _ => (at[0] - w * 0.5, at[2] + m, 1.4) };
            h.within([x, 0.0, z], yaw, |h| h.sheet(&[[-half, 3.6, 0.1], [half, 3.6, 0.1], [half, 2.95, out], [-half, 2.95, out]], cloth, [0.0, 1.0, 0.5]));
        }
    }
}

fn palace(h: &mut Hand, decade: u8) {
    let s = stuff(h, decade, 1.0);
    let p = h.pal;
    let grand = decade >= 189;
    let (w, d) = (36.0, 26.0);
    let floors = if grand { 5 } else { 4 };
    let each = 4.0;
    let t = 4.2 + each * (floors - 1) as f32;
    let rows: Vec<Row> = (1..floors).map(|i| Row { y: 4.2 + each * (i - 1) as f32 + 0.6, w: if grand { 2.6 } else { 2.0 }, h: 2.7, every: 3.6, kind: if i + 1 == floors { paned(3, 3, true) } else { paned(3, 3, false) } }).collect();
    let at = [0.0; 3];
    h.body(&Body::new(at, [w, d, t], s.wall, s.trim, s.frame).top(Top::Flat(1.0), s.felt).rows(&rows));
    let cloth = h.one(&[*p.roofs.awnings[0], *p.roofs.awnings[2], *p.roofs.awnings[3]], 12);
    shop_windows(h, at, [w, d], &[FRONT, RIGHT, LEFT], shade(*p.walls.shop_front, 0.9), Some(cloth));
    h.course(at, [w, d], 3.75, 0.45, 0.2, s.trim);
    h.course(at, [w, d], t - 0.2, 0.7, 0.45, s.trim);
    if grand {
        // Columns through three floors.
        let (n, step) = share(w - 8.0, 3.6);
        for i in 0..=n { let x = -(w - 8.0) * 0.5 + step * i as f32; h.drum([x, 4.3, d * 0.5 + 0.35], 0.42, 0.38, t - 5.0, h.by(8, 6, 4), s.trim, None); }
        let (n, step) = share(d - 8.0, 3.6);
        for i in 0..=n { let z = -(d - 8.0) * 0.5 + step * i as f32; h.drum([w * 0.5 + 0.35, 4.3, z], 0.42, 0.38, t - 5.0, h.by(8, 6, 4), s.trim, None); }
    }
    // The corner is round and has the dome, because two streets meet there.
    let sides = h.by(14, 10, 8);
    let (cx, cz, r) = (w * 0.5 - 2.6, d * 0.5 - 2.6, 4.4);
    h.drum([cx, 0.0, cz], r, r, t + 1.4, sides, s.wall, None);
    if !h.far() {
        for i in 0..sides {
            let a = std::f32::consts::TAU * i as f32 / sides as f32;
            let (c, q) = (a.cos(), a.sin());
            if c < -0.2 || q < -0.2 { continue; }
            let k = r * (std::f32::consts::PI / sides as f32).cos() + 0.06;
            let half = r * (std::f32::consts::PI / sides as f32).sin() * 0.62;
            for f in 0..floors { let (y0, y1) = if f == 0 { (0.4, 3.4) } else { (4.2 + each * (f - 1) as f32 + 0.6, 4.2 + each * (f - 1) as f32 + 3.3) }; h.face(&[[cx + c * k - q * half, y0, cz + q * k + c * half], [cx + c * k + q * half, y0, cz + q * k - c * half], [cx + c * k + q * half, y1, cz + q * k - c * half], [cx + c * k - q * half, y1, cz + q * k + c * half]], *p.glass.window, [c, 0.0, q]); }
        }
    }
    h.turned([cx, t + 1.4, cz], &[[r + 0.5, 0.0], [r + 0.5, 0.6]], sides, s.trim);
    h.dome([cx, t + 2.0, cz], r + 0.1, r * 1.05, sides, s.copper);
    h.lantern([cx, t + 1.8 + r * 1.05, cz], 0.8, 3.0, h.by(8, 6, 4), s.trim, s.copper, true);
    // Daylight for the hall inside, and flags on a day like any other.
    h.body(&Body { foot: false, ..Body::new([-4.0, t + 0.1, -1.0], [16.0, 9.0, 1.2], s.trim, s.trim, s.frame).top(Top::Pitched(2.4, HIPS), *p.glass.roof_light) });
    for i in 0..3 { let x = -w * 0.5 + 3.0 + 9.4 * i as f32; h.flag([x, t + 0.9, d * 0.5 - 0.6], 4.4, [*p.roofs.awnings[0], *p.roofs.awnings[3], *p.roofs.awnings[2]][i]); }
}

/// Long bands of glass that go round the corner without a post, and a fin with the name on it.
fn liner(h: &mut Hand) {
    let p = h.pal;
    let (w, d, floors, each) = (36.0, 26.0, 5, 3.9);
    let t = 4.2 + each * (floors - 1) as f32;
    let (white, glass) = (*p.modern.portland, *p.glass.window);
    let r = 6.0;
    let n = h.by(8, 5, 3);
    // The plan: a rectangle with one round corner.
    let line = |by: f32| -> Vec<[f32; 2]> {
        let (a, b) = (w * 0.5 + by, d * 0.5 + by);
        let mut v = vec![[-a, b]];
        v.extend((0..=n).map(|i| { let t = std::f32::consts::FRAC_PI_2 * (1.0 - i as f32 / n as f32); [w * 0.5 - r + t.cos() * (r + by), d * 0.5 - r + t.sin() * (r + by)] }));
        v.extend([[a, -b], [-a, -b]]);
        v
    };
    let felt = *p.modern.felt;
    h.plan(&line(0.0), 0.0, t, glass, felt);
    if h.far() { h.plan(&line(0.1), 3.6, 5.2, white, white); h.plan(&line(0.1), t - 1.6, t + 0.4, white, felt); } else {
        for f in 0..floors { let y = if f == 0 { 3.6 } else { 4.2 + each * f as f32 - 1.7 }; h.plan(&line(0.12), y, y + 1.6, white, white); }
        h.plan(&line(0.1), t - 0.1, t + 0.7, white, felt);
        h.plan(&line(1.7), 3.55, 3.85, white, shade(white, 0.96));
    }
    let fin = [-w * 0.5 + 6.0, 0.0, d * 0.5 + 0.2];
    h.block(fin, [4.6, 1.8, t + 8.0], white);
    if !h.far() { h.plate(fin, [4.6, 1.8], FRONT, [-1.0, 1.0], [6.0, t + 7.0], 0.1, *p.modern.panels[0]); for i in 0..h.by(7, 4, 0) { let y = 7.0 + (t - 1.0) * i as f32 / h.by(7.0, 4.0, 1.0); h.plate(fin, [4.6, 1.8], FRONT, [-0.6, 0.6], [y, y + h.by(1.2, 2.0, 1.0)], 0.16, *p.modern.panels[3]); } }
    if h.near() { for i in 0..7 { let x = -w * 0.5 + 10.0 + 3.0 * i as f32; let c = h.bright()[i % 4]; h.plate([0.0; 3], [w, d], FRONT, [x, x + 1.0], [0.6, 1.9], 0.1, c); } }
    h.plant(2.0, t + 0.1, -3.0, [20.0, 14.0], 5, *p.modern.shed_roof);
}

/// Nobody needs a window to buy a coat by lamplight: a wall of cast panels over the doors, and later
/// a skin of pierced metal, which has the colour of bronzed glass and is none: no lamp shines through.
fn sealed_box(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let late = decade >= 200;
    let (w, d, t) = (38.0, 28.0, 17.0);
    let base = if late { let c = *p.modern.bronze_glass; [c[0], c[1], c[2], marks::METAL] } else { *p.modern.concrete };
    let at = [0.0; 3];
    h.body(&Body { foot: false, ..Body::new([0.0, 4.4, 0.0], [w, d, t - 4.4], base, base, *p.modern.mullion).top(Top::Flat(0.8), *p.modern.felt) });
    h.body(&Body::new(at, [w - 1.6, d - 1.6, 4.4], *p.modern.mullion, base, *p.modern.mullion));
    shop_windows(h, at, [w - 1.6, d - 1.6], &[FRONT, RIGHT, LEFT], *p.modern.mullion, None);
    let c = h.bright();
    for side in 0..4 {
        let rows = h.by(5, 3, 0);
        for i in 0..rows {
            let (y0, y1) = (4.7 + (t - 5.0) * i as f32 / rows as f32, 4.7 + (t - 5.0) * (i as f32 + 0.86) / rows as f32);
            let cols: Vec<Rgba> = if late { vec![shade(base, 1.14), shade(base, 0.9), shade(base, 1.02)] } else { vec![shade(base, 1.12), shade(base, 0.94)] };
            h.painted(at, [w, d], side, [y0, y1], if late { 1.5 } else { 2.6 }, if late { 1.2 } else { 2.1 }, &cols);
        }
    }
    // The name, larger than anything on the street.
    let own = c[usize::from(h.turn) % 4];
    h.block([-w * 0.24, 10.6, d * 0.5 + 0.5], [11.0, 0.9, 3.4], own);
    if h.near() { for i in 0..6 { let x = -w * 0.24 - 4.2 + 1.7 * i as f32; h.face(&[[x - 0.5, 11.4, d * 0.5 + 1.0], [x + 0.5, 11.4, d * 0.5 + 1.0], [x + 0.5, 13.2, d * 0.5 + 1.0], [x - 0.5, 13.2, d * 0.5 + 1.0]], *p.walls.window_frame, [0.0, 0.0, 1.0]); } }
    h.block([6.0, 4.0, d * 0.5 + 1.6], [12.0, 3.6, 0.4], if late { *p.modern.cladding_white } else { own });
    if late { h.body(&Body::new([w * 0.5 - 6.0, 0.0, d * 0.5 + 0.4], [9.0, 2.6, t + 1.6], *p.modern.cladding_white, *p.modern.cladding_white, *p.modern.cladding_white).top(Top::Flat(0.4), *p.modern.felt).holes(&[hole(FRONT, 0.0, 0.2, 8.0, t, glazed(*p.modern.sky_glass, 4, 5))])); }
    h.plant(0.0, t + 0.1, -2.0, [28.0, 18.0], 7, *p.modern.shed_roof);
    if late { h.panels(-6.0, t + 0.1, -8.0, [20.0, 7.0]); }
}

/// Four decks of cars over one another with a ramp at the end.
fn decks(h: &mut Hand) {
    let p = h.pal;
    let (w, d, each, n) = (50.0, 32.0, 2.9, 4);
    let conc = h.one(&[*p.modern.concrete, shade(*p.modern.concrete, 0.94), *p.modern.spandrel], 13);
    let (floor, line, dark) = (*p.ground.tarmac_worn, *p.ground.road_line, *p.modern.mullion);
    let hue = h.bright()[usize::from(h.turn) % 4];
    for f in 0..=n {
        let y = each * f as f32;
        h.capped([0.0, y - 0.3, 0.0], [w, d, 0.34], conc, floor);
        // What one sees of a deck from outside: its rail, and the dark behind it.
        for side in 0..4 { let l = if side % 2 == 0 { w } else { d }; h.plate([0.0, y, 0.0], [w, d], side, [-l * 0.5, l * 0.5], [-0.35, 1.0], 0.05, conc); if f > 0 && !h.far() { let back = [w - 0.5, d - 0.5]; let l = l - 0.5; h.plate([0.0, y - each, 0.0], back, side, [-l * 0.5, l * 0.5], [1.0, each - 0.3], -0.8, shade(dark, 0.7)); } }
        for side in 0..4 { let (sx, sz) = [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)][side]; if f == n { let (lw, ld) = if side % 2 == 0 { (w, 0.3) } else { (0.3, d) }; h.block([sx * (w - 0.3) * 0.5, y, sz * (d - 0.3) * 0.5], [lw, ld, 1.0], conc); } }
    }
    if !h.far() {
        let (m, step) = share(w - 1.0, 7.0);
        for i in 0..=m { for z in [-1.0f32, 1.0] { h.block([-(w - 1.0) * 0.5 + step * i as f32, 0.0, z * (d * 0.5 + 0.05)], [0.55, 0.5, each * n as f32], shade(conc, 1.06)); } }
    }
    // The stair in its own colour, and the ramp.
    h.block([-w * 0.5 - 1.8, 0.0, d * 0.5 - 4.0], [4.4, 6.0, each * n as f32 + 3.6], hue);
    h.plate([-w * 0.5 - 1.8, 0.0, d * 0.5 - 4.0], [4.4, 6.0], FRONT, [-0.8, 0.8], [2.8, each * n as f32 + 2.6], 0.06, *p.modern.curtain_glass);
    if !h.far() { let (s, y) = (1.5, each * n as f32 + 2.0); let at = [-w * 0.5 - 1.8, y, d * 0.5 - 0.94]; h.face(&[[at[0] - s * 0.4, y - 1.2, at[2] + 0.05], [at[0] - s * 0.12, y - 1.2, at[2] + 0.05], [at[0] - s * 0.12, y + 1.1, at[2] + 0.05], [at[0] - s * 0.4, y + 1.1, at[2] + 0.05]], line, [0.0, 0.0, 1.0]); h.disc([at[0], y + 0.5, at[2] + 0.06], 0.62, 8, [0.0, 0.0, 1.0], line); h.disc([at[0], y + 0.5, at[2] + 0.09], 0.28, 8, [0.0, 0.0, 1.0], hue); }
    let top = each * n as f32 + 0.05;
    let r = 5.6;
    let sides = h.by(16, 10, 8);
    h.turned([w * 0.5 + r - 0.5, 0.0, -6.0], &[[r, 0.0], [r, top + 0.9]], sides, conc);
    h.disc([w * 0.5 + r - 0.5, top - 0.6, -6.0], r - 0.3, sides, [0.0, 1.0, 0.0], floor);
    // Cars on the roof, in rows with lines between them.
    let bays = ((w - 6.0) / 2.6) as usize;
    for (row, z) in [-12.4f32, -3.2, 3.2, 12.4].into_iter().enumerate() {
        for i in 0..bays {
            let x = -(w - 6.0) * 0.5 + 2.6 * (i as f32 + 0.5);
            if h.near() { h.face(&[[x - 1.34, top + 0.04, z - 2.3], [x - 1.24, top + 0.04, z - 2.3], [x - 1.24, top + 0.04, z + 2.3], [x - 1.34, top + 0.04, z + 2.3]], line, [0.0, 1.0, 0.0]); }
            let n = (row * 40 + i) as i32;
            if h.luck(400 + n) < 0.55 { let c = h.motor(600 + n); h.car([x, top, z], std::f32::consts::FRAC_PI_2 * if row % 2 == 0 { 1.0 } else { -1.0 }, c); }
        }
    }
}

// ---------------------------------------------------------------- in squares and yards

/// Where the market was first held: a cross on steps.
fn cross(h: &mut Hand) {
    let stone = *h.pal.stone.market_cross;
    if h.far() { return h.block([0.0; 3], [0.5, 0.5, 4.1], stone); }
    h.block([0.0; 3], [2.2, 2.2, 0.3], shade(stone, 0.94));
    h.block([0.0, 0.3, 0.0], [1.6, 1.6, 0.27], stone);
    h.block([0.0, 0.57, 0.0], [1.0, 1.0, 0.3], shade(stone, 0.94));
    h.drum([0.0, 0.87, 0.0], 0.24, 0.18, 1.75, 8, stone, None);
    h.block([0.0, 2.56, 0.0], [0.6, 0.6, 0.22], shade(stone, 0.9));
    h.block([0.0, 2.78, 0.0], [0.32, 0.32, 1.32], stone);
    h.block([0.0, 3.2, 0.0], [1.5, 0.3, 0.34], stone);
}

fn bandstand(h: &mut Hand) {
    let p = h.pal;
    let (r, n) = (3.0, 8);
    let (stone, white) = (*p.stone.limestone, *p.walls.window_frame);
    let roof = h.one(&[*p.modern.copper, *p.roofs.awnings[2], *p.slate.house], 1);
    h.drum([0.0; 3], r * 1.06, r * 1.06, 0.8, n, stone, Some(*p.timber.planks));
    let spot = |i: usize, k: f32, y: f32| { let a = std::f32::consts::TAU * (i as f32 + 0.5) / n as f32; [a.cos() * r * k, y, a.sin() * r * k] };
    let t = h.by(0.12, 0.18, 0.24);
    for i in 0..n {
        h.bar(spot(i, 0.94, 0.8), spot(i, 0.94, 3.6), t, white);
        if i != 1 && !h.far() { let (a, b) = (spot(i, 0.94, 0.8), spot(i + 1, 0.94, 0.8)); h.railing(&[a, b], 0.85, 0.5, white); }
        if h.near() { let (a, m) = (spot(i, 0.94, 2.9), spot(i, 0.72, 3.6)); h.bar(a, m, t * 0.7, white); }
    }
    h.turned([0.0, 3.55, 0.0], &[[r * 1.16, 0.0], [r * 1.16, 0.18], [r * 0.7, 0.95], [r * 0.34, 1.7], [r * 0.3, 2.1], [0.0, 2.7]], n, roof);
    if !h.far() { h.bar([0.0, 6.2, 0.0], [0.0, 7.1, 0.0], h.by(0.07, 0.12, 0.2), *p.vehicles.engine_brass); for a in [0.0f32, 1.0, 2.0] { h.block(spot((a * 2.6) as usize, 0.45, 0.8), [0.4, 0.4, 0.8], *p.timber.boards); } }
    for i in 0..h.by(3, 2, 1) { h.block([0.0, 0.0, r * 1.02 + 0.75 - 0.3 * i as f32], [1.6, 0.9, 0.26 * (i + 1) as f32], stone); }
}

fn fountain(h: &mut Hand) {
    let p = h.pal;
    let stone = h.one(&[*p.stone.market_cross, *p.stone.limestone, *p.modern.portland], 1);
    let water = [p.water.river[0], p.water.river[1], p.water.river[2], crate::old::colour::settles::ICE];
    let n = h.by(12, 8, 8);
    h.turned([0.0; 3], &[[3.0, 0.0], [3.0, 0.62], [2.7, 0.62], [2.62, 0.45]], n, stone);
    h.drum([0.0, 0.0, 0.0], 2.66, 2.66, 0.46, n, stone, Some(water));
    h.turned([0.0; 3], &[[0.7, 0.4], [0.42, 0.9], [0.3, 1.6], [0.5, 1.85], [1.35, 2.15], [1.4, 2.32]], h.by(10, 8, 6), stone);
    h.drum([0.0, 1.9, 0.0], 1.28, 1.28, 0.36, h.by(10, 8, 6), stone, Some(water));
    h.turned([0.0; 3], &[[0.26, 2.2], [0.18, 2.9], [0.6, 3.2], [0.62, 3.3], [0.0, 3.45]], h.by(8, 6, 4), stone);
    if h.far() { return; }
    // Water that falls from one bowl into the next.
    let fall = shade([p.smoke.steam[0], p.smoke.steam[1], p.smoke.steam[2], 1.0], 0.98);
    for i in 0..h.by(8, 5, 0) { let a = std::f32::consts::TAU * i as f32 / h.by(8.0, 5.0, 1.0); let (c, s) = (a.cos(), a.sin()); h.bars(&[[c * 1.36, 2.3, s * 1.36], [c * 1.7, 1.9, s * 1.7], [c * 1.85, 0.5, s * 1.85]], h.by(0.07, 0.11, 0.2), fall); }
}

/// A stone and the grass before it. Older ones lean, and later ones are low.
fn grave(h: &mut Hand) {
    let p = h.pal;
    let stone = h.one(&[*p.stone.gravestone, *p.stone.shed, *p.modern.stone_panel, *p.stone.gravestone], 1);
    let grass = *p.ground.churchyard_grass;
    let lean = (h.luck(2) - 0.5) * 0.24;
    let (w, t) = (0.72 + 0.2 * h.luck(3), 0.75 + 0.55 * h.luck(4));
    h.face(&[[-0.5, 0.09, 0.95], [0.5, 0.09, 0.95], [0.5, 0.09, -0.85], [-0.5, 0.09, -0.85]], grass, [0.0, 1.0, 0.0]);
    for (a, b, n) in [([-0.5, 0.95], [0.5, 0.95], [0.0, 0.0, 1.0]), ([0.5, 0.95], [0.5, -0.85], [1.0, 0.0, 0.0]), ([-0.5, 0.95], [-0.5, -0.85], [-1.0, 0.0, 0.0])] { h.face(&[[a[0], 0.0, a[1]], [b[0], 0.0, b[1]], [b[0], 0.09, b[1]], [a[0], 0.09, a[1]]], shade(grass, 0.8), n); }
    h.set([0.0, 0.0, -0.9], 0.0);
    let half = w * 0.5;
    let line: Vec<[f32; 2]> = match h.turn % 4 {
        // A round head, a cross, a plain slab, a pointed head.
        0 => { let mut v = vec![[-half, 0.0], [half, 0.0], [half, t * 0.7]]; let n = h.by(6, 4, 2); v.extend((1..=n).map(|i| { let a = std::f32::consts::PI * i as f32 / n as f32; [half * a.cos(), t * 0.7 + half * 0.8 * a.sin()] })); v }
        2 => vec![[-half, 0.0], [half, 0.0], [half, t * 0.8], [0.0, t * 1.15], [-half, t * 0.8]],
        _ => vec![[-half, 0.0], [half, 0.0], [half, t], [-half, t]],
    };
    if h.turn % 4 == 1 { h.block([lean * 0.4, 0.0, 0.0], [0.2, 0.16, t * 1.35], stone); h.block([lean * 0.4, t * 0.82, 0.0], [0.72, 0.16, 0.2], stone); h.block([0.0, 0.0, 0.0], [0.6, 0.4, 0.18], shade(stone, 0.9)); return; }
    let leaning: Vec<[f32; 2]> = line.iter().map(|q| [q[0] + q[1] * lean * 0.6, q[1]]).collect();
    h.cut(&leaning, -0.09, 0.09, stone, shade(stone, 1.06));
}

// ---------------------------------------------------------------- a playing field

/// Two posts and a bar, as wide and as high as they have been since there were rules. The net came
/// in the last ten years of the century.
fn goal(h: &mut Hand, net: bool) {
    let p = h.pal;
    let white = *p.walls.window_frame;
    let (w, t, d) = (7.32f32, 2.44f32, 1.9f32);
    let thick = h.by(0.13, 0.2, 0.34);
    let half = w * 0.5 + thick * 0.5;
    for s in [-1.0f32, 1.0] { h.bar([s * half, 0.0, 0.0], [s * half, t + thick * 0.5, 0.0], thick, white); }
    h.bar([-half, t + thick * 0.5, 0.0], [half, t + thick * 0.5, 0.0], thick, white);
    if !net || h.far() { return; }
    let (stay, cord) = (h.by(0.07, 0.12, 0.2), shade(white, 0.92));
    for s in [-1.0f32, 1.0] { h.bars(&[[s * half, t, 0.0], [s * half, t, -0.8], [s * half, 0.0, -d]], stay, cord); }
    h.bar([-half, 0.05, -d], [half, 0.05, -d], stay, cord);
    h.bar([-half, t, -0.8], [half, t, -0.8], stay * 0.7, cord);
    if !h.near() { return; }
    // The net itself: as few cords as still make one.
    for i in 1..9 { let x = -half + 2.0 * half * i as f32 / 9.0; h.bars(&[[x, t, 0.0], [x, t, -0.8], [x, 0.0, -d]], 0.035, cord); }
    for k in 1..4 { let u = k as f32 / 4.0; let (y, z) = (t * (1.0 - u), -0.8 - (d - 0.8) * u); h.bars(&[[-half, y, 0.0], [-half, y, z], [half, y, z], [half, y, 0.0]], 0.035, cord); }
}

/// Boards painted white under a low roof, a veranda to look on from, and a clock in the gable.
fn pavilion(h: &mut Hand) {
    let p = h.pal;
    let white = *p.walls.window_frame;
    let green = h.one(&[*p.vehicles.engine, *p.roofs.sheet_iron, h.paint()], 1);
    let roof = h.one(&[*p.roofs.tile_dark, *p.roofs.tile_orange, *p.slate.house], 2);
    let (w, d, t) = (13.0f32, 4.6f32, 3.0f32);
    let floor = 0.55;
    let doors = [hole(FRONT, 0.0, 0.1, 1.9, 2.3, leaves(green, false))];
    h.block([0.0, 0.0, 0.9], [w + 0.8, d + 2.6, floor], *p.brick.shed);
    h.body(&Body { foot: false, ..Body::new([0.0, floor, -0.4], [w, d, t], *p.walls.limewash, white, green).top(Top::Pitched(2.3, HIPS), roof).rows(&[Row { y: 0.8, w: 1.3, h: 1.4, every: 2.3, kind: CASEMENT }]).holes(&doors) });
    // The roof of the veranda, on posts with a rail between them.
    let (z0, z1) = (d * 0.5 - 0.4, d * 0.5 + 1.7);
    h.sheet(&[[-w * 0.5 - 0.4, floor + t - 0.05, z0], [w * 0.5 + 0.4, floor + t - 0.05, z0], [w * 0.5 + 0.4, floor + t - 0.6, z1 + 0.15], [-w * 0.5 - 0.4, floor + t - 0.6, z1 + 0.15]], shade(roof, 1.04), [0.0, 1.0, 0.3]);
    let posts = 6;
    for i in 0..=posts {
        let x = w * (i as f32 / posts as f32 - 0.5);
        h.bar([x, floor, z1], [x, floor + t - 0.62, z1], h.by(0.13, 0.17, 0.26), white);
        if i < posts && i != posts / 2 && !(posts % 2 == 0 && i + 1 == posts / 2 + 1) { h.railing(&[[x, floor, z1], [x + w / posts as f32, floor, z1]], 0.9, 0.55, white); }
    }
    if h.far() { return; }
    h.block([0.0, 0.0, z1 + 0.7], [3.0, 0.8, floor * 0.5], *p.stone.sill);
    // A gable over the door with the clock by which a match ends.
    let y = floor + t;
    h.face(&[[-1.5, y - 0.1, z0 + 0.3], [1.5, y - 0.1, z0 + 0.3], [0.0, y + 1.5, z0 + 0.3]], white, [0.0, 0.0, 1.0]);
    for s in [-1.0f32, 1.0] { h.sheet(&[[s * 1.75, y - 0.2, z0 + 0.5], [0.0, y + 1.62, z0 + 0.5], [0.0, y + 1.62, -0.4], [s * 1.75, y - 0.2, -0.4]], roof, [s, 1.0, 0.0]); }
    h.disc([0.0, y + 0.5, z0 + 0.36], 0.42, h.by(12, 8, 6), [0.0, 0.0, 1.0], *p.smoke.soot);
    h.disc([0.0, y + 0.5, z0 + 0.4], 0.36, h.by(12, 8, 6), [0.0, 0.0, 1.0], white);
    h.flag([w * 0.5 - 0.6, y + 0.9, -0.4], 3.6, *p.vehicles.engine_red);
    if h.near() { for x in [-4.6f32, 4.6] { bench(h, [x, floor, z0 + 0.9]); } }
}
