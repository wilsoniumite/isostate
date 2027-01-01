//! Where a river is to be seen, and how wide of what it is.
//!
//! A stream begins below the crest as a hairline and widens on its way. One that is small and steep is not drawn: water that runs down a
//! cliff breaks up, and from above nobody sees it. So a small one ends where it comes to a cliff, thin as it began, and
//! begins again below. A large one runs on and is white there (`watered` in `ground.wgsl`).

use base::*;
use land::{Land, Reach};

/// Water a metre wide breaks up from this slope on, and what is wider by so much steeper: a beck of three metres on one in three.
const BREAKS_AT: f64 = 0.11;
/// Cubic metres a second that no spring gives. Where a river begins with more it comes out of a lake or over the border.
const SPRING_GIVES: f32 = 2.0;
/// A river that comes from somewhere else, or goes on.
const ENDLESS_M: f32 = 1.0e6;
/// What is shorter than this between two cliffs is not worth drawing, or a mountain would be full of dashes.
const WORTH_M: f64 = 350.0;

/// At each spot of its line: metres of river above it that are to be seen, and metres below it. Nought where there is none.
#[derive(Clone, Debug, Default)]
pub(crate) struct Run { pub above: Vec<f32>, pub below: Vec<f32> }

/// The runs of all stretches, in the order of their ids.
pub(crate) fn runs(land: &Land) -> Vec<Run> {
    let n = land.reaches.len();
    let mut ups = vec![0u32; n];
    for (_, r) in land.reaches.iter() { if let Some(d) = r.down { ups[d.index()] += 1; } }
    // From the springs down: a stretch comes after all that run into it.
    let mut order: Vec<usize> = (0..n).filter(|i| ups[*i] == 0).collect();
    let (mut left, mut next) = (ups.clone(), 0);
    while next < order.len() {
        if let Some(d) = land.reaches[ReachId::new(order[next])].down.map(|d| d.index()) { left[d] -= 1; if left[d] == 0 { order.push(d); } }
        next += 1;
    }
    let mut out = vec![Run::default(); n];
    let mut comes = vec![0.0f32; n];
    for i in &order {
        let r = &land.reaches[ReachId::new(*i)];
        let spots = spots(r);
        let long = spots.last().copied().unwrap_or(0.0);
        let mut above = Vec::with_capacity(spots.len());
        let breaks = broken(land, r, &spots);
        let mean = r.flow.iter().sum::<f32>() / 12.0;
        // A spring lies below the crest, and not on it where the land begins to drain.
        let (mut seen, crest) = match ups[*i] { 0 if mean > SPRING_GIVES => (ENDLESS_M, 0.0), 0 => (0.0, (long * 0.15).clamp(80.0, 400.0)), _ => (comes[*i], 0.0) };
        for (k, m) in spots.iter().enumerate() {
            let on = if k == 0 { 0.0 } else { (m - spots[k - 1]) as f32 };
            seen = if breaks[k] || *m < crest { 0.0 } else { seen + on };
            above.push(seen);
        }
        if let Some(d) = r.down { let c = &mut comes[d.index()]; *c = c.max(seen); }
        out[*i].above = above;
    }
    for i in order.iter().rev() {
        let r = &land.reaches[ReachId::new(*i)];
        let spots = spots(r);
        // Where it runs into another it is followed by that one.
        let mut seen = r.down.and_then(|d| out[d.index()].below.first().copied()).unwrap_or(ENDLESS_M);
        let run = &mut out[*i];
        run.below = vec![0.0; spots.len()];
        for k in (0..spots.len()).rev() {
            let on = spots.get(k + 1).map_or(0.0, |m| (m - spots[k]) as f32);
            seen = if run.above[k] <= 0.0 { 0.0 } else { seen + on };
            run.below[k] = seen;
        }
    }
    out
}

/// How far along its line each spot of a stretch lies, in metres.
fn spots(r: &Reach) -> Vec<f64> {
    let mut sum = 0.0;
    let line = &r.line.0;
    (0..line.len()).map(|k| { if k > 0 { sum += line[k - 1].far(line[k]); } sum }).collect()
}

/// At which spots of a stretch its water breaks up.
fn broken(land: &Land, r: &Reach, spots: &[f64]) -> Vec<bool> {
    /// A slope is measured over so many metres to either side: no stream breaks up at a boulder.
    const ROUND_M: f64 = 70.0;
    let high: Vec<f64> = r.line.0.iter().map(|s| land.terrain.height_at(*s).unwrap_or(0.0)).collect();
    let n = spots.len();
    let most = BREAKS_AT * f64::from(r.wide_m).max(1.0);
    let mut out: Vec<bool> = (0..n)
        .map(|k| {
            let from = (0..k).rev().take_while(|j| spots[k] - spots[*j] <= ROUND_M).last().unwrap_or(k.saturating_sub(1));
            let to = (k + 1..n).take_while(|j| spots[*j] - spots[k] <= ROUND_M).last().unwrap_or((k + 1).min(n - 1));
            (high[from] - high[to]) / (spots[to] - spots[from]).max(1.0) > most
        })
        .collect();
    // A short piece between two cliffs goes with them.
    let mut k = 0;
    while k < n {
        let to = (k..n).find(|j| out[*j] != out[k]).unwrap_or(n);
        if !out[k] && k > 0 && to < n && spots[to] - spots[k] < WORTH_M { out[k..to].fill(true); }
        k = to;
    }
    out
}
