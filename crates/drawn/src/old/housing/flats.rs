//! Blocks of flats of three to eight storeys that stand between the low
//! flats of the 1950s and the towers: on open decks, with balconies in
//! stacks, and stepped back under planted terraces.

use super::{door, door_up, end_windows, side, window, Housing};
use crate::old::colour::{pick, shade};
use crate::old::forms::{flat_roof, thick, Tones};
use crate::old::kit::{Kit, Open, Opening, Over, Range, Side, Wall, FOOT, STOREY};
use crate::old::palette::Palette;
use crate::old::scale::BAY;
use crate::old::site::{Model, Site};

/// Flats and maisonettes on open decks: a long low slab of pale brick
/// between concrete walls that show on its front, a deck in the colour of
/// its year along every second storey, and a stair tower standing over one
/// end of it.
pub(crate) fn deck_flats(m: &mut Model, site: &Site, h: &Housing, pal: &Palette) {
    let t = Tones::of(pal);
    let mut k = Kit::new(&mut m.solid, site, pal, h.detail, 0.0);
    let (w, d) = h.ground;
    let n = h.storeys as usize;
    let top = n as f32 * STOREY;
    let right_tower = h.r(1) < 0.5;
    let s = if right_tower { 1.0f32 } else { -1.0 };
    const TOWER: f32 = 0.0125;
    let len_all = w - 0.002;
    let homes = (((len_all - TOWER) / (2.0 * BAY)).floor() as usize).max(3);
    let len = homes as f32 * 2.0 * BAY;
    let x0 = if right_tower { -(len + TOWER) * 0.5 } else { -(len + TOWER) * 0.5 + TOWER };
    let x1 = x0 + len;
    let (zf, zb) = (d * 0.5 - 0.0075, d * 0.5 - 0.0335);
    let out = 0.0052;
    let concrete = shade(t.concrete, 0.96 + 0.06 * h.r(2));
    let brick = if h.upland { *pal.modern.render } else if h.choice(4) < 0.65 { *pal.brick.pale } else { pal.brick.terrace(h.choice(1)) };
    let wall = Wall { col: brick, plinth: Some(t.concrete_dark), frame: *pal.walls.window_frame, sill: concrete };
    let rg = Range::rect(x0, x1, zb, zf);
    let y0 = -k.drop(&rg);
    // the decks' rail: the colour of its panels on pale walls, white on red ones, which a colour would be lost on
    let pale = h.upland || brick == *pal.brick.pale;
    let colour = if pale { pick(&pal.modern.panels, h.choice(3)) } else { t.cladding_white };
    // the decks: on the first floor and every second one over it
    let deck = |s: usize| s % 2 == 1;
    let unit = 2.0 * BAY;
    let (mut front, mut back) = (Vec::new(), Vec::new());
    if !k.near() {
        // from play distance the shade along each deck is one dark band, and the storeys between
        // them have a window to a home: the doors and small windows would be specks
        for i in 0..homes {
            let u = unit * (i as f32 + 0.5);
            for s in 0..n {
                front.push(if deck(s) { window(u, s, 0.0066, unit - 0.0004, 0.0086, Open::Sash) } else { window(u, s, 0.0062, 0.0126, 0.0084, Open::Sash) });
                back.push(window(u, s, 0.0062, 0.0126, 0.0084, Open::Sash));
            }
        }
    }
    for i in 0..if k.near() { homes } else { 0 } {
        let u = |f: f32| unit * (i as f32 + if i % 2 == 0 { f } else { 1.0 - f });
        front.push(door(u(0.2), h.paint(pal, i), Over::Nothing));
        front.push(window(u(0.64), 0, 0.0062, 0.0118, 0.0082, Open::Casement));
        for s in 1..n {
            if deck(s) {
                front.push(door_up(u(0.2), s, h.paint(pal, i + s * 7)));
                front.push(window(u(0.64), s, 0.0074, 0.0118, 0.0072, Open::Casement));
            } else {
                front.push(window(u(0.24), s, 0.0062, 0.0086, 0.0084, Open::Casement));
                front.push(window(u(0.72), s, 0.0062, 0.0086, 0.0084, Open::Casement));
            }
        }
        for s in 0..n {
            back.push(window(u(0.28), s, 0.0062, 0.0118, 0.0084, Open::Casement));
            back.push(window(u(0.76), s, 0.0062, 0.0056, 0.0084, Open::Casement));
        }
    }
    let ends = end_windows(zf - zb, 0, n, Open::Casement);
    let far_end = side(&k, &ends);
    let sides = if right_tower { [side(&k, &front), Side::NONE, side(&k, &back), far_end] } else { [side(&k, &front), far_end, side(&k, &back), Side::NONE] };
    k.walls(&rg, y0, top, &wall, sides, true, false);
    flat_roof(&mut k, x0, x1, zb, zf, top, 0.0024, concrete, t.felt);
    // the stair tower, over the roof
    let (tx0, tx1) = if right_tower { (x1, x1 + TOWER) } else { (x0 - TOWER, x0) };
    let tower = Range::rect(tx0, tx1, zb + 0.004, zf + out);
    let slits: Vec<Opening> = (1..n).map(|s| window(TOWER * 0.5, s, 0.0034, 0.0056, 0.0142, Open::Paned { cols: 1, rows: 3, round: false, lit: false })).chain([door(TOWER * 0.5, colour, Over::Nothing)]).collect();
    let head = top + 0.0125;
    k.walls(&tower, y0, head, &Wall { col: concrete, plinth: None, ..wall }, [side(&k, &slits), Side::PLAIN, Side::PLAIN, Side::PLAIN], true, false);
    flat_roof(&mut k, tx0, tx1, zb + 0.004, zf + out, head, 0.0, concrete, t.felt);
    if k.far() {
        return;
    }
    let (slab, rail) = (thick(&k, 0.0014), thick(&k, 0.0009));
    for st in (1..n).filter(|&s| deck(s)) {
        let y = st as f32 * STOREY;
        k.boxy(x0, x1, zf, zf + out, y - slab, y, concrete, Some(shade(concrete, 0.94)));
        k.boxy(x0, x1, zf + out - rail, zf + out, y, y + 0.0064, colour, Some(shade(colour, 1.06)));
    }
    // the walls between the homes, which carry the decks
    let fin = thick(&k, 0.0012);
    for i in 0..if k.near() { homes + 1 } else { 0 } {
        let x = (x0 + unit * i as f32).clamp(x0 + fin * 0.5, x1 - fin * 0.5);
        k.boxy(x - fin * 0.5, x + fin * 0.5, zf, zf + out - rail - 0.0004, y0, top - 0.0004, concrete, Some(concrete));
    }
    if k.near() {
        // a balcony to every home behind, on the storeys between the decks
        for st in (2..n).filter(|&s| !deck(s)) {
            let y = st as f32 * STOREY;
            for i in 0..homes {
                let f = if i % 2 == 0 { 0.28 } else { 0.72 };
                let x = x1 - unit * (i as f32 + f);
                k.boxy(x - 0.0068, x + 0.0068, zb - 0.0036, zb, y - 0.0012, y, concrete, Some(concrete));
                k.boxy(x - 0.0068, x + 0.0068, zb - 0.0036, zb - 0.0028, y, y + 0.0056, colour, Some(shade(colour, 1.06)));
            }
        }
        // the lift's motor room and the tank
        let x = s * len * 0.2;
        k.boxy(x - 0.006, x + 0.006, zb + 0.006, zb + 0.014, top, top + 0.006, t.concrete_dark, Some(t.felt));
    }
    // the grass it stands in, and the path along its foot
    k.patch(x0, x1, h.rear(), zb, 0.0032, *pal.ground.garden);
    k.patch(x0.min(tx0), x1.max(tx1), zf + out, d * 0.5 + 0.0038, 0.0032, t.tarmac_light);
}

/// A block of flats of the new century: brick in a plain grid, tall windows
/// to the floor, its balconies one over another in stacks up the front, and
/// a last storey in dark metal set back behind a terrace.
pub(crate) fn balcony_flats(m: &mut Model, site: &Site, h: &Housing, pal: &Palette) {
    let t = Tones::of(pal);
    let mut k = Kit::new(&mut m.solid, site, pal, h.detail, 0.0);
    let (w, d) = h.ground;
    let hw = w * 0.5 - 0.0015;
    let (zf, zb) = (d * 0.5 - 0.0062, d * 0.5 - 0.0362);
    // the last storey of its count is the one set back
    let full = h.storeys as usize - 1;
    let top = full as f32 * STOREY;
    let brick = if h.upland { *pal.modern.render } else { [*pal.brick.pale, *pal.brick.terrace_brown, *pal.modern.render, *pal.brick.pale][(h.choice(4) * 4.0) as usize % 4] };
    let dark = *pal.modern.mullion;
    let glass = [*pal.modern.tower_glass, *pal.modern.sky_glass, *pal.modern.green_glass][(h.choice(5) * 3.0) as usize % 3];
    let wall = Wall { col: brick, plinth: Some(shade(brick, 0.72)), frame: dark, sill: shade(brick, 0.82) };
    let rg = Range::rect(-hw, hw, zb, zf);
    let y0 = -k.drop(&rg);
    let len = 2.0 * hw;
    // bays in threes: a window, then two that open on a balcony between them
    let bays = ((len / 0.0132).floor() as usize).max(4);
    let pitch = len / bays as f32;
    let stacked = |b: usize| b % 4 == 1 || b % 4 == 2;
    let pane = |wide: u8| Open::Glazed { glass, cols: wide, rows: 1 };
    let hall = bays / 2 - (bays / 2 % 4 == 1 || bays / 2 % 4 == 2) as usize;
    let (mut front, mut back) = (Vec::new(), Vec::new());
    for b in 0..bays {
        let u = pitch * (b as f32 + 0.5);
        if h.shops {
            let paint = if h.r(20 + b as i32 / 2) < 0.5 { dark } else { *pal.walls.shop_front };
            if b % 2 == 0 && b + 1 < bays {
                front.push(Opening { u: pitch * (b as f32 + 1.0), y: FOOT, w: pitch * 1.7, h: 0.0136, kind: Open::Shop { paint, awning: None } });
            }
        } else if b == hall {
            front.push(Opening { u, y: FOOT, w: 0.009, h: 0.0142, kind: pane(2) });
        } else {
            front.push(window(u, 0, 0.0042, 0.0072, 0.0118, pane(1)));
        }
        // from play distance a stack of balconies is one tall column of glass (below), and what is between them the houses' dark windows
        for s in 1..if k.near() { full } else { 1 } {
            front.push(window(u, s, 0.0018, if stacked(b) { 0.0092 } else { 0.0062 }, 0.0142, pane(1 + stacked(b) as u8)));
        }
        for s in 1..if k.near() || stacked(b) { 1 } else { full } {
            front.push(window(u, s, 0.0042, 0.0062, 0.0108, Open::Sash));
        }
        for s in 0..full {
            back.push(window(u, s, 0.0042, 0.0066, 0.0114, if k.near() { pane(1) } else { Open::Sash }));
        }
    }
    let dep = zf - zb;
    let ends: Vec<Opening> = (1..full).flat_map(|s| [0.3, 0.72].map(|f| window(dep * f, s, 0.0042, 0.0056, 0.0114, pane(1)))).collect();
    k.walls(&rg, y0, top, &wall, [side(&k, &front), side(&k, &ends), side(&k, &back), side(&k, &ends)], true, false);
    flat_roof(&mut k, -hw, hw, zb, zf, top, 0.0026, brick, *pal.modern.gravel);
    // the storey set back
    let (px, pz0, pz1) = (hw - 0.0085, zb + 0.0024, zf - 0.0074);
    let pent = Range::rect(-px, px, pz0, pz1);
    let metal = Wall { col: shade(dark, 1.35), plinth: None, frame: *pal.walls.window_frame, sill: dark };
    let count = ((2.0 * px / 0.0165).floor() as usize).max(2);
    let (count, one) = if k.near() { (count, 0.0112) } else { (1, 2.0 * px - 0.008) };
    let row: Vec<Opening> = (0..count).map(|i| window(2.0 * px * (i as f32 + 0.5) / count as f32, full, 0.0026, one, 0.0138, pane(2))).collect();
    k.walls(&pent, top, top + STOREY, &metal, [side(&k, &row), Side::PLAIN, side(&k, &row), Side::PLAIN], false, false);
    let roof_y = top + STOREY;
    flat_roof(&mut k, -px, px, pz0, pz1, roof_y, 0.0014, metal.col, if h.panels { *pal.modern.felt } else { *pal.modern.gravel });
    if k.far() {
        return;
    }
    // the balconies, a glass front on a dark slab
    let (slab, rail) = (thick(&k, 0.0013), thick(&k, 0.0007));
    let out = 0.0056;
    for b in (0..bays).filter(|b| b % 4 == 1 && b + 1 < bays) {
        let (x0, x1) = (-hw + pitch * b as f32 + 0.0008, -hw + pitch * (b + 2) as f32 - 0.0008);
        if !k.near() {
            k.boxy(x0 + 0.0012, x1 - 0.0012, zf, zf + out * 0.6, STOREY, top - 0.003, shade(glass, 0.92), Some(dark));
            continue;
        }
        for s in 1..full {
            let y = s as f32 * STOREY;
            k.boxy(x0, x1, zf, zf + out, y - slab, y + 0.0004, dark, Some(*pal.modern.cladding_timber));
            k.boxy(x0, x1, zf + out - rail, zf + out, y + 0.0004, y + 0.0062, shade(glass, 1.1), Some(dark));
        }
    }
    if h.panels {
        let mut x = -px + 0.007;
        while x < px - 0.006 {
            sloped_row(&mut k, x, pz0, pz1, roof_y, *pal.modern.solar_panel);
            x += 0.012;
        }
    } else {
        k.boxy(-0.006, 0.006, pz0 + 0.003, pz0 + 0.009, roof_y, roof_y + 0.006, metal.col, Some(t.felt));
    }
    if k.near() {
        // the terrace's rail, and a hedge at the foot of the homes on the ground
        k.boxy(-hw + 0.0006, hw - 0.0006, zf - 0.0012, zf - 0.0006, top + 0.0026, top + 0.0062, shade(glass, 1.1), Some(dark));
    }
    let kerb = d * 0.5 + 0.0038;
    k.patch(-hw, hw, zf, kerb, 0.0032, *pal.ground.shop_pavement);
    if !h.shops {
        for (a, b) in [(-hw, -hw + pitch * hall as f32), (-hw + pitch * (hall + 1) as f32, hw)] {
            k.boxy_on(a + 0.001, b - 0.001, zf + 0.0066, zf + 0.0086, 0.0046, *pal.foliage.hedge, Some(shade(*pal.foliage.hedge, 1.12)));
        }
    }
    k.patch(-hw, hw, h.rear(), zb, 0.0032, *pal.ground.garden);
}

/// Two rows of panels on a flat roof, tilted to the front.
pub(crate) fn sloped_row(k: &mut Kit, x: f32, z0: f32, z1: f32, y: f32, col: crate::old::colour::Rgba) {
    for f in [0.3, 0.72] {
        let z = z0 + (z1 - z0) * f;
        super::sloped(k, x - 0.0052, x + 0.0052, z + 0.0036, y + 0.0008, z - 0.0032, y + 0.0036, col);
    }
}

/// Stepped flats: every storey stands back from the one under it, and the
/// step is a planted terrace, so that the front is a green stair to the
/// south; boards on the walls, deep-set glass under each terrace's edge.
///
/// (What the simulation holds of the 2040s is that ground in towns is at its
/// dearest and that a town rebuilds only to hold more: so flats of a middling
/// height. The steps give each the open ground its house would have had.
/// That is a judgement, not a finding.)
pub(crate) fn stepped_flats(m: &mut Model, site: &Site, h: &Housing, pal: &Palette) {
    let t = Tones::of(pal);
    let mut k = Kit::new(&mut m.solid, site, pal, h.detail, 0.0);
    let (w, d) = h.ground;
    let hw = w * 0.5 - 0.0015;
    let n = h.storeys as usize;
    let (zf, zb) = (d * 0.5 - 0.001, d * 0.5 - 0.0405);
    // it steps back at each of its last four storeys; those under them stand flush
    let steps = (n - 1).min(4);
    let step = 0.0058;
    let face = |s: usize| zf - step * s.saturating_sub(n - 1 - steps) as f32;
    let boards = if h.upland { *pal.modern.cladding_white } else { shade(*pal.modern.cladding_timber, [1.0, 1.1, 0.9][(h.choice(4) * 3.0) as usize % 3]) };
    let edge = shade(*pal.modern.render, 0.97);
    let glass = *pal.modern.green_glass;
    let wall = Wall { col: boards, plinth: None, frame: edge, sill: edge };
    let len = 2.0 * hw;
    let homes = ((len / 0.0195).round() as usize).max(3);
    let unit = len / homes as f32;
    let y0 = -k.drop(&Range::rect(-hw, hw, zb, zf));
    let green = *pal.modern.green_roof;
    for s in 0..n {
        let z = face(s);
        let rg = Range::rect(-hw, hw, zb, z);
        let (ya, yb) = (if s == 0 { y0 } else { s as f32 * STOREY }, (s + 1) as f32 * STOREY);
        let (mut front, mut back) = (Vec::new(), Vec::new());
        for i in 0..homes {
            let u = unit * (i as f32 + 0.5);
            if !k.near() {
                // from play distance a storey is one ribbon of dark glass
                front.push(window(u, s, 0.0032, unit - 0.0004, 0.0118, Open::Sash));
            } else if s == 0 && i % 3 == 1 {
                front.push(door(u - unit * 0.3, h.paint(pal, i), Over::Nothing));
                front.push(window(u + unit * 0.14, 0, 0.0032, 0.0086, 0.0132, Open::Glazed { glass, cols: 2, rows: 1 }));
            } else {
                front.push(window(u, s, 0.0032, 0.0164, 0.0132, Open::Glazed { glass, cols: 3, rows: 1 }));
            }
            back.push(window(u, s, 0.0062, 0.0062, 0.0084, Open::Casement));
        }
        let dep = z - zb;
        let ends = [window(dep * 0.5, s, 0.0062, 0.0056, 0.0084, Open::Casement)];
        // (the right end runs from the front to the back, the left from the back to the front)
        k.walls(&rg, ya, yb, &wall, [side(&k, &front), side(&k, &ends), side(&k, &back), side(&k, &ends)], s == 0, false);
        // the terrace on it, or the last roof
        let next = if s + 1 < n { face(s + 1) } else { zb };
        let lift = yb + 0.0004;
        let col = if s + 1 < n || !h.panels { green } else { t.felt };
        k.quad([k.pt(-hw, lift, z), k.pt(hw, lift, z), k.pt(hw, lift, next), k.pt(-hw, lift, next)], col, glam::Vec3::Y);
        if k.far() {
            continue;
        }
        // the terrace's edge: a pale band that shades the glass under it, and what grows over it
        let b = thick(&k, 0.0012);
        k.boxy(-hw - 0.0006, hw + 0.0006, z - b, z + 0.0012, yb - 0.0022, yb + 0.0026, edge, Some(edge));
        if s + 1 < n && next < z {
            if !k.near() {
                // from play distance the planting is one hedge
                let leaf = pick(&pal.foliage.broadleaf, h.r(160 + s as i32));
                k.boxy(-hw + 0.001, hw - 0.001, z - b - 0.0024, z - b - 0.0002, yb, yb + 0.0062, leaf, Some(shade(leaf, 1.1)));
            }
            for i in 0..if k.near() { homes } else { 0 } {
                if h.r(100 + (s * 17 + i) as i32) < 0.62 {
                    let x = -hw + unit * (i as f32 + 0.5);
                    let leaf = pick(&pal.foliage.broadleaf, h.r(160 + (s * 13 + i) as i32));
                    let wide = unit * (0.22 + 0.2 * h.r(230 + (s * 11 + i) as i32));
                    k.boxy(x - wide, x + wide, z - b - 0.0022, z - b - 0.0002, yb, yb + 0.0052, leaf, Some(shade(leaf, 1.1)));
                }
                if i > 0 {
                    // the screens between one terrace and the next
                    let x = -hw + unit * i as f32;
                    k.boxy(x - 0.0004, x + 0.0004, z - step, z - b, yb, yb + 0.0088, boards, Some(boards));
                }
            }
        }
    }
    if k.far() {
        return;
    }
    let (y, back) = (n as f32 * STOREY + 0.0004, face(n - 1));
    if h.panels {
        let mut x = -hw + 0.008;
        while x < hw - 0.006 {
            sloped_row(&mut k, x, zb, back - 0.002, y, *pal.modern.solar_panel);
            x += 0.0125;
        }
    } else {
        k.boxy(-0.0065, 0.0065, zb + 0.002, zb + 0.0085, y, y + 0.0062, edge, Some(t.felt));
    }
    k.patch(-hw, hw, h.rear(), zb, 0.0032, *pal.ground.garden);
}
