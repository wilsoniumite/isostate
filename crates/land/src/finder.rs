//! Finding the triangle under a spot, and reading height, slope and rock from it.

use crate::shapes::turn;
use crate::{Finder, Strata, Terrain};
use base::geo::Bounds;
use base::*;

/// Size of a box, in centimetres: a little more than a side of the fine net.
pub(crate) const FINE_BOX_CM: i32 = 25_000;

impl Finder {
    /// The sheet of boxes over some points, nothing in them yet.
    pub(crate) fn frame(points: &[Spot], step_cm: i32) -> Finder {
        let b = Bounds::of(points);
        if points.is_empty() { return Finder::default(); }
        let step = step_cm.max(1);
        let along = |lo: i32, hi: i32| ((hi as i64 - lo as i64) / step as i64 + 1) as usize;
        Finder { lo: b.lo, wide: along(b.lo.x, b.hi.x), tall: along(b.lo.y, b.hi.y), step_cm: step, starts: Vec::new(), reach: 1 }
    }

    fn cell(&self, s: Spot) -> (i64, i64) {
        (
            (s.x as i64 - self.lo.x as i64).div_euclid(self.step_cm.max(1) as i64),
            (s.y as i64 - self.lo.y as i64).div_euclid(self.step_cm.max(1) as i64),
        )
    }

    /// The box a triangle is kept in: the one its middle lies in.
    pub(crate) fn box_of(&self, points: &[Spot], corners: &[u32; 3]) -> usize {
        let (x, y) = self.cell(middle(points, corners));
        y.clamp(0, self.tall as i64 - 1) as usize * self.wide + x.clamp(0, self.wide as i64 - 1) as usize
    }

    /// Notes where each box begins. The triangles must stand in the order of their boxes.
    pub(crate) fn build(points: &[Spot], triangles: &[[u32; 3]], step_cm: i32) -> Finder {
        let mut f = Finder::frame(points, step_cm);
        if triangles.is_empty() { return f; }
        let mut starts = vec![0u32; f.wide * f.tall + 1];
        let mut far = 0i64;
        for t in triangles {
            starts[f.box_of(points, t) + 1] += 1;
            let m = middle(points, t);
            for c in t {
                let p = points[*c as usize];
                far = far.max((p.x as i64 - m.x as i64).abs()).max((p.y as i64 - m.y as i64).abs());
            }
        }
        for i in 1..starts.len() { starts[i] += starts[i - 1]; }
        f.starts = starts;
        f.reach = far.div_euclid(f.step_cm as i64) + 1;
        f
    }

    /// Which triangle lies under a spot.
    pub(crate) fn find(&self, points: &[Spot], triangles: &[[u32; 3]], at: Spot) -> Option<usize> {
        if self.starts.is_empty() { return None; }
        let (cx, cy) = self.cell(at);
        let (wide, tall) = (self.wide as i64, self.tall as i64);
        if cx < -self.reach || cy < -self.reach || cx > wide + self.reach || cy > tall + self.reach { return None; }
        for ring in 0..=self.reach {
            for y in (cy - ring).max(0)..=(cy + ring).min(tall - 1) {
                let whole = (y - cy).abs() == ring;
                let mut x = cx - ring;
                while x <= cx + ring {
                    if x >= 0 && x < wide {
                        let b = (y * wide + x) as usize;
                        for t in self.starts[b] as usize..self.starts[b + 1] as usize {
                            if under(points, &triangles[t], at) { return Some(t); }
                        }
                    }
                    x += if whole { 1 } else { (2 * ring).max(1) };
                }
            }
        }
        None
    }

    /// The triangles that may touch a box: some that do not, and all that do.
    pub(crate) fn meeting(&self, b: &Bounds) -> Vec<usize> {
        let mut out = Vec::new();
        if self.starts.is_empty() || b.lo.x > b.hi.x || b.lo.y > b.hi.y { return out; }
        let ((x0, y0), (x1, y1)) = (self.cell(b.lo), self.cell(b.hi));
        let (wide, tall) = (self.wide as i64, self.tall as i64);
        let (x0, x1) = ((x0 - self.reach).max(0), (x1 + self.reach).min(wide - 1));
        if x0 > x1 { return out; }
        for y in (y0 - self.reach).max(0)..=(y1 + self.reach).min(tall - 1) {
            // Boxes side by side stand side by side in the list too.
            let (first, last) = ((y * wide + x0) as usize, (y * wide + x1) as usize);
            out.extend(self.starts[first] as usize..self.starts[last + 1] as usize);
        }
        out
    }
}

pub(crate) fn middle(points: &[Spot], corners: &[u32; 3]) -> Spot {
    let [a, b, c] = corners.map(|c| points[c as usize]);
    Spot::new(
        (a.x as i64 + b.x as i64 + c.x as i64).div_euclid(3) as i32,
        (a.y as i64 + b.y as i64 + c.y as i64).div_euclid(3) as i32,
    )
}

fn under(points: &[Spot], corners: &[u32; 3], at: Spot) -> bool {
    let [a, b, c] = corners.map(|c| points[c as usize]);
    turn(a, b, at) >= 0 && turn(b, c, at) >= 0 && turn(c, a, at) >= 0
}

/// How much each corner of a triangle counts at a spot. The three add up to 1.
pub(crate) fn weights(points: &[Spot], corners: &[u32; 3], at: Spot) -> [f64; 3] {
    let [a, b, c] = corners.map(|c| points[c as usize]);
    let all = turn(a, b, c) as f64;
    if all == 0.0 { return [1.0, 0.0, 0.0]; }
    let wa = turn(b, c, at) as f64 / all;
    let wb = turn(c, a, at) as f64 / all;
    [wa, wb, 1.0 - wa - wb]
}

/// How a triangle leans: rise in metres for each metre east and north.
pub(crate) fn lean(points: &[Spot], corners: &[u32; 3], height: [f64; 3]) -> [f64; 2] {
    let [(ax, ay), (bx, by), (cx, cy)] = corners.map(|c| points[c as usize].m());
    let det = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay);
    if det == 0.0 { return [0.0, 0.0]; }
    let (hb, hc) = (height[1] - height[0], height[2] - height[0]);
    [(hb * (cy - ay) - hc * (by - ay)) / det, (hc * (bx - ax) - hb * (cx - ax)) / det]
}

impl Terrain {
    /// Stands for the tract of a triangle beyond the region.
    pub const NOWHERE: TractId = TractId(u32::MAX);

    /// Builds the finders again after reading.
    pub(crate) fn wake(&mut self) {
        self.put_in_order();
        self.finder = Finder::build(&self.points, &self.triangles, FINE_BOX_CM);
        self.strata.wake();
    }

    /// A land cut from a planet has its triangles in the order of the finder's boxes. One that
    /// was laid out by hand may not, and would be read wrongly without a word.
    fn put_in_order(&mut self) {
        let f = Finder::frame(&self.points, FINE_BOX_CM);
        let boxes: Vec<usize> = self.triangles.iter().map(|t| f.box_of(&self.points, t)).collect();
        if boxes.is_sorted() { return; }
        let mut order: Vec<usize> = (0..boxes.len()).collect();
        order.sort_by_key(|n| boxes[*n]);
        self.triangles = order.iter().map(|n| self.triangles[*n]).collect();
        if self.tract.len() == order.len() { self.tract = order.iter().map(|n| self.tract[*n]).collect(); }
    }

    /// The triangle under a spot, as a place in `triangles`.
    pub fn triangle_at(&self, at: Spot) -> Option<usize> { self.finder.find(&self.points, &self.triangles, at) }

    /// The triangles that may touch a box, as places in `triangles`. Some of them do not; none
    /// that does is missing.
    pub fn triangles_in(&self, around: &Bounds) -> Vec<usize> { self.finder.meeting(around) }

    /// How much each corner of a triangle counts at a spot in it. The three add up to 1.
    pub fn weights(&self, triangle: usize, at: Spot) -> [f64; 3] { weights(&self.points, &self.triangles[triangle], at) }

    pub(crate) fn heights(&self, triangle: usize) -> [f64; 3] {
        self.triangles[triangle].map(|c| self.height_m[c as usize] as f64)
    }
    /// Height as the planet left it.
    pub fn height_at(&self, at: Spot) -> Option<f64> {
        Some(self.height_on(self.triangle_at(at)?, at))
    }
    /// The same on a triangle that has been found already.
    pub(crate) fn height_on(&self, triangle: usize, at: Spot) -> f64 {
        let (w, h) = (self.weights(triangle, at), self.heights(triangle));
        w[0] * h[0] + w[1] * h[1] + w[2] * h[2]
    }
    /// Metres up for each metre east and north, on one triangle.
    pub fn leans(&self, triangle: usize) -> [f64; 2] {
        lean(&self.points, &self.triangles[triangle], self.heights(triangle))
    }
}

impl Strata {
    pub(crate) fn wake(&mut self) { self.finder = Finder::build(&self.points, &self.triangles, self.box_cm()); }

    /// Boxes about as wide as a side of this net.
    pub(crate) fn box_cm(&self) -> i32 { side_cm(&self.points, &self.triangles) }
}

/// The mean side of the triangles of a net, in centimetres.
pub(crate) fn side_cm(points: &[Spot], triangles: &[[u32; 3]]) -> i32 {
    if triangles.is_empty() { return 1; }
    let sum: f64 = triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|c| points[c as usize]);
            a.far(b) + b.far(c) + c.far(a)
        })
        .sum();
    (sum / (triangles.len() as f64 * 3.0) * geo::CM_IN_M).clamp(1.0, 1.0e9) as i32
}
