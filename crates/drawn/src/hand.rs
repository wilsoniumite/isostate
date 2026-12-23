//! The hand with which everything the earlier version never drew is put together, in metres.
//!
//! It holds the old houses' own kit, so a wall has its foot, its reveals and the shade under its
//! eaves as the houses have them, and adds the few shapes that houses never needed: turned
//! vessels, tubes, hulls, girders. Whatever is built with it looks to +z, has its left at -x and
//! stands on nought; [`Hand::done`] turns it to face the way the kit faces.
//!
//! **How fine.** A house is the measure (design page 16). Nothing is thinner than the bar of a
//! window close to, or than a gutter from the usual height, and from afar there is only what
//! makes the outline. The three distances follow by themselves where they can: whoever builds
//! asks `near()` and `far()` for the rest.

use crate::houses::level;
use crate::old::colour::shade;
use crate::old::forms::flat_roof;
use crate::old::kit::{Detail as Level, End, Kit, Open, Opening, Over, Range, RoofSpec, Side, Wall};
use crate::old::{MeshBuf, Palette, Rgba, Seed, Site};
use crate::stuff::palette;
use crate::taken::{Taking, units as u};
use glam::Vec3;
use kit::{Detail, Mesh};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// A place in metres: right, up, toward whoever looks at the front.
pub(crate) type P = [f32; 3];

pub(crate) struct Hand {
    pub b: MeshBuf,
    pub pal: &'static Palette,
    pub lod: Level,
    pub seed: Seed,
    pub turn: u8,
    site: Site<'static>,
}

/// The four sides of a building.
pub(crate) const FRONT: usize = 0;
pub(crate) const RIGHT: usize = 1;
pub(crate) const BACK: usize = 2;
pub(crate) const LEFT: usize = 3;

/// A row of windows round a building: how high its sill is, how large each is and how far it is
/// from the middle of one to the middle of the next.
#[derive(Clone, Copy)]
pub(crate) struct Row { pub y: f32, pub w: f32, pub h: f32, pub every: f32, pub kind: Open }

/// One opening of its own on one side; `u` is counted from the middle of that side, to the right
/// as one stands before it.
#[derive(Clone, Copy)]
pub(crate) struct Hole { pub side: usize, pub u: f32, pub y: f32, pub w: f32, pub h: f32, pub kind: Open }
pub(crate) fn hole(side: usize, u: f32, y: f32, w: f32, h: f32, kind: Open) -> Hole { Hole { side, u, y, w, h, kind } }

/// What is on top of a building.
#[derive(Clone, Copy)]
pub(crate) enum Top {
    /// Rises so high; how it ends to the right and to the left.
    Pitched(f32, [End; 2]),
    /// The same with its ridge running from front to back; how it ends in front and behind.
    Across(f32, [End; 2]),
    /// Flat behind a parapet so high.
    Flat(f32),
    /// Something else goes there.
    Open,
}
pub(crate) const GABLES: [End; 2] = [End::Gable, End::Gable];
pub(crate) const HIPS: [End; 2] = [End::Hip, End::Hip];

/// One range of a building. `at` is the middle of its foot.
#[derive(Clone)]
pub(crate) struct Body<'a> {
    pub at: P,
    pub size: P,
    pub wall: Rgba,
    pub trim: Rgba,
    pub frame: Rgba,
    pub top: Top,
    pub roof: Rgba,
    pub rows: &'a [Row],
    pub holes: &'a [Hole],
    /// The sides that show windows, and those that are built at all.
    pub lit: [bool; 4],
    pub show: [bool; 4],
    /// It stands on the ground and not on another building.
    pub foot: bool,
}

/// Windows and doors as the houses have them.
pub(crate) const SASH: Open = Open::Sash;
pub(crate) const CASEMENT: Open = Open::Casement;
pub(crate) fn paned(cols: u8, rows: u8, round: bool) -> Open { Open::Paned { cols, rows, round, lit: false } }
pub(crate) fn glazed(glass: Rgba, cols: u8, rows: u8) -> Open { Open::Glazed { glass, cols, rows } }
pub(crate) fn door(paint: Rgba) -> Open { Open::Door { paint, over: Over::Nothing } }
pub(crate) fn hooded(paint: Rgba) -> Open { Open::Door { paint, over: Over::Hood } }
pub(crate) fn fanlight(paint: Rgba) -> Open { Open::Door { paint, over: Over::Fanlight } }
pub(crate) fn leaves(paint: Rgba, round: bool) -> Open { Open::Leaves { paint, round } }
pub(crate) fn mouth(within: Rgba, round: bool) -> Open { Open::Mouth { within, round } }

impl<'a> Body<'a> {
    pub fn new(at: P, size: P, wall: Rgba, trim: Rgba, frame: Rgba) -> Body<'a> {
        Body { at, size, wall, trim, frame, top: Top::Open, roof: wall, rows: &[], holes: &[], lit: [true; 4], show: [true; 4], foot: at[1] < 0.05 }
    }
    pub fn top(self, top: Top, roof: Rgba) -> Body<'a> { Body { top, roof, ..self } }
    pub fn rows(self, rows: &'a [Row]) -> Body<'a> { Body { rows, ..self } }
    pub fn holes(self, holes: &'a [Hole]) -> Body<'a> { Body { holes, ..self } }
    pub fn lit(self, lit: [bool; 4]) -> Body<'a> { Body { lit, ..self } }
    pub fn show(self, show: [bool; 4]) -> Body<'a> { Body { show, ..self } }
    fn range(&self) -> Range {
        let ([x, _, z], [w, d, _]) = (self.at, self.size);
        Range::rect(u(x - w * 0.5), u(x + w * 0.5), u(z - d * 0.5), u(z + d * 0.5))
    }
}

/// As many as fit along so many metres, and how far apart they then are.
pub(crate) fn share(long: f32, every: f32) -> (usize, f32) {
    let n = (long / every).floor().max(1.0);
    (n as usize, long / n)
}

pub(crate) fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba { crate::old::colour::lerp(a, b, t) }

impl Hand {
    pub fn new(turn: u8, detail: Detail) -> Hand {
        Hand { b: MeshBuf::default(), pal: palette(), lod: level(detail), seed: Seed::of(97 + u32::from(turn) * 7), turn, site: Site::level(Vec3::ZERO, 0.0) }
    }
    pub fn near(&self) -> bool { self.lod == Level::Near }
    pub fn far(&self) -> bool { self.lod == Level::Far }
    /// One of three numbers by how near one looks.
    pub fn by<T>(&self, near: T, usual: T, far: T) -> T { match self.lod { Level::Near => near, Level::Play => usual, Level::Far => far } }
    /// Luck that is the piece's own and not its neighbour's.
    pub fn luck(&self, n: i32) -> f32 { self.seed.pick(n) }
    pub fn one<T: Copy>(&self, list: &[T], n: i32) -> T { list[((self.luck(n) * list.len() as f32) as usize).min(list.len() - 1)] }

    /// From here on everything is measured from another place, and turned by so much to the left.
    pub fn set(&mut self, at: P, yaw: f32) { self.site = Site::level(Vec3::new(u(at[0]), u(at[1]), u(at[2])), yaw); }
    pub fn home(&mut self) { self.set([0.0; 3], 0.0); }

    pub fn at(&self, p: P) -> Vec3 { self.site.origin + self.site.turn() * Vec3::new(u(p[0]), u(p[1]), u(p[2])) }
    fn way(&self, d: P) -> Vec3 { self.site.turn() * Vec3::from_array(d) }

    pub fn done(self) -> Option<Mesh> { self.taken(Taking::front()) }
    /// For whatever goes: built with its nose to +x and its left side to -z, and no snow stays on it.
    pub fn gone(self) -> Option<Mesh> { self.taken(Taking::nose()) }
    pub fn taken(self, taking: Taking) -> Option<Mesh> {
        let mut out = Mesh::default();
        taking.plain(&self.b, &mut out);
        if out.corners.is_empty() { None } else { Some(out) }
    }

    // ------------------------------------------------------------ faces

    /// A face of three or four corners (or more, if none bends inward), turned to look a way.
    pub fn face(&mut self, p: &[P], col: Rgba, toward: P) {
        let d = self.way(toward);
        let v: Vec<Vec3> = p.iter().map(|q| self.at(*q)).collect();
        match v.len() {
            0..=2 => {}
            3 => self.b.tri_toward([v[0], v[1], v[2]], [col; 3], d),
            4 => self.b.quad_toward([v[0], v[1], v[2], v[3]], [col; 4], d),
            _ => for i in 1..v.len() - 1 { self.b.tri_toward([v[0], v[i], v[i + 1]], [col; 3], d); },
        }
    }
    /// Four corners with a colour each.
    pub fn shaded(&mut self, p: [P; 4], col: [Rgba; 4], toward: P) {
        let d = self.way(toward);
        let v = p.map(|q| self.at(q));
        self.b.quad_toward(v, col, d);
    }
    /// A sheet that is seen from both sides. Its underside lies a hand's breadth lower, because the
    /// drawing shows every face from behind as well.
    pub fn sheet(&mut self, p: &[P], col: Rgba, toward: P) {
        if p.len() < 3 { return; }
        let v = |i: usize| Vec3::from_array(p[i]);
        let mut n = (v(1) - v(0)).cross(v(p.len() - 1) - v(0)).normalize_or_zero();
        if n.dot(Vec3::from_array(toward)) < 0.0 { n = -n; }
        let thick = n * self.by(0.05, 0.09, 0.2);
        self.face(p, col, toward);
        let under: Vec<P> = p.iter().map(|q| (Vec3::from_array(*q) - thick).to_array()).collect();
        self.face(&under, shade(col, 0.86), toward.map(|v| -v));
    }

    // ------------------------------------------------------------ boxes

    /// A box on the middle of its foot. What is as high as a room is darker at the ground.
    pub fn block(&mut self, at: P, size: P, col: Rgba) { self.capped(at, size, col, shade(col, 1.07)); }
    pub fn capped(&mut self, [x, y, z]: P, [w, d, h]: P, col: Rgba, top: Rgba) {
        let (x0, x1, z0, z1, y1) = (x - w * 0.5, x + w * 0.5, z - d * 0.5, z + d * 0.5, y + h);
        let foot = if y < 0.3 && h > 2.0 && !self.far() { 0.82 } else { 1.0 };
        for (a, c, n, k) in [([x0, z1], [x1, z1], [0.0, 0.0, 1.0], 1.0), ([x1, z1], [x1, z0], [1.0, 0.0, 0.0], 0.93), ([x1, z0], [x0, z0], [0.0, 0.0, -1.0], 0.86), ([x0, z0], [x0, z1], [-1.0, 0.0, 0.0], 0.95)] {
            let (lo, hi) = (shade(col, k * foot), shade(col, k));
            self.shaded([[a[0], y, a[1]], [c[0], y, c[1]], [c[0], y1, c[1]], [a[0], y1, a[1]]], [lo, lo, hi, hi], n);
        }
        self.face(&[[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]], top, [0.0, 1.0, 0.0]);
        // What hangs in the air is seen from below as well.
        if y > 2.2 && !self.far() { self.face(&[[x0, y, z1], [x1, y, z1], [x1, y, z0], [x0, y, z0]], shade(col, 0.6), [0.0, -1.0, 0.0]); }
    }
    /// A box whose upper edges are taken off, as whatever is pressed out of sheet or sewn of cloth
    /// has them.
    pub fn soft(&mut self, [x, y, z]: P, [w, d, h]: P, off: f32, col: Rgba) {
        if self.far() { return self.block([x, y, z], [w, d, h], col); }
        let off = off.min(w * 0.45).min(d * 0.45).min(h * 0.9);
        let (y1, y2) = (y + h - off, y + h);
        let (a, b) = ([w * 0.5, d * 0.5], [w * 0.5 - off, d * 0.5 - off]);
        let ring = |r: [f32; 2], y: f32| [[x - r[0], y, z + r[1]], [x + r[0], y, z + r[1]], [x + r[0], y, z - r[1]], [x - r[0], y, z - r[1]]];
        let (low, mid, high) = (ring(a, y), ring(a, y1), ring(b, y2));
        for (i, (n, k)) in [([0.0, 0.0, 1.0], 1.0), ([1.0, 0.0, 0.0], 0.93), ([0.0, 0.0, -1.0], 0.86), ([-1.0, 0.0, 0.0], 0.95)].into_iter().enumerate() {
            let j = (i + 1) % 4;
            self.face(&[low[i], low[j], mid[j], mid[i]], shade(col, k), n);
            self.face(&[mid[i], mid[j], high[j], high[i]], shade(col, k * 1.05), [n[0], 1.0, n[2]]);
        }
        self.face(&high, shade(col, 1.08), [0.0, 1.0, 0.0]);
    }
    /// A square bar between two places.
    pub fn bar(&mut self, a: P, b: P, thick: f32, col: Rgba) {
        let (a, b) = (self.at(a), self.at(b));
        self.b.beam(a, b, u(thick), col);
    }
    /// Bars through several places.
    pub fn bars(&mut self, p: &[P], thick: f32, col: Rgba) { for w in p.windows(2) { self.bar(w[0], w[1], thick, col); } }

    // ------------------------------------------------------------ round things

    /// Upright and round: so wide (from the middle) at the foot and at the head.
    pub fn drum(&mut self, at: P, r0: f32, r1: f32, h: f32, sides: usize, col: Rgba, cap: Option<Rgba>) {
        let p = self.at(at);
        self.b.frustum_turned(p, u(r0), u(r1), u(h), sides, PI / sides as f32 - self.site.yaw, 0.0, col, cap);
    }
    /// Turned as on a wheel: how far from the middle it is at each height.
    pub fn turned(&mut self, at: P, shape: &[[f32; 2]], sides: usize, col: Rgba) {
        for w in shape.windows(2) {
            let ([r0, y0], [r1, y1]) = (w[0], w[1]);
            for i in 0..sides {
                let (a0, a1) = (TAU * (i as f32 + 0.5) / sides as f32, TAU * (i as f32 + 1.5) / sides as f32);
                let spot = |a: f32, r: f32, y: f32| [at[0] + a.cos() * r, at[1] + y, at[2] + a.sin() * r];
                let m = (a0 + a1) * 0.5;
                let k = 0.88 + 0.12 * (0.5 + 0.5 * (m - FRAC_PI_2 * 0.7).cos());
                // Outward, and up where it closes toward the top.
                let n = [m.cos() * (y1 - y0).abs().max(1e-3), if y1 >= y0 { r0 - r1 } else { r1 - r0 }, m.sin() * (y1 - y0).abs().max(1e-3)];
                let (p, q, r, s) = (spot(a0, r0, y0), spot(a1, r0, y0), spot(a1, r1, y1), spot(a0, r1, y1));
                let c = shade(col, k * if n[1] > 0.0 { 1.0 + 0.06 * (n[1] / (r0 - r1).abs().max((y1 - y0).abs()).max(1e-3)).min(1.0) } else { 1.0 });
                if r1.abs() < 1e-3 { self.face(&[p, q, r], c, n); } else if r0.abs() < 1e-3 { self.face(&[p, r, s], c, n); } else { self.face(&[p, q, r, s], c, n); }
            }
        }
    }
    /// A dome on a ring so wide, so high.
    pub fn dome(&mut self, at: P, r: f32, h: f32, sides: usize, col: Rgba) {
        let steps = self.by(4, 3, 2);
        let shape: Vec<[f32; 2]> = (0..=steps).map(|i| { let a = FRAC_PI_2 * i as f32 / steps as f32; [r * a.cos() * if i == steps { 0.0 } else { 1.0 }, h * a.sin()] }).collect();
        self.turned(at, &shape, sides, col);
    }
    /// A round bar from one place to another, thicker at one end if it is told so.
    pub fn tube(&mut self, a: P, b: P, r0: f32, r1: f32, sides: usize, col: Rgba, ends: Option<Rgba>) {
        let (a, b) = (Vec3::from_array(a), Vec3::from_array(b));
        let along = (b - a).normalize_or_zero();
        let side = along.cross(if along.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalize_or_zero();
        let up = side.cross(along);
        let out = |i: usize| { let t = TAU * (i as f32 + 0.5) / sides as f32; side * t.cos() + up * t.sin() };
        for i in 0..sides {
            let (n0, n1) = (out(i), out(i + 1));
            let n = (n0 + n1) * 0.5;
            let c = shade(col, 0.86 + 0.14 * (n.y * 0.6 + n.z * 0.3 + 0.4).clamp(0.0, 1.0));
            self.face(&[(a + n0 * r0).into(), (a + n1 * r0).into(), (b + n1 * r1).into(), (b + n0 * r1).into()], c, n.into());
        }
        if let Some(c) = ends {
            for (p, r, d) in [(a, r0, -along), (b, r1, along)] {
                if r < 0.02 { continue; }
                let ring: Vec<P> = (0..sides).map(|i| (p + out(i) * r).into()).collect();
                self.face(&ring, c, d.into());
            }
        }
    }
    /// A disc that looks a way: the face of a clock, a wheel's side.
    pub fn disc(&mut self, at: P, r: f32, sides: usize, toward: P, col: Rgba) {
        let d = Vec3::from_array(toward).normalize_or_zero();
        let side = if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y.cross(d).normalize_or_zero() };
        let up = d.cross(side);
        let ring: Vec<P> = (0..sides).map(|i| { let t = TAU * (i as f32 + 0.5) / sides as f32; (Vec3::from_array(at) + (side * t.cos() + up * t.sin()) * r).into() }).collect();
        self.face(&ring, col, toward);
    }
    /// A wheel on an axle that runs along z: a tyre with its rim.
    pub fn wheel(&mut self, at: P, r: f32, wide: f32, tyre: Rgba, hub: Rgba) {
        let n = self.by(12, 8, 6);
        let [x, y, z] = at;
        self.tube([x, y, z - wide * 0.5], [x, y, z + wide * 0.5], r, r, n, tyre, Some(tyre));
        if self.far() { return; }
        for s in [-1.0f32, 1.0] { self.disc([x, y, z + s * (wide * 0.5 + 0.012)], r * 0.56, self.by(10, 6, 4), [0.0, 0.0, s], hub); }
    }
    /// A wheel of wood or iron with its spokes, seen through.
    pub fn spoked(&mut self, at: P, r: f32, wide: f32, spokes: usize, rim: Rgba, spoke: Rgba) {
        let [x, y, z] = at;
        let n = self.by(14, 10, 8);
        let thick = (r * 0.13).max(self.by(0.05, 0.08, 0.1));
        for i in 0..n {
            let (a, b) = (TAU * i as f32 / n as f32, TAU * (i + 1) as f32 / n as f32);
            for s in [-0.5f32, 0.5] {
                let zz = z + s * wide;
                self.face(&[[x + a.cos() * r, y + a.sin() * r, zz], [x + b.cos() * r, y + b.sin() * r, zz], [x + b.cos() * (r - thick), y + b.sin() * (r - thick), zz], [x + a.cos() * (r - thick), y + a.sin() * (r - thick), zz]], rim, [0.0, 0.0, s]);
            }
            let m = (a + b) * 0.5;
            self.face(&[[x + a.cos() * r, y + a.sin() * r, z - wide * 0.5], [x + b.cos() * r, y + b.sin() * r, z - wide * 0.5], [x + b.cos() * r, y + b.sin() * r, z + wide * 0.5], [x + a.cos() * r, y + a.sin() * r, z + wide * 0.5]], shade(rim, 0.9), [m.cos(), m.sin(), 0.0]);
        }
        if self.far() { return; }
        for i in 0..spokes {
            let a = PI * i as f32 / spokes as f32;
            let (c, s) = (a.cos() * (r - thick), a.sin() * (r - thick));
            self.bar([x - c, y - s, z], [x + c, y + s, z], (r * 0.07).max(self.by(0.03, 0.05, 0.08)), spoke);
        }
        self.tube([x, y, z - wide * 0.8], [x, y, z + wide * 0.8], r * 0.14, r * 0.14, 6, spoke, Some(rim));
    }

    // ------------------------------------------------------------ outlines drawn out

    /// An outline seen from the front (x, y), drawn out from one depth to another. The outline goes
    /// against the clock and may be hollow only so far that every corner is seen from its middle.
    pub fn cut(&mut self, line: &[[f32; 2]], z0: f32, z1: f32, col: Rgba, edge: Rgba) {
        let n = line.len() as f32;
        let mid = line.iter().fold([0.0, 0.0], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
        for (i, a) in line.iter().enumerate() {
            let b = line[(i + 1) % line.len()];
            for (z, d) in [(z1, 1.0), (z0, -1.0)] { self.face(&[[mid[0], mid[1], z], [a[0], a[1], z], [b[0], b[1], z]], shade(col, if d > 0.0 { 1.0 } else { 0.9 }), [0.0, 0.0, d]); }
            let out = [b[1] - a[1], a[0] - b[0], 0.0];
            let long = (out[0] * out[0] + out[1] * out[1]).sqrt().max(1e-6);
            self.face(&[[a[0], a[1], z0], [b[0], b[1], z0], [b[0], b[1], z1], [a[0], a[1], z1]], shade(edge, 0.9 + 0.14 * out[1] / long), out);
        }
    }
    /// An outline on the ground (x, z) raised from one height to another, against the clock as
    /// seen from above with x to the right and z toward the reader.
    pub fn plan(&mut self, line: &[[f32; 2]], y0: f32, y1: f32, col: Rgba, top: Rgba) {
        let n = line.len() as f32;
        let mid = line.iter().fold([0.0, 0.0], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
        for (i, a) in line.iter().enumerate() {
            let b = line[(i + 1) % line.len()];
            self.face(&[[mid[0], y1, mid[1]], [a[0], y1, a[1]], [b[0], y1, b[1]]], top, [0.0, 1.0, 0.0]);
            let m = [(a[0] + b[0]) * 0.5 - mid[0], (a[1] + b[1]) * 0.5 - mid[1]];
            let mut out = [b[1] - a[1], a[0] - b[0]];
            if out[0] * m[0] + out[1] * m[1] < 0.0 { out = [-out[0], -out[1]]; }
            let long = (out[0] * out[0] + out[1] * out[1]).sqrt().max(1e-6);
            let k = 0.92 + 0.08 * out[1] / long;
            self.face(&[[a[0], y0, a[1]], [b[0], y0, b[1]], [b[0], y1, b[1]], [a[0], y1, a[1]]], shade(col, k), [out[0], 0.0, out[1]]);
        }
    }
    /// Skin between ribs that all have the same number of corners: a hull, a wing, a fuselage.
    /// `col` says what each strip between two corners is painted in. A skin that goes round has
    /// its last corner joined to its first.
    pub fn skin(&mut self, ribs: &[Vec<P>], round: bool, col: impl Fn(usize, usize) -> Rgba) {
        let mid = |r: &Vec<P>| { let n = r.len() as f32; r.iter().fold(Vec3::ZERO, |m, p| m + Vec3::from_array(*p) / n) };
        for (i, w) in ribs.windows(2).enumerate() {
            let centre = (mid(&w[0]) + mid(&w[1])) * 0.5;
            let n = w[0].len();
            for j in 0..if round { n } else { n - 1 } {
                let k = (j + 1) % n;
                let p = [w[0][j], w[1][j], w[1][k], w[0][k]];
                let at = p.iter().fold(Vec3::ZERO, |m, q| m + Vec3::from_array(*q) * 0.25);
                let v = p.map(Vec3::from_array);
                let mut face = (v[2] - v[0]).cross(v[3] - v[1]);
                if face.length_squared() < 1e-10 { continue; }
                face = face.normalize();
                if face.dot(at - centre) < 0.0 { face = -face; }
                let c = shade(col(i, j), 0.9 + 0.1 * (face.y * 0.6 + face.z.abs() * 0.4));
                self.face(&p, c, face.into());
            }
        }
    }

    // ------------------------------------------------------------ iron

    /// Four legs that lean together, braced across: a derrick, a pylon, the legs of a tank.
    /// `wide` at the foot and at the head, in both directions.
    pub fn lattice(&mut self, at: P, wide: [f32; 2], h: f32, bays: usize, thick: f32, col: Rgba) {
        let corner = |i: usize, t: f32| {
            let r = (wide[0] + (wide[1] - wide[0]) * t) * 0.5;
            let (sx, sz) = [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)][i % 4];
            [at[0] + sx * r, at[1] + h * t, at[2] + sz * r]
        };
        for i in 0..4 { self.bar(corner(i, 0.0), corner(i, 1.0), thick, col); }
        let bays = self.by(bays, bays.div_ceil(2), 0);
        for k in 0..bays {
            // Bays grow shorter as the legs come together.
            let t = |k: usize| { let s = k as f32 / bays as f32; s * (1.0 + 0.35 * (1.0 - s)) };
            let (t0, t1) = (t(k).min(1.0), t(k + 1).min(1.0));
            for i in 0..4 {
                if (k + i) % 2 == 0 { self.bar(corner(i, t0), corner(i + 1, t1), thick * 0.62, shade(col, 0.94)); } else { self.bar(corner(i + 1, t0), corner(i, t1), thick * 0.62, shade(col, 0.94)); }
                if self.near() && k > 0 { self.bar(corner(i, t0), corner(i + 1, t0), thick * 0.62, col); }
            }
        }
    }
    /// A girder of three or four chords from one place to another, so high and so wide, laced
    /// between: the arm of a crane, the span of a gantry.
    pub fn girder(&mut self, a: P, b: P, high: f32, wide: f32, bays: usize, thick: f32, col: Rgba) {
        let (a, b) = (Vec3::from_array(a), Vec3::from_array(b));
        let along = (b - a).normalize_or_zero();
        let side = along.cross(Vec3::Y).normalize_or_zero() * (wide * 0.5);
        let up = side.cross(along).normalize_or_zero() * high;
        let up = if up.y < 0.0 { -up } else { up };
        let low = |t: f32, s: f32| (a + (b - a) * t + side * s).to_array();
        let high = |t: f32| (a + (b - a) * t + up).to_array();
        for s in [-1.0f32, 1.0] { self.bar(low(0.0, s), low(1.0, s), thick, col); }
        self.bar(high(0.0), high(1.0), thick, col);
        let n = self.by(bays, bays.div_ceil(2), bays.div_ceil(4));
        for i in 0..n {
            let (t0, t1, m) = (i as f32 / n as f32, (i + 1) as f32 / n as f32, (i as f32 + 0.5) / n as f32);
            for s in [-1.0f32, 1.0] {
                self.bar(low(t0, s), high(m), thick * 0.6, shade(col, 0.92));
                self.bar(high(m), low(t1, s), thick * 0.6, shade(col, 0.92));
            }
        }
    }
    /// A rail on posts through several places.
    pub fn railing(&mut self, p: &[P], high: f32, every: f32, col: Rgba) {
        if self.far() { return; }
        let t = self.by(0.06, 0.12, 0.2);
        for w in p.windows(2) {
            let (a, b) = (Vec3::from_array(w[0]), Vec3::from_array(w[1]));
            let up = Vec3::Y * high;
            self.bar((a + up).into(), (b + up).into(), t, col);
            if self.near() { self.bar((a + up * 0.5).into(), (b + up * 0.5).into(), t * 0.7, col); }
            let (n, _) = share((b - a).length(), every * self.by(1.0, 2.0, 4.0));
            for i in 0..=n { let q = a + (b - a) * (i as f32 / n as f32); self.bar(q.into(), (q + up).into(), t, col); }
        }
    }

    // ------------------------------------------------------------ buildings

    pub fn kit<R>(&mut self, build: impl FnOnce(&mut Kit) -> R) -> R {
        let site = self.site;
        let mut k = Kit::new(&mut self.b, &site, self.pal, self.lod, 0.0);
        build(&mut k)
    }

    /// A range with its windows and its roof.
    pub fn body(&mut self, b: &Body) {
        let rg = b.range();
        let [w, d, h] = b.size;
        let y0 = b.at[1];
        let far = self.far();
        let mut sides: [Vec<Opening>; 4] = Default::default();
        let mut bands: Vec<(usize, f32, f32, Rgba)> = Vec::new();
        for (side, list) in sides.iter_mut().enumerate() {
            let long = if side % 2 == 0 { w } else { d };
            let own: Vec<&Hole> = b.holes.iter().filter(|o| o.side == side).collect();
            if b.lit[side] {
                for r in b.rows {
                    let ribbon = matches!(r.kind, Open::Glazed { .. }) && r.w > r.every * 0.7;
                    // A long band of glass is the outline of a modern building, and stays from afar.
                    if far { if let (true, Open::Glazed { glass, .. }) = (ribbon, r.kind) { bands.push((side, y0 + r.y, y0 + r.y + r.h, glass)); } continue; }
                    let edge = if ribbon { 0.3 } else { (r.every - r.w).min(1.0) * 0.5 };
                    if long - 2.0 * edge < r.w { continue; }
                    let (n, step) = share(long - 2.0 * edge, r.every);
                    let wide = if ribbon { r.w / r.every * step } else { r.w };
                    for i in 0..n {
                        let at = edge + step * (i as f32 + 0.5) - long * 0.5;
                        let hit = own.iter().any(|o| (at - o.u).abs() < (wide + o.w) * 0.5 + 0.25 && r.y < o.y + o.h + 0.2 && r.y + r.h > o.y - 0.2);
                        if !hit { list.push(Opening { u: u(at + long * 0.5), y: u(y0 + r.y), w: u(wide), h: u(r.h), kind: r.kind }); }
                    }
                }
            }
            if !far { for o in own { list.push(Opening { u: u(o.u + long * 0.5), y: u(y0 + o.y).max(if b.foot && matches!(o.kind, Open::Door { .. }) { crate::old::kit::FOOT } else { 0.0 }), w: u(o.w), h: u(o.h), kind: o.kind }); } }
        }
        let wall = Wall { col: b.wall, plinth: b.foot.then(|| shade(b.wall, 0.82)), frame: b.frame, sill: b.trim };
        let show = b.show;
        let trim = b.trim;
        let felt = b.roof;
        self.kit(|k| {
            let make = |i: usize| if show[i] { Side::free(&sides[i]) } else { Side::NONE };
            let eaves = matches!(b.top, Top::Pitched(..) | Top::Across(..));
            k.walls(&rg, u(y0), u(y0 + h), &wall, [make(0), make(1), make(2), make(3)], b.foot, eaves);
            for (i, lo, hi, col) in &bands { if show[*i] { let l = rg.face(*i).len; k.strip(&rg, *i, u(0.3), l - u(0.3), u(*lo), u(*hi), u(0.1), *col); } }
            let spec = |rise: f32, ends: [End; 2]| RoofSpec { h: u(y0 + h), rise: u(rise), eaves: u(0.35), verge: u(0.25), ends, col: b.roof, gable: b.wall, thick: u(0.14) };
            match b.top {
                Top::Pitched(rise, ends) => k.roof(&rg, &spec(rise, ends)),
                Top::Across(rise, ends) => {
                    let ([x, _, z], [w, d, _]) = (b.at, b.size);
                    let turned = Range::rect_across(u(x - w * 0.5), u(x + w * 0.5), u(z - d * 0.5), u(z + d * 0.5));
                    // Its own order is behind first.
                    k.roof(&turned, &spec(rise, [ends[1], ends[0]]));
                }
                Top::Flat(up) => {
                    let (hl, hd) = (rg.len * 0.5, rg.dep * 0.5);
                    flat_roof(k, rg.cx - hl, rg.cx + hl, rg.cz - hd, rg.cz + hd, u(y0 + h), u(up), trim, felt);
                }
                Top::Open => {}
            }
        });
    }

    /// A course of stone round a building, standing out a little: between two floors or, larger,
    /// under the roof.
    pub fn course(&mut self, at: P, [w, d]: [f32; 2], y: f32, high: f32, out: f32, col: Rgba) {
        if self.far() && high < 0.5 { return; }
        let [x, y0, z] = at;
        let ring = |by: f32, up: f32| { let (a, b) = (w * 0.5 + by, d * 0.5 + by); [[x - a, y0 + up, z + b], [x + a, y0 + up, z + b], [x + a, y0 + up, z - b], [x - a, y0 + up, z - b]] };
        let (lo, hi, inner, under) = (ring(out, y), ring(out, y + high), ring(-0.02, y + high), ring(-0.02, y));
        for (i, (n, k)) in [([0.0, 0.0, 1.0], 1.0), ([1.0, 0.0, 0.0], 0.93), ([0.0, 0.0, -1.0], 0.86), ([-1.0, 0.0, 0.0], 0.95)].into_iter().enumerate() {
            let j = (i + 1) % 4;
            self.face(&[lo[i], lo[j], hi[j], hi[i]], shade(col, k), n);
            self.face(&[hi[i], hi[j], inner[j], inner[i]], shade(col, 1.08), [0.0, 1.0, 0.0]);
            // From the street one looks at its underside.
            if self.near() { self.face(&[lo[i], lo[j], under[j], under[i]], shade(col, 0.55), [0.0, -1.0, 0.0]); }
        }
    }
    /// The same with a lid, where nothing else closes what is under it.
    pub fn cap(&mut self, [x, y0, z]: P, [w, d]: [f32; 2], y: f32, high: f32, out: f32, col: Rgba) {
        self.capped([x, y0 + y, z], [w + 2.0 * out, d + 2.0 * out, high], col, shade(col, 1.08));
    }

    /// A gable of stone with its slopes, `wide` across the front, from `z0` behind to `z1`.
    pub fn pediment(&mut self, x: f32, wide: f32, y: f32, rise: f32, z0: f32, z1: f32, col: Rgba, roof: Rgba) {
        let h = wide * 0.5;
        self.face(&[[x - h, y, z1], [x + h, y, z1], [x, y + rise, z1]], shade(col, 0.96), [0.0, 0.0, 1.0]);
        for s in [-1.0f32, 1.0] { self.face(&[[x + s * (h + 0.25), y - 0.05, z1 + 0.2], [x, y + rise + 0.12, z1 + 0.2], [x, y + rise + 0.12, z0], [x + s * (h + 0.25), y - 0.05, z0]], roof, [s * rise, h, 0.0]); }
        if self.near() { for s in [-1.0f32, 1.0] { self.bar([x + s * (h + 0.15), y + 0.02, z1 + 0.1], [x, y + rise + 0.05, z1 + 0.1], 0.22, shade(col, 1.06)); } }
    }

    /// Columns in a row before a front, on a step, under a beam and a gable: a portico. `z` is
    /// where the wall is, `out` how far it stands before it.
    #[allow(clippy::too_many_arguments)]
    pub fn portico(&mut self, x: f32, z: f32, wide: f32, out: f32, high: f32, many: usize, rise: f32, stone: Rgba, roof: Rgba) {
        let many = self.by(many, many, many.min(4)).max(2);
        let r = (high * 0.055).clamp(0.22, 0.55);
        let (lo, hi) = (0.45, high - 0.75);
        let steps = self.by(3, 1, 1);
        for i in 0..steps { let k = i as f32 / steps as f32; self.block([x, lo * k, z + out * 0.5 + (0.5 - 0.5 * k)], [wide + 1.6 - 0.9 * k, out + 1.0 - k, lo / steps as f32], shade(stone, 0.94)); }
        for i in 0..many {
            let cx = x + wide * (i as f32 / (many - 1) as f32 - 0.5);
            self.drum([cx, lo, z + out - r], r, r * 0.86, hi - lo, self.by(8, 6, 4), shade(stone, 1.03), None);
            if self.near() { self.block([cx, hi - 0.16, z + out - r], [r * 2.7, r * 2.7, 0.18], shade(stone, 1.06)); self.block([cx, lo, z + out - r], [r * 2.7, r * 2.7, 0.16], shade(stone, 1.0)); }
        }
        self.block([x, hi, z + out * 0.5 + 0.1], [wide + 2.0 * r + 0.5, out + 0.2, high - hi], shade(stone, 1.02));
        if rise > 0.0 { self.pediment(x, wide + 2.0 * r + 0.5, high, rise, z - 0.1, z + out + 0.2, stone, roof); }
    }

    /// A clock on each side of a tower that shows one.
    pub fn clock(&mut self, [x, y, z]: P, half: f32, r: f32) {
        if self.far() { return; }
        let (face, ink) = (*self.pal.walls.window_frame, *self.pal.smoke.soot);
        for (d, s) in [([0.0, 0.0, 1.0], [0.0, 1.0]), ([0.0, 0.0, -1.0], [0.0, -1.0]), ([1.0, 0.0, 0.0], [1.0, 0.0]), ([-1.0, 0.0, 0.0], [-1.0, 0.0])] {
            let at = |out: f32, a: f32, up: f32| [x + s[0] * (half + out) + s[1] * a, y + up, z + s[1] * (half + out) - s[0] * a];
            if self.near() { self.disc(at(0.05, 0.0, 0.0), r * 1.16, 12, d, ink); }
            self.disc(at(0.09, 0.0, 0.0), r, self.by(12, 8, 6), d, face);
            if self.near() { self.bar(at(0.13, 0.0, 0.0), at(0.13, 0.0, r * 0.72), r * 0.12, ink); self.bar(at(0.13, 0.0, 0.0), at(0.13, r * 0.5, r * 0.12), r * 0.12, ink); }
        }
    }

    /// A pole with a cloth on it.
    pub fn flag(&mut self, [x, y, z]: P, high: f32, col: Rgba) {
        if self.far() { return; }
        self.bar([x, y, z], [x, y + high, z], self.by(0.09, 0.16, 0.2), *self.pal.walls.window_frame);
        let (w, h) = (high * 0.34, high * 0.22);
        self.sheet(&[[x, y + high, z], [x + w, y + high - h * 0.15, z + w * 0.12], [x + w, y + high - h * 1.15, z + w * 0.12], [x, y + high - h, z]], col, [0.0, 0.0, 1.0]);
    }

    /// Machines on a flat roof: a box where the lift comes out and some for the air.
    pub fn plant(&mut self, x: f32, y: f32, z: f32, room: [f32; 2], many: usize, col: Rgba) {
        if self.far() { return; }
        for i in 0..many {
            let (a, b, c) = (self.luck(200 + i as i32), self.luck(230 + i as i32), self.luck(260 + i as i32));
            let size = [1.4 + 1.8 * b, 1.4 + 1.4 * c, 0.9 + 0.9 * a];
            let (px, pz) = (x + (a - 0.5) * (room[0] - size[0]).max(0.0), z + (c - 0.5) * (room[1] - size[1]).max(0.0));
            self.block([px, y, pz], size, col);
            if self.near() && i % 2 == 0 { self.disc([px, y + size[2] + 0.03, pz], size[0].min(size[1]) * 0.36, 8, [0.0, 1.0, 0.0], *self.pal.modern.mullion); }
        }
    }

    /// Panels that take the sun, in rows on a flat roof, leaning toward the front.
    pub fn panels(&mut self, x: f32, y: f32, z: f32, [w, d]: [f32; 2]) {
        let col = *self.pal.modern.solar_panel;
        let (n, step) = share(d, self.by(1.9, 2.6, 4.5));
        for i in 0..n {
            let zz = z - d * 0.5 + step * (i as f32 + 0.5);
            let (a, b) = (step * 0.34, step * 0.34 * 0.8);
            self.face(&[[x - w * 0.5, y + 0.12, zz + a], [x + w * 0.5, y + 0.12, zz + a], [x + w * 0.5, y + 0.12 + b, zz - a], [x - w * 0.5, y + 0.12 + b, zz - a]], col, [0.0, 1.0, 0.6]);
            if self.near() { self.face(&[[x - w * 0.5, y, zz - a], [x + w * 0.5, y, zz - a], [x + w * 0.5, y + 0.12 + b, zz - a], [x - w * 0.5, y + 0.12 + b, zz - a]], *self.pal.modern.shed_roof, [0.0, 0.0, -1.0]); }
        }
    }

    /// A stack with its pots, coming out of a roof.
    pub fn stack(&mut self, x: f32, z: f32, y0: f32, y1: f32, [w, d]: [f32; 2], pots: usize) {
        let col = *self.pal.brick.chimney;
        self.kit(|k| { k.stack(u(x), u(z), u(w), u(d), u(y0), u(y1), col, pots); });
    }
}

/// How the four sides of a thing are shaded beside one another, front, right, back, left.
const SIDES: [f32; 4] = [1.0, 0.93, 0.86, 0.95];

impl Hand {
    /// Something flat on one side of a box, `out` before it: a board, a panel, a band of colour.
    /// `u` runs from the middle of that side to the right as one stands before it, `y` from the
    /// foot of the box.
    #[allow(clippy::too_many_arguments)]
    pub fn plate(&mut self, at: P, size: [f32; 2], side: usize, u: [f32; 2], y: [f32; 2], out: f32, col: Rgba) {
        let [w, d] = [size[0] * 0.5 + out, size[1] * 0.5 + out];
        let place = |a: f32, up: f32| match side % 4 {
            0 => [at[0] + a, at[1] + up, at[2] + d],
            1 => [at[0] + w, at[1] + up, at[2] - a],
            2 => [at[0] - a, at[1] + up, at[2] - d],
            _ => [at[0] - w, at[1] + up, at[2] + a],
        };
        let n = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [-1.0, 0.0, 0.0]][side % 4];
        self.face(&[place(u[0], y[0]), place(u[1], y[0]), place(u[1], y[1]), place(u[0], y[1])], shade(col, SIDES[side % 4]), n);
    }
    /// A row of upright panels in several colours along one side.
    #[allow(clippy::too_many_arguments)]
    pub fn painted(&mut self, at: P, size: [f32; 2], side: usize, y: [f32; 2], every: f32, wide: f32, cols: &[Rgba]) {
        if self.far() || cols.is_empty() { return; }
        let long = if side % 2 == 0 { size[0] } else { size[1] } - 0.6;
        let (n, step) = share(long, every);
        for i in 0..n {
            let m = -long * 0.5 + step * (i as f32 + 0.5);
            let c = cols[(i * 7 + side * 3 + usize::from(self.turn)) % cols.len()];
            self.plate(at, size, side, [m - wide * 0.5, m + wide * 0.5], y, 0.07, c);
        }
    }
    /// The four bright colours of the years after the second war.
    pub fn bright(&self) -> [Rgba; 4] { let p = &self.pal.modern.panels; [*p[0], *p[1], *p[2], *p[3]] }
    /// Something of the thing's own choosing out of the paints of doors.
    pub fn paint(&self) -> Rgba { crate::old::colour::pick(&self.pal.walls.door_paints, self.luck(9)) }

    /// A small house for a bell or a view on the ridge of a roof: posts under a cap.
    pub fn lantern(&mut self, at: P, r: f32, high: f32, sides: usize, post: Rgba, cap: Rgba, gold: bool) {
        let [x, y, z] = at;
        self.drum([x, y, z], r * 1.12, r * 1.12, high * 0.14, sides, post, Some(shade(post, 1.05)));
        if self.far() { self.drum([x, y, z], r * 0.9, r * 0.9, high * 0.6, sides, shade(post, 0.86), None); } else {
            self.drum([x, y + high * 0.14, z], r * 0.62, r * 0.62, high * 0.42, sides, *self.pal.timber.belfry_louvre, None);
            for i in 0..sides { let a = TAU * (i as f32 + 0.5) / sides as f32; self.bar([x + a.cos() * r * 0.92, y + high * 0.1, z + a.sin() * r * 0.92], [x + a.cos() * r * 0.92, y + high * 0.58, z + a.sin() * r * 0.92], (r * 0.24).max(0.12), post); }
        }
        self.drum([x, y + high * 0.56, z], r * 1.15, r * 1.15, high * 0.08, sides, shade(post, 1.04), None);
        self.dome([x, y + high * 0.64, z], r * 1.08, high * 0.24, sides, cap);
        if gold && !self.far() { let g = *self.pal.vehicles.engine_brass; self.bar([x, y + high * 0.86, z], [x, y + high * 1.12, z], self.by(0.08, 0.14, 0.2), g); if self.near() { self.dome([x, y + high * 1.0, z], 0.14, 0.14, 5, g); } }
    }

    /// A motor car as it stands among many: a body and what one sees out of.
    pub fn car(&mut self, at: P, yaw: f32, col: Rgba) {
        let keep = self.site;
        self.site = Site::level(self.at(at), keep.yaw + yaw);
        if self.far() { self.block([0.0, 0.0, 0.0], [4.1, 1.7, 1.2], col); } else {
            self.soft([0.0, 0.25, 0.0], [4.1, 1.7, 0.62], 0.14, col);
            self.soft([-0.2, 0.86, 0.0], [2.2, 1.5, 0.56], 0.2, *self.pal.vehicles.window);
            self.block([-0.25, 1.40, 0.0], [1.5, 1.12, 0.05], col);
        }
        self.site = keep;
    }
    /// The paint of some car.
    pub fn motor(&self, n: i32) -> Rgba { crate::old::colour::pick(&self.pal.vehicles.motors, self.luck(n)) }
    /// Somebody else's part, put down where it is wanted and turned.
    pub fn within(&mut self, at: P, yaw: f32, build: impl FnOnce(&mut Hand)) {
        let keep = self.site;
        self.site = Site::level(self.at(at), keep.yaw + yaw);
        build(self);
        self.site = keep;
    }
}
