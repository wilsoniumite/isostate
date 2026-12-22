//! Lines laid on one another as shares of a whole: how coal took over from wood.

use crate::graph::GraphLine;
use crate::plot::Field;
use base::Day;

/// One piece of one line's band.
pub(crate) struct Band { pub line: usize, pub upper: Vec<[f32; 2]>, pub lower: Vec<[f32; 2]> }

pub(crate) struct Stack {
    pub bands: Vec<Band>,
    /// The lower and the upper edge of each line's share on the last day anything is known.
    pub last: Vec<Option<(f32, f32)>>,
}

/// The first line stands at the foot, so it is the one that can be read off best.
pub(crate) fn lay(lines: &[GraphLine], f: &Field) -> Stack {
    let mut out = Stack { bands: Vec::new(), last: vec![None; lines.len()] };
    // The days are those of the line that has the most of them.
    let Some(days) = lines.iter().map(|l| f.within(&l.points, |p| p.0)).max_by_key(|p| p.len()) else { return out };
    let step = (days.len() / (f.at.w.max(1.0) as usize + 1)).max(1);
    let mut open: Vec<Band> = (0..lines.len()).map(empty).collect();
    let many = days.len();
    let shown = days.iter().enumerate().filter(|(n, _)| n % step == 0 || *n + 1 == many).map(|(_, p)| p.0);
    for day in shown {
        let shares = shares_at(lines, day);
        if shares.iter().all(Option::is_none) {
            // Nothing is known: a gap in all of them.
            close(&mut open, &mut out.bands);
            continue;
        }
        let x = f.x(day);
        let mut foot = 0.0;
        for (n, share) in shares.iter().enumerate() {
            let top = foot + share.unwrap_or(0.0);
            open[n].lower.push([x, f.y(foot)]);
            open[n].upper.push([x, f.y(top)]);
            if day.0 <= f.to {
                out.last[n] = Some((foot, top));
            }
            foot = top;
        }
    }
    close(&mut open, &mut out.bands);
    out
}

/// What share of the whole each line has on a day. None for all of them when nothing is
/// known of any.
pub(crate) fn shares_at(lines: &[GraphLine], day: Day) -> Vec<Option<f32>> {
    let values: Vec<Option<f32>> = lines
        .iter()
        .map(|l| l.points.binary_search_by_key(&day, |p| p.0).ok().and_then(|i| l.points[i].1).filter(|v| v.is_finite()).map(|v| v.max(0.0)))
        .collect();
    let whole: f32 = values.iter().flatten().sum();
    if whole <= 0.0 {
        return vec![None; lines.len()];
    }
    values.into_iter().map(|v| Some(v.unwrap_or(0.0) / whole)).collect()
}

fn empty(line: usize) -> Band { Band { line, upper: Vec::new(), lower: Vec::new() } }

fn close(open: &mut [Band], done: &mut Vec<Band>) {
    for band in open.iter_mut() {
        let line = band.line;
        let full = std::mem::replace(band, empty(line));
        // A share that is nought all along would be drawn as a line of nothing.
        if full.upper.iter().zip(&full.lower).any(|(u, l)| (u[1] - l[1]).abs() > 0.05) {
            done.push(full);
        }
    }
}
