//! The flat sheet over the picture, turned into marks for the card: each a shape with four
//! corners, in the order in which they were put down.

use crate::card::Card;
use crate::hand;
use crate::letters::{Letters, PAINTED};
use crate::sheet::{ICON, Rect, Rgba, Shape, Sheet};
use bytemuck::{Pod, Zeroable};
use std::f32::consts::TAU;

/// The same rows as `MarkIn` in `shaders/sheet.wgsl`. Everything is in dots of the window.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub(crate) struct Mark { ab: [f32; 4], cd: [f32; 4], clip: [f32; 4], fill: Rgba, edge: Rgba, shape: [f32; 4], more: [f32; 4] }

const BOX: f32 = 0.0;
const DISC: f32 = 1.0;
const LETTER: f32 = 2.0;
const LINE: f32 = 3.0;
const BAND: f32 = 4.0;
const PICTURE: f32 = 5.0;

/// Letters of our own hand are kept under numbers that no letter of `ui` can have.
const OWN: u64 = 1 << 48;

pub(crate) struct Marks<'a> {
    pub all: Vec<Mark>,
    card: &'a Card,
    letters: &'a mut Letters,
    pictures: &'a mut Letters,
    /// Dots to a point.
    scale: f32,
    clips: Vec<[f32; 4]>,
}

impl<'a> Marks<'a> {
    pub fn new(card: &'a Card, letters: &'a mut Letters, pictures: &'a mut Letters, scale: f32, dots: [f32; 2]) -> Marks<'a> {
        Marks { all: Vec::new(), card, letters, pictures, scale: if scale > 0.0 { scale } else { 1.0 }, clips: vec![[0.0, 0.0, dots[0], dots[1]]] }
    }

    fn clip(&self) -> [f32; 4] { self.clips.last().copied().unwrap_or([0.0, 0.0, f32::MAX, f32::MAX]) }

    /// A mark that covers an upright box, unless it lies wholly outside of what may be seen.
    fn upright(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, mark: Mark) {
        let c = self.clip();
        if x1 <= c[0] || y1 <= c[1] || x0 >= c[2] || y0 >= c[3] { return; }
        self.all.push(Mark { ab: [x0, y0, x1, y0], cd: [x1, y1, x0, y1], clip: c, ..mark });
    }

    pub fn sheet(&mut self, sheet: &Sheet) { for s in &sheet.shapes { self.shape(s); } }

    fn shape(&mut self, shape: &Shape) {
        let k = self.scale;
        match shape {
            Shape::Box { at, fill, round, edge, shadow } => self.boxed(*at, *fill, *round, *edge, *shadow),
            Shape::Line { points, wide, colour, dash } => {
                let points: Vec<[f32; 2]> = points.iter().map(|p| [p[0] * k, p[1] * k]).collect();
                self.line(&points, wide * k, *colour, dash * k);
            }
            Shape::Band { upper, lower, fill } => {
                let clip = self.clip();
                for n in 1..upper.len().min(lower.len()) {
                    let [a, b, c, d] = [upper[n - 1], upper[n], lower[n], lower[n - 1]].map(|p| [p[0] * k, p[1] * k]);
                    self.all.push(Mark { ab: [a[0], a[1], b[0], b[1]], cd: [c[0], c[1], d[0], d[1]], clip, fill: *fill, shape: [BAND, 0.0, 0.0, 0.0], ..Default::default() });
                }
            }
            Shape::Disc { at, across, fill, edge, from, to } => {
                let (x, y, r) = (at[0] * k, at[1] * k, across * k * 0.5);
                let (wide, ink) = edge.unwrap_or((0.0, [0.0; 4]));
                // From and to are shares of the whole round, from the top and with the clock.
                let (from, to) = (from * TAU, to * TAU);
                self.upright(x - r - 1.0, y - r - 1.0, x + r + 1.0, y + r + 1.0, Mark {
                    fill: *fill, edge: ink, shape: [DISC, r, wide * k, 0.0], more: [x, y, from, to], ..Default::default()
                });
            }
            Shape::Letter { id, at, colour } => self.letter(*id as u64, [(at[0] * k).round(), (at[1] * k).round()], *colour),
            Shape::Icon { id, at, tint } => {
                match self.letters.find(self.card, (ICON | *id) as u64) {
                    Some(f) => {
                        let mark = Mark { fill: *tint, shape: [LETTER, 0.0, 0.0, 0.0], more: [f.at[0], f.at[1], f.at[0] + f.size[0], f.at[1] + f.size[1]], ..Default::default() };
                        self.upright(at.x * k, at.y * k, (at.x + at.w) * k, (at.y + at.h) * k, mark);
                    }
                    // Nobody has handed over this picture: a quiet square keeps its place.
                    None => self.boxed(*at, [tint[0], tint[1], tint[2], tint[3] * 0.35], at.w * 0.22, None, 0.0),
                }
            }
            Shape::Picture { id, at, round } => {
                let (wide, high) = (at.w * k, at.h * k);
                let Some(f) = self.pictures.find(self.card, *id as u64).filter(|_| wide > 0.0 && high > 0.0) else { return };
                // Of a picture in another shape than its box the middle is shown.
                let by = (f.size[0] / wide).min(f.size[1] / high);
                let part = [wide * by, high * by];
                let from = [f.at[0] + (f.size[0] - part[0]) * 0.5, f.at[1] + (f.size[1] - part[1]) * 0.5];
                // Half a dot stays off the rim, beyond which the next picture lies.
                let mark = Mark {
                    fill: [1.0; 4],
                    edge: [wide * 0.5, high * 0.5, 0.0, 0.0],
                    shape: [PICTURE, (round * k).min(wide * 0.5).min(high * 0.5), 0.0, 0.0],
                    more: [from[0] + 0.5, from[1] + 0.5, from[0] + part[0] - 0.5, from[1] + part[1] - 0.5],
                    ..Default::default()
                };
                self.upright(at.x * k, at.y * k, at.x * k + wide, at.y * k + high, mark);
            }
            Shape::Painted { id, at, solid } => {
                if let Some(f) = self.pictures.find(self.card, PAINTED | *id as u64) {
                    let [wide, high] = f.size;
                    let [x, y] = at.map(|v| (v * k).round());
                    let mark = Mark { fill: [1.0, 1.0, 1.0, *solid], edge: [wide * 0.5, high * 0.5, 0.0, 0.0], shape: [PICTURE, 0.0, 0.0, 0.0], more: [f.at[0], f.at[1], f.at[0] + wide, f.at[1] + high], ..Default::default() };
                    self.upright(x, y, x + wide, y + high, mark);
                }
            }
            Shape::Clip(r) => {
                let c = self.clip();
                self.clips.push([c[0].max(r.x * k), c[1].max(r.y * k), c[2].min((r.x + r.w) * k), c[3].min((r.y + r.h) * k)]);
            }
            Shape::Unclip => { if self.clips.len() > 1 { self.clips.pop(); } }
        }
    }

    pub fn boxed(&mut self, at: Rect, fill: Rgba, round: f32, edge: Option<(f32, Rgba)>, shadow: f32) {
        let k = self.scale;
        let (x0, y0, x1, y1) = (at.x * k, at.y * k, (at.x + at.w) * k, (at.y + at.h) * k);
        let half = [(x1 - x0) * 0.5, (y1 - y0) * 0.5];
        if half[0] <= 0.0 || half[1] <= 0.0 { return; }
        let (x, y) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        let round = (round * k).min(half[0]).min(half[1]).max(0.0);
        if shadow > 0.0 {
            // It falls a little downward, as from a lamp over the table.
            let (soft, down) = (shadow * k, shadow * k * 0.35);
            let dark = Mark { fill: [0.16, 0.12, 0.08, 0.26 * fill[3]], shape: [BOX, round + soft * 0.5, 0.0, soft], more: [x, y + down, half[0], half[1]], ..Default::default() };
            self.upright(x0 - soft, y0 - soft + down, x1 + soft, y1 + soft + down, dark);
        }
        let (wide, ink) = edge.unwrap_or((0.0, [0.0; 4]));
        let mark = Mark { fill, edge: ink, shape: [BOX, round, wide * k, 0.0], more: [x, y, half[0], half[1]], ..Default::default() };
        self.upright(x0 - 1.0, y0 - 1.0, x1 + 1.0, y1 + 1.0, mark);
    }

    /// A line through points given in dots. Where it bends both parts end on the line that
    /// halves the bend, so nothing is laid twice and a half-solid line has no dark knots.
    fn line(&mut self, points: &[[f32; 2]], wide: f32, colour: Rgba, dash: f32) {
        let mut p: Vec<[f32; 2]> = Vec::with_capacity(points.len());
        for q in points { if p.last().is_none_or(|l| (l[0] - q[0]).abs() + (l[1] - q[1]).abs() > 0.01) { p.push(*q); } }
        if p.len() < 2 {
            // A line without length is a dot.
            if let Some(q) = points.first() {
                let r = wide * 0.5;
                self.upright(q[0] - r - 1.0, q[1] - r - 1.0, q[0] + r + 1.0, q[1] + r + 1.0, Mark {
                    fill: colour, shape: [DISC, r, 0.0, 0.0], more: [q[0], q[1], 0.0, TAU], ..Default::default()
                });
            }
            return;
        }
        let half = wide.max(0.1) * 0.5;
        let reach = half + 1.0;
        let way = |a: [f32; 2], b: [f32; 2]| {
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
            [d[0] / l, d[1] / l, l]
        };
        let last = p.len() - 1;
        let is_round = p[0] == p[last] && last > 2;
        let side = |n: usize| {
            let before = if n > 0 { Some(way(p[n - 1], p[n])) } else if is_round { Some(way(p[last - 1], p[last])) } else { None };
            let after = if n < last { Some(way(p[n], p[n + 1])) } else if is_round { Some(way(p[0], p[1])) } else { None };
            match (before, after) {
                (Some(a), Some(b)) => {
                    let sum = [a[1] + b[1], -a[0] - b[0]];
                    let l = (sum[0] * sum[0] + sum[1] * sum[1]).sqrt();
                    if l < 0.5 { return [b[1], -b[0]]; }
                    let m = [sum[0] / l, sum[1] / l];
                    let stretch = 1.0 / (m[0] * b[1] - m[1] * b[0]).max(0.4);
                    [m[0] * stretch, m[1] * stretch]
                }
                (Some(a), None) | (None, Some(a)) => [a[1], -a[0]],
                (None, None) => [0.0, 0.0],
            }
        };
        let clip = self.clip();
        let mut along = 0.0;
        let mut from = side(0);
        for n in 1..=last {
            let (a, b, to) = (p[n - 1], p[n], side(n));
            let long = way(a, b)[2];
            let corner = |q: [f32; 2], s: [f32; 2], hand: f32| [q[0] + s[0] * reach * hand, q[1] + s[1] * reach * hand];
            let (c0, c1, c2, c3) = (corner(a, from, 1.0), corner(b, to, 1.0), corner(b, to, -1.0), corner(a, from, -1.0));
            let (lo, hi) = ([a[0].min(b[0]) - reach, a[1].min(b[1]) - reach], [a[0].max(b[0]) + reach, a[1].max(b[1]) + reach]);
            if hi[0] > clip[0] && hi[1] > clip[1] && lo[0] < clip[2] && lo[1] < clip[3] {
                self.all.push(Mark {
                    ab: [c0[0], c0[1], c1[0], c1[1]],
                    cd: [c2[0], c2[1], c3[0], c3[1]],
                    clip,
                    fill: colour,
                    shape: [LINE, half, 0.0, 0.0],
                    more: [along, along + long, dash, 0.0],
                    ..Default::default()
                });
            }
            along += long;
            from = to;
        }
    }

    fn letter(&mut self, id: u64, at: [f32; 2], colour: Rgba) {
        let Some(f) = self.letters.find(self.card, id) else { return };
        let mark = Mark { fill: colour, shape: [LETTER, 0.0, 0.0, 0.0], more: [f.at[0], f.at[1], f.at[0] + f.size[0], f.at[1] + f.size[1]], ..Default::default() };
        self.upright(at[0], at[1], at[0] + f.size[0], at[1] + f.size[1], mark);
    }

    /// Writes a line in our own hand. `at` is where it begins, on the line it stands on, in
    /// points; so is `size`.
    pub fn write(&mut self, text: &str, at: [f32; 2], size: f32, colour: Rgba, bold: bool) {
        let k = self.scale;
        // Half dots are enough for the size, and quarters for the place, so that few
        // letters serve for everything.
        let size = (size * k * 2.0).round() / 2.0;
        let nib = if bold { 0.56 } else { 0.42 };
        let base = (at[1] * k).round();
        let mut x = at[0] * k;
        for c in text.chars() {
            let quarter = ((x - x.floor()) * 4.0).floor().min(3.0);
            let id = OWN | (c as u64) << 16 | ((size * 2.0) as u64 & 0xFFF) << 4 | (quarter as u64) << 1 | bold as u64;
            let [left, up] = match self.letters.corner(id) {
                Some(corner) => corner,
                None => self.letters.keep_own(id, hand::ink(c, size, quarter / 4.0, nib)),
            };
            self.letter(id, [x.floor() + left as f32, base - up as f32], colour);
            x += hand::on(c, size);
        }
    }
}
