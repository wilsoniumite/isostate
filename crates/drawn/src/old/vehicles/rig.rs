//! What the road vehicles are put together from. A vehicle is a few hulls
//! (an outline seen from the side, drawn out across the vehicle), some panes
//! laid on them, and its wheels.
//!
//! Measures in this module and the ones beside it are in thousandths of a map
//! unit, in the vehicle's own frame: x forward from its middle, y up from the
//! road, z across.

use glam::{Quat, Vec3};

use crate::old::colour::{shade, Rgba};
use crate::old::kit::Detail;
use crate::old::mesh::MeshBuf;
use crate::old::site::Site;

/// How far a pane stands off what it is laid on.
pub(crate) const PROUD: f32 = 0.3;

/// A corner of a hull's outline: x, y, and half the hull's width there.
pub(crate) type Corner = (f32, f32, f32);

/// A corner of a wheel of `seg` sides, from its middle: along the vehicle and up.
pub(crate) fn around(r: f32, i: usize, seg: usize) -> (f32, f32) {
    let a = (i as f32 + 0.5) / seg as f32 * std::f32::consts::TAU;
    (a.cos() * r, a.sin() * r)
}

/// How high the middle of such a wheel is with its lowest corner on the road.
pub(crate) fn foot(r: f32, seg: usize) -> f32 {
    (0..seg).map(|i| -around(r, i, seg).1).fold(0.0, f32::max)
}

/// A vehicle as it is seen from far off: a few plain boxes, each from x0 to
/// x1, y0 to y1, half its width, its flanks and its top.
pub(crate) type Plain = ((f32, f32), (f32, f32), f32, Rgba, Rgba);

pub(crate) struct Rig<'a> {
    b: &'a mut MeshBuf,
    o: Vec3,
    q: Quat,
    detail: Detail,
}

impl<'a> Rig<'a> {
    pub fn new(b: &'a mut MeshBuf, site: &Site, detail: Detail) -> Rig<'a> {
        Rig { b, o: site.origin, q: site.turn(), detail }
    }

    pub fn near(&self) -> bool {
        self.detail == Detail::Near
    }

    pub(crate) fn quad(&mut self, p: [(f32, f32, f32); 4], col: Rgba, toward: Vec3) {
        let p = p.map(|(x, y, z)| self.o + self.q * (Vec3::new(x, y, z) * 0.001));
        self.b.quad_toward(p, [col; 4], self.q * toward);
    }

    pub(crate) fn tri(&mut self, p: [(f32, f32, f32); 3], col: Rgba, toward: Vec3) {
        let p = p.map(|(x, y, z)| self.o + self.q * (Vec3::new(x, y, z) * 0.001));
        self.b.tri_toward(p, [col; 3], self.q * toward);
    }

    /// An outline drawn out across the vehicle, between `z` less and more
    /// each corner's half width. The corners go from the foot of the back to
    /// the foot of the front and on over the top; the underside, from the
    /// first to the second, is left open. `edges` are the colours of the
    /// others in that order (the last serves for any beyond it), `side` of
    /// the two flanks.
    pub fn hull(&mut self, z: f32, out: &[Corner], edges: &[Rgba], side: Rgba) {
        let n = out.len();
        for i in 1..n {
            let (a, c) = (out[i], out[(i + 1) % n]);
            let col = edges[(i - 1).min(edges.len() - 1)];
            let toward = Vec3::new(c.1 - a.1, a.0 - c.0, 0.0);
            // what looks up is lighter, what looks along the road a little darker
            let k = if toward.y > toward.x.abs() { 1.07 } else { 0.95 };
            self.quad([(a.0, a.1, z - a.2), (a.0, a.1, z + a.2), (c.0, c.1, z + c.2), (c.0, c.1, z - c.2)], shade(col, k), toward);
        }
        for s in [1.0f32, -1.0] {
            let at = |c: Corner| (c.0, c.1, z + s * c.2);
            let toward = Vec3::Z * s;
            if n == 4 {
                self.quad([at(out[0]), at(out[1]), at(out[2]), at(out[3])], side, toward);
            } else {
                let mid = out.iter().fold((0.0, 0.0, 0.0), |m, c| (m.0 + c.0 / n as f32, m.1 + c.1 / n as f32, m.2 + c.2 / n as f32));
                for i in 0..n {
                    self.tri([at(out[i]), at(out[(i + 1) % n]), at(mid)], side, toward);
                }
            }
        }
    }

    /// A plain box, open below: from x0 to x1 and y0 to y1, `w` to each side of `z`.
    pub fn slab(&mut self, z: f32, x: (f32, f32), y: (f32, f32), w: f32, col: Rgba, top: Rgba) {
        self.hull(z, &[(x.0, y.0, w), (x.1, y.0, w), (x.1, y.1, w), (x.0, y.1, w)], &[col, top, col], col);
    }

    /// The boxes of a vehicle seen from far off.
    pub fn plain(&mut self, boxes: &[Plain]) {
        for &(x, y, w, col, top) in boxes {
            self.slab(0.0, x, y, w, col, top);
        }
    }

    /// A pane on both flanks, `w` out from the middle.
    pub fn flanks(&mut self, x: (f32, f32), y: (f32, f32), w: f32, col: Rgba) {
        for s in [1.0f32, -1.0] {
            let z = s * (w + PROUD);
            self.quad([(x.0, y.0, z), (x.1, y.0, z), (x.1, y.1, z), (x.0, y.1, z)], col, Vec3::Z * s);
        }
    }

    /// A strip up both flanks of a hull that leans in: from `lo` to `hi`, `wide` along the vehicle.
    pub fn post(&mut self, lo: Corner, hi: Corner, wide: f32, col: Rgba) {
        let h = wide * 0.5;
        for s in [1.0f32, -1.0] {
            let (zl, zh) = (s * (lo.2 + PROUD), s * (hi.2 + PROUD));
            self.quad([(lo.0 - h, lo.1, zl), (lo.0 + h, lo.1, zl), (hi.0 + h, hi.1, zh), (hi.0 - h, hi.1, zh)], col, Vec3::Z * s);
        }
    }

    /// A pane across the front (`s` 1) or the back (`s` -1) of something whose face is at `x`.
    pub fn face(&mut self, s: f32, x: f32, y: (f32, f32), z: (f32, f32), col: Rgba) {
        let x = x + s * PROUD;
        self.quad([(x, y.0, z.0), (x, y.0, z.1), (x, y.1, z.1), (x, y.1, z.0)], col, Vec3::X * s);
    }

    /// The same pane on the left and the right of a face: a pair of lamps.
    pub fn pair(&mut self, s: f32, x: f32, y: (f32, f32), z: (f32, f32), col: Rgba) {
        self.face(s, x, y, z, col);
        self.face(s, x, y, (-z.1, -z.0), col);
    }

    /// A pane lying on something at the height `y`.
    pub fn lid(&mut self, x: (f32, f32), w: f32, y: f32, col: Rgba) {
        let y = y + PROUD;
        self.quad([(x.0, y, -w), (x.0, y, w), (x.1, y, w), (x.1, y, -w)], col, Vec3::Y);
    }

    /// A round body lying along the vehicle (a tank, a log), `ry` high and
    /// `rz` wide from its middle, its two ends in `cap`.
    #[allow(clippy::too_many_arguments)]
    pub fn barrel(&mut self, x: (f32, f32), y: f32, z: f32, ry: f32, rz: f32, seg: usize, col: Rgba, cap: Rgba) {
        let at = |i: usize| {
            let a = (i as f32 + 0.5) / seg as f32 * std::f32::consts::TAU;
            (a.sin(), a.cos())
        };
        for i in 0..seg {
            let ((s0, c0), (s1, c1)) = (at(i), at(i + 1));
            let (p0, p1) = ((y + ry * s0, z + rz * c0), (y + ry * s1, z + rz * c1));
            let out = Vec3::new(0.0, (s0 + s1) / ry, (c0 + c1) / rz);
            // lighter above, darker under
            let k = 0.92 + 0.08 * (s0 + s1);
            self.quad([(x.0, p0.0, p0.1), (x.1, p0.0, p0.1), (x.1, p1.0, p1.1), (x.0, p1.0, p1.1)], shade(col, k), out);
            for (s, x) in [(-1.0f32, x.0), (1.0, x.1)] {
                self.tri([(x, p0.0, p0.1), (x, p1.0, p1.1), (x, y, z)], cap, Vec3::X * s);
            }
        }
    }

    /// A wheel on each side: `r` in radius, its outer face `w` out from the
    /// middle of the vehicle, its tread `t` wide.
    pub fn axle(&mut self, x: f32, r: f32, w: f32, t: f32, tyre: Rgba, hub: Rgba) {
        for s in [1.0f32, -1.0] {
            self.wheel(x, r, s * w, s * (w - t), 0.56, tyre, hub);
        }
    }

    /// The same, where the wheels' inner sides can be seen: nothing stands between them.
    pub fn open_axle(&mut self, x: f32, r: f32, w: f32, t: f32, tyre: Rgba, hub: Rgba) {
        self.axle(x, r, w, t, tyre, hub);
        let seg = self.rim();
        for s in [1.0f32, -1.0] {
            let z = s * (w - t);
            for i in 0..seg {
                let ((ax, ay), (bx, by)) = (around(r, i, seg), around(r, i + 1, seg));
                let y = foot(r, seg);
                self.tri([(x + ax, y + ay, z), (x + bx, y + by, z), (x, y, z)], shade(tyre, 0.8), Vec3::NEG_Z * s);
            }
        }
    }

    /// How many sides a wheel has.
    pub(crate) fn rim(&self) -> usize {
        if self.near() { 10 } else { 6 }
    }

    /// One wheel, its outer face at `zo` and its inner side at `zi`, its hub `h` of its radius.
    #[allow(clippy::too_many_arguments)]
    pub fn wheel(&mut self, x: f32, r: f32, zo: f32, zi: f32, h: f32, tyre: Rgba, hub: Rgba) {
        self.tread(x, r, zo, zi, tyre);
        self.wheel_side(x, r, zo, (zo - zi).signum(), h, tyre, hub);
    }

    /// A bicycle's wheel, in the middle: one tread `2 t` wide, and both its sides.
    pub fn thin_wheel(&mut self, x: f32, r: f32, t: f32, h: f32, tyre: Rgba, hub: Rgba) {
        self.tread(x, r, t, -t, tyre);
        for s in [1.0f32, -1.0] {
            self.wheel_side(x, r, s * t, s, h, tyre, hub);
        }
    }

    /// What of a wheel runs on the road, between its two sides.
    pub(crate) fn tread(&mut self, x: f32, r: f32, zo: f32, zi: f32, tyre: Rgba) {
        let seg = self.rim();
        let y = foot(r, seg);
        for i in 0..seg {
            let (a, b) = (around(r, i, seg), around(r, i + 1, seg));
            self.quad([(x + a.0, y + a.1, zo), (x + b.0, y + b.1, zo), (x + b.0, y + b.1, zi), (x + a.0, y + a.1, zi)], shade(tyre, 1.15), Vec3::new(a.0 + b.0, a.1 + b.1, 0.0));
        }
    }

    /// The side of a wheel at `zo`, looking the way `s`, with its hub on it.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn wheel_side(&mut self, x: f32, r: f32, zo: f32, s: f32, h: f32, tyre: Rgba, hub: Rgba) {
        let seg = self.rim();
        let (at, y) = (around, foot(r, seg));
        for i in 0..seg {
            let (a, b) = (at(r, i, seg), at(r, i + 1, seg));
            self.tri([(x + a.0, y + a.1, zo), (x + b.0, y + b.1, zo), (x, y, zo)], tyre, Vec3::Z * s);
        }
        let (rh, zh) = (r * h, zo + s * PROUD);
        if self.near() {
            for i in 0..8 {
                let (a, b) = (at(rh, i, 8), at(rh, i + 1, 8));
                self.tri([(x + a.0, y + a.1, zh), (x + b.0, y + b.1, zh), (x, y, zh)], hub, Vec3::Z * s);
            }
        } else if r > 4.5 {
            // (a smaller hub is less than a pixel from the play distance, and only breaks up the wheel)
            let h = rh * 0.8;
            self.quad([(x - h, y - h, zh), (x + h, y - h, zh), (x + h, y + h, zh), (x - h, y + h, zh)], hub, Vec3::Z * s);
        }
    }

    /// A mudguard over each wheel of an axle, from `z0` to `z1` out from the middle.
    pub fn guards(&mut self, x: f32, r: f32, z: (f32, f32), col: Rgba) {
        let arch = [(x + r * 1.25, r * 1.4), (x + r * 0.72, r * 2.15), (x - r * 0.72, r * 2.15), (x - r * 1.25, r * 1.4)];
        for s in [1.0f32, -1.0] {
            for w in arch.windows(2) {
                let (a, c) = (w[0], w[1]);
                let up = Vec3::new(c.1 - a.1, a.0 - c.0, 0.0);
                self.quad([(a.0, a.1, s * z.0), (a.0, a.1, s * z.1), (c.0, c.1, s * z.1), (c.0, c.1, s * z.0)], shade(col, if a.1 == c.1 { 1.07 } else { 0.95 }), up);
            }
        }
    }

    /// A loose heap on a bed: its foot at `y`, `h` high.
    pub fn heap(&mut self, x: (f32, f32), y: f32, w: f32, h: f32, col: Rgba) {
        // close to it lies in humps, as it was tipped in
        let n = if self.near() { 3 } else { 1 };
        let len = (x.1 - x.0) / n as f32;
        for i in 0..n {
            let (a, b, top) = (x.0 + len * i as f32, x.0 + len * (i + 1) as f32, y + h * [1.0, 0.82, 0.94][i]);
            let slope = (len * 0.32).min(h * 1.6);
            self.hull(0.0, &[(a, y, w), (b, y, w), (b - slope, top, w * 0.4), (a + slope, top, w * 0.4)], &[col], shade(col, 0.95));
        }
    }
}
