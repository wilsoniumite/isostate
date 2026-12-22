//! Who lies next to whom on the fine net. Wanted only while the land is cut.

use crate::finder::{lean, middle};
use crate::shapes::turn;
use crate::sheet::{NONE, Sheet};
use base::*;
use rayon::prelude::*;

pub(crate) struct Mesh {
    /// Where the triangles round each point begin in `fans`.
    starts: Vec<u32>,
    fans: Vec<u32>,
    /// The triangle across each side of a triangle: side 0 runs from corner 0 to 1.
    pub across: Vec<[u32; 3]>,
    pub m2: Vec<f64>,
    pub middle: Vec<Spot>,
    /// Rise over run of each triangle, and evened out over its neighbours.
    pub slope: Vec<f32>,
    pub broad_slope: Vec<f32>,
    /// Points at the rim of the whole sheet.
    pub rim: Vec<bool>,
}

impl Mesh {
    pub fn of(s: &Sheet) -> Mesh {
        let n = s.at.len();
        let mut starts = vec![0u32; n + 1];
        for t in &s.triangles { for c in t { starts[*c as usize + 1] += 1; } }
        for i in 0..n { starts[i + 1] += starts[i]; }
        let mut next = starts.clone();
        let mut fans = vec![0u32; starts[n] as usize];
        for (i, t) in s.triangles.iter().enumerate() {
            for c in t {
                let at = &mut next[*c as usize];
                fans[*at as usize] = i as u32;
                *at += 1;
            }
        }
        drop(next);
        let round = |v: u32| &fans[starts[v as usize] as usize..starts[v as usize + 1] as usize];
        let across: Vec<[u32; 3]> = s.triangles.par_iter().map(|t| {
            [0usize, 1, 2].map(|k| {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                // The neighbour runs the same side the other way.
                round(b).iter().copied()
                    .find(|o| { let c = &s.triangles[*o as usize]; (0..3).any(|j| c[j] == b && c[(j + 1) % 3] == a) })
                    .unwrap_or(NONE)
            })
        }).collect();
        let mut rim = vec![false; n];
        for (t, o) in s.triangles.iter().zip(&across) {
            for k in 0..3 {
                if o[k] == NONE {
                    rim[t[k] as usize] = true;
                    rim[t[(k + 1) % 3] as usize] = true;
                }
            }
        }
        let m2: Vec<f64> = s.triangles.par_iter().map(|t| {
            let [a, b, c] = t.map(|c| s.at[c as usize]);
            // Twice the area in cm2.
            turn(a, b, c) as f64 / 20_000.0
        }).collect();
        let mid: Vec<Spot> = s.triangles.par_iter().map(|t| middle(&s.at, t)).collect();
        let slope: Vec<f32> = s.triangles.par_iter().map(|t| {
            let [x, y] = lean(&s.at, t, t.map(|c| s.height[c as usize]));
            maths::hypot(x, y) as f32
        }).collect();
        let at_point: Vec<f32> = (0..n).into_par_iter().map(|v| {
            let (mut sum, mut all) = (0.0, 0.0);
            for t in &fans[starts[v] as usize..starts[v + 1] as usize] {
                sum += slope[*t as usize] as f64 * m2[*t as usize];
                all += m2[*t as usize];
            }
            if all > 0.0 { (sum / all) as f32 } else { 0.0 }
        }).collect();
        let broad_slope: Vec<f32> = s.triangles.par_iter()
            .map(|t| (at_point[t[0] as usize] + at_point[t[1] as usize] + at_point[t[2] as usize]) / 3.0)
            .collect();
        Mesh { starts, fans, across, m2, middle: mid, slope, broad_slope, rim }
    }

    /// The triangles round a point.
    pub fn round(&self, v: u32) -> &[u32] {
        &self.fans[self.starts[v as usize] as usize..self.starts[v as usize + 1] as usize]
    }

    /// The points next to a point, most of them twice.
    pub fn beside<'a>(&'a self, s: &'a Sheet, v: u32) -> impl Iterator<Item = u32> + 'a {
        self.round(v).iter().flat_map(move |t| s.triangles[*t as usize].into_iter().filter(move |c| *c != v))
    }
}
