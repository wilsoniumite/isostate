//! The cars, one for each car households can buy, and the bicycle.

use super::rig::Rig;
use super::Measures;
use crate::old::colour::{pick, shade, Rgba};
use crate::old::hash::Seed;
use crate::old::kit::Detail;
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::site::Site;

/// What a household goes about on: one for each such good of the content
/// (data/matter/content.toml).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CarGood {
    /// `safety_bicycle`, and who rides it
    Bicycle,
    /// `motor_car`: an open tourer with brass lamps, built by hand, its hood up over the back seat
    MotorCar,
    /// `mass_car`: the closed car of the moving line, upright, all of one pressing
    MassCar,
    /// `modern_car`: a hatchback, made with robots
    ModernCar,
    /// `electric_car`: the car of the game's last decades. With no engine
    /// there is no bonnet, and the cabin has come forward over the front
    /// wheels: one low curve from end to end, half of it glass, a bar of
    /// light where a grille was, its wheels closed in
    ElectricCar,
}

impl CarGood {
    pub const ALL: [CarGood; 5] = [CarGood::Bicycle, CarGood::MotorCar, CarGood::MassCar, CarGood::ModernCar, CarGood::ElectricCar];

    /// The good's name in the content.
    pub fn name(self) -> &'static str {
        ["safety_bicycle", "motor_car", "mass_car", "modern_car", "electric_car"][self as usize]
    }

    /// By the good's name, if it is one of them.
    pub fn of_good(name: &str) -> Option<CarGood> {
        Self::ALL.into_iter().find(|c| c.name() == name)
    }

    pub fn measures(self) -> Measures {
        let (l, w, h, back, front) = match self {
            CarGood::Bicycle => (12.0, 4.7, 13.0, -3.6, 3.6),
            CarGood::MotorCar => (27.0, 12.6, 12.5, -8.0, 9.0),
            CarGood::MassCar => (28.0, 12.6, 13.0, -8.2, 9.2),
            CarGood::ModernCar => (27.0, 13.0, 12.6, -8.0, 8.4),
            CarGood::ElectricCar => (26.0, 13.0, 12.8, -8.6, 8.6),
        };
        Measures::of(l, w, h, back, front)
    }
}

/// A car (or a bicycle). It heads along the site's x.
#[derive(Clone, Copy, Debug)]
pub struct Car {
    pub good: CarGood,
    pub detail: Detail,
    /// its own numbers: its paint
    pub seed: Seed,
}

impl Car {
    pub fn new(good: CarGood, seed: Seed) -> Car {
        Car { good, detail: Detail::Near, seed }
    }
}

/// A car of one of the content's goods. From far off a body and a roof; at
/// the distance the game is played from its wheels and windows; close to its
/// lamps, its bumpers and its doors.
pub fn car(solid: &mut MeshBuf, site: &Site, c: &Car, pal: &Palette) {
    let mut r = Rig::new(solid, site, c.detail);
    let paint = pick(&pal.vehicles.motors, c.seed.u);
    if c.detail == Detail::Far {
        return far(&mut r, c, paint, pal);
    }
    match c.good {
        CarGood::Bicycle => bicycle(&mut r, c.seed, pal),
        CarGood::MotorCar => tourer(&mut r, paint, pal),
        CarGood::MassCar => saloon(&mut r, paint, pal),
        CarGood::ModernCar => hatchback(&mut r, paint, pal),
        CarGood::ElectricCar => electric(&mut r, paint, pal),
    }
}

/// From far off: a body, and a cabin on it.
pub(crate) fn far(r: &mut Rig, c: &Car, paint: Rgba, pal: &Palette) {
    let v = &pal.vehicles;
    let (glass, pale) = (*v.window, shade(*pal.walls.limewash, 1.02));
    let boxes = match c.good {
        CarGood::Bicycle => [((-2.6, 2.4), (0.0, 10.0), 1.6, pick(&v.containers, c.seed.v), *v.cart_wheels), ((0.2, 2.6), (10.0, 13.0), 1.2, *v.cart_wheels, *v.cart_wheels)],
        CarGood::MotorCar => [((-11.4, 12.4), (0.0, 8.2), 5.0, paint, *v.horse), ((-12.6, -4.0), (8.2, 12.5), 5.4, *v.cart_canvas, *v.cart_canvas)],
        CarGood::MassCar => [((-13.0, 13.0), (0.0, 8.4), 5.2, paint, paint), ((-9.4, 3.2), (8.4, 13.0), 4.6, glass, paint)],
        CarGood::ModernCar => [((-13.0, 13.0), (0.0, 7.8), 5.9, paint, paint), ((-11.0, 3.6), (7.8, 12.6), 5.2, glass, paint)],
        CarGood::ElectricCar => [((-12.6, 12.6), (0.0, 7.4), 5.9, paint, paint), ((-9.4, 9.0), (7.4, 12.8), 5.0, glass, pale)],
    };
    r.plain(&boxes);
}

pub(crate) fn bicycle(r: &mut Rig, seed: Seed, pal: &Palette) {
    let v = &pal.vehicles;
    // (a coat of one of the containers' colours: a bright one is all that is seen of it from the play distance)
    let (dark, coat) = (*v.tyres, pick(&v.containers, seed.v));
    let (skin, cap) = (*pal.walls.rose, *v.cart_wheels);
    // the rider: legs, a coat leaning to the bars, a head under a cap
    let legs = shade(cap, 1.2);
    r.hull(0.0, &[(-1.4, 2.6, 1.0), (1.2, 2.6, 1.0), (1.6, 6.6, 1.5), (-2.4, 6.6, 1.5)], &[legs], legs);
    r.hull(0.0, &[(-2.6, 6.2, 1.8), (0.6, 6.2, 1.8), (2.4, 10.0, 2.0), (-0.4, 10.4, 2.0)], &[coat], coat);
    r.slab(0.0, (0.2, 2.6), (10.0, 13.0), 1.2, skin, cap);
    // (as thin as the level allows)
    let t = if r.near() { 0.4 } else { 0.72 };
    for x in [-3.6, 3.6] {
        r.thin_wheel(x, 2.6, t, 0.8, dark, *v.brightwork);
    }
    if r.near() {
        r.slab(0.0, (-3.0, 3.2), (4.6, 5.3), 0.4, coat, coat);
        r.slab(0.0, (2.8, 3.6), (5.0, 7.8), 0.4, coat, dark);
        r.slab(0.0, (2.4, 3.4), (7.8, 8.4), 2.1, *v.brightwork, *v.brightwork);
        // the arms
        for z in [-1.9, 1.9] {
            r.hull(z, &[(1.4, 7.8, 0.4), (3.2, 7.8, 0.4), (1.9, 9.6, 0.4), (0.8, 9.6, 0.4)], &[coat], coat);
        }
    }
}

pub(crate) fn tourer(r: &mut Rig, paint: Rgba, pal: &Palette) {
    let v = &pal.vehicles;
    let (dark, brass, seat, hood) = (*v.tyres, *v.engine_brass, *v.horse, *v.cart_canvas);
    r.slab(0.0, (-11.5, 11.5), (2.6, 4.2), 4.0, dark, dark);
    // the tub, open, with its seats in it; the bonnet; the hood up over the back seat
    r.hull(0.0, &[(-10.5, 3.8, 5.0), (3.4, 3.8, 5.0), (3.8, 8.0, 5.1), (-11.4, 8.6, 5.2)], &[paint, seat, paint], paint);
    r.hull(0.0, &[(3.6, 3.8, 3.4), (12.4, 3.8, 3.0), (12.4, 8.2, 2.8), (3.6, 8.6, 3.4)], &[brass, paint], paint);
    r.slab(0.0, (-12.6, -4.0), (8.2, 12.5), 5.4, hood, hood);
    r.slab(0.0, (-1.6, -0.1), (8.0, 10.6), 4.4, shade(seat, 0.8), seat);
    r.slab(0.0, (3.0, 4.4), (8.0, 12.5), 4.6, *v.window, brass);
    for x in [-8.0, 9.0] {
        r.open_axle(x, 3.5, 6.3, 1.9, dark, *v.cart_wood);
        r.guards(x, 3.5, (3.4, 6.3), shade(paint, 0.6));
    }
    if r.near() {
        // running boards, brass lamps, the wheel to steer by, the spare on the step
        r.slab(0.0, (-3.4, 4.2), (3.2, 3.9), 6.2, shade(paint, 0.6), dark);
        r.pair(1.0, 12.4, (6.6, 8.8), (3.2, 5.4), brass);
        r.pair(-1.0, 11.8, (6.6, 8.8), (3.2, 5.4), brass);
        r.slab(2.4, (1.4, 2.0), (8.0, 10.2), 1.3, dark, dark);
        r.flanks((-4.2, -3.8), (4.2, 7.8), 5.1, shade(paint, 0.65));
        r.flanks((0.6, 1.0), (4.2, 7.6), 5.1, shade(paint, 0.65));
        r.slab(0.0, (12.7, 13.4), (2.8, 3.8), 4.6, brass, brass);
    }
}

pub(crate) fn saloon(r: &mut Rig, paint: Rgba, pal: &Palette) {
    let v = &pal.vehicles;
    let (dark, bright, glass) = (*v.tyres, *v.brightwork, *v.window);
    // the body, with its humped back; the bonnet to a tall narrow front
    r.hull(0.0, &[(-12.8, 2.6, 5.0), (4.4, 2.6, 5.0), (4.4, 8.4, 5.0), (-10.6, 8.4, 5.0), (-13.4, 5.6, 4.8)], &[paint], paint);
    r.hull(0.0, &[(4.2, 2.8, 4.2), (13.0, 2.8, 3.0), (12.6, 8.0, 2.6), (4.2, 8.8, 4.2)], &[bright, paint], paint);
    // the upright cabin and its rounded roof
    r.hull(0.0, &[(-10.6, 8.4, 5.0), (4.4, 8.4, 5.0), (2.6, 12.0, 4.6), (-8.6, 12.0, 4.6)], &[glass, paint, glass], glass);
    // (from the play distance the roof is most of what is seen: there it is flat to its edges)
    let b = if r.near() { 1.0 } else { 0.0 };
    r.hull(0.0, &[(-9.0, 11.6, 4.8), (3.1, 11.6, 4.8), (3.1 - 1.9 * b, 13.0, 4.8 - 1.1 * b), (-9.0 + 2.0 * b, 13.0, 4.8 - 1.1 * b)], &[paint], paint);
    let guard = shade(paint, 0.62);
    for x in [-8.2, 9.2] {
        r.axle(x, 3.1, 6.3, 2.2, dark, bright);
        r.guards(x, 3.1, (2.8, 6.3), guard);
    }
    r.post((-9.2, 8.4, 5.0), (-7.6, 11.7, 4.6), 2.2, paint);
    r.post((-2.6, 8.4, 5.0), (-2.6, 11.7, 4.6), 1.3, paint);
    if r.near() {
        r.slab(0.0, (-4.4, 5.0), (2.4, 3.2), 6.2, guard, dark);
        r.pair(1.0, 11.6, (6.0, 8.0), (3.2, 5.2), *v.window_lit);
        r.slab(0.0, (13.3, 13.9), (3.0, 4.2), 5.8, bright, bright);
        r.slab(0.0, (-14.0, -13.4), (3.0, 4.2), 5.6, bright, bright);
        r.post((3.5, 8.4, 5.0), (2.1, 11.7, 4.6), 0.8, paint);
        for x in [-6.4, -2.6, 2.6] {
            r.flanks((x - 0.2, x + 0.2), (3.4, 8.2), 5.0, shade(paint, 0.65));
        }
    }
}

pub(crate) fn hatchback(r: &mut Rig, paint: Rgba, pal: &Palette) {
    let v = &pal.vehicles;
    let (dark, glass) = (*v.tyres, *v.window);
    // a short sloping nose, a tall tail
    r.hull(
        0.0,
        &[(-12.6, 1.8, 6.0), (12.6, 1.8, 5.8), (13.2, 5.0, 5.6), (11.0, 6.8, 5.6), (6.6, 7.8, 6.0), (-12.8, 8.4, 6.0), (-13.3, 5.0, 6.0)],
        &[paint],
        paint,
    );
    r.hull(0.0, &[(-12.6, 8.3, 5.9), (6.8, 7.7, 5.9), (0.8, 12.0, 4.9), (-9.8, 12.2, 4.9)], &[glass, paint, glass], glass);
    let b = if r.near() { 1.0 } else { 0.0 };
    r.hull(0.0, &[(-10.8, 11.3, 5.1), (1.6, 11.3, 5.1), (1.6 - 2.0 * b, 12.6, 5.1 - 0.7 * b), (-10.8 + 0.8 * b, 12.6, 5.1 - 0.7 * b)], &[paint], paint);
    for x in [-8.0, 8.4] {
        r.axle(x, 2.9, 6.4, 2.4, dark, *v.brightwork);
    }
    r.post((-10.7, 8.3, 5.9), (-9.0, 11.6, 5.0), 2.6, paint);
    r.post((-2.0, 8.1, 5.9), (-2.4, 11.6, 5.0), 1.3, paint);
    if r.near() {
        r.pair(1.0, 12.9, (4.4, 5.8), (3.0, 5.5), *v.window_lit);
        r.pair(-1.0, -13.2, (5.4, 8.0), (4.5, 5.8), *v.engine_red);
        r.face(1.0, 12.8, (2.4, 3.8), (-3.4, 3.4), shade(dark, 1.3));
        r.face(-1.0, -13.1, (3.2, 4.6), (-2.0, 2.0), *v.window_lit);
        r.post((5.2, 7.8, 5.9), (0.6, 11.6, 5.0), 0.8, paint);
        for x in [-6.4, -2.0, 4.4] {
            r.flanks((x - 0.2, x + 0.2), (2.8, 7.6), 6.0, shade(paint, 0.65));
        }
    }
}

pub(crate) fn electric(r: &mut Rig, paint: Rgba, pal: &Palette) {
    let v = &pal.vehicles;
    let (dark, glass) = (*v.tyres, *v.window);
    let pale = shade(*pal.walls.limewash, 1.02);
    // the pan with the battery in it, the shell, the glass over all, and a pale roof against the sun
    let pan = shade(paint, 0.7);
    r.hull(0.0, &[(-12.2, 1.4, 6.0), (12.2, 1.4, 6.0), (12.8, 4.2, 6.0), (-12.8, 4.2, 6.0)], &[pan], pan);
    r.hull(0.0, &[(-12.8, 4.2, 6.0), (12.8, 4.2, 6.0), (11.4, 7.4, 5.7), (-11.4, 7.4, 5.7)], &[paint], paint);
    r.hull(0.0, &[(-11.4, 7.4, 5.7), (11.4, 7.4, 5.7), (6.4, 11.6, 4.9), (-7.4, 11.6, 4.9)], &[glass, pale, glass], glass);
    let b = if r.near() { 1.0 } else { 0.0 };
    r.hull(0.0, &[(-8.4, 11.2, 5.1), (7.2, 11.2, 5.1), (7.2 - 3.2 * b, 12.8, 5.1 - 1.2 * b), (-8.4 + 3.0 * b, 12.8, 5.1 - 1.2 * b)], &[pale], pale);
    for x in [-8.6, 8.6] {
        r.axle(x, 2.9, 6.4, 2.4, dark, pale);
    }
    r.face(1.0, 12.5, (4.4, 5.7), (-5.2, 5.2), *v.window_lit);
    r.face(-1.0, -12.5, (4.4, 5.7), (-5.2, 5.2), *v.engine_red);
    if r.near() {
        r.post((-0.5, 7.4, 5.7), (-0.5, 11.3, 5.0), 0.7, pale);
        for x in [-5.6, 4.6] {
            r.flanks((x - 0.2, x + 0.2), (2.0, 4.0), 6.0, shade(paint, 0.45));
        }
    }
}
