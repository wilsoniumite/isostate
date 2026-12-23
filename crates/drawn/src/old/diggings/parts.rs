//! The parts the wells, the pans, the washings and the mines are put
//! together from: lattices, tanks, wheels, vessels, heaps, pans and small
//! sheds. The sheds are the kit's (`crate::old::kit`), so their walls, openings
//! and roofs are the houses'.

use std::f32::consts::TAU;

use glam::Vec3;

use crate::old::colour::{lerp, shade, Rgba};
use crate::old::hash::{hash2, Seed};
use crate::old::houses::roof::Cover;
use crate::old::kit::{Detail, End, Kit, Open, Opening, Over, Range, RoofSpec, Side, Wall, FOOT};
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::scale::{BAY, STOREY};
use crate::old::site::Site;
use crate::old::works::plume;

/// How far a yard's ground lies above the land (as a works' yard does), and
/// how much higher each thing laid on it.
pub(crate) const LIFT: f32 = 0.0045;
pub(crate) const LAYER: f32 = 0.0008;
/// How far what stands on the ground reaches below it, so that a slope shows no gap.
pub(crate) const SINK: f32 = 0.008;

/// What a digging is built with: the buffers, and where the thing now being
/// built stands. `enter` steps into the frame of a part (one well of a
/// field) and gives back the frame to return to.
pub(crate) struct Pen<'a, 's> {
    pub solid: &'a mut MeshBuf,
    pub smoke: &'a mut MeshBuf,
    pub flat: &'a mut MeshBuf,
    pub site: Site<'s>,
    pub pal: &'a Palette,
    pub detail: Detail,
    /// it has been left: its colours are dulled and nothing in it moves or smokes
    pub dead: bool,
}

/// What a shed is built of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stuff {
    /// tarred or bare boards under a dark roof
    Boards,
    /// stone under stone slate
    Stone,
    /// red brick under blue slate
    Brick,
    /// painted sheet on a steel frame, nearly flat
    Sheet,
}

impl<'a, 's> Pen<'a, 's> {
    pub fn near(&self) -> bool {
        self.detail == Detail::Near
    }

    pub fn far(&self) -> bool {
        self.detail == Detail::Far
    }

    /// One of three numbers, by the level.
    pub fn by<T>(&self, far: T, play: T, near: T) -> T {
        match self.detail {
            Detail::Far => far,
            Detail::Play => play,
            Detail::Near => near,
        }
    }

    /// Step into a frame of its own at a place of this one, turned by `turn`.
    pub fn enter(&mut self, x: f32, z: f32, turn: f32) -> Site<'s> {
        let was = self.site;
        self.site = was.moved(was.at(x, z), was.yaw + turn);
        was
    }

    /// A point of the frame, `y` above the ground at the frame's middle: for what is built rigid.
    pub fn r(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.site.origin + self.site.turn() * Vec3::new(x, y, z)
    }

    /// A point of the frame, `y` above the ground just there: for what lies on the land.
    pub fn g(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.site.at(x, z) + Vec3::Y * y
    }

    /// A colour as it is while the place is at work, dulled once it has been left.
    pub fn tone(&self, c: Rgba) -> Rgba {
        if self.dead {
            lerp(c, shade(*self.pal.ground.yard_weeds, 0.72), 0.34)
        } else {
            c
        }
    }

    /// A beam from one point of the frame to another. Beams finer than the level draws are drawn as thick as it allows.
    pub fn beam(&mut self, a: [f32; 3], b: [f32; 3], t: f32, col: Rgba) {
        let (a, b) = (self.r(a[0], a[1], a[2]), self.r(b[0], b[1], b[2]));
        let t = if self.near() { t } else { t.max(0.0022) };
        self.solid.beam(a, b, t, col);
    }

    /// A box, its middle at (x, z), from `y0` up.
    #[allow(clippy::too_many_arguments)]
    pub fn boxy(&mut self, x: f32, z: f32, w: f32, d: f32, y0: f32, h: f32, col: Rgba, top: Rgba) {
        let base = self.r(x, y0, z);
        let sink = if y0 <= 0.0 { SINK } else { 0.0 };
        self.solid.block(base, w, d, h, self.site.yaw, col, Some(top), sink);
        if y0 > 0.004 && self.near() {
            // its underside shows
            let (hw, hd) = (w * 0.5, d * 0.5);
            let p = [self.r(x - hw, y0, z - hd), self.r(x + hw, y0, z - hd), self.r(x + hw, y0, z + hd), self.r(x - hw, y0, z + hd)];
            self.solid.quad_toward(p, [shade(col, 0.55); 4], Vec3::NEG_Y);
        }
    }

    /// A plate cut to a shape in the frame's upright x-y plane, from `z0` to
    /// `z1`: a horse's head, a gable, a beam with closed ends. The shape is
    /// convex and its corners go round the way of the clock's hands reversed.
    pub fn plate(&mut self, shape: &[(f32, f32)], z0: f32, z1: f32, col: Rgba) {
        let q = self.site.turn();
        let n = shape.len();
        for (z, way, k) in [(z1, 1.0, 1.0), (z0, -1.0, 0.86)] {
            let c = shade(col, k);
            for i in 1..n - 1 {
                let p = [shape[0], shape[i], shape[i + 1]].map(|(x, y)| self.r(x, y, z));
                self.solid.tri_toward(p, [c; 3], q * Vec3::Z * way);
            }
        }
        for i in 0..n {
            let (a, b) = (shape[i], shape[(i + 1) % n]);
            let out = Vec3::new(b.1 - a.1, a.0 - b.0, 0.0).normalize_or_zero();
            let c = shade(col, 0.93 + 0.12 * out.y);
            let p = [self.r(a.0, a.1, z0), self.r(b.0, b.1, z0), self.r(b.0, b.1, z1), self.r(a.0, a.1, z1)];
            self.solid.quad_toward(p, [c; 4], q * out);
        }
    }

    /// An upright drum: a tank, a vat, a silo, with a lid that rises `rise` to its middle.
    #[allow(clippy::too_many_arguments)]
    pub fn drum(&mut self, x: f32, z: f32, y0: f32, rad: f32, h: f32, rise: f32, col: Rgba, lid: Rgba) {
        let seg = self.by(6, 8, 12);
        let base = self.r(x, y0, z);
        let sink = if y0 <= 0.0 { SINK } else { 0.0 };
        self.solid.frustum_turned(base, rad, rad, h, seg, 0.3 - self.site.yaw, sink, col, None);
        self.solid.frustum_turned(base + Vec3::Y * h, rad, 0.0, rise.max(0.0008), seg, 0.3 - self.site.yaw, 0.0, lid, None);
    }

    /// A drum lying on its side along the frame's x, its middle at (x, y, z): a boiler, a pressure vessel.
    #[allow(clippy::too_many_arguments)]
    pub fn vessel(&mut self, x: f32, y: f32, z: f32, len: f32, rad: f32, col: Rgba) {
        let n = self.by(5, 6, 10);
        let q = self.site.turn();
        let hl = len * 0.5;
        let ring = |i: usize| {
            let a = i as f32 / n as f32 * TAU + 0.3;
            (a.cos() * rad, a.sin() * rad)
        };
        for i in 0..n {
            let ((y0, z0), (y1, z1)) = (ring(i), ring(i + 1));
            let out = q * Vec3::new(0.0, y0 + y1, z0 + z1);
            let k = 0.86 + 0.16 * ((y0 + y1) / (2.0 * rad)).max(-0.6);
            let p = [self.r(x - hl, y + y0, z + z0), self.r(x + hl, y + y0, z + z0), self.r(x + hl, y + y1, z + z1), self.r(x - hl, y + y1, z + z1)];
            self.solid.quad_toward(p, [shade(col, k); 4], out);
            // its ends are domed
            for s in [-1.0f32, 1.0] {
                let t = [self.r(x + s * (hl + rad * 0.45), y, z), self.r(x + s * hl, y + y0, z + z0), self.r(x + s * hl, y + y1, z + z1)];
                self.solid.tri_toward(t, [shade(col, 0.9 * k); 3], q * Vec3::new(s, 0.4 * y0 / rad, 0.4 * z0 / rad));
            }
        }
    }

    /// A wheel standing in the frame's x-y plane, its middle at `c`: from the
    /// play distance a disc, close to a rim on spokes, turned by `turn`.
    pub fn wheel(&mut self, c: [f32; 3], rad: f32, wide: f32, turn: f32, col: Rgba) {
        let q = self.site.turn();
        let n = self.by(6, 8, 14);
        let hz = wide * 0.5;
        let rim = |k: f32, i: usize| {
            let a = i as f32 / n as f32 * TAU + turn;
            (a.cos() * rad * k, a.sin() * rad * k)
        };
        for i in 0..n {
            let (a, b) = (rim(1.0, i), rim(1.0, i + 1));
            let at = |p: (f32, f32), z: f32| self.r(c[0] + p.0, c[1] + p.1, c[2] + z);
            let out = q * Vec3::new(a.0 + b.0, a.1 + b.1, 0.0);
            let tread = [at(a, hz), at(b, hz), at(b, -hz), at(a, -hz)];
            let sides: Vec<[Vec3; 4]> = if self.near() {
                let (ia, ib) = (rim(0.8, i), rim(0.8, i + 1));
                [hz, -hz].iter().map(|&z| [at(a, z), at(b, z), at(ib, z), at(ia, z)]).collect()
            } else {
                Vec::new()
            };
            let discs: Vec<[Vec3; 3]> = if self.near() { Vec::new() } else { [hz, -hz].iter().map(|&z| [at((0.0, 0.0), z), at(a, z), at(b, z)]).collect() };
            self.solid.quad_toward(tread, [shade(col, 0.9); 4], out);
            for (s, z) in sides.into_iter().zip([1.0, -1.0]) {
                self.solid.quad_toward(s, [shade(col, 1.0 + 0.1 * z); 4], q * Vec3::Z * z);
            }
            for (t, z) in discs.into_iter().zip([1.0, -1.0]) {
                self.solid.tri_toward(t, [shade(col, if i % 2 == 0 { 1.08 } else { 0.84 }); 3], q * Vec3::Z * z);
            }
        }
        if self.near() {
            for i in 0..3 {
                let a = i as f32 / 3.0 * TAU * 0.5 + turn;
                let (x, y) = (a.cos() * rad * 0.86, a.sin() * rad * 0.86);
                self.beam([c[0] - x, c[1] - y, c[2]], [c[0] + x, c[1] + y, c[2]], (rad * 0.1).max(0.0006), shade(col, 0.95));
            }
        }
    }

    /// A tapering tower of four legs, `hb` from its middle to a leg's foot
    /// each way, `ht` at the top, standing from the ground to `h`. From far
    /// off it is one slim shaft; at the play distance legs and two girts;
    /// close to it is braced in `panels` panels on every side.
    #[allow(clippy::too_many_arguments)]
    pub fn lattice(&mut self, x: f32, z: f32, hb: f32, ht: f32, h: f32, t: f32, panels: usize, col: Rgba) {
        if self.far() {
            let base = self.r(x, 0.0, z);
            self.solid.frustum_turned(base, hb * 0.8, (ht * 0.8).max(0.0016), h, 4, std::f32::consts::FRAC_PI_4 - self.site.yaw, SINK, shade(col, 1.0), None);
            return;
        }
        const C: [(f32, f32); 4] = [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)];
        let at = |i: usize, y: f32| {
            let r = hb + (ht - hb) * (y / h);
            [x + C[i % 4].0 * r, y, z + C[i % 4].1 * r]
        };
        for i in 0..4 {
            let foot = at(i, 0.0);
            self.beam([foot[0], -SINK, foot[2]], at(i, h), t, shade(col, [1.0, 0.95, 0.85, 0.9][i]));
        }
        let levels: Vec<f32> = if self.near() {
            // panels shorten toward the top, as the tower narrows
            (1..=panels).map(|i| h * (1.0 - (1.0 - i as f32 / panels as f32).powf(1.35))).collect()
        } else {
            vec![h * 0.42, h * 0.97]
        };
        let mut below = 0.0f32;
        for y in levels {
            for i in 0..4 {
                self.beam(at(i, y), at(i + 1, y), t * 0.72, shade(col, 0.92));
                if self.near() {
                    // one brace to a panel, turned about from side to side
                    let (from, to) = if i % 2 == 0 { (i, i + 1) } else { (i + 1, i) };
                    self.beam(at(from, below), at(to, y), t * 0.5, shade(col, 0.84));
                }
            }
            below = y;
        }
    }

    /// A patch of ground, an uneven round of half-widths `rx` and `rz`, following the land.
    #[allow(clippy::too_many_arguments)]
    pub fn round(&mut self, x: f32, z: f32, rx: f32, rz: f32, lift: f32, seed: Seed, col: Rgba) {
        const N: usize = 14;
        let rings = ((rx.max(rz) / 0.045).ceil() as usize).max(1);
        let edge = |i: usize| 0.86 + 0.14 * seed.pick(300 + (i % N) as i32);
        let at = |s: &Self, i: usize, k: f32| {
            let a = (i % N) as f32 / N as f32 * TAU;
            s.g(x + a.cos() * rx * edge(i) * k, lift, z + a.sin() * rz * edge(i) * k)
        };
        for j in 0..rings {
            let (k0, k1) = (j as f32 / rings as f32, (j + 1) as f32 / rings as f32);
            for i in 0..N {
                let (a, b) = (at(self, i, k1), at(self, i + 1, k1));
                if j == 0 {
                    let mid = self.g(x, lift, z);
                    self.flat.tri_toward([mid, a, b], [col; 3], Vec3::Y);
                } else {
                    let (c, d) = (at(self, i + 1, k0), at(self, i, k0));
                    self.flat.quad_toward([a, b, c, d], [col; 4], Vec3::Y);
                }
            }
        }
    }

    /// A square patch of ground following the land, in squares small enough to lie on it.
    #[allow(clippy::too_many_arguments)]
    pub fn square(&mut self, x0: f32, x1: f32, z0: f32, z1: f32, lift: f32, col: Rgba) {
        let (nx, nz) = ((((x1 - x0) / 0.05).ceil() as usize).max(1), (((z1 - z0) / 0.05).ceil() as usize).max(1));
        let (dx, dz) = ((x1 - x0) / nx as f32, (z1 - z0) / nz as f32);
        for j in 0..nz {
            for i in 0..nx {
                let (a, b, c, d) = (x0 + dx * i as f32, x0 + dx * (i + 1) as f32, z0 + dz * j as f32, z0 + dz * (j + 1) as f32);
                let p = [self.g(a, lift, d), self.g(b, lift, d), self.g(b, lift, c), self.g(a, lift, c)];
                self.flat.quad_toward(p, [col; 4], Vec3::Y);
            }
        }
    }

    /// A worn way or a run of water over the ground from one place to another.
    pub fn way(&mut self, a: (f32, f32), b: (f32, f32), wide: f32, lift: f32, col: Rgba) {
        let n = (((b.0 - a.0).hypot(b.1 - a.1) / 0.045).ceil() as usize).max(1);
        let pts: Vec<Vec3> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                self.g(a.0 + (b.0 - a.0) * t, lift, a.1 + (b.1 - a.1) * t)
            })
            .collect();
        self.flat.ribbon(&pts, wide, col);
    }

    /// A pipe laid over the ground from one place to another, on low blocks.
    pub fn pipe(&mut self, a: (f32, f32), b: (f32, f32), t: f32, col: Rgba) {
        if self.far() {
            return;
        }
        let n = (((b.0 - a.0).hypot(b.1 - a.1) / 0.06).ceil() as usize).max(1);
        let at = |s: &Self, i: usize| {
            let k = i as f32 / n as f32;
            s.g(a.0 + (b.0 - a.0) * k, LIFT + t * 0.7, a.1 + (b.1 - a.1) * k)
        };
        for i in 0..n {
            let (p, q) = (at(self, i), at(self, i + 1));
            self.solid.beam(p, q, t, col);
        }
    }

    /// A low bank or a kerb from one place to another, following the land.
    pub fn bank(&mut self, a: (f32, f32), b: (f32, f32), h: f32, t: f32, col: Rgba) {
        let site = self.site;
        let mut k = Kit::new(self.solid, &site, self.pal, self.detail, 0.0);
        k.low_wall(a, b, h, t, col);
    }

    /// A heap of loose stuff `rad` across at the foot and `h` high. `green`
    /// says how much of it has grown over: each of its faces turns at a share
    /// of its own, the foot before the top, so an old heap goes green in patches.
    #[allow(clippy::too_many_arguments)]
    pub fn heap(&mut self, x: f32, z: f32, rad: f32, h: f32, seed: Seed, col: Rgba, green: f32) {
        let n = if rad < 0.012 { self.by(5, 5, 6) } else if rad > 0.07 { self.by(8, 12, 20) } else { self.by(6, 8, 10) };
        let turn = seed.u * TAU;
        let grass = *self.pal.ground.furnace_bank;
        // its foot, a shoulder a little over half way up, and the flat of its top
        let small = rad < 0.012;
        let rings: Vec<(f32, f32)> = if small || self.far() { vec![(1.0, 0.0), (0.2, 1.0)] } else if rad > 0.07 && self.near() { vec![(1.0, 0.0), (0.74, 0.33), (0.44, 0.7), (0.17, 1.0)] } else { vec![(1.0, 0.0), (0.56, 0.55), (0.2, 1.0)] };
        let rough = |j: usize, i: usize| if small { 1.0 } else { 0.9 + 0.2 * hash2((i % n) as i32, j as i32, 400 + (seed.v * 9000.0) as i32) };
        let at = |s: &Self, j: usize, i: usize| {
            let (k, y) = rings[j];
            let a = (i % n) as f32 / n as f32 * TAU + turn;
            let r = rad * k * rough(j, i);
            if j == 0 {
                s.g(x + a.cos() * r, -SINK, z + a.sin() * r)
            } else {
                s.r(x + a.cos() * r, h * y * (0.97 + 0.03 * rough(j, i)), z + a.sin() * r)
            }
        };
        let top = self.r(x, h * 1.02, z);
        let mid = self.r(x, 0.0, z);
        let grown = |j: usize, i: usize| {
            let own = 0.12 + 0.6 * hash2(i as i32, j as i32, 900 + (seed.u * 9000.0) as i32) + 0.22 * j as f32;
            ((green - own) / 0.22).clamp(0.0, 1.0)
        };
        for i in 0..n {
            for j in 0..rings.len() - 1 {
                let p = [at(self, j, i), at(self, j, i + 1), at(self, j + 1, i + 1), at(self, j + 1, i)];
                let k = 0.9 + 0.14 * hash2(i as i32, j as i32, 77);
                let c = lerp(shade(col, k), shade(grass, k), grown(j, i));
                let out = (p[0] + p[1]) * 0.5 - mid;
                self.solid.quad_toward(p, [shade(c, 0.88), shade(c, 0.88), c, c], Vec3::new(out.x, rad * 0.8, out.z));
            }
            let j = rings.len() - 1;
            let p = [top, at(self, j, i), at(self, j, i + 1)];
            let c = lerp(shade(col, 1.06), shade(grass, 1.04), grown(j, i));
            self.solid.tri_toward(p, [c; 3], Vec3::Y);
        }
    }

    /// A shed or a hall: `len` along its ridge, `dep` through, its walls `h`
    /// high, with a door and windows by the bay and the storey as a house has.
    #[allow(clippy::too_many_arguments)]
    pub fn shed(&mut self, x: f32, z: f32, turn: f32, len: f32, dep: f32, h: f32, stuff: Stuff) {
        let was = self.enter(x, z, turn);
        let site = self.site;
        let p = self.pal;
        let (wall, roof, pitch, cover) = match stuff {
            Stuff::Boards => (*p.timber.boards, *p.roofs.barn, 0.6, Cover::Slate),
            Stuff::Stone => (*p.stone.shed, *p.slate.stone, 0.68, Cover::Slate),
            Stuff::Brick => (*p.brick.red, *p.slate.works, 0.6, Cover::Slate),
            Stuff::Sheet => (*p.modern.cladding_white, *p.modern.shed_roof, 0.22, Cover::Slate),
        };
        let (wall, roof) = (self.tone(wall), self.tone(roof));
        let w = Wall { col: wall, plinth: (stuff == Stuff::Brick).then(|| shade(wall, 0.84)), frame: *p.walls.window_frame, sill: *p.stone.sill };
        let rg = Range::rect(-len * 0.5, len * 0.5, -dep * 0.5, dep * 0.5);
        let lie = cover.lie();
        let pane = Open::Paned { cols: 2, rows: 3, round: stuff == Stuff::Stone, lit: false };
        let row = |run: f32, door: bool| {
            let mut ops = Vec::new();
            let n = ((run / (BAY * 1.15)).floor() as usize).max(1);
            let storeys = ((h / STOREY).round() as usize).max(1);
            for s in 0..storeys {
                for i in 0..n {
                    let u = run * (i as f32 + 0.5) / n as f32;
                    if s == 0 && door && i == n / 2 {
                        ops.push(Opening { u, y: FOOT, w: 0.0058, h: 0.0128, kind: Open::Door { paint: *p.timber.door, over: Over::Nothing } });
                    } else {
                        ops.push(Opening { u, y: s as f32 * STOREY + FOOT + 0.0058, w: 0.0062, h: 0.0084, kind: pane });
                    }
                }
            }
            ops.retain(|o| o.y + o.h < h - 0.001);
            ops
        };
        let (front, back, end) = (row(len, true), row(len, false), if dep > 0.02 { row(dep, false) } else { Vec::new() });
        let mut k = Kit::new(self.solid, &site, p, self.detail, 0.0);
        let y0 = -k.drop(&rg);
        k.walls(&rg, y0, h, &w, [Side::free(&front), Side::free(&end), Side::free(&back), Side::free(&end)], true, true);
        k.roof(&rg, &RoofSpec { h, rise: dep * 0.5 * pitch, eaves: lie.eaves, verge: lie.verge, ends: [End::Gable, End::Gable], col: roof, gable: wall, thick: lie.thick });
        self.site = was;
    }

    /// The shell of a building whose roof has gone: its four walls, broken
    /// down to heights of their own, open to the sky.
    #[allow(clippy::too_many_arguments)]
    pub fn ruin(&mut self, x: f32, z: f32, len: f32, dep: f32, h: f32, seed: Seed, col: Rgba) {
        let (hl, hd) = (len * 0.5, dep * 0.5);
        let c = [(x - hl, z + hd), (x + hl, z + hd), (x + hl, z - hd), (x - hl, z - hd)];
        let thick = 0.0026;
        for i in 0..4 {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            let m = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
            let (k0, k1) = (0.55 + 0.45 * seed.pick(20 + i as i32), 0.4 + 0.6 * seed.pick(30 + i as i32));
            self.bank(a, m, h * k0, thick, shade(col, [1.0, 0.93, 0.86, 0.95][i]));
            self.bank(m, b, h * k1, thick, shade(col, [1.0, 0.93, 0.86, 0.95][i]));
        }
    }

    /// A chimney of brick or stone on the ground, round, with smoke from it
    /// (`puff`, none if nought) while the place is at work.
    #[allow(clippy::too_many_arguments)]
    pub fn chimney(&mut self, x: f32, z: f32, h: f32, rad: f32, col: Rgba, puff: f32, phase: f32) {
        let seg = self.by(5, 7, 10);
        let col = self.tone(col);
        let base = self.r(x, 0.0, z);
        let soot = *self.pal.smoke.stack_top;
        self.solid.frustum_turned(base, rad, rad * 0.66, h, seg, 0.2, SINK, col, Some(soot));
        if self.near() {
            // its head oversails
            self.solid.frustum_turned(base + Vec3::Y * (h - 0.0042), rad * 0.8, rad * 0.84, 0.0024, seg, 0.2, 0.0, shade(col, 0.86), Some(shade(col, 0.8)));
        }
        if puff > 0.0 && !self.dead {
            plume(self.smoke, base + Vec3::Y * h, puff, phase * TAU, *self.pal.smoke.puff);
        }
    }

    /// A white plume from a place in the frame: steam off a pan or an engine.
    pub fn steam(&mut self, x: f32, y: f32, z: f32, scale: f32, phase: f32) {
        if !self.dead {
            let top = self.r(x, y, z);
            plume(self.smoke, top, scale, phase * TAU, *self.pal.smoke.steam);
        }
    }

    /// A pan or a pond: a floor of water or salt within a low bank all round.
    #[allow(clippy::too_many_arguments)]
    pub fn pan(&mut self, x0: f32, x1: f32, z0: f32, z1: f32, bank: Rgba, floor: Rgba) {
        self.square(x0, x1, z0, z1, LIFT + 2.0 * LAYER, floor);
        if self.far() {
            return;
        }
        let (t, h) = (0.0026, LIFT + 0.0032);
        for (a, b) in [((x0, z1), (x1, z1)), ((x1, z1), (x1, z0)), ((x1, z0), (x0, z0)), ((x0, z0), (x0, z1))] {
            self.bank(a, b, h, t, bank);
        }
    }
}
