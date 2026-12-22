//! From a coarse net to a finer one and back.
//!
//! A fine point stands in one triangle of the coarse net. Each corner knows how the
//! value leans round it, so between the corners the ground bends and has no creases. What
//! is added on the fine net afterwards can be made to agree with the coarse one again:
//! the mean of all fine points round a coarse point is what the coarse point says.

use super::LOT;
use super::arrow::*;
use crate::Net;
use rayon::prelude::*;

pub(crate) struct Carry {
    /// The coarse point nearest to each fine one.
    pub near: Vec<u32>,
    corners: Vec<[u32; 3]>,
    shares: Vec<[f32; 3]>,
}

/// The triangle a place stands in, looked for round the point nearest to it, and how
/// much each corner counts.
pub(crate) fn corners(net: &Net, at: Arrow, near: usize) -> ([u32; 3], [f64; 3]) {
    let p = net.arrow(near);
    let d = sub(at, p);
    let ring = net.around(near);
    for i in 0..ring.len() {
        let (qa, qb) = (ring[i], ring[(i + 1) % ring.len()]);
        let (a, b) = (sub(net.arrow(qa as usize), p), sub(net.arrow(qb as usize), p));
        let (to_b, to_a) = (dot(p, cross(a, d)), dot(p, cross(d, b)));
        if to_b < 0.0 || to_a < 0.0 { continue; }
        let all = dot(p, cross(a, b));
        if all <= 0.0 { continue; }
        let (sa, sb) = (to_a / all, to_b / all);
        // Just beyond the far side of the triangle the place is taken to be on that side.
        let sp = (1.0 - sa - sb).max(0.0);
        let sum = sa + sb + sp;
        return ([near as u32, qa, qb], [sp / sum, sa / sum, sb / sum]);
    }
    ([near as u32; 3], [1.0, 0.0, 0.0])
}

impl Carry {
    pub fn between(coarse: &Net, fine: &Net) -> Carry {
        let found: Vec<([u32; 3], [f32; 3])> = (0..fine.len().div_ceil(LOT))
            .into_par_iter()
            .flat_map_iter(|lot| {
                let from = lot * LOT;
                let mut near = coarse.nearest_to(fine.arrow(from));
                (from..(from + LOT).min(fine.len())).map(move |i| {
                    let at = fine.arrow(i);
                    near = coarse.nearest_from(at, near);
                    let (c, s) = corners(coarse, at, near);
                    (c, [s[0] as f32, s[1] as f32, s[2] as f32])
                })
            })
            .collect();
        Carry {
            near: found.iter().map(|f| f.0[0]).collect(),
            corners: found.iter().map(|f| f.0).collect(),
            shares: found.iter().map(|f| f.1).collect(),
        }
    }

    /// Straight from corner to corner. For what has no lean worth keeping.
    pub fn plain(&self, values: &[f64]) -> Vec<f64> {
        self.corners
            .par_iter()
            .zip(&self.shares)
            .with_min_len(LOT)
            .map(|(c, s)| (0..3).map(|k| values[c[k] as usize] * s[k] as f64).sum())
            .collect()
    }

    /// Bent, with the lean at each corner kept, and never beyond what stands round it.
    pub fn blend(&self, coarse: &Net, fine: &Net, values: &[f64]) -> Vec<f64> {
        let leans = leans(coarse, values);
        (0..fine.len())
            .into_par_iter()
            .with_min_len(LOT)
            .map(|i| {
                let at = fine.arrow(i);
                let (mut sum, mut all) = (0.0, 0.0);
                for k in 0..3 {
                    let q = self.corners[i][k] as usize;
                    let s = self.shares[i][k] as f64;
                    let s = s * s * (3.0 - 2.0 * s);
                    let l = &leans[q];
                    sum += s * (values[q] + dot(l.up, sub(at, coarse.arrow(q)))).clamp(l.lo, l.hi);
                    all += s;
                }
                sum / all
            })
            .collect()
    }

    /// What the fine points round each coarse one come to, by area; `or` where a coarse
    /// point has no fine one.
    pub fn mean(&self, fine: &Net, values: &[f64], or: &[f64]) -> Vec<f64> {
        let mut sums = vec![(0.0f64, 0.0f64); or.len()];
        for (i, c) in self.near.iter().enumerate() {
            let a = fine.area_km2[i] as f64;
            let s = &mut sums[*c as usize];
            s.0 += a * values[i];
            s.1 += a;
        }
        sums.iter().zip(or).map(|(s, or)| if s.1 > 0.0 { s.0 / s.1 } else { *or }).collect()
    }

    /// Moves the fine values, smoothly, until their means are what the coarse net says.
    pub fn agree(&self, coarse: &Net, fine: &Net, values: &mut [f64], told: &[f64], rounds: usize) {
        for _ in 0..rounds {
            let have = self.mean(fine, values, told);
            let lack: Vec<f64> = told.iter().zip(&have).map(|(t, h)| t - h).collect();
            let more = self.blend(coarse, fine, &lack);
            values.par_iter_mut().zip(more).with_min_len(LOT).for_each(|(v, m)| *v += m);
        }
    }
}

/// How a value leans at a point: so much more for each radian in this direction; and the
/// least and most of it at the point and round it.
#[derive(Clone, Copy)]
pub(crate) struct Lean { pub up: Arrow, pub lo: f64, pub hi: f64 }

pub(crate) fn leans(net: &Net, values: &[f64]) -> Vec<Lean> {
    (0..net.len())
        .into_par_iter()
        .with_min_len(LOT)
        .map(|p| {
            let at = net.arrow(p);
            let (e, f) = ground(at);
            let (mut xx, mut xy, mut yy, mut xv, mut yv) = (0.0, 0.0, 0.0, 0.0, 0.0);
            let (mut lo, mut hi) = (values[p], values[p]);
            for q in net.around(p) {
                let d = sub(net.arrow(*q as usize), at);
                let v = values[*q as usize] - values[p];
                lo = lo.min(values[*q as usize]);
                hi = hi.max(values[*q as usize]);
                let (x, y) = (dot(d, e), dot(d, f));
                // The nearer ones know better.
                let w = 1.0 / dot(d, d).max(1e-18);
                xx += w * x * x;
                xy += w * x * y;
                yy += w * y * y;
                xv += w * x * v;
                yv += w * y * v;
            }
            let det = xx * yy - xy * xy;
            let up = if det > 1e-12 {
                add(times(e, (yy * xv - xy * yv) / det), times(f, (xx * yv - xy * xv) / det))
            } else {
                [0.0; 3]
            };
            Lean { up, lo, hi }
        })
        .collect()
}
