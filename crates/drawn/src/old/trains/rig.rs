//! The shapes rolling stock is built from: a round barrel, a car's body lofted
//! from end to end with its noses, a wheel, a bogie, a heap of what is carried.
//!
//! Everything is in a vehicle's own frame, in the measures the viewer's
//! `stock.rs` models in: +x the way it runs, y up from the top of the rail, z
//! across. `Rig::at` takes a point to the map, smaller by `SCALE`, as the game
//! draws its trains.

use glam::{Affine3A, Quat, Vec3};

use crate::old::colour::{shade, Rgba};
use crate::old::kit::Detail;
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::site::Site;

/// How large the stock is drawn against the measures its models are written in
/// (the viewer's `stock::SCALE`: a line's curves go as tight as a twentieth of
/// a cell, and a train of six has to go round them).
pub const SCALE: f32 = 0.8;

/// How far a flat panel stands proud of the side it is on.
pub(crate) const PROUD: f32 = 0.0003;

pub(crate) struct Rig<'a> {
    pub b: &'a mut MeshBuf,
    pub smoke: &'a mut MeshBuf,
    pub pal: &'a Palette,
    pub detail: Detail,
    o: Vec3,
    q: Quat,
}

/// A car's cross-section: the foot of its side, the line its lower and its
/// upper paint meet at, its eaves, the crown of its roof, half its width.
#[derive(Clone, Copy)]
pub(crate) struct Prof {
    pub y0: f32,
    pub belt: f32,
    pub eave: f32,
    pub top: f32,
    pub hw: f32,
}

/// How a car's body ends: over `len` it narrows to `narrow` of its width and
/// its roof comes down by `drop`; its face leans back by `up` for each unit it
/// rises over the belt, and by `down` for each it falls under it.
#[derive(Clone, Copy)]
pub(crate) struct Nose {
    pub len: f32,
    pub up: f32,
    pub down: f32,
    pub narrow: f32,
    pub drop: f32,
}

impl Nose {
    pub const FLAT: Nose = Nose { len: 0.0, up: 0.0, down: 0.0, narrow: 1.0, drop: 0.0 };

    /// Where the face is at a height, back from its foremost point.
    pub(crate) fn lean(&self, y: f32, p: &Prof) -> f32 {
        self.up * (y - p.belt).max(0.0) + self.down * (p.belt - y).max(0.0)
    }
}

/// The paint of a body: its side below the belt and above it, its roof, and
/// its two faces below and above the belt.
#[derive(Clone, Copy)]
pub(crate) struct Coat {
    pub lower: Rgba,
    pub upper: Rgba,
    pub roof: Rgba,
    pub face: (Rgba, Rgba),
}

impl<'a> Rig<'a> {
    pub fn new(b: &'a mut MeshBuf, smoke: &'a mut MeshBuf, site: &Site, detail: Detail, pal: &'a Palette) -> Rig<'a> {
        Rig { b, smoke, pal, detail, o: site.origin, q: site.turn() }
    }

    pub fn near(&self) -> bool {
        self.detail == Detail::Near
    }

    pub fn far(&self) -> bool {
        self.detail == Detail::Far
    }

    /// One number near, another at play, another far off.
    pub fn by<T>(&self, near: T, play: T, far: T) -> T {
        match self.detail {
            Detail::Near => near,
            Detail::Play => play,
            Detail::Far => far,
        }
    }

    pub(crate) fn at(&self, p: Vec3) -> Vec3 {
        self.o + self.q * (p * SCALE)
    }

    /// Stand a shape of the buffer's own, made in the vehicle's frame at its drawn size, where the vehicle is.
    pub(crate) fn put(&mut self, mut own: MeshBuf) {
        own.transform(Affine3A::from_rotation_translation(self.q, self.o));
        self.b.append(own);
    }

    /// The soft light the other generators fake: the far side, the ends and what looks down a little darker.
    pub(crate) fn lit(n: Vec3, col: Rgba) -> Rgba {
        shade(col, 0.93 + 0.07 * n.z.max(n.y) - 0.12 * (-n.y).max(0.0))
    }

    /// A flat face through four corners, looking `toward`.
    pub fn quad(&mut self, p: [Vec3; 4], col: Rgba, toward: Vec3) {
        let c = Self::lit(toward.normalize_or_zero(), col);
        let w = p.map(|v| self.at(v));
        let t = self.q * toward;
        self.b.quad_toward(w, [c; 4], t);
    }

    pub fn tri(&mut self, p: [Vec3; 3], col: Rgba, toward: Vec3) {
        let c = Self::lit(toward.normalize_or_zero(), col);
        let w = p.map(|v| self.at(v));
        let t = self.q * toward;
        self.b.tri_toward(w, [c; 3], t);
    }

    /// A box between two corners, open below.
    pub fn block(&mut self, x: (f32, f32), y: (f32, f32), z: (f32, f32), col: Rgba, top: Rgba) {
        let v = Vec3::new;
        let (x0, x1, y0, y1, z0, z1) = (x.0, x.1, y.0, y.1, z.0, z.1);
        self.quad([v(x0, y0, z1), v(x1, y0, z1), v(x1, y1, z1), v(x0, y1, z1)], col, Vec3::Z);
        self.quad([v(x0, y0, z0), v(x1, y0, z0), v(x1, y1, z0), v(x0, y1, z0)], col, Vec3::NEG_Z);
        self.quad([v(x1, y0, z0), v(x1, y0, z1), v(x1, y1, z1), v(x1, y1, z0)], col, Vec3::X);
        self.quad([v(x0, y0, z0), v(x0, y0, z1), v(x0, y1, z1), v(x0, y1, z0)], col, Vec3::NEG_X);
        self.quad([v(x0, y1, z0), v(x1, y1, z0), v(x1, y1, z1), v(x0, y1, z1)], top, Vec3::Y);
    }

    /// A box across the whole width, `hw` either side of the middle.
    pub fn slab(&mut self, x: (f32, f32), y: (f32, f32), hw: f32, col: Rgba, top: Rgba) {
        self.block(x, y, (-hw, hw), col, top);
    }

    /// An open box: its walls outside, and inside down to its floor.
    pub fn tub(&mut self, x: (f32, f32), y: (f32, f32), hw: f32, col: Rgba, floor: Rgba) {
        let v = Vec3::new;
        let t = 0.0019;
        let (o, i) = ([(x.0, -hw), (x.1, -hw), (x.1, hw), (x.0, hw)], [(x.0 + t, t - hw), (x.1 - t, t - hw), (x.1 - t, hw - t), (x.0 + t, hw - t)]);
        let out = [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X];
        let foot = y.0 + 0.0012;
        for k in 0..4 {
            let j = (k + 1) % 4;
            self.quad([v(o[k].0, y.0, o[k].1), v(o[j].0, y.0, o[j].1), v(o[j].0, y.1, o[j].1), v(o[k].0, y.1, o[k].1)], col, out[k]);
            self.quad([v(i[k].0, foot, i[k].1), v(i[j].0, foot, i[j].1), v(i[j].0, y.1, i[j].1), v(i[k].0, y.1, i[k].1)], shade(col, 0.7), -out[k]);
            self.quad([v(o[k].0, y.1, o[k].1), v(o[j].0, y.1, o[j].1), v(i[j].0, y.1, i[j].1), v(i[k].0, y.1, i[k].1)], shade(col, 1.12), Vec3::Y);
        }
        self.quad(i.map(|(a, b)| v(a, foot, b)), floor, Vec3::Y);
    }

    /// Faces between two rings of as many corners, each looking away from the line between the rings' middles.
    pub fn loft(&mut self, a: &[Vec3], b: &[Vec3], paint: &dyn Fn(usize) -> Rgba) {
        let n = a.len();
        let mid = |r: &[Vec3]| r.iter().copied().sum::<Vec3>() / n as f32;
        let m = (mid(a) + mid(b)) * 0.5;
        for i in 0..n {
            let j = (i + 1) % n;
            let out = (a[i] + a[j] + b[i] + b[j]) * 0.25 - m;
            let face = (b[j] - a[i]).cross(b[i] - a[j]);
            let toward = if face.dot(out) < 0.0 { -face } else { face };
            self.quad([a[i], a[j], b[j], b[i]], paint(i), toward);
        }
    }

    /// A round thing lying along the track, from `x0` to `x1`, `r0` round at the one end and `r1` at the other.
    #[allow(clippy::too_many_arguments)]
    pub fn cone(&mut self, x: (f32, f32), y: f32, z: f32, r: (f32, f32), seg: usize, col: Rgba, caps: (Option<Rgba>, Option<Rgba>)) {
        let ring = |x: f32, r: f32| -> Vec<Vec3> {
            (0..seg)
                .map(|i| {
                    let a = (i as f32 + 0.5) / seg as f32 * std::f32::consts::TAU;
                    Vec3::new(x, y + a.cos() * r, z + a.sin() * r)
                })
                .collect()
        };
        let (a, b) = (ring(x.0, r.0), ring(x.1, r.1));
        // lighter on top, as the sun has it
        self.loft(&a, &b, &|i| shade(col, 0.86 + 0.14 * ((i as f32 + 1.0) / seg as f32 * std::f32::consts::TAU).cos()));
        for (cap, ring, x, toward) in [(caps.0, &a, x.0, Vec3::NEG_X), (caps.1, &b, x.1, Vec3::X)] {
            if let Some(c) = cap {
                for i in 0..seg {
                    self.tri([Vec3::new(x, y, z), ring[i], ring[(i + 1) % seg]], c, toward);
                }
            }
        }
    }

    /// The same down the middle of a vehicle, as thick all along.
    pub fn barrel(&mut self, x: (f32, f32), y: f32, r: f32, seg: usize, col: Rgba, caps: (Option<Rgba>, Option<Rgba>)) {
        self.cone(x, y, 0.0, (r, r), seg, col, caps);
    }

    /// An upright round thing: a chimney, a dome's foot, an insulator.
    #[allow(clippy::too_many_arguments)]
    pub fn stack(&mut self, x: f32, y: f32, z: f32, r: (f32, f32), h: f32, seg: usize, col: Rgba, cap: Option<Rgba>) {
        let mut own = MeshBuf::default();
        own.frustum_turned(Vec3::new(x, y, z) * SCALE, r.0 * SCALE, r.1 * SCALE, h * SCALE, seg, 0.0, 0.0, col, cap);
        self.put(own);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn ball(&mut self, x: f32, y: f32, z: f32, r: f32, hy: f32, seg: usize, col: Rgba) {
        let mut own = MeshBuf::default();
        own.ball(Vec3::new(x, y, z) * SCALE, r * SCALE, hy * SCALE, seg, 3, col, 0.4);
        self.put(own);
    }

    pub fn beam(&mut self, a: (f32, f32, f32), b: (f32, f32, f32), t: f32, col: Rgba) {
        let mut own = MeshBuf::default();
        own.beam(Vec3::from(a) * SCALE, Vec3::from(b) * SCALE, t * SCALE, col);
        self.put(own);
    }

    /// A panel on each side of a body `hw` wide either way.
    pub fn sides(&mut self, hw: f32, x: (f32, f32), y: (f32, f32), col: Rgba) {
        self.slant(hw, x, y, 0.0, col);
    }

    /// The same with its upright edges leaning: its top is `lean` further on than its foot.
    pub fn slant(&mut self, hw: f32, x: (f32, f32), y: (f32, f32), lean: f32, col: Rgba) {
        for s in [1.0f32, -1.0] {
            let z = s * (hw + PROUD);
            let v = |x, y| Vec3::new(x, y, z);
            self.quad([v(x.0, y.0), v(x.1, y.0), v(x.1 + lean, y.1), v(x.0 + lean, y.1)], col, Vec3::Z * s);
        }
    }

    /// Posts up each side between two places, near to `n` of them and at play three.
    pub fn ribs(&mut self, hw: f32, x: (f32, f32), y: (f32, f32), n: usize, w: f32, col: Rgba) {
        let (n, w) = self.by((n, w), (3, w.max(0.0017)), (0, 0.0));
        for i in 0..n {
            let c = x.0 + (x.1 - x.0) * i as f32 / (n - 1) as f32;
            self.sides(hw, (c - w * 0.5, c + w * 0.5), y, col);
        }
    }

    /// A wheel on each side of the axle at `x`, seen from outside.
    pub fn axle(&mut self, x: f32, r: f32, hw: f32, col: Rgba, hub: Option<Rgba>) {
        if self.far() {
            return;
        }
        let seg = self.by(12, 7, 0);
        for s in [1.0f32, -1.0] {
            let (zi, zo) = (s * (hw - 0.0018), s * hw);
            let p = |i: usize, z: f32| {
                let a = i as f32 / seg as f32 * std::f32::consts::TAU;
                Vec3::new(x + a.sin() * r, r + a.cos() * r, z)
            };
            for i in 0..seg {
                self.tri([Vec3::new(x, r, zo), p(i, zo), p(i + 1, zo)], col, Vec3::Z * s);
                let out = (p(i, 0.0) + p(i + 1, 0.0)) * 0.5 - Vec3::new(x, r, 0.0);
                self.quad([p(i, zi), p(i + 1, zi), p(i + 1, zo), p(i, zo)], shade(col, 0.8), out);
            }
            if let (Some(h), true) = (hub, self.near()) {
                let (z, k) = (zo + s * PROUD, r * 0.32);
                self.quad([Vec3::new(x - k, r - k, z), Vec3::new(x + k, r - k, z), Vec3::new(x + k, r + k, z), Vec3::new(x - k, r + k, z)], h, Vec3::Z * s);
            }
        }
    }

    /// A bogie under `x`: near to, its frame and four wheels; at play, one dark block.
    pub fn bogie(&mut self, x: f32, apart: f32) {
        let dark = *self.pal.vehicles.engine_black;
        let r = 0.0034;
        if self.near() {
            self.slab((x - apart - 0.0024, x + apart + 0.0024), (0.0026, 0.0062), 0.0068, shade(dark, 1.15), dark);
            for dx in [-apart, apart] {
                self.axle(x + dx, r, 0.0078, shade(dark, 1.35), Some(shade(dark, 0.8)));
            }
        } else if !self.far() {
            self.slab((x - apart - r, x + apart + r), (0.0004, 0.0066), 0.0076, dark, dark);
        }
    }

    /// The dark under a vehicle from far off, where its wheels are not drawn.
    pub fn under(&mut self, half: f32) {
        if self.far() {
            let black = *self.pal.vehicles.engine_black;
            self.slab((-half, half), (0.0, 0.0076), 0.0066, black, black);
        }
    }

    /// The buffers at an end of a vehicle, near to.
    pub fn buffers(&mut self, x: f32, forward: bool) {
        if !self.near() {
            return;
        }
        let (dark, face) = (*self.pal.vehicles.engine_black, shade(*self.pal.vehicles.engine_jacket, 1.1));
        for z in [0.0056, -0.0056] {
            let (xs, caps) = if forward { ((x - 0.0002, x + 0.0014), (None, Some(face))) } else { ((x - 0.0014, x + 0.0002), (Some(face), None)) };
            self.cone(xs, 0.0074, z, (0.0014, 0.0014), 7, dark, caps);
        }
    }

    /// The ring of a body's cross-section at an end, or a little in from it.
    pub(crate) fn ring(&self, p: &Prof, x: &dyn Fn(f32) -> f32, narrow: f32, drop: f32) -> Vec<Vec3> {
        let (hw, eave, top) = (p.hw * narrow, p.eave - drop, p.top - drop);
        let half: Vec<(f32, f32)> = if self.far() {
            vec![(p.y0, hw), (p.belt, hw), (eave, hw), (top, hw * 0.55)]
        } else {
            vec![(p.y0, hw), (p.belt, hw), (eave, hw), (eave + (top - eave) * 0.62, hw * 0.8), (top, hw * 0.4)]
        };
        let there = half.iter().map(|&(y, z)| Vec3::new(x(y), y, z));
        let back = half.iter().rev().map(|&(y, z)| Vec3::new(x(y), y, -z));
        there.chain(back).collect()
    }

    /// The body of an engine or a van from `x.0` to `x.1`, with what noses it
    /// has: `ends` is its back's and its front's.
    pub fn shell(&mut self, x: (f32, f32), p: &Prof, ends: (Nose, Nose), coat: &Coat) {
        let (b, f) = ends;
        let mut rings: Vec<Vec<Vec3>> = vec![self.ring(p, &|y| x.0 + b.lean(y, p), b.narrow, b.drop)];
        if b.len > 0.0 {
            rings.push(self.ring(p, &|_| x.0 + b.len, 1.0, 0.0));
        }
        if f.len > 0.0 {
            rings.push(self.ring(p, &|_| x.1 - f.len, 1.0, 0.0));
        }
        rings.push(self.ring(p, &|y| x.1 - f.lean(y, p), f.narrow, f.drop));
        let n = rings[0].len();
        let paint = |i: usize| match i {
            _ if i == 0 || i == n - 2 => coat.lower,
            _ if i == 1 || i == n - 3 => coat.upper,
            _ if i == n - 1 => shade(coat.lower, 0.6),
            _ => coat.roof,
        };
        for k in 1..rings.len() {
            self.loft(&rings[k - 1], &rings[k], &paint);
        }
        for (ring, x, toward) in [(&rings[0], x.0, Vec3::NEG_X), (&rings[rings.len() - 1], x.1, Vec3::X)] {
            let mid = Vec3::new(x, p.belt, 0.0);
            for i in 0..n {
                let (a, b) = (ring[i], ring[(i + 1) % n]);
                let low = a.y.max(b.y) <= p.belt + 1e-6;
                self.tri([mid, a, b], if low { coat.face.0 } else { coat.face.1 }, toward);
            }
        }
    }

    /// A pane or a band on a face made by `shell`: at the end `x` (`forward` or
    /// not), across `z`, up `y`.
    #[allow(clippy::too_many_arguments)]
    pub fn on_face(&mut self, x: f32, forward: bool, p: &Prof, nose: &Nose, z: (f32, f32), y: (f32, f32), col: Rgba) {
        let s = if forward { 1.0 } else { -1.0 };
        let v = |y: f32, z: f32| Vec3::new(x - s * (nose.lean(y, p) - PROUD * 1.4), y, z);
        self.quad([v(y.0, z.0), v(y.0, z.1), v(y.1, z.1), v(y.1, z.0)], col, Vec3::X * s);
    }

    /// Something loose heaped in a wagon, its foot at `y`.
    pub fn heap(&mut self, x: (f32, f32), y: f32, hw: f32, h: f32, col: Rgba, v: f32) {
        let n = self.by(6, 3, 2);
        let row = |i: usize| -> [Vec3; 4] {
            let t = i as f32 / n as f32;
            let px = x.0 + (x.1 - x.0) * t;
            let k = if i == 0 || i == n { 0.0 } else { h * (0.78 + 0.22 * (i as f32 * 2.4 + v * 6.0).sin()) };
            [Vec3::new(px, y, hw), Vec3::new(px, y + k, hw * 0.42), Vec3::new(px, y + k * 0.94, -hw * 0.42), Vec3::new(px, y, -hw)]
        };
        for i in 0..n {
            let (a, b) = (row(i), row(i + 1));
            for j in 0..3 {
                let c = shade(col, 0.94 + 0.16 * (((i * 3 + j) as f32 * 1.9 + v * 9.0).sin() * 0.5 + 0.5));
                self.quad([a[j], b[j], b[j + 1], a[j + 1]], c, Vec3::Y);
            }
        }
    }

    /// What an engine breathes out at the top of its chimney, trailing back
    /// along its train: `n` puffs, each larger and thinner than the last.
    pub fn trail(&mut self, x: f32, y: f32, n: usize, size: f32, col: Rgba) {
        let mut own = MeshBuf::default();
        for i in 0..n {
            let t = i as f32 / n as f32;
            let r = size * (0.0052 + 0.0068 * t);
            let c = Vec3::new(x - 0.002 - size * (0.004 + 0.052 * t.powf(1.25)), y + size * (0.004 + 0.0165 * t.sqrt()), 0.0022 * (i as f32 * 2.1).sin()) * SCALE;
            let mut faded = col;
            faded[3] = 0.85 * (1.0 - t).powf(0.8);
            own.ball(c, r * SCALE, r * 0.82 * SCALE, 7, 4, faded, i as f32 * 1.3);
        }
        own.transform(Affine3A::from_rotation_translation(self.q, self.o));
        self.smoke.append(own);
    }
}
