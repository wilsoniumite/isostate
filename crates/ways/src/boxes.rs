//! Finding nodes and links by place. The boxes are a drawer to look things up in and
//! nothing more; no rule can tell where they lie.

use base::geo::Bounds;
use base::*;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub(crate) struct Boxes<T> {
    step_cm: i64,
    /// By row, then by column.
    boxes: BTreeMap<(i32, i32), Vec<T>>,
    /// The first and last row and column with anything in them.
    lo: (i32, i32),
    hi: (i32, i32),
}

impl<T: Copy + Ord> Boxes<T> {
    pub fn new(step_m: f64) -> Self {
        Self { step_cm: ((step_m * geo::CM_IN_M) as i64).max(1), boxes: BTreeMap::new(), lo: (i32::MAX, i32::MAX), hi: (i32::MIN, i32::MIN) }
    }

    fn cell(&self, s: Spot) -> (i32, i32) {
        ((s.y as i64).div_euclid(self.step_cm) as i32, (s.x as i64).div_euclid(self.step_cm) as i32)
    }

    fn put_in(&mut self, at: (i32, i32), what: T) {
        let list = self.boxes.entry(at).or_default();
        if list.last() != Some(&what) { list.push(what); }
        self.lo = (self.lo.0.min(at.0), self.lo.1.min(at.1));
        self.hi = (self.hi.0.max(at.0), self.hi.1.max(at.1));
    }

    pub fn put(&mut self, s: Spot, what: T) {
        self.put_in(self.cell(s), what);
    }

    /// Into every box that a line passes.
    pub fn put_line(&mut self, line: &[Spot], what: T) {
        for w in line.windows(2) {
            // A long straight stretch is taken in pieces no longer than a box.
            let n = (w[0].far(w[1]) * geo::CM_IN_M / self.step_cm as f64).ceil().max(1.0) as i32;
            for i in 0..n {
                let a = self.cell(w[0].toward(w[1], i as f64 / n as f64));
                let b = self.cell(w[0].toward(w[1], (i + 1) as f64 / n as f64));
                for y in a.0.min(b.0)..=a.0.max(b.0) {
                    for x in a.1.min(b.1)..=a.1.max(b.1) { self.put_in((y, x), what); }
                }
            }
        }
    }

    /// Whatever may lie in these bounds, each once, in order. A little too much, never too
    /// little.
    pub fn meeting(&self, around: &Bounds) -> Vec<T> {
        if self.boxes.is_empty() || around.lo.x > around.hi.x { return Vec::new(); }
        let (lo, hi) = (self.cell(around.lo), self.cell(around.hi));
        let mut out = Vec::new();
        for y in lo.0.max(self.lo.0)..=hi.0.min(self.hi.0) {
            for (_, list) in self.boxes.range((y, lo.1.max(self.lo.1))..=(y, hi.1.max(self.lo.1))) { out.extend_from_slice(list); }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The nearest thing by a measure in metres, no farther than `most_m`. `far` gives None
    /// for what does not count.
    pub fn nearest(&self, s: Spot, most_m: f64, mut far: impl FnMut(T) -> Option<f64>) -> Option<(T, f64)> {
        if self.boxes.is_empty() { return None; }
        let c = self.cell(s);
        let step_m = self.step_cm as f64 / geo::CM_IN_M;
        let away = |a: i32, lo: i32, hi: i32| (a as i64 - lo as i64).abs().max((a as i64 - hi as i64).abs());
        let last = away(c.0, self.lo.0, self.hi.0).max(away(c.1, self.lo.1, self.hi.1));
        let last = last.min(((most_m / step_m).ceil() as i64).saturating_add(1)) as i32;
        let mut best: Option<(T, f64)> = None;
        for ring in 0..=last {
            if best.is_some_and(|b| b.1 <= (ring - 1) as f64 * step_m) { break; }
            for y in (c.0 - ring).max(self.lo.0)..=(c.0 + ring).min(self.hi.0) {
                let whole = (y - c.0).abs() == ring;
                let mut x = c.1 - ring;
                while x <= c.1 + ring {
                    if let Some(list) = self.boxes.get(&(y, x)) {
                        for t in list {
                            let Some(d) = far(*t) else { continue };
                            if d <= most_m && best.is_none_or(|b| d < b.1 || (d == b.1 && *t < b.0)) { best = Some((*t, d)); }
                        }
                    }
                    // Inside the ring everything has been looked at already.
                    x += if whole { 1 } else { (2 * ring).max(1) };
                }
            }
        }
        best
    }
}
