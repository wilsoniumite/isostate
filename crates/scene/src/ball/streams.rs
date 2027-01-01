//! Rivers of the planet, from where each becomes large enough to be seen down to the sea,
//! a lake or another river.

use super::BallLayer;
use super::shape::{on_globe, on_sheet};
use super::state::State;
use planet::Water;

/// Cubic metres a second from which a river is drawn, on the layer of rivers and elsewhere.
const FROM: [f32; 2] = [6.0, 30.0];
/// More points than this in all rivers together, and only the larger ones are drawn.
const MOST: usize = 120_000;

/// Kilometres wide as drawn. A river of a hundred cubic metres a second is some forty metres
/// wide and nobody would see it, so rivers are drawn about twenty times as wide as they are.
fn wide_km(flow: f32) -> f32 { 0.1 * flow.max(1.0).powf(0.42) }

pub(super) fn rivers(state: &State, layer: BallLayer, heights: f32, flat: bool) -> Vec<(Vec<[f32; 3]>, f32)> {
    let n = state.net.len();
    if state.flow.len() < n { return Vec::new(); }
    let dry = |p: usize| !matches!(state.water(p), Water::Sea | Water::Ice | Water::Lake(_));
    let mut from = if layer == BallLayer::Rivers { FROM[0] } else { FROM[1] };
    let mut large: Vec<bool>;
    loop {
        large = (0..n).map(|p| state.flow[p] >= from && dry(p)).collect();
        if large.iter().filter(|l| **l).count() <= MOST { break; }
        from *= 1.5;
    }
    let down = |p: usize| -> usize {
        // The planet of today knows; elsewhere water goes to the lowest neighbour.
        if let Some(q) = state.today.and_then(|t| t.skin.down.get(p)) { return *q as usize; }
        let low = state.net.around(p).iter().map(|q| *q as usize).min_by(|a, b| state.height[*a].total_cmp(&state.height[*b]));
        low.filter(|q| state.height[*q] < state.height[p]).unwrap_or(p)
    };
    // What runs out of a lake begins at the last point of its water, and what runs in ends at the first.
    let leaves = |p: usize| matches!(state.water(p), Water::Lake(_)) && state.flow[p] >= from && large[down(p)];
    let mut fed = vec![false; n];
    for p in (0..n).filter(|p| large[*p] || leaves(*p)) {
        let q = down(p);
        if q != p && large[q] { fed[q] = true; }
    }

    // A river lies a little above the drawn ground, whose points are fewer than its own.
    let place = |p: usize| {
        let up = state.surface_m(p) / 1000.0 * heights + 0.12 + 0.05 * heights;
        if flat {
            let at = state.net.points[p].lat_lon();
            on_sheet(at.lat as f32, at.lon as f32, state.radius_km, up)
        } else {
            on_globe(state.net.points[p].0, state.radius_km, up)
        }
    };
    let round = std::f32::consts::PI * state.radius_km as f32;
    let mut drawn = vec![false; n];
    let mut out = Vec::new();
    for head in (0..n).filter(|p| if large[*p] { !fed[*p] } else { leaves(*p) }) {
        let mut line = vec![place(head)];
        let mut p = head;
        let mut widest = state.flow[p];
        drawn[p] = true;
        loop {
            let q = down(p);
            if q == p { break; }
            let next = place(q);
            // Off one edge of the flat map and on again at the other.
            if flat && (next[0] - line[line.len() - 1][0]).abs() > round {
                finish(&mut out, std::mem::take(&mut line), widest);
            }
            line.push(next);
            // It ends in a larger one that is drawn already, in a lake or in the sea.
            if drawn[q] || !large[q] { break; }
            // A river is drawn in stretches, each as wide as its water.
            if state.flow[q] > widest * 1.6 {
                finish(&mut out, std::mem::take(&mut line), widest);
                line.push(next);
                widest = state.flow[q];
            }
            drawn[q] = true;
            p = q;
        }
        finish(&mut out, line, widest);
    }
    out
}

fn finish(out: &mut Vec<(Vec<[f32; 3]>, f32)>, line: Vec<[f32; 3]>, flow: f32) {
    if line.len() > 1 { out.push((line, wide_km(flow))); }
}
