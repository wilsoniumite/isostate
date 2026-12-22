//! What a map view lays over the land, turned into what the card can draw.
//!
//! Colours, lines of equal value and hatching lie on the ground itself and are painted by
//! `ground.wgsl`, from maps that are first drawn from straight above ([`crate::above`]).
//! Flows, borders, arcs, discs and squares are drawn over the land as shapes of their own.
//! Houses, trees, water, light and shade are not touched by any of it.

use crate::card::{Card, Growing};
use crate::digest::Digest;
use crate::eye::{View, stepped};
use crate::inks::linear_colour;
use crate::told::SideRow;
use base::{Ring, Spot, TownId};
use bytemuck::{Pod, Zeroable};
use scene::{Colour, Disc, FlowLine, Layer};
use std::ops::Range;

/// A row for each tract: its colour in either half of the picture, and how far up the lines
/// of equal value it stands there, with 1 where that is known.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
struct TractRow { left: [f32; 4], right: [f32; 4], lines: [f32; 4] }

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
struct Stretch { before: [f32; 4], a: [f32; 4], b: [f32; 4], after: [f32; 4], colour: [f32; 4], run: [f32; 4], ends: [f32; 4] }

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
struct Round { at: [f32; 4], colour: [f32; 4] }

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
struct HatchPoint { at: [f32; 2], colour: [f32; 4] }

const MOVES: f32 = 1.0;
const ARC: f32 = 2.0;
const BORDER: f32 = 4.0;
/// Borders are this many points wide.
const BORDER_WIDE: f32 = 2.2;
/// Lines of equal value are drawn through figures smoothed over so many metres, about one
/// and a half tracts, so that they swing round hills and not round tracts.
const LINES_SOFT_M: f32 = 1600.0;
/// Metres from the middle of the region at which nothing lies.
const NOWHERE: f64 = 1e12;

/// One half of the picture, or all of it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Half {
    pub row: SideRow,
    pub soft_m: f32,
    pub lines: Range<u32>,
    pub rounds: Range<u32>,
    pub hatch: Range<u32>,
}

pub(crate) struct Layers {
    digest: u64,
    step: f32,
    /// What is laid over the land is measured from here, metres east and south.
    pub origin: [f64; 2],
    pub halves: [Half; 2],
    /// Where the window is parted, as a share of its width.
    pub parted: Option<f32>,
    pub tracts: Growing,
    pub stretches: Growing,
    pub rounds: Growing,
    pub hatch: Growing,
    /// Do marks move along any line?
    pub moves: bool,
    pub figures: Vec<(TownId, String)>,
    /// Is anything laid at all?
    pub any: bool,
}

impl Layers {
    pub fn new(card: &Card) -> Layers {
        let list = wgpu::BufferUsages::STORAGE;
        Layers {
            digest: 0,
            step: 0.0,
            origin: [NOWHERE; 2],
            halves: Default::default(),
            parted: None,
            tracts: Growing::new(card, "tracts", 256, list),
            stretches: Growing::new(card, "lines", 256, list),
            rounds: Growing::new(card, "discs", 256, list),
            hatch: Growing::new(card, "hatching", 256, wgpu::BufferUsages::VERTEX),
            moves: false,
            figures: Vec::new(),
            any: false,
        }
    }

    /// Stands for all that is laid, so that whoever keeps a picture can tell a new one.
    pub fn digest(&self) -> u64 { self.digest }
    pub fn has_figures(&self) -> bool { self.halves.iter().any(|h| h.row.land[2] > 0.0 || h.row.land[3] > 0.0) }
    pub fn has_hatch(&self) -> bool { self.halves.iter().any(|h| !h.hatch.is_empty()) }
    pub fn has_shapes(&self) -> bool { self.halves.iter().any(|h| !h.lines.is_empty() || !h.rounds.is_empty()) }

    /// Follows what the map views lay. Little is done while they stay as they are.
    pub fn follow(&mut self, card: &Card, layers: &[Layer], view: &View, scale: f32) {
        let mut d = Digest::new();
        for l in layers { digest(l, &mut d); }
        let (digest, step) = (d.done(), stepped(view.far, 1.0));
        let changed = digest != self.digest;
        // Lines are cut into pieces short enough to follow the hills as closely as one sees
        // them, and measured from near the eye. Both have to be done again after a while.
        let moved = (view.stands.x - self.origin[0]).abs().max((view.stands.z - self.origin[1]).abs()) > 5.0 * step as f64;
        if changed || step != self.step || moved {
            self.digest = digest;
            self.step = step;
            self.origin = [view.stands.x.round(), view.stands.z.round()];
            self.lay(card, layers, view, changed);
        }
        // Hatching is as wide on the window from any height, in steps, so that it does not swim.
        let period = stepped(13.0 * scale.max(1.0) / view.dots_a_metre(view.far), 1.0);
        for h in &mut self.halves { h.row.hatch = [if h.hatch.is_empty() { 0.0 } else { 1.0 }, period, 0.0, 0.0]; }
    }

    fn lay(&mut self, card: &Card, layers: &[Layer], view: &View, changed: bool) {
        self.any = !layers.is_empty();
        self.moves = false;
        self.figures.clear();
        self.parted = None;
        // Whatever stands beside a parted pair lies over both of its halves.
        let mut sides: [Vec<&Layer>; 2] = Default::default();
        for l in layers {
            match l {
                Layer::Parted { at, left, right } => {
                    self.parted = Some(at.clamp(0.0, 1.0));
                    sides[0].extend(left);
                    sides[1].extend(right);
                }
                other => { sides[0].push(other); sides[1].push(other); }
            }
        }
        if self.parted.is_none() { sides[1].clear(); }

        let mut tracts: Vec<TractRow> = Vec::new();
        let mut shapes = Shapes { origin: self.origin, eye: [view.stands.x, view.stands.z], step: self.step, stretches: Vec::new(), rounds: Vec::new(), hatch: Vec::new(), moves: false };
        for (half, side) in sides.iter().enumerate() {
            let first = [shapes.stretches.len() as u32, shapes.rounds.len() as u32, shapes.hatch.len() as u32];
            let mut row = SideRow::default();
            let mut soft_m = 0.0f32;
            for l in side {
                match l {
                    Layer::Pale { much, relief } => row.land[usize::from(*relief)] = much.clamp(0.0, 1.0),
                    Layer::Ground { by_tract, soft_m: soft } => {
                        row.land[2] = 1.0;
                        soft_m = soft_m.max(*soft);
                        if changed { colours(&mut tracts, by_tract, half); }
                    }
                    Layer::Contours { by_tract, steps, colour } => {
                        row.land[3] = 1.0;
                        row.lines = linear_colour(*colour);
                        soft_m = soft_m.max(LINES_SOFT_M);
                        if changed { values(&mut tracts, by_tract, steps, half); }
                    }
                    Layer::Hatch { areas } => for (ring, close, colour) in areas { shapes.hatch(ring, *close, *colour); },
                    Layer::Borders { rings } => for (ring, colour) in rings { shapes.border(ring, *colour); },
                    Layer::Flows { lines } => for line in lines { shapes.flow(line); },
                    Layer::Discs { discs } => for disc in discs { shapes.disc(disc); },
                    Layer::Figures { figures } => self.figures.extend(figures.iter().cloned()),
                    // One line across the window is all there is.
                    Layer::Parted { .. } => {}
                }
            }
            // Large discs first, so that small ones lie on top and can be seen and counted.
            shapes.rounds[first[1] as usize..].sort_by(|a, b| b.at[2].total_cmp(&a.at[2]));
            self.halves[half] = Half {
                row,
                soft_m,
                lines: first[0]..shapes.stretches.len() as u32,
                rounds: first[1]..shapes.rounds.len() as u32,
                hatch: first[2]..shapes.hatch.len() as u32,
            };
        }
        self.moves = shapes.moves;
        if changed && !tracts.is_empty() { self.tracts.write(card, bytemuck::cast_slice(&tracts)); }
        self.stretches.write(card, bytemuck::cast_slice(&shapes.stretches));
        self.rounds.write(card, bytemuck::cast_slice(&shapes.rounds));
        self.hatch.write(card, bytemuck::cast_slice(&shapes.hatch));
    }
}

fn roomy(rows: &mut Vec<TractRow>, many: usize) { if rows.len() < many { rows.resize(many, TractRow::default()); } }

fn colours(rows: &mut Vec<TractRow>, by_tract: &[Colour], half: usize) {
    roomy(rows, by_tract.len());
    for (row, c) in rows.iter_mut().zip(by_tract) {
        let c = linear_colour(*c);
        if half == 0 { row.left = c } else { row.right = c }
    }
}

/// Counts values in steps: 2.5 is halfway between the third step and the fourth. The lines
/// then lie at whole numbers, whether the steps are even or go by ratio.
fn values(rows: &mut Vec<TractRow>, by_tract: &[f32], steps: &[f32], half: usize) {
    roomy(rows, by_tract.len());
    if steps.is_empty() { return; }
    for (row, v) in rows.iter_mut().zip(by_tract) {
        if !v.is_finite() { continue; }
        let k = steps.partition_point(|s| s <= v);
        let last = steps.len() - 1;
        let gap = |i: usize| (steps[(i + 1).min(last)] - steps[i.min(last)]).abs().max(f32::MIN_POSITIVE);
        let at = if k == 0 {
            -((steps[0] - v) / if last > 0 { gap(0) } else { steps[0].abs().max(1.0) }).min(0.49)
        } else if k > last {
            last as f32 + ((v - steps[last]) / if last > 0 { gap(last - 1) } else { steps[0].abs().max(1.0) }).min(0.49)
        } else {
            (k - 1) as f32 + (v - steps[k - 1]) / gap(k - 1)
        };
        row.lines[half * 2] = at;
        row.lines[half * 2 + 1] = 1.0;
    }
}

struct Shapes { origin: [f64; 2], eye: [f64; 2], step: f32, stretches: Vec<Stretch>, rounds: Vec<Round>, hatch: Vec<HatchPoint>, moves: bool }

/// A point of a line: where it is, how high over the ground, how far along, how wide.
#[derive(Clone, Copy)]
struct Post { at: [f32; 2], up: f32, along: f32, wide: f32 }

impl Shapes {
    fn from_origin(&self, s: Spot) -> [f32; 2] {
        let (x, y) = s.m();
        [(x - self.origin[0]) as f32, (-y - self.origin[1]) as f32]
    }

    /// Points close enough to one another for a line to follow the hills: closer near the eye.
    fn posts(&self, spots: &[Spot], wide: [f32; 2]) -> Vec<Post> {
        // Corners closer together than the line is wide would fold it over itself: they are left
        // out. A point of the window is so many metres where one looks.
        let point_m = self.step as f64 / 1450.0;
        let least = wide[0].max(wide[1]) as f64 * 0.7 * point_m;
        let mut kept: Vec<Spot> = Vec::with_capacity(spots.len());
        for (i, s) in spots.iter().enumerate() {
            let last = i + 1 == spots.len();
            if kept.last().is_none_or(|k| k.far(*s) >= least) { kept.push(*s) } else if last && kept.len() > 1 { kept.pop(); kept.push(*s) } else if last { kept.push(*s) }
        }
        let spots = &kept[..];
        let whole: f64 = spots.windows(2).map(|w| w[0].far(w[1])).sum();
        let share = |along: f64| if whole > 0.0 { (along / whole) as f32 } else { 0.0 };
        let mut out: Vec<Post> = Vec::with_capacity(spots.len() * 2);
        let mut along = 0.0;
        for w in spots.windows(2) {
            let long = w[0].far(w[1]);
            if long < 0.5 { continue; }
            let (a, b) = (self.from_origin(w[0]), self.from_origin(w[1]));
            let (x, y) = w[0].toward(w[1], 0.5).m();
            let off = ((x - self.eye[0]).powi(2) + (-y - self.eye[1]).powi(2)).sqrt() - long * 0.5;
            let step = (self.step as f64 / 70.0).max(off / 45.0).max(4.0);
            let many = (long / step).ceil().clamp(1.0, 160.0) as usize;
            for k in 0..many {
                let t = k as f32 / many as f32;
                let on = along + long * t as f64;
                out.push(Post { at: [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], up: 0.0, along: on as f32, wide: wide[0] + (wide[1] - wide[0]) * share(on) });
            }
            along += long;
        }
        if let Some(last) = spots.last() { out.push(Post { at: self.from_origin(*last), up: 0.0, along: along as f32, wide: wide[1] }); }
        out
    }

    fn string(&mut self, posts: &[Post], closed: bool, colour: Colour, kind: f32, ends: [f32; 4]) {
        let n = posts.len();
        if n < 2 { return; }
        let whole = posts[n - 1].along;
        let colour = linear_colour(colour);
        let row = |p: &Post| [p.at[0], p.at[1], p.up, p.wide];
        for i in 0..n - 1 {
            let before = if i > 0 { &posts[i - 1] } else if closed { &posts[n - 2] } else { &posts[0] };
            let after = if i + 2 < n { &posts[i + 2] } else if closed { &posts[1] } else { &posts[n - 1] };
            self.stretches.push(Stretch {
                before: row(before),
                a: row(&posts[i]),
                b: row(&posts[i + 1]),
                after: row(after),
                colour,
                run: [posts[i].along, posts[i + 1].along, whole, kind],
                ends,
            });
        }
    }

    fn flow(&mut self, f: &FlowLine) {
        let (Some(first), Some(last)) = (f.line.first(), f.line.last()) else { return };
        let mut kind = if f.moving { MOVES } else { 0.0 };
        self.moves |= f.moving;
        if !f.arc {
            let posts = self.posts(&f.line, f.wide);
            self.string(&posts, false, f.colour, kind, [0.0; 4]);
            return;
        }
        kind += ARC;
        let (a, b) = (self.from_origin(*first), self.from_origin(*last));
        let long = first.far(*last) as f32;
        if long < 1.0 { return; }
        // It leaves the ground, bends a little to its right, and comes down again. So what
        // goes from here to there and what comes back do not cover each other.
        const PARTS: usize = 30;
        let side = [-(b[1] - a[1]) * 0.09, (b[0] - a[0]) * 0.09];
        let posts: Vec<Post> = (0..=PARTS)
            .map(|k| {
                let t = k as f32 / PARTS as f32;
                let swell = 4.0 * t * (1.0 - t);
                Post {
                    at: [a[0] + (b[0] - a[0]) * t + side[0] * swell, a[1] + (b[1] - a[1]) * t + side[1] * swell],
                    up: swell * long * 0.2,
                    along: long * t,
                    wide: f.wide[0] + (f.wide[1] - f.wide[0]) * t,
                }
            })
            .collect();
        self.string(&posts, false, f.colour, kind, [a[0], a[1], b[0], b[1]]);
    }

    fn border(&mut self, ring: &Ring, colour: Colour) {
        if ring.0.len() < 3 { return; }
        let mut spots = ring.0.clone();
        spots.push(ring.0[0]);
        let posts = self.posts(&spots, [BORDER_WIDE; 2]);
        self.string(&posts, true, colour, BORDER, [0.0; 4]);
    }

    fn disc(&mut self, d: &Disc) {
        let at = self.from_origin(d.at);
        let kind = if d.square { 1.0 } else { 0.0 } + if d.ring { 2.0 } else { 0.0 };
        self.rounds.push(Round { at: [at[0], at[1], d.across, kind], colour: linear_colour(d.colour) });
    }

    fn hatch(&mut self, ring: &Ring, close: f32, colour: Colour) {
        let points: Vec<[f32; 2]> = ring.0.iter().map(|s| self.from_origin(*s)).collect();
        let c = linear_colour(colour);
        let ink = [c[0], c[1], c[2], close.clamp(0.0, 1.0)];
        for t in ears(&points) { for n in t { self.hatch.push(HatchPoint { at: points[n], colour: ink }); } }
    }
}

/// Cuts an outline into triangles by taking off one ear after another.
fn ears(p: &[[f32; 2]]) -> Vec<[usize; 3]> {
    let cross = |a: usize, b: usize, c: usize| {
        let ([ax, ay], [bx, by], [cx, cy]) = (p[a], p[b], p[c]);
        (bx - ax) as f64 * (cy - ay) as f64 - (by - ay) as f64 * (cx - ax) as f64
    };
    let mut left: Vec<usize> = (0..p.len()).collect();
    left.dedup_by(|a, b| p[*a] == p[*b]);
    if left.len() < 3 { return Vec::new(); }
    let area: f64 = (0..left.len()).map(|i| cross(left[0], left[i], left[(i + 1) % left.len()])).sum();
    if area < 0.0 { left.reverse(); }
    let mut out = Vec::with_capacity(left.len());
    let mut at = 0;
    let mut tried = 0;
    while left.len() > 3 {
        let n = left.len();
        let (a, b, c) = (left[(at + n - 1) % n], left[at % n], left[(at + 1) % n]);
        let is_ear = cross(a, b, c) > 0.0
            && !left.iter().any(|q| *q != a && *q != b && *q != c && cross(a, b, *q) >= 0.0 && cross(b, c, *q) >= 0.0 && cross(c, a, *q) >= 0.0);
        // An outline that touches itself may have no clean ear left. Then any corner goes,
        // and a sliver may be hatched twice.
        if is_ear || tried > n {
            if cross(a, b, c) > 0.0 { out.push([a, b, c]); }
            left.remove(at % n);
            tried = 0;
            if at >= left.len() { at = 0; }
        } else {
            at = (at + 1) % n;
            tried += 1;
        }
    }
    out.push([left[0], left[1], left[2]]);
    out
}

fn digest(layer: &Layer, d: &mut Digest) {
    let spot = |d: &mut Digest, s: &Spot| d.add((s.x as u32 as u64) << 32 | s.y as u32 as u64);
    match layer {
        Layer::Pale { much, relief } => { d.add(1); d.number(*much); d.add(*relief as u64); }
        Layer::Ground { by_tract, soft_m } => { d.add(2); d.number(*soft_m); d.numbers(by_tract.as_flattened()); }
        Layer::Contours { by_tract, steps, colour } => { d.add(3); d.numbers(by_tract); d.numbers(steps); d.numbers(colour); }
        Layer::Hatch { areas } => {
            d.add(4);
            for (ring, close, colour) in areas { d.number(*close); d.numbers(colour); d.add(ring.0.len() as u64); for s in &ring.0 { spot(d, s); } }
        }
        Layer::Borders { rings } => {
            d.add(5);
            for (ring, colour) in rings { d.numbers(colour); d.add(ring.0.len() as u64); for s in &ring.0 { spot(d, s); } }
        }
        Layer::Flows { lines } => {
            d.add(6);
            for l in lines {
                d.numbers(&l.wide);
                d.numbers(&l.colour);
                d.add(l.moving as u64 | (l.arc as u64) << 1 | (l.line.len() as u64) << 2);
                for s in &l.line { spot(d, s); }
            }
        }
        Layer::Discs { discs } => {
            d.add(7);
            for c in discs { spot(d, &c.at); d.number(c.across); d.numbers(&c.colour); d.add(c.square as u64 | (c.ring as u64) << 1); }
        }
        Layer::Figures { figures } => { d.add(8); for (t, text) in figures { d.add(t.0 as u64); d.text(text); } }
        Layer::Parted { at, left, right } => {
            d.add(9);
            d.number(*at);
            for l in left { digest(l, d); }
            d.add(10);
            for l in right { digest(l, d); }
        }
    }
}
