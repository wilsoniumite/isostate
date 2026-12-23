//! The narrow houses in rows that middling ground carries from 1960: over
//! garages, and later with their gables to the street.

use super::{door, end_windows, side, window, Housing};
use crate::old::colour::{pick, shade};
use crate::old::forms::{flat_roof, thick, Tones};
use crate::old::kit::{End, Kit, Open, Opening, Over, Range, RoofSpec, Side, Wall, FOOT, STOREY};
use crate::old::palette::Palette;
use crate::old::site::{Model, Site};

/// How wide a house of these rows is: half a terrace's.
pub(crate) const NARROW: f32 = 0.0245;

/// The yards or gardens behind a row, a fence between each and the next.
pub(crate) fn gardens_behind(k: &mut Kit, h: &Housing, hw: f32, unit: f32, homes: usize, zb: f32) {
    let rear = h.rear();
    k.patch(-hw, hw, rear, zb, 0.0034, *k.pal.ground.garden);
    if !k.near() {
        return;
    }
    let fence = *k.pal.timber.fence;
    for i in 0..=homes {
        let x = (-hw + unit * i as f32).clamp(-hw + 0.0006, hw - 0.0006);
        k.low_wall((x, rear + 0.0004), (x, zb), 0.0058, 0.0008, fence);
        if i < homes {
            k.patch(x + 0.002, x + unit - 0.002, zb - 0.0042, zb, 0.0042, *k.pal.ground.garden_path);
        }
    }
    k.low_wall((-hw, rear + 0.0004), (hw, rear + 0.0004), 0.0058, 0.0008, fence);
}

/// A row of narrow houses, each over its garage: the garage and the front
/// door below, a room's width of window above with a panel under it, and
/// every other house a step forward. To 1971 under flat roofs behind white
/// fascias, after it under shallow tiled ones.
pub(crate) fn garage_row(m: &mut Model, site: &Site, h: &Housing, pal: &Palette) {
    let t = Tones::of(pal);
    let mut k = Kit::new(&mut m.solid, site, pal, h.detail, 0.0);
    let (w, d) = h.ground;
    let homes = ((w / NARROW).round() as usize).max(3);
    let hw = w * 0.5 - 0.0008;
    let unit = 2.0 * hw / homes as f32;
    let (zf, zb) = (d * 0.5 - 0.0095, d * 0.5 - 0.0345);
    let n = h.storeys as usize;
    let top = n as f32 * STOREY;
    let brick = if h.upland { *pal.modern.render } else if h.choice(4) < 0.5 { *pal.brick.pale } else { pal.brick.terrace(h.choice(1)) };
    let wall = Wall { col: brick, plinth: None, frame: *pal.walls.window_frame, sill: *pal.walls.window_frame };
    let flat = h.built < 1972;
    // what hangs under the windows: the row's own, and the same along it
    let hung = [t.cladding_white, *pal.roofs.tile_dark, *pal.modern.cladding_timber, t.accents[1]][(h.choice(7) * 4.0) as usize % 4];
    let tile = if h.upland { *pal.slate.house } else { shade(*pal.roofs.tile_dark, 0.86) };
    // from play distance the houses' own dark glass: the bright one is specks there
    let glass = if k.near() { *pal.modern.curtain_glass } else { *pal.glass.window };
    let mut fronts = Vec::new();
    for i in 0..homes {
        let (x0, x1) = (-hw + unit * i as f32, -hw + unit * (i + 1) as f32);
        let z = zf - if i % 2 == 0 { 0.0 } else { 0.0034 };
        fronts.push(z);
        let rg = Range::rect(x0, x1, zb, z);
        let y0 = -k.drop(&rg);
        let paint = h.paint(pal, i);
        let mut front = vec![Opening { u: unit * 0.34, y: 0.001, w: 0.0108, h: 0.0124, kind: Open::Leaves { paint: if h.r(20 + i as i32) < 0.6 { t.cladding_white } else { shade(paint, 1.15) }, round: false } }, door(unit * 0.8, paint, Over::Nothing)];
        let mut back = vec![door(unit * 0.28, shade(paint, 0.95), Over::Nothing), window(unit * 0.68, 0, 0.0058, 0.0088, 0.0086, Open::Casement)];
        for s in 1..n {
            let wide = unit * if s == 1 { 0.74 } else { 0.56 };
            front.push(window(unit * 0.5, s, 0.0074, wide, 0.0082, Open::Glazed { glass, cols: 3, rows: 1 }));
            back.push(window(unit * 0.3, s, 0.0068, 0.0058, 0.0078, Open::Casement));
            back.push(window(unit * 0.7, s, 0.0068, 0.0058, 0.0078, Open::Casement));
        }
        let ends = end_windows(z - zb, 0, n, Open::Casement);
        let right = if i + 1 == homes { side(&k, &ends) } else if i % 2 == 0 { Side::PLAIN } else { Side::NONE };
        let left = if i == 0 { side(&k, &ends) } else if i % 2 == 0 { Side::PLAIN } else { Side::NONE };
        k.walls(&rg, y0, top, &wall, [side(&k, &front), right, side(&k, &back), left], true, !flat);
        if !k.far() {
            for s in 1..n {
                let y = s as f32 * STOREY;
                k.strip(&rg, 0, 0.0012, unit - 0.0012, y - 0.0014, y + 0.0066, 0.0008, hung);
            }
        }
        if flat {
            flat_roof(&mut k, x0, x1, zb, z, top, 0.0022, shade(t.felt, 1.15), t.felt);
            if !k.far() {
                // the white board along the front of it
                k.strip(&rg, 0, 0.0, unit, top - 0.0018, top + 0.0022, 0.0008, t.cladding_white);
            }
        } else {
            k.roof(&rg, &RoofSpec { h: top, rise: (z - zb) * 0.24, eaves: 0.0024, verge: 0.0007, ends: [End::Gable, End::Gable], col: tile, gable: brick, thick: 0.0011 });
        }
        if k.near() {
            // the slab over the door
            let ph = FOOT + 0.0134;
            k.boxy(x0 + unit * 0.62, x1 - 0.0008, z, z + 0.003, ph, ph + 0.001, t.concrete, Some(t.concrete));
        }
    }
    if k.far() {
        return;
    }
    // the forecourt: a drive to every garage, and grass between
    let kerb = d * 0.5 + 0.0038;
    for i in 0..homes {
        let x = -hw + unit * i as f32;
        k.patch(x, x + unit, fronts[i], kerb, 0.0032, if k.near() { *pal.ground.garden } else { t.tarmac_light });
        if k.near() {
            k.patch(x + 0.0008, x + unit * 0.66, fronts[i], kerb, 0.0038, t.tarmac_light);
            k.patch(x + unit * 0.7, x + unit * 0.9, fronts[i], kerb, 0.0038, *pal.ground.garden_path);
        }
    }
    gardens_behind(&mut k, h, hw, unit, homes, zb);
}

/// A row of narrow houses of the new century, every one with its gable to
/// the street and a room behind a tall window in it, so that the row's
/// skyline is a saw. The top storey of its count is the one in the roof.
pub(crate) fn gable_row(m: &mut Model, site: &Site, h: &Housing, pal: &Palette) {
    let mut k = Kit::new(&mut m.solid, site, pal, h.detail, 0.0);
    let (w, d) = h.ground;
    let homes = ((w / NARROW).round() as usize).max(3);
    let hw = w * 0.5 - 0.0008;
    let unit = 2.0 * hw / homes as f32;
    let (zf, zb) = (d * 0.5 - 0.0052, d * 0.5 - 0.0322);
    let dep = zf - zb;
    let full = h.storeys as usize - 1;
    let top = full as f32 * STOREY + 0.0058;
    let rise = unit * 0.5 * 1.24;
    let bricks = if h.upland { [*pal.stone.upland_farm[0], *pal.walls.limewash] } else { [*pal.brick.pale, pal.brick.terrace(h.choice(1))] };
    let main = bricks[(h.choice(4) < 0.4) as usize];
    let slate = if h.choice(8) < 0.7 { *pal.slate.town } else { *pal.roofs.tile_dark };
    let glass = *pal.modern.tower_glass;
    let frame = *pal.modern.mullion;
    for i in 0..homes {
        let (x0, x1) = (-hw + unit * i as f32, -hw + unit * (i + 1) as f32);
        let rg = Range::rect(x0, x1, zb, zf);
        let y0 = -k.drop(&rg);
        // one house in five is of another brick
        let col = if h.r(30 + i as i32) < 0.2 { shade(main, 0.88) } else { main };
        let wall = Wall { col, plinth: None, frame, sill: shade(col, 0.8) };
        let u = |f: f32| unit * if i % 2 == 0 { f } else { 1.0 - f };
        let mut front = vec![door(u(0.76), h.paint(pal, i), Over::Nothing), window(u(0.34), 0, 0.0036, 0.0084, 0.0122, Open::Glazed { glass, cols: 2, rows: 1 })];
        let mut back = vec![Opening { u: unit * 0.5, y: FOOT, w: unit * 0.62, h: 0.0134, kind: Open::Glazed { glass, cols: 3, rows: 1 } }];
        for s in 1..full {
            for f in [0.3, 0.72] {
                front.push(window(u(f), s, 0.0034, 0.0056, 0.0128, Open::Glazed { glass, cols: 1, rows: 1 }));
                back.push(window(unit - u(f), s, 0.005, 0.0056, 0.0108, Open::Glazed { glass, cols: 1, rows: 1 }));
            }
        }
        let ends = end_windows(dep, 0, full, Open::Casement);
        let right = if i + 1 == homes { side(&k, &ends) } else { Side::NONE };
        let left = if i == 0 { side(&k, &ends) } else { Side::NONE };
        k.walls(&rg, y0, top, &wall, [side(&k, &front), right, side(&k, &back), left], true, false);
        let roof = Range { cx: (x0 + x1) * 0.5, cz: (zb + zf) * 0.5, len: dep, dep: unit, turn: 3 };
        k.roof(&roof, &RoofSpec { h: top, rise, eaves: 0.0, verge: 0.0008, ends: [End::Gable, End::Gable], col: slate, gable: col, thick: 0.0011 });
        if k.far() {
            continue;
        }
        // the tall window of the room in the gable
        let (g0, g1) = (top - 0.0034, top + rise * 0.5);
        let g = 0.0034;
        if k.near() {
            k.strip(&rg, 0, unit * 0.5 - g - 0.0006, unit * 0.5 + g + 0.0006, g0 - 0.0006, g1 + 0.0006, 0.0006, frame);
        }
        k.strip(&rg, 0, unit * 0.5 - g, unit * 0.5 + g, g0, g1, 0.0012, glass);
        if h.panels {
            // on the slope that looks to the right
            let up = |f: f32| (x1 - unit * 0.5 * f, top + rise * f + 0.0011);
            let ((xa, ya), (xb, yb)) = (up(0.16), up(0.84));
            let (za, zc) = (zb + dep * 0.12, zb + dep * 0.78);
            let p = [k.pt(xa, ya, zc), k.pt(xa, ya, za), k.pt(xb, yb, za), k.pt(xb, yb, zc)];
            k.quad(p, *pal.modern.solar_panel, glam::Vec3::Y);
        }
        if k.near() && i % 2 == 0 {
            // a gutter's down pipe on every second party wall
            let t = thick(&k, 0.0006);
            k.strip(&rg, 0, 0.0004, 0.0004 + t, FOOT, top, 0.0009, frame);
        }
    }
    if k.far() {
        return;
    }
    // before the doors a strip of paving with a bed to each house
    let kerb = d * 0.5 + 0.0038;
    k.patch(-hw, hw, zf, kerb, 0.0032, *pal.ground.shop_pavement);
    for i in 0..homes {
        let x = -hw + unit * i as f32;
        let c = x + unit * if i % 2 == 0 { 0.34 } else { 0.66 };
        k.boxy_on(c - 0.0055, c + 0.0055, zf + 0.0016, zf + 0.0042, 0.0048, *pal.foliage.hedge, Some(shade(pick(&pal.foliage.broadleaf, h.r(50 + i as i32)), 0.92)));
    }
    gardens_behind(&mut k, h, hw, unit, homes, zb);
}
