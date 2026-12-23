//! The farm tractor, by the rung of its ladder the town has climbed to.

use super::rig::Rig;
use super::Measures;
use crate::old::colour::{pick, shade};
use crate::old::hash::Seed;
use crate::old::kit::Detail;
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::site::Site;

/// The generations of the tractor that can be told by looking, among the
/// rungs of the use `tractor` in the tasks' table (data/matter/tasks.toml).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TractorRung {
    /// `tractor`: bare grey iron on red steel wheels, as the first cheap one was sold
    Steel,
    /// `tractor_tyres`, and `three_point_hitch` after it: painted all over, on rubber
    Rubber,
    /// `four_wheel_drive`, and `satellite_steering` after it: four great wheels and a glass cab under a white roof
    FourWheel,
}

impl TractorRung {
    pub const ALL: [TractorRung; 3] = [TractorRung::Steel, TractorRung::Rubber, TractorRung::FourWheel];

    /// The tractor of a town that knows `known` of the ladder's five rungs; none where it knows none.
    pub fn of_known(known: usize) -> Option<TractorRung> {
        match known {
            0 => None,
            1 => Some(TractorRung::Steel),
            2 | 3 => Some(TractorRung::Rubber),
            _ => Some(TractorRung::FourWheel),
        }
    }

    pub fn measures(self) -> Measures {
        let (l, w, h, back, front) = match self {
            TractorRung::Steel => (21.0, 12.4, 12.6, -5.0, 7.2),
            TractorRung::Rubber => (23.5, 13.0, 13.0, -5.4, 7.8),
            TractorRung::FourWheel => (31.0, 15.6, 20.0, -8.6, 9.4),
        };
        Measures::of(l, w, h, back, front)
    }
}

/// A farm tractor. It heads along the site's x.
#[derive(Clone, Copy, Debug)]
pub struct Tractor {
    pub rung: TractorRung,
    pub detail: Detail,
    /// its own numbers: its paint
    pub seed: Seed,
}

impl Tractor {
    pub fn new(rung: TractorRung, seed: Seed) -> Tractor {
        Tractor { rung, detail: Detail::Near, seed }
    }
}

/// A farm tractor of a rung: great wheels behind, a narrow bonnet, a seat
/// (or, of late, a cab). From far off a bonnet and the dark of its wheels.
pub fn tractor(solid: &mut MeshBuf, site: &Site, t: &Tractor, pal: &Palette) {
    let mut r = Rig::new(solid, site, t.detail);
    let v = &pal.vehicles;
    let (dark, iron) = (*v.tyres, *v.engine_jacket);
    let paint = if t.rung == TractorRung::Steel { iron } else { pick(&v.lorries[1..4], t.seed.u) };
    // (red, blue or amber: a green or a grey one is lost in its field)
    let (red, white) = (*v.engine_red, shade(*pal.walls.limewash, 1.02));
    if t.detail == Detail::Far {
        // from far off: its bonnet, the dark of its wheels, and who drives it or the cab they sit in
        let coat = pick(&pal.walls.door_paints, t.seed.v);
        return r.plain(&match t.rung {
            TractorRung::Steel => [((-9.4, 9.0), (0.0, 7.0), 5.4, red, red), ((-1.6, 10.0), (7.0, 9.6), 2.6, paint, paint), ((-7.4, -4.2), (7.0, 12.0), 1.8, coat, *v.cart_wheels)],
            TractorRung::Rubber => [((-9.8, 9.6), (0.0, 7.0), 5.6, dark, dark), ((-1.6, 10.0), (7.0, 9.6), 2.6, paint, paint), ((-7.4, -4.2), (7.0, 12.0), 1.8, coat, *v.cart_wheels)],
            TractorRung::FourWheel => [((-14.0, 14.4), (0.0, 9.6), 7.2, dark, dark), ((1.0, 14.8), (9.6, 12.0), 3.6, paint, paint), ((-9.4, 1.6), (9.6, 20.0), 5.2, *v.window, white)],
        });
    }
    if t.rung == TractorRung::FourWheel {
        r.slab(0.0, (-12.0, 13.0), (4.0, 7.0), 3.6, dark, dark);
        r.hull(0.0, &[(1.0, 6.0, 3.8), (15.0, 6.0, 3.4), (14.6, 10.6, 3.2), (1.0, 12.4, 3.6)], &[shade(dark, 1.3), paint], paint);
        r.slab(0.0, (-14.0, -8.6), (6.0, 9.0), 3.6, paint, paint);
        // the cab: glass all round under a painted roof
        let glass = *v.window;
        r.hull(0.0, &[(-8.6, 7.0, 4.6), (1.2, 7.0, 4.6), (0.4, 18.0, 5.0), (-8.6, 18.0, 5.0)], &[glass], glass);
        r.slab(0.0, (-9.4, 1.6), (18.0, 20.0), 5.5, white, white);
        r.axle(-8.6, 5.9, 7.6, 3.6, dark, paint);
        r.axle(9.4, 5.6, 7.6, 3.6, dark, paint);
        if r.near() {
            r.post((-8.0, 7.0, 4.6), (-8.0, 18.0, 5.0), 0.9, paint);
            r.post((0.6, 7.0, 4.6), (0.0, 18.0, 5.0), 0.9, paint);
            r.pair(1.0, 14.8, (8.2, 9.8), (0.8, 2.8), *v.window_lit);
            r.slab(0.0, (-15.4, -14.0), (3.4, 5.0), 3.0, dark, dark);
            r.slab(3.0, (2.2, 3.4), (11.6, 17.0), 0.6, shade(iron, 0.8), dark);
        }
        return;
    }
    let steel = t.rung == TractorRung::Steel;
    // engine and bonnet in one, the narrow front on its own small wheels
    r.slab(0.0, (-6.0, 9.0), (3.6, 6.0), 2.2, if steel { iron } else { dark }, dark);
    r.hull(0.0, &[(-1.6, 5.4, 2.6), (10.0, 5.4, 2.5), (10.2, 9.0, 2.3), (-1.6, 9.8, 2.6)], &[shade(paint, 0.75), paint], paint);
    // who drives it, on an iron seat
    let (coat, cap) = (pick(&pal.walls.door_paints, t.seed.v), *v.cart_wheels);
    r.slab(0.0, (-7.4, -4.2), (6.4, 10.0), 1.8, coat, coat);
    r.slab(0.0, (-6.8, -4.4), (10.0, 12.0), 1.2, *pal.walls.rose, cap);
    let (rw, w) = if steel { (4.9, 6.2) } else { (5.2, 6.5) };
    let back = if steel { -5.0 } else { -5.4 };
    let rim = if steel { red } else { dark };
    r.open_axle(back, rw, w, if steel { 2.2 } else { 3.0 }, rim, if steel { shade(red, 0.75) } else { *pal.goods.bales });
    r.open_axle(if steel { 7.2 } else { 7.8 }, if steel { 2.8 } else { 3.0 }, w - 1.4, 2.0, rim, if steel { shade(red, 0.75) } else { *pal.goods.bales });
    if !steel {
        r.guards(back, rw * 0.98, (3.2, 5.4), paint);
    }
    if r.near() {
        r.slab(1.0, (3.4, 4.4), (9.2, 12.6), 0.5, shade(iron, 0.7), dark);
        r.slab(0.0, (-2.9, -2.2), (8.8, 10.4), 1.5, dark, dark);
        r.slab(0.0, (-10.4, -6.0), (3.6, 4.6), 0.9, dark, dark);
        r.face(1.0, 10.05, (5.8, 8.4), (-1.7, 1.7), if steel { shade(iron, 1.3) } else { *v.brightwork });
    }
}
