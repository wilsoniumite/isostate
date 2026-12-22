//! Finding room in a yard. The ground inside an outline, whatever its shape, is laid out in
//! small squares; whoever wants to stand there asks for an oblong of a size near a place and
//! gets the nearest that is free. So nothing in a works overlaps and nothing sticks out of
//! its wall, and no rule has to know what shape the yard is.

use super::put::*;
use base::*;
use land::Site;

/// Squares along the longer side of a yard.
const SQUARES: f64 = 96.0;

pub(super) struct Yard {
    /// Stands at the gate, `u` along the side the gate is in and `v` into the yard.
    pub frame: Frame,
    each: f64,
    wide: usize,
    deep: usize,
    from: [f64; 2],
    closed: Vec<bool>,
}

impl Yard {
    /// `edge_m` is kept free along the wall.
    pub fn of(site: &Site, edge_m: f64) -> Option<Yard> {
        let r = &site.edge.0;
        if r.len() < 3 { return None; }
        // An outline turns left, so its inside lies to the left of every side.
        let (a, c) = (0..r.len()).map(|i| (r[i], r[(i + 1) % r.len()])).min_by(|x, y| {
            let far = |s: &(Spot, Spot)| super::around::off_stretch(s.0, s.1, site.gate);
            far(x).total_cmp(&far(y))
        })?;
        let frame = Frame::new(site.gate, toward(a, c));
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for s in r {
            let p = frame.uv(*s);
            for k in 0..2 { (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k])); }
        }
        let each = ((hi[0] - lo[0]).max(hi[1] - lo[1]) / SQUARES).max(0.5);
        let count = |k: usize| (((hi[k] - lo[k]) / each).ceil() as usize).max(1);
        let (wide, deep) = (count(0), count(1));
        let mut closed = vec![false; wide * deep];
        let line = Line(r.iter().copied().chain([r[0]]).collect());
        let whole = |s: Spot| site.edge.holds(s) && line.nearest(s).is_none_or(|n| n.2 >= edge_m + each * 0.5);
        for j in 0..deep {
            for i in 0..wide {
                closed[j * wide + i] = !whole(frame.spot(lo[0] + (i as f64 + 0.5) * each, lo[1] + (j as f64 + 0.5) * each));
            }
        }
        Some(Yard { frame, each, wide, deep, from: lo, closed })
    }

    /// The box round the yard: where it begins and ends along its gate side, and into it.
    pub fn span(&self) -> Oblong {
        Oblong { u0: self.from[0], v0: self.from[1], u1: self.from[0] + self.wide as f64 * self.each, v1: self.from[1] + self.deep as f64 * self.each }
    }
    pub fn free_m2(&self) -> f64 { self.closed.iter().filter(|c| !**c).count() as f64 * self.each * self.each }

    /// Nobody may stand here.
    pub fn close(&mut self, o: Oblong) {
        let at = |x: f64, k: usize| (x - self.from[k]) / self.each;
        let (i0, i1) = (at(o.u0, 0).floor().max(0.0) as usize, (at(o.u1, 0).ceil().max(0.0) as usize).min(self.wide));
        let (j0, j1) = (at(o.v0, 1).floor().max(0.0) as usize, (at(o.v1, 1).ceil().max(0.0) as usize).min(self.deep));
        for j in j0..j1 {
            for i in i0..i1 { self.closed[j * self.wide + i] = true; }
        }
    }

    /// The free oblong of this size nearest to a place, with so much air round it. It is
    /// taken at once.
    pub fn take(&mut self, wide: f64, deep: f64, near: [f64; 2], air: f64) -> Option<Oblong> {
        let found = self.find(wide, deep, near, air)?;
        self.close(found);
        Some(found)
    }

    pub fn find(&self, wide: f64, deep: f64, near: [f64; 2], air: f64) -> Option<Oblong> {
        let need = |m: f64| (((m + 2.0 * air) / self.each).ceil() as usize).max(1);
        let (w, d) = (need(wide), need(deep));
        if w > self.wide || d > self.deep { return None; }
        // How many closed squares lie above and to the left of each corner.
        let row = self.wide + 1;
        let mut sum = vec![0u32; row * (self.deep + 1)];
        for j in 0..self.deep {
            for i in 0..self.wide {
                sum[(j + 1) * row + i + 1] = self.closed[j * self.wide + i] as u32 + sum[j * row + i + 1] + sum[(j + 1) * row + i] - sum[j * row + i];
            }
        }
        let mut best: Option<(f64, f64, f64)> = None;
        for j in 0..=self.deep - d {
            for i in 0..=self.wide - w {
                let shut = sum[(j + d) * row + i + w] + sum[j * row + i] - sum[j * row + i + w] - sum[(j + d) * row + i];
                if shut > 0 { continue; }
                let (u, v) = (self.from[0] + (i as f64 + w as f64 / 2.0) * self.each, self.from[1] + (j as f64 + d as f64 / 2.0) * self.each);
                let far = (u - near[0]).powi(2) + (v - near[1]).powi(2);
                if best.is_none_or(|b| far < b.0) { best = Some((far, u, v)); }
            }
        }
        best.map(|(_, u, v)| Oblong::about(u, v, wide, deep))
    }

    /// The same, either way round, whichever comes nearer. The second answer says that it was
    /// turned.
    pub fn take_either(&mut self, wide: f64, deep: f64, near: [f64; 2], air: f64) -> Option<(Oblong, bool)> {
        let far = |o: &Oblong| { let m = o.middle(); (m[0] - near[0]).powi(2) + (m[1] - near[1]).powi(2) };
        let (straight, turned) = (self.find(wide, deep, near, air), self.find(deep, wide, near, air));
        // Turning has to be worth something, or the sheds of a works would lie about like straws.
        let (found, is_turned) = match (straight, turned) {
            (Some(s), Some(t)) if far(&t) < far(&s) * 0.25 => (t, true),
            (Some(s), _) => (s, false),
            (None, Some(t)) => (t, true),
            (None, None) => return None,
        };
        self.close(found);
        Some((found, is_turned))
    }
}
