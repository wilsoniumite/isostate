//! A river that has come over its banks, and the walls that people have put up beside it.
//!
//! The water lies flat across the river from the first ground on one side that is as high as it
//! stands to the first on the other: hedges, fields and houses look out of it. A wall is a bank of
//! grass with a path on top. Before a town it runs only as far as the town does, and turns back there to
//! ground as high as itself, or right round the houses where there is none.

use super::index::Here;
use super::put::*;
use crate::GroundInk;
use crate::inner::Bench;
use base::*;
use kit::Detail;

/// How far to each side one looks for the edge of the water, and in what steps.
const FAR_M: f64 = 500.0;
const STEP_M: f64 = 12.0;
/// A river's water stands so far under its bank as it is drawn (`water::FREEBOARD_M`).
const UNDER_THE_BANK_M: f64 = 0.5;

/// A spot of a river as it is drawn: the middle, the way it goes, and half its width.
struct Cut { at: Spot, along: f64, half: f64, level: f64 }

fn cuts(b: &Bench, reach: ReachId, every_m: f64) -> Vec<Cut> {
    let Some(course) = b.courses.list.iter().find(|c| c.reach == reach) else { return Vec::new() };
    let line = Line(course.line.iter().map(|p| Spot::from_m(p[0], p[1])).collect());
    let long = line.length_m();
    let many = ((long / every_m).ceil() as usize).max(1);
    (0..=many)
        .filter_map(|i| {
            let m = long * i as f64 / many as f64;
            let (at, along) = line.at(m)?;
            // The level between the two corners it lies between.
            let mut left = m;
            let (mut level, mut half) = (*course.level.last()?, course.half);
            for (k, w) in line.0.windows(2).enumerate() {
                let d = w[0].far(w[1]);
                if left <= d { let t = if d > 0.0 { left / d } else { 0.0 }; (level, half) = (maths::lerp(course.level[k], course.level[k + 1], t), course.half_at(k, t)); break; }
                left -= d;
            }
            Some(Cut { at, along, half, level })
        })
        .collect()
}

pub(super) fn put(b: &mut Bench, here: &Here) {
    let board = &here.sight.board;
    for f in board.floods.iter().filter(|f| f.over.is_none() && !f.held && f.rise_m > 0.05) { flood(b, here, f.reach, f.rise_m as f64); }
    if b.detail == Detail::Far { return; }
    for w in &board.walls { wall(b, here, w); }
}

/// Metres from the middle of the river to dry ground on one side.
fn dry(b: &Bench, c: &Cut, out: f64, level: f64) -> f64 {
    let mut m = c.half;
    while m < FAR_M {
        m += STEP_M;
        if b.ground(c.at.step(out, m)) as f64 > level { return m; }
    }
    m
}

fn flood(b: &mut Bench, here: &Here, reach: ReachId, rise_m: f64) {
    let all = cuts(b, reach, 24.0);
    let Some(river) = here.sight.land.reaches.get(reach) else { return };
    // Behind a wall that is higher than the water it is dry.
    let kept_out = |c: &Cut, left: bool| river.line.nearest(c.at).is_some_and(|n| here.sight.board.walled(reach, n.1, left) as f64 >= rise_m);
    let edges: Vec<(Spot, Spot, f32)> = all
        .iter()
        .map(|c| {
            let level = c.level + UNDER_THE_BANK_M + rise_m;
            let [l, r] = [1.0, -1.0].map(|side| {
                let out = c.along + side * QUARTER;
                c.at.step(out, if kept_out(c, side > 0.0) { c.half + 5.0 } else { dry(b, c, out, level) })
            });
            (l, r, level as f32)
        })
        .collect();
    for w in edges.windows(2) {
        let ((a, d, z0), (e, g, z1)) = (w[0], w[1]);
        if !touches(b, &[a, d, e, g]) { continue; }
        let corners = [at_level(b, a, z0), at_level(b, e, z1), at_level(b, g, z1), at_level(b, d, z0)];
        let tract = tract_of(b, a.toward(d, 0.5));
        face(&mut b.shaped, &corners, GroundInk::River, tract, glam::Vec3::Y);
    }
}

fn wall(b: &mut Bench, here: &Here, w: &board::WallLine) {
    let all = cuts(b, w.reach, 18.0);
    if all.len() < 2 { return; }
    let Some(river) = here.sight.land.reaches.get(w.reach) else { return };
    let behind = |c: &Cut, side: f64| river.line.nearest(c.at).is_some_and(|n| w.guards(n.1, side > 0.0));
    let high = w.high_m as f64;
    for side in [1.0, -1.0] {
        for pair in all.windows(2) {
            if !behind(&pair[0], side) || !behind(&pair[1], side) { continue; }
            // From the water outward: foot, crown, crown, foot; slopes of one in two.
            let row = |c: &Cut| {
                let out = c.along + side * QUARTER;
                let first = c.half + 5.0;
                [0.0, 2.0 * high, 2.0 * high + 2.5, 4.0 * high + 2.5].map(|m| c.at.step(out, first + m))
            };
            let (p, q) = (row(&pair[0]), row(&pair[1]));
            if !touches(b, &[p[0], p[3], q[0], q[3]]) { continue; }
            let up = |b: &Bench, s: Spot, n: usize| at_level(b, s, b.ground(s) + if n == 1 || n == 2 { high as f32 } else { -0.4 });
            let tract = tract_of(b, p[1]);
            for n in 0..3 {
                let corners = [up(b, p[n], n), up(b, q[n], n), up(b, q[n + 1], n + 1), up(b, p[n + 1], n + 1)];
                face(&mut b.shaped, &corners, if n == 1 { GroundInk::Dirt } else { GroundInk::Meadow }, tract, glam::Vec3::Y);
            }
            let foot = if side > 0.0 { vec![p[0], q[0], q[3], p[3]] } else { vec![p[3], q[3], q[0], p[0]] };
            b.taken.push((Ring(foot), GroundInk::Meadow));
        }
    }
    let Some((_, left)) = w.stands else { return };
    let side = if left { 1.0 } else { -1.0 };
    let (Some(first), Some(last)) = (all.iter().find(|c| behind(c, side)), all.iter().rev().find(|c| behind(c, side))) else { return };
    // Its ends: from the crown by the river outward, as high all the way as it is there.
    let out = |c: &Cut| c.along + side * QUARTER;
    let crown = |c: &Cut| c.at.step(out(c), c.half + 5.0 + 2.0 * high + 1.25);
    let top = |b: &Bench, c: &Cut| b.ground(crown(c)) as f64 + high;
    let ends = [(first, w.back[0] as f64), (last, w.back[1] as f64)];
    let far = ends.map(|(c, m)| c.at.step(out(c), m.max(c.half + 10.0)));
    for ((c, _), to) in ends.iter().zip(far) { let t = top(b, c); bank(b, crown(c), to, t, t); }
    if w.round { let (s, t) = (top(b, first), top(b, last)); bank(b, far[0], far[1], s, t); }
}

/// A bank of earth across the land from one spot to another with its top at these levels; it runs out
/// where the ground comes up to it.
fn bank(b: &mut Bench, from: Spot, to: Spot, top: f64, top_there: f64) {
    let long = from.far(to);
    if long < 1.0 { return; }
    let (many, across) = ((long / 18.0).ceil() as usize, toward(from, to) + QUARTER);
    let row = |b: &Bench, i: usize| {
        let t = i as f64 / many as f64;
        let at = from.toward(to, t);
        let high = (maths::lerp(top, top_there, t) - b.ground(at) as f64).max(0.0);
        let wide = 1.25 + 2.0 * high;
        let spots = [-wide, -1.25, 1.25, wide].map(|m| at.step(across, m));
        (spots, high as f32)
    };
    for i in 0..many {
        let ((p, h), (q, k)) = (row(b, i), row(b, i + 1));
        if (h <= 0.0 && k <= 0.0) || !touches(b, &[p[0], p[3], q[0], q[3]]) { continue; }
        let up = |b: &Bench, s: Spot, n: usize, high: f32| at_level(b, s, b.ground(s) + if n == 1 || n == 2 { high } else { -0.4 });
        let tract = tract_of(b, p[1]);
        for n in 0..3 {
            let corners = [up(b, p[n], n, h), up(b, q[n], n, k), up(b, q[n + 1], n + 1, k), up(b, p[n + 1], n + 1, h)];
            face(&mut b.shaped, &corners, if n == 1 { GroundInk::Dirt } else { GroundInk::Meadow }, tract, glam::Vec3::Y);
        }
        b.taken.push((Ring(vec![p[0], q[0], q[3], p[3]]), GroundInk::Meadow));
    }
}
