//! A drawer for finding what lies near a spot in one patch.

/// West, south, east, north.
pub(crate) type Box4 = [f64; 4];

pub(crate) struct Near { lo: [f64; 2], step: f64, wide: usize, tall: usize, boxes: Vec<Vec<u32>> }

impl Near {
    pub fn over(area: Box4, step_m: f64) -> Near {
        let along = |lo: f64, hi: f64| (((hi - lo).max(0.0) / step_m) as usize + 1).min(512);
        let (wide, tall) = (along(area[0], area[2]), along(area[1], area[3]));
        // An area too long for so many boxes gets wider ones.
        let step = step_m.max((area[2] - area[0]) / wide as f64).max((area[3] - area[1]) / tall as f64);
        Near { lo: [area[0], area[1]], step, wide, tall, boxes: vec![Vec::new(); wide * tall] }
    }
    fn cell(&self, p: [f64; 2]) -> (usize, usize) {
        let of = |v: f64, lo: f64, n: usize| (((v - lo) / self.step).max(0.0) as usize).min(n - 1);
        (of(p[0], self.lo[0], self.wide), of(p[1], self.lo[1], self.tall))
    }
    pub fn put(&mut self, around: Box4, what: u32) {
        let hi = [self.lo[0] + self.step * self.wide as f64, self.lo[1] + self.step * self.tall as f64];
        if around[2] < self.lo[0] || around[3] < self.lo[1] || around[0] > hi[0] || around[1] > hi[1] { return; }
        let ((x0, y0), (x1, y1)) = (self.cell([around[0], around[1]]), self.cell([around[2], around[3]]));
        for y in y0..=y1 { for x in x0..=x1 { self.boxes[y * self.wide + x].push(what); } }
    }
    /// Into every box of an area whose middle is wanted.
    pub fn put_where(&mut self, around: Box4, what: u32, wanted: impl Fn([f64; 2]) -> bool) {
        let ((x0, y0), (x1, y1)) = (self.cell([around[0], around[1]]), self.cell([around[2], around[3]]));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let b = y * self.wide + x;
                if self.boxes[b].last() == Some(&what) { continue; }
                let middle = [self.lo[0] + (x as f64 + 0.5) * self.step, self.lo[1] + (y as f64 + 0.5) * self.step];
                if wanted(middle) { self.boxes[b].push(what); }
            }
        }
    }
    pub fn at(&self, p: [f64; 2]) -> &[u32] {
        let (x, y) = self.cell(p);
        &self.boxes[y * self.wide + x]
    }
    /// Whatever may touch a box, each once and in order.
    pub fn meeting(&self, around: Box4) -> Vec<u32> {
        let ((x0, y0), (x1, y1)) = (self.cell([around[0], around[1]]), self.cell([around[2], around[3]]));
        if (x0, y0) == (x1, y1) { return self.boxes[y0 * self.wide + x0].clone(); }
        let mut out = Vec::new();
        for y in y0..=y1 { for x in x0..=x1 { out.extend_from_slice(&self.boxes[y * self.wide + x]); } }
        out.sort_unstable();
        out.dedup();
        out
    }
}

pub(crate) fn round(a: [f64; 2], b: [f64; 2], margin: f64) -> Box4 {
    [a[0].min(b[0]) - margin, a[1].min(b[1]) - margin, a[0].max(b[0]) + margin, a[1].max(b[1]) + margin]
}

pub(crate) fn meet(a: Box4, b: Box4) -> bool { a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3] }

/// The nearest spot of a stretch: how far off it is, and how far along, 0 to 1.
pub(crate) fn off_stretch(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> (f64, f64) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    (base::maths::hypot(p[0] - a[0] - dx * t, p[1] - a[1] - dy * t), t)
}
