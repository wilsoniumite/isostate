//! What digs and what hauls in an open pit, each a few dozen triangles: men
//! and barrows, a horse gin, a derrick; a steam shovel with its tramway; a
//! dragline and tipper lorries; hydraulic diggers and great haul trucks; and
//! the driverless machines after them. Each is built in a frame of its own
//! (`Rig`): +x is the way it faces, y up from the ground it stands on.
//!
//! They are drawn chunky and a little too big for the pit, as a toy's are,
//! and sized off the houses: a storey is 0.0205 and a man 0.012.

use glam::{Quat, Vec3};

use crate::old::colour::{lerp, shade, Rgba};
use crate::old::kit::Detail;
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;

/// A frame to build a machine in: where it stands, the way it faces, how big it is.
pub(crate) struct Rig<'a> {
    b: &'a mut MeshBuf,
    o: Vec3,
    q: Quat,
    s: f32,
    detail: Detail,
}

/// The turn that takes +x to a way on the level, and up by its rise.
pub(crate) fn facing(way: Vec3) -> Quat {
    let level = way.x.hypot(way.z).max(1e-6);
    Quat::from_rotation_y((-way.z).atan2(way.x)) * Quat::from_rotation_z(way.y.atan2(level))
}

pub(crate) const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

impl<'a> Rig<'a> {
    pub fn new(b: &'a mut MeshBuf, o: Vec3, q: Quat, s: f32, detail: Detail) -> Rig<'a> {
        Rig { b, o, q, s, detail }
    }

    pub(crate) fn near(&self) -> bool {
        self.detail == Detail::Near
    }

    pub(crate) fn far(&self) -> bool {
        self.detail == Detail::Far
    }

    pub fn p(&self, v: Vec3) -> Vec3 {
        self.o + self.q * (v * self.s)
    }

    /// The same place, turned further about the upright.
    pub(crate) fn slewed(&mut self, yaw: f32) -> Rig<'_> {
        Rig { q: self.q * Quat::from_rotation_y(yaw), b: self.b, o: self.o, s: self.s, detail: self.detail }
    }

    /// A box whose head may be narrower or wider than its foot: each is x0, x1, z0, z1.
    pub fn hexa(&mut self, foot: [f32; 4], y0: f32, head: [f32; 4], y1: f32, col: Rgba, top: Option<Rgba>) {
        let c = |r: [f32; 4], y: f32| [V(r[0], y, r[3]), V(r[1], y, r[3]), V(r[1], y, r[2]), V(r[0], y, r[2])];
        let (f, h) = (c(foot, y0).map(|v| self.p(v)), c(head, y1).map(|v| self.p(v)));
        for (i, (out, k)) in [(Vec3::Z, 1.0), (Vec3::X, 0.93), (Vec3::NEG_Z, 0.86), (Vec3::NEG_X, 0.95)].into_iter().enumerate() {
            let j = (i + 1) % 4;
            let c = shade(col, k);
            self.b.quad_toward([f[i], f[j], h[j], h[i]], [shade(c, 0.82), shade(c, 0.82), c, c], self.q * out);
        }
        if let Some(t) = top {
            self.b.quad_toward([h[0], h[1], h[2], h[3]], [t; 4], self.q * Vec3::Y);
        }
    }

    pub fn cube(&mut self, x: (f32, f32), y: (f32, f32), z: (f32, f32), col: Rgba) {
        let r = [x.0, x.1, z.0, z.1];
        self.hexa(r, y.0, r, y.1, col, Some(shade(col, 1.08)));
    }

    /// A bar, never thinner than its level of detail may draw.
    pub fn bar(&mut self, a: Vec3, b: Vec3, t: f32, col: Rgba) {
        let t = (t * self.s).max(if self.near() { 0.0007 } else { 0.0016 });
        let (a, b) = (self.p(a), self.p(b));
        self.b.beam(a, b, t, col);
    }

    /// A pair of wheels on one axle, `half` out from the middle to their outer sides.
    pub(crate) fn axle(&mut self, x: f32, r: f32, half: f32, wide: f32, col: Rgba) {
        if !self.near() {
            self.cube((x - r * 0.8, x + r * 0.8), (0.0, r * 1.5), (-half, half), col);
            return;
        }
        const N: usize = 8;
        let rim = |i: usize| {
            let a = (i as f32 + 0.5) / N as f32 * std::f32::consts::TAU;
            (x + r * a.cos(), r + r * a.sin(), a)
        };
        for side in [-1.0f32, 1.0] {
            let (zo, zi) = (half * side, (half - wide) * side);
            for i in 0..N {
                let ((x0, y0, a0), (x1, y1, _)) = (rim(i), rim(i + 1));
                let up = self.q * V((a0 + 0.39).cos(), (a0 + 0.39).sin(), 0.0);
                let p = [V(x0, y0, zi), V(x1, y1, zi), V(x1, y1, zo), V(x0, y0, zo)].map(|v| self.p(v));
                self.b.quad_toward(p, [shade(col, 0.9); 4], up);
                let p = [V(x, r, zo), V(x0, y0, zo), V(x1, y1, zo)].map(|v| self.p(v));
                self.b.tri_toward(p, [shade(col, 1.9), col, col], self.q * (Vec3::Z * side));
            }
        }
    }

    /// Two crawler tracks and what joins them.
    pub(crate) fn crawlers(&mut self, half_len: f32, half: f32, wide: f32, h: f32, col: Rgba) {
        if self.far() {
            self.cube((-half_len, half_len), (0.0, h), (-half, half), col);
            return;
        }
        if !self.near() {
            for (z0, z1) in [(half - wide, half), (-half, wide - half)] {
                self.cube((-half_len * 0.94, half_len * 0.94), (0.0, h), (z0, z1), col);
            }
            return;
        }
        for s in [-1.0f32, 1.0] {
            let (z0, z1) = if s > 0.0 { (half - wide, half) } else { (-half, wide - half) };
            // a track is longer at its middle than on the ground
            self.hexa([-half_len * 0.72, half_len * 0.72, z0, z1], 0.0, [-half_len, half_len, z0, z1], h * 0.5, col, None);
            self.hexa([-half_len, half_len, z0, z1], h * 0.5, [-half_len * 0.78, half_len * 0.78, z0, z1], h, col, Some(shade(col, 1.3)));
        }
        self.cube((-half_len * 0.4, half_len * 0.4), (h * 0.35, h * 1.15), (wide - half, half - wide), shade(col, 0.9));
    }

    /// A bucket hung or held by its back edge at `at`, its mouth forward.
    pub(crate) fn bucket(&mut self, at: Vec3, size: f32, col: Rgba) {
        let (x, y) = (at.x, at.y);
        let h = size * 0.5;
        self.hexa([x - h * 0.7, x + h * 0.7, -h, h], y - size * 0.85, [x - h, x + h * 1.2, -h, h], y, col, Some(shade(col, 0.5)));
        if self.near() {
            for i in 0..3 {
                let z = (i as f32 - 1.0) * h * 0.7;
                self.hexa([x + h * 0.7, x + h * 1.5, z - 0.001, z + 0.001], y - size * 0.95, [x + h * 0.6, x + h * 1.1, z - 0.001, z + 0.001], y - size * 0.6, shade(col, 1.4), Some(col));
            }
        }
    }

    /// A lattice boom: close to, its chords and their lacing; from further off one bar.
    pub(crate) fn boom(&mut self, a: Vec3, b: Vec3, half: f32, col: Rgba) {
        if !self.near() {
            self.bar(a, b, half * 1.5, col);
            return;
        }
        const N: usize = 5;
        let side = |s: f32, k: f32| a.lerp(b, k) + V(0.0, 0.0, s * half * (1.0 - 0.55 * k));
        let below = Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2) * (b - a).normalize();
        let under = |k: f32| a.lerp(b, k) + below * half * 1.3 * (1.0 - 0.6 * k);
        for s in [-1.0, 1.0] {
            self.bar(side(s, 0.0), side(s, 1.0), 0.0019, col);
        }
        self.bar(under(0.0), under(1.0), 0.0019, shade(col, 0.9));
        for i in 0..N {
            let (k0, k1) = (i as f32 / N as f32, (i as f32 + 1.0) / N as f32);
            self.bar(side(-1.0, k0), side(1.0, k1), 0.001, shade(col, 0.9));
            for s in [-1.0, 1.0] {
                self.bar(under(k0), side(s, (k0 + k1) * 0.5), 0.001, shade(col, 0.85));
                self.bar(side(s, (k0 + k1) * 0.5), under(k1), 0.001, shade(col, 0.85));
            }
        }
    }
}

// ------------------------------------------------------------------ by hand

/// A man at work, and his barrow if he has one. (Close to only.)
pub(crate) fn man(r: &mut Rig, coat: Rgba, barrow: bool, pal: &Palette) {
    if !r.near() {
        // (three sides of a post: he is half a pixel)
        r.b.frustum_turned(r.o, 0.003 * r.s, 0.0018 * r.s, 0.0125 * r.s, 3, 0.4, 0.0, coat, None);
        return;
    }
    r.cube((-0.0014, 0.0014), (0.0, 0.0052), (-0.0017, 0.0017), *pal.vehicles.cart_wheels);
    r.hexa([-0.0015, 0.0015, -0.002, 0.002], 0.0052, [-0.0013, 0.0013, -0.0025, 0.0025], 0.0096, coat, Some(coat));
    r.cube((-0.0013, 0.0013), (0.0098, 0.0122), (-0.0013, 0.0013), *pal.walls.rose);
    r.cube((-0.0016, 0.0018), (0.0122, 0.0131), (-0.0016, 0.0016), *pal.timber.barn_tarred);
    if barrow {
        let wood = *pal.vehicles.cart_wood;
        r.hexa([0.0055, 0.0095, -0.0018, 0.0018], 0.0024, [0.0042, 0.0112, -0.003, 0.003], 0.0056, wood, Some(shade(wood, 0.55)));
        r.bar(V(0.0012, 0.0055, 0.0022), V(0.0115, 0.0022, 0.0008), 0.0009, wood);
        r.bar(V(0.0012, 0.0055, -0.0022), V(0.0115, 0.0022, -0.0008), 0.0009, wood);
        r.cube((0.0112, 0.0138), (0.0, 0.0026), (-0.0006, 0.0006), *pal.vehicles.cart_wheels);
    }
}

pub(crate) fn horse(r: &mut Rig, x: f32, z: f32, col: Rgba) {
    r.cube((x - 0.0075, x + 0.0065), (0.0062, 0.0118), (z - 0.0026, z + 0.0026), col);
    r.hexa([x + 0.0045, x + 0.0075, z - 0.0015, z + 0.0015], 0.0095, [x + 0.0072, x + 0.0118, z - 0.0013, z + 0.0013], 0.0165, col, Some(shade(col, 0.8)));
    if r.near() {
        for (dx, dz) in [(-0.0066, -0.0017), (-0.0066, 0.0017), (0.0052, -0.0017), (0.0052, 0.0017)] {
            r.cube((x + dx - 0.0008, x + dx + 0.0008), (0.0, 0.0064), (z + dz - 0.0008, z + dz + 0.0008), shade(col, 0.8));
        }
    } else {
        r.cube((x - 0.0068, x + 0.0058), (0.0, 0.0064), (z - 0.0013, z + 0.0013), shade(col, 0.7));
    }
}

/// A horse and cart with what the pit gives in it.
pub(crate) fn cart(r: &mut Rig, load: Rgba, pal: &Palette) {
    let v = &pal.vehicles;
    r.axle(-0.011, 0.0055, 0.0072, 0.0015, *v.cart_wheels);
    r.hexa([-0.02, -0.003, -0.005, 0.005], 0.0058, [-0.021, -0.002, -0.0062, 0.0062], 0.0115, *v.cart_wood, Some(shade(*v.cart_wood, 0.7)));
    r.hexa([-0.0195, -0.0035, -0.0052, 0.0052], 0.0112, [-0.014, -0.009, -0.0015, 0.0015], 0.0152, load, Some(load));
    horse(r, 0.013, 0.0, *v.horse);
    if r.near() {
        for z in [-0.0036, 0.0036] {
            r.bar(V(-0.003, 0.0076, z), V(0.017, 0.0088, z), 0.0009, *v.cart_wood);
        }
    }
}

/// A horse gin: a drum on an upright shaft under a light frame, turned by a
/// horse walking round it, the rope going off to sheer legs at the pit's lip.
pub(crate) fn gin(r: &mut Rig, rope_to: Option<Vec3>, walking: bool, pal: &Palette) {
    let wood = *pal.timber.headframe;
    for z in [-0.021, 0.021] {
        r.bar(V(0.0, 0.0, z), V(0.0, 0.028, z), 0.0026, wood);
    }
    r.bar(V(0.0, 0.028, -0.022), V(0.0, 0.028, 0.022), 0.0026, wood);
    r.bar(V(0.0, 0.0, 0.0), V(0.0, 0.028, 0.0), 0.0026, wood);
    let (o, s) = (r.p(V(0.0, 0.0165, 0.0)), r.s);
    let drum = *pal.timber.scaffold_pole;
    let sides = if r.near() { 9 } else { 6 };
    r.b.frustum_turned(o, 0.0105 * s, 0.0105 * s, 0.0085 * s, sides, 0.2, 0.0, drum, Some(shade(drum, 1.1)));
    r.bar(V(-0.017, 0.0125, 0.0), V(0.017, 0.0125, 0.0), 0.0022, wood);
    if walking {
        let mut round = r.slewed(0.5);
        horse(&mut round, 0.002, 0.0165, *pal.vehicles.horse);
    }
    if let Some(to) = rope_to {
        let t = if r.near() { 0.0009 } else { 0.0014 };
        r.b.beam(o + Vec3::Y * 0.006 * s, to, t, *pal.rail.rope);
    }
}

/// Sheer legs at the lip of a pit, with a tub on the rope. It gives back the
/// place its pulley hangs at.
pub(crate) fn sheer_legs(r: &mut Rig, pal: &Palette) -> Vec3 {
    let wood = *pal.timber.headframe;
    let top = V(0.006, 0.034, 0.0);
    for f in [V(-0.014, -0.004, 0.0), V(0.004, -0.004, -0.013), V(0.004, -0.004, 0.013)] {
        r.bar(f, top, 0.0026, wood);
    }
    r.bar(top, V(0.006, 0.013, 0.0), 0.0009, *pal.rail.rope);
    r.hexa([0.003, 0.009, -0.003, 0.003], 0.007, [0.0022, 0.0098, -0.0038, 0.0038], 0.013, *pal.timber.boards, Some(shade(*pal.timber.boards, 0.6)));
    r.p(top)
}

/// A quarry's derrick: a mast held up by guys, a jib from its foot, and a
/// sawn block on the hook. Of timber, and later of iron.
pub(crate) fn derrick(r: &mut Rig, iron: bool, hung: bool, block: Rgba, pal: &Palette) {
    let col = if iron { *pal.rail.girder } else { *pal.timber.headframe };
    let (top, tip) = (V(0.0, 0.078, 0.0), V(0.054, 0.058, 0.0));
    r.bar(V(0.0, -0.006, 0.0), top, 0.0036, col);
    if r.far() {
        return;
    }
    r.bar(V(0.002, 0.008, 0.0), tip, 0.0032, col);
    r.bar(top, tip, 0.0012, *pal.rail.rope);
    let low = if hung { 0.03 } else { 0.048 };
    r.bar(tip, V(tip.x, low, 0.0), 0.0012, *pal.rail.rope);
    if hung {
        r.cube((tip.x - 0.006, tip.x + 0.006), (low - 0.0085, low), (-0.0045, 0.0045), block);
    }
    if r.near() {
        for (x, z) in [(-0.05, 0.0), (-0.022, 0.04), (-0.022, -0.04)] {
            r.bar(top, V(x, -0.002, z), 0.0008, *pal.rail.rope);
        }
        r.cube((-0.006, 0.006), (0.0, 0.0075), (-0.006, 0.006), *pal.timber.scaffold_pole);
    }
}

// ------------------------------------------------------------------ by steam

/// How far before its middle a steam shovel's dipper reaches.
pub(crate) const SHOVEL_REACH: f32 = 0.05;

/// A steam shovel on its length of track. It gives back the top of its stack.
pub(crate) fn steam_shovel(r: &mut Rig, pal: &Palette) -> Vec3 {
    let (red, black, iron) = (*pal.vehicles.engine_red, *pal.vehicles.engine_black, *pal.iron.plate);
    r.cube((-0.026, 0.02), (0.0024, 0.0076), (-0.0095, 0.0095), black);
    r.cube((-0.026, 0.006), (0.0076, 0.0225), (-0.0105, 0.0105), red);
    r.hexa([-0.0285, 0.0085, -0.0125, 0.0125], 0.0225, [-0.0265, 0.0065, -0.006, 0.006], 0.0262, shade(black, 1.6), Some(shade(black, 1.9)));
    let (heel, tip, peak) = (V(0.013, 0.0095, 0.0), V(0.046, 0.0415, 0.0), V(0.007, 0.038, 0.0));
    r.bar(heel, tip, 0.0056, shade(red, 0.9));
    let (stack, s) = (r.p(V(-0.02, 0.024, 0.0)), r.s);
    let sides = if r.near() { 7 } else { 5 };
    r.b.frustum_turned(stack, 0.0036 * s, 0.003 * s, 0.0165 * s, sides, 0.0, 0.0, black, Some(*pal.smoke.soot));
    let smoke = stack + Vec3::Y * 0.0165 * s;
    if r.far() {
        return smoke;
    }
    // the A-frame that holds the boom up, the stick through it, and the dipper
    for z in [-0.0085, 0.0085] {
        r.bar(V(0.0135, 0.0076, z), peak, 0.0022, iron);
    }
    r.bar(peak, tip, 0.0014, iron);
    r.bar(V(0.019, 0.029, 0.0), V(SHOVEL_REACH, 0.014, 0.0), 0.0034, *pal.timber.scaffold_pole);
    r.bar(tip, V(SHOVEL_REACH, 0.0165, 0.0), 0.0012, iron);
    r.bucket(V(SHOVEL_REACH + 0.002, 0.015, 0.0), 0.0125, iron);
    if r.near() {
        // its windows, and the wheels it stands on
        let glass = *pal.vehicles.window;
        for z in [-0.0108, 0.0108] {
            r.cube((-0.004, 0.0035), (0.0125, 0.0195), (z - 0.0004, z + 0.0004), glass);
            r.cube((-0.018, -0.01), (0.0125, 0.0195), (z - 0.0004, z + 0.0004), glass);
        }
        for x in [-0.02, -0.011, 0.007, 0.0155] {
            r.axle(x, 0.0031, 0.0088, 0.0018, iron);
        }
    }
    smoke
}

/// The tramway's little tank engine. It gives back the top of its chimney.
pub(crate) fn pug(r: &mut Rig, pal: &Palette) -> Vec3 {
    let v = &pal.vehicles;
    r.cube((-0.0145, 0.0145), (0.0028, 0.0062), (-0.006, 0.006), *v.engine_black);
    r.cube((-0.003, 0.013), (0.0062, 0.0148), (-0.0048, 0.0048), *v.engine);
    r.cube((-0.0135, -0.003), (0.0062, 0.0182), (-0.006, 0.006), *v.engine);
    r.cube((-0.015, -0.0015), (0.0182, 0.0204), (-0.0072, 0.0072), *v.engine_black);
    let (o, s) = (r.p(V(0.0095, 0.0148, 0.0)), r.s);
    r.b.frustum_turned(o, 0.0022 * s, 0.0027 * s, 0.0085 * s, 5, 0.0, 0.0, *v.engine_black, Some(*pal.smoke.soot));
    if r.near() {
        for x in [-0.0085, 0.006] {
            r.axle(x, 0.0036, 0.0062, 0.0014, *v.engine_red);
        }
        let d = r.p(V(0.002, 0.0148, 0.0));
        r.b.frustum_turned(d, 0.0022 * s, 0.0014 * s, 0.0034 * s, 5, 0.0, 0.0, *v.engine_brass, Some(*v.engine_brass));
    }
    o + Vec3::Y * 0.0085 * s
}

/// A tipping wagon of the tramway, heaped or empty.
pub(crate) fn wagon(r: &mut Rig, load: Option<Rgba>, pal: &Palette) {
    let wood = *pal.vehicles.coal_wagon;
    r.cube((-0.0085, 0.0085), (0.0022, 0.005), (-0.004, 0.004), *pal.vehicles.engine_black);
    r.hexa([-0.0065, 0.0065, -0.0035, 0.0035], 0.005, [-0.0088, 0.0088, -0.0062, 0.0062], 0.0118, wood, Some(shade(wood, 0.6)));
    if let Some(c) = load {
        r.hexa([-0.008, 0.008, -0.0054, 0.0054], 0.0114, [-0.0035, 0.0035, -0.0015, 0.0015], 0.0152, c, Some(c));
    }
    if r.near() {
        for x in [-0.0054, 0.0054] {
            r.axle(x, 0.0024, 0.0048, 0.001, *pal.iron.plate);
        }
    }
}

// ------------------------------------------------------------------ by motor

/// How far before its middle a dragline's bucket hangs.
pub(crate) const DRAG_REACH: f32 = 0.082;

/// A dragline: a house on crawlers, a long lattice boom held from a mast,
/// and a bucket on ropes let down `drop` below the ground it stands on.
pub(crate) fn dragline(r: &mut Rig, drop: f32, pal: &Palette) {
    let (green, dark, rope) = (*pal.vehicles.engine, *pal.vehicles.engine_black, shade(*pal.iron.plate, 0.8));
    r.crawlers(0.0175, 0.0165, 0.0085, 0.0085, dark);
    r.cube((-0.024, 0.0125), (0.0095, 0.0285), (-0.0145, 0.0145), green);
    let (heel, tip, peak) = (V(0.0125, 0.0125, 0.0), V(DRAG_REACH, 0.074, 0.0), V(-0.002, 0.051, 0.0));
    let steel = *pal.brick.red;
    if r.far() {
        r.bar(heel, tip, 0.0045, steel);
        return;
    }
    r.hexa([-0.026, 0.0145, -0.0165, 0.0165], 0.0285, [-0.024, 0.0125, -0.008, 0.008], 0.0325, shade(green, 0.8), Some(shade(green, 0.9)));
    r.boom(heel, tip, 0.0036, steel);
    for z in [-0.0095, 0.0095] {
        r.bar(V(0.0085, 0.0285, z), peak, 0.002, steel);
    }
    r.bar(V(-0.021, 0.0285, 0.0), peak, 0.002, steel);
    r.bar(peak, tip, 0.001, rope);
    let at = V(DRAG_REACH, 0.014 - drop, 0.0);
    r.bar(tip, at, 0.001, rope);
    r.bar(at, V(0.0125, 0.013, 0.0), 0.001, rope);
    r.bucket(at, 0.0155, *pal.iron.plate);
    if r.near() {
        r.cube((0.0055, 0.0131), (0.0165, 0.0255), (0.0065, 0.0151), *pal.vehicles.window);
        for x in [-0.019, -0.01] {
            r.cube((x, x + 0.006), (0.0145, 0.0235), (0.0142, 0.0149), shade(green, 0.7));
            r.cube((x, x + 0.006), (0.0145, 0.0235), (-0.0149, -0.0142), shade(green, 0.7));
        }
    }
}

/// A tipper lorry of the middle of the twentieth century.
pub(crate) fn tipper(r: &mut Rig, load: Option<Rgba>, pal: &Palette) {
    let (paint, dark, tub) = (*pal.vehicles.engine_red, *pal.vehicles.engine_black, *pal.vehicles.digger);
    for x in [-0.0165, 0.0175] {
        r.axle(x, 0.0046, 0.0092, 0.0032, dark);
    }
    if r.near() {
        r.axle(-0.0065, 0.0046, 0.0092, 0.0032, dark);
    }
    r.cube((-0.0225, 0.0225), (0.0042, 0.0072), (-0.0055, 0.0055), dark);
    r.cube((0.0065, 0.0155), (0.0072, 0.0196), (-0.0085, 0.0085), paint);
    r.cube((0.0155, 0.0245), (0.0062, 0.0132), (-0.0068, 0.0068), paint);
    r.hexa([-0.0215, 0.0045, -0.007, 0.007], 0.008, [-0.0245, 0.0052, -0.0095, 0.0095], 0.0172, tub, Some(shade(tub, 0.5)));
    if let Some(c) = load {
        r.hexa([-0.0235, 0.0045, -0.0088, 0.0088], 0.0166, [-0.014, -0.003, -0.0025, 0.0025], 0.0222, c, Some(c));
    }
    if r.near() {
        let glass = *pal.vehicles.window;
        r.cube((0.0152, 0.0158), (0.0138, 0.0182), (-0.0072, 0.0072), glass);
        r.cube((0.0088, 0.0142), (0.0138, 0.0182), (-0.0088, 0.0088), glass);
    }
}

// ------------------------------------------------------------------ by hydraulics, and driverless

/// How far before its middle a hydraulic digger's bucket bites.
pub(crate) const HOE_REACH: f32 = 0.056;

/// A hydraulic digger on crawlers: its boom goes up and over, its stick
/// comes down to the bucket. Yellow, with a cab; the driverless one is
/// white, with no cab and a mast with its eyes on it.
pub(crate) fn hoe(r: &mut Rig, driverless: bool, pal: &Palette) {
    let dark = *pal.vehicles.engine_black;
    let paint = if driverless { *pal.vehicles.driverless } else { *pal.vehicles.digger };
    r.crawlers(0.0185, 0.0145, 0.0078, 0.0082, dark);
    let arm = if driverless { shade(paint, 0.85) } else { paint };
    let (heel, knee, elbow, wrist) = (V(0.008, 0.016, 0.0), V(0.0235, 0.0435, 0.0), V(0.043, 0.041, 0.0), V(HOE_REACH - 0.002, 0.0155, 0.0));
    r.cube((-0.0215, 0.0125), (0.0095, 0.0195), (-0.013, 0.013), paint);
    r.bar(heel, knee, 0.0066, arm);
    r.bar(knee, elbow, 0.0062, shade(arm, 0.95));
    if r.far() {
        return;
    }
    r.bar(elbow, wrist, 0.005, arm);
    r.bucket(V(HOE_REACH, 0.0155, 0.0), 0.0145, *pal.iron.plate);
    r.cube((-0.023, -0.0125), (0.0195, 0.0245), (-0.012, 0.012), if driverless { *pal.modern.cladding_white } else { shade(dark, 1.5) });
    if driverless {
        r.bar(V(-0.004, 0.0195, -0.009), V(-0.004, 0.037, -0.009), 0.0018, dark);
        r.cube((-0.0062, -0.0018), (0.037, 0.0405), (-0.0125, -0.0055), *pal.modern.sky_glass);
    } else {
        // the cab beside the boom's foot, most of it glass
        r.cube((0.0005, 0.0115), (0.0195, 0.0305), (0.0045, 0.0125), *pal.vehicles.window);
        r.cube((-0.0002, 0.0122), (0.0305, 0.0328), (0.0038, 0.0132), paint);
    }
    if r.near() {
        // the rams
        let ram = *pal.roofs.church_lead;
        r.bar(V(0.012, 0.0125, 0.004), knee.lerp(elbow, 0.1) + V(0.0, -0.003, 0.004), 0.0018, ram);
        r.bar(knee.lerp(elbow, 0.15) + V(0.0, 0.0045, 0.0), elbow + V(0.004, 0.0035, 0.0), 0.0018, ram);
        r.bar(elbow.lerp(wrist, 0.15) + V(0.004, 0.0, 0.0), wrist + V(0.0055, 0.002, 0.0), 0.0014, ram);
    }
}

/// A great haul truck: wheels as high as a man, a tub that comes forward
/// over the cab. The driverless one has no cab and no front: a tub on four
/// wheels, with a band of blue.
pub(crate) fn hauler(r: &mut Rig, driverless: bool, load: Option<Rgba>, pal: &Palette) {
    let dark = *pal.vehicles.engine_black;
    let paint = if driverless { *pal.vehicles.driverless } else { *pal.vehicles.digger };
    for x in [-0.0135, 0.0145] {
        r.axle(x, 0.0078, 0.0142, 0.0058, dark);
    }
    let (y0, y1) = (0.0135, 0.0245);
    if driverless {
        r.cube((-0.0225, 0.0225), (0.0078, 0.0128), (-0.0082, 0.0082), *pal.modern.cladding_white);
        r.hexa([-0.0165, 0.0165, -0.0088, 0.0088], y0, [-0.0255, 0.0255, -0.0145, 0.0145], y1, paint, Some(shade(paint, 0.55)));
        if r.near() {
            for x in [-0.0232, 0.0222] {
                r.cube((x, x + 0.001), (0.0088, 0.0116), (-0.0072, 0.0072), *pal.modern.sky_glass);
            }
        }
    } else {
        if r.near() {
            r.cube((-0.021, 0.0235), (0.0078, 0.0135), (-0.0082, 0.0082), paint);
        }
        r.cube((0.0135, 0.0225), (0.0135, 0.0228), (0.0015, 0.0115), *pal.vehicles.window);
        r.hexa([-0.0215, 0.0105, -0.0088, 0.0088], y0, [-0.027, 0.0125, -0.0145, 0.0145], y1, paint, Some(shade(paint, 0.55)));
        r.cube((0.0118, 0.0255), (y1 - 0.0022, y1 + 0.0008), (-0.0138, 0.0138), paint);
        if r.near() {
            // the rails up to the cab
            for z in [-0.0065, 0.0065] {
                r.bar(V(0.0238, 0.004, z), V(0.0238, 0.0135, z), 0.0012, dark);
            }
        }
    }
    if let Some(c) = load {
        let (x0, x1) = if driverless { (-0.0235, 0.0235) } else { (-0.0245, 0.011) };
        let m = (x0 + x1) * 0.5;
        r.hexa([x0, x1, -0.0132, 0.0132], y1 - 0.0008, [m - 0.007, m + 0.007, -0.0035, 0.0035], y1 + 0.0072, c, Some(c));
    }
}

/// A conveyor from place to place on the map, on trestles down to the ground
/// (`feet`: how high the ground is under a place). Covered, it is a gallery.
#[allow(clippy::too_many_arguments)]
pub(crate) fn conveyor(b: &mut MeshBuf, from: Vec3, to: Vec3, covered: bool, s: f32, detail: Detail, feet: &dyn Fn(Vec3) -> f32, pal: &Palette) {
    let steel = *pal.rail.girder;
    let way = to - from;
    let len = way.length();
    let (w, h) = (0.0042 * s, 0.0036 * s);
    let mut r = Rig::new(b, from, facing(way), 1.0, detail);
    if covered {
        r.cube((0.0, len), (0.0, h * 2.0), (-w, w), *pal.modern.cladding_white);
    } else {
        r.cube((0.0, len), (0.0, h), (-w, w), *pal.vehicles.digger);
        // the belt on it
        let belt = [V(0.0, h + 0.0007, -w * 0.62), V(len, h + 0.0007, -w * 0.62), V(len, h + 0.0007, w * 0.62), V(0.0, h + 0.0007, w * 0.62)].map(|v| r.p(v));
        r.b.quad_toward(belt, [shade(steel, 0.6); 4], Vec3::Y);
    }
    if detail == Detail::Far {
        return;
    }
    let n = ((len / 0.045) as usize).max(1);
    for i in 1..=n {
        let p = from.lerp(to, i as f32 / (n as f32 + 0.25));
        let foot = feet(p);
        if p.y - foot > 0.006 {
            b.beam(Vec3::new(p.x, foot - 0.002, p.z), p, (0.0024 * s).max(0.0016), steel);
        }
    }
}

/// How high the head of a screening plant is, where its conveyor comes in.
pub(crate) const SCREEN_HEAD: f32 = 0.05;

/// A screening plant: a tower of boxes on legs that the conveyor feeds.
pub(crate) fn screen(r: &mut Rig, driverless: bool, pal: &Palette) {
    let (skin, steel) = (if driverless { *pal.modern.cladding_white } else { *pal.modern.cladding_blue }, *pal.rail.girder);
    if r.far() {
        r.cube((-0.013, 0.013), (0.0, SCREEN_HEAD), (-0.012, 0.012), skin);
        return;
    }
    for (x, z) in [(-0.011, -0.01), (0.011, -0.01), (0.011, 0.01), (-0.011, 0.01)] {
        r.bar(V(x, -0.002, z), V(x, 0.02, z), 0.0026, steel);
    }
    r.hexa([-0.006, 0.006, -0.005, 0.005], 0.0115, [-0.013, 0.013, -0.012, 0.012], 0.0205, steel, None);
    r.cube((-0.013, 0.013), (0.0205, 0.041), (-0.012, 0.012), skin);
    r.cube((-0.008, 0.008), (0.041, SCREEN_HEAD), (-0.0075, 0.0075), shade(skin, 0.92));
    if r.near() {
        for y in [0.0255, 0.0335] {
            r.cube((-0.0095, 0.0095), (y, y + 0.0038), (0.0121, 0.0127), *pal.vehicles.window);
        }
        r.bar(V(0.0138, 0.0, 0.009), V(0.0138, 0.0205, -0.009), 0.0014, steel);
    }
}

/// `n` panes to the sun in a row: what the driverless pit runs on.
pub(crate) fn solar(r: &mut Rig, n: usize, pal: &Palette) {
    let glass = *pal.modern.solar_panel;
    for i in 0..n {
        let x = (i as f32 - (n as f32 - 1.0) * 0.5) * 0.0165;
        let p = [V(x - 0.0074, 0.0035, 0.006), V(x + 0.0074, 0.0035, 0.006), V(x + 0.0074, 0.0118, -0.005), V(x - 0.0074, 0.0118, -0.005)].map(|v| r.p(v));
        let up = r.q * V(0.0, 1.0, 0.7);
        r.b.quad_toward(p, [glass, glass, shade(glass, 1.25), shade(glass, 1.25)], up);
        r.b.quad_toward(p, [shade(glass, 0.5); 4], -up);
        if r.near() {
            r.bar(V(x, 0.0, -0.003), V(x, 0.0102, -0.003), 0.0012, *pal.rail.girder);
        }
    }
}

// ------------------------------------------------------------------ by the way in

/// A bottle kiln. It gives back the place its smoke rises from.
pub(crate) fn kiln(r: &mut Rig, pal: &Palette) -> Vec3 {
    let (o, s) = (r.o, r.s);
    let n = if r.near() { 10 } else { 7 };
    let brick = *pal.brick.shed;
    r.b.frustum_turned(o, 0.0165 * s, 0.016 * s, 0.014 * s, n, 0.0, 0.004, brick, None);
    r.b.frustum_turned(o + Vec3::Y * 0.014 * s, 0.016 * s, 0.0062 * s, 0.021 * s, n, 0.0, 0.0, shade(brick, 1.06), None);
    r.b.frustum_turned(o + Vec3::Y * 0.035 * s, 0.0062 * s, 0.0054 * s, 0.013 * s, n, 0.0, 0.0, brick, Some(*pal.smoke.soot));
    if r.near() {
        r.cube((-0.0035, 0.0035), (0.0, 0.0085), (0.012, 0.0168), *pal.smoke.soot);
    }
    o + Vec3::Y * 0.048 * s
}

/// The hut by the way in: boards, then brick and slate, then a cabin of panels.
pub(crate) fn hut(r: &mut Rig, age: usize, pal: &Palette) {
    let (hw, hd, h) = (0.0165, 0.0095, 0.0165);
    let foot = [-hw, hw, -hd, hd];
    let (wall, roof) = match age {
        0 => (*pal.timber.boards, *pal.thatch.weathered),
        1 => (*pal.brick.shed, *pal.slate.works),
        2 => (*pal.brick.pale, *pal.modern.felt),
        _ => (*pal.modern.cladding_white, *pal.modern.shed_roof),
    };
    r.hexa(foot, -0.004, foot, h, wall, if age < 2 { None } else { Some(roof) });
    if age < 2 {
        let (e, y) = (0.0018, h - 0.0008);
        r.hexa([-hw - e, hw + e, -hd - e, hd + e], y, [-hw - e, hw + e, 0.0, 0.0], y + hd, roof, None);
        if age == 1 && !r.far() {
            r.cube((0.0095, 0.0135), (h * 0.8, h + 0.0125), (-0.002, 0.002), *pal.brick.chimney);
        }
    } else if age > 2 && !r.far() {
        // a second cabin on the first
        r.cube((-hw, hw * 0.4), (h, h * 1.9), (-hd, hd), lerp(wall, *pal.modern.cladding_blue, 0.6));
    }
    if r.far() {
        return;
    }
    let out = r.q * Vec3::Z;
    for (x0, x1, y0, y1, c) in [(-0.0105, -0.0055, 0.0006, 0.0118, *pal.timber.door), (0.0, 0.0056, 0.0062, 0.0125, *pal.glass.window), (0.0082, 0.0138, 0.0062, 0.0125, *pal.glass.window)] {
        let p = [V(x0, y0, hd + 0.0006), V(x1, y0, hd + 0.0006), V(x1, y1, hd + 0.0006), V(x0, y1, hd + 0.0006)].map(|v| r.p(v));
        r.b.quad_toward(p, [c; 4], out);
    }
}
