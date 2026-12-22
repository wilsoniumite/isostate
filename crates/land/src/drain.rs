//! Where every drop goes on the fine net, and which ground it falls on.
//!
//! Water is let in from the sea, the lakes, the rim and the ends of the planet's fall
//! lines, and climbs from the lowest point it can reach to the next. Whatever lies lower
//! than the way out of it is a hollow and is filled to its lip: small wet flats, left by
//! the small hills. No point on a fall line of the planet is ever filled, because the way
//! down from it was kept open ([`crate::sheet`]).

use crate::given::*;
use crate::mesh::Mesh;
use crate::sheet::{NONE, Sheet};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub(crate) struct Drain {
    /// All points from the lowest outlet upward. A point comes after the one it runs to.
    pub order: Vec<u32>,
    pub down: Vec<u32>,
    /// Square metres that drain through a point, its own included. What comes in from
    /// beyond the sheet is not in it.
    pub m2: Vec<f64>,
    /// Is this point on a stream? A river always is.
    pub stream: Vec<bool>,
}

/// Heights are compared in ten-thousandths of a millimetre, as whole numbers.
fn level_of(m: f64) -> i64 { (m * 1.0e7).round() as i64 }

impl Drain {
    pub fn find(s: &Sheet, mesh: &Mesh) -> Drain {
        let n = s.at.len();
        let mut level = vec![0i64; n];
        let mut from = vec![NONE; n];
        let mut met = vec![false; n];
        let mut heap: BinaryHeap<Reverse<(i64, u32)>> = BinaryHeap::with_capacity(n / 4);
        for v in 0..n {
            if s.is_wet(v) || mesh.rim[v] || s.ends[v] {
                level[v] = level_of(s.surface(v));
                met[v] = true;
                heap.push(Reverse((level[v], v as u32)));
            }
        }
        let mut order = Vec::with_capacity(n);
        let mut rank = vec![NONE; n];
        while let Some(Reverse((l, v))) = heap.pop() {
            rank[v as usize] = order.len() as u32;
            order.push(v);
            for o in mesh.beside(s, v) {
                let u = o as usize;
                if met[u] { continue; }
                met[u] = true;
                level[u] = level_of(s.height[u]).max(l);
                from[u] = v;
                heap.push(Reverse((level[u], o)));
            }
        }

        // Down the planet's own line where there is one, else down the steepest side, else
        // out of the hollow the way the water came in.
        let mut down = vec![NONE; n];
        for v in 0..n {
            let planned = s.down[v];
            if planned != NONE && rank[planned as usize] < rank[v] && !(s.is_wet(v) && s.is_wet(planned as usize)) {
                down[v] = planned;
                continue;
            }
            if from[v] == NONE { continue; }
            let mut best = (from[v], 0.0f64);
            for o in mesh.beside(s, v as u32) {
                let u = o as usize;
                if rank[u] >= rank[v] || level[u] >= level[v] { continue; }
                let steep = (level[v] - level[u]) as f64 / s.at[v].far(s.at[u]).max(0.01);
                if steep > best.1 || (steep == best.1 && s.key[u] < s.key[best.0 as usize]) { best = (o, steep); }
            }
            down[v] = best.0;
        }

        let mut m2 = vec![0.0f64; n];
        for (t, c) in s.triangles.iter().enumerate() {
            for c in c { m2[*c as usize] += mesh.m2[t] / 3.0; }
        }
        for v in order.iter().rev() {
            let d = down[*v as usize];
            if d != NONE { m2[d as usize] += m2[*v as usize]; }
        }
        let stream = (0..n)
            .map(|v| down[v] != NONE && (s.runs(v) || (!s.is_wet(v) && m2[v] >= STREAM_M2.value)))
            .collect::<Vec<bool>>();
        Drain { order, down, m2, stream }
    }

    /// Does a stream run along the side from one point to the other? And is it a river?
    pub fn along(&self, s: &Sheet, a: u32, b: u32) -> Along {
        if s.down[a as usize] == b && s.runs(a as usize) { return Along::River(a); }
        if s.down[b as usize] == a && s.runs(b as usize) { return Along::River(b); }
        if self.stream[a as usize] && self.down[a as usize] == b { return Along::Stream(a); }
        if self.stream[b as usize] && self.down[b as usize] == a { return Along::Stream(b); }
        Along::Nothing
    }
}

/// The upper end of what runs along a side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Along { Nothing, Stream(u32), River(u32) }
