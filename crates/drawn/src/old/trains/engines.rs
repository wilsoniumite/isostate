//! What pulls a train, by what drives it and when it was built, and the
//! tenders of those that have one.

use glam::Vec3;

use super::rig::{Coat, Nose, Prof, Rig};
use super::{Pattern, Vehicle};
use crate::old::colour::{lerp, pick, shade, Rgba};

/// The colour the line's company paints its engines: the older paints, or the brighter ones of the years after 1945.
pub(crate) fn livery(r: &Rig, v: &Vehicle, bright: bool) -> Rgba {
    let list = if bright { &r.pal.vehicles.liveries_late } else { &r.pal.vehicles.liveries };
    pick(list, v.line.pick(1))
}

pub(crate) fn engine(r: &mut Rig, v: &Vehicle, p: Pattern) {
    match p {
        Pattern::Early => early(r),
        Pattern::American => american(r),
        Pattern::Great => great(r, v),
        Pattern::Diesel => diesel(r, v),
        Pattern::Electric => electric(r, v),
        Pattern::ModernDiesel => modern(r, v, false),
        Pattern::ModernElectric => modern(r, v, true),
        Pattern::Battery => battery(r, v),
    }
}

pub(crate) fn tender(r: &mut Rig, v: &Vehicle, p: Pattern) {
    match p {
        Pattern::Early => early_tender(r),
        Pattern::Great => great_tender(r, v),
        _ => american_tender(r),
    }
}

/// The first engines were painted yellow, as the Rocket was, whoever's they
/// were: it tells them at any distance from the green and blue of the American.
pub(crate) fn first_paint(r: &Rig) -> Rgba {
    *r.pal.vehicles.warning
}

/// An engine of the 1830s: a small boiler lagged in boards, a chimney as tall
/// again as the engine, one great pair of driving wheels, a brass haystack
/// over the fire and an open plate for the men to stand on.
pub(crate) fn early(r: &mut Rig) {
    let (black, brass, red) = (*r.pal.vehicles.engine_black, *r.pal.vehicles.engine_brass, *r.pal.vehicles.engine_red);
    let paint = first_paint(r);
    let (boards, seg) = (*r.pal.timber.boards, r.by(12, 8, 6));
    r.slab((-0.0225, 0.0225), (0.0078, 0.0102), 0.0066, paint, shade(black, 1.2));
    if r.far() {
        r.slab((-0.014, 0.016), (0.0, 0.0078), 0.0066, red, red);
    }
    r.axle(-0.004, 0.0092, 0.0088, red, Some(black));
    r.axle(0.0145, 0.0052, 0.0088, red, Some(black));
    r.axle(-0.0175, 0.0044, 0.0088, red, Some(black));
    // the boiler in its boards, the smokebox, and the chimney with its crown
    r.barrel((-0.009, 0.0125), 0.0182, 0.0064, seg, boards, (None, None));
    r.barrel((0.0125, 0.0205), 0.0182, 0.007, seg, black, (Some(black), Some(shade(black, 1.25))));
    let s = r.by(10, 7, 5);
    r.stack(0.0165, 0.0235, 0.0, (0.0029, 0.0026), 0.0235, s, black, None);
    let crown = if r.far() { black } else { brass };
    r.stack(0.0165, 0.0462, 0.0, (0.0027, 0.005), 0.004, s, crown, Some(*r.pal.smoke.soot));
    // the firebox and its haystack
    r.slab((-0.0172, -0.009), (0.0102, 0.0232), 0.0066, paint, paint);
    if !r.far() {
        let s = r.by(10, 7, 0);
        r.stack(-0.0131, 0.0232, 0.0, (0.0056, 0.0046), 0.004, s, brass, None);
        r.ball(-0.0131, 0.0272, 0.0, 0.0046, 0.0036, s, brass);
        r.stack(0.0035, 0.0236, 0.0, (0.0026, 0.0022), 0.0052, r.by(8, 6, 0), brass, Some(brass));
    }
    if r.near() {
        for x in [-0.0052, 0.0022, 0.0096] {
            r.barrel((x, x + 0.0009), 0.0182, 0.0067, 12, brass, (None, None));
        }
        r.barrel((0.0205, 0.0212), 0.0182, 0.0042, 10, shade(black, 1.6), (None, Some(shade(black, 1.4))));
        // the cylinders low at the front, their rods back to the great wheels, and the rails round the plate
        let bare = shade(*r.pal.vehicles.engine_jacket, 1.3);
        for z in [0.0096, -0.0096] {
            r.cone((0.0082, 0.0162), 0.0122, z, (0.0026, 0.0026), 9, black, (Some(black), Some(brass)));
            r.beam((0.009, 0.0118, z), (-0.0025, 0.0072, z), 0.0011, bare);
        }
        for z in [0.0062, -0.0062] {
            r.beam((-0.0222, 0.0102, z), (-0.0222, 0.0188, z), 0.0008, brass);
            r.beam((-0.0222, 0.0188, z), (-0.0168, 0.0188, z), 0.0008, brass);
        }
    }
    r.slab((0.0212, 0.0228), (0.005, 0.0104), 0.0088, red, red);
    r.buffers(0.0228, true);
    let steam = *r.pal.smoke.steam;
    r.trail(0.0165, 0.05, 5, 0.85, steam);
}

/// Its tender: a cart of coke with a water butt on it.
pub(crate) fn early_tender(r: &mut Rig) {
    let (black, coal, red) = (*r.pal.vehicles.engine_black, *r.pal.vehicles.coal, *r.pal.vehicles.engine_red);
    let paint = first_paint(r);
    r.under(0.0105);
    for x in [-0.0062, 0.0062] {
        r.axle(x, 0.0044, 0.0082, red, Some(black));
    }
    r.slab((-0.0112, 0.0112), (0.0074, 0.0168), 0.0084, paint, coal);
    r.heap((0.0005, 0.0106), 0.0168, 0.0076, 0.003, coal, 0.3);
    if !r.far() {
        // the butt lies across the back
        let boards = *r.pal.timber.boards;
        r.barrel((-0.0106, 0.0), 0.0205, 0.0052, r.by(10, 7, 0), boards, (Some(shade(boards, 0.8)), Some(shade(boards, 0.8))));
        if r.near() {
            for x in [-0.009, -0.0026] {
                r.barrel((x, x + 0.0009), 0.0205, 0.0055, 10, black, (None, None));
            }
        }
    }
    r.buffers(-0.0112, false);
}

/// The American type of the 1860s, as the game has drawn every engine since
/// Lexi asked for it (the viewer's `stock.rs`, `engine`): the same measures
/// and colours, brought here so that it has its levels.
pub(crate) fn american(r: &mut Rig) {
    let p = &r.pal.vehicles;
    let (jacket, black, brass, red, cab, glass) = (*p.engine_jacket, *p.engine_black, *p.engine_brass, *p.engine_red, *p.engine, *p.window);
    let seg = r.by(12, 8, 6);
    let bare = shade(jacket, 1.3);
    r.slab((-0.031, 0.031), (0.0085, 0.0103), 0.0085, black, shade(black, 1.2));
    if r.far() {
        r.slab((-0.028, 0.03), (0.0, 0.0085), 0.007, red, red);
    }
    for x in [-0.021, -0.005] {
        r.axle(x, 0.0074, 0.0083, red, Some(black));
    }
    for x in [0.017, 0.026] {
        r.axle(x, 0.0042, 0.0074, red, None);
    }
    if r.near() {
        for z in [0.0088, -0.0088] {
            r.beam((-0.021, 0.0062, z), (-0.005, 0.0062, z), 0.0011, bare);
            r.beam((-0.005, 0.0074, z), (0.017, 0.0098, z), 0.0011, bare);
        }
    }
    if !r.far() {
        for z in [0.0083, -0.0083] {
            r.cone((0.017, 0.026), 0.0098, z, (0.003, 0.003), r.by(8, 6, 0), jacket, (None, Some(black)));
        }
    }
    r.barrel((-0.016, 0.0225), 0.0185, 0.0068, seg, jacket, (None, None));
    r.barrel((0.0225, 0.0335), 0.0185, 0.0074, seg, black, (Some(black), Some(shade(black, 1.15))));
    if r.near() {
        for x in [-0.004, 0.009] {
            r.barrel((x, x + 0.0009), 0.0185, 0.007, 12, brass, (None, None));
        }
        r.barrel((0.0335, 0.0342), 0.0185, 0.0045, 12, shade(black, 1.4), (None, Some(shade(black, 1.2))));
    }
    // the balloon stack
    let s = r.by(10, 7, 5);
    r.stack(0.028, 0.0245, 0.0, (0.0019, 0.0021), 0.0055, s, black, None);
    r.stack(0.028, 0.03, 0.0, (0.0021, 0.0078), 0.0068, s, black, None);
    r.stack(0.028, 0.0368, 0.0, (0.0078, 0.0056), 0.0022, s, shade(black, 1.25), Some(shade(black, 0.6)));
    if !r.far() {
        let s = r.by(8, 6, 0);
        r.block((0.0294, 0.0356), (0.0252, 0.0314), (-0.0029, 0.0029), black, brass);
        r.stack(0.006, 0.0238, 0.0, (0.0038, 0.0033), 0.0058, s, brass, Some(brass));
        r.stack(-0.009, 0.0238, 0.0, (0.0031, 0.0027), 0.0042, s, brass, Some(brass));
    }
    if r.near() {
        r.ball(0.006, 0.0296, 0.0, 0.0033, 0.0022, 8, brass);
        r.ball(-0.009, 0.028, 0.0, 0.0027, 0.0018, 8, brass);
        let lit = *r.pal.vehicles.window_lit;
        let c = |y: f32, z: f32| Vec3::new(0.0359, y, z);
        r.quad([c(0.0262, -0.0019), c(0.0262, 0.0019), c(0.0302, 0.0019), c(0.0302, -0.0019)], lit, Vec3::X);
        r.beam((0.0165, 0.0248, 0.0), (0.0165, 0.0272, 0.0), 0.0008, black);
        r.ball(0.0165, 0.0278, 0.0, 0.0019, 0.0021, 6, brass);
    }
    // the cab
    r.slab((-0.031, -0.016), (0.0103, 0.0328), 0.0095, cab, cab);
    r.slab((-0.0325, -0.0145), (0.0328, 0.0344), 0.01125, black, shade(black, 1.3));
    if !r.far() {
        r.sides(0.0095, (-0.0285, -0.0185), (0.022, 0.0295), glass);
        if r.near() {
            r.sides(0.0095, (-0.031, -0.016), (0.0195, 0.0203), brass);
        }
    }
    // the buffer beam and the cowcatcher
    r.slab((0.0334, 0.0356), (0.003, 0.0082), 0.00875, red, red);
    if !r.far() {
        let tip = Vec3::new(0.044, 0.0004, 0.0);
        let c = |y: f32, z: f32| Vec3::new(0.0356, y, z);
        r.tri([c(0.0072, -0.0087), c(0.0072, 0.0087), tip], red, Vec3::new(1.0, 1.0, 0.0));
        r.tri([c(0.0072, -0.0087), tip, c(0.0003, -0.0087)], shade(red, 0.9), Vec3::new(0.5, 0.2, -1.0));
        r.tri([c(0.0072, 0.0087), c(0.0003, 0.0087), tip], shade(red, 0.95), Vec3::new(0.5, 0.2, 1.0));
    }
    let steam = *r.pal.smoke.steam;
    r.trail(0.028, 0.0392, 5, 1.0, steam);
}

pub(crate) fn american_tender(r: &mut Rig) {
    let p = &r.pal.vehicles;
    let (black, brass, body, coal) = (*p.engine_black, *p.engine_brass, *p.engine, *p.coal);
    r.under(0.016);
    r.bogie(0.011, 0.0034);
    r.bogie(-0.011, 0.0034);
    if !r.far() {
        r.slab((-0.0175, 0.0175), (0.0072, 0.009), 0.00875, black, black);
    }
    r.slab((-0.017, 0.017), (0.009, 0.0205), 0.0095, body, shade(body, 0.8));
    if r.near() {
        r.sides(0.0095, (-0.016, 0.016), (0.0178, 0.0186), brass);
        r.block((-0.0121, -0.0079), (0.0205, 0.0217), (-0.0021, 0.0021), black, shade(black, 1.3));
    }
    r.heap((-0.004, 0.0165), 0.0205, 0.0086, 0.0044, coal, 0.7);
}

/// A great engine of the 1930s: a long fat boiler set high, a chimney with
/// hardly room to stand, plates beside the smokebox to lift the smoke, six
/// coupled wheels and a wide cab.
pub(crate) fn great(r: &mut Rig, v: &Vehicle) {
    let p = &r.pal.vehicles;
    let (black, red, glass, brass, lit) = (*p.engine_black, *p.engine_red, *p.window, *p.engine_brass, *p.window_lit);
    let bare = shade(*p.engine_jacket, 1.45);
    let paint = livery(r, v, false);
    let seg = r.by(14, 9, 6);
    if r.far() {
        r.slab((-0.028, 0.038), (0.0, 0.0132), 0.0072, black, black);
    }
    // the running plate along the engine over its wheels
    let edge = if r.far() { paint } else { red };
    r.slab((-0.033, 0.0405), (0.0148, 0.0164), 0.0098, edge, shade(black, 1.3));
    for x in [-0.0135, 0.0015, 0.0165] {
        r.axle(x, 0.0073, 0.0084, red, Some(black));
    }
    for x in [0.0275, 0.0355] {
        r.axle(x, 0.0038, 0.0076, red, None);
    }
    r.axle(-0.0262, 0.0044, 0.0076, red, None);
    if !r.far() {
        let bar = r.by(0.0013, 0.0017, 0.0);
        for z in [0.0094, -0.0094] {
            r.beam((-0.0135, 0.0056, z), (0.0165, 0.0056, z), bar, bare);
            r.cone((0.0265, 0.0365), 0.0112, z * 0.98, (0.0031, 0.0031), r.by(9, 6, 0), black, (Some(black), Some(shade(black, 1.4))));
            if r.near() {
                r.beam((0.0015, 0.0066, z * 1.07), (0.027, 0.0112, z * 1.07), 0.0012, bare);
            }
        }
    }
    // the firebox, the boiler coming a little finer to the front, and the smokebox
    r.cone((-0.019, 0.006), 0.0246, 0.0, (0.0096, 0.0094), seg, paint, (None, None));
    r.cone((0.006, 0.0295), 0.0246, 0.0, (0.0094, 0.0084), seg, paint, (None, None));
    r.barrel((0.0295, 0.0405), 0.0246, 0.0087, seg, black, (Some(black), Some(shade(black, 1.2))));
    r.stack(0.0345, 0.0322, 0.0, (0.0036, 0.0043), 0.0066, r.by(10, 7, 5), black, Some(*r.pal.smoke.soot));
    if !r.far() {
        let s = r.by(10, 7, 0);
        r.stack(0.013, 0.0326, 0.0, (0.0042, 0.0036), 0.0032, s, paint, Some(paint));
        r.stack(-0.003, 0.0332, 0.0, (0.0036, 0.0031), 0.0028, s, paint, Some(paint));
        // the smoke lifters
        for z in [0.0104, -0.0104] {
            r.block((0.0285, 0.0412), (0.0176, 0.031), (z - 0.0008, z + 0.0008), paint, shade(paint, 0.8));
        }
    }
    if r.near() {
        for (x, k) in [(-0.0115, 0.0098), (-0.002, 0.0098), (0.006, 0.0097), (0.0215, 0.0091)] {
            r.barrel((x, x + 0.0009), 0.0246, k, 14, brass, (None, None));
        }
        r.ball(0.013, 0.0358, 0.0, 0.0036, 0.0018, 10, paint);
        r.barrel((0.0405, 0.0412), 0.0246, 0.0058, 12, shade(black, 1.5), (None, Some(shade(black, 1.3))));
        r.barrel((0.0412, 0.0422), 0.0246, 0.0013, 6, bare, (None, Some(bare)));
        for z in [0.0056, -0.0056] {
            r.cone((0.0398, 0.0414), 0.0178, z, (0.0014, 0.0014), 7, black, (None, Some(lit)));
        }
    }
    // the cab, and its round roof
    r.slab((-0.0335, -0.019), (0.0164, 0.0298), 0.0099, paint, paint);
    let cab = Prof { y0: 0.0286, belt: 0.0303, eave: 0.0322, top: 0.0364, hw: 0.0101 };
    let roof = shade(black, 1.3);
    r.shell((-0.0352, -0.0178), &cab, (Nose::FLAT, Nose::FLAT), &Coat { lower: paint, upper: paint, roof, face: (paint, paint) });
    if !r.far() {
        r.sides(0.0099, (-0.0312, -0.0214), (0.0232, 0.0284), glass);
        for s in [1.0f32, -1.0] {
            let c = |y: f32, z: f32| Vec3::new(-0.0174, y, z * s);
            r.quad([c(0.0272, 0.0052), c(0.0272, 0.0088), c(0.0318, 0.0088), c(0.0318, 0.0052)], glass, Vec3::X);
        }
        if r.near() {
            r.sides(0.0102, (-0.0266, -0.0259), (0.0232, 0.0284), paint);
            r.sides(0.0099, (-0.0332, -0.0192), (0.0194, 0.0202), brass);
        }
    }
    r.slab((0.0405, 0.0424), (0.0056, 0.0148), 0.0094, red, red);
    r.buffers(0.0424, true);
    let steam = *r.pal.smoke.steam;
    r.trail(0.0345, 0.0392, 6, 1.35, steam);
}

pub(crate) fn great_tender(r: &mut Rig, v: &Vehicle) {
    let p = &r.pal.vehicles;
    let (black, brass, coal) = (*p.engine_black, *p.engine_brass, *p.coal);
    let paint = livery(r, v, false);
    r.under(0.0185);
    r.bogie(0.0115, 0.0042);
    r.bogie(-0.0115, 0.0042);
    if !r.far() {
        r.slab((-0.0195, 0.0195), (0.0072, 0.0092), 0.0092, black, black);
    }
    r.slab((-0.019, 0.019), (0.0092, 0.0225), 0.0099, paint, shade(black, 1.2));
    // the coal space, a little in from the sides, and the coal over it
    r.slab((-0.004, 0.0186), (0.0225, 0.0262), 0.0084, paint, coal);
    r.heap((-0.0036, 0.0182), 0.0262, 0.0078, 0.0036, coal, 0.2);
    if r.near() {
        r.sides(0.0099, (-0.0182, 0.0182), (0.0112, 0.0119), brass);
        r.sides(0.0099, (-0.0182, 0.0182), (0.0203, 0.021), brass);
        r.stack(-0.0125, 0.0225, 0.0, (0.0026, 0.0026), 0.0014, 8, black, Some(shade(black, 1.4)));
    }
    r.buffers(-0.0195, false);
}

/// A diesel of about 1955: a long box with a blunt round nose and the cab
/// perched behind it, a pale band along it, grilles and fans where a boiler
/// would have been.
pub(crate) fn diesel(r: &mut Rig, v: &Vehicle) {
    let p = &r.pal.vehicles;
    let (black, glass, pale, lit, roof) = (*p.engine_black, *p.window, *p.livery_pale, *p.window_lit, *p.carriage_roof);
    let paint = livery(r, v, true);
    // (its roof wears its paint, darker: from above a black one would lose it among its wagons)
    let roof = lerp(shade(paint, 0.72), roof, 0.15);
    r.under(0.034);
    for x in [0.0212, -0.0212] {
        r.bogie(x, 0.0056);
    }
    if !r.far() {
        r.slab((-0.0095, 0.0095), (0.0024, 0.0078), 0.0074, shade(black, 1.2), black);
    }
    let body = Prof { y0: 0.0074, belt: 0.0156, eave: 0.0262, top: 0.0302, hw: 0.0099 };
    let coat = Coat { lower: paint, upper: paint, roof, face: (paint, paint) };
    let screen = Nose { len: 0.0085, up: 0.4, down: 0.0, narrow: 0.97, drop: 0.0008 };
    r.shell((-0.036, 0.0225), &body, (Nose::FLAT, screen), &coat);
    // the nose, low and round before the cab's windows
    let nose = Prof { y0: 0.0074, belt: 0.0126, eave: 0.0184, top: 0.0212, hw: 0.0094 };
    let round = Nose { len: 0.0088, up: 0.38, down: 0.16, narrow: 0.62, drop: 0.0022 };
    r.shell((0.0165, 0.0362), &nose, (Nose::FLAT, round), &Coat { roof: paint, face: (pale, paint), ..coat });
    if r.far() {
        return;
    }
    r.on_face(0.0225, true, &body, &screen, (-0.008, 0.008), (0.0215, 0.0254), glass);
    r.sides(0.0099, (-0.036, 0.0162), (0.0132, 0.0156), pale);
    r.sides(0.0099, (0.0092, 0.0152), (0.0194, 0.0246), glass);
    if r.near() {
        r.on_face(0.0227, true, &body, &screen, (-0.0006, 0.0006), (0.0213, 0.0256), paint);
        r.sides(0.0099, (-0.036, 0.0162), (0.0118, 0.0124), pale);
        // the grilles along the engine room, portholes under them, and a door
        for i in 0..5 {
            let x = -0.0325 + i as f32 * 0.0074;
            r.sides(0.0099, (x, x + 0.0058), (0.0208, 0.0248), shade(black, 1.5));
            r.sides(0.0099, (x + 0.0017, x + 0.0041), (0.0168, 0.0192), glass);
        }
        r.sides(0.0099, (0.0055, 0.0082), (0.0162, 0.0244), shade(paint, 0.8));
        for x in [-0.029, -0.021, -0.013] {
            r.stack(x, 0.0296, 0.0, (0.0034, 0.0034), 0.0018, 10, shade(roof, 1.3), Some(black));
        }
        r.block((-0.0045, 0.0005), (0.0296, 0.0322), (-0.0014, 0.0014), black, *r.pal.smoke.soot);
        r.cone((0.0315, 0.0366), 0.0156, 0.0, (0.0021, 0.0019), 9, shade(black, 1.4), (None, Some(lit)));
    } else {
        r.sides(0.0099, (-0.0325, 0.003), (0.0195, 0.0238), shade(black, 1.5));
        r.slab((-0.031, -0.0105), (0.0296, 0.0318), 0.0036, shade(roof, 1.3), black);
    }
    r.buffers(-0.036, false);
}

/// The arm an electric reaches the wire with. Raised it stands well over the
/// roof, a little too tall, since from the distance the game is played at it is
/// what says the engine is an electric; folded it lies along the roof.
pub(crate) fn pantograph(r: &mut Rig, x: f32, roof: f32, up: bool) {
    if r.far() {
        return;
    }
    let red = *r.pal.vehicles.engine_red;
    let steel = shade(*r.pal.vehicles.engine_black, 1.5);
    let t = r.by(0.0009, 0.0018, 0.0);
    let base = roof + 0.0022;
    if r.near() {
        for (dx, z) in [(-0.0035, 0.0032), (-0.0035, -0.0032), (0.0035, 0.0032), (0.0035, -0.0032)] {
            r.stack(x + dx, roof - 0.0012, z, (0.0009, 0.0009), 0.0032, 6, red, None);
        }
    }
    r.slab((x - 0.0042, x + 0.0042), (base - 0.0004, base + 0.0012), 0.0042, steel, steel);
    let (knee, head) = if up { ((x - 0.0065, base + 0.0062), (x + 0.0008, base + 0.0122)) } else { ((x - 0.007, base + 0.0016), (x + 0.0005, base + 0.0026)) };
    r.beam((x + 0.0034, base, 0.0), (knee.0, knee.1, 0.0), t * 1.25, steel);
    r.beam((knee.0, knee.1, 0.0), (head.0, head.1, 0.0), t, steel);
    for dx in r.by(vec![-0.0012, 0.0012], vec![0.0], vec![]) {
        r.beam((head.0 + dx, head.1, -0.0072), (head.0 + dx, head.1, 0.0072), t, shade(steel, 1.2));
    }
}

/// An electric of about 1965: a plain box alike at both ends, its faces leaning
/// back over the windows, a pale roof set about with insulators, and its arms.
pub(crate) fn electric(r: &mut Rig, v: &Vehicle) {
    let p = &r.pal.vehicles;
    let (black, glass, pale, warn, lit, red) = (*p.engine_black, *p.window, *p.livery_pale, *p.warning, *p.window_lit, *p.engine_red);
    let roof = *r.pal.modern.shed_roof;
    let paint = livery(r, v, true);
    r.under(0.033);
    for x in [0.0212, -0.0212] {
        r.bogie(x, 0.0052);
    }
    if !r.far() {
        r.slab((-0.01, 0.01), (0.003, 0.0078), 0.0074, shade(black, 1.2), black);
    }
    let body = Prof { y0: 0.0074, belt: 0.0166, eave: 0.0256, top: 0.0288, hw: 0.0099 };
    let end = Nose { len: 0.0076, up: 0.42, down: 0.0, narrow: 0.9, drop: 0.0006 };
    r.shell((-0.0365, 0.0365), &body, (end, end), &Coat { lower: paint, upper: paint, roof, face: (warn, paint) });
    pantograph(r, 0.0175, 0.0288, true);
    pantograph(r, -0.0175, 0.0288, false);
    if r.far() {
        return;
    }
    r.sides(0.0099, (-0.0305, 0.0305), (0.0094, 0.0114), pale);
    for f in [true, false] {
        let x = if f { 0.0365 } else { -0.0365 };
        if r.near() {
            for z in [(0.0006, 0.0076), (-0.0076, -0.0006)] {
                r.on_face(x, f, &body, &end, z, (0.0178, 0.0236), glass);
            }
            for z in [(0.0048, 0.0068), (-0.0068, -0.0048)] {
                r.on_face(x, f, &body, &end, z, (0.0098, 0.0114), lit);
            }
        } else {
            r.on_face(x, f, &body, &end, (-0.0076, 0.0076), (0.0178, 0.0236), glass);
        }
    }
    // the cabs' side windows, and the louvres between
    for x in [(0.0242, 0.0292), (-0.0292, -0.0242)] {
        r.sides(0.0099, x, (0.0184, 0.0236), glass);
    }
    if r.near() {
        for i in 0..6 {
            let x = -0.0195 + i as f32 * 0.0066;
            r.sides(0.0099, (x, x + 0.005), (0.0194, 0.0236), if i % 2 == 0 { shade(paint, 0.62) } else { glass });
        }
        r.beam((-0.009, 0.0318, 0.0), (0.009, 0.0318, 0.0), 0.0009, black);
        for x in [-0.0085, 0.0, 0.0085] {
            r.stack(x, 0.0284, 0.0, (0.0011, 0.0008), 0.0034, 6, red, None);
        }
    } else {
        r.sides(0.0099, (-0.0195, 0.0195), (0.0194, 0.0236), shade(paint, 0.62));
    }
    r.buffers(0.0365, true);
    r.buffers(-0.0365, false);
}

/// An engine of about 2010: a wedge at each end under a wide dark screen,
/// skirted low. An electric is white all over, its roof too, with the company's
/// colour thrown across it aslant, and has its arm; a diesel is all in that
/// colour under a dark roof, its ends yellow, and has its fans and its exhaust.
pub(crate) fn modern(r: &mut Rig, v: &Vehicle, electric: bool) {
    let p = &r.pal.vehicles;
    let (black, glass, lit) = (*p.engine_black, *p.window, *p.window_lit);
    let (white, dark) = (*r.pal.modern.cladding_white, shade(*r.pal.modern.felt, 0.7));
    let paint = livery(r, v, true);
    let (side, slash, roof, face) = if electric { (white, paint, shade(white, 0.95), paint) } else { (paint, white, dark, *p.warning) };
    r.under(0.034);
    for x in [0.0215, -0.0215] {
        r.bogie(x, 0.005);
    }
    if !r.far() {
        r.slab((-0.0115, 0.0115), (0.0024, 0.0064), 0.0084, shade(black, 1.3), black);
    }
    let body = Prof { y0: 0.006, belt: 0.0146, eave: 0.0272, top: 0.0302, hw: 0.01 };
    let end = Nose { len: 0.0105, up: 0.52, down: 0.2, narrow: 0.84, drop: 0.0022 };
    r.shell((-0.038, 0.038), &body, (end, end), &Coat { lower: side, upper: side, roof, face: (face, face) });
    if r.far() {
        if electric {
            r.sides(0.01, (-0.012, 0.012), (0.0062, 0.027), slash);
        }
        return;
    }
    if electric {
        pantograph(r, 0.013, 0.0302, true);
        pantograph(r, -0.015, 0.0302, false);
    } else {
        // the radiators' fans and the exhaust
        r.slab((-0.021, -0.004), (0.0296, 0.0324), 0.0056, shade(roof, 0.8), black);
        r.slab((0.005, 0.0105), (0.0296, 0.0332), 0.0026, black, *r.pal.smoke.soot);
    }
    // (a diesel's slash is a thin one, seen only from close by)
    if electric {
        r.slant(0.01, (-0.0195, 0.0055), (0.0062, 0.027), 0.0105, slash);
    } else if r.near() {
        r.slant(0.01, (-0.0195, -0.0165), (0.0062, 0.0215), 0.0075, slash);
    }
    for f in [true, false] {
        let x = if f { 0.038 } else { -0.038 };
        r.on_face(x, f, &body, &end, (-0.0074, 0.0074), (0.0166, 0.0238), glass);
        if r.near() {
            for z in [(0.0042, 0.0072), (-0.0072, -0.0042)] {
                r.on_face(x, f, &body, &end, z, (0.0126, 0.014), lit);
            }
        }
    }
    for x in [(0.0216, 0.0262), (-0.0262, -0.0216)] {
        r.sides(0.01, x, (0.0178, 0.0238), glass);
    }
    if r.near() {
        for i in 0..4 {
            let x = -0.0128 + i as f32 * 0.0066;
            r.sides(0.0104, (x, x + 0.0052), (0.0226, 0.0258), shade(black, 1.6));
        }
        r.sides(0.0103, (-0.0272, 0.0272), (0.0062, 0.0072), shade(black, 1.4));
    }
    r.buffers(0.0378, true);
    r.buffers(-0.0378, false);
}

/// The engine of the 2040s, as this module judges it: no cab, since nobody
/// drives it, and no arm to a wire, since it carries its current. A low sled
/// alike at both ends, a lit band across each where the windows would be, and
/// on its back the battery in blocks with air between them.
pub(crate) fn battery(r: &mut Rig, v: &Vehicle) {
    let (black, lit) = (*r.pal.vehicles.engine_black, *r.pal.vehicles.window_lit);
    let white = *r.pal.modern.cladding_white;
    let paint = livery(r, v, true);
    r.under(0.03);
    for x in [0.0195, -0.0195] {
        r.bogie(x, 0.0048);
    }
    let sled = Prof { y0: 0.005, belt: 0.0112, eave: 0.0162, top: 0.0186, hw: 0.01 };
    let end = Nose { len: 0.0125, up: 1.15, down: 0.35, narrow: 0.8, drop: 0.0012 };
    r.shell((-0.036, 0.036), &sled, (end, end), &Coat { lower: paint, upper: paint, roof: shade(paint, 0.85), face: (paint, black) });
    // the battery's blocks
    let n = r.by(5, 5, 1);
    let (a, b) = (-0.0205, 0.0205);
    let w = (b - a) / n as f32;
    for i in 0..n {
        let x = (a + w * i as f32 + 0.0009, a + w * (i + 1) as f32 - 0.0009);
        r.slab(x, (0.0172, 0.0268), 0.0088, white, white);
        if r.near() {
            for k in 0..3 {
                let y = 0.0194 + k as f32 * 0.0022;
                r.sides(0.0088, (x.0 + 0.0009, x.1 - 0.0009), (y, y + 0.0009), shade(white, 0.68));
            }
            r.slab((x.0 + 0.0014, x.1 - 0.0014), (0.0268, 0.0276), 0.0058, shade(white, 0.6), shade(white, 0.5));
        }
    }
    if r.far() {
        return;
    }
    r.slab((a, b), (0.017, 0.0246), 0.0072, shade(black, 1.4), black);
    for f in [true, false] {
        r.on_face(if f { 0.036 } else { -0.036 }, f, &sled, &end, (-0.0068, 0.0068), (0.0118, 0.0136), lit);
    }
    r.sides(0.01, (-0.0235, 0.0235), (0.0072, 0.0092), white);
    r.buffers(0.0355, true);
    r.buffers(-0.0355, false);
}
