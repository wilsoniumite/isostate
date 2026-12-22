//! Where a line turns: the few points at which a town began to grow, stopped, or fell.
//!
//! The line is taken by ratio, so that going from a thousand to two is as much as from ten
//! thousand to twenty, and evened over three years. Then it is drawn with one straight
//! stroke from end to end, bent where it is furthest from the truth, and again, until every
//! stroke is as near as a reader with a ruler would want it.

use base::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way { Peak, Trough, TakesOff, Slows, Falls, FallsFaster, Eases, Settles }

#[derive(Clone, Copy, Debug)]
pub(crate) struct Bend {
    pub year: i32,
    pub value: f32,
    pub way: Way,
    /// Did it go better after this than before?
    pub up: bool,
    /// The years from the bend before to this one, and from this one to the next.
    pub since: i32,
    pub until: i32,
}

/// Years between two bends, at the least: what is shorter is a bad harvest and no turn.
const APART: usize = 5;
/// How far a stroke may lie from the line, as a share of the figure.
const NEAR: f64 = 0.08;
/// What changes by less than this in a year stands still, and two strokes whose pace is
/// nearer to each other than this are one.
const STILL: f64 = 0.004;
/// As many as a page can tell of.
const MOST: usize = 7;

/// `by_ratio` for what is never below nought.
pub(crate) fn bends(line: &[(i32, f32)], by_ratio: bool) -> Vec<Bend> {
    let n = line.len();
    if n < 2 * APART + 1 { return Vec::new(); }
    let largest = line.iter().map(|p| p.1.abs()).fold(0.0, f32::max) as f64;
    if largest <= 0.0 { return Vec::new(); }
    // A village of nine people that loses three has not turned, so small counts are damped.
    let of = |v: f32| if by_ratio { maths::ln(v.max(0.0) as f64 + largest * 0.01) } else { v as f64 / largest };
    let bare: Vec<f64> = line.iter().map(|p| of(p.1)).collect();
    let v: Vec<f64> = (0..n)
        .map(|i| {
            let near = &bare[i.saturating_sub(1)..(i + 2).min(n)];
            near.iter().sum::<f64>() / near.len() as f64
        })
        .collect();

    let mut corners = vec![0, n - 1];
    while corners.len() < MOST + 2 {
        let mut worst: Option<(f64, usize)> = None;
        for w in corners.windows(2) {
            let (a, b) = (w[0], w[1]);
            for i in a + APART..(b + 1).saturating_sub(APART) {
                let straight = maths::lerp(v[a], v[b], (i - a) as f64 / (b - a) as f64);
                let off = (v[i] - straight).abs();
                if off > NEAR && worst.is_none_or(|w| off > w.0) { worst = Some((off, i)); }
            }
        }
        let Some((_, i)) = worst else { break };
        corners.insert(corners.partition_point(|c| *c < i), i);
    }

    let pace = |a: usize, b: usize| (v[b] - v[a]) / (line[b].0 - line[a].0).max(1) as f64;
    let mut out = Vec::new();
    for w in corners.windows(3) {
        let (before, after) = (pace(w[0], w[1]), pace(w[1], w[2]));
        if (after - before).abs() < STILL { continue; }
        let sign = |p: f64| if p > STILL { 1 } else if p < -STILL { -1 } else { 0 };
        let up = after > before;
        let way = match (sign(before), sign(after)) {
            (1, -1) => Way::Peak,
            (-1, 1) => Way::Trough,
            (0 | 1, 1) if up => Way::TakesOff,
            (1, 0 | 1) => Way::Slows,
            (0, -1) => Way::Falls,
            (-1, -1) if !up => Way::FallsFaster,
            (-1, -1) => Way::Eases,
            (-1, 0) => Way::Settles,
            _ => continue,
        };
        out.push(Bend { year: line[w[1]].0, value: line[w[1]].1, way, up, since: line[w[0]].0, until: line[w[2]].0 });
    }
    out
}

impl Way {
    pub fn word(self) -> &'static str {
        match self {
            Way::Peak => "story.turn.peak",
            Way::Trough => "story.turn.trough",
            Way::TakesOff => "story.turn.takes_off",
            Way::Slows => "story.turn.slows",
            Way::Falls => "story.turn.falls",
            Way::FallsFaster => "story.turn.falls_faster",
            Way::Eases => "story.turn.eases",
            Way::Settles => "story.turn.settles",
        }
    }
}
