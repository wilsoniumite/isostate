//! A works of any trade in the look of the years it was built in: the family
//! that `plain::process` draws in one look, seven ages of it.
//!
//! Most of the game's methods have no generator of their own. What such a
//! works looks like is settled here by two things: when it was built (`Age`)
//! and what its process says of itself (`site::Process`: whether it burns
//! fuel and how much, how heavy its goods are, whether it takes current).
//! A works grows by bays, by storeys and by more buildings.
//!
//! The simulation keeps a works' capacity in every year, and `site::stages`
//! reads off it the years the works was much enlarged. `process` draws one
//! such stage in the style of its own year, and takes what `plain::process`
//! takes, and the planner calls it in that function's place where it is asked for a
//! plan in ages (`site::plan_in_ages`), so an old works grows in the looks of
//! its later years. The game draws its works so.
//!
//! | Age | Built | What reads from the play distance |
//! |---|---|---|
//! | `Yard` | to 1789 | stone ranges round open courts |
//! | `Mill` | 1790 to 1879 | brick blocks of storeys, low ridged shops |
//! | `NorthLight` | 1880 to 1924 | a saw-toothed roof, a water tower |
//! | `Daylight` | 1925 to 1949 | pale flat-roofed blocks, mostly glass |
//! | `Portal` | 1950 to 1984 | wide low sheds in coloured sheeting |
//! | `Box` | 1985 to 2029 | one great pale box, docks and a car park |
//! | `HighBay` | from 2030 | the box and a blind tower of racks |

use glam::Vec3;

use super::kit::{Ctx, Face, Fill, Shed, LIFT, SINK};
use crate::old::colour::{lerp, shade, Rgba};
use crate::old::forms::{self, Know, Knows};
use crate::old::hash::{hash2, Seed};
use crate::old::kit::{Detail, Kit, FOOT};
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::scale::{BAY, STOREY};
use crate::old::site::Site;

/// The look a works is built in, by its year and what its builders knew.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Age {
    Yard,
    Mill,
    NorthLight,
    Daylight,
    Portal,
    Box,
    HighBay,
}

impl Age {
    pub const ALL: [Age; 7] = [Age::Yard, Age::Mill, Age::NorthLight, Age::Daylight, Age::Portal, Age::Box, Age::HighBay];

    pub fn label(self) -> &'static str {
        match self {
            Age::Yard => "workshops round a yard",
            Age::Mill => "brick mill",
            Age::NorthLight => "north lights",
            Age::Daylight => "daylight factory",
            Age::Portal => "sheeted sheds",
            Age::Box => "the great box",
            Age::HighBay => "box and high bay",
        }
    }

    /// The first year a works is built so.
    pub fn from(self) -> i32 {
        match self {
            Age::Yard => i32::MIN,
            Age::Mill => 1790,
            Age::NorthLight => 1880,
            Age::Daylight => 1925,
            Age::Portal => 1950,
            Age::Box => 1985,
            Age::HighBay => 2030,
        }
    }

    /// What the builders must know, in the words the town's own buildings use (`forms::Know`).
    pub fn needs(self) -> &'static [Know] {
        match self {
            Age::Yard | Age::Mill | Age::NorthLight => &[],
            Age::Daylight => &[Know::SteelFrame, Know::Concrete],
            Age::Portal | Age::Box | Age::HighBay => &[Know::SteelFrame, Know::MotorCar],
        }
    }

    /// The latest age whose year has come and whose needs the town knows: a
    /// town without the steel frame goes on building north lights in brick.
    pub fn of(year: i32, knows: Knows) -> Age {
        Age::ALL.into_iter().rev().find(|a| a.from() <= year && knows.all(a.needs())).unwrap_or(Age::Yard)
    }
}

/// The roof of the sheeted sheds: weathered dark, with something of the walls'
/// colour, so that they are told from the pale roofs of the boxes after them.
pub(crate) fn portal_roof(hue: Rgba, pal: &Palette) -> Rgba {
    shade(lerp(*pal.modern.shed_roof, hue, 0.35), 0.58)
}

/// The flat roof of the daylight factory: dark felt with the colour of its
/// trade in it, inside a pale rim. The view's own exaggeration: from above a
/// works is mostly roof, and a pale one of grey felt read as litter.
pub(crate) fn daylight_roof(hue: Rgba, pal: &Palette) -> Rgba {
    shade(lerp(*pal.modern.felt, hue, 0.55), 0.85)
}

pub(crate) fn flat_top(c: &mut Ctx, z: f32, len: f32, dep: f32, h: f32, wall: Rgba, roof: Rgba, coping: Rgba) -> Shed {
    c.flat_block(0.0, z, len, dep, h, wall, roof, coping)
}

/// A rectangle of the yard still to be built on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Room {
    x0: f32,
    x1: f32,
    z0: f32,
    z1: f32,
}

impl Room {
    pub(crate) fn w(&self) -> f32 {
        self.x1 - self.x0
    }
    pub(crate) fn d(&self) -> f32 {
        self.z1 - self.z0
    }
    pub(crate) fn x(&self) -> f32 {
        (self.x0 + self.x1) * 0.5
    }
}

// ------------------------------------------------------------------ parts the works' kit has not got

/// A point on a face of a shed: `u` along it (its own x on the long walls,
/// its own z on the ends), `y` up it and `out` before it.
pub(crate) fn on(s: &Shed, face: Face, u: f32, y: f32, out: f32) -> Vec3 {
    let (hl, hd) = (s.len * 0.5, s.dep * 0.5);
    match face {
        Face::Front => s.pt(u, y, hd + out),
        Face::Back => s.pt(u, y, -hd - out),
        Face::EndA => s.pt(hl + out, y, u),
        Face::EndB => s.pt(-hl - out, y, u),
    }
}

pub(crate) fn facing(s: &Shed, face: Face) -> Vec3 {
    on(s, face, 0.0, 0.0, 1.0) - on(s, face, 0.0, 0.0, 0.0)
}

pub(crate) fn long(s: &Shed, face: Face) -> f32 {
    if matches!(face, Face::Front | Face::Back) { s.len } else { s.dep }
}

pub(crate) const FACES: [Face; 4] = [Face::Front, Face::EndA, Face::Back, Face::EndB];

/// How a wall that looks away from the light is shaded, as the kit shades it.
pub(crate) fn shaded(face: Face, col: Rgba) -> Rgba {
    shade(col, match face { Face::Front => 1.0, Face::EndA => 0.93, Face::Back => 0.86, Face::EndB => 0.95 })
}

/// How many strips of rooflight a flat roof has.
pub(crate) fn strips(s: &Shed) -> usize {
    ((s.len / (3.0 * BAY)).floor() as usize).max(1)
}

/// How far a lorry stands out from its dock.
pub(crate) const LORRY: f32 = 0.046;

impl Ctx<'_, '_> {
    /// A flat panel on a face of a shed that stands: sheeting, a pane, a door. It counts as wall.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn panel(&mut self, s: &Shed, face: Face, u0: f32, u1: f32, y0: f32, y1: f32, out: f32, col: Rgba) {
        if self.going_up() || self.far() || u1 - u0 < 1e-4 || y1 - y0 < 1e-4 {
            return;
        }
        let p = [on(s, face, u0, y0, out), on(s, face, u1, y0, out), on(s, face, u1, y1, out), on(s, face, u0, y1, out)];
        self.solid.quad_toward(p, [shaded(face, col); 4], facing(s, face));
    }

    /// A box standing out from a face: a canopy, a porch, a cornice.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ledge(&mut self, s: &Shed, face: Face, u0: f32, u1: f32, y0: f32, y1: f32, out: f32, col: Rgba) {
        if self.going_up() || self.far() {
            return;
        }
        let f = facing(s, face);
        let along = on(s, face, 1.0, 0.0, 0.0) - on(s, face, 0.0, 0.0, 0.0);
        let q = |u: f32, y: f32, o: f32| on(s, face, u, y, o);
        self.solid.quad_toward([q(u0, y0, out), q(u1, y0, out), q(u1, y1, out), q(u0, y1, out)], [shaded(face, col); 4], f);
        self.solid.quad_toward([q(u0, y1, 0.0), q(u1, y1, 0.0), q(u1, y1, out), q(u0, y1, out)], [shade(col, 1.06); 4], Vec3::Y);
        self.solid.quad_toward([q(u0, y0, 0.0), q(u0, y0, out), q(u0, y1, out), q(u0, y1, 0.0)], [shade(col, 0.9); 4], -along);
        self.solid.quad_toward([q(u1, y0, 0.0), q(u1, y0, out), q(u1, y1, out), q(u1, y1, 0.0)], [shade(col, 0.9); 4], along);
    }

    /// A building under a flat roof with a low parapet: its walls bare, for the
    /// caller to glaze or sheet. Going up it is walls alone, as every shed is.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn flat_block(&mut self, x: f32, z: f32, len: f32, dep: f32, h: f32, wall: Rgba, roof: Rgba, coping: Rgba) -> Shed {
        if self.going_up() {
            return self.shed_pitched(x, z, len, dep, h, 0.1, false, wall, roof);
        }
        // (as many of the works' numbers as the shed above takes)
        let gone = self.rnd();
        let s = self.bank(x, z, len, dep, h, false, wall, roof);
        let (hl, hd) = (len * 0.5, dep * 0.5);
        self.note_peak(s.pt(hl, h + 0.002, 0.0));
        self.sheds.push(s);
        if self.far() {
            return s;
        }
        let (t, p) = if self.near() { (0.0013, 0.0022) } else { (0.0022, 0.0026) };
        let top = shade(coping, 1.05);
        let yaw = self.site.yaw;
        for (dx, dz, w, d) in [(0.0, hd - t * 0.5, len, t), (0.0, -hd + t * 0.5, len, t), (hl - t * 0.5, 0.0, t, dep - 2.0 * t), (-hl + t * 0.5, 0.0, t, dep - 2.0 * t)] {
            self.solid.block(s.pt(dx, h, dz), w, d, p, yaw, coping, Some(top), 0.0);
        }
        if self.derelict() {
            // the roof has fallen through in places
            let dark = *self.pal.smoke.soot;
            let n = ((len / (3.0 * BAY)).ceil() as usize).clamp(1, 8);
            for i in 0..n {
                let u = ((i as f32 * 0.37 + gone).fract() - 0.5) * dep * 0.4;
                let (cx, w, d) = (-hl + len * (i as f32 + 0.5) / n as f32, len / n as f32 * 0.32, dep * 0.2);
                self.solid.quad_toward([s.pt(cx - w, h + 0.0006, u + d), s.pt(cx + w * 0.8, h + 0.0006, u + d * 0.7), s.pt(cx + w, h + 0.0006, u - d), s.pt(cx - w * 0.7, h + 0.0006, u - d * 0.8)], [dark; 4], Vec3::Y);
            }
        }
        s
    }

    /// A band of glass along a face: a pane to a bay with a pier between, and
    /// close to the bars of it. The glass of a derelict works is gone.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn glaze(&mut self, s: &Shed, face: Face, u0: f32, u1: f32, y0: f32, y1: f32, pier: f32, glass: Rgba) {
        if self.going_up() || self.far() || u1 - u0 < 0.5 * BAY {
            return;
        }
        let glass = if self.derelict() { *self.pal.smoke.soot } else { glass };
        let bar = self.tone(*self.pal.modern.mullion);
        let n = (((u1 - u0) / (1.15 * BAY)).round() as usize).max(1);
        let w = (u1 - u0) / n as f32;
        for i in 0..n {
            let (a, b) = (u0 + w * i as f32 + pier * 0.5, u0 + w * (i + 1) as f32 - pier * 0.5);
            self.panel(s, face, a, b, y0, y1, 0.0006, glass);
            if self.near() {
                for k in 1..4 {
                    let u = a + (b - a) * k as f32 / 4.0;
                    self.panel(s, face, u - 0.00025, u + 0.00025, y0, y1, 0.0009, bar);
                }
                let rows = (((y1 - y0) / 0.0045).round() as usize).clamp(2, 6);
                for k in 1..rows {
                    let y = y0 + (y1 - y0) * k as f32 / rows as f32;
                    self.panel(s, face, a, b, y - 0.00025, y + 0.00025, 0.001, bar);
                }
            }
        }
    }

    /// Profiled sheeting on a face from `y0` to `y1`: the stanchions showing a
    /// bay apart (or a bay and a half), and close to the ribs between them and the rail they lap at.
    pub(crate) fn sheeting(&mut self, s: &Shed, face: Face, y0: f32, y1: f32, col: Rgba) {
        if self.going_up() || self.far() {
            return;
        }
        let len = long(s, face);
        let n = ((len / if self.near() { BAY } else { 1.5 * BAY }).round() as usize).max(1);
        let t = if self.near() { 0.0006 } else { 0.0009 };
        for i in 0..=n {
            let u = (-0.5 + i as f32 / n as f32) * len;
            let u = u.clamp(-len * 0.5 + t, len * 0.5 - t);
            self.panel(s, face, u - t, u + t, y0, y1, 0.0006, shade(col, 0.9));
            if self.near() && i < n {
                for k in 1..7 {
                    let u = (-0.5 + (i as f32 + k as f32 / 7.0) / n as f32) * len;
                    self.panel(s, face, u - 0.00025, u + 0.00025, y0, y1, 0.0003, shade(col, 0.94));
                }
            }
        }
        if self.near() {
            let y = y0 + (y1 - y0) * 0.5;
            self.panel(s, face, -len * 0.5, len * 0.5, y - 0.0003, y + 0.0003, 0.0008, shade(col, 0.86));
        }
    }

    /// Loading docks along a stretch of a face: a door to every bay and a half
    /// under its canopy, and at some of them, while the works is at work, a lorry.
    pub(crate) fn docks(&mut self, s: &Shed, face: Face, u0: f32, u1: f32, most: usize, paint: Rgba, lorries: bool) {
        let pitch = 1.7 * BAY;
        let n = (((u1 - u0) / pitch).floor() as usize).min(most);
        if n == 0 {
            return;
        }
        let mid = (u0 + u1) * 0.5;
        let (door, frame) = (self.tone(shade(paint, 0.8)), self.tone(*self.pal.modern.mullion));
        let light = self.tone(*self.pal.modern.cladding_white);
        for i in 0..n {
            let u = mid + (i as f32 - (n as f32 - 1.0) * 0.5) * pitch;
            let away = self.rnd();
            self.panel(s, face, u - 0.0066, u + 0.0066, 0.0016, 0.0156, 0.0010, frame);
            self.panel(s, face, u - 0.0052, u + 0.0052, 0.003, 0.0142, 0.0015, door);
            self.ledge(s, face, u - 0.0072, u + 0.0072, 0.0162, 0.0182, 0.0045, light);
            if lorries && self.busy() && !self.far() && away < 0.55 {
                self.lorry(on(s, face, u, 0.0, 0.0), facing(s, face), away / 0.55);
            }
        }
    }

    /// A lorry backed up to a dock at `p`, standing out along `dir` (the building forms' lorry).
    pub(crate) fn lorry(&mut self, p: Vec3, dir: Vec3, n: f32) {
        let site = self.site.moved(p + Vec3::Y * LIFT, dir.x.atan2(dir.z));
        let t = forms::Tones::of(self.pal);
        let mut k = Kit::new(&mut *self.solid, &site, self.pal, self.w.detail, 0.0);
        forms::sheds::lorry(&mut k, 0.0, 0.0046, &t, n);
    }

    /// A car park over a patch of the yard: rows of marked bays, and in them,
    /// while the works is at work, the cars of a share `full` of the bays.
    pub(crate) fn car_park(&mut self, r: Room, full: f32) {
        let (bay, deep, aisle) = (0.0072, 0.0125, 0.012);
        if r.w() < 3.0 * bay || r.d() < deep {
            return;
        }
        let up = Vec3::Y * (LIFT + 0.0014);
        let (light, line) = (*self.pal.ground.tarmac_worn, *self.pal.ground.road_line);
        let q = [self.at(r.x0, r.z1) + up, self.at(r.x1, r.z1) + up, self.at(r.x1, r.z0) + up, self.at(r.x0, r.z0) + up];
        self.flat.quad(q[0], q[1], q[2], q[3], light);
        let cols = (r.w() / bay).floor() as usize;
        let x0 = r.x() - cols as f32 * bay * 0.5;
        let along = self.at(0.0, 1.0) - self.at(0.0, 0.0);
        let mut z = r.z0;
        let mut row = 0;
        while z + deep <= r.z1 + 1e-5 {
            for i in 0..=cols {
                let x = x0 + i as f32 * bay;
                let l = up + Vec3::Y * 0.0008;
                let p = [self.at(x - 0.0004, z + deep) + l, self.at(x + 0.0004, z + deep) + l, self.at(x + 0.0004, z) + l, self.at(x - 0.0004, z) + l];
                self.flat.quad(p[0], p[1], p[2], p[3], line);
            }
            for i in 0..cols {
                let (here, paint) = (self.rnd(), self.rnd());
                if here < full && self.busy() && !self.far() {
                    let col = forms::paintwork(self.pal, paint);
                    let p = self.at(x0 + (i as f32 + 0.5) * bay, z + deep * 0.5) + up;
                    forms::car(self.solid, p, along, col, self.pal);
                }
            }
            // two rows back to back, then the way between them
            z += deep + if row % 2 == 0 { aisle } else { 0.001 };
            row += 1;
        }
    }

    /// Plant on a flat roof: air handlers in a loose row, only what the size of the roof asks.
    pub(crate) fn roof_plant(&mut self, s: &Shed, most: usize, strips: usize) {
        let n = self.fit(s.len - 0.02, 0.05, most);
        let col = self.tone(*self.pal.modern.cladding_white);
        for i in 0..n {
            // (from its seed itself and not its next number, so that it stands where it stood when the works goes idle)
            let (sx, at) = ((self.w.seed.u * 65_521.0) as i32, (s.x * 1e4) as i32 + i as i32 * 977);
            let (a, b) = (hash2(at, sx, 307), hash2(at, sx, 311));
            if self.far() || self.going_up() || self.derelict() {
                continue;
            }
            let mut t = (i as f32 + 0.3 + 0.4 * a) / n as f32;
            if strips > 0 {
                // (between two strips of rooflight, never on one)
                let k = strips as f32;
                t = if strips == 1 { 0.5 + if a < 0.5 { -0.27 } else { 0.27 } } else { (t * k).round().clamp(1.0, k - 1.0) / k };
            }
            let x = -s.len * 0.5 + s.len * t;
            let z = (b - 0.5) * s.dep * 0.5;
            let (w, d, h) = (0.011 + 0.005 * b, 0.0075, 0.0042 + 0.002 * a);
            let p = s.pt(x, s.h, z);
            let yaw = self.site.yaw;
            self.solid.block(p, w, d, h, yaw, shade(col, 0.86), Some(shade(col, 0.96)), 0.0);
            if self.near() {
                // the fan on its top, and the duct from it into the roof
                self.solid.frustum_turned(p + Vec3::Y * h, 0.0026, 0.0026, 0.0009, 8, 0.0, 0.0, shade(col, 0.6), Some(*self.pal.modern.mullion));
                self.solid.block(s.pt(x + w * 0.5 + 0.0025, s.h, z), 0.005, 0.003, h * 0.55, yaw, shade(col, 0.8), Some(shade(col, 0.9)), 0.0);
            }
        }
    }

    /// Strips of rooflight across a flat roof, one to every three bays.
    pub(crate) fn roof_strips(&mut self, s: &Shed) {
        if self.far() || self.going_up() || self.derelict() {
            return;
        }
        let n = strips(s);
        let glass = *self.pal.glass.roof_light;
        for i in 0..n {
            let x = -s.len * 0.5 + s.len * (i as f32 + 0.5) / n as f32;
            let (w, d, y) = (0.0032, s.dep * 0.5 - 0.009, s.h + 0.0012);
            self.solid.quad_toward([s.pt(x - w, y, d), s.pt(x + w, y, d), s.pt(x + w, y, -d), s.pt(x - w, y, -d)], [glass; 4], Vec3::Y);
        }
    }

    /// A round silo on its skirt under a low cone.
    pub(crate) fn silo(&mut self, x: f32, z: f32, r: f32, h: f32, col: Rgba) {
        let p = self.at(x, z);
        let col = self.tone(col);
        let sides = if self.far() { 6 } else if self.near() { 12 } else { 8 };
        if self.going_up() {
            self.solid.frustum_turned(p, r, r, h * 0.4, sides, 0.0, SINK, col, Some(shade(col, 0.5)));
            return;
        }
        self.solid.frustum_turned(p, r, r, h, sides, 0.0, SINK, col, None);
        self.solid.frustum_turned(p + Vec3::Y * h, r + 0.0004, r * 0.25, r * 0.45, sides, 0.0, 0.0, shade(col, 1.08), Some(shade(col, 0.9)));
        if self.near() {
            for t in [0.12, 0.34, 0.56, 0.78] {
                self.solid.frustum_turned(p + Vec3::Y * h * t, r + 0.0005, r + 0.0005, 0.0009, sides, 0.0, 0.0, shade(col, 0.86), None);
            }
        }
    }

    /// A water tower: an iron tank on four braced legs, for the fire mains of a
    /// works of many hands under one roof.
    pub(crate) fn water_tower(&mut self, x: f32, z: f32, h: f32, r: f32) {
        let p = self.at(x, z);
        let iron = self.tone(*self.pal.iron.plate);
        let legs = h * if self.going_up() { 0.5 } else { 1.0 };
        let t = if self.near() { 0.0014 } else { 0.0022 };
        let foot = |c: &Ctx, i: usize, k: f32| {
            let (sx, sz) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][i % 4];
            let o = r * (0.95 - 0.25 * k);
            c.at(x + sx * o, z + sz * o) + Vec3::Y * legs * k
        };
        if !self.far() {
            for i in 0..4 {
                let (a, b) = (foot(self, i, 0.0) - Vec3::Y * 0.003, foot(self, i, 1.0));
                self.solid.beam(a, b, t, iron);
                if self.near() {
                    for (k0, k1) in [(0.05, 0.5), (0.5, 0.95)] {
                        let (a, b) = (foot(self, i, k0), foot(self, i + 1, k1));
                        self.solid.beam(a, b, 0.0007, iron);
                    }
                }
            }
        }
        if self.going_up() || self.derelict() {
            return;
        }
        let col = lerp(iron, *self.pal.modern.copper, 0.35);
        let sides = if self.near() { 12 } else { 8 };
        let tall = r * 1.5;
        self.solid.frustum_turned(p + Vec3::Y * h, r, r, tall, sides, 0.0, 0.0, col, None);
        self.solid.frustum_turned(p + Vec3::Y * (h + tall), r + 0.0008, 0.0, r * 0.6, sides, 0.0, 0.0, shade(col, 0.85), None);
        if self.near() {
            for k in [0.05, 0.5, 0.92] {
                self.solid.frustum_turned(p + Vec3::Y * (h + tall * k), r + 0.0005, r + 0.0005, 0.0008, sides, 0.0, 0.0, shade(col, 0.8), None);
            }
        }
        self.note_peak(p + Vec3::Y * (h + tall + r * 0.6));
    }

    /// Glazed monitors along a flat roof: long raised boxes, glass down both sides.
    pub(crate) fn monitors(&mut self, s: &Shed, frame: Rgba) {
        if self.far() || self.going_up() || self.derelict() {
            return;
        }
        let n = self.fit(s.dep - 0.008, 0.034, 5);
        let (len, wide, tall) = (s.len - 0.014, 0.013, 0.0068);
        let yaw = self.site.yaw;
        for i in 0..n {
            let z = s.dep * (-0.5 + (i as f32 + 0.5) / n as f32);
            let p = s.pt(0.0, s.h, z);
            self.solid.block(p, len, wide, tall, yaw, *self.pal.glass.roof_light, None, 0.0);
            self.solid.block(p + Vec3::Y * tall, len + 0.0024, wide + 0.0024, 0.0014, yaw, frame, Some(shade(frame, 0.94)), 0.0);
            if self.near() {
                let bays = ((len / BAY).round() as usize).max(2);
                let bar = *self.pal.modern.mullion;
                for b in 1..bays {
                    let x = -len * 0.5 + len * b as f32 / bays as f32;
                    for side in [-1.0f32, 1.0] {
                        let zz = z + side * (wide * 0.5 + 0.0004);
                        let q = [s.pt(x - 0.0004, s.h, zz), s.pt(x + 0.0004, s.h, zz), s.pt(x + 0.0004, s.h + tall, zz), s.pt(x - 0.0004, s.h + tall, zz)];
                        self.solid.quad_toward(q, [bar; 4], s.pt(0.0, 0.0, side) - s.pt(0.0, 0.0, 0.0));
                    }
                }
            }
        }
    }

    /// Ribbons of window round a block, storey over storey, with coloured panels under them.
    pub(crate) fn ribbons(&mut self, s: &Shed, storeys: usize, under: Rgba, glass: Rgba) {
        for f in [Face::Front, Face::EndA, Face::EndB] {
            let l = long(s, f);
            for k in 0..storeys {
                let y = k as f32 * STOREY;
                self.panel(s, f, -l * 0.5 + 0.001, l * 0.5 - 0.001, y + 0.0018, y + 0.0064, 0.0005, under);
                self.glaze(s, f, -l * 0.5 + 0.001, l * 0.5 - 0.001, y + 0.0068, y + 0.0178, 0.0009, glass);
            }
        }
        let door = self.tone(*self.pal.modern.mullion);
        self.panel(s, Face::Front, -0.004, 0.004, 0.0, 0.0142, 0.0016, door);
        self.ledge(s, Face::Front, -0.0075, 0.0075, 0.0155, 0.0173, 0.006, *self.pal.modern.cladding_white);
    }
}

// ------------------------------------------------------------------ the seven ages

/// The granary of a works that takes dry stuff by the load: a tower with a
/// pyramid roof over the end of its block, where the hoists lift the stuff to
/// the top floor. `x` is the end of the block.
pub(crate) fn granary(c: &mut Ctx, x: f32, z: f32, deep: f32, h: f32) {
    let side = deep * 0.96;
    let (wall, roof) = (c.tone(*c.pal.stone.works), c.roofing());
    c.tower(x + side * 0.5 - 0.0005, z, side, h + 1.3 * STOREY, wall, roof);
}

