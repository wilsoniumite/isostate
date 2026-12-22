//! Outlines traced on the net and made smooth, without a gap or an overlap anywhere.
//!
//! A border runs along the sides of triangles and turns at their corners. Where only two
//! pieces meet at a corner it is cut short: the border leaves the side before the corner
//! and comes back to the next one after it, by a small curve. Both pieces take the same
//! curve, because it is worked out from the corner and its two sides alone.
//!
//! **Why borders cannot cross.** Draw the net and give every spot on it a weight for each
//! corner of its triangle, 1 at the corner and 0 on the side across. The curve at a corner
//! is kept where that corner weighs more than a half. No spot has two such corners, and
//! between the curves the borders still run on the sides themselves. So no curve can touch
//! another, however crooked the net.
//!
//! Where three pieces meet the corner stays, except on a river: the river goes on in its
//! curve and the third border comes to meet it.

use crate::mesh::Mesh;
use crate::pieces::Pieces;
use crate::sheet::{NONE, Sheet};
use crate::shapes::halfway;
use base::*;
use rayon::prelude::*;

/// Stretches longer than this get a corner in their middle, so that a tract can be cut
/// near any spot of its border.
const LONGEST_M: f64 = 60.0;

pub(crate) struct Borders<'a> {
    s: &'a Sheet,
    mesh: &'a Mesh,
    /// The two points between which the border goes smoothly through each point.
    through: Vec<[u32; 2]>,
}

/// How a border goes through a corner.
struct Corner {
    ends: [u32; 2],
    toward: [Spot; 2],
    middle: Spot,
    /// Above nought when the second end lies to the left of the first, seen from the
    /// corner. Nought when the border runs straight on.
    turn: i64,
}

fn cross(a: (i64, i64), b: (i64, i64)) -> i64 { a.0 * b.1 - a.1 * b.0 }

impl<'a> Borders<'a> {
    /// `river` gives, for a point on a river, the points before and after it.
    pub fn find(s: &'a Sheet, mesh: &'a Mesh, pieces: &Pieces, river: &(dyn Fn(u32) -> Option<[u32; 2]> + Sync)) -> Borders<'a> {
        let mut sides: Vec<(u32, u32)> = (0..s.triangles.len())
            .into_par_iter()
            .flat_map_iter(|t| {
                let (c, across, mine) = (s.triangles[t], mesh.across[t], pieces.of[t]);
                (0..3usize).flat_map(move |k| {
                    let other = if across[k] == NONE { NONE } else { pieces.of[across[k] as usize] };
                    let (a, b) = (c[k], c[(k + 1) % 3]);
                    let border = mine != NONE && other != mine;
                    border.then_some([(a, b), (b, a)]).into_iter().flatten()
                })
            })
            .collect();
        sides.par_sort_unstable();
        sides.dedup();
        let mut through = vec![[NONE; 2]; s.at.len()];
        let mut i = 0;
        while i < sides.len() {
            let v = sides[i].0;
            let n = sides[i..].iter().take_while(|e| e.0 == v).count();
            let to = &sides[i..i + n];
            i += n;
            let has = |o: u32| to.iter().any(|e| e.1 == o);
            through[v as usize] = match river(v) {
                Some([up, down]) if has(up) && has(down) => [up, down],
                _ if n == 2 => [to[0].1, to[1].1],
                _ => continue,
            };
        }
        Borders { s, mesh, through }
    }

    fn away(&self, v: u32, o: u32) -> (i64, i64) {
        let (a, b) = (self.s.at[v as usize], self.s.at[o as usize]);
        (b.x as i64 - a.x as i64, b.y as i64 - a.y as i64)
    }

    fn corner(&self, v: u32) -> Option<Corner> {
        let [a, b] = self.through[v as usize];
        if a == NONE { return None; }
        let (u, w) = (self.away(v, a), self.away(v, b));
        let turn = cross(u, w);
        // The straight cut from one side to the other passes every side in between. Where
        // it would pass one of them beyond its middle, the cut is made shorter.
        let mut most = 1.0f64;
        if turn != 0 {
            let way = turn.signum();
            for o in self.mesh.beside(self.s, v) {
                if o == a || o == b { continue; }
                let x = self.away(v, o);
                let (l, r) = (cross(u, x) * way, cross(x, w) * way);
                if l > 0 && r > 0 { most = most.max((turn * way) as f64 / (l + r) as f64); }
            }
        }
        let r = (0.49 / most).min(0.45);
        let c = self.s.at[v as usize];
        let part = |d: (i64, i64), by: f64| Spot::new(c.x + (d.0 as f64 * by).round() as i32, c.y + (d.1 as f64 * by).round() as i32);
        Some(Corner {
            ends: [a, b],
            toward: [part(u, r), part(w, r)],
            // The middle of the curve that leaves one side and comes in on the other.
            middle: part((u.0 + w.0, u.1 + w.1), r / 4.0),
            turn,
        })
    }

    /// Does a point lie in the narrow angle of a corner, on the inside of the curve?
    fn within(&self, v: u32, c: &Corner, o: u32) -> bool {
        if c.turn == 0 { return true; }
        let way = c.turn.signum();
        let (u, w, x) = (self.away(v, c.ends[0]), self.away(v, c.ends[1]), self.away(v, o));
        cross(u, x) * way > 0 && cross(x, w) * way > 0
    }

    /// The border from the side a-v round v to the side v-b.
    fn round(&self, out: &mut Vec<Spot>, a: u32, v: u32, b: u32) {
        let at = self.s.at[v as usize];
        let Some(c) = self.corner(v) else { return push(out, at) };
        let end = |o: u32| c.ends.iter().position(|e| *e == o);
        match (end(a), end(b)) {
            (Some(i), Some(j)) => {
                push(out, c.toward[i]);
                push(out, c.middle);
                push(out, c.toward[j]);
            }
            // A third border comes to the curve from inside, or past the corner from outside.
            (Some(i), None) => {
                push(out, c.toward[i]);
                push(out, c.middle);
                if !self.within(v, &c, b) { push(out, at); }
            }
            (None, Some(j)) => {
                if !self.within(v, &c, a) { push(out, at); }
                push(out, c.middle);
                push(out, c.toward[j]);
            }
            (None, None) => push(out, if self.within(v, &c, a) { c.middle } else { at }),
        }
    }

    /// An outline from the points it goes round.
    pub fn ring(&self, points: &[u32]) -> Ring {
        let n = points.len();
        let mut out = Vec::with_capacity(n * 4);
        for i in 0..n { self.round(&mut out, points[(i + n - 1) % n], points[i], points[(i + 1) % n]); }
        while out.len() > 1 && out.first() == out.last() { out.pop(); }
        if let Some(first) = out.first().copied() {
            out.push(first);
            out = shorter(&out);
            out.pop();
        }
        Ring(out)
    }

    /// A river from the points it goes through, on the very same corners as the outlines
    /// on its banks.
    pub fn line(&self, points: &[u32]) -> Line {
        let n = points.len();
        let mut out = Vec::with_capacity(n * 4);
        for i in 0..n {
            let v = points[i];
            if i > 0 && i + 1 < n { self.round(&mut out, points[i - 1], v, points[i + 1]); continue; }
            // At its ends it begins or ends on the curve of the river it meets.
            let at = self.s.at[v as usize];
            let Some(c) = self.corner(v) else { push(&mut out, at); continue };
            let next = if i == 0 { points[usize::min(1, n - 1)] } else { points[i - 1] };
            let mut few = vec![c.middle];
            match c.ends.iter().position(|e| *e == next) {
                Some(j) => few.push(c.toward[j]),
                None if !self.within(v, &c, next) => few.push(at),
                None => {}
            }
            if i > 0 { few.reverse(); }
            for f in few { push(&mut out, f); }
        }
        Line(shorter(&out))
    }
}

fn push(out: &mut Vec<Spot>, s: Spot) { if out.last() != Some(&s) { out.push(s); } }

/// Long stretches halved until none is too long. Halving comes out the same from both
/// ends, so neighbours that walk a border in opposite ways get the same corners.
fn shorter(line: &[Spot]) -> Vec<Spot> {
    fn halve(out: &mut Vec<Spot>, a: Spot, b: Spot) {
        if a.far(b) > LONGEST_M {
            let m = halfway(a, b);
            halve(out, a, m);
            halve(out, m, b);
        } else {
            push(out, b);
        }
    }
    let mut out = Vec::with_capacity(line.len() * 2);
    if let Some(first) = line.first() { out.push(*first); }
    for w in line.windows(2) { halve(&mut out, w[0], w[1]); }
    out
}

/// The outlines round a set of triangles, each as the points it goes round, turning left.
/// The first is the one round the outside.
pub(crate) fn loops(s: &Sheet, mesh: &Mesh, list: &[u32], same: impl Fn(u32) -> bool) -> Vec<Vec<u32>> {
    let mut sides: Vec<(u32, u32)> = Vec::new();
    for t in list {
        let c = s.triangles[*t as usize];
        for k in 0..3 {
            let o = mesh.across[*t as usize][k];
            if o == NONE || !same(o) { sides.push((c[k], c[(k + 1) % 3])); }
        }
    }
    sides.sort_unstable();
    let mut used = vec![false; sides.len()];
    let mut out: Vec<Vec<u32>> = Vec::new();
    for first in 0..sides.len() {
        if used[first] { continue; }
        used[first] = true;
        let (begin, mut at) = sides[first];
        let mut points = vec![begin];
        while at != begin {
            points.push(at);
            let from = sides.partition_point(|e| e.0 < at);
            let Some(next) = (from..sides.len()).take_while(|i| sides[*i].0 == at).find(|i| !used[*i]) else { break };
            used[next] = true;
            at = sides[next].1;
        }
        out.push(points);
    }
    let twice = |l: &[u32]| Ring(l.iter().map(|v| s.at[*v as usize]).collect()).twice_area();
    out.sort_by_cached_key(|l| (std::cmp::Reverse(twice(l)), l[0]));
    out
}
