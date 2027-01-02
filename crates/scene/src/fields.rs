//! Fields, and what stands round and on them (design pages 14, 16 and 17).
//!
//! `plan` lays a tract out, `fence` says what stands on its cuts, `crops` what a field looks like
//! on a day, `work` who is out there and what they leave standing. Here the fences go up.

pub(crate) mod crops;
pub(crate) mod fence;
pub(crate) mod plan;
pub(crate) mod work;

use crate::ground::Scope;
use crate::ground::grain::unit;
use crate::ground::lay::{Cloth, Laid, Run};
use crate::woods::Costume;
use crate::{LARGER, Lit, Placed};
use base::*;
use board::Thing;
use fence::Fence;
use kit::{FieldPart, Kit, Piece, PieceWhat};
use std::collections::BTreeMap;

/// Something that stands on a field for a few weeks only.
pub(crate) struct Seasonal {
    pub placed: Placed,
    pub on: On,
}

/// When it stands there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum On {
    /// Beasts out at grass: not in deep snow, and in each month on other fields.
    Out { tract: TractId, month: u8 },
    /// Flowers, while they are out.
    Blooms { tract: TractId, month: f32 },
    /// Whatever goes on this water, while it is not ice.
    Open(Cloth),
    Always,
}

/// Puts the fences along the cuts between fields, in pieces as nearly of their own length as may be. Each
/// leans with the ground below it.
pub(crate) fn fences(scope: &Scope, kit: &dyn Kit, runs: &[Run], out: &mut Laid) {
    if scope.size > 2 { return; }
    let wanted = match scope.size { 0 => 1.0, 1 => 1.8, _ => 3.0 };
    for (fence, tract, line) in joined(runs) {
        let Some(part) = fence.part() else { continue };
        let long = line.last().map_or(0.0, |p| p.gone);
        if long < 1.5 { continue; }
        let from = line[0].at;
        let key = key_of("fence").and((from[0] * 8.0) as i64 as u64).and((from[1] * 8.0) as i64 as u64);
        let stands = kit.stands_on(&Piece { what: PieceWhat::Field(part.clone()), turn: 0 });
        let natural = (stands[0] * LARGER).max(1.0) as f64;
        let n = (long / (natural * wanted)).round().max(1.0) as usize;
        for i in 0..n {
            // A gate here and there, and gaps in an old hedge.
            let whim = unit(key, i as u64);
            if fence == Fence::Hedge && whim < 0.035 { continue; }
            let gate = scope.size == 0 && whim > 0.985 && long / n as f64 > 4.0;
            let what = if gate { FieldPart::Gate } else { part.clone() };
            let piece = out.piece(Costume::Same(Piece { what: PieceWhat::Field(what), turn: (whim * 8.0) as u8 }));
            // A hedge is uneven, and the rails of one piece go on in the next.
            let high = LARGER * (0.85 + 0.3 * unit(key, if fence == Fence::Hedge { 90 + i as u64 } else { 90 }) as f32);
            let mut stretch = |from: f64, to: f64, low: f64| {
                let (a, b) = (spot(&line, from), spot(&line, to));
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let flat = maths::hypot(dx, dy).max(0.1);
                out.patch.placed.push(Placed {
                    piece,
                    at: [((a[0] + b[0]) / 2.0) as f32, ((a[2] + b[2]) / 2.0 - low) as f32, -((a[1] + b[1]) / 2.0) as f32],
                    turn: maths::atan2(dy, dx) as f32,
                    size: [flat as f32 / stands[0].max(0.1), high, LARGER],
                    of: Thing::Tract(tract),
                    risen: 1.0,
                    lit: Lit::default(),
                    climbs: ((b[2] - a[2]) / flat) as f32,
                });
            };
            let (from, to) = (long * i as f64 / n as f64, long * (i + 1) as f64 / n as f64);
            // Over a hump or through a hollow it goes in two.
            let (hangs, buried) = off_the_ground(&line, from, to);
            if hangs.max(buried) < 0.5 * wanted { stretch(from, to, hangs); } else { let half = (from + to) / 2.0; stretch(from, half, 0.0); stretch(half, to, 0.0); }
        }
    }
}

/// A corner of a line along which a fence runs: metres east and north in the patch, how high the ground is
/// there, and how far along the line.
struct Corner { at: [f64; 2], up: f64, gone: f64 }

/// Every triangle of the ground has its own stretch of a fence. Those that go on from one another make one
/// line, as long as it does not turn a corner.
fn joined(runs: &[Run]) -> Vec<(Fence, TractId, Vec<Corner>)> {
    const ALIKE_M: f64 = 0.1;
    // As near as ten degrees to straight on.
    const STRAIGHT: f64 = 0.985;
    let cell = |p: [f64; 2]| ((p[0] / 2.0).floor() as i64, (p[1] / 2.0).floor() as i64);
    let way = |r: &Run| { let d = [r.b[0] - r.a[0], r.b[1] - r.a[1]]; let l = maths::hypot(d[0], d[1]).max(1.0e-9); [d[0] / l, d[1] / l] };
    let mut begins: BTreeMap<(i64, i64), Vec<usize>> = BTreeMap::new();
    for (i, r) in runs.iter().enumerate() { begins.entry(cell(r.a)).or_default().push(i); }
    let next = |r: &Run| -> Option<usize> {
        let ((x, y), d) = (cell(r.b), way(r));
        let near = (-1..=1).flat_map(|j| (-1..=1).map(move |i| (x + i, y + j))).filter_map(|c| begins.get(&c)).flatten().copied();
        near.filter(|n| { let o = &runs[*n]; (o.fence, o.tract) == (r.fence, r.tract) && maths::hypot(o.a[0] - r.b[0], o.a[1] - r.b[1]) < ALIKE_M })
            .map(|n| { let o = way(&runs[n]); (o[0] * d[0] + o[1] * d[1], n) })
            .filter(|n| n.0 > STRAIGHT)
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
            .map(|n| n.1)
    };
    let after: Vec<Option<usize>> = runs.iter().map(next).collect();
    let mut follows = vec![false; runs.len()];
    for n in after.iter().flatten() { follows[*n] = true; }
    let mut taken = vec![false; runs.len()];
    let mut out = Vec::new();
    // First from where a line begins, and then whatever goes round in a ring.
    for first in (0..runs.len()).filter(|i| !follows[*i]).chain((0..runs.len()).filter(|i| follows[*i])) {
        if taken[first] { continue; }
        let r = &runs[first];
        let mut line = vec![Corner { at: r.a, up: r.up[0], gone: 0.0 }];
        let mut now = Some(first);
        while let Some(i) = now.filter(|i| !taken[*i]) {
            taken[i] = true;
            let (r, gone) = (&runs[i], line[line.len() - 1].gone);
            line.push(Corner { at: r.b, up: r.up[1], gone: gone + maths::hypot(r.b[0] - r.a[0], r.b[1] - r.a[1]) });
            now = after[i];
        }
        out.push((r.fence, r.tract, line));
    }
    out
}

/// East, north and up, so far along a line.
fn spot(line: &[Corner], gone: f64) -> [f64; 3] {
    let k = line.partition_point(|c| c.gone < gone).clamp(1, line.len() - 1);
    let (a, b) = (&line[k - 1], &line[k]);
    let t = ((gone - a.gone) / (b.gone - a.gone).max(1.0e-9)).clamp(0.0, 1.0);
    [maths::lerp(a.at[0], b.at[0], t), maths::lerp(a.at[1], b.at[1], t), maths::lerp(a.up, b.up, t)]
}

/// How many metres of air there are at most under a straight piece from here to there, and how deep the
/// ground buries it.
fn off_the_ground(line: &[Corner], from: f64, to: f64) -> (f64, f64) {
    let (a, b) = (spot(line, from)[2], spot(line, to)[2]);
    line.iter().filter(|c| c.gone > from && c.gone < to).fold((0.0, 0.0), |(hangs, buried): (f64, f64), c| {
        let off = maths::lerp(a, b, (c.gone - from) / (to - from)) - c.up;
        (hangs.max(off), buried.max(-off))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fence over three triangles of the ground is one fence, and its posts stand equally far apart. Round a corner goes another.
    #[test]
    fn a_fence_goes_on_from_one_triangle_to_the_next() {
        let run = |a: [f64; 2], b: [f64; 2]| Run { a, b, up: [a[0] / 10.0, b[0] / 10.0], fence: Fence::Rails, tract: TractId(0) };
        let lines = joined(&[run([30.0, 0.0], [32.0, 0.0]), run([0.0, 0.0], [30.0, 0.0]), run([32.0, 0.0], [80.0, 2.0]), run([80.0, 2.0], [80.0, 40.0])]);
        let long: Vec<(usize, f64)> = lines.iter().map(|l| (l.2.len(), l.2[l.2.len() - 1].gone.round())).collect();
        assert_eq!(long, [(4, 80.0), (2, 38.0)]);
        assert_eq!(spot(&lines[0].2, 31.0), [31.0, 0.0, 3.1]);
        // And one that goes round in a ring is found as well.
        let ring: Vec<Run> = (0..40).map(|k| { let at = |k: i32| { let a = maths::TAU * k as f64 / 40.0; [100.0 * maths::cos(a), 100.0 * maths::sin(a)] }; run(at(k), at((k + 1) % 40)) }).collect();
        assert_eq!(joined(&ring).len(), 1);
    }
}
