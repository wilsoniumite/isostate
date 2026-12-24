//! Flows as wide as their value: what goes in on the left, who makes it in the middle, what
//! comes out on the right.

use crate::hand::Does;
use crate::inside::Show;
use crate::look::{Look, rect, with_alpha};
use crate::marks::{gist, mix};
use crate::pen::Side;
use crate::spread::spread;
use crate::{Knot, Sankey, TextLook};
use draw::Rect;

/// Where a knot stands.
struct Standing { column: usize, y: f32, high: f32 }

impl<Act: Clone> Show<'_, Act> {
    /// The streams name their two ends by number, counted through all knots: first those on
    /// the left, then those in the middle, then those on the right.
    pub(crate) fn flows(&mut self, f: &Sankey<Act>, at: Rect, id: u64) {
        let z = self.z;
        let knots: Vec<&Knot<Act>> = f.left.iter().chain(&f.middle).chain(&f.right).collect();
        if knots.is_empty() || at.w < 60.0 * z || at.h < 20.0 * z {
            return;
        }
        let ends = [f.left.len(), f.left.len() + f.middle.len(), knots.len()];
        let column = |n: usize| if n < ends[0] { 0 } else if n < ends[1] { 1 } else { 2 };
        let streams: Vec<(usize, usize, f32, draw::Rgba)> = f
            .streams
            .iter()
            .filter(|s| s.0 < knots.len() && s.1 < knots.len() && s.0 != s.1 && s.2 > 0.0)
            .map(|s| (s.0, s.1, s.2 as f32, s.3))
            .collect();

        // A knot is as high as what passes through it, on its fuller side.
        let mut sides = vec![[0.0f32; 2]; knots.len()];
        for (a, b, v, _) in &streams {
            sides[*a][1] += v;
            sides[*b][0] += v;
        }
        let size: Vec<f32> = knots.iter().zip(&sides).map(|(k, s)| (k.value as f32).max(s[0]).max(s[1]).max(0.0)).collect();

        // One scale for all three columns, or a width would mean three different things. The
        // thinnest knot still gets the room of a line for its name, or ten small trades would
        // have ten names in the room of one.
        let members = |c: usize| (0..knots.len()).filter(move |n| column(*n) == c);
        let most = (0..3).map(|c| members(c).count()).max().unwrap_or(1).max(1);
        let gap = (4.0 * z).min(at.h * 0.2 / most as f32);
        let line = (TextLook::Small.line() * z).min((at.h - gap * (most - 1) as f32) / most as f32 * 0.8);
        let whole = |c: usize, scale: f32| members(c).map(|n| (size[n] * scale).max(line)).sum::<f32>() + gap * (members(c).count().max(1) - 1) as f32;
        let largest = (0..3).map(|c| members(c).map(|n| size[n]).sum::<f32>()).fold(0.0, f32::max);
        if largest <= 0.0 {
            return;
        }
        // The largest scale at which every column fits. The more a knot is held up to the height
        // of a line, the less is left for the others, so it is felt for.
        let (mut low, mut high) = (0.0f32, at.h / largest);
        for _ in 0..24 {
            let middle = (low + high) / 2.0;
            if (0..3).all(|c| whole(c, middle) <= at.h) { low = middle } else { high = middle }
        }
        let scale = low;

        // The names at the sides take what they need, and those in the middle have the rest.
        let bar = 9.0 * z;
        let long = |show: &mut Self, c: usize| members(c).map(|n| show.pen.wide(&knots[n].text, TextLook::Small)).fold(0.0, f32::max) + 8.0 * z;
        let sides_wide = [long(self, 0), long(self, 2)].map(|w| w.min(at.w * 0.3));
        let from = at.x + sides_wide[0];
        let to = at.x + at.w - sides_wide[1] - bar;
        // A little left of the middle, because its names stand to the right of it.
        let xs = [from, from + (to - from) * 0.4, to];
        let names = [sides_wide[0], xs[2] - xs[1] - bar - 4.0 * z, sides_wide[1]];
        let mut stand: Vec<Standing> = Vec::with_capacity(knots.len());
        for c in 0..3 {
            let mut y = at.y + (at.h - whole(c, scale)).max(0.0) / 2.0;
            for n in members(c) {
                let high = size[n] * scale;
                let room = high.max(line);
                stand.push(Standing { column: c, y: y + (room - high) / 2.0, high });
                y += room + gap;
            }
        }

        // Which knot does the pointer lie on? Its streams come forward.
        let marks: Vec<u64> = knots.iter().enumerate().map(|(n, k)| gist(mix(id, n as u64), &k.text)).collect();
        let places: Vec<(Rect, Rect)> = self.knot_places(&stand, xs, bar, names, at);
        let on = (0..knots.len()).find(|n| self.pointed_at(places[*n].0) || self.pointed_at(places[*n].1));

        // The streams leave and enter a knot in the order in which their other ends stand, so
        // that they cross as little as they can.
        let middle = |s: &Standing| s.y + s.high / 2.0;
        let mut starts = vec![0.0f32; streams.len()];
        let mut stops = vec![0.0f32; streams.len()];
        for n in 0..knots.len() {
            let mut out: Vec<usize> = (0..streams.len()).filter(|s| streams[*s].0 == n).collect();
            out.sort_by(|a, b| middle(&stand[streams[*a].1]).total_cmp(&middle(&stand[streams[*b].1])));
            let mut y = stand[n].y + (stand[n].high - sides[n][1] * scale) / 2.0;
            for s in out {
                starts[s] = y;
                y += streams[s].2 * scale;
            }
            let mut into: Vec<usize> = (0..streams.len()).filter(|s| streams[*s].1 == n).collect();
            into.sort_by(|a, b| middle(&stand[streams[*a].0]).total_cmp(&middle(&stand[streams[*b].0])));
            let mut y = stand[n].y + (stand[n].high - sides[n][0] * scale) / 2.0;
            for s in into {
                stops[s] = y;
                y += streams[s].2 * scale;
            }
        }
        for (s, (a, b, v, colour)) in streams.iter().enumerate() {
            let high = (v * scale).max(self.pen.hair());
            let near = on.is_none_or(|n| n == *a || n == *b);
            let ink = with_alpha(*colour, if on.is_none() { 0.42 } else if near { 0.72 } else { 0.14 });
            let (from, to) = (stand[*a].column, stand[*b].column);
            if from == to {
                // Between two in the same column, such as towns that trade with each other, it goes
                // out on the right and comes back in.
                let x = xs[from] + bar;
                let out = (26.0 * z + (stops[s] - starts[s]).abs() * 0.35).min(at.w * 0.2);
                let (y0, y1) = (starts[s] + high / 2.0, stops[s] + high / 2.0);
                let points = (0..=20).map(|i| bend([x, y0], [x + out, y0], [x + out, y1], [x, y1], i as f32 / 20.0)).collect();
                self.pen.line(points, high, ink);
            } else {
                let (x0, x1) = if from < to { (xs[from] + bar, xs[to]) } else { (xs[from], xs[to] + bar) };
                let edge = |down: f32| -> Vec<[f32; 2]> {
                    (0..=20)
                        .map(|i| {
                            let t = i as f32 / 20.0;
                            let glide = t * t * (3.0 - 2.0 * t);
                            [x0 + (x1 - x0) * t, starts[s] + (stops[s] - starts[s]) * glide + down]
                        })
                        .collect()
                };
                self.pen.band(edge(0.0), edge(high), ink);
            }
        }

        for (n, k) in knots.iter().enumerate() {
            let (block, name) = places[n];
            if let Some(act) = &k.act {
                self.press(marks[n], act);
            }
            let hot = on == Some(n);
            self.pen.fill(block, if hot && k.act.is_some() { Look::navy() } else { Look::brown() }, 1.5 * z);
            let side = if stand[n].column == 0 { Side::Right } else { Side::Left };
            if stand[n].column == 1 {
                // In the middle the name lies over the streams and needs paper of its own.
                let long = self.pen.wide(&k.text, TextLook::Small).min(name.w);
                self.pen.fill(rect(name.x - 3.0 * z, name.y, long + 6.0 * z, name.h), with_alpha(Look::cream(), 0.82), 3.0 * z);
            }
            let wrote = self.pen.label(&k.text, TextLook::Small, if hot { Look::navy() } else { Look::brown() }, name, side);
            self.reached(marks[n], wrote);
            let does = if k.act.is_some() { Does::Press } else { Does::Tells };
            self.zone(marks[n], crate::look::around(block, wrote), does, k.tip.as_ref());
        }
    }

    /// The block of each knot and the place of its name, the names moved apart where thin
    /// knots stand close.
    fn knot_places(&self, stand: &[Standing], xs: [f32; 3], bar: f32, names: [f32; 3], at: Rect) -> Vec<(Rect, Rect)> {
        let z = self.z;
        let line = TextLook::Small.line() * z;
        let mut out: Vec<(Rect, Rect)> = Vec::with_capacity(stand.len());
        for c in 0..3 {
            let wanted: Vec<f32> = stand.iter().filter(|s| s.column == c).map(|s| s.y + s.high / 2.0).collect();
            let ys = spread(&wanted, line, at.y + line / 2.0, at.y + at.h - line / 2.0);
            for (s, y) in stand.iter().filter(|s| s.column == c).zip(ys) {
                let block = rect(xs[c], s.y, bar, s.high.max(1.0));
                let x = match c {
                    0 => at.x,
                    _ => xs[c] + bar + 5.0 * z,
                };
                out.push((block, rect(x, y - line / 2.0, (names[c] - 6.0 * z).max(1.0), line)));
            }
        }
        out
    }
}

/// A point on the curve that is drawn from the first to the last of four points towards the
/// two between them.
pub(crate) fn bend(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2], t: f32) -> [f32; 2] {
    let u = 1.0 - t;
    std::array::from_fn(|i| u * u * u * a[i] + 3.0 * u * u * t * b[i] + 3.0 * u * t * t * c[i] + t * t * t * d[i])
}
