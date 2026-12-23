//! What a lorry carries, and how it lies on a bed.

use super::rig::Rig;
use crate::old::colour::{shade, Rgba};
use crate::old::hash::Seed;
use crate::old::palette::Palette;

/// What a loose or a stacked load is, for its colour: the goods the works'
/// yards tell apart (`works::site`), and the rest of each kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stuff {
    Coal,
    Ironstone,
    Clay,
    Stone,
    Metal,
    Bricks,
    /// machines and the like, in crates
    Crated,
}

impl Stuff {
    pub(crate) fn colour(self, pal: &Palette) -> Rgba {
        match self {
            Stuff::Coal => *pal.goods.coal,
            Stuff::Ironstone => *pal.ground.spoil_ironstone,
            Stuff::Clay => *pal.ground.spoil_clay,
            Stuff::Stone => *pal.stone.limestone,
            // (blue-grey, and light: as dark as plate it is taken for coal from the play distance)
            Stuff::Metal => shade(*pal.vehicles.engine_jacket, 1.25),
            Stuff::Bricks => *pal.goods.bricks,
            Stuff::Crated => *pal.timber.planks,
        }
    }
}

/// What a lorry carries, by how the good is kept: the rule the works' yards
/// go by (`works::site::Keep`), so that what lies in a heap in a yard lies in
/// a heap on the lorry that takes it away.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Load {
    Empty,
    Bulk(Stuff),
    Stacked(Stuff),
    Timber,
    /// what is kept under a roof goes in boxes, or under cover
    Boxes,
    Liquid,
}

impl Load {
    pub fn label(self) -> &'static str {
        match self {
            Load::Empty => "empty",
            Load::Bulk(Stuff::Coal) => "coal",
            Load::Bulk(_) => "loose stuff",
            Load::Stacked(Stuff::Bricks) => "bricks",
            Load::Stacked(Stuff::Metal) => "metal",
            Load::Stacked(_) => "crated machines",
            Load::Timber => "timber",
            Load::Boxes => "boxes",
            Load::Liquid => "a liquid",
        }
    }
}

/// A load as it is seen from far off, on an open lorry: how high it stands of
/// the room there is, its flanks and its top.
pub(crate) fn plain(load: Load, paint: Rgba, pal: &Palette) -> (f32, Rgba, Rgba) {
    let (planks, logs, bright) = (*pal.timber.planks, *pal.timber.logs, *pal.vehicles.brightwork);
    match load {
        Load::Empty => (0.16, paint, *pal.timber.boards),
        Load::Bulk(s) => (0.55, paint, s.colour(pal)),
        Load::Stacked(s) => (0.58, s.colour(pal), s.colour(pal)),
        Load::Timber => (0.8, logs, logs),
        Load::Boxes => (0.72, shade(planks, 0.6), shade(planks, 0.6)),
        Load::Liquid => (0.95, bright, bright),
    }
}

/// A lorry's bed: where it begins and ends, the height of its boards, half its width.
#[derive(Clone, Copy)]
pub(crate) struct Bed {
    pub x: (f32, f32),
    pub y: f32,
    pub w: f32,
    /// how high above its boards a load may stand
    pub room: f32,
}

/// The bed with what stands on it, on an open lorry: its sides are up round
/// a loose load, down under a stack, and a liquid is in a tank.
pub(crate) fn laden(r: &mut Rig, bed: Bed, load: Load, paint: Rgba, seed: Seed, pal: &Palette) {
    let Bed { x, y, w, room } = bed;
    let boards = *pal.timber.boards;
    let len = x.1 - x.0;
    // the frame of the bed, and its boards
    r.slab(0.0, x, (y - 1.6, y), w, paint, boards);
    match load {
        Load::Empty => {
            // the headboard, and close to the seams between the boards
            r.slab(0.0, (x.1 - 1.4, x.1), (y, y + 4.0), w, paint, paint);
            if r.near() {
                let n = (len / 4.0).round() as usize;
                for i in 1..n {
                    let a = x.0 + (len - 1.4) * i as f32 / n as f32;
                    r.lid((a - 0.25, a + 0.25), w - 0.5, y, shade(boards, 0.72));
                }
            }
        }
        Load::Bulk(stuff) => {
            let side = 4.2;
            r.slab(0.0, x, (y, y + side), w, paint, shade(stuff.colour(pal), 0.8));
            r.heap((x.0 + 0.8, x.1 - 0.8), y + side - 0.1, w - 0.8, (room - side).min(5.0), stuff.colour(pal));
            if r.near() {
                ribs(r, x, (y, y + side), w, 6.5, shade(paint, 0.8));
            }
        }
        Load::Stacked(stuff) => {
            let col = stuff.colour(pal);
            // on bearers across the bed, in lots with a gap between
            let lots = ((len / 13.0).round() as usize).max(2);
            let pitch = (len - 1.0) / lots as f32;
            for i in 0..lots {
                let a = x.0 + 0.5 + pitch * i as f32;
                let h = room * 0.62 * [1.0, 0.8, 0.92][(i + (seed.u * 3.0) as usize) % 3];
                let c = shade(col, [1.0, 0.9, 1.08][(i + (seed.v * 3.0) as usize) % 3]);
                r.slab(0.0, (a + 0.5, a + pitch - 0.5), (y, y + h), w - 0.9, c, c);
                if r.near() {
                    // the courses of the stack, and the chain that holds it down
                    for f in [0.36, 0.7] {
                        r.flanks((a + 0.5, a + pitch - 0.5), (y + h * f, y + h * f + 0.45), w - 0.9, shade(c, 0.72));
                    }
                }
            }
        }
        Load::Timber => {
            let bark = *pal.timber.logs;
            let cut = *pal.timber.planks;
            let seg = if r.near() { 7 } else { 5 };
            let rad = (w - 0.4) / 3.0;
            // (a small lorry takes two rows of them)
            let rows: &[usize] = if room < 10.0 { &[3, 2] } else { &[3, 2, 1] };
            for (row, &n) in rows.iter().enumerate() {
                for i in 0..n {
                    let z = (i as f32 - (n as f32 - 1.0) * 0.5) * 2.0 * rad;
                    let k = seed.pick(row as i32 * 3 + i as i32);
                    r.barrel((x.0 + 0.9 - 1.2 * k, x.1 - 0.4 - 2.0 * (1.0 - k)), y + rad * (1.0 + 1.74 * row as f32), z, rad, rad, seg, shade(bark, 0.9 + 0.25 * k), cut);
                }
            }
            if r.near() {
                // the stakes that keep them on
                for f in [0.18, 0.5, 0.82] {
                    let a = x.0 + len * f;
                    r.flanks((a - 0.5, a + 0.5), (y - 1.6, y + rad * 3.2), w, shade(paint, 0.8));
                }
            }
        }
        Load::Boxes => {
            // crates and bales roped on, each pile of its own height
            let planks = *pal.timber.planks;
            // (darker than the ground they are seen against)
            let sheet = *pal.vehicles.tarpaulin;
            let tints = [shade(planks, 0.72), shade(planks, 0.55), shade(sheet, 0.85), shade(sheet, 0.7)];
            let cols = ((len / 8.0).round() as usize).max(2);
            let (pitch, half) = (len / cols as f32, w * 0.5);
            for i in 0..cols {
                for (j, z) in [-half, half].into_iter().enumerate() {
                    let n = (i * 2 + j) as i32;
                    let h = room * (0.5 + 0.42 * seed.pick(20 + n));
                    let c = tints[(seed.pick(40 + n) * 4.0) as usize % 4];
                    let a = x.0 + pitch * i as f32;
                    r.slab(z, (a + 0.4, a + pitch - 0.4), (y, y + h), half - 0.5, c, c);
                }
            }
        }
        Load::Liquid => tank(r, (x.0 + 0.6, x.1 - 0.6), y, w - 0.3, room * 0.5, pal),
    }
}

/// A tank lying on a frame at `y`: `w` to each side and twice `ry` high. It is of
/// one bright colour from end to end: a band of paint round it breaks it into
/// patches from the play distance.
pub(crate) fn tank(r: &mut Rig, x: (f32, f32), y: f32, w: f32, ry: f32, pal: &Palette) {
    let bright = *pal.vehicles.brightwork;
    let seg = if r.near() { 12 } else { 8 };
    let len = x.1 - x.0;
    r.barrel((x.0, x.1), y + ry, 0.0, ry, w, seg, bright, shade(bright, 0.86));
    if !r.near() {
        return;
    }
    // the walk along its top, and the seams between its lengths
    for f in [0.33, 0.66] {
        r.flanks((x.0 + len * f, x.0 + len * f + 0.5), (y + ry * 0.8, y + ry * 1.2), w, shade(bright, 0.7));
    }
    r.slab(0.0, (x.0 + len * 0.12, x.1 - len * 0.12), (y + ry * 1.9, y + ry * 2.0 + 1.3), 1.4, shade(bright, 0.7), shade(bright, 0.88));
}

/// Upright ribs along both flanks of a box, one every `pitch` or so.
pub(crate) fn ribs(r: &mut Rig, x: (f32, f32), y: (f32, f32), w: f32, pitch: f32, col: Rgba) {
    let n = ((x.1 - x.0) / pitch).round().max(1.0) as usize;
    for i in 0..=n {
        let a = (x.0 + 0.4) + (x.1 - x.0 - 0.8) * i as f32 / n as f32;
        r.flanks((a - 0.4, a + 0.4), y, w, col);
    }
}
