//! The ball and its grid: a cube blown up onto the sphere.
//!
//! Each of the cube's six faces is cut into `n` by `n` cells, and the cut is
//! equiangular: seen from the planet's centre, every column of a face spans the
//! same angle (90 degrees over `n`). That keeps the cells nearly square and
//! nearly of one size everywhere (the largest is about 1.41 times the smallest in
//! area), with no crowding at the poles as a grid of latitude and longitude has.
//!
//! A cell is numbered `face * n * n + j * n + i`. Face `f` looks down axis
//! `f / 2` (x, y, z), from its positive end when `f` is even; its columns `i`
//! run along the next axis round and its rows `j` along the one after. The
//! planet's own axis is z: latitude is measured from the plane z = 0.
//!
//! To find a cell's neighbours the grid counts in half-cells on the cube's
//! surface, where the cube runs from `-n` to `n` on each axis and a cell's
//! middle has odd coordinates. A step off one face's edge comes out on the next
//! face by folding the corner over (`fold`), which is exact, so that two cells
//! are always each other's neighbours. Most cells have eight; the three cells
//! round each of the cube's eight corners have seven, since only three cells
//! meet there.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

pub type V3 = [f64; 3];

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

pub fn unit(a: V3) -> V3 {
    let l = norm(a);
    if l == 0.0 { [0.0, 0.0, 1.0] } else { [a[0] / l, a[1] / l, a[2] / l] }
}

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// The angle between two unit vectors, in radians (exact for small angles too).
pub fn angle(a: V3, b: V3) -> f64 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    2.0 * (norm(d) / 2.0).min(1.0).asin()
}

/// The point at a latitude and longitude, both in radians.
pub fn from_lat_lon(lat: f64, lon: f64) -> V3 {
    [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()]
}

/// Up to eight neighbours of a cell: the four across its sides first (+i, -i,
/// +j, -j as far as the face allows), then the four across its corners.
#[derive(Clone, Copy, Debug)]
pub struct Neighbours {
    pub cells: [u32; 8],
    pub len: usize,
    /// How many of `cells` are across a side (4); the rest are across a corner.
    pub sides: usize,
}

impl Neighbours {
    pub fn all(&self) -> &[u32] {
        &self.cells[..self.len]
    }
    pub fn sides(&self) -> &[u32] {
        &self.cells[..self.sides]
    }
}

#[derive(Clone, Debug)]
pub struct Grid {
    /// Cells along a face's side.
    pub n: usize,
    /// The planet's radius, km.
    pub radius_km: f64,
    /// `tan` of each column's middle angle: a cell's middle on the cube is
    /// (±1, tan_mid[i], tan_mid[j]) before it is blown up onto the ball.
    tan_mid: Vec<f64>,
    /// Area of the cell at (i, j) of any face, km² (the six faces are alike).
    face_area: Vec<f64>,
}

/// The area of the patch of the unit sphere over the cube face's square from
/// (0, 0) to (x, y), measured in the face's plane at distance 1, by the exact
/// formula for a gnomonic rectangle.
fn corner_area(x: f64, y: f64) -> f64 {
    (x * y / (1.0 + x * x + y * y).sqrt()).atan()
}

impl Grid {
    pub fn new(n: usize, radius_km: f64) -> Grid {
        assert!(n >= 1, "a face needs at least one cell");
        let step = FRAC_PI_2 / n as f64;
        let tan_mid = (0..n).map(|i| (-FRAC_PI_4 + (i as f64 + 0.5) * step).tan()).collect();
        let edge: Vec<f64> = (0..=n).map(|i| (-FRAC_PI_4 + i as f64 * step).tan()).collect();
        let r2 = radius_km * radius_km;
        let mut face_area = Vec::with_capacity(n * n);
        for j in 0..n {
            for i in 0..n {
                let (x0, x1, y0, y1) = (edge[i], edge[i + 1], edge[j], edge[j + 1]);
                let a = corner_area(x1, y1) - corner_area(x0, y1) - corner_area(x1, y0) + corner_area(x0, y0);
                face_area.push(a * r2);
            }
        }
        Grid { n, radius_km, tan_mid, face_area }
    }

    pub fn cells(&self) -> usize {
        6 * self.n * self.n
    }

    /// The face, column and row of a cell.
    pub fn fij(&self, c: usize) -> (usize, usize, usize) {
        let nn = self.n * self.n;
        (c / nn, c % self.n, (c % nn) / self.n)
    }

    pub fn cell(&self, f: usize, i: usize, j: usize) -> usize {
        f * self.n * self.n + j * self.n + i
    }

    /// The middle of a cell, as a unit vector.
    pub fn centre(&self, c: usize) -> V3 {
        let (f, i, j) = self.fij(c);
        let (k, s) = (f / 2, if f % 2 == 0 { 1.0 } else { -1.0 });
        let mut p = [0.0; 3];
        p[k] = s;
        p[(k + 1) % 3] = self.tan_mid[i];
        p[(k + 2) % 3] = self.tan_mid[j];
        unit(p)
    }

    pub fn area_km2(&self, c: usize) -> f64 {
        self.face_area[c % (self.n * self.n)]
    }

    pub fn total_area_km2(&self) -> f64 {
        4.0 * PI * self.radius_km * self.radius_km
    }

    /// The side of a mean cell, km.
    pub fn cell_km(&self) -> f64 {
        (self.total_area_km2() / self.cells() as f64).sqrt()
    }

    /// Latitude and longitude of a cell's middle, radians.
    pub fn lat_lon(&self, c: usize) -> (f64, f64) {
        let p = self.centre(c);
        (p[2].clamp(-1.0, 1.0).asin(), p[1].atan2(p[0]))
    }

    /// The face a point lies over, and its two angles on that face (each in
    /// -45 to 45 degrees, as radians).
    fn face_angles(p: V3) -> (usize, f64, f64) {
        let ax = [p[0].abs(), p[1].abs(), p[2].abs()];
        let k = if ax[0] >= ax[1] && ax[0] >= ax[2] {
            0
        } else if ax[1] >= ax[2] {
            1
        } else {
            2
        };
        let f = 2 * k + if p[k] >= 0.0 { 0 } else { 1 };
        let d = ax[k];
        let a = (p[(k + 1) % 3] / d).atan();
        let b = (p[(k + 2) % 3] / d).atan();
        (f, a, b)
    }

    /// The cell a point lies in (the point need not be of length 1).
    pub fn cell_of(&self, p: V3) -> usize {
        let (f, a, b) = Grid::face_angles(p);
        let n = self.n as f64;
        let i = (((a + FRAC_PI_4) / FRAC_PI_2 * n).floor().max(0.0) as usize).min(self.n - 1);
        let j = (((b + FRAC_PI_4) / FRAC_PI_2 * n).floor().max(0.0) as usize).min(self.n - 1);
        self.cell(f, i, j)
    }

    /// A cell's middle in half-cells on the cube's surface.
    fn q_of(&self, c: usize) -> [i64; 3] {
        let (f, i, j) = self.fij(c);
        let n = self.n as i64;
        let (k, s) = (f / 2, if f % 2 == 0 { 1 } else { -1 });
        let mut q = [0i64; 3];
        q[k] = s * n;
        q[(k + 1) % 3] = 2 * i as i64 + 1 - n;
        q[(k + 2) % 3] = 2 * j as i64 + 1 - n;
        q
    }

    /// The cell whose middle is at `q`, a point on the cube's surface in
    /// half-cells with one coordinate at ±n.
    fn cell_of_q(&self, q: [i64; 3]) -> usize {
        let n = self.n as i64;
        let k = (0..3).find(|&k| q[k].abs() == n).expect("a point on the cube's surface");
        let f = 2 * k + if q[k] > 0 { 0 } else { 1 };
        let i = ((q[(k + 1) % 3] + n - 1) / 2) as usize;
        let j = ((q[(k + 2) % 3] + n - 1) / 2) as usize;
        self.cell(f, i, j)
    }

    /// A step of (du, dv) columns and rows from cell `c`, which may go off its
    /// face's edge and come out on the next face; None at a cube's corner,
    /// where the step would leave two edges at once.
    fn step(&self, c: usize, di: i64, dj: i64) -> Option<usize> {
        let n = self.n as i64;
        let mut q = self.q_of(c);
        let k = self.fij(c).0 / 2;
        let s = q[k].signum();
        let (u, v) = ((k + 1) % 3, (k + 2) % 3);
        q[u] += 2 * di;
        q[v] += 2 * dj;
        let out_u = q[u].abs() > n;
        let out_v = q[v].abs() > n;
        if out_u && out_v {
            return None;
        }
        for (t, out) in [(u, out_u), (v, out_v)] {
            if out {
                // fold the step over the edge onto face t
                q[t] = q[t].signum() * n;
                q[k] = s * (n - 1);
            }
        }
        Some(self.cell_of_q(q))
    }

    pub fn neighbours(&self, c: usize) -> Neighbours {
        let mut out = Neighbours { cells: [u32::MAX; 8], len: 0, sides: 0 };
        for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            if let Some(d) = self.step(c, di, dj) {
                out.cells[out.len] = d as u32;
                out.len += 1;
            }
        }
        out.sides = out.len;
        for (di, dj) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
            if let Some(d) = self.step(c, di, dj) {
                // on a face of one cell a corner step can come back to a side neighbour
                if !out.cells[..out.len].contains(&(d as u32)) && d != c {
                    out.cells[out.len] = d as u32;
                    out.len += 1;
                }
            }
        }
        out
    }

    /// The great-circle distance between the middles of two cells, km.
    pub fn distance_km(&self, a: usize, b: usize) -> f64 {
        angle(self.centre(a), self.centre(b)) * self.radius_km
    }

    /// A field read at any point of the sphere: bilinear between the four cell
    /// middles round the point, in the face's angles. Across a face's edge the
    /// cells of the next face stand in for the missing ones, so the reading runs
    /// on with no seam larger than a small part of a cell's step; at a cube's
    /// corner the one missing cell is left out and the weights made up again.
    pub fn sample(&self, field: &[f32], p: V3) -> f32 {
        let (f, a, b) = Grid::face_angles(p);
        let n = self.n as f64;
        let fi = (a + FRAC_PI_4) / FRAC_PI_2 * n - 0.5;
        let fj = (b + FRAC_PI_4) / FRAC_PI_2 * n - 0.5;
        let (i0, j0) = (fi.floor(), fj.floor());
        let (t, s) = (fi - i0, fj - j0);
        let (i0, j0) = (i0 as i64, j0 as i64);
        let nn = self.n as i64;
        // the cell (i0, j0) itself may lie off the face, one step out
        let ci = i0.clamp(0, nn - 1);
        let cj = j0.clamp(0, nn - 1);
        let base = self.cell(f, ci as usize, cj as usize);
        let mut sum = 0.0f64;
        let mut wsum = 0.0f64;
        for (di, dj, w) in [(0, 0, (1.0 - t) * (1.0 - s)), (1, 0, t * (1.0 - s)), (0, 1, (1.0 - t) * s), (1, 1, t * s)] {
            if w <= 0.0 {
                continue;
            }
            let c = self.step(base, i0 + di - ci, j0 + dj - cj);
            if let Some(c) = c {
                sum += w * field[c] as f64;
                wsum += w;
            }
        }
        if wsum > 0.0 { (sum / wsum) as f32 } else { field[self.cell_of(p)] }
    }

    /// The cells and weights `sample` reads at a point, so that a field can be
    /// read there many times over without working them out again: up to four
    /// cells, the weights summing to one (a cell of weight 0 is a filler).
    pub fn stencil(&self, p: V3) -> ([u32; 4], [f32; 4]) {
        let (f, a, b) = Grid::face_angles(p);
        let n = self.n as f64;
        let fi = (a + FRAC_PI_4) / FRAC_PI_2 * n - 0.5;
        let fj = (b + FRAC_PI_4) / FRAC_PI_2 * n - 0.5;
        let (i0, j0) = (fi.floor(), fj.floor());
        let (t, s) = (fi - i0, fj - j0);
        let (i0, j0) = (i0 as i64, j0 as i64);
        let nn = self.n as i64;
        let ci = i0.clamp(0, nn - 1);
        let cj = j0.clamp(0, nn - 1);
        let base = self.cell(f, ci as usize, cj as usize);
        let mut cells = [base as u32; 4];
        let mut wts = [0.0f32; 4];
        let mut wsum = 0.0f64;
        for (k, (di, dj, w)) in [(0, 0, (1.0 - t) * (1.0 - s)), (1, 0, t * (1.0 - s)), (0, 1, (1.0 - t) * s), (1, 1, t * s)].into_iter().enumerate() {
            if w <= 0.0 {
                continue;
            }
            if let Some(c) = self.step(base, i0 + di - ci, j0 + dj - cj) {
                cells[k] = c as u32;
                wts[k] = w as f32;
                wsum += w;
            }
        }
        if wsum > 0.0 {
            for w in &mut wts {
                *w = (*w as f64 / wsum) as f32;
            }
        } else {
            cells[0] = self.cell_of(p) as u32;
            wts[0] = 1.0;
        }
        (cells, wts)
    }

    /// A field of this grid read onto another grid's cells.
    pub fn resample(&self, field: &[f32], to: &Grid) -> Vec<f32> {
        use rayon::prelude::*;
        (0..to.cells()).into_par_iter().map(|c| self.sample(field, to.centre(c))).collect()
    }
}
