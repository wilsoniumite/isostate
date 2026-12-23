use glam::Vec3;

use crate::old::colour::shade;
use crate::old::houses::roof::Cover;
use crate::old::kit::{Detail, End, Kit, Open, Opening, Range, RoofSpec, Side, Wall};
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::scale::STOREY;
use crate::old::site::Site;

/// A market cross on its steps, in the middle of a small town's market
/// place. From far off its shaft alone; close to it has a second step and
/// a knop under its head.
pub fn market_cross(solid: &mut MeshBuf, site: &Site, detail: Detail, pal: &Palette) {
    let m = site.origin;
    let stone = *pal.stone.market_cross;
    if detail == Detail::Far {
        solid.beam(m, m + Vec3::Y * 0.03, 0.0035, stone);
        return;
    }
    solid.block(m, 0.016, 0.016, 0.004, site.yaw, stone, Some(stone), 0.0);
    let near = detail == Detail::Near;
    let foot = if near { 0.0064 } else { 0.0 };
    if near {
        solid.block(m + Vec3::Y * 0.004, 0.0105, 0.0105, 0.0024, site.yaw, shade(stone, 0.94), Some(stone), 0.0);
    }
    solid.beam(m + Vec3::Y * foot, m + Vec3::Y * 0.03, if near { 0.0028 } else { 0.0035 }, stone);
    let q = site.turn();
    solid.beam(m + q * Vec3::new(-0.006, 0.024, 0.0), m + q * Vec3::new(0.006, 0.024, 0.0), if near { 0.0026 } else { 0.003 }, stone);
    if near {
        solid.block(m + Vec3::Y * 0.0188, 0.0044, 0.0044, 0.0016, site.yaw, shade(stone, 0.9), Some(stone), 0.0);
    }
}

/// How high the arcade under a market hall is, and the room over it: a storey.
pub(crate) const ARCADE: f32 = 0.0135;

/// A market hall in the middle of a big town's market place: an open arcade
/// of stone arches with a room of one storey over it, under tile.
pub fn market_hall(solid: &mut MeshBuf, site: &Site, detail: Detail, pal: &Palette) {
    let mut k = Kit::new(solid, site, pal, detail, 0.0);
    let (len, dep) = (0.044, 0.03);
    let rg = Range::rect(-len * 0.5, len * 0.5, -dep * 0.5, dep * 0.5);
    let (stone, wash) = (*pal.stone.church, *pal.walls.market_hall);
    let frame = *pal.walls.window_frame;
    let lie = Cover::Tile.lie();
    let top = ARCADE + STOREY;
    // the arcade: three arches to each long side and two to each end, the market under them in shadow
    let dark = shade(*pal.smoke.soot, 1.3);
    let arches = |n: usize, len: f32| -> Vec<Opening> { (0..n).map(|i| Opening { u: len * (i as f32 + 0.5) / n as f32, y: 0.0, w: len / n as f32 - 0.0036, h: ARCADE - 0.0026, kind: Open::Mouth { within: dark, round: true } }).collect() };
    let (long, short) = (arches(3, len), arches(2, dep));
    let piers = Wall { col: stone, plinth: None, frame, sill: stone };
    k.walls(&rg, -k.drop(&rg), ARCADE, &piers, [Side::free(&long), Side::free(&short), Side::free(&long), Side::free(&short)], true, false);
    // the room over it
    let windows = |n: usize, len: f32| -> Vec<Opening> { (0..n).map(|i| Opening { u: len * (i as f32 + 0.5) / n as f32, y: ARCADE + 0.0072, w: 0.0062, h: 0.0078, kind: Open::Sash }).collect() };
    let (long, short) = (windows(3, len), windows(2, dep));
    let room = Wall { col: wash, plinth: None, frame, sill: *pal.stone.sill };
    k.walls(&rg, ARCADE, top, &room, [Side::free(&long), Side::free(&short), Side::free(&long), Side::free(&short)], false, true);
    if !k.far() {
        // the string course where the room sits on the arcade
        for i in 0..4 {
            let l = if i % 2 == 0 { len } else { dep };
            k.strip(&rg, i, 0.0, l, ARCADE - 0.0007, ARCADE + 0.0007, 0.0006, shade(stone, 1.05));
        }
    }
    k.roof(&rg, &RoofSpec { h: top, rise: 0.014, eaves: lie.eaves, verge: lie.verge, ends: [End::Hip, End::Hip], col: *pal.roofs.tile_dark, gable: wash, thick: lie.thick });
}
