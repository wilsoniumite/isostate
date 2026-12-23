//! Three kinds of before 1919: the tall uniform terrace of dear ground, the
//! court of back-to-backs of crowded cheap ground, and the tenement.

use super::{band_of, door, end_windows, front_bay, side, window, Housing};
use crate::old::colour::{pick, shade};
use crate::old::forms::thick;
use crate::old::kit::{End, Kit, Open, Opening, Over, Range, RoofSpec, Side, Wall, FOOT, STOREY};
use crate::old::palette::Palette;
use crate::old::site::{Model, Site};

/// A terrace built as one front: houses of three bays and three or four
/// storeys behind a parapet, the tall windows on the first floor, a porch to
/// every door, and the middle of it standing forward under a pediment.
/// Brick over a washed ground storey to 1810, washed all over after; the
/// hills' pale limestone in the hills.
pub(crate) fn fronted(m: &mut Model, site: &Site, h: &Housing, pal: &Palette) {
    let mut k = Kit::new(&mut m.solid, site, pal, h.detail, 0.0);
    let (w, d) = h.ground;
    let houses = ((w / 0.047).round() as usize).max(3);
    let hw = w * 0.5 - 0.001;
    let unit = 2.0 * hw / houses as f32;
    let (zf, dep) = (d * 0.5 - 0.0035, 0.0265);
    let zb = zf - dep;
    let n = h.storeys as usize;
    let top = n as f32 * STOREY;
    let stucco = if h.upland { *pal.stone.limestone } else if h.choice(5) < 0.5 { *pal.walls.cream } else { *pal.walls.limewash };
    let trim = Wall { col: stucco, plinth: Some(*pal.stone.sill), frame: *pal.walls.window_frame, sill: *pal.stone.sill };
    let upper = if h.built < 1810 && !h.upland { Wall { col: h.masonry(pal).col, ..trim } } else { trim };
    // the middle that stands forward: one house of an odd number, two of an even
    let mid = if houses % 2 == 0 { 2 } else { 1 };
    let from = (houses - mid) / 2;
    let slate = h.roof_colour(pal);
    let y0 = -k.drop(&Range::rect(-hw, hw, zb, zf));
    for (a, b) in [(0, from), (from, from + mid), (from + mid, houses)] {
        let centre = a == from;
        let out = if centre { 0.0024 } else { 0.0 };
        let (x0, x1) = (-hw + unit * a as f32, -hw + unit * b as f32);
        let rg = Range::rect(x0, x1, zb, zf + out);
        let (mut low, mut high, mut back) = (Vec::new(), Vec::new(), Vec::new());
        for i in a..b {
            let at = |bay: usize| unit * ((i - a) as f32 + (bay as f32 + 0.5) / 3.0);
            let door_bay = if i % 2 == 0 { 2 } else { 0 };
            for bay in 0..3 {
                if bay == door_bay {
                    low.push(door(at(bay), h.paint(pal, i), Over::Fanlight));
                } else {
                    low.push(window(at(bay), 0, 0.0052, 0.0076, 0.0112, Open::Sash));
                }
                for s in 1..n {
                    let tall = if s == 1 { 0.0144 } else if s == n - 1 { 0.0088 } else { 0.0112 };
                    high.push(window(at(bay), s, if s == 1 { 0.0026 } else { 0.0052 }, 0.0076, tall, Open::Sash));
                }
            }
            for s in 0..n {
                for f in [0.22, 0.5] {
                    let f = if i % 2 == 0 { f } else { 1.0 - f };
                    back.push(window((x1 - x0) - unit * ((i - a) as f32 + f), s, 0.0066, 0.0058, 0.0088, Open::Sash));
                }
            }
        }
        let ends = end_windows(dep, 1, n, Open::Sash);
        let end = |show: bool, k: &Kit| if centre { Side::PLAIN } else if show { side(k, &ends) } else { Side::NONE };
        let (right, left) = (end(b == houses, &k), end(a == 0, &k));
        k.walls(&rg, y0, STOREY, &trim, [side(&k, &low), right, Side::NONE, left], true, false);
        k.walls(&rg, STOREY, top, &upper, [side(&k, &high), right, Side::NONE, left], false, false);
        k.walls(&rg, y0, top, &upper, [Side::NONE, Side::NONE, side(&k, &back), Side::NONE], true, true);
        {
            let front = zf + out;
            let behind = Range::rect(x0, x1, zb, front - 0.0018);
            k.roof(&behind, &RoofSpec { h: top, rise: dep * 0.32, eaves: 0.0012, verge: 0.0008, ends: [if b == houses { End::Gable } else { End::Party }, if a == 0 { End::Gable } else { End::Party }], col: slate, gable: upper.col, thick: 0.0009 });
            if !k.far() {
                k.boxy(x0, x1, front - 0.0018, front, top, top + 0.0046, stucco, Some(trim.sill));
            }
            if centre {
                // the pediment, over the four bays or the three in its middle, and the pilasters that bear it
                let wide = (x1 - x0) * if mid == 2 { 0.66 } else { 0.98 };
                let roof = Range { cx: (x0 + x1) * 0.5, cz: front - 0.0036, len: 0.0072, dep: wide, turn: 3 };
                k.roof(&roof, &RoofSpec { h: top + 0.0046, rise: wide * 0.15, eaves: 0.0008, verge: 0.0012, ends: [End::Gable, End::Gable], col: slate, gable: shade(stucco, 1.03), thick: 0.0012 });
                if !k.far() {
                    let (t, len, bays) = (thick(&k, 0.002), x1 - x0, mid * 3);
                    for i in (mid - 1)..=bays + 1 - mid {
                        let u = (len * i as f32 / bays as f32).clamp(t * 0.5 + 0.0002, len - t * 0.5 - 0.0002);
                        k.strip(&rg, 0, u - t * 0.5, u + t * 0.5, STOREY, top, 0.0007, shade(stucco, 1.03));
                    }
                }
            }
        }
        if !k.far() {
            // the cornice, the band over the ground storey, the porches
            let len = x1 - x0;
            let t = thick(&k, 0.0012);
            k.strip(&rg, 0, 0.0, len, top - t, top, 0.0009, trim.sill);
            k.strip(&rg, 0, 0.0, len, STOREY - t * 0.5, STOREY + t * 0.5, 0.0008, trim.sill);
            for i in a..b {
                let x = x0 + unit * ((i - a) as f32 + if i % 2 == 0 { 5.0 / 6.0 } else { 1.0 / 6.0 });
                let (z, ph) = (zf + out, FOOT + 0.0138);
                k.boxy(x - 0.0044, x + 0.0044, z, z + 0.0036, ph, ph + 0.0018, stucco, Some(shade(stucco, 1.05)));
                if k.near() {
                    for s in [-1.0f32, 1.0] {
                        let c = x + s * 0.0036;
                        k.boxy(c - 0.0005, c + 0.0005, z + 0.0024, z + 0.0034, 0.0, ph, stucco, None);
                    }
                    // the area's railings, either side of the step
                    let iron = shade(*pal.smoke.soot, 1.4);
                    let (l, r) = (x0 + unit * (i - a) as f32 + 0.0012, x0 + unit * (i - a + 1) as f32 - 0.0012);
                    let (p, q) = if i % 2 == 0 { (l, x - 0.005) } else { (x + 0.005, r) };
                    k.low_wall((p, zf + 0.0046), (q, zf + 0.0046), 0.0046, 0.0005, iron);
                }
            }
        }
    }
    if k.far() {
        return;
    }
    // stacks along the party walls, long from front to back, as many flues as rooms
    let ridge = top + dep * 0.32;
    for b in 0..=houses {
        let x = (-hw + unit * b as f32).clamp(-hw + 0.0034, hw - 0.0034);
        k.stack(x, (zf + zb) * 0.5 - 0.001, 0.005, 0.0115, top, ridge + 0.0062, if h.upland { shade(stucco, 0.92) } else { *pal.brick.chimney }, 5);
    }
    // behind each house a closet wing, and its yard
    let rear = h.rear();
    k.patch(-hw, hw, rear, zb, 0.0034, *pal.ground.back_yard);
    let ww = unit * 0.36;
    for i in 0..houses {
        let (a, b) = (-hw + unit * i as f32, -hw + unit * (i + 1) as f32);
        let (x0, x1) = if i % 2 == 0 { (a + 0.0004, a + ww) } else { (b - ww, b - 0.0004) };
        let rg = Range::rect(x0, x1, zb - 0.0085, zb);
        let ops: Vec<Opening> = (0..n - 1).map(|s| window((x1 - x0) * 0.5, s, 0.0068, 0.0054, 0.0078, Open::Sash)).collect();
        let high = (n - 1) as f32 * STOREY;
        let y0 = -k.drop(&rg);
        k.walls(&rg, y0, high, &upper, [Side::NONE, Side::PLAIN, Side::with(&ops), Side::PLAIN], true, true);
        super::sloped(&mut k, x0 - 0.0006, x1 + 0.0006, zb - 0.0091, high, zb, high + 0.0034, slate);
        if k.near() {
            k.low_wall((b.min(hw - 0.0007), rear), (b.min(hw - 0.0007), zb - if i % 2 == 1 { 0.0085 } else { 0.0 }), 0.0066, 0.0013, *pal.brick.dark);
        }
    }
    if k.near() {
        k.low_wall((-hw, rear), (hw, rear), 0.0066, 0.0013, *pal.brick.dark);
    }
}

/// A court of back-to-backs: along the street a range of homes one room
/// wide and one room deep, back to back under one ridge, half of them
/// facing the street and half the court; a passage through its middle; and
/// across a yard four paces wide a blind row, its roof one slope and its
/// back wall bare but for the flues. The privies stand in the yard.
pub(crate) fn court(m: &mut Model, site: &Site, h: &Housing, pal: &Palette) {
    let mut k = Kit::new(&mut m.solid, site, pal, h.detail, 0.0);
    let (w, d) = h.ground;
    let hw = w * 0.5 - 0.0008;
    let homes = ((w / 0.023).round() as usize).max(3);
    let unit = 2.0 * hw / homes as f32;
    let zf = d * 0.5 - 0.001;
    let zm = zf - 0.022;
    let n = h.storeys as usize;
    let top = n as f32 * STOREY;
    let mut wall = h.masonry(pal);
    // crowded ground lies under the town's smoke: its brick is the sooty end of its street's
    wall.col = shade(wall.col, 0.9);
    let slate = shade(h.roof_colour(pal), 0.94);
    let lie = h.roof.rebuilt().cover.lie();
    let glazing = if h.built < 1800 { Open::Casement } else { Open::Sash };
    let passage = homes / 2;
    let front_of = |facing: usize, storeys: usize| -> Vec<Opening> {
        let mut v = Vec::new();
        for i in 0..homes {
            let u = |f: f32| unit * (i as f32 + if i % 2 == 0 { f } else { 1.0 - f });
            // (the court side runs the other way)
            let here = if facing == 1 { homes - 1 - i } else { i };
            if here == passage && facing < 2 {
                v.push(Opening { u: unit * (i as f32 + 0.5), y: FOOT, w: unit * 0.56, h: 0.0138, kind: Open::Arch });
            } else {
                v.push(door(u(0.27), h.paint(pal, i + facing * 20), Over::Nothing));
                v.push(window(u(0.69), 0, 0.0068, 0.006, 0.0074, glazing));
            }
            for s in 1..storeys {
                v.push(window(unit * (i as f32 + 0.5), s, 0.0066, 0.0062, 0.0072, glazing));
            }
        }
        v
    };
    let street = Range::rect(-hw, hw, zm, zf);
    let (front, back) = (front_of(0, n), front_of(1, n));
    let y0 = -k.drop(&street);
    k.walls(&street, y0, top, &wall, [side(&k, &front), Side::PLAIN, side(&k, &back), Side::PLAIN], true, true);
    let rise = 0.022 * lie.rise * 1.05;
    k.roof(&street, &RoofSpec { h: top, rise, eaves: 0.0016, verge: 0.0012, ends: [End::Gable, End::Gable], col: slate, gable: wall.col, thick: lie.thick });

    // the blind row across the yard
    let zr = h.rear() + 0.0018;
    let row = Range::rect(-hw, hw, zr, zr + 0.0112);
    let (low, high) = (2.0 * STOREY, 2.0 * STOREY + 0.0066);
    let y0 = -k.drop(&row);
    let ops = front_of(2, 2);
    let outer = side(&k, &ops);
    k.lean_to(&row, low, high, &wall, slate, 0.0012, outer, [true, true]);
    k.walls(&row, y0, high, &wall, [Side::NONE, Side::NONE, Side::PLAIN, Side::NONE], true, false);
    if k.far() {
        return;
    }
    // a stack to every four homes on the ridge, and the blind row's flues up its back
    for b in (0..=homes).step_by(2) {
        let x = (-hw + unit * b as f32).clamp(-hw + 0.0045, hw - 0.0045);
        k.stack(x, (zm + zf) * 0.5, 0.0082, 0.0056, top + rise * 0.55, top + rise + 0.0056, *pal.brick.dark, 4);
        k.stack(x, zr + 0.0006, 0.0062, 0.0042, y0, high + 0.0052, *pal.brick.dark, 2);
    }
    // the yard: trodden earth, a drain down it, the privies and the pump
    let (za, zc) = (zr + 0.0112, zm);
    k.patch(-hw, hw, za, zc, 0.0034, shade(*pal.ground.back_yard, 0.86));
    let px = -hw + unit * 0.55;
    for (i, x) in [px, hw - unit * 0.55 - 0.0095].into_iter().enumerate() {
        let z = (za + zc) * 0.5;
        if k.near() {
            k.shed(x, x + 0.0046, z - 0.0021, z + 0.0021, 0.0082, 1.0, shade(wall.col, 0.92), slate, true);
            k.shed(x + 0.0049, x + 0.0095, z - 0.0021, z + 0.0021, 0.0082, -1.0, shade(wall.col, 0.92), slate, i == 0);
        } else {
            k.boxy_on(x, x + 0.0095, z - 0.0021, z + 0.0021, 0.0092, shade(wall.col, 0.92), Some(slate));
        }
    }
    if k.near() {
        for x in [-hw + 0.0008, hw - 0.0008] {
            k.low_wall((x, za), (x, zc), 0.0125, 0.0014, *pal.brick.dark);
        }
        let z = (za + zc) * 0.5;
        k.patch(-hw + 0.002, hw - 0.002, z + 0.0026, z + 0.0038, 0.0042, *pal.ground.yard_setts);
        let g = k.ground(0.011, z);
        k.boxy(0.0104, 0.0116, z - 0.0006, z + 0.0006, g, g + 0.0072, *pal.iron.plate, Some(*pal.iron.plate));
    }
}

/// A tenement: flats on common stairs, two to a landing, behind one flat
/// front in one stone or one brick, the eaves level from end to end and a
/// broad stack on every party wall. From 1870 a bay runs up the front at
/// each parlour. Behind, the stairs stand out in towers and the wash-houses
/// in the back court. On a busy street the ground floor is shops.
pub(crate) fn tenement(m: &mut Model, site: &Site, h: &Housing, pal: &Palette) {
    let mut k = Kit::new(&mut m.solid, site, pal, h.detail, 0.0);
    let (w, d) = h.ground;
    let hw = w * 0.5 - 0.0005;
    let stairs = ((w / 0.05).round() as usize).max(1);
    let unit = 2.0 * hw / stairs as f32;
    let bays = h.built >= 1870;
    let (zf, dep) = (d * 0.5 - if bays { 0.0032 } else { 0.001 }, 0.0285);
    let zb = zf - dep;
    let n = h.storeys as usize;
    let top = n as f32 * STOREY;
    let wall = Wall { plinth: Some(if h.upland { *pal.stone.plinth } else { *pal.brick.dark }), ..h.masonry(pal) };
    let slate = h.roof_colour(pal);
    let rg = Range::rect(-hw, hw, zb, zf);
    let y0 = -k.drop(&rg);
    let (mut front, mut back) = (Vec::new(), Vec::new());
    for i in 0..stairs {
        let at = |f: f32| unit * (i as f32 + f);
        front.push(door(at(0.5), h.paint(pal, i), Over::Fanlight));
        for (j, f) in [0.13, 0.33, 0.67, 0.87].into_iter().enumerate() {
            let outer = j == 0 || j == 3;
            if h.shops {
                if outer {
                    let paint = if h.r(40 + (i * 2 + j) as i32) < 0.4 { *pal.walls.shop_front } else { h.paint(pal, 30 + i * 4 + j) };
                    let awning = (h.r(60 + (i * 4 + j) as i32) < 0.4).then(|| pick(&pal.roofs.awnings, h.r(80 + (i * 4 + j) as i32)));
                    front.push(Opening { u: at(if j == 0 { 0.225 } else { 0.775 }), y: FOOT, w: unit * 0.37, h: 0.0136, kind: Open::Shop { paint, awning } });
                }
            } else if !(outer && bays) {
                front.push(window(at(f), 0, 0.0062, 0.0062, 0.0096, Open::Sash));
            }
            for s in 1..n {
                if !(outer && bays) {
                    front.push(window(at(f), s, 0.006, 0.0062, 0.0098, Open::Sash));
                }
            }
            for s in 0..n {
                back.push(window(2.0 * hw - at(if j == 1 { 0.3 } else if j == 2 { 0.7 } else { f }), s, 0.0068, 0.0056, 0.0084, Open::Sash));
            }
        }
        // (the stairs' windows, too narrow to be anything but specks from play distance)
        for s in 1..if k.near() { n } else { 1 } {
            front.push(window(at(0.5), s, 0.006, 0.0048, 0.0098, Open::Sash));
        }
    }
    let ends = end_windows(dep, 1, n, Open::Sash);
    k.walls(&rg, y0, top, &wall, [side(&k, &front), side(&k, &ends), side(&k, &back), side(&k, &ends)], true, true);
    let rise = dep * 0.5 * 0.62;
    k.roof(&rg, &RoofSpec { h: top, rise, eaves: 0.0022, verge: 0.0006, ends: [End::Gable, End::Gable], col: slate, gable: wall.col, thick: 0.0009 });
    if k.far() {
        return;
    }
    let len = 2.0 * hw;
    let t = thick(&k, 0.0012);
    let trim = if h.upland { shade(wall.col, 1.12) } else { wall.sill };
    k.strip(&rg, 0, 0.0, len, STOREY - t * 0.5, STOREY + t * 0.5, 0.0007, trim);
    k.strip(&rg, 0, 0.0, len, top - 0.0034 - t, top - 0.0034, 0.0007, trim);
    if bays {
        let first = h.shops as usize;
        for i in 0..stairs {
            for f in [0.16, 0.84] {
                let x = -hw + unit * (i as f32 + f);
                let foot = if h.shops { STOREY + 0.0006 } else { y0 };
                front_bay(&mut k, x - 0.0062, x + 0.0062, zf, 0.0028, foot, top - 0.003, &wall, (first, n), Open::Sash, slate);
            }
        }
    }
    // the party walls' stacks, astride the ridge
    for b in 0..=stairs {
        let x = (-hw + unit * b as f32).clamp(-hw + 0.0032, hw - 0.0032);
        k.stack(x, (zf + zb) * 0.5, 0.0054, 0.0135, top + rise * 0.35, top + rise + 0.0052, if h.upland { shade(wall.col, 0.88) } else { *pal.brick.chimney }, 6);
    }
    // the stair towers, and the back court
    let rear = h.rear();
    k.patch(-hw, hw, rear, zb, 0.0034, *pal.ground.back_yard);
    for i in 0..stairs {
        let x = -hw + unit * (i as f32 + 0.5);
        let tower = Range::rect(x - 0.0058, x + 0.0058, zb - 0.0052, zb);
        let mut ops: Vec<Opening> = (1..n).map(|s| window(0.0058, s, 0.0028, 0.0044, 0.0128, Open::Paned { cols: 1, rows: 3, round: false, lit: false })).collect();
        ops.push(door(0.0058, *pal.timber.door, Over::Nothing));
        k.walls(&tower, y0, top - 0.002, &wall, [Side::NONE, Side::PLAIN, Side::with(&ops), Side::PLAIN], true, false);
        super::sloped(&mut k, x - 0.0064, x + 0.0064, zb - 0.0058, top - 0.002, zb + 0.001, top + 0.0012, slate);
        // a wash-house to every stair
        let wx = x + unit * 0.12;
        if k.near() {
            k.shed(wx, wx + 0.0105, rear + 0.0016, rear + 0.0072, 0.0088, 1.0, band_of(&wall), slate, true);
            if b_wall(i, stairs) {
                k.low_wall((x + unit * 0.5, rear), (x + unit * 0.5, zb), 0.0066, 0.0013, band_of(&wall));
            }
        } else {
            k.boxy_on(wx, wx + 0.0105, rear + 0.0016, rear + 0.0072, 0.0105, band_of(&wall), Some(slate));
        }
    }
    if k.near() {
        k.low_wall((-hw, rear + 0.0004), (hw, rear + 0.0004), 0.0066, 0.0013, band_of(&wall));
    }
}

/// Whether a wall parts the back court of stair `i` from the next.
pub(crate) fn b_wall(i: usize, stairs: usize) -> bool {
    i + 1 < stairs
}
