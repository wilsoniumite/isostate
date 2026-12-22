//! The same view in six or twelve years, small, side by side, as one picture that can be
//! kept (design page 19, "Time on the map").
//!
//! It is painted here, dot by dot, and not by the graphics card: twelve maps the size of a
//! stamp need no light and no shadows, and so a picture taken by command on a computer
//! without a card looks the same. Every year has its colours by one scale, or the maps
//! could not be compared.
//!
//! Letters are not painted. Each small map says where its year is to stand.

use crate::colour::hex;
use crate::{Asked, Chosen, KeyCard, Range, lay};
use base::*;
use land::Land;
use rayon::prelude::*;
use record::{Record, Sight};
use scene::{Colour, Layer};

/// One picture of several years.
#[derive(Clone, Debug)]
pub struct YearSheet {
    pub wide: u32,
    pub high: u32,
    /// Red, green, blue and how solid, a byte each, row by row from the top.
    pub dots: Vec<u8>,
    pub cells: Vec<YearCell>,
    /// One key for all of them.
    pub key: KeyCard,
}

/// One of the small maps: its day, and its place on the sheet in dots. Its year belongs
/// under it, in the strip of [`YearSheet::STRIP`] dots that is left free there.
#[derive(Clone, Debug)]
pub struct YearCell { pub day: Day, pub x: u32, pub y: u32, pub wide: u32, pub high: u32, pub empty: bool }

impl YearSheet {
    pub const STRIP: u32 = 26;
    pub const GAP: u32 = 14;
}

const SEA: u32 = 0xc9dde8;
const LAND: u32 = 0xf3ecda;
const SHEET: u32 = 0xfbf6e9;
const NOT_OURS: u32 = 0xe9e2d0;

/// So many days, evenly spread from one to another, both counted.
pub fn days(from: Day, to: Day, many: usize) -> Vec<Day> {
    let many = many.max(1) as i32;
    if many == 1 || to <= from { return vec![to]; }
    (0..many).map(|i| from + ((to.0 - from.0) as i64 * i as i64 / (many - 1) as i64) as i32).collect()
}

/// Paints a view as it was on each of these days, so many dots wide in all.
///
/// `sight` is the region as it stands now. The colours of earlier years come out of the
/// record. Where a view shows what no record keeps (arcs of ideas, banks), it is drawn from
/// the sight as far as that knows the day.
pub fn in_years(chosen: &Chosen, sight: &Sight, record: &Record, days: &[Day], wide: u32) -> YearSheet {
    // One scale for all: the whole game's, whatever the map beside it is set to.
    let chosen = Chosen { range: Range::WholeGame, ..chosen.clone() };
    let many = days.len().max(1) as u32;
    let across = match many { 1 => 1, 2 | 4 => 2, 3 | 5 | 6 | 9 => 3, 7 | 8 | 10..=12 => 4, _ => 6 };
    let down = many.div_ceil(across);
    let cell = (wide.saturating_sub(YearSheet::GAP * (across + 1)) / across).max(40);

    let bounds = sight.land.region.outline.bounds();
    let ((x0, y0), (x1, y1)) = (bounds.lo.m(), bounds.hi.m());
    let (wide_m, high_m) = ((x1 - x0).max(1.0), (y1 - y0).max(1.0));
    let step = wide_m / cell as f64;
    let tall = ((high_m / step).ceil() as u32).clamp(20, cell * 4);
    let frame = Frame { x0, y1, step, wide: cell as usize, high: tall as usize };
    // Which tract each dot shows. It is the same for every year: the ground does not move.
    let tracts = frame.tracts(&sight.land);

    let (all_wide, all_high) = (cell * across + YearSheet::GAP * (across + 1), (tall + YearSheet::STRIP) * down + YearSheet::GAP * (down + 1));
    let asked: Vec<Asked> = days.iter().map(|d| Asked { chosen: &chosen, sight, record, other: None, day: *d, metres_a_point: step }).collect();
    let mut laid: Vec<(Vec<Layer>, KeyCard)> = asked
        .iter()
        .map(|a| {
            let l = lay::one(a);
            (l.layers, l.key)
        })
        .collect();
    let ends = laid.iter().filter_map(|l| l.1.ends).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
    if let Some(ends) = ends {
        for (a, (layers, key)) in asked.iter().zip(&mut laid) {
            if key.ends.is_some() { lay::on_scale(a, ends, layers, key); }
        }
    }

    let maps: Vec<Vec<Colour>> = laid.par_iter().map(|(layers, _)| frame.paint(&sight.land, &tracts, layers)).collect();
    let mut dots = vec![0u8; (all_wide * all_high * 4) as usize];
    let sheet = bytes(hex(SHEET, 1.0));
    dots.chunks_exact_mut(4).for_each(|d| d.copy_from_slice(&sheet));
    let mut cells = Vec::new();
    for (i, (map, day)) in maps.iter().zip(days).enumerate() {
        let (col, row) = (i as u32 % across, i as u32 / across);
        let (x, y) = (YearSheet::GAP + col * (cell + YearSheet::GAP), YearSheet::GAP + row * (tall + YearSheet::STRIP + YearSheet::GAP));
        for line in 0..tall {
            for dot in 0..cell {
                let at = (((y + line) * all_wide + x + dot) * 4) as usize;
                dots[at..at + 4].copy_from_slice(&bytes(map[(line * cell + dot) as usize]));
            }
        }
        cells.push(YearCell { day: *day, x, y, wide: cell, high: tall, empty: laid[i].0.is_empty() });
    }
    // The last year's key speaks for all, unless there was nothing yet to see in it.
    let key = laid.iter().rev().find(|l| !l.0.is_empty()).or(laid.last()).map(|l| l.1.clone());
    let key = key.unwrap_or_else(|| crate::key::bare(&Asked { chosen: &chosen, sight, record, other: None, day: sight.day, metres_a_point: step }));
    YearSheet { wide: all_wide, high: all_high, dots, cells, key }
}

fn bytes(c: Colour) -> [u8; 4] { c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8) }

fn over(under: Colour, ink: Colour, much: f32) -> Colour {
    let a = (ink[3] * much).clamp(0.0, 1.0);
    [under[0] + (ink[0] - under[0]) * a, under[1] + (ink[1] - under[1]) * a, under[2] + (ink[2] - under[2]) * a, 1.0]
}

/// How the region lies on a small map.
struct Frame { x0: f64, y1: f64, step: f64, wide: usize, high: usize }

const NOWHERE: u32 = u32::MAX;

impl Frame {
    fn dot(&self, at: Spot) -> [f32; 2] {
        let (x, y) = at.m();
        [((x - self.x0) / self.step) as f32, ((self.y1 - y) / self.step) as f32]
    }

    /// Fills an outline row by row: between every other pair of edges it lies inside.
    fn fill(&self, ring: &Ring, mut put: impl FnMut(usize, usize)) {
        let p: Vec<[f32; 2]> = ring.0.iter().map(|s| self.dot(*s)).collect();
        if p.len() < 3 { return; }
        let (lo, hi) = p.iter().fold((f32::MAX, f32::MIN), |(lo, hi), q| (lo.min(q[1]), hi.max(q[1])));
        let rows = (lo - 0.5).ceil().max(0.0) as usize..((hi - 0.5).floor() + 1.0).clamp(0.0, self.high as f32) as usize;
        let mut cuts: Vec<f32> = Vec::new();
        for row in rows {
            let y = row as f32 + 0.5;
            cuts.clear();
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                if (a[1] <= y) != (b[1] <= y) { cuts.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0])); }
            }
            cuts.sort_unstable_by(f32::total_cmp);
            for pair in cuts.chunks_exact(2) {
                let from = (pair[0] - 0.5).ceil().max(0.0) as usize;
                let to = ((pair[1] - 0.5).floor() + 1.0).clamp(0.0, self.wide as f32) as usize;
                for x in from..to { put(x, row); }
            }
        }
    }

    fn tracts(&self, land: &Land) -> Vec<u32> {
        let mut out = vec![NOWHERE; self.wide * self.high];
        for (id, t) in land.in_use() { self.fill(&t.edge, |x, y| out[y * self.wide + x] = id.0); }
        out
    }

    fn paint(&self, land: &Land, tracts: &[u32], layers: &[Layer]) -> Vec<Colour> {
        let wet: Vec<bool> = land.tracts.rows().iter().map(|t| t.is_water()).collect();
        let mut out: Vec<Colour> = tracts
            .iter()
            .map(|t| match *t {
                NOWHERE => hex(NOT_OURS, 1.0),
                t if wet[t as usize] => hex(SEA, 1.0),
                _ => hex(LAND, 1.0),
            })
            .collect();
        for layer in layers { self.lay(&mut out, tracts, layer); }
        out
    }

    fn lay(&self, out: &mut [Colour], tracts: &[u32], layer: &Layer) {
        match layer {
            Layer::Ground { by_tract, .. } => {
                for (o, t) in out.iter_mut().zip(tracts) {
                    if let Some(c) = by_tract.get(*t as usize) { *o = over(*o, *c, 1.1); }
                }
            }
            Layer::Contours { by_tract, steps, colour } => {
                // Between two dots on different sides of a step runs a line.
                let step = |i: usize| by_tract.get(tracts[i] as usize).filter(|v| !v.is_nan()).map(|v| steps.iter().filter(|s| *s <= v).count());
                let lines: Vec<usize> = (0..out.len())
                    .filter(|i| {
                        let Some(here) = step(*i) else { return false };
                        let right = (i % self.wide + 1 < self.wide).then(|| step(i + 1)).flatten();
                        let below = (i + self.wide < out.len()).then(|| step(i + self.wide)).flatten();
                        right.is_some_and(|s| s != here) || below.is_some_and(|s| s != here)
                    })
                    .collect();
                for i in lines { out[i] = over(out[i], *colour, 0.8); }
            }
            Layer::Hatch { areas } => {
                for (ring, close, ink) in areas {
                    let every = if *close > 0.5 { 3 } else { 4 };
                    self.fill(ring, |x, y| {
                        let i = y * self.wide + x;
                        // At this size the gaps would hide most beds: they are filled faintly.
                        out[i] = over(out[i], *ink, if (x + y) % every == 0 { 1.0 } else { 0.35 });
                    });
                }
            }
            Layer::Borders { rings } => {
                for (ring, ink) in rings {
                    let mut line: Vec<[f32; 2]> = ring.0.iter().map(|s| self.dot(*s)).collect();
                    if let Some(first) = line.first().copied() { line.push(first); }
                    self.stroke(out, &line, [0.7; 2], *ink);
                }
            }
            Layer::Flows { lines } => {
                for l in lines {
                    let mut line: Vec<[f32; 2]> = l.line.iter().map(|s| self.dot(*s)).collect();
                    if l.arc && line.len() == 2 { line = bow(line[0], line[1]); }
                    // Widths were meant for a whole window; a stamp takes less than half.
                    self.stroke(out, &line, [(l.wide[0] * 0.4).max(0.6), (l.wide[1] * 0.4).max(0.6)], l.colour);
                }
            }
            Layer::Discs { discs } => {
                for d in discs {
                    let at = self.dot(d.at);
                    let r = (d.across * 0.2).max(0.8);
                    self.near(at, r + 1.0, |x, y, i| {
                        let (dx, dy) = ((x - at[0]).abs(), (y - at[1]).abs());
                        let far = if d.square { dx.max(dy) } else { (dx * dx + dy * dy).sqrt() };
                        let much = if d.ring { 1.0 - ((far - r).abs() - 0.4) } else { r - far + 0.5 };
                        out[i] = over(out[i], d.colour, much.clamp(0.0, 1.0));
                    });
                }
            }
            // The land is pale here already, and there is no room for figures.
            Layer::Pale { .. } | Layer::Figures { .. } => {}
            Layer::Parted { left, .. } => {
                for l in left { self.lay(out, tracts, l); }
            }
        }
    }

    /// Every dot within some distance of a place, by its middle and its number.
    fn near(&self, at: [f32; 2], r: f32, mut put: impl FnMut(f32, f32, usize)) {
        let from = |v: f32| (v - r).floor().max(0.0) as usize;
        let to = |v: f32, most: usize| ((v + r).ceil().max(0.0) as usize).min(most);
        for y in from(at[1])..to(at[1], self.high) {
            for x in from(at[0])..to(at[0], self.wide) { put(x as f32 + 0.5, y as f32 + 0.5, y * self.wide + x); }
        }
    }

    /// A line that goes evenly from one width to another. Each dot is inked once, by the
    /// stretch that covers it most, so that joints are no darker than the rest.
    fn stroke(&self, out: &mut [Colour], line: &[[f32; 2]], wide: [f32; 2], ink: Colour) {
        let far = |a: [f32; 2], b: [f32; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
        let whole: f32 = line.windows(2).map(|w| far(w[0], w[1])).sum::<f32>().max(1e-3);
        let mut touched: Vec<(usize, f32)> = Vec::new();
        let mut gone = 0.0;
        for w in line.windows(2) {
            let (a, b) = (w[0], w[1]);
            let long = far(a, b);
            if long <= 0.0 { continue; }
            let half = |t: f32| (wide[0] + (wide[1] - wide[0]) * ((gone + long * t) / whole)) / 2.0;
            let r = half(0.0).max(half(1.0)) + 1.0;
            let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            self.near(middle, long / 2.0 + r, |x, y, i| {
                let t = (((x - a[0]) * (b[0] - a[0]) + (y - a[1]) * (b[1] - a[1])) / (long * long)).clamp(0.0, 1.0);
                let off = far([x, y], [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
                let much = (half(t) - off + 0.5).clamp(0.0, 1.0);
                if much > 0.0 { touched.push((i, much)); }
            });
            gone += long;
        }
        touched.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
        touched.dedup_by_key(|t| t.0);
        for (i, much) in touched { out[i] = over(out[i], ink, much); }
    }
}

/// An arc seen from straight above is a straight line. On a flat picture it is bent to its
/// right, so that what goes there and what comes back lie apart.
fn bow(a: [f32; 2], b: [f32; 2]) -> Vec<[f32; 2]> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    (0..=12)
        .map(|i| {
            let t = i as f32 / 12.0;
            let up = 0.18 * 4.0 * t * (1.0 - t);
            [a[0] + dx * t - dy * up, a[1] + dy * t + dx * up]
        })
        .collect()
}
