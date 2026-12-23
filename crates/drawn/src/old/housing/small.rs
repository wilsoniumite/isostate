//! The low, spread kinds of cheap ground from 1919: the row of cottages in
//! gardens, the bungalow with its veranda, and the bungalow of cast panels.

use super::{door, gardens, side, sloped, window, Housing};
use crate::old::colour::shade;
use crate::old::kit::{End, Kit, Open, Over, Range, RoofSpec, Side, Wall, FOOT, STOREY};
use crate::old::palette::Palette;
use crate::old::site::{Model, Site};
use crate::old::trees::hedge_tree;

/// A small tree at a place in the garden: at every level, as the houses' are.
pub(crate) fn tree(m: &mut Model, site: &Site, h: &Housing, x: f32, z: f32, n: i32, pal: &Palette) {
    hedge_tree(&mut m.green, &site.moved(site.at(x, z), 0.0), 0.25 + 0.1 * h.r(n), h.r(n + 1) * 3.0, h.r(n + 2) * 6.0, pal);
}

/// Four to six cottages under one broad low roof: washed walls, the two end
/// houses turned with their gables to the road, the doors between them in
/// pairs, a hedge round every garden.
pub(crate) fn cottage_row(m: &mut Model, site: &Site, h: &Housing, pal: &Palette) {
    let (w, d) = h.ground;
    for (i, x) in [-0.36f32, 0.1, 0.38].into_iter().enumerate() {
        if h.r(90 + i as i32) < 0.65 {
            tree(m, site, h, x * w, h.rear() + 0.008, 100 + 5 * i as i32, pal);
        }
    }
    let mut k = Kit::new(&mut m.solid, site, pal, h.detail, 0.0);
    let homes = ((w / 0.036).round() as usize).clamp(4, 6);
    let hw = w * 0.5 - 0.006;
    let unit = 2.0 * hw / homes as f32;
    let (zf, zb) = (d * 0.5 - 0.0165, d * 0.5 - 0.0405);
    let dep = zf - zb;
    let wall = h.washed(pal);
    let tile = h.tile(pal);
    // the eaves come down to the heads of the upper windows
    let top = 2.0 * STOREY - 0.0052;
    let body = Range::rect(-hw, hw, zb, zf);
    let y0 = -k.drop(&body);
    let (mut front, mut back) = (Vec::new(), Vec::new());
    let mut doors = Vec::new();
    for i in 1..homes - 1 {
        // doors in pairs either side of a party wall
        let at = |f: f32| unit * (i as f32 + if i % 2 == 1 { f } else { 1.0 - f });
        front.push(door(at(0.82), h.paint(pal, i), Over::Nothing));
        doors.push(-hw + at(0.82));
        front.push(window(at(0.34), 0, 0.0062, 0.0112, 0.0078, Open::Casement));
        front.push(window(at(0.34), 1, 0.0044, 0.0084, 0.0066, Open::Casement));
        front.push(window(at(0.82), 1, 0.0044, 0.0048, 0.0066, Open::Casement));
    }
    for i in 0..homes {
        let at = |f: f32| unit * (i as f32 + if i % 2 == 0 { f } else { 1.0 - f });
        back.push(door(at(0.24), shade(*pal.timber.door, 1.1), Over::Nothing));
        back.push(window(at(0.68), 0, 0.0064, 0.0084, 0.0076, Open::Casement));
        back.push(window(at(0.24), 1, 0.0044, 0.0052, 0.0066, Open::Casement));
        back.push(window(at(0.68), 1, 0.0044, 0.0076, 0.0066, Open::Casement));
    }
    // the end houses have their doors at the side
    let ends = [door(dep * 0.4, h.paint(pal, 9), Over::Hood), window(dep * 0.72, 0, 0.0064, 0.005, 0.0076, Open::Casement), window(dep * 0.5, 1, 0.0044, 0.0052, 0.0066, Open::Casement)];
    // the end cottages stand forward: the front between them is all that shows of the range's
    let ew = unit * 0.92;
    k.walls(&body, y0, top, &wall, [side(&k, &front), side(&k, &ends), side(&k, &back), side(&k, &ends)], true, true);
    let rise = dep * 0.5 * 0.98;
    let spec = RoofSpec { h: top, rise, eaves: 0.0034, verge: 0.002, ends: [End::HalfHip, End::HalfHip], col: tile, gable: wall.col, thick: 0.0014 };
    k.roof(&body, &spec);
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = if s < 0.0 { (-hw, -hw + ew) } else { (hw - ew, hw) };
        let wing = Range::rect(x0, x1, zf - 0.004, zf + 0.0056);
        let ops = [window(ew * 0.5, 0, 0.006, 0.0132, 0.0082, Open::Casement), window(ew * 0.5, 1, 0.0044, 0.0104, 0.0068, Open::Casement)];
        k.walls(&wing, y0, top, &wall, [side(&k, &ops), Side::PLAIN, Side::NONE, Side::PLAIN], true, true);
        let gable = ew * 0.5 * 0.86;
        let roof = Range { cx: (x0 + x1) * 0.5, cz: zf + 0.0008, len: 0.0096, dep: ew, turn: 3 };
        k.roof(&roof, &RoofSpec { h: top, rise: gable, ends: [End::Gable, End::Valley(gable.min(rise) / rise * dep * 0.5 - 0.004)], ..spec });
    }
    // a gablet over every pair of doors
    if !k.far() {
        for pair in doors.chunks(2) {
            if let [a, b] = pair {
                k.gablet(&body, &spec, (a + b) * 0.5, unit * 0.62, 1.0, &wall, false);
                let ph = FOOT + 0.0138;
                k.boxy(a.min(*b) - 0.0038, a.max(*b) + 0.0038, zf, zf + 0.0042, ph, ph + 0.0018, tile, Some(shade(tile, 1.04)));
            }
        }
        for b in (1..homes).step_by(2) {
            let x = -hw + unit * b as f32;
            k.stack(x, (zf + zb) * 0.5 - 0.0016, 0.0094, 0.006, top + rise * 0.6, top + rise + 0.0058, *pal.brick.chimney, 4);
        }
    }
    let mut paths = doors;
    paths.extend([-w * 0.5 + 0.0034, w * 0.5 - 0.0034]);
    let px = w * 0.5 - 0.0008;
    gardens(&mut k, h, -px, px, zb, zf, &paths, Some((*pal.foliage.hedge, 0.0052, 0.0024)));
    if k.near() {
        // the hedges between the gardens behind, and a row dug for vegetables
        for i in 1..homes {
            let x = -hw + unit * i as f32;
            k.low_wall((x, h.rear() + 0.002), (x, zb - 0.001), 0.0044, 0.0016, *pal.foliage.hedge);
            k.patch(x - unit * 0.7, x - unit * 0.3, h.rear() + 0.003, h.rear() + 0.0075, 0.0042, *pal.ground.garden_bed);
        }
    }
}

/// A bungalow of between the wars: square and low under a steep hipped roof
/// of tile, a gabled bay at one side of its front and a veranda along the rest.
pub(crate) fn veranda_bungalow(m: &mut Model, site: &Site, h: &Housing, pal: &Palette) {
    let (w, d) = h.ground;
    let left = h.r(10) < 0.5;
    let s = if left { -1.0f32 } else { 1.0 };
    tree(m, site, h, -s * w * 0.34, h.rear() + 0.008, 100, pal);
    let mut k = Kit::new(&mut m.solid, site, pal, h.detail, 0.0);
    let hw = (w * 0.5 - 0.007).min(0.021);
    let (zf, zb) = (d * 0.5 - 0.0155, d * 0.5 - 0.0405);
    let dep = zf - zb;
    let wall = h.washed(pal);
    let tile = h.tile(pal);
    let top = STOREY * 0.94;
    let body = Range::rect(-hw, hw, zb, zf);
    let y0 = -k.drop(&body);
    let bw = 0.0165;
    let bx = s * (hw - bw * 0.5);
    let dx = -s * 0.002;
    let front = [door(hw + dx, h.paint(pal, 0), Over::Nothing), window(hw - s * 0.0125, 0, 0.0058, 0.0088, 0.0076, Open::Casement)];
    let ends = [window(dep * 0.3, 0, 0.0062, 0.0062, 0.0078, Open::Casement), window(dep * 0.72, 0, 0.0062, 0.0062, 0.0078, Open::Casement)];
    let back = [door(hw - 0.002, shade(*pal.timber.door, 1.1), Over::Nothing), window(hw * 0.42, 0, 0.0062, 0.0084, 0.0078, Open::Casement), window(hw * 1.58, 0, 0.0062, 0.0084, 0.0078, Open::Casement)];
    k.walls(&body, y0, top, &wall, [side(&k, &front), side(&k, &ends), side(&k, &back), side(&k, &ends)], true, true);
    let rise = dep * 0.5 * 0.95;
    let spec = RoofSpec { h: top, rise, eaves: 0.0036, verge: 0.0022, ends: [End::Hip, End::Hip], col: tile, gable: wall.col, thick: 0.0014 };
    k.roof(&body, &spec);
    // the gabled bay
    let bay = Range::rect(bx - bw * 0.5, bx + bw * 0.5, zf - 0.003, zf + 0.0058);
    let ops = [window(bw * 0.5, 0, 0.0056, 0.0112, 0.0088, Open::Casement)];
    k.walls(&bay, y0, top, &wall, [side(&k, &ops), Side::PLAIN, Side::NONE, Side::PLAIN], true, true);
    let gable = bw * 0.5 * 0.92;
    let roof = Range { cx: bx, cz: zf + 0.0014, len: 0.0088, dep: bw, turn: 3 };
    k.roof(&roof, &RoofSpec { rise: gable, ends: [End::Gable, End::Valley(gable / rise * dep * 0.5 - 0.003)], ..spec });
    if !k.far() {
        // the veranda: its roof one slope from the eaves, on posts
        let (a, b) = if left { (bx + bw * 0.5, hw + 0.002) } else { (-hw - 0.002, bx - bw * 0.5) };
        sloped(&mut k, a, b, zf + 0.0064, top - 0.0036, zf + 0.0002, top + 0.0006, shade(tile, 0.94));
        k.patch(a, b, zf, zf + 0.006, FOOT + 0.0014, *pal.timber.planks);
        if k.near() {
            let white = *pal.walls.window_frame;
            let g = k.ground((a + b) * 0.5, zf + 0.0056);
            for i in 0..4 {
                let x = a + 0.0008 + (b - a - 0.0016) * i as f32 / 3.0;
                k.boxy(x - 0.0005, x + 0.0005, zf + 0.0052, zf + 0.0062, g, top - 0.0034, white, None);
            }
            // the boards in the gable
            let y = top + 0.0006;
            k.strip(&bay, 0, 0.0016, bw - 0.0016, y, y + 0.0009, 0.0006, *pal.timber.house_frame);
        }
        k.stack(-s * hw * 0.42, (zf + zb) * 0.5, 0.0062, 0.0056, top + rise * 0.5, top + rise + 0.0052, *pal.brick.chimney, 2);
    }
    let px = w * 0.5 - 0.0008;
    gardens(&mut k, h, -px, px, zb, zf, &[dx], Some((*pal.foliage.hedge, 0.0048, 0.0022)));
    if k.near() {
        k.patch(-s * (px - 0.0095), -s * (px - 0.0035), h.rear() + 0.003, zb - 0.003, 0.0042, *pal.ground.garden_bed);
    }
}

/// A bungalow of panels cast or pressed in a works and bolted together in a
/// day: one storey, a shallow roof of grey sheet, wide metal windows that
/// turn its corners, a flue, and a shed beside it. They stand in open grass,
/// and are the same in the hills as in the lowland, as works send them.
pub(crate) fn panel_bungalow(m: &mut Model, site: &Site, h: &Housing, pal: &Palette) {
    let mut k = Kit::new(&mut m.solid, site, pal, h.detail, 0.0);
    let (w, d) = h.ground;
    let hw = 0.0158f32.min(w * 0.5 - 0.005);
    let (zf, zb) = (d * 0.5 - 0.0095, d * 0.5 - 0.0290);
    let dep = zf - zb;
    let col = [*pal.modern.cladding_white, *pal.walls.sage, *pal.walls.cream][(h.choice(6) * 3.0) as usize % 3];
    let wall = Wall { col, plinth: Some(shade(*pal.modern.concrete, 0.8)), frame: *pal.walls.window_frame, sill: *pal.modern.concrete };
    let top = STOREY * 0.8;
    let body = Range::rect(-hw, hw, zb, zf);
    let y0 = -k.drop(&body);
    let len = 2.0 * hw;
    let wide = Open::Casement;
    let front = [window(0.0062, 0, 0.0056, 0.0092, 0.0072, wide), door(hw, h.paint(pal, 0), Over::Nothing), window(len - 0.0062, 0, 0.0056, 0.0092, 0.0072, wide)];
    // (the windows at the corners go on round them)
    let (right, left) = ([window(0.0044, 0, 0.0056, 0.0062, 0.0072, wide)], [window(dep - 0.0044, 0, 0.0056, 0.0062, 0.0072, wide)]);
    let back = [window(len * 0.26, 0, 0.0056, 0.0092, 0.0072, wide), door(len * 0.62, h.paint(pal, 1), Over::Nothing)];
    k.walls(&body, y0, top, &wall, [side(&k, &front), side(&k, &right), side(&k, &back), side(&k, &left)], true, false);
    // (weathered grey: a pale one loses its edge against pale walls)
    let sheet = shade(*pal.modern.shed_roof, 0.68);
    k.roof(&body, &RoofSpec { h: top, rise: 0.0034, eaves: 0.0018, verge: 0.0012, ends: [End::Gable, End::Gable], col: sheet, gable: col, thick: 0.0011 });
    if k.far() {
        return;
    }
    if k.near() {
        let ph = FOOT + 0.0134;
        k.boxy(-0.0042, 0.0042, zf, zf + 0.0034, ph - 0.0006, ph + 0.0012, *pal.modern.concrete, Some(*pal.modern.concrete));
    }
    k.stack(hw * 0.36, (zf + zb) * 0.5, 0.0026, 0.0026, top, top + 0.0095, *pal.modern.concrete, 0);
    // the shed, of the same sheet
    let (sx0, sx1) = (hw - 0.0085, hw + 0.0005);
    let (sz0, sz1) = (h.rear() + 0.002, h.rear() + 0.0078);
    k.boxy_on(sx0, sx1, sz0, sz1, 0.0092, shade(sheet, 1.2), Some(sheet));
    if k.near() {
        // the joints between the panels, on the long sides
        let joint = shade(col, 0.86);
        for u in [0.0116, len - 0.0116] {
            k.strip(&body, 0, u - 0.0003, u + 0.0003, FOOT, top - 0.0004, 0.0005, joint);
        }
        let g = k.ground(sx0, sz1);
        let dark = *pal.timber.door;
        let p = [k.pt(sx0 + 0.003, g, sz1 + 0.0006), k.pt(sx0 + 0.0062, g, sz1 + 0.0006), k.pt(sx0 + 0.0062, g + 0.0078, sz1 + 0.0006), k.pt(sx0 + 0.003, g + 0.0078, sz1 + 0.0006)];
        let out = k.dir(0.0, 0.0, 1.0);
        k.quad(p, dark, out);
        k.patch(-hw + 0.001, hw - 0.012, h.rear() + 0.002, h.rear() + 0.0088, 0.0042, *pal.ground.garden_bed);
    }
    let px = w * 0.5 - 0.0008;
    gardens(&mut k, h, -px, px, zb, zf, &[0.0], None);
}
