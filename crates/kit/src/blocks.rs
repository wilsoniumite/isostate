//! Boxes, roofs, drums and bars: what every bare block is put together from.
//!
//! x runs to the right, y up and z away from whoever stands at the back looking at the
//! front, which faces -z. The corners of a face turn left as one looks at it from outside.

use crate::{Detail, Dye, Ink, Mesh};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

/// One scale for everything, read off a house (design page 16). Metres.
pub(crate) const STOREY: f32 = 2.8;
pub(crate) const DOOR: [f32; 2] = [1.0, 2.1];
pub(crate) const PANE: [f32; 2] = [0.95, 1.3];
/// The bar of a window: nothing is finer than this.
pub(crate) const BAR: f32 = 0.12;
pub(crate) const BEAM: f32 = 0.25;
/// How far a pane stands before its wall, so that the two never flicker.
const PROUD: f32 = 0.06;

/// Decimetres to metres, with what is usual where nothing was said.
pub(crate) fn dm(size: u16, usual: f32) -> f32 {
    if size == 0 { usual } else { size as f32 / 10.0 }
}

pub(crate) struct Blocks {
    pub mesh: Mesh,
    pub detail: Detail,
}

/// An upright wall seen from outside: its left foot, the way to the right, how long.
#[derive(Clone, Copy)]
pub(crate) struct Wall {
    pub from: Vec3,
    pub along: Vec3,
    pub wide: f32,
}

impl Wall {
    pub fn out(self) -> Vec3 { self.along.cross(Vec3::Y) }
    pub fn at(self, u: f32, v: f32, off: f32) -> Vec3 {
        self.from + self.along * u + Vec3::Y * v + self.out() * off
    }
}

/// The four walls of a box: front, right, back, left.
pub(crate) fn walls(lo: Vec3, hi: Vec3) -> [Wall; 4] {
    let (wide, deep) = (hi.x - lo.x, hi.z - lo.z);
    [
        Wall { from: vec3(hi.x, lo.y, lo.z), along: vec3(-1.0, 0.0, 0.0), wide },
        Wall { from: vec3(hi.x, lo.y, hi.z), along: vec3(0.0, 0.0, -1.0), wide: deep },
        Wall { from: vec3(lo.x, lo.y, hi.z), along: vec3(1.0, 0.0, 0.0), wide },
        Wall { from: vec3(lo.x, lo.y, lo.z), along: vec3(0.0, 0.0, 1.0), wide: deep },
    ]
}

/// Rows of windows on a wall.
#[derive(Clone, Copy)]
pub(crate) struct Rows {
    pub floors: usize,
    /// From one floor to the next, and from a floor to the foot of its windows.
    pub high: f32,
    pub sill: f32,
    pub pane: [f32; 2],
    /// About so far from one window to the next.
    pub every: f32,
    pub ink: Ink,
}

impl Rows {
    pub fn of_a_house(floors: usize, ink: Ink) -> Rows {
        Rows { floors, high: STOREY, sill: 0.95, pane: PANE, every: 2.4, ink }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum RoofForm { Gable, Hip, Flat, LeanTo, Barrel, Saw(usize) }

#[derive(Clone, Copy)]
pub(crate) struct Roof {
    pub form: RoofForm,
    pub rise: f32,
    /// How far it hangs out over the eaves, and over the gables. A house joined to its
    /// neighbour has none of the second, or the two roofs would lie in one another.
    pub over: f32,
    pub ends: f32,
    /// The ridge runs along x, as in a row of houses that turn their eaves to the street.
    pub along_x: bool,
    pub ink: Ink,
    pub gable: Ink,
}

impl Blocks {
    pub fn new(detail: Detail) -> Blocks { Blocks { mesh: Mesh::default(), detail } }
    pub fn near(&self) -> bool { self.detail == Detail::Near }
    pub fn far(&self) -> bool { self.detail == Detail::Far }
    /// Sides of something round, fewer when it is further away.
    pub fn sides(&self, near: usize) -> usize {
        match self.detail {
            Detail::Near => near,
            Detail::Usual => (near * 2 / 3).max(5),
            Detail::Far => (near / 2).clamp(4, 6),
        }
    }

    /// A flat face without bays.
    pub fn face(&mut self, corners: &[Vec3], ink: Ink) {
        let n = corners.len();
        let mut turn = Vec3::ZERO;
        for i in 0..n {
            turn += corners[i].cross(corners[(i + 1) % n]);
        }
        let facing = turn.normalize_or_zero();
        if n < 3 || facing == Vec3::ZERO {
            return;
        }
        let first = self.mesh.points.len() as u32;
        for corner in corners {
            self.mesh.points.push(corner.to_array());
            self.mesh.faces.push(facing.to_array());
            self.mesh.dyes.push(Dye::Ink(ink));
        }
        for i in 1..n as u32 - 1 {
            self.mesh.corners.extend([first, first + i, first + i + 1]);
        }
    }

    /// A face with some thickness, for a roof or a leaf that is seen from below as well.
    pub fn plate(&mut self, corners: [Vec3; 4], thick: f32, ink: Ink) {
        let up = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize_or_zero() * thick;
        self.block(corners, corners.map(|c| c + up), ink, true);
    }

    /// Four corners below and four above, both turning left as seen from above.
    pub fn block(&mut self, below: [Vec3; 4], above: [Vec3; 4], ink: Ink, underside: bool) {
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.face(&[below[i], below[j], above[j], above[i]], ink);
        }
        self.face(&above, ink);
        if underside {
            self.face(&[below[3], below[2], below[1], below[0]], ink);
        }
    }

    /// A box. Its underside is made only when it hangs above the ground.
    pub fn cube(&mut self, lo: Vec3, hi: Vec3, ink: Ink) {
        self.block(ring(lo, hi, lo.y), ring(lo, hi, hi.y), ink, lo.y > 0.05);
    }

    /// A box by the middle of its foot.
    pub fn stand(&mut self, foot: Vec3, wide: f32, deep: f32, high: f32, ink: Ink) {
        let half = vec3(wide / 2.0, 0.0, deep / 2.0);
        self.cube(foot - half, foot + half + Vec3::Y * high, ink);
    }

    /// Walls only, for whatever gets a roof.
    pub fn walls(&mut self, lo: Vec3, hi: Vec3, ink: Ink) {
        let (below, above) = (ring(lo, hi, lo.y), ring(lo, hi, hi.y));
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.face(&[below[i], below[j], above[j], above[i]], ink);
        }
    }

    /// A straight square bar from one point to another.
    pub fn bar(&mut self, a: Vec3, b: Vec3, thick: f32, ink: Ink) {
        let way = (b - a).normalize_or_zero();
        if way == Vec3::ZERO {
            return;
        }
        let lean = if way.y.abs() > 0.95 { Vec3::X } else { Vec3::Y };
        let s = way.cross(lean).normalize_or_zero() * (thick / 2.0);
        let u = way.cross(s);
        let at = |p: Vec3| [p - s - u, p + s - u, p + s + u, p - s + u];
        self.block(at(a), at(b), ink, true);
    }

    /// Anything that goes straight up from an outline. The outline turns left as seen
    /// from above; `lean` widens it (above 1) or narrows it towards the top.
    pub fn prism(&mut self, outline: &[[f32; 2]], low: f32, high: f32, lean: f32, side: Ink, top: Ink) {
        let n = outline.len();
        if n < 3 {
            return;
        }
        let below: Vec<Vec3> = outline.iter().map(|p| vec3(p[0], low, p[1])).collect();
        let above: Vec<Vec3> = outline.iter().map(|p| vec3(p[0] * lean, high, p[1] * lean)).collect();
        for i in 0..n {
            let j = (i + 1) % n;
            self.face(&[below[i], below[j], above[j], above[i]], side);
        }
        self.face(&above, top);
    }

    /// Something round: a chimney, a tank, a trunk, a cone when `top` is nought.
    pub fn drum(&mut self, foot: Vec3, wide: f32, top: f32, high: f32, sides: usize, ink: Ink, lid: Option<Ink>) {
        let (r0, r1) = (wide / 2.0, top / 2.0);
        let at = |i: usize, r: f32, y: f32| {
            let a = (i as f32 + 0.5) / sides as f32 * TAU;
            foot + vec3(a.cos() * r, y, a.sin() * r)
        };
        for i in 0..sides {
            let j = i + 1;
            if r1 < 0.01 {
                self.face(&[at(j, r0, 0.0), at(i, r0, 0.0), foot + Vec3::Y * high], ink);
            } else if r0 < 0.01 {
                self.face(&[foot, at(i, r1, high), at(j, r1, high)], ink);
            } else {
                self.face(&[at(j, r0, 0.0), at(i, r0, 0.0), at(i, r1, high), at(j, r1, high)], ink);
            }
        }
        if let (Some(lid), true) = (lid, r1 >= 0.01) {
            let rim: Vec<Vec3> = (0..sides).rev().map(|i| at(i, r1, high)).collect();
            self.face(&rim, lid);
        }
    }

    /// Half a ball on top of something round.
    pub fn dome(&mut self, foot: Vec3, wide: f32, high: f32, sides: usize, ink: Ink) {
        let rings = if self.far() { 1 } else if self.near() { 3 } else { 2 };
        for i in 0..rings {
            let (a, b) = (i as f32 / rings as f32 * PI / 2.0, (i + 1) as f32 / rings as f32 * PI / 2.0);
            let (low, top) = (a.sin() * high, b.sin() * high);
            self.drum(foot + Vec3::Y * low, a.cos() * wide, b.cos() * wide, top - low, sides, ink, None);
        }
    }

    /// Flat on a wall: a window, a door, a sign.
    pub fn pane(&mut self, wall: Wall, u: f32, v: f32, size: [f32; 2], ink: Ink) {
        self.pane_off(wall, u, v, size, PROUD, ink);
    }
    fn pane_off(&mut self, wall: Wall, u: f32, v: f32, size: [f32; 2], off: f32, ink: Ink) {
        let [w, h] = size;
        self.face(&[wall.at(u, v, off), wall.at(u + w, v, off), wall.at(u + w, v + h, off), wall.at(u, v + h, off)], ink);
    }

    /// Windows in rows. `skip` keeps the place of a door free: column, floor.
    pub fn windows(&mut self, wall: Wall, rows: Rows, frame: Ink, skip: impl Fn(usize, usize) -> bool) {
        if self.far() {
            return;
        }
        let across = columns(wall.wide, rows.every, rows.pane[0]);
        let step = wall.wide / across.max(1) as f32;
        for floor in 0..rows.floors {
            for column in 0..across {
                if skip(column, floor) {
                    continue;
                }
                let u = step * (column as f32 + 0.5) - rows.pane[0] / 2.0;
                let v = floor as f32 * rows.high + rows.sill;
                if self.near() {
                    let edge = BAR * 0.8;
                    self.pane_off(wall, u - edge, v - edge, [rows.pane[0] + 2.0 * edge, rows.pane[1] + 2.0 * edge], PROUD * 0.5, frame);
                }
                self.pane(wall, u, v, rows.pane, rows.ink);
                if self.near() {
                    self.pane_off(wall, u + rows.pane[0] / 2.0 - BAR / 2.0, v, [BAR, rows.pane[1]], PROUD * 1.5, frame);
                }
            }
        }
    }

    /// One long window to a floor, for buildings whose floors have to be counted from afar.
    pub fn bands(&mut self, wall: Wall, floors: usize, high: f32, sill: f32, tall: f32, ink: Ink) {
        for floor in 0..floors {
            self.pane(wall, wall.wide * 0.05, floor as f32 * high + sill, [wall.wide * 0.9, tall], ink);
        }
    }

    pub fn door(&mut self, wall: Wall, middle: f32, size: [f32; 2], ink: Ink) {
        if !self.far() {
            self.pane(wall, middle - size[0] / 2.0, 0.0, size, ink);
        }
    }

    /// Closes the box between two corners at the height of `lo.y`.
    pub fn roof(&mut self, lo: Vec3, hi: Vec3, roof: Roof) {
        let middle = vec3((lo.x + hi.x) / 2.0, lo.y, (lo.z + hi.z) / 2.0);
        let (mut long, mut across) = (hi.x - lo.x, hi.z - lo.z);
        if !roof.along_x {
            std::mem::swap(&mut long, &mut across);
        }
        let turn = if roof.along_x { 0.0 } else { PI / 2.0 };
        self.put(middle, turn, |b| b.roof_along_x(long / 2.0, across / 2.0, roof));
    }

    fn roof_along_x(&mut self, a: f32, c: f32, roof: Roof) {
        let Roof { form, rise, over, ends, ink, gable, .. } = roof;
        match form {
            RoofForm::Flat => {
                self.face(&[vec3(-a, 0.0, c), vec3(a, 0.0, c), vec3(a, 0.0, -c), vec3(-a, 0.0, -c)], ink);
                if !self.far() && rise > 0.0 {
                    // A low wall round the edge.
                    let t = 0.3;
                    for (x0, z0, x1, z1) in [(-a, -c, a, -c + t), (-a, c - t, a, c), (-a, -c + t, -a + t, c - t), (a - t, -c + t, a, c - t)] {
                        self.cube(vec3(x0, 0.0, z0), vec3(x1, rise, z1), gable);
                    }
                }
            }
            RoofForm::Gable => {
                let drop = -over * rise / c.max(0.1);
                let (x, z) = (a + ends, c + over);
                self.slope([vec3(x, drop, -z), vec3(-x, drop, -z), vec3(-x, rise, 0.0), vec3(x, rise, 0.0)], ink);
                self.slope([vec3(-x, drop, z), vec3(x, drop, z), vec3(x, rise, 0.0), vec3(-x, rise, 0.0)], ink);
                self.face(&[vec3(a, 0.0, c), vec3(a, 0.0, -c), vec3(a, rise, 0.0)], gable);
                self.face(&[vec3(-a, 0.0, -c), vec3(-a, 0.0, c), vec3(-a, rise, 0.0)], gable);
            }
            RoofForm::Hip => {
                let drop = -over * rise / c.max(0.1);
                let (x, z) = (a + over, c + over);
                let ridge = (a - c * 0.9).max(0.0);
                self.slope([vec3(x, drop, -z), vec3(-x, drop, -z), vec3(-ridge, rise, 0.0), vec3(ridge, rise, 0.0)], ink);
                self.slope([vec3(-x, drop, z), vec3(x, drop, z), vec3(ridge, rise, 0.0), vec3(-ridge, rise, 0.0)], ink);
                self.face(&[vec3(x, drop, z), vec3(x, drop, -z), vec3(ridge, rise, 0.0)], ink);
                self.face(&[vec3(-x, drop, -z), vec3(-x, drop, z), vec3(-ridge, rise, 0.0)], ink);
            }
            RoofForm::LeanTo => {
                self.slope([vec3(a, 0.0, -c - over), vec3(-a, 0.0, -c - over), vec3(-a, rise, c), vec3(a, rise, c)], ink);
                self.face(&[vec3(a, 0.0, c), vec3(a, 0.0, -c), vec3(a, rise, c)], gable);
                self.face(&[vec3(-a, 0.0, -c), vec3(-a, 0.0, c), vec3(-a, rise, c)], gable);
                self.face(&[vec3(-a, 0.0, c), vec3(a, 0.0, c), vec3(a, rise, c), vec3(-a, rise, c)], gable);
            }
            RoofForm::Barrel => {
                let parts = if self.far() { 3 } else { 6 };
                let arc: Vec<[f32; 2]> = (0..=parts)
                    .map(|i| {
                        let t = i as f32 / parts as f32 * PI;
                        [t.sin() * rise, -t.cos() * c]
                    })
                    .collect();
                for w in arc.windows(2) {
                    let ([y0, z0], [y1, z1]) = (w[0], w[1]);
                    self.face(&[vec3(a, y0, z0), vec3(-a, y0, z0), vec3(-a, y1, z1), vec3(a, y1, z1)], ink);
                }
                let mut end: Vec<Vec3> = arc.iter().map(|p| vec3(a, p[0], p[1])).collect();
                end.rotate_right(1);
                self.face(&end, gable);
                let other: Vec<Vec3> = end.iter().rev().map(|p| vec3(-a, p.y, p.z)).collect();
                self.face(&other, gable);
            }
            RoofForm::Saw(teeth) => {
                let teeth = teeth.max(1);
                let step = 2.0 * a / teeth as f32;
                for i in 0..teeth {
                    let (x0, x1) = (-a + step * i as f32, -a + step * (i + 1) as f32);
                    self.face(&[vec3(x0, 0.0, -c), vec3(x0, 0.0, c), vec3(x1, rise, c), vec3(x1, rise, -c)], ink);
                    self.face(&[vec3(x1, 0.0, c), vec3(x1, 0.0, -c), vec3(x1, rise, -c), vec3(x1, rise, c)], Ink::Glass);
                    self.face(&[vec3(x1, 0.0, -c), vec3(x0, 0.0, -c), vec3(x1, rise, -c)], gable);
                    self.face(&[vec3(x0, 0.0, c), vec3(x1, 0.0, c), vec3(x1, rise, c)], gable);
                }
            }
        }
    }

    /// One side of a roof, with some thickness when it can be seen from below.
    fn slope(&mut self, corners: [Vec3; 4], ink: Ink) {
        if self.near() { self.plate(corners, 0.15, ink) } else { self.face(&corners, ink) }
    }

    /// Builds something round nought and then puts it somewhere, turned to the left as
    /// seen from above.
    pub fn put(&mut self, at: Vec3, turn: f32, build: impl FnOnce(&mut Blocks)) {
        let from = self.mesh.points.len();
        build(self);
        let (s, c) = turn.sin_cos();
        let turned = |p: [f32; 3]| [p[0] * c + p[2] * s, p[1], -p[0] * s + p[2] * c];
        for p in &mut self.mesh.points[from..] {
            let t = turned(*p);
            *p = [t[0] + at.x, t[1] + at.y, t[2] + at.z];
        }
        for f in &mut self.mesh.faces[from..] {
            *f = turned(*f);
        }
    }

    /// Legs and crosses, as of a pylon, a headframe or a derrick.
    pub fn lattice(&mut self, foot: Vec3, wide: f32, top: f32, high: f32, ink: Ink) {
        let corner = |i: usize, w: f32| {
            let (x, z) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][i % 4];
            vec3(x * w / 2.0, 0.0, z * w / 2.0)
        };
        let thick = if self.far() { BEAM * 2.0 } else { BEAM };
        for i in 0..4 {
            self.bar(foot + corner(i, wide), foot + corner(i, top) + Vec3::Y * high, thick, ink);
        }
        if self.far() {
            return;
        }
        let floors = ((high / wide.max(1.0)) as usize).clamp(1, if self.near() { 7 } else { 4 });
        for f in 0..floors {
            let (t0, t1) = (f as f32 / floors as f32, (f + 1) as f32 / floors as f32);
            let (w0, w1) = (wide + (top - wide) * t0, wide + (top - wide) * t1);
            for i in 0..4 {
                self.bar(foot + corner(i, w0) + Vec3::Y * high * t0, foot + corner(i + 1, w1) + Vec3::Y * high * t1, BAR, ink);
            }
        }
    }
}

/// How many windows fit side by side.
pub(crate) fn columns(wide: f32, every: f32, pane: f32) -> usize {
    if wide < pane + 0.5 { 0 } else { ((wide / every).round() as usize).max(1) }
}

fn ring(lo: Vec3, hi: Vec3, y: f32) -> [Vec3; 4] {
    [vec3(lo.x, y, hi.z), vec3(hi.x, y, hi.z), vec3(hi.x, y, lo.z), vec3(lo.x, y, lo.z)]
}
