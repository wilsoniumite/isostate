//! The lorry, by the rung of its ladder the town has climbed to.

use super::load::{self, laden, ribs, tank, Bed, Load, Stuff};
use super::rig::Rig;
use super::Measures;
use crate::old::colour::{pick, shade, Rgba};
use crate::old::hash::Seed;
use crate::old::kit::Detail;
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::site::Site;

/// The generations of the lorry: the rungs of the use `lorry` in the tasks'
/// table (data/matter/tasks.toml), in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LorryRung {
    /// `motor_vehicle`: solid tyres, a chain to the back wheels, the driver up in the open under a canopy
    Motor,
    /// `pneumatic_tyre`: a bonnet and a closed cab, on air
    Pneumatic,
    /// `diesel_lorry`: the eight-wheeled rigid lorry, its cab over the engine
    Diesel,
    /// `articulated_lorry`: a short tractor and a trailer
    Articulated,
    /// `container`: the same, and what was in boxes is in a container
    Container,
    /// `routed_lorry`: the long lorry on six axles, its high cab shaped to the wind
    Routed,
}

impl LorryRung {
    pub const ALL: [LorryRung; 6] = [LorryRung::Motor, LorryRung::Pneumatic, LorryRung::Diesel, LorryRung::Articulated, LorryRung::Container, LorryRung::Routed];

    /// The rung's idea, as the tasks' table names it.
    pub fn idea(self) -> &'static str {
        ["motor_vehicle", "pneumatic_tyre", "diesel_lorry", "articulated_lorry", "container", "routed_lorry"][self as usize]
    }

    /// The lorry of a town that knows `known` rungs of the ladder (the record's
    /// `use_rungs`); none where it knows none. A lorry met on the road is of
    /// the town that sends it.
    ///
    /// The record holds how many rungs a town knows and not which: a town that
    /// has the container before the articulated lorry (history found it eight
    /// years sooner) knows four, and is given the articulated lorry.
    pub fn of_known(known: usize) -> Option<LorryRung> {
        known.checked_sub(1).map(|i| Self::ALL[i.min(5)])
    }

    pub fn measures(self) -> Measures {
        // length, width, height at most, the back axle and the front one
        let (l, w, h, back, front) = match self {
            LorryRung::Motor => (39.0, 15.2, 19.0, -10.5, 12.0),
            LorryRung::Pneumatic => (43.0, 15.4, 19.2, -11.5, 15.0),
            LorryRung::Diesel => (55.0, 15.6, 21.0, -17.5, 21.5),
            LorryRung::Articulated | LorryRung::Container => (68.0, 15.8, 23.0, -25.5, 28.0),
            LorryRung::Routed => (82.0, 16.0, 24.0, -30.5, 35.0),
        };
        Measures::of(l, w, h, back, front)
    }
}

/// A lorry. It heads along the site's x.
#[derive(Clone, Copy, Debug)]
pub struct Lorry {
    pub rung: LorryRung,
    /// what it carries: the good that went over the road
    pub load: Load,
    pub detail: Detail,
    /// its own numbers: its paint, how its load is piled
    pub seed: Seed,
}

impl Lorry {
    pub fn new(rung: LorryRung, load: Load, seed: Seed) -> Lorry {
        Lorry { rung, load, detail: Detail::Near, seed }
    }

    /// Its load goes in boxes.
    pub(crate) fn boxed(&self) -> bool {
        matches!(self.load, Load::Boxes | Load::Stacked(Stuff::Crated))
    }

    /// What goes in boxes goes in a container once the container is known; the
    /// long lorry draws a curtain round it as often, since not everything it
    /// carries goes to sea.
    pub(crate) fn in_container(&self) -> bool {
        self.boxed() && (self.rung == LorryRung::Container || (self.rung == LorryRung::Routed && self.seed.pick(3) < 0.5))
    }

    /// The colours of the cover over its boxes, on a trailer: its flanks and its roof.
    pub(crate) fn cover(&self, pal: &Palette) -> (Rgba, Rgba) {
        let v = &pal.vehicles;
        if self.in_container() {
            let c = pick(&v.containers, self.seed.pick(5));
            return (c, shade(c, 0.96));
        }
        (if self.rung == LorryRung::Routed { pick(&v.lorries, self.seed.v) } else { *v.tarpaulin }, shade(*v.brightwork, 1.08))
    }
}

/// A lorry of a rung with its load. From far off a cab and what it carries,
/// at the distance the game is played from its wheels and windows too, close
/// to its lamps, its radiator and the ribs of its body.
pub fn lorry(solid: &mut MeshBuf, site: &Site, l: &Lorry, pal: &Palette) {
    let mut r = Rig::new(solid, site, l.detail);
    let paint = pick(&pal.vehicles.lorries, l.seed.u);
    if l.detail == Detail::Far {
        return far(&mut r, l, paint, pal);
    }
    match l.rung {
        LorryRung::Motor => motor(&mut r, l, paint, pal),
        LorryRung::Pneumatic => pneumatic(&mut r, l, paint, pal),
        LorryRung::Diesel => diesel(&mut r, l, paint, pal),
        LorryRung::Articulated | LorryRung::Container => articulated(&mut r, l, paint, pal),
        LorryRung::Routed => routed(&mut r, l, paint, pal),
    }
}

/// From far off: the shade under it, its cab, and what it carries.
pub(crate) fn far(r: &mut Rig, l: &Lorry, paint: Rgba, pal: &Palette) {
    let v = &pal.vehicles;
    let cream = shade(*pal.walls.cream, 0.95);
    // its cab with its height and its roof; its bed with the height of its boards and the room above
    let (cab, top, roof, bed, y, room) = match l.rung {
        LorryRung::Motor => ((3.6, 18.8), 17.5, *v.cart_canvas, (-19.5, 3.6), 9.4, 8.0),
        LorryRung::Pneumatic => ((3.8, 20.6), 16.0, shade(paint, 0.72), (-21.5, 3.6), 8.3, 9.4),
        LorryRung::Diesel => ((17.2, 26.8), 18.4, cream, (-27.5, 16.2), 6.8, 12.0),
        LorryRung::Articulated | LorryRung::Container => ((23.6, 33.4), 18.6, cream, (-34.0, 21.4), 7.8, 14.6),
        LorryRung::Routed => ((28.6, 40.6), 22.0, paint, (-41.0, 26.4), 7.8, 16.0),
    };
    let (h, side, lid) = match l.rung {
        LorryRung::Diesel if l.load == Load::Boxes => (1.18, paint, shade(*v.brightwork, 1.08)),
        LorryRung::Articulated | LorryRung::Container | LorryRung::Routed if l.boxed() => {
            let (a, b) = l.cover(pal);
            (1.0, a, b)
        }
        _ => load::plain(l.load, paint, pal),
    };
    let dark = *v.tyres;
    r.plain(&[((bed.0 + 2.0, cab.1 - 2.0), (0.0, y), 6.4, dark, dark), (cab, (3.0, top), 7.3, paint, roof), (bed, (y, y + room * h), 7.4, side, lid)]);
}

pub(crate) fn motor(r: &mut Rig, l: &Lorry, paint: Rgba, pal: &Palette) {
    let v = &pal.vehicles;
    let (dark, wood) = (*v.tyres, *v.cart_wood);
    // the frame, high over its wheels
    r.slab(0.0, (-17.0, 17.5), (3.0, 7.8), 4.6, dark, dark);
    laden(r, Bed { x: (-19.5, 4.0), y: 9.4, w: 7.2, room: 8.0 }, l.load, paint, l.seed, pal);
    // the engine in its box, the radiator before it
    r.slab(0.0, (11.5, 18.8), (4.6, 10.2), 4.2, paint, paint);
    r.face(1.0, 18.8, (5.2, 9.6), (-3.0, 3.0), *v.engine_brass);
    // the driver's bench and the footboard, open to the weather, under a canopy
    r.slab(0.0, (5.0, 11.5), (4.6, 6.4), 7.0, paint, wood);
    r.slab(0.0, (4.4, 8.4), (6.4, 9.6), 6.4, wood, *v.cart_wheels);
    let canvas = *v.cart_canvas;
    r.slab(0.0, (3.6, 14.0), (16.0, 17.5), 7.3, canvas, canvas);
    r.slab(0.0, (4.2, 5.5), (9.6, 16.0), 6.9, wood, wood);
    let post = if r.near() { 0.7 } else { 0.95 };
    for z in [-6.4, 6.4] {
        r.slab(z, (12.6 - post, 12.6 + post), (6.4, 16.0), post, wood, wood);
    }
    // solid tyres on spoked wheels, and the chain
    r.axle(-10.5, 4.4, 7.6, 2.2, dark, wood);
    r.axle(12.0, 3.8, 7.6, 2.0, dark, wood);
    if r.near() {
        r.flanks((-10.5, 1.5), (4.0, 4.7), 7.6, *v.engine_jacket);
        r.flanks((-10.5, 1.5), (2.6, 3.3), 7.6, *v.engine_jacket);
        r.pair(1.0, 18.8, (8.0, 9.8), (4.6, 6.4), *v.engine_brass);
        r.pair(-1.0, 18.0, (8.0, 9.8), (4.6, 6.4), *v.engine_brass);
    }
}

pub(crate) fn pneumatic(r: &mut Rig, l: &Lorry, paint: Rgba, pal: &Palette) {
    let v = &pal.vehicles;
    let dark = *v.tyres;
    r.slab(0.0, (-19.0, 3.6), (2.4, 6.7), 4.6, dark, dark);
    r.slab(0.0, (3.6, 19.0), (2.4, 5.2), 3.4, dark, dark);
    laden(r, Bed { x: (-21.5, 3.6), y: 8.3, w: 7.3, room: 9.4 }, l.load, paint, l.seed, pal);
    // the upright cab and the bonnet before it
    let (glass, roof) = (*v.window, shade(paint, 0.72));
    r.hull(0.0, &[(4.4, 4.0, 6.9), (12.0, 4.0, 6.9), (12.0, 10.6, 6.9), (11.4, 16.4, 6.6), (4.4, 16.4, 6.6)], &[paint, glass, roof, paint], paint);
    r.slab(0.0, (3.8, 13.0), (16.4, 18.0), 7.2, roof, roof);
    r.hull(0.0, &[(12.0, 4.0, 4.0), (20.6, 4.0, 3.5), (20.6, 9.8, 3.2), (12.0, 11.0, 3.8)], &[paint], paint);
    r.flanks((6.4, 10.4), (11.0, 15.4), 6.8, glass);
    r.face(1.0, 20.6, (4.6, 9.4), (-2.6, 2.6), *v.brightwork);
    r.axle(-11.5, 3.7, 7.7, 3.4, dark, paint);
    r.open_axle(15.0, 3.5, 7.7, 2.6, dark, paint);
    r.guards(15.0, 3.5, (3.2, 7.7), dark);
    if r.near() {
        r.pair(1.0, 20.0, (7.4, 9.6), (3.9, 6.1), *v.window_lit);
        r.slab(0.0, (20.9, 21.5), (3.0, 4.4), 7.0, *v.brightwork, *v.brightwork);
        // the vents in the bonnet, the door
        for i in 0..4 {
            let x = 13.4 + 1.5 * i as f32;
            r.flanks((x, x + 0.5), (6.2, 9.0), 3.75, shade(paint, 0.6));
        }
        r.flanks((5.6, 6.0), (4.6, 15.6), 6.9, shade(paint, 0.7));
    }
}

/// The box of a covered body: its sides and a paler roof, and close to its ribs and its doors.
pub(crate) fn covered(r: &mut Rig, x: (f32, f32), y: (f32, f32), w: f32, col: Rgba, roof: Rgba) {
    r.slab(0.0, x, y, w, col, roof);
    if r.near() {
        r.face(-1.0, x.0, (y.0 + 0.8, y.1 - 0.8), (-0.3, 0.3), shade(col, 0.6));
    }
}

/// A cab over the engine, flat-faced: its front at `x`, `long` from front to back.
pub(crate) fn flat_cab(r: &mut Rig, x: f32, long: f32, top: f32, w: f32, paint: Rgba, pal: &Palette) {
    let v = &pal.vehicles;
    let glass = *v.window;
    let sill = 3.0 + (top - 3.0) * 0.5;
    let back = x - long;
    r.hull(0.0, &[(back, 3.0, w), (x, 3.0, w), (x, sill, w), (x - 1.2, top - 1.4, w - 0.3), (back, top - 1.4, w - 0.3)], &[paint, glass, paint], paint);
    let roof = shade(*pal.walls.cream, 0.95);
    r.hull(0.0, &[(back, top - 1.4, w - 0.1), (x - 0.9, top - 1.4, w - 0.1), (x - 2.2, top, w - 1.3), (back, top, w - 1.3)], &[roof], roof);
    r.flanks((back + long * 0.3, x - 1.7), (sill, top - 2.2), w - 0.1, glass);
    if r.near() {
        r.face(1.0, x, (4.4, sill - 1.2), (-2.6, 2.6), *v.brightwork);
        for i in 0..3 {
            let y = 5.1 + 1.2 * i as f32;
            if y + 0.5 < sill - 1.2 {
                r.face(1.0, x + 0.3, (y, y + 0.5), (-2.2, 2.2), shade(*v.tyres, 1.2));
            }
        }
        r.pair(1.0, x, (4.6, 6.6), (4.2, 6.2), *v.window_lit);
        r.slab(0.0, (x - 0.2, x + 0.6), (2.2, 3.8), w, *v.brightwork, *v.brightwork);
        r.flanks((back + long * 0.2, back + long * 0.2 + 0.4), (3.6, top - 2.0), w, shade(paint, 0.7));
    }
}

pub(crate) fn diesel(r: &mut Rig, l: &Lorry, paint: Rgba, pal: &Palette) {
    let v = &pal.vehicles;
    let dark = *v.tyres;
    r.slab(0.0, (-26.0, 18.0), (2.2, 5.0), 4.8, dark, dark);
    flat_cab(r, 26.8, 9.6, 18.4, 7.3, paint, pal);
    let x = (-27.5, 16.2);
    match l.load {
        // what must keep dry is in a box body, in its owner's two colours
        Load::Boxes => {
            let body = shade(*pal.walls.cream, 0.95);
            covered(r, x, (5.4, 21.0), 7.5, body, shade(*v.brightwork, 1.08));
            r.flanks(x, (5.4, 14.4), 7.5, paint);
        }
        _ => laden(r, Bed { x, y: 6.8, w: 7.5, room: 12.0 }, l.load, paint, l.seed, pal),
    }
    for x in [-21.0, -14.0, 14.5, 21.5] {
        r.axle(x, 3.4, 7.8, 3.0, dark, if x < 0.0 { paint } else { *v.brightwork });
    }
}

/// A shipping container on a flat trailer.
pub(crate) fn container(r: &mut Rig, x: (f32, f32), y: f32, h: f32, w: f32, (col, roof): (Rgba, Rgba)) {
    covered(r, x, (y, y + h), w, col, roof);
    if r.near() {
        ribs(r, x, (y + 0.7, y + h - 0.7), w, 3.4, shade(col, 0.78));
    }
}

/// What a trailer carries, from `x.0` to `x.1` with its deck at `y`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn trailer(r: &mut Rig, l: &Lorry, x: (f32, f32), y: f32, w: f32, room: f32, axles: &[f32], paint: Rgba, pal: &Palette) {
    let v = &pal.vehicles;
    let dark = *v.tyres;
    r.slab(0.0, (x.0 + 1.0, x.1 - 1.0), (2.4, y - 1.4), 4.4, dark, dark);
    if l.in_container() {
        r.slab(0.0, x, (y - 1.5, y), w - 0.4, dark, dark);
        container(r, (x.0 + 0.4, x.1 - 0.4), y, room, w - 0.1, l.cover(pal));
    } else if l.boxed() {
        let (sheet, pale) = l.cover(pal);
        r.slab(0.0, x, (y - 1.5, y), w, dark, dark);
        covered(r, x, (y, y + room), w - 0.1, sheet, pale);
        r.flanks(x, (y + room - 1.5, y + room), w - 0.1, pale);
        if r.near() {
            ribs(r, x, (y, y + room - 1.5), w - 0.1, 7.5, shade(sheet, 0.72));
        }
    } else if l.load == Load::Liquid {
        r.slab(0.0, (x.0 + 0.6, x.1), (y - 1.6, y), 5.0, dark, dark);
        tank(r, x, y - 0.4, w - 0.2, room * 0.44, pal);
    } else {
        laden(r, Bed { x, y, w, room: room - 1.0 }, l.load, paint, l.seed, pal);
    }
    for &a in axles {
        r.axle(a, 3.2, 7.9, 3.2, dark, *v.brightwork);
    }
    if r.near() {
        // the legs it stands on when the tractor has gone
        for z in [-4.6, 4.6] {
            r.slab(z, (x.1 - 17.5, x.1 - 16.3), (0.8, y - 1.4), 0.6, shade(dark, 1.4), dark);
        }
    }
}

pub(crate) fn articulated(r: &mut Rig, l: &Lorry, paint: Rgba, pal: &Palette) {
    let v = &pal.vehicles;
    let dark = *v.tyres;
    r.slab(0.0, (11.0, 25.0), (2.2, 5.0), 4.8, dark, dark);
    flat_cab(r, 33.4, 9.8, 18.6, 7.4, paint, pal);
    r.axle(28.0, 3.4, 7.9, 2.8, dark, *v.brightwork);
    r.axle(15.0, 3.4, 7.9, 3.4, dark, *v.brightwork);
    trailer(r, l, (-34.0, 21.4), 7.8, 7.6, 14.6, &[-29.0, -22.0], paint, pal);
}

pub(crate) fn routed(r: &mut Rig, l: &Lorry, paint: Rgba, pal: &Palette) {
    let v = &pal.vehicles;
    let (dark, glass) = (*v.tyres, *v.window);
    r.slab(0.0, (13.0, 32.0), (2.2, 5.0), 4.8, dark, dark);
    // the high cab, raked, its roof swept up to the trailer's height
    let (w, x0, x1) = (7.6, 28.6, 41.0);
    r.hull(
        0.0,
        &[(x0, 2.4, w), (x1 - 0.4, 2.4, w), (x1, 9.6, w), (x1 - 1.8, 16.4, w - 0.4), (x1 - 6.4, 22.6, w - 1.4), (x0, 22.6, w - 0.6)],
        &[paint, glass, paint],
        paint,
    );
    r.flanks((x1 - 7.4, x1 - 2.6), (10.0, 15.6), w - 0.1, glass);
    // the dark grille down to the road
    r.face(1.0, x1 - 0.1, (3.4, 8.6), (-4.4, 4.4), shade(dark, 1.3));
    if r.near() {
        r.pair(1.0, x1 - 0.1, (4.0, 5.6), (4.8, 7.2), *v.window_lit);
        r.flanks((x1 - 8.4, x1 - 8.0), (3.2, 16.0), w, shade(paint, 0.7));
        // the skirt over the tank between its wheels
        r.slab(0.0, (22.6, 28.6), (2.4, 5.6), w - 0.5, paint, dark);
    }
    r.axle(35.0, 3.4, 8.0, 2.8, dark, *v.brightwork);
    r.axle(18.8, 3.4, 8.0, 3.6, dark, *v.brightwork);
    trailer(r, l, (-41.0, 26.4), 7.8, 7.7, 16.0, &[-37.0, -30.3, -23.6], paint, pal);
}
