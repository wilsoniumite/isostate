//! The wagons, by what they carry and when they were built: short ones of
//! timber on four wheels, longer ones of steel, and the long bogie wagons after.

use glam::Vec3;

use super::rig::{Coat, Nose, Prof, Rig};
use super::{Cargo, Make, Vehicle, Wagon, WagonKind};
use crate::old::colour::{lerp, pick, shade, Rgba};

/// Half the length of a wagon's body, and half the distance between its axles or its bogies.
pub(crate) fn size(kind: WagonKind, make: Make) -> (f32, f32) {
    match (kind, make) {
        (WagonKind::Open | WagonKind::Hopper, Make::Timber) => (0.0112, 0.0062),
        (WagonKind::Open | WagonKind::Hopper, Make::Steel) => (0.0142, 0.0082),
        (WagonKind::Open | WagonKind::Hopper, Make::Late) => (0.0185, 0.0122),
        (WagonKind::Van | WagonKind::Tank, Make::Timber) => (0.0126, 0.0072),
        (WagonKind::Van | WagonKind::Tank, Make::Steel) => (0.016, 0.0098),
        (WagonKind::Van | WagonKind::Tank, Make::Late) => (0.0215, 0.0145),
        (WagonKind::Timber, Make::Timber) => (0.0145, 0.0088),
        (WagonKind::Timber, Make::Steel) => (0.017, 0.0108),
        (WagonKind::Timber, Make::Late) => (0.0215, 0.0145),
        (WagonKind::Boxes, _) => (0.0235, 0.0165),
        (WagonKind::Brake, Make::Timber) => (0.0122, 0.007),
        (WagonKind::Brake, _) => (0.015, 0.009),
    }
}

// From the distance the game is played at a wagon is some five pixels and its
// colour alone says what it carries, so each load has one, in every age: coal
// black, ore a deep red in a dark wagon, stone white, clay a pale ochre, grain
// gold, oil a silver tank with a red band, timber brown, an empty wagon its bare
// pale floor; goods are what is in the bright vans and boxes.

/// The colour of what is carried, where it lies open.
pub(crate) fn colour_of(r: &Rig, c: Cargo) -> Rgba {
    match c {
        Cargo::Coal => *r.pal.vehicles.coal,
        Cargo::Ore => lerp(*r.pal.ground.spoil_ironstone, *r.pal.vehicles.engine_red, 0.6),
        Cargo::Clay => lerp(*r.pal.ground.spoil_clay, *r.pal.thatch.rick, 0.6),
        Cargo::Grain => *r.pal.thatch.rick,
        _ => *r.pal.stone.limestone,
    }
}

/// What a wagon runs on, and the frame over it.
pub(crate) fn running(r: &mut Rig, make: Make, half: f32, pivot: f32) {
    let black = *r.pal.vehicles.engine_black;
    r.under(half - 0.0015);
    if make == Make::Late {
        for x in [pivot, -pivot] {
            r.bogie(x, 0.0032);
        }
    } else {
        for x in [pivot, -pivot] {
            r.axle(x, 0.0038, 0.0078, shade(black, 1.3), Some(shade(black, 0.8)));
        }
    }
    if !r.far() {
        let sole = if make == Make::Timber { *r.pal.timber.barn_tarred } else { black };
        r.slab((-half, half), (0.0062, 0.0082), 0.0082, sole, sole);
        r.buffers(half, true);
        r.buffers(-half, false);
    }
}

pub(crate) fn wagon(r: &mut Rig, v: &Vehicle, w: Wagon) {
    let make = Make::of(w.built);
    let (half, pivot) = size(w.kind, make);
    running(r, make, half, pivot);
    match w.kind {
        WagonKind::Open => open(r, v, make, half, w),
        WagonKind::Hopper => hopper(r, v, make, half, w),
        WagonKind::Van => van(r, v, make, half, w.cargo),
        WagonKind::Tank => tank(r, make, half),
        WagonKind::Timber => timber(r, v, make, half, w.full),
        WagonKind::Boxes => boxes(r, v, half, w.full),
        WagonKind::Brake => brake(r, make, half),
    }
}

/// The side of an open wagon: weathered boards, or steel in red oxide; for
/// ore, a dark grey its red stands out from.
pub(crate) fn side_of(r: &Rig, make: Make, cargo: Option<Cargo>) -> Rgba {
    if cargo == Some(Cargo::Ore) {
        shade(*r.pal.vehicles.engine_black, 1.9)
    } else if make == Make::Timber { *r.pal.vehicles.coal_wagon } else { *r.pal.vehicles.wagon_steel }
}

/// The top edge of a wagon's boards, where the light catches it.
pub(crate) fn rim(col: Rgba) -> Rgba {
    shade(col, 1.35)
}

/// A load over the sides of its wagon, the wagon's own edge showing all round
/// it, widest at the ends: from the distance the game is played at, those pale
/// ends are what makes a black train of coal a row of wagons.
pub(crate) fn heaped(r: &mut Rig, x: (f32, f32), y: f32, hw: f32, load: Rgba, v: f32) {
    // (along its sides only close to: seen from afar the edge there would brown the coal)
    let side = r.by(0.0013, 0.0002, 0.0002);
    // (a hair over the edge: the heap's corners are flat, and would lie in the same plane)
    r.heap((x.0 + 0.0023, x.1 - 0.0023), y + 0.0005, hw - side, 0.0044, load, v);
}

pub(crate) fn open(r: &mut Rig, v: &Vehicle, make: Make, half: f32, w: Wagon) {
    let bare = shade(*r.pal.timber.planks, 1.25);
    let col = shade(side_of(r, make, w.cargo), 0.94 + 0.12 * v.seed.u);
    let (y0, y1, hw) = (0.0082, if make == Make::Late { 0.0182 } else { 0.0168 }, 0.0089);
    let x = (-half, half);
    match w.load() {
        // stone is heavy: it lies lower in the wagon, and the blocks show over its side
        Some(c) => {
            let load = colour_of(r, c);
            r.slab(x, (y0, y1), hw, col, rim(col));
            heaped(r, x, y1, hw, load, v.seed.v);
            if c == Cargo::Stone && r.near() {
                for i in 0..4 {
                    let a = (x.0 + (x.1 - x.0) * (i as f32 + 0.5) / 4.0) * 0.8;
                    let z = if i % 2 == 0 { 0.0022 } else { -0.0026 };
                    r.block((a - 0.0021, a + 0.0021), (y1 + 0.001, y1 + 0.0056), (z - 0.0023, z + 0.0023), shade(load, 0.95), shade(load, 1.05));
                }
            }
        }
        None if r.far() => r.slab(x, (y0, y1), hw, col, bare),
        None => r.tub(x, (y0, y1), hw, col, bare),
    }
    let n = if make == Make::Late { 7 } else { 4 };
    r.ribs(hw, (x.0 + 0.0009, x.1 - 0.0009), (y0, y1), n, 0.0011, shade(col, 0.7));
    if r.near() && make == Make::Timber {
        // the lines between its boards
        for y in [0.0108, 0.0138] {
            r.sides(hw, x, (y, y + 0.0005), shade(col, 0.82));
        }
    }
}

/// A wagon that empties through its floor: its ends slope in under it.
pub(crate) fn hopper(r: &mut Rig, v: &Vehicle, make: Make, half: f32, w: Wagon) {
    let bare = shade(*r.pal.timber.planks, 1.25);
    let grain = w.cargo == Some(Cargo::Grain);
    let steel = side_of(r, Make::Steel, w.cargo);
    let col = if grain { *r.pal.thatch.rick } else { shade(steel, 0.92 + 0.16 * v.seed.u) };
    let (y0, y1, hw) = (0.0128, if make == Make::Late { 0.0238 } else { 0.0208 }, 0.0092);
    let x = (-half + 0.0006, half - 0.0006);
    let ring = |k: f32, y: f32, hw: f32| [Vec3::new(x.0 * k, y, hw), Vec3::new(x.1 * k, y, hw), Vec3::new(x.1 * k, y, -hw), Vec3::new(x.0 * k, y, -hw)];
    // the slopes under it, down to its doors
    r.loft(&ring(0.42, 0.0066, 0.0058), &ring(1.0, y0, hw), &|_| shade(col, 0.72));
    match w.load() {
        // grain is kept dry: a roof, with its hatches
        _ if grain => {
            let p = Prof { y0, belt: y1 - 0.003, eave: y1, top: y1 + 0.0032, hw };
            r.shell(x, &p, (Nose::FLAT, Nose::FLAT), &Coat { lower: col, upper: col, roof: shade(col, 1.08), face: (col, col) });
            if !r.far() {
                r.slab((x.0 * 0.84, x.1 * 0.84), (y1 + 0.0026, y1 + 0.0046), 0.0019, shade(col, 0.8), shade(col, 0.88));
            }
        }
        Some(c) => {
            let load = colour_of(r, c);
            r.slab(x, (y0, y1), hw, col, rim(col));
            heaped(r, x, y1, hw, load, v.seed.v);
        }
        None if r.far() => r.slab(x, (y0, y1), hw, col, bare),
        None => r.tub(x, (y0, y1), hw, col, bare),
    }
    let n = if make == Make::Late { 6 } else { 4 };
    r.ribs(hw, (x.0 + 0.0009, x.1 - 0.0009), (y0, y1), n, 0.0012, shade(col, 0.76));
    if make == Make::Late && r.near() {
        let (a, b) = (x.0 * 0.3, x.1 * 0.3);
        r.sides(hw + 0.0002, (a, b), (0.0162, 0.0194), pick(&r.pal.vehicles.liveries_late, v.line.pick(1)));
    }
}

pub(crate) fn van(r: &mut Rig, v: &Vehicle, make: Make, half: f32, cargo: Option<Cargo>) {
    let white = *r.pal.modern.cladding_white;
    let own = pick(&r.pal.vehicles.wagons, v.seed.u);
    let bright = pick(&r.pal.vehicles.liveries_late, v.line.pick(1));
    // (a van kept for grain wears its gold; a late one is all in its line's paint, but for a pale sill)
    let own = if cargo == Some(Cargo::Grain) { shade(*r.pal.thatch.rick, 0.85) } else { own };
    let col = if make == Make::Late { bright } else { own };
    let roof = if make == Make::Late { shade(bright, 0.85) } else { lerp(shade(*r.pal.vehicles.van_roof, 1.25), own, 0.3) };
    let eave = [0.0208, 0.0218, 0.0236][make as usize];
    let p = Prof { y0: 0.0082, belt: 0.0125, eave, top: eave + 0.0032, hw: 0.0091 };
    let lower = if make == Make::Late { white } else { col };
    let x = (-half, half);
    r.shell(x, &p, (Nose::FLAT, Nose::FLAT), &Coat { lower, upper: col, roof, face: (lower, col) });
    if r.far() {
        return;
    }
    let dark = shade(col, 0.72);
    match make {
        Make::Timber => {
            // a door in the middle of each side, and the braces across the boards beside it
            r.sides(p.hw, (-0.0036, 0.0036), (0.0092, 0.0198), dark);
            if r.near() {
                for (a, lean) in [(-0.0116, 0.0062), (0.0106, -0.0062)] {
                    r.slant(p.hw, (a, a + 0.001), (0.0092, 0.0198), lean, dark);
                }
                r.sides(p.hw, (-0.0122, -0.0113), (0.0085, 0.0206), dark);
                r.sides(p.hw, (0.0113, 0.0122), (0.0085, 0.0206), dark);
                r.sides(0.0094, (-0.0004, 0.0004), (0.0092, 0.0198), shade(col, 0.5));
            }
        }
        Make::Steel => {
            r.sides(p.hw, (-0.0052, 0.0052), (0.0092, 0.0208), dark);
            if r.near() {
                r.sides(0.0094, (-0.0004, 0.0004), (0.0092, 0.0208), shade(col, 0.5));
                for a in [-0.0135, -0.0104, -0.0073, 0.0073, 0.0104, 0.0135] {
                    r.sides(p.hw, (a - 0.0005, a + 0.0005), (0.0088, 0.0212), shade(col, 0.82));
                }
                for a in [-0.0088, 0.0088] {
                    r.stack(a, eave + 0.0022, 0.0, (0.0014, 0.0014), 0.0022, 7, shade(roof, 0.8), Some(roof));
                }
            }
        }
        Make::Late => {
            // sides that slide open whole, in four leaves
            let n = r.by(5, 3, 0);
            r.ribs(p.hw, (x.0 + 0.001, x.1 - 0.001), (0.0125, 0.0232), n, 0.0008, shade(col, 0.72));
        }
    }
}

pub(crate) fn tank(r: &mut Rig, make: Make, half: f32) {
    let black = *r.pal.vehicles.engine_black;
    let col = *r.pal.vehicles.tank;
    let (rad, len) = [(0.0062, 0.0112), (0.0072, 0.0146), (0.0082, 0.0202)][make as usize];
    let y = 0.0086 + rad;
    let seg = r.by(12, 8, 6);
    // silver, with a red band about its middle broad enough to be seen from afar
    let band = len * 0.36;
    let near = r.near();
    let end = if near { len } else { len + 0.0014 };
    let cap = if near { None } else { Some(col) };
    r.barrel((-end, -band), y, rad, seg, col, (cap, None));
    r.barrel((-band, band), y, rad, seg, *r.pal.vehicles.engine_red, (None, None));
    r.barrel((band, end), y, rad, seg, col, (None, cap));
    if near {
        // dished ends
        r.cone((len, len + 0.0014), y, 0.0, (rad, rad * 0.62), seg, col, (None, Some(col)));
        r.cone((-len - 0.0014, -len), y, 0.0, (rad * 0.62, rad), seg, col, (Some(col), None));
    }
    if r.far() {
        return;
    }
    let s = r.by(9, 6, 0);
    r.stack(0.0, y + rad * 0.86, 0.0, (0.0029, 0.0027), 0.0032, s, shade(col, 0.95), Some(shade(col, 1.12)));
    if make == Make::Timber {
        // baulks at its ends hold it on its frame
        let wood = *r.pal.vehicles.coal_wagon;
        for x in [half - 0.0011, -half + 0.0011] {
            r.slab((x - 0.0009, x + 0.0009), (0.0082, 0.0152), 0.0076, wood, wood);
        }
    }
    if r.near() {
        for x in [-len * 0.62, len * 0.62] {
            r.barrel((x - 0.0005, x + 0.0005), y, rad + 0.0003, seg, shade(col, 0.7), (None, None));
        }
        if make == Make::Late {
            for z in [0.0024, -0.0024] {
                r.beam((-len * 0.9, y + rad + 0.0014, z), (len * 0.9, y + rad + 0.0014, z), 0.0007, shade(black, 1.6));
            }
        }
        for z in [0.0022, -0.0022] {
            r.beam((0.0036, 0.0078, z * 3.9), (0.0036, y + rad * 0.7, z * 2.6), 0.0007, shade(col, 0.6));
        }
    }
}

/// A flat with stakes along its sides and logs lying between them.
pub(crate) fn timber(r: &mut Rig, v: &Vehicle, make: Make, half: f32, loaded: bool) {
    let (logs, cut, black) = (*r.pal.timber.logs, *r.pal.timber.planks, *r.pal.vehicles.engine_black);
    let deck = shade(*r.pal.vehicles.coal_wagon, 1.1);
    let x = (-half, half);
    r.slab(x, (0.0076, 0.0092), 0.0086, deck, deck);
    if !r.far() {
        let n = if r.near() && make != Make::Timber { 4 } else { 3 };
        let w = r.by(0.0011, 0.0017, 0.0);
        for i in 0..n {
            let a = (x.1 - 0.0022) * (2.0 * i as f32 / (n - 1) as f32 - 1.0);
            for z in [0.0083, -0.0083] {
                r.beam((a, 0.0084, z), (a, 0.0196, z), w, shade(black, 1.3));
            }
        }
    }
    if !loaded {
        return;
    }
    let l = half - 0.0008;
    if r.far() {
        r.slab((-l, l), (0.0092, 0.0205), 0.0066, logs, logs);
        return;
    }
    // three below, two on them, one on top
    let rad = 0.0027;
    let near = r.near();
    let rows: &[(f32, f32)] = &[(0.0119, -0.0053), (0.0119, 0.0), (0.0119, 0.0053), (0.0165, -0.0027), (0.0165, 0.0027), (0.0211, 0.0)];
    for (i, &(y, z)) in rows.iter().enumerate() {
        let k = v.seed.pick(20 + i as i32);
        let slip = (k - 0.5) * 0.0024;
        let c = shade(logs, 0.88 + 0.24 * k);
        let seg = if near { 7 } else { 5 };
        r.cone((-l + slip.max(0.0), l + slip.min(0.0)), y, z, (rad, rad * (0.86 + 0.14 * k)), seg, c, (Some(cut), Some(cut)));
    }
}

/// A low flat of the years of the container: two short boxes on it, or one long one.
pub(crate) fn boxes(r: &mut Rig, v: &Vehicle, half: f32, loaded: bool) {
    let black = *r.pal.vehicles.engine_black;
    r.slab((-half, half), (0.0078, 0.0094), 0.0084, shade(black, 1.5), shade(black, 1.7));
    if !loaded {
        return;
    }
    let l = half - 0.0012;
    let one = v.seed.pick(3) < 0.4;
    let parts: Vec<(f32, f32)> = if one { vec![(-l, l)] } else { vec![(-l, -0.0008), (0.0008, l)] };
    for (i, x) in parts.into_iter().enumerate() {
        let col = pick(&r.pal.vehicles.containers, v.seed.pick(4 + i as i32));
        r.slab(x, (0.0094, 0.0226), 0.0091, col, shade(col, 0.92));
        if r.near() {
            // the folds of its sides, and the bars of its doors
            let n = ((x.1 - x.0) / 0.0021) as usize;
            for k in 1..n {
                let a = x.0 + (x.1 - x.0) * k as f32 / n as f32;
                r.sides(0.0091, (a - 0.0004, a + 0.0004), (0.0104, 0.0216), shade(col, 0.8));
            }
            for z in [-0.0045, 0.0, 0.0045] {
                r.block((x.0 - 0.0007, x.0), (0.0104, 0.0216), (z - 0.0004, z + 0.0004), shade(col, 0.7), col);
            }
        }
    }
}

/// The guard's van at the tail of a goods train: a cabin with a stove, a
/// lookout on each side, an open veranda behind it and a red lamp.
pub(crate) fn brake(r: &mut Rig, make: Make, half: f32) {
    let p = &r.pal.vehicles;
    let (black, glass, red) = (*p.engine_black, *p.window, *p.engine_red);
    let col = if make == Make::Timber { shade(*r.pal.timber.boards, 0.92) } else { *p.warning };
    let hw = 0.0089;
    let cabin = (-half + 0.0062, half - 0.0006);
    r.slab((-half, half), (0.0082, 0.0128), hw, col, *r.pal.vehicles.coal_wagon);
    r.slab(cabin, (0.0128, 0.0212), hw, col, col);
    let roof = Prof { y0: 0.0204, belt: 0.0212, eave: 0.0219, top: 0.0246, hw: 0.0096 };
    let grey = shade(*r.pal.vehicles.van_roof, 1.25);
    if r.far() {
        r.slab((-half, half), (0.0208, 0.0238), 0.0088, grey, grey);
        return;
    }
    if r.near() {
        r.shell((-half - 0.0004, half + 0.0002), &roof, (Nose::FLAT, Nose::FLAT), &Coat { lower: grey, upper: grey, roof: grey, face: (grey, grey) });
    } else {
        r.slab((-half - 0.0004, half), (0.0208, 0.024), 0.0094, grey, grey);
    }
    let post = r.by(0.0011, 0.0017, 0.0);
    for z in [0.0082, -0.0082] {
        r.beam((-half + 0.0009, 0.0128, z), (-half + 0.0009, 0.021, z), post, shade(col, 0.7));
    }
    // the stove's pipe, and the lookouts
    let pipe = r.by(0.0011, 0.0019, 0.0);
    r.stack(0.0046, 0.0226, 0.0036, (pipe, pipe), 0.0058, r.by(7, 5, 0), black, Some(*r.pal.smoke.soot));
    for s in [1.0f32, -1.0] {
        let z = if s > 0.0 { (hw, hw + 0.0017) } else { (-hw - 0.0017, -hw) };
        r.block((-0.0012, 0.0036), (0.0122, 0.0204), z, shade(col, 0.86), shade(col, 0.9));
    }
    if r.near() {
        r.sides(hw, (cabin.0 + 0.0008, -0.0024), (0.0152, 0.0192), glass);
        r.sides(hw, (0.0048, cabin.1 - 0.0012), (0.0152, 0.0192), glass);
        for y in [0.0102, 0.0132] {
            r.sides(hw, (cabin.0, cabin.1), (y, y + 0.0005), shade(col, 0.8));
        }
        r.block((-half - 0.0014, -half), (0.0132, 0.0154), (-0.0011, 0.0011), red, red);
    }
}
