//! A river that has come over its banks, and the walls that people have put up beside it.
//!
//! The water lies flat across the river from the first ground on one side that is as high as it
//! stands to the first on the other: hedges, fields and houses look out of it. A wall is a bank of
//! grass with a path on top. Before a town it runs only as far as the town does.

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
            let mut level = *course.level.last()?;
            for (k, w) in line.0.windows(2).enumerate() {
                let d = w[0].far(w[1]);
                if left <= d { level = maths::lerp(course.level[k], course.level[k + 1], if d > 0.0 { left / d } else { 0.0 }); break; }
                left -= d;
            }
            Some(Cut { at, along, half: course.half, level })
        })
        .collect()
}

pub(super) fn put(b: &mut Bench, here: &Here) {
    let board = &here.sight.board;
    for f in board.floods.iter().filter(|f| f.over.is_none() && !f.held && f.rise_m > 0.05) { flood(b, f.reach, f.rise_m as f64); }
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

fn flood(b: &mut Bench, reach: ReachId, rise_m: f64) {
    let all = cuts(b, reach, 24.0);
    let edges: Vec<(Spot, Spot, f32)> = all
        .iter()
        .map(|c| {
            let level = c.level + UNDER_THE_BANK_M + rise_m;
            let [l, r] = [1.0, -1.0].map(|side| c.at.step(c.along + side * QUARTER, dry(b, c, c.along + side * QUARTER, level)));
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
    // One before a town keeps to the part of the river that is nearest to its middle.
    let town = w.town.and_then(|t| here.sight.board.towns.get(t)).map(|t| t.middle);
    let near = |c: &Cut| town.is_none_or(|t| c.at.far(t) < nearest(&all, t) + w.metres as f64 / 2.0);
    let sides: &[f64] = match town {
        Some(t) => {
            let c = all.iter().min_by(|x, y| x.at.far(t).total_cmp(&y.at.far(t)));
            if c.is_some_and(|c| off(toward(c.at, t), c.along) >= 0.0) { &[1.0] } else { &[-1.0] }
        }
        None => &[1.0, -1.0],
    };
    let high = w.high_m as f64;
    for side in sides {
        for pair in all.windows(2) {
            if !near(&pair[0]) || !near(&pair[1]) { continue; }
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
            let foot = if *side > 0.0 { vec![p[0], q[0], q[3], p[3]] } else { vec![p[3], q[3], q[0], p[0]] };
            b.taken.push((Ring(foot), GroundInk::Meadow));
        }
    }
}

fn nearest(all: &[Cut], to: Spot) -> f64 { all.iter().map(|c| c.at.far(to)).fold(f64::INFINITY, f64::min) }
